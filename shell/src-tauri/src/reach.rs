//! Reach: `click` and `fill`, the two commands the hands did not answer.
//!
//! `point` marks a spot and stops. `reach` carries the same element lookup to
//! the act, and reports it with the same pair of frames (`Steps`), so the panel
//! compares before and after instead of trusting a boolean.
//!
//! Ways to act, in this order:
//!
//! - `PostMessageW` with client coordinates and `WM_CHAR`: the target need not
//!   be in front, the real pointer never moves, and someone typing in another
//!   window is not interrupted. Classic Win32 controls take it; Electron,
//!   Chromium and WeChat draw their own surfaces and ignore it — the frames
//!   report the miss rather than the call pretending.
//! - A whole-document write, in two flavours the same empty-document rule
//!   guards: UIA's value pattern, then `WM_SETTEXT` to the typing area's own
//!   handle for the windows that refuse the pattern. Both replace what is there,
//!   so neither may write over the owner's words; `WM_SETTEXT` also leaves the
//!   app unwarned, which the title read-back reports.
//! - Real input through `SendInput`: only when the target is already in front
//!   and the owner's hands are off mouse and keyboard for `IDLE_MS`. Otherwise
//!   the answer is `needsFront` and nothing is sent.
//!
//! The idle test excludes this module's own sends. `SendInput` refreshes
//! `GetLastInputInfo` itself, so a gate that read the tick naively would wait on
//! its own last keystroke and never open: a send newer than the recorded input
//! is ours, and the quiet time is measured from the send instead. Cursor
//! movement is sampled too, because a slow drag across the screen changes the
//! recorded tick less often than the eye expects.
//!
//! Every send is followed by `Gate::mark_own`, and a fill checks the gate
//! between characters: if the owner takes the mouse back mid-word, the fill
//! stops between characters and says how much it typed.

use std::time::{Duration, Instant};

use serde_json::{json, Value};

use windows::Win32::Foundation::{LPARAM, POINT, RECT, WPARAM};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetLastInputInfo, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, LASTINPUTINFO, MOUSEINPUT,
    MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE,
    MOUSE_EVENT_FLAGS, VIRTUAL_KEY, VK_CONTROL, VK_DELETE,
};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, GetSystemMetrics, IsWindowVisible, PostMessageW,
    SendMessageTimeoutW, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SMTO_ABORTIFHUNG,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, WM_CHAR, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_SETTEXT,
};

use crate::hands::{document_text, locate, needs_front, resolve, Steps, Win};

/// Quiet time before real input. One second is what the Mac app uses; the
/// point is that a person who is working never has to notice us.
const IDLE_MS: u32 = 900;
/// How long to wait for that quiet before giving the step back.
const MAX_WAIT_MS: u64 = 20_000;
const POLL_MS: u64 = 100;
/// A tick newer than our own send by no more than this is that send.
const OWN_GRACE_MS: u32 = 120;
/// Between characters: if the owner is back within this, the fill stops.
const TAKEN_OVER_MS: u32 = 300;
/// `EM_SETMODIFY`, the edit control's own "the document changed" flag. The `windows` crate keeps it
/// behind a feature this shell does not build, and the value is fixed by the control's ABI.
const EM_SETMODIFY: u32 = 0x00B9;
/// How long a window message may wait for the app to answer. `SendMessage` would wait forever, and a
/// window that stopped pumping would take the shell down with it.
const MESSAGE_WAIT_MS: u32 = 1_000;

/// `IME_CMODE_NATIVE`: the IME is in the mode that takes Latin keys as its own input. Like
/// [`EM_SETMODIFY`], the `windows` crate keeps it behind a feature this shell does not build.
const IME_CMODE_NATIVE: u32 = 0x0001;

extern "system" {
    fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
    fn GetKeyboardLayout(tid: u32) -> isize;
}

#[link(name = "imm32")]
extern "system" {
    fn ImmGetContext(hwnd: isize) -> isize;
    fn ImmReleaseContext(hwnd: isize, himc: isize) -> i32;
    fn ImmGetConversionStatus(himc: isize, conversion: *mut u32, sentence: *mut u32) -> i32;
}

/// What the input method hanging on the target window is doing to the characters we send.
///
/// `SendInput` reaches the window as keystrokes, and a composing IME turns keystrokes into its own
/// input before the window ever sees a character. That is the route [`fill_in`] now refuses to take
/// while the answer here is `Composing`. A posted `WM_CHAR` hands the window a character already,
/// so it is not the same exposure — but 12-22 12:38 is the reading that keeps it under suspicion
/// too: sixteen characters posted and twenty-two read back, six of somebody else's pinyin in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ime {
    /// No IME on the layout, or none attached to this window: characters land as sent.
    Absent,
    /// An IME is there, in its own Latin mode: characters land as sent, punctuation included.
    Direct,
    /// An IME is there and composing: what we send is its input, not the document's.
    Composing,
}

impl Ime {
    fn word(self) -> &'static str {
        match self {
            Ime::Absent => "无",
            Ime::Direct => "英文",
            Ime::Composing => "转换中",
        }
    }
}

/// Fold three readings into the one that matters: is there an IME, and is it composing.
///
/// `lang` is the low word of the window thread's layout — `0x0804` Chinese (PRC), `0x0404` Chinese
/// (Taiwan), `0x0411` Japanese, `0x0412` Korean; those are the layouts whose IME turns Latin keys
/// into its own input. Anything else answers `Absent` without asking further. A window that will
/// not hand over an input context answers `Absent` too: a reading nobody could take must not change
/// what a fill does.
fn ime_from(lang: u16, context: bool, conversion: u32) -> Ime {
    if !matches!(lang, 0x0804 | 0x0404 | 0x0411 | 0x0412) {
        return Ime::Absent;
    }
    if !context {
        return Ime::Absent;
    }
    if conversion & IME_CMODE_NATIVE != 0 {
        Ime::Composing
    } else {
        Ime::Direct
    }
}

/// The numbers a `无` came from.
///
/// Three very different desks answer `Absent`: an English layout, a Chinese layout on a window that
/// will not hand over its input context, and a Chinese layout whose input context was there but
/// would not say what mode it is in. The fill behaves the same on all three — none of them refills a
/// keystroke — but a reading that says only `无` cannot tell them apart afterwards, and the one desk
/// still holding the six characters of 12-22 12:38 is exactly one of them. So the trail carries the
/// layout and what came back from the window beside the word.
fn ime_detail(lang: u16, context: bool, conversion: Option<u32>) -> String {
    if !matches!(lang, 0x0804 | 0x0404 | 0x0411 | 0x0412) {
        return format!("布局={lang:#06x}，不是远东布局");
    }
    if !context {
        return format!("布局={lang:#06x}，窗口不给输入上下文");
    }
    match conversion {
        Some(mode) => format!("布局={lang:#06x}，转换={mode:#06x}"),
        None => format!("布局={lang:#06x}，上下文在手但读不出状态"),
    }
}

/// One look at the window's IME: the three-way answer the fill acts on, and the numbers it came
/// from, for the log.
struct ImeRead {
    ime: Ime,
    detail: String,
}

/// What the window's IME is doing right now.
///
/// The layout belongs to the window's thread, the input context to the window itself, so both are
/// asked of the window the fill is about. Read, never acted on: this shell does not switch a
/// person's IME, and a fill that said nothing about it while typing into it is the report this
/// exists to stop.
fn ime_state(win: &Win) -> ImeRead {
    unsafe {
        let hwnd = win.hwnd.0 as isize;
        let tid = GetWindowThreadProcessId(hwnd, std::ptr::null_mut());
        let lang = (GetKeyboardLayout(tid) as usize & 0xFFFF) as u16;
        let himc = ImmGetContext(hwnd);
        if himc == 0 {
            return ImeRead {
                ime: ime_from(lang, false, 0),
                detail: ime_detail(lang, false, None),
            };
        }
        let mut conversion = 0u32;
        let mut sentence = 0u32;
        let read = ImmGetConversionStatus(himc, &mut conversion, &mut sentence) != 0;
        ImmReleaseContext(hwnd, himc);
        ImeRead {
            ime: ime_from(lang, read, conversion),
            detail: ime_detail(lang, true, if read { Some(conversion) } else { None }),
        }
    }
}

fn now32() -> u32 {
    unsafe { GetTickCount() }
}

/// The owner's quiet time, with our own sends subtracted.
///
/// `age` is time since the recorded input, `own_age` time since our last send.
/// A recorded input newer than our send (smaller `age` by more than the grace)
/// is the owner's, so the quiet time is `age`; otherwise the last input was
/// ours and the quiet time runs from the send.
fn own_excluded(age: u32, own_age: u32, grace: u32) -> u32 {
    if owner_input(age, own_age, grace) {
        age
    } else {
        own_age
    }
}

/// Whether the input the system recorded is the owner's rather than one of our own sends.
///
/// The two questions are not the same. A wait wants to know how long this desktop has been quiet,
/// and counting from our own last send is right there. A fill that is already typing wants to know
/// whether the *owner* came back, and our own keys are not an answer to that: measured from them,
/// every fill would stop on itself.
fn owner_input(age: u32, own_age: u32, grace: u32) -> bool {
    own_age > age.saturating_add(grace)
}

/// Maps a screen coordinate onto the 0..=65535 axis `SendInput` uses, against
/// the virtual desktop's origin and span.
fn absolute_axis(pos: i32, origin: i32, span: i32) -> i32 {
    if span <= 0 {
        return 0;
    }
    let rel = (pos - origin) as i64;
    let scaled = (rel * 65535 + (span as i64) / 2) / span as i64;
    scaled.clamp(0, 65535) as i32
}

/// `WM_LBUTTONDOWN`'s lParam: client y in the high word, x in the low word.
fn client_lparam(x: i32, y: i32) -> LPARAM {
    let packed = ((y as u32 & 0xFFFF) << 16) | (x as u32 & 0xFFFF);
    LPARAM(packed as isize)
}

/// Whether the owner's hands are back, measured against `TAKEN_OVER_MS`.
///
/// Only the owner's own input counts. The sample underneath also reports quiet that runs from our
/// last send, which is what a wait wants; taken as "the owner is back" it stops every fill at the
/// fourth character, reported as `主人接手了` on a desk where nobody was sitting.
fn taken_over(gate: &mut Gate) -> bool {
    let idle = gate.sample().unwrap_or(u32::MAX);
    owner_back(idle, gate.last_was_ours())
}

/// The whole of `taken_over`, on numbers instead of a live desktop.
fn owner_back(idle: u32, ours: bool) -> bool {
    !ours && idle < TAKEN_OVER_MS
}

/// Mouse and keyboard activity on this desktop, with our own input excluded.
///
/// One sample is one pass over both signals. `None` means the system cannot
/// report last input, and callers treat it as quiet rather than blocking on a
/// signal that will never arrive.
struct Gate {
    own: Option<u32>,
    cursor: Option<POINT>,
    moved: Option<u32>,
    /// Whether the newest input the system recorded was one of our own sends. Set by `sample`.
    ours: bool,
}

impl Gate {
    fn new() -> Gate {
        Gate { own: None, cursor: None, moved: None, ours: false }
    }

    /// Records that everything sent up to now was ours.
    fn mark_own(&mut self) {
        self.own = Some(now32());
    }

    /// Whether the last input seen was ours rather than the owner's.
    fn last_was_ours(&self) -> bool {
        self.ours
    }

    fn sample(&mut self) -> Option<u32> {
        let now = now32();

        let mut info =
            LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        let recorded = unsafe { GetLastInputInfo(&mut info) }.0 != 0;

        let mut here = POINT { x: 0, y: 0 };
        if unsafe { GetCursorPos(&mut here) }.is_ok() {
            let moved = self
                .cursor
                .map(|before| {
                    (before.x as i64 - here.x as i64).abs() > 2
                        || (before.y as i64 - here.y as i64).abs() > 2
                })
                .unwrap_or(false);
            if moved {
                self.cursor = Some(here);
                self.moved = Some(now);
            } else if self.cursor.is_none() {
                self.cursor = Some(here);
            }
        }

        let system = if recorded {
            let age = now.wrapping_sub(info.dwTime);
            match self.own {
                Some(own) => {
                    let own_age = now.wrapping_sub(own);
                    self.ours = !owner_input(age, own_age, OWN_GRACE_MS);
                    Some(own_excluded(age, own_age, OWN_GRACE_MS))
                }
                None => {
                    self.ours = false;
                    Some(age)
                }
            }
        } else {
            self.ours = false;
            None
        };
        let pointer = self.moved.map(|then| now.wrapping_sub(then));

        // A cursor that moved is someone at the desk, whatever the keyboard's last input says.
        if matches!(pointer, Some(age) if age < TAKEN_OVER_MS) {
            self.ours = false;
        }

        match (system, pointer) {
            (None, None) => None,
            (a, b) => Some(a.unwrap_or(u32::MAX).min(b.unwrap_or(u32::MAX))),
        }
    }
}

/// Waits for the owner to leave the mouse and keyboard alone.
///
/// Returns how long it waited, or `None` when the owner never stopped within
/// `MAX_WAIT_MS` — in which case the caller must not act.
fn wait_quiet(gate: &mut Gate) -> Option<u64> {
    let start = Instant::now();
    loop {
        match gate.sample() {
            Some(idle) if idle >= IDLE_MS => return Some(start.elapsed().as_millis() as u64),
            None => return Some(start.elapsed().as_millis() as u64),
            _ => {}
        }
        if start.elapsed() >= Duration::from_millis(MAX_WAIT_MS) {
            return None;
        }
        std::thread::sleep(Duration::from_millis(POLL_MS));
    }
}

fn send(inputs: &[INPUT]) -> bool {
    unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) as usize == inputs.len() }
}

fn mouse_input(dx: i32, dy: i32, flags: MOUSE_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT { dx, dy, mouseData: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 },
        },
    }
}

fn key_input(vk: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 },
        },
    }
}

/// Wait for `win` to come to the front, up to `limit_ms`. False means it never did.
///
/// The real keys only act on a window that is already in front, and the click that starts a check
/// (the tray button) is exactly what takes the front away from the window being checked. A caller
/// that has already said what it is about to do can wait here, instead of failing on the thing the
/// owner was going to do next anyway. This waits; it never takes the foreground itself.
pub(crate) fn wait_front(win: &Win, limit_ms: u64) -> bool {
    let start = Instant::now();
    loop {
        if is_front(win) {
            return true;
        }
        if start.elapsed() >= Duration::from_millis(limit_ms) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(POLL_MS));
    }
}

fn is_front(win: &Win) -> bool {
    unsafe { GetForegroundWindow() }.0 == win.hwnd.0
        && unsafe { IsWindowVisible(win.hwnd) }.0 != 0
}

/// Background click: client coordinates, no pointer movement, no focus change.
/// Answers `None` when the window will not take the message at all.
fn post_click(win: &Win, screen_x: i32, screen_y: i32, clicks: u32) -> Option<Value> {
    let mut pt = POINT { x: screen_x, y: screen_y };
    if unsafe { ScreenToClient(win.hwnd, &mut pt) }.0 == 0 {
        return None;
    }
    let lp = client_lparam(pt.x, pt.y);
    for _ in 0..clicks {
        let down = unsafe { PostMessageW(win.hwnd, WM_LBUTTONDOWN, WPARAM(1), lp) };
        let up = unsafe { PostMessageW(win.hwnd, WM_LBUTTONUP, WPARAM(0), lp) };
        if down.is_err() || up.is_err() {
            return None;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    Some(json!({
        "ok": true,
        "method": "postMessage",
        "at": [screen_x, screen_y],
        "clicks": clicks,
        "verified": false,
        "note": "消息已投递，是否生效看这一步的前后两帧；自绘界面（Electron、微信）不会响应",
    }))
}

/// Real click through `SendInput`, gated on an idle owner and a front window.
fn real_click(win: &Win, screen_x: i32, screen_y: i32, clicks: u32, gate: &mut Gate) -> Value {
    if !is_front(win) {
        return needs_front(win, "not_front");
    }
    let (vw, vh, vx, vy) = unsafe {
        (
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
        )
    };
    let Some(waited) = wait_quiet(gate) else {
        return needs_front(win, "busy");
    };
    // The owner may have switched windows while we waited.
    if !is_front(win) {
        return needs_front(win, "not_front");
    }

    let nx = absolute_axis(screen_x, vx, vw);
    let ny = absolute_axis(screen_y, vy, vh);
    send(&[mouse_input(nx, ny, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE)]);
    gate.mark_own();

    for _ in 0..clicks {
        send(&[mouse_input(0, 0, MOUSEEVENTF_LEFTDOWN)]);
        send(&[mouse_input(0, 0, MOUSEEVENTF_LEFTUP)]);
        gate.mark_own();
        if clicks > 1 {
            std::thread::sleep(Duration::from_millis(60));
        }
    }
    json!({
        "ok": true,
        "method": "sendInput",
        "at": [screen_x, screen_y],
        "clicks": clicks,
        "verified": false,
        "waitedMs": waited,
    })
}

fn click(win: &Win, rect: RECT, clicks: u32, gate: &mut Gate) -> Value {
    let x = (rect.left + rect.right) / 2;
    let y = (rect.top + rect.bottom) / 2;
    // The rise is raised before the fall is tried, so a click that only needed
    // the background path never brings the window forward.
    if let Some(done) = post_click(win, x, y, clicks) {
        return done;
    }
    real_click(win, x, y, clicks, gate)
}

/// Background character input: `WM_CHAR` per UTF-16 unit, at the typing area's own control when the
/// window has one. Same window class caveat as `post_click`.
///
/// The frame is only the target of last resort. A `WM_CHAR` posted at Notepad's frame is handled by
/// the frame, which has no text to append and drops it — so this route read back nothing and every
/// fill fell through to a route that needs more of the owner's screen. The page's own control takes
/// the same characters as messages: no keyboard queue, no input method in front of them, nothing to
/// take a composing IME's part.
fn post_text(win: &Win, text: &str) -> Option<Value> {
    let area = crate::hands::text_area_hwnd(win);
    let target = area.unwrap_or(win.hwnd);
    for unit in text.encode_utf16() {
        if unsafe { PostMessageW(target, WM_CHAR, WPARAM(unit as usize), LPARAM(1)) }.is_err() {
            return None;
        }
    }
    Some(json!({
        "ok": true,
        "method": "postMessage",
        "chars": text.chars().count(),
        "verified": false,
        "note": post_note(area.is_some()),
    }))
}

/// Where the posted characters went, in the sentence the trail keeps.
fn post_note(at_the_area: bool) -> &'static str {
    if at_the_area {
        "字符已投递到输入区，是否生效看这一步的前后两帧"
    } else {
        "窗口没有单独的输入区，字符投给了窗口本身，是否生效看这一步的前后两帧"
    }
}

/// Real typing through `SendInput`, one UTF-16 unit per event, stopping between
/// characters if the owner comes back.
fn real_text(win: &Win, text: &str, clear: bool, gate: &mut Gate) -> Value {
    if !is_front(win) {
        return needs_front(win, "not_front");
    }
    let Some(waited) = wait_quiet(gate) else {
        return needs_front(win, "busy");
    };
    if !is_front(win) {
        return needs_front(win, "not_front");
    }

    if clear {
        send(&[key_input(VK_CONTROL, 0, KEYBD_EVENT_FLAGS(0))]);
        send(&[key_input(VIRTUAL_KEY(b'A' as u16), 0, KEYBD_EVENT_FLAGS(0))]);
        send(&[key_input(VIRTUAL_KEY(b'A' as u16), 0, KEYEVENTF_KEYUP)]);
        send(&[key_input(VK_CONTROL, 0, KEYEVENTF_KEYUP)]);
        send(&[key_input(VK_DELETE, 0, KEYBD_EVENT_FLAGS(0))]);
        send(&[key_input(VK_DELETE, 0, KEYEVENTF_KEYUP)]);
        gate.mark_own();
        std::thread::sleep(Duration::from_millis(60));
    }

    let mut typed = 0usize;
    let total = text.chars().count();
    for (index, ch) in text.chars().enumerate() {
        // A newline in the text is Enter, the same as the Mac app's `fill`.
        if ch == '\n' {
            send(&[key_input(VIRTUAL_KEY(0x0D), 0, KEYBD_EVENT_FLAGS(0))]);
            send(&[key_input(VIRTUAL_KEY(0x0D), 0, KEYEVENTF_KEYUP)]);
            gate.mark_own();
            typed += 1;
            continue;
        }
        let mut buf = [0u16; 2];
        for unit in ch.encode_utf16(&mut buf) {
            let down = send(&[key_input(VIRTUAL_KEY(0), *unit, KEYEVENTF_UNICODE)]);
            let up =
                send(&[key_input(VIRTUAL_KEY(0), *unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)]);
            if !down || !up {
                return json!({
                    "ok": false,
                    "error": "键盘输入被系统挡住（目标窗口权限更高，或输入被拦截）",
                    "typed": typed,
                });
            }
        }
        gate.mark_own();
        typed += 1;

        // Check the owner between characters, not inside one: a fill that stops
        // mid-surrogate-pair would leave half a character behind.
        if index % 4 == 3 && taken_over(gate) {
            return json!({
                "ok": true,
                "method": "sendInput",
                "chars": typed,
                "rest": text.chars().skip(index + 1).collect::<String>(),
                "stoppedBy": "user",
                "waitedMs": waited,
                "note": format!("主人接手了，打了 {} / {} 个字就停手", typed, total),
            });
        }
    }
    json!({
        "ok": true,
        "method": "sendInput",
        "chars": typed,
        "rest": "",
        "stoppedBy": null,
        "waitedMs": waited,
    })
}

/// Whether this answer is a fill that stopped because the owner's hands came back.
///
/// A cut-short fill is neither a failure nor a finished fill. `chars` and `rest` say how much of the
/// line went in, `stoppedBy` says who ended it, and the read-back stays unset: "is the whole line in
/// the document" stopped being the question the moment the owner took the keyboard back.
fn interrupted(answer: &Value) -> bool {
    answer.get("stoppedBy").and_then(|v| v.as_str()) == Some("user")
}

/// Whether UIA's whole-value write may go into a document that already holds this.
///
/// `clear` is the caller saying the old text was going to be replaced anyway. Without it the only
/// safe document is an empty one: the value pattern has no "append", so writing over words that are
/// there would be a fill that ate them.
fn may_replace(clear: bool, before: &str) -> bool {
    clear || before.trim().is_empty()
}

/// Whether posted characters may be added on top of this text.
///
/// `WM_CHAR` goes in at the caret and deletes nothing: the old text stays and the line follows it.
/// An append asks for exactly that, and a replacing fill only gets it honestly over an empty
/// document, where adding and writing are the same thing. [`may_replace`] answers a different
/// question — the value pattern and the window message both write the whole document, so they are
/// allowed to overwrite. Posting is not, and growth alone cannot tell the two apart: 16 characters
/// onto 16 is the whole line by the count, with both copies still in the page.
fn may_append(clear: bool, before: &str) -> bool {
    !clear || before.trim().is_empty()
}

/// The window's own way to take the characters: UIA's value pattern.
///
/// Notepad on Win11 refuses posted `WM_CHAR`, and the real keys need the window in front. Its text
/// area does answer a value pattern, and that writes with the window behind everything else — the
/// one route that asks nothing of the owner's attention. Verified the way every other route is:
/// read the document back and say what is there, not what was sent.
fn set_value(win: &Win, text: &str, clear: bool, trail: &mut String) -> Option<Value> {
    let before = document_text(win)?;
    stage(trail, "valueIn", Some(&before));
    if !may_replace(clear, &before) {
        return None;
    }
    crate::hands::set_document_value(win, text)?;
    let after = document_text(win)?;
    stage(trail, "value", Some(&after));
    let landed = took(&before, &after, text, clear);
    Some(json!({
        "ok": true,
        "method": "uia",
        "chars": text.chars().count(),
        "verified": landed,
        "note": if landed {
            "字符经界面自动化写入，正文读回核实"
        } else {
            "界面自动化收下了，正文没变"
        },
    }))
}

/// The window's own message: `WM_SETTEXT` to the typing area, then `EM_SETMODIFY` so the app knows
/// the document changed.
///
/// Classic Notepad's page refuses UIA's value pattern, and Win11's throws away posted `WM_CHAR`; this
/// is the third way, measured on the CI runner's Notepad: the line goes in exactly, with the target
/// behind everything else and the foreground window untouched. It is a whole-document write like the
/// value pattern — same empty-document rule, same reason — and it carries one cost the others do not:
/// the app is not told the document changed. Notepad keeps saying `Untitled` and closes without
/// asking to save, so the characters can go quietly. `EM_SETMODIFY` is the attempt to say it, and the
/// title read afterwards reports whether the app believed it.
fn set_message_text(win: &Win, text: &str, clear: bool, trail: &mut String) -> Option<Value> {
    let before = document_text(win)?;
    stage(trail, "msgIn", Some(&before));
    if !may_replace(clear, &before) {
        return None;
    }
    let area = crate::hands::text_area_hwnd(win)?;
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let mut wrote = 0usize;
    unsafe {
        SendMessageTimeoutW(
            area,
            WM_SETTEXT,
            WPARAM(0),
            LPARAM(wide.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            MESSAGE_WAIT_MS,
            Some(&mut wrote),
        )
    };
    if wrote == 0 {
        return None;
    }
    let mut flagged = 0usize;
    unsafe {
        SendMessageTimeoutW(
            area,
            EM_SETMODIFY,
            WPARAM(1),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            MESSAGE_WAIT_MS,
            Some(&mut flagged),
        )
    };
    let after = document_text(win)?;
    stage(trail, "msg", Some(&after));
    let landed = took(&before, &after, text, clear);
    let dirty = crate::hands::title_now(win.hwnd).starts_with('*');
    Some(message_answer(landed, dirty, text))
}

/// The message write's answer, once the document and the title have been read back.
///
/// Two separate questions, and the owner needs both: whether the line is in the document, and whether
/// the app will keep it. A write that landed in a document nobody thinks changed is a line that
/// disappears at the first close without a prompt.
fn message_answer(landed: bool, dirty: bool, text: &str) -> Value {
    let note = match (landed, dirty) {
        (true, true) => "窗口消息写入，正文读回核实；标题已标脏，关窗会提示保存",
        (true, false) => "窗口消息写入，正文读回核实；但窗口不认这是改动，关窗不会提示保存",
        (false, _) => "窗口消息发出去了，正文没变",
    };
    json!({
        "ok": true,
        "method": "windowMessage",
        "chars": text.chars().count(),
        "verified": landed,
        "dirty": dirty,
        "note": note,
    })
}

fn fill(win: &Win, rect: RECT, text: &str, clear: bool, gate: &mut Gate) -> Value {
    let mut trail = String::new();
    // Read before the characters go in, not after: an IME that took them is the difference between
    // "the line is in there" and "the line plus somebody's pinyin is in there", and by the time the
    // answer comes back that difference is behind the same two reads.
    let read = ime_state(win);
    let ime = read.ime;
    let mut answer = fill_in(win, rect, text, clear, gate, &mut trail, ime);
    stage_word(&mut trail, "输入法", &format!("{}({})", ime.word(), read.detail));
    if let Some(map) = answer.as_object_mut() {
        map.insert("ime".to_string(), json!(ime.word()));
        map.insert("imeDetail".to_string(), json!(read.detail));
    }
    let answer = tagged(answer, &trail);
    // The reading this program still lacks came from a fill nobody asked the check to make: 12-22
    // 12:38, on the owner's own desk, with the input method on. A press is not the only way a fill
    // happens, so an unsettled one leaves its line in the same log — the next question about it does
    // not need the owner to press anything first.
    if let Some(line) = unsettled(&answer) {
        crate::selfcheck::keep(&line);
    }
    answer
}

/// The line an unsettled fill leaves in the readings log, or nothing when it settled.
///
/// Only the unsettled ones: a fill that read itself back exactly is already answered by the window,
/// and one line per ordinary fill would bury the reading this exists to keep. The line carries the
/// route, who stopped it, why, and the read-back chain — the input method's sentence is the tail of
/// that chain.
fn unsettled(answer: &Value) -> Option<String> {
    if answer.get("verified").and_then(|v| v.as_bool()) == Some(true) {
        return None;
    }
    let word = |key: &str| answer.get(key).and_then(|v| v.as_str()).unwrap_or("无");
    let stopped = match answer.get("stoppedBy").and_then(|v| v.as_str()) {
        Some(who) => format!(" 停手={who}"),
        None => String::new(),
    };
    Some(format!(
        "fill 没落定 路数={}{} 说明={} 读回链={}",
        word("method"),
        stopped,
        word("note"),
        word("readBack")
    ))
}

/// The fill itself, reading the document back on both sides of every route it tries.
///
/// One before-and-after pair cannot say which route wrote a character that should not be there: by
/// the time the answer comes back, everything that happened is behind the same two reads. So each
/// route hands its own reading to the trail, in the order it ran, and [`fill`] puts that line on
/// the answer whichever way it ends — a fill that died in a route names the reading it died after.
fn fill_in(
    win: &Win,
    rect: RECT,
    text: &str,
    clear: bool,
    gate: &mut Gate,
    trail: &mut String,
    ime: Ime,
) -> Value {
    // Clicking the element first is what gives the field focus for both paths.
    let x = (rect.left + rect.right) / 2;
    let y = (rect.top + rect.bottom) / 2;
    let focused = post_click(win, x, y, 1).is_some();
    let mut dropped = false;
    if focused {
        // What the document holds before the characters go in. A window whose text cannot be read
        // leaves nothing to compare against, and that answer stays the proposal it always was.
        let before = document_text(win);
        stage(trail, "before", before.as_deref());
        // Characters posted at the caret cannot take the old text with them. Over a written page the
        // route would leave that text in place and put the line after it, and the growth would read
        // back as the whole line — the second fill of 12-23 10:52 (`before=16 → post=32`) was called
        // a fill with both copies in the page. An unreadable document keeps its proposal: nothing is
        // known about what is in there, so nothing is overwritten and nothing is claimed.
        let free = before.as_deref().map_or(true, |before| may_append(clear, before));
        if !free {
            stage_word(trail, "post", "跳过(正文里已有字)");
        }
        if let Some(done) = free.then(|| post_text(win, text)).flatten() {
            let after = match &before {
                Some(_) => document_text(win),
                None => None,
            };
            stage(trail, "post", after.as_deref());
            match (&before, &after) {
                (Some(before), Some(after)) => match landed_chars(before, after, text) {
                    // The document moved by exactly the line: this is a fill that happened, not one
                    // that was delivered.
                    Landed::Whole => return verified(done, text.chars().count()),
                    // The frame took the characters and the document did not move — Win11's
                    // Notepad does exactly this with `WM_CHAR`. Same rule as above: go on to the
                    // real keys instead of calling the delivery a fill.
                    Landed::Nothing | Landed::Unread => dropped = true,
                    // Part of the line, or the line plus something else. Saying "it is in there"
                    // here is the false pass of 12-22 12:38, and typing the whole line again on top
                    // of what already landed would leave half a sentence behind three times over.
                    off => return off_by(done, off),
                },
                _ => return done,
            }
        }
    }
    // Posted characters are what Win11's Notepad throws away; its text area still answers a value
    // pattern, and that writes with the window behind the owner's own work. Only over an empty
    // document, and only when the read-back agrees: a write nobody can see is not a fill.
    if let Some(done) = set_value(win, text, clear, trail) {
        if done.get("verified").and_then(|v| v.as_bool()) == Some(true) {
            return done;
        }
        dropped = true;
    }
    // The value pattern is the pattern classic Notepad's page does not have. The window message writes
    // the same whole document through the control's own handle, under the same empty-document rule.
    if let Some(done) = set_message_text(win, text, clear, trail) {
        if done.get("verified").and_then(|v| v.as_bool()) == Some(true) {
            return done;
        }
        dropped = true;
    }
    // Nothing writes without the keys now, and the keys are keystrokes: a composing IME takes them
    // as its own input before the window sees a character — the six characters of 12-22 12:38. Stop
    // and say so instead of typing a line into somebody's pinyin; an IME in its Latin mode, or none
    // at all, is no reason to stop.
    if keys_are_the_imes_input(ime) {
        stage_word(trail, "停手", "输入法在转换中");
        return ime_stopped(dropped);
    }
    // Either the click or the characters were refused, or the document did not move: act for real.
    let clicked = real_click(win, x, y, 1, gate);
    if clicked.get("ok").and_then(|v| v.as_bool()) != Some(true) {
        return marked(clicked, dropped);
    }
    // What the document holds before the keys go in. The real keys are the route that finishes
    // the job, and "the keys were sent" is not the same answer as "the line is in the document".
    let typed_before = document_text(win);
    stage(trail, "keysIn", typed_before.as_deref());
    let typed = marked(real_text(win, text, clear, gate), dropped);
    if typed.get("ok").and_then(|v| v.as_bool()) != Some(true) {
        return typed;
    }
    // Stopped by the owner: the few characters that did go in already made the document grow, and
    // stamping that growth as a verified fill would be the same false pass this read-back exists to
    // stop — a line one word short of the acceptance, reported as done.
    if interrupted(&typed) {
        return typed;
    }
    match &typed_before {
        Some(before) => {
            let (seen, after) = wait_took(win, before, text, clear);
            stage(trail, "keys", after.as_deref());
            landed(typed, seen)
        }
        // A window whose text cannot be read stays the proposal it was: the keys went out, and
        // there is nothing to compare against.
        None => typed,
    }
}

/// Whether the characters are about to be typed into an input method that is composing.
///
/// Only `Composing` stops a fill: an IME in its own Latin mode passes keystrokes through as
/// characters, and a window with no IME has nothing to intercept them. A reading nobody could take
/// answers `Absent` and is not a reason to refuse — the same rule as [`ime_from`].
fn keys_are_the_imes_input(ime: Ime) -> bool {
    ime == Ime::Composing
}

/// The answer when the fill stopped because the window's input method was composing.
///
/// A stop, not a failure of the window: the background routes were tried and the document did not
/// move, and the only route left would have handed the characters to somebody's IME. `verified` is
/// false because nothing was written, and `stoppedBy` is `ime` rather than `user` — a bubble reading
/// this must not report a half-written line and must not blame the owner's hands.
fn ime_stopped(dropped: bool) -> Value {
    let lead = if dropped {
        "三条后台写入路都试过了，正文没动；"
    } else {
        ""
    };
    json!({
        "ok": true,
        "method": "none",
        "verified": false,
        "stoppedBy": "ime",
        "note": format!("{lead}这个窗口的输入法在转换中，真键会被它当成自己的输入，没往里打——先把输入法切到英文再让我填"),
    })
}

/// One reading of the document, appended to the fill's trail: the route or moment it belongs to and
/// how many characters the document held then.
///
/// Counts, never the owner's words: the trail exists to say which route the characters came from,
/// and a document's content is not this shell's to keep. A reading that could not be taken at all is
/// a `?`, which is an answer too — the routes after it are working blind.
fn stage(trail: &mut String, name: &str, seen: Option<&str>) {
    match seen {
        Some(text) => stage_word(trail, name, &text.chars().count().to_string()),
        None => stage_word(trail, name, "?"),
    }
}

/// A named reading on the trail, in words: counts for documents, the IME's mode for the layout.
fn stage_word(trail: &mut String, name: &str, word: &str) {
    if !trail.is_empty() {
        trail.push_str(" → ");
    }
    trail.push_str(name);
    trail.push('=');
    trail.push_str(word);
}

/// The fill's answer with the trail on it.
///
/// Every return path gets it, including the ones that gave up early: a fill that stopped in the
/// real-keys route is the one whose trail says what the document held when they started.
fn tagged(mut value: Value, trail: &str) -> Value {
    if let Some(map) = value.as_object_mut() {
        map.insert("readBack".to_string(), json!(trail));
    }
    value
}

/// How many characters the document gained, or `None` when it did not grow.
///
/// Counted in characters, not bytes: the line this types is Chinese, and a byte count would call a
/// document that took one character a document that took three.
fn grew_by(before: &str, after: &str) -> Option<usize> {
    let before = before.chars().count();
    let after = after.chars().count();
    (after > before).then(|| after - before)
}

/// What the document's growth says about the characters that were meant to go in.
///
/// Counting alone held while every route either wrote the whole line or nothing: a document that
/// grew had taken the fill. It does not hold on a machine with an input method in front of the
/// field — 12-22 12:38 read back 22 characters for a 16-character line and the answer still said the
/// line was in there. So the growth is compared with the line itself: only an exact match counts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Landed {
    /// Not one character more than before.
    Nothing,
    /// The line, whole.
    Whole,
    /// Fewer characters than the line.
    Short(usize),
    /// More than the line: something besides our own characters got in.
    Over(usize),
    /// The document could not be read, so nothing can be said about it.
    Unread,
}

/// The growth, named against the line that was meant to land.
fn landed_chars(before: &str, after: &str, text: &str) -> Landed {
    let want = text.chars().count();
    match grew_by(before, after) {
        None => Landed::Nothing,
        Some(grew) if grew == want => Landed::Whole,
        Some(grew) if grew < want => Landed::Short(want - grew),
        Some(grew) => Landed::Over(grew - want),
    }
}

/// The same question when the old text was deleted first, so the document may end shorter.
///
/// There the line being in the document is what its tail answers, and a shorter document is a
/// document that still could have taken it.
fn landed_shape(before: &str, after: &str, text: &str, clear: bool) -> Landed {
    if !clear {
        return landed_chars(before, after, text);
    }
    // Notepad's text carries its own line breaks; comparing tails should not hinge on which.
    let strip = |value: &str| value.trim_end().replace('\r', "");
    if strip(after).ends_with(&strip(text)) {
        Landed::Whole
    } else {
        Landed::Nothing
    }
}

/// The `postMessage` answer, now that the document has been read back.
fn verified(mut done: Value, grew: usize) -> Value {
    if let Some(map) = done.as_object_mut() {
        map.insert("verified".to_string(), json!(true));
        map.insert("grewBy".to_string(), json!(grew));
        map.insert(
            "note".to_string(),
            json!("字符已投递，正文读回核实：比投递前多了这么多字"),
        );
    }
    done
}

/// The `postMessage` answer when the document grew by something other than the line.
///
/// The characters went somewhere; the line did not arrive whole. Not a fill, and not one to build a
/// second attempt on top of: what is already in the document is the owner's page.
fn off_by(mut done: Value, seen: Landed) -> Value {
    // How far off, as a number beside the sentence: the bubble used to read only the sentence's
    // first half and say the words did not go in over a document that grew by the line plus six —
    // 12-22 12:38, where the line landed and the report called it a miss.
    if let Landed::Over(extra) = seen {
        if let Some(map) = done.as_object_mut() {
            map.insert("extra".to_string(), json!(extra));
        }
    }
    if let Some(map) = done.as_object_mut() {
        map.insert("verified".to_string(), json!(false));
        map.insert(
            "note".to_string(),
            json!(match seen {
                Landed::Short(miss) => format!("字符投递了，正文比这句话少 {miss} 个字符"),
                Landed::Over(extra) => {
                    format!("字符投递了，正文比这句话多 {extra} 个字符——别的字符也进去了")
                }
                _ => "字符投递了，正文没变".to_string(),
            }),
        );
    }
    done
}

/// What the document holds now, after the real keys typed the line.
///
/// `SendInput` only queues the keystrokes: the window reads them after the call returns, so the
/// first read can beat the text into the document. A few short waits let the window catch up, and
/// they cost nothing when the first read already agrees.
fn wait_took(win: &Win, before: &str, text: &str, clear: bool) -> (Landed, Option<String>) {
    let mut last = None;
    let mut seen = Landed::Unread;
    for attempt in 0..4 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(60));
        }
        last = document_text(win);
        seen = match last.as_deref() {
            Some(after) => landed_shape(before, after, text, clear),
            None => Landed::Unread,
        };
        if seen == Landed::Whole {
            break;
        }
    }
    (seen, last)
}

/// Whether the typed characters are in the document, whole.
///
/// Without `clear` a document that grew by more or fewer characters than the line is not a fill:
/// under an input method the extra characters are exactly what 12-22 could not explain. With `clear`
/// the old text is deleted first and the document may well end up shorter, so there the question is
/// whether the line itself is in it, which the tail answers.
fn took(before: &str, after: &str, text: &str, clear: bool) -> bool {
    landed_shape(before, after, text, clear) == Landed::Whole
}

/// The real-key answer, now that the document has been read back.
fn landed(mut done: Value, seen: Landed) -> Value {
    // The same number on the keys' answer: whichever route delivered the line, a reader that is not
    // allowed to parse Chinese needs the count to say «in there, plus six» instead of «not in there».
    if let Landed::Over(extra) = seen {
        if let Some(map) = done.as_object_mut() {
            map.insert("extra".to_string(), json!(extra));
        }
    }
    if let Some(map) = done.as_object_mut() {
        map.insert("verified".to_string(), json!(seen == Landed::Whole));
        map.insert(
            "note".to_string(),
            json!(match seen {
                Landed::Whole => "真键鼠打完，正文已读回核实：那行字在里面".to_string(),
                Landed::Nothing => {
                    "真键鼠打完了，正文和打之前一样——这个窗口没吃进去".to_string()
                }
                Landed::Short(miss) => {
                    format!("真键鼠打完了，正文比这句话少 {miss} 个字符——只进去了一部分")
                }
                Landed::Over(extra) => {
                    format!("真键鼠打完了，正文比这句话多 {extra} 个字符——别的字符也进去了")
                }
                Landed::Unread => "真键鼠打完了，正文读不回来，没法核对".to_string(),
            }),
        );
    }
    done
}

/// Say why the real keys are being asked for, when the background route reported success and the
/// document disagreed.
///
/// What comes back is the real-input answer (`needsFront` almost always), and this adds the reason:
/// not "the hands are shy" but "this window dropped what was posted".
fn marked(mut value: Value, dropped: bool) -> Value {
    if !dropped {
        return value;
    }
    if let Some(map) = value.as_object_mut() {
        map.insert("postDropped".to_string(), json!(true));
        let why = map
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        map.insert(
            "error".to_string(),
            json!(format!("后台投递被这个窗口丢了（Win11 记事本不吃 WM_CHAR）；{}", why)),
        );
    }
    value
}

/// Entry point from the hands' dispatch. `name` is `"click"` or `"fill"`.
pub fn run(name: &str, command: &Value, steps: &mut Steps) -> Value {
    let win = match resolve(command) {
        Ok(win) => win,
        Err(error) => return error,
    };

    let before = steps.before(&win);
    let action = if name == "click" { "click" } else { "fill" };

    let rect = match rect_for(&win, command) {
        Ok(rect) => rect,
        Err(error) => {
            let mut out = error;
            steps.attach(
                &mut out,
                action,
                &win,
                before,
                crate::runner::ShotTaken::missing("not_acted"),
            );
            return out;
        }
    };

    let mut gate = Gate::new();
    gate.mark_own();
    let mut out = if name == "click" {
        let clicks = command.get("clicks").and_then(|v| v.as_u64()).unwrap_or(1).clamp(1, 3) as u32;
        click(&win, rect, clicks, &mut gate)
    } else {
        let text = command.get("value").and_then(|v| v.as_str()).unwrap_or("");
        if text.is_empty() {
            json!({ "ok": false, "error": "没有要填的文字（fill 要 value）" })
        } else {
            let clear = command.get("clear").and_then(|v| v.as_bool()).unwrap_or(true);
            fill(&win, rect, text, clear, &mut gate)
        }
    };

    let acted = out.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let after = if acted {
        steps.after(&win)
    } else {
        crate::runner::ShotTaken::missing("not_acted")
    };
    steps.attach(&mut out, action, &win, before, after);
    out
}

/// Where to act, as a screen rect: `at: [x, y, w, h]` in window coordinates
/// when the caller already knows the spot, otherwise the element `text` names.
fn rect_for(win: &Win, command: &Value) -> Result<RECT, Value> {
    if let Some(at) = command.get("at").and_then(|v| v.as_array()) {
        let num = |index: usize, fallback: i64| {
            at.get(index).and_then(|v| v.as_i64()).unwrap_or(fallback)
        };
        let x = num(0, 0) as i32;
        let y = num(1, 0) as i32;
        let w = num(2, 1).max(1) as i32;
        let h = num(3, 1).max(1) as i32;
        return Ok(RECT {
            left: win.rect.left + x,
            top: win.rect.top + y,
            right: win.rect.left + x + w,
            bottom: win.rect.top + y + h,
        });
    }
    let want = command.get("text").and_then(|v| v.as_str()).unwrap_or("");
    if want.is_empty() {
        return Err(json!({ "ok": false, "error": "没说要动哪里：给 text 找元素，或给 at 给坐标" }));
    }
    locate(win, want)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_client_point_packs_y_above_x() {
        assert_eq!(client_lparam(10, 20), LPARAM(0x0014_000A));
        assert_eq!(client_lparam(-1, -1), LPARAM(0xFFFF_FFFFu32 as isize));
    }

    #[test]
    fn a_posted_line_never_calls_itself_landed() {
        for at_the_area in [true, false] {
            let word = post_note(at_the_area);
            assert!(word.contains("是否生效"), "{word}");
            assert!(!word.contains("核实"), "{word}");
        }
        assert_ne!(post_note(true), post_note(false));
    }

    #[test]
    fn posted_characters_do_not_land_on_a_page_that_is_already_written() {
        // 空的（或只有空白）页面：接上去与写进去是同一件事
        assert!(may_append(true, ""));
        assert!(may_append(true, " \r\n\t "));
        // 说了 append 的调用方本来就要接在后面
        assert!(may_append(false, "Tako 到 Windows 了"));
        // 说了清空的调用方：页面里已经有字，投递只会接在后面
        assert!(!may_append(true, "Tako 到 Windows 了"));
        // 光看增长量分辨不出这件事——这正是这道守卫存在的理由
        assert_eq!(
            landed_chars("Tako 到 Windows 了", "Tako 到 Windows 了Tako 到 Windows 了", "Tako 到 Windows 了"),
            Landed::Whole
        );
    }

    #[test]
    fn a_virtual_axis_maps_both_ends_to_the_full_range() {
        assert_eq!(absolute_axis(0, 0, 1920), 0);
        assert_eq!(absolute_axis(1920, 0, 1920), 65535);
        assert_eq!(absolute_axis(960, 0, 1920), 32768);
        // A second display to the left of the primary: origin is negative.
        assert_eq!(absolute_axis(-1920, -1920, 3840), 0);
    }

    #[test]
    fn a_fill_does_not_stop_on_its_own_keys() {
        // 最后一发是我们自己的键：空闲是 0 ms，但主人没回来，不能停
        assert!(!owner_back(0, true));
        // 主人真的动了：0 ms 前有别人的输入，停
        assert!(owner_back(0, false));
        assert!(owner_back(299, false));
        // 没有人碰过：一直打到最后一个字
        assert!(!owner_back(299, true));
        assert!(!owner_back(300, false));
    }

    #[test]
    fn our_own_send_is_not_the_owner() {
        // 我们刚发完，系统记录到的那一条就是自己：等待照旧从自己的发送算起
        assert_eq!(own_excluded(200, 200, 120), 200);
        assert!(!owner_input(200, 200, 120));
        // 自己发完 5 ms 后有人动了键盘：那一条是主人的
        assert!(owner_input(5, 200, 120));
    }

    #[test]
    fn input_newer_than_our_own_send_is_the_owners() {
        // 用户在我们发送后 5 ms 动了：真实空闲按 5 ms 算
        assert_eq!(own_excluded(5, 200, 120), 5);
        // 最后一次输入就是自己那一发：按自己发完到现在算
        assert_eq!(own_excluded(200, 200, 120), 200);
        // 记录到的输入比自己的发送还旧：仍按自己的发送算，不虚报空闲
        assert_eq!(own_excluded(250, 200, 120), 200);
    }

    #[test]
    fn a_zero_span_axis_does_not_divide_by_zero() {
        assert_eq!(absolute_axis(100, 0, 0), 0);
    }

    #[test]
    fn a_document_that_did_not_grow_did_not_take_the_text() {
        // Win11 记事本收下 WM_CHAR 又丢掉：正文一字未动，这时不能算填进去了
        assert_eq!(grew_by("正文", "正文"), None);
        assert_eq!(grew_by("正文", "正文Tako 到 Windows 了"), Some(16));
        // 按字算不按字节：这 16 个字符里有 4 个不是 ASCII
        assert_eq!(grew_by("", "Tako 到 Windows 了"), Some(16));
        assert_eq!(grew_by("", ""), None);
    }

    #[test]
    fn a_cleared_document_is_judged_by_its_tail_not_its_length() {
        // 清空后打一行：正文比原来短，但字确实进去了
        assert!(took(
            "一段早就写在那里的旧正文，比这一行长得多",
            "Tako 到 Windows 了",
            "Tako 到 Windows 了",
            true
        ));
        assert!(!took("旧正文", "旧正文", "Tako 到 Windows 了", true));
        // 不清空时只看有没有长，caret 停在正文中间也一样算
        assert!(took(
            "头尾",
            "头Tako 到 Windows 了尾",
            "Tako 到 Windows 了",
            false
        ));
        assert!(!took("头尾", "头尾", "Tako 到 Windows 了", false));
    }

    #[test]
    fn a_real_typing_that_did_not_land_says_so() {
        let answer = landed(json!({ "ok": true, "method": "sendInput" }), Landed::Nothing);
        assert_eq!(answer.get("verified").and_then(|v| v.as_bool()), Some(false));
        let note = answer.get("note").and_then(|v| v.as_str()).unwrap_or("");
        assert!(note.contains("没吃进去"), "{note}");
        let good = landed(json!({ "ok": true }), Landed::Whole);
        assert_eq!(good.get("verified").and_then(|v| v.as_bool()), Some(true));
    }

    #[test]
    fn a_document_that_grew_more_than_the_line_is_not_a_fill() {
        // 12-22 12:38 主人那台：16 个字符的一句话，正文读回 22 个（前面多出 6 个）。
        // 只比长相的老判据放行了；问「多出来的就是这句话吗」才拦得住。
        let line = "Tako 到 Windows 了";
        let dirty = format!("wa'j'a{line}");
        assert_eq!(landed_chars("", line, line), Landed::Whole);
        assert_eq!(landed_chars("", &dirty, line), Landed::Over(6));
        assert_eq!(landed_chars("", "Tako 到", line), Landed::Short(10));
        assert_eq!(landed_chars("", "", line), Landed::Nothing);
        assert_eq!(grew_by("", &dirty), Some(22));
        assert!(!took("", &dirty, line, false));
        // 两遍的正文同样不是「刚好多一句话」：从空文档起读回 32 个，比一句话多 16 个。
        // 反过来，正文里已经有一遍、又接上第二遍，增长正好是一句话——那仍然算这一次填进去了。
        assert_eq!(landed_chars("", &format!("{line}{line}"), line), Landed::Over(16));
        assert_eq!(landed_chars(line, &format!("{line}{line}"), line), Landed::Whole);
    }

    #[test]
    fn a_line_that_landed_off_by_a_few_characters_says_how_many() {
        let over = landed(json!({ "ok": true, "method": "sendInput" }), Landed::Over(6));
        assert_eq!(over.get("verified").and_then(|v| v.as_bool()), Some(false));
        let note = over.get("note").and_then(|v| v.as_str()).unwrap_or("");
        assert!(note.contains("多 6 个"), "{note}");
        assert_eq!(over.get("extra").and_then(|v| v.as_u64()), Some(6));
        let short = landed(json!({ "ok": true }), Landed::Short(10));
        let note = short.get("note").and_then(|v| v.as_str()).unwrap_or("");
        assert!(note.contains("少 10 个"), "{note}");
        // 投递那条路也要说清楚多出来的字，而不是「核实通过」
        let posted = off_by(json!({ "ok": true, "method": "postMessage" }), Landed::Over(6));
        assert_eq!(posted.get("verified").and_then(|v| v.as_bool()), Some(false));
        let note = posted.get("note").and_then(|v| v.as_str()).unwrap_or("");
        assert!(note.contains("多 6 个"), "{note}");
        // 多出来几个是一个数，不只是一句话里的一段：气泡要据此说「这行进去了」，而不是照着
        // 句子的前半截说「字没进去」——12-22 12:38 就是这个错报。
        assert_eq!(posted.get("extra").and_then(|v| v.as_u64()), Some(6));
        assert!(short.get("extra").is_none(), "少字的那一边没有多出来的字");
        // 读不回来的正文不冒充核实
        let unread = landed(json!({ "ok": true }), Landed::Unread);
        assert_eq!(unread.get("verified").and_then(|v| v.as_bool()), Some(false));
    }

    #[test]
    fn a_fill_the_owner_cut_short_is_not_a_finished_fill() {
        // 主人中途接手：答案带 stoppedBy，说明这一行没打完，于是不套读回、不标「填进去了」
        assert!(interrupted(&json!({
            "ok": true,
            "method": "sendInput",
            "chars": 4,
            "rest": " 到 Windows 了",
            "stoppedBy": "user",
        })));
        // 打完了的答案不走这条分支
        assert!(!interrupted(&json!({ "ok": true, "chars": 16, "stoppedBy": null })));
        assert!(!interrupted(&json!({ "ok": true, "chars": 16 })));
        assert!(!interrupted(&json!({ "ok": false, "error": "不行" })));
    }

    #[test]
    fn a_dropped_post_says_why_the_real_keys_are_asked_for() {
        let answer = marked(
            json!({
                "ok": false,
                "needsFront": true,
                "why": "not_front",
                "error": "这一步后台做不了：要真键鼠，notepad 不在前台",
            }),
            true,
        );
        assert_eq!(
            answer.get("postDropped").and_then(|v| v.as_bool()),
            Some(true)
        );
        let error = answer.get("error").and_then(|v| v.as_str()).unwrap_or("");
        assert!(error.contains("WM_CHAR"), "{error}");
        assert!(error.contains("notepad 不在前台"), "{error}");
        // 没被丢的时候原样返回，不往答案里塞假线索
        let plain = json!({ "ok": true });
        assert_eq!(marked(plain.clone(), false), plain);
    }

    #[test]
    fn a_value_write_replaces_an_empty_document_and_nothing_else() {
        assert!(may_replace(false, ""));
        // 记事本的空白文档读出来常带一个换行：空白不等于空
        assert!(may_replace(false, " \r\n\t "));
        // 有主人的字就不写：值模式没有「追加」，写进去就是替换
        assert!(!may_replace(false, "主人的一行"));
        // 说了 clear 的调用方本来就要换掉旧内容
        assert!(may_replace(true, "主人的一行"));
    }

    #[test]
    fn a_write_the_app_did_not_notice_says_so() {
        // 正文里有了，但标题不带 *：这行字关窗时会被悄悄丢掉。两件事分开说，别合成一个 ok
        let answer = message_answer(true, false, "Tako 到 Windows 了");
        assert_eq!(answer.get("verified").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(answer.get("dirty").and_then(|v| v.as_bool()), Some(false));
        let note = answer.get("note").and_then(|v| v.as_str()).unwrap_or("");
        assert!(note.contains("不认"), "{note}");

        // EM_SETMODIFY 被认下来：标题带了 *，这条写算数
        let good = message_answer(true, true, "Tako 到 Windows 了");
        assert_eq!(good.get("dirty").and_then(|v| v.as_bool()), Some(true));
        let note = good.get("note").and_then(|v| v.as_str()).unwrap_or("");
        assert!(note.contains("提示保存"), "{note}");

        // 没写进去的，标脏与否都不是重点，别拿它冒充核实
        let miss = message_answer(false, false, "Tako 到 Windows 了");
        assert_eq!(miss.get("verified").and_then(|v| v.as_bool()), Some(false));
        let note = miss.get("note").and_then(|v| v.as_str()).unwrap_or("");
        assert!(note.contains("没变"), "{note}");
    }

    #[test]
    fn the_trail_reads_as_the_order_the_routes_ran_in() {
        // 一条路一个读数，按跑的顺序接起来：多了的字落在这条链的哪一段，一眼看得出来
        let mut trail = String::new();
        stage(&mut trail, "before", Some(""));
        stage(&mut trail, "post", Some("Tako 到 Windows 了"));
        stage(&mut trail, "valueIn", Some("wa'j'a"));
        assert_eq!(trail, "before=0 → post=16 → valueIn=6");
    }

    #[test]
    fn a_reading_that_could_not_be_taken_is_a_question_mark() {
        // 读不到不是 0：把读不到的窗口记成空白，正是「以为清空了其实没有」的那类错
        let mut trail = String::new();
        stage(&mut trail, "before", None);
        stage(&mut trail, "post", Some("两句\r\n"));
        assert_eq!(trail, "before=? → post=4");
    }

    #[test]
    fn the_trail_counts_characters_not_bytes() {
        let mut trail = String::new();
        stage(&mut trail, "keys", Some("Tako 到 Windows 了"));
        assert_eq!(trail, "keys=16");
    }

    #[test]
    fn every_answer_carries_the_trail_even_when_it_is_empty() {
        // 一条路都没走到（比如点都没点上）也要带上这个键：答案的形状不该随成败变
        let answer = tagged(json!({ "ok": false, "error": "不动" }), "");
        assert_eq!(answer.get("readBack").and_then(|v| v.as_str()), Some(""));
        let answer = tagged(json!({ "ok": true }), "before=0 → keys=16");
        assert_eq!(
            answer.get("readBack").and_then(|v| v.as_str()),
            Some("before=0 → keys=16")
        );
        // 原来的键不动
        assert_eq!(answer.get("ok").and_then(|v| v.as_bool()), Some(true));
    }

    #[test]
    fn only_a_composing_ime_on_a_far_east_layout_takes_the_characters() {
        // 12-22 12:38 的那台机器：中文（PRC）布局、输入上下文在、停在中文档
        assert_eq!(ime_from(0x0804, true, IME_CMODE_NATIVE), Ime::Composing);
        // 同一个输入法按到英文档：字和标点都原样进去，不该报「转换中」
        assert_eq!(ime_from(0x0804, true, 0), Ime::Direct);
        // 布局是中文但窗口不给输入上下文：读不到就当没有，不用一次没读成的猜想去改填字的路
        assert_eq!(ime_from(0x0804, false, IME_CMODE_NATIVE), Ime::Absent);
        // 英语布局上有上下文也接不走这几个字——跑测机上就是这一档
        assert_eq!(ime_from(0x0409, true, IME_CMODE_NATIVE), Ime::Absent);
        assert_eq!(Ime::Composing.word(), "转换中");
    }

    #[test]
    fn a_flat_no_says_which_desk_it_was() {
        // 跑测机：英语布局，问都不到输入法那一层
        let english = ime_detail(0x0409, true, Some(IME_CMODE_NATIVE));
        assert_eq!(english, "布局=0x0409，不是远东布局");
        // 12:38 那台若走这一档：中文布局，窗口却不给输入上下文——那 6 个字只能来自别处
        let no_context = ime_detail(0x0804, false, None);
        assert_eq!(no_context, "布局=0x0804，窗口不给输入上下文");
        // 上下文在手、停在中文档：这才是「转换中」那一档，读数要能对上
        let composing = ime_detail(0x0804, true, Some(IME_CMODE_NATIVE));
        assert_eq!(composing, "布局=0x0804，转换=0x0001");
        // 上下文在手、状态读不出：既不冒充转换中，也不冒充英文档
        assert_eq!(
            ime_detail(0x0804, true, None),
            "布局=0x0804，上下文在手但读不出状态"
        );
        // 三档「无」各说各的，日志里不会读成同一句话
        let mut said = vec![english, no_context];
        said.push(ime_detail(0x0804, true, None));
        said.sort();
        said.dedup();
        assert_eq!(said.len(), 3, "{said:?}");
    }

    #[test]
    fn the_ime_reading_is_the_last_link_of_the_trail() {
        let mut trail = String::new();
        stage(&mut trail, "before", Some(""));
        stage(&mut trail, "keys", Some("Tako 到 Windows 了"));
        stage_word(&mut trail, "输入法", Ime::Composing.word());
        assert_eq!(trail, "before=0 → keys=16 → 输入法=转换中");
        // 一条路都没走成的答案，输入法那一段照样在
        let mut alone = String::new();
        stage_word(&mut alone, "输入法", Ime::Absent.word());
        assert_eq!(alone, "输入法=无");
    }

    #[test]
    fn only_a_composing_input_method_stops_the_keys() {
        // 停在中文档：真键会被它当成自己的输入，这是 12:38 那 6 个字的来路
        assert!(keys_are_the_imes_input(Ime::Composing));
        // 同一个输入法按到英文档：按键原样成字，没有理由停手
        assert!(!keys_are_the_imes_input(Ime::Direct));
        // 没有输入法，或者读数没取到：都不许拿一次没读成的猜想去改填字的路
        assert!(!keys_are_the_imes_input(Ime::Absent));
    }

    #[test]
    fn a_fill_that_stopped_at_the_input_method_is_not_a_fill() {
        let stopped = ime_stopped(true);
        assert_eq!(stopped.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(
            stopped.get("verified").and_then(|v| v.as_bool()),
            Some(false)
        );
        // 「不是我替主人按的、也不是窗口不吃」，是输入法在转换中
        assert_eq!(stopped.get("stoppedBy").and_then(|v| v.as_str()), Some("ime"));
        assert_eq!(stopped.get("method").and_then(|v| v.as_str()), Some("none"));
        let note = stopped.get("note").and_then(|v| v.as_str()).unwrap_or("");
        assert!(note.starts_with("三条后台写入路"), "{note}");
        assert!(note.contains("转换中"), "{note}");
        // 连点都没点上时不该顺口说「三条后台路都试过了」
        let early = ime_stopped(false);
        let note = early.get("note").and_then(|v| v.as_str()).unwrap_or("");
        assert!(!note.starts_with("三条后台"), "{note}");
        assert!(note.contains("转换中"), "{note}");
    }

    #[test]
    fn a_fill_that_settled_leaves_nothing_in_the_log() {
        // 读回核实过的那一遍已经由窗口自己答了；每填一次都记一行会把要找的那句埋掉
        let done = tagged(verified(json!({ "ok": true, "method": "uia" }), 16), "before=0");
        assert!(unsettled(&done).is_none());
    }

    #[test]
    fn an_unsettled_fill_leaves_its_route_and_its_chain_in_the_log() {
        // 12:38 那次的形状：多出来 6 个字符，而且不是自检按的
        let over = tagged(
            off_by(json!({ "ok": true, "method": "sendInput" }), Landed::Over(6)),
            "before=16 → post=22",
        );
        let line = unsettled(&over).expect("没落定的那一遍要留一行");
        assert!(line.starts_with("fill 没落定 路数=sendInput"), "{line}");
        assert!(line.contains("多 6 个字符"), "{line}");
        assert!(line.contains("读回链=before=16 → post=22"), "{line}");
        // 停在输入法上的那一遍：路数是 none，停手的原因也一并留下
        let stopped = tagged(ime_stopped(false), "before=0");
        let line = unsettled(&stopped).expect("停手的那一遍要留一行");
        assert!(line.contains("路数=none 停手=ime"), "{line}");
        assert!(line.contains("转换中"), "{line}");
    }
}
