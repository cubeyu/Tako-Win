//! One press from the tray, and the hands answer for themselves.
//!
//! 0.4.x asks for three things on a real desktop: a ring on the right spot, a click that lands, a
//! line that reaches the field. Until now the only way to ask was to say something and let the model
//! decide to use the hands — so a missing provider, a bad key or a model that would rather explain
//! itself held the whole check hostage. None of that is a property of the hands.
//!
//! This asks the same three questions with nothing between the question and the hands: find Notepad,
//! ring its own text area, click it, fill one line, and say in the bubble which of the three worked.
//! It goes through `reach::run` and `ink::show`, the same two the brain's commands go through — a
//! check on a private path would prove nothing about the path that matters.
//!
//! What it will not do: clear what the window already holds — `clear` is only ever asked for a body
//! that is exactly this check's own line, so an unsaved Notepad is never emptied — press any send
//! key, or take the foreground by itself. The pointer is only touched
//! on `reach.rs`'s own terms: background `PostMessage` first, the real input path only when that is
//! refused and the owner has left the mouse and keyboard alone.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tauri::AppHandle;

use crate::hands::{document_text, enumerate, locate_document, Steps, Win};
use crate::ink;

/// Where a run's transcript goes, so it outlives the bubble that says the verdict.
///
/// A press from the tray has no console: `windows_subsystem = "windows"` leaves the process with
/// nowhere for stderr to land, and the bubble is one sentence that leaves after a few seconds. The
/// reading the next question needs — the window it settled on, the fill's read-back chain, what the
/// input method was doing — has to survive both, and `%LOCALAPPDATA%` is already this program's own
/// data. The address is short enough to paste into Explorer's bar.
const LOG_HINT: &str = r"%LOCALAPPDATA%\Tako\selfcheck.log";

/// Say it in both places: stderr for the CI job that reads the run live, the log for a press made
/// from the tray.
macro_rules! note {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        eprintln!("{line}");
        log_line(&line);
    }};
}

/// The line the check types: short, harmless, and unmistakable in the window afterwards.
pub(crate) const LINE: &str = "Tako 到 Windows 了";

/// How long to wait for a Notepad this check started itself.
const LAUNCH_WAIT_MS: u64 = 4000;

/// Between looks while that Notepad comes up.
const LAUNCH_STEP_MS: u64 = 250;

/// How long the check waits for the owner to put Notepad back in front before the fill step.
///
/// The press that starts the check is what takes the front away from Notepad, and the fill's
/// real-key route only acts on a window that is already in front. Waiting here is the difference
/// between failing on the button press and failing on the hands.
const FRONT_WAIT_MS: u64 = 6000;

/// How long the Notepad this check started stays on screen after the second fill's line is printed.
///
/// The CI job reads that line and takes its picture of the filled document; this is the window it
/// has to do that in. On the owner's desktop it is a second of a temp window, nothing more.
const NOTEPAD_SHOT_MS: u64 = 900;

/// Which window counts as Notepad, in the order tried: the title first (a Chinese Windows calls it
/// 「无标题 - 记事本」), then the executable name, which is `notepad` on every Windows.
const KEYS: [&str; 2] = ["记事本", "notepad"];

/// How long the probe child gets to answer. It starts, asks for the name and leaves; the wait is
/// for Windows starting a process, not for anything the child does with a window.
const PROBE_WAIT_MS: u64 = 8000;

/// What asking the probe child came to.
///
/// The three kinds of "no answer" used to share one `None`, and the bubble had to hedge across them
/// («8000 ms 内没退（或起不来）»). On a real Windows the difference is what the owner would chase: a
/// child that will not start is a different thing from one that hangs. So each is carried as itself.
enum Asking {
    /// It left with this code.
    Code(i32),
    /// It never started, with the reason the system gave.
    NeverStarted(String),
    /// It was still running when the wait ran out, and was stopped.
    TooSlow,
}

/// Whether a check is walking right now. The tray can be clicked again while the first one is still
/// waiting out Notepad, and two threads looking for the same window to click would fight over it.
static BUSY: AtomicBool = AtomicBool::new(false);

/// Take the one slot; false when someone else holds it.
fn begin() -> bool {
    BUSY
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
}

fn end() {
    BUSY.store(false, Ordering::Release);
}

/// Run the check once. Called from a thread of its own, never from the polling thread.
pub(crate) fn run(app: &AppHandle, steps: &mut Steps) {
    if !begin() {
        return say(app, "上一次还在走，等它说完再按");
    }
    walk(app, steps);
    end();
}

/// The check itself, so the slot is given back however it ends.
fn walk(app: &AppHandle, steps: &mut Steps) {
    // The one question here that is not about the hands. A second double-click should step aside,
    // and asking that took two hands and two eyes on the tray until now: the check starts a child
    // of this same program and reads what it leaves with.
    log_line("");
    note!("=== {} ===", now_text());
    let alone = ask_alone();
    note!("Tako self-check: 单实例{}", alone_line(&alone));
    let Picked { win, started } = match notepad() {
        Ok(it) => it,
        Err(line) => return say(app, &line),
    };
    // Which window it settled on, before asking it anything: "no typing area" reads very
    // differently for the Notepad the owner had open and for a 1x1 helper window of the same
    // process, and the log has to say which one it was looking at.
    note!(
        "Tako self-check: 记事本 hwnd={} app={} title={:?} {}x{}",
        win.hwnd.0 as isize,
        win.app,
        win.title,
        win.rect.right - win.rect.left,
        win.rect.bottom - win.rect.top
    );
    let area = match locate_document(&win) {
        Ok(rect) => rect,
        Err(error) => return say(app, &format!("手这次没出去：{}", reason(&error))),
    };

    // The ring goes up first: the click below is the one it marked, not a second guess at the same
    // rect. `ink::show` answers false when there is no window to draw in, and that is the answer the
    // bubble repeats rather than a mark nobody can see.
    let typed_before = document_text(&win);
    say_body(&typed_before, "填之前");
    let ringed = ink::show(ink::Rect {
        x: area.left,
        y: area.top,
        w: area.right - area.left,
        h: area.bottom - area.top,
    });

    // `show` answers "queued", not "there". Give the paint its moment on the UI thread, then ask
    // the window about itself: from here on the sentence is about a window that exists, not about
    // a call that returned true.
    std::thread::sleep(Duration::from_millis(120));
    if let Some(shot) = ink::last_shown() {
        // The age is the point of this line: a shot from six seconds ago is the previous mark's, and
        // printing its size as if it were this one's would make a ring nobody saw look reported.
        note!(
            "Tako self-check: 墨圈 {}x{} @ ({}, {}) visible={} 上屏 {} ms 前",
            shot.w,
            shot.h,
            shot.x,
            shot.y,
            shot.visible,
            shot.at.elapsed().as_millis()
        );
        // The ring also promises the pointer goes through it. That promise has only ever been the
        // flag `set_ignore_cursor_events` sets; this asks the desktop while the ring is up: which
        // process owns the topmost window at the ring's own centre? Ours means the ring took the
        // point, and the control it just named would receive no click from anyone standing there.
        // The size of the answer is why it goes to the log and not to the bubble: a ring that
        // covers its target would have to fail the click below anyway, and that one has a sentence.
        let cx = shot.x + shot.w / 2;
        let cy = shot.y + shot.h / 2;
        let under = top_pid_at(cx, cy);
        note!(
            "Tako self-check: 墨圈不挡手 {}（圈心 ({}, {}) 落在 pid={:?}，自己是 {}）",
            through_word(under, std::process::id()),
            cx,
            cy,
            under,
            std::process::id()
        );
    }

    // Window coordinates, the way `reach` reads `at`: the same rect that was rung.
    let at = [
        area.left - win.rect.left,
        area.top - win.rect.top,
        area.right - area.left,
        area.bottom - area.top,
    ];
    let id = win.id().to_string();
    let click = crate::reach::run(
        "click",
        &json!({ "command": "click", "window": id, "at": at, "clicks": 1 }),
        steps,
    );
    // The window that is open is usually the owner's own document — the thing they were writing
    // when the octopus was asked to try its hands. `clear: false` keeps it from being emptied, which
    // is not the same as keeping it untouched: a line appended here dirties their file, and one save
    // afterwards writes the line into it. The ring and the click cost nothing and prove two of the
    // three steps, so they stand; the typing does not happen at all.
    //
    // One exception: a line this check typed itself on an earlier run. Win11's Notepad restores the
    // tabs it had last time, dirty buffer and all, so the file this check opens can come back holding
    // its own sixteen characters and nothing else. Calling that "your words" stopped the next check
    // before its third step every single time. Ours is ours: it gets emptied and written again.
    let leftover = clear_first(&typed_before);
    if let Some(words) = typed_before.as_deref().map(str::trim).filter(|it| !it.is_empty()) {
        if !ours(words) {
            return say(app, &not_ours(words.chars().count()));
        }
        note!("Tako self-check: 记事本里是上一轮自己留下的那行，清掉再来一遍");
    }
    // Not a gate any more: `fill` tries the window's own value pattern first, and that writes
    // with the window behind everything else. Waiting in front of it turned the one route that
    // asks nothing of the owner's attention into the same wall as the real keys; the wait stays
    // as a courtesy to that last route, and `fill` is the one that says whether it could act.
    let _ = crate::reach::wait_front(&win, FRONT_WAIT_MS);
    let fill = crate::reach::run(
        "fill",
        &json!({ "command": "fill", "window": id, "at": at, "value": LINE, "clear": leftover }),
        steps,
    );
    // Which route wrote the characters, and what the document held before and after each one.
    // `fill`'s trail is the only place the answer exists: the two reads below are taken after every
    // route has already run, so they can say what is in the document and never who put it there.
    note!(
        "Tako self-check: fill 路数={} 读回链={} 说明={}",
        fill.get("method").and_then(|v| v.as_str()).unwrap_or("无"),
        fill.get("readBack").and_then(|v| v.as_str()).unwrap_or("无"),
        fill.get("note").and_then(|v| v.as_str()).unwrap_or(""),
    );
    // Whether the sentence is in the document now. `fill` reads the document back itself and puts
    // that answer in `verified`; believing a bare `ok` is what let a dropped fill stay green for
    // months, and reading it a second time here is what lets the two answers disagree.
    let typed_after = document_text(&win);
    say_body(&typed_after, "填之后");
    let landed = landed(&fill, &typed_before, &typed_after);
    // Asked before the ring's own line is printed, not after: the CI job stops this process as
    // soon as it reads `墨圈已收`, and a question asked in the last half second never reaches the
    // log. The ring's line is the check's own full stop; everything the check has to say belongs
    // ahead of it.
    // A second write of the same line, with nothing cleared. By now the document holds this check's
    // own sixteen characters, so this is the case `fill` has to refuse rather than append to — and
    // the case worth a line of its own, because it is also the shape of the one open question on the
    // owner's machine: a body that came back six characters longer than the sixteen typed here. If a
    // second call cannot add anything to text that is already there, a doubled line cannot have come
    // from `fill` at all, and the next real run has one less explanation to weigh.
    let again = crate::reach::run(
        "fill",
        &json!({ "command": "fill", "window": win.id().to_string(), "at": at, "value": LINE, "clear": false }),
        steps,
    );
    note!(
        "Tako self-check: 再填一次 ok={} 路数={} 读回链={} 说明={}",
        again.get("ok").and_then(|v| v.as_bool()).unwrap_or(false),
        again.get("method").and_then(|v| v.as_str()).unwrap_or("无"),
        again.get("readBack").and_then(|v| v.as_str()).unwrap_or("无"),
        again.get("note").and_then(|v| v.as_str()).unwrap_or(""),
    );
    // A third write that says the old text would be replaced. The posted route cannot take the old
    // text with it: over a page already holding this check's line it has to refuse to post, and a
    // whole-document route rewrites the page instead. This is the reading behind the guard the
    // posted route carries: a posted fill that appended onto a written page left two copies in the
    // document and still called itself landed (12-23 11:52). The page now holds thirty-two
    // characters after the second pass; what the third write leaves behind has to be the sixteen,
    // not a third copy, and the trail has to say the posted route skipped rather than appended.
    let reset = crate::reach::run(
        "fill",
        &json!({ "command": "fill", "window": win.id().to_string(), "at": at, "value": LINE, "clear": true }),
        steps,
    );
    let after_reset = document_text(&win);
    note!(
        "Tako self-check: 第三遍(说清空) ok={} 路数={} 读回链={} 说明={} 之后正文 {} 个字",
        reset.get("ok").and_then(|v| v.as_bool()).unwrap_or(false),
        reset.get("method").and_then(|v| v.as_str()).unwrap_or("无"),
        reset.get("readBack").and_then(|v| v.as_str()).unwrap_or("无"),
        reset.get("note").and_then(|v| v.as_str()).unwrap_or(""),
        after_reset.as_deref().map_or(0, |text| text.chars().count()),
    );
    // The one window on screen this check owns: the Notepad it started, holding a temp file of its
    // own making. On the owner's desktop nothing else ever puts it away — the check ran from a tray
    // press, and the window stayed there afterwards. It goes now, and the 900 ms is for the capture:
    // the CI job takes its picture when it reads the third-pass `第三遍(说清空)` line above, and
    // a window killed in the same millisecond as that line would leave an empty desktop.
    std::thread::sleep(Duration::from_millis(NOTEPAD_SHOT_MS));
    note!("Tako self-check: 记事本 {}", close_ours(started));
    // The ring promises to leave by itself. Its 900 ms ran out while the click and the fill were
    // happening, so by now the window has its own answer to "did it go away" — and a ring still
    // standing over the control it named is the one failure worse than no ring at all.
    if let Some(gone) = ink::last_gone() {
        // The number that matters is how long the ring was on screen. The wait before its paint
        // landed is not part of the mark, and quoting it would credit a ring nobody ever saw.
        match gone.held_ms {
            Some(held) => note!(
                "Tako self-check: 墨圈已收 visible={} 在屏上挂了 {} ms（从请求算 {} ms）",
                gone.visible, held, gone.after_ms
            ),
            None => note!(
                "Tako self-check: 墨圈已收 visible={} 停了 {} ms（上屏没读回来）",
                gone.visible, gone.after_ms
            ),
        }
    }
    // The bubble's last clause is how the reading gets off this machine: the clipboard when the
    // press managed to fill it, the file's address when it did not. The log keeps whichever was
    // said, so the CI job can tell a hand-over from a fallback without a desktop to look at.
    let copied = copy_section();
    note!("Tako self-check: {}", handed_over(copied));
    say(
        app,
        &format!(
            "{}；单实例{}；{}",
            verdict(ringed, &click, &fill, landed),
            alone_line(&alone),
            handed_over(copied),
        ),
    );
}

/// Append one line to the log, creating its folder on first use.
///
/// Nothing here may change what the check reports: a log that cannot be opened is a line that is
/// simply not kept, and the press still ends with its bubble.
fn log_line(line: &str) {
    let Some(path) = log_path() else { return };
    let _ = append_line(&path, line);
}

/// Keep one dated reading from outside the check.
///
/// `fill` runs whenever the model asks it to, and the reading this program is still missing — what
/// the input method was doing on 12-22 12:38 — comes from that side, not from a press. Same file and
/// same shape as the check's own lines, one dated line instead of a section.
pub(crate) fn keep(reading: &str) {
    log_line(&format!("{} {reading}", now_text()));
}

fn log_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("Tako").join("selfcheck.log"))
}

fn append_line(path: &Path, line: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{line}")
}

/// The wall clock, in the same shape as the lines around it: `2026-12-23 03:20:15`.
///
/// `std` has no date formatting and this is the only place that wants one, so it comes straight
/// from Windows. Two presses an hour apart have to be told apart in one file.
fn now_text() -> String {
    let mut t = RawTime { year: 0, month: 0, dow: 0, day: 0, hour: 0, minute: 0, second: 0, ms: 0 };
    unsafe { GetLocalTime(&mut t) };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        t.year, t.month, t.day, t.hour, t.minute, t.second
    )
}

#[repr(C)]
#[allow(dead_code)]
struct RawTime {
    year: u16,
    month: u16,
    dow: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    ms: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(t: *mut RawTime);
}

/// How many times to ask for the clipboard before leaving it to the file.
const CLIP_TRIES: u32 = 5;

/// Between tries while another program holds the clipboard open. A clipboard manager on the
/// owner's desktop owns it for a moment, and that moment is not this check's failure.
const CLIP_RETRY_MS: u64 = 40;

/// `CF_UNICODETEXT`, the one format here that every place a person pastes into will take.
const CF_UNICODETEXT: u32 = 13;

/// `GMEM_MOVEABLE`: the clipboard takes the block over, so it cannot point into this program's heap.
const GMEM_MOVEABLE: u32 = 0x0002;

#[link(name = "kernel32")]
extern "system" {
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
    fn GlobalLock(mem: isize) -> *mut u16;
    fn GlobalUnlock(mem: isize) -> i32;
    fn GlobalFree(mem: isize) -> isize;
}

#[link(name = "user32")]
extern "system" {
    fn OpenClipboard(owner: isize) -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, mem: isize) -> isize;
    fn GetClipboardData(format: u32) -> isize;
    fn CloseClipboard() -> i32;
}

/// Copy the block this press wrote, and say how many characters came back.
///
/// Read back rather than assumed: a bubble that says "copied" over an empty clipboard sends the
/// owner to a chat box with nothing to paste, and the reading is the whole point of the press.
/// `None` leaves the bubble pointing at the file, which is what it said before there was a
/// clipboard at all.
fn copy_section() -> Option<usize> {
    let path = log_path()?;
    let text = std::fs::read_to_string(path).ok()?;
    put_on_clipboard(&last_section(&text)?)
}

/// The block from the last `=== … ===` line to the end of the file.
///
/// Split out from the copying so it can be tested on a string: what a press hands over is the block
/// it just wrote, never an older press's.
fn last_section(text: &str) -> Option<String> {
    let mut start = None;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with("=== ") {
            start = Some(at);
        }
        at += line.len();
    }
    let section = text[start?..].trim_end().to_string();
    if section.is_empty() {
        None
    } else {
        Some(section)
    }
}

/// Put `text` on the clipboard as one wide string, and read it back before saying it is there.
fn put_on_clipboard(text: &str) -> Option<usize> {
    let mut opened = false;
    for _ in 0..CLIP_TRIES {
        if unsafe { OpenClipboard(0) } != 0 {
            opened = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(CLIP_RETRY_MS));
    }
    if !opened {
        return None;
    }
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let answer = unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
        if mem == 0 {
            None
        } else {
            let into = GlobalLock(mem);
            if into.is_null() {
                GlobalFree(mem);
                None
            } else {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), into, wide.len());
                GlobalUnlock(mem);
                if EmptyClipboard() == 0 || SetClipboardData(CF_UNICODETEXT, mem) == 0 {
                    // Nothing took the block over, so it is still this program's to free.
                    GlobalFree(mem);
                    None
                } else {
                    clip_chars()
                }
            }
        }
    };
    unsafe { CloseClipboard() };
    answer
}

/// How many characters the clipboard holds now, counted up to its terminating zero.
///
/// Only valid while this program still has the clipboard open — that is why it is called inside
/// [`put_on_clipboard`] and not after it.
unsafe fn clip_chars() -> Option<usize> {
    let mem = GetClipboardData(CF_UNICODETEXT);
    if mem == 0 {
        return None;
    }
    let at = GlobalLock(mem);
    if at.is_null() {
        return None;
    }
    let mut n = 0;
    while *at.add(n) != 0 {
        n += 1;
    }
    GlobalUnlock(mem);
    Some(n)
}

/// What the bubble ends with: where the reading went, in the owner's terms.
fn handed_over(copied: Option<usize>) -> String {
    match copied {
        Some(n) => format!("读数已复制到剪贴板（{n} 字），粘给我就行"),
        None => format!("读数写在 {LOG_HINT}"),
    }
}

/// Start this same program again and see whether it steps aside.
///
/// The child is the second double-click, minus the hand: it reaches `claim` the same way any start
/// does, finds the name this shell is holding, and leaves with [`crate::alone::PROBE_ASIDE`]. A
/// child that leaves with `0` took the name too — the two trays, two brains case — and one that
/// never leaves is asked to stop, so the check cannot end holding a Tako nobody wanted. A child
/// that cannot be started at all is reported as such, with the reason.
fn ask_alone() -> Asking {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => return Asking::NeverStarted(format!("找不到自己的路径（{e}）")),
    };
    let mut child = match Command::new(exe)
        .arg(crate::alone::PROBE)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => return Asking::NeverStarted(format!("起不来（{e}）")),
    };
    let until = Instant::now() + Duration::from_millis(PROBE_WAIT_MS);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Asking::Code(status.code().unwrap_or(-1)),
            Ok(None) => {}
            Err(e) => return Asking::NeverStarted(format!("等不到它（{e}）")),
        }
        if Instant::now() >= until {
            let _ = child.kill();
            let _ = child.wait();
            return Asking::TooSlow;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// What the bubble says about the probe, after 「单实例」.
///
/// Only the exit code that means "it found the name taken" is worded as a pass. A child that took
/// the name is the failure this question exists for (code `0`), a guard that never ran is neither
/// (code [`crate::alone::PROBE_UNSURE`]), and a child that had to be stopped is neither.
fn alone_line(asking: &Asking) -> String {
    match asking {
        Asking::Code(crate::alone::PROBE_ASIDE) => "：第二下双击自己退了".to_string(),
        Asking::Code(0) => "没过：第二份也拿到了名字，会多一个托盘、多一份大脑（退出码 0）".to_string(),
        Asking::Code(crate::alone::PROBE_UNSURE) => {
            "没问成：互斥体没做成，这一档既不算过也不算不过（退出码 4）".to_string()
        }
        Asking::Code(code) => format!("没过：第二份退得不对（退出码 {code}）"),
        Asking::NeverStarted(why) => format!("没问成：第二个自己{}", why),
        Asking::TooSlow => format!("没问成：第二份 {} ms 内没退", PROBE_WAIT_MS),
    }
}

/// The empty file handed to Notepad, so the document the check types into is really empty.
///
/// It stays behind on purpose: deleting it while Notepad holds it open turns the tab into a
/// missing-file tab in front of the owner. One zero-byte file named after the check, rewritten
/// every run, is the smaller mess — and the name says where it came from.
fn blank_file() -> Option<std::path::PathBuf> {
    let path = std::env::temp_dir().join("tako-selfcheck.txt");
    std::fs::write(&path, b"").ok().map(|_| path)
}

/// Notepad, blank: one already open comes first, and one is started when the only Notepads open
/// hold the owner's own words.
///
/// A window the owner already has still comes first — 0.4.x is about the hands working on the
/// desktop as it is, not on a stage built for the occasion. What it does not do is type into the
/// document that was open: that is the file they were writing, and a body of theirs is never
/// cleared and never typed over. Starting Notepad writes nothing to disk, so a fresh window is the
/// one thing worth typing into. When even that fails the check settles on a window it will not type
/// into, so the bubble can say what is in it.
fn notepad() -> Result<Picked, String> {
    if let Some(win) = target() {
        return Ok(Picked { win, started: None });
    }
    // Notepad on Win11 restores the tabs it had last time — its command line carries
    // `/SESSION:...` — so starting it bare brings back the owner's own documents and nothing else,
    // which is exactly what this check must not type into. Naming a file of our own is what makes
    // "a new Notepad" into "a blank document": the file is already there and already empty, so
    // opening it dirties nothing.
    let blank = blank_file();
    let mut opened = std::process::Command::new("notepad.exe");
    if let Some(path) = blank.as_deref() {
        opened.arg(path);
    }
    let spawned = opened.spawn().ok();
    let began = Instant::now();
    while began.elapsed() < Duration::from_millis(LAUNCH_WAIT_MS) {
        std::thread::sleep(Duration::from_millis(LAUNCH_STEP_MS));
        if let Some(win) = target() {
            return Ok(Picked { win, started: spawned });
        }
    }
    if let Some(win) = fallback() {
        return Ok(Picked { win, started: spawned });
    }
    Err("手这次没出去：没找到记事本，自己开一个也没等它出来".to_string())
}

/// A Notepad to work in, and the process behind it when this check started it.
///
/// `started` is the whole difference between the owner's document and this check's own scratch file:
/// the first is described in the bubble and never touched, the second is emptied, typed into and —
/// once the answer is in — stopped. Which one it is cannot be read back off the window afterwards,
/// so it is carried from the moment it is known.
struct Picked {
    win: Win,
    /// `Some` only for a Notepad this check started itself.
    started: Option<Child>,
}

/// Put away the Notepad this check started, and say what came of it.
///
/// `kill` and not `WM_CLOSE`: the document holds the line this check typed, so it is dirty, and a
/// close would put a save prompt in front of the owner for a temp file they never asked for. A
/// process started here, writing a file named here, is the one thing this check may stop without
/// asking. When the owner's own Notepad is the one on screen, `started` is `None` and nothing happens.
fn close_ours(started: Option<Child>) -> String {
    let Some(mut child) = started else {
        return "没开新的：主人自己开的一个也没碰".to_string();
    };
    match child.kill() {
        Ok(()) => match child.wait() {
            Ok(status) => format!("自己开的那个已关（{status}）"),
            Err(e) => format!("自己开的那个已发停止，等不到它退（{e}）"),
        },
        Err(e) => format!("自己开的那个没能关掉（{e}）"),
    }
}

/// The Notepad this check may type into: the widest one that is empty, or — when none is empty —
/// the widest one whose text could not be read. A document holding the owner's words is never this.
fn target() -> Option<Win> {
    let ready = ready();
    let seen: Vec<(Option<&str>, i64)> = ready
        .iter()
        .map(|(text, win)| (text.as_deref(), area(win)))
        .collect();
    pick(&seen, false).map(|index| ready[index].1.clone())
}

/// The widest ready Notepad, words or not: what the bubble describes when nothing blank came up.
fn fallback() -> Option<Win> {
    let ready = ready();
    let seen: Vec<(Option<&str>, i64)> = ready
        .iter()
        .map(|(text, win)| (text.as_deref(), area(win)))
        .collect();
    pick(&seen, true).map(|index| ready[index].1.clone())
}

/// Notepads on screen whose typing area has been built, with the text read out of each.
///
/// A window that has just appeared answers UIA with an empty shell for a few hundred milliseconds —
/// the frame exists, the typing area in it does not yet — and the check used to call that
/// "这个窗口里没有能打字的地方" on a Notepad it had started itself, four seconds after it said it
/// would wait. Waiting on the window alone was not the same as waiting on the thing words go into.
fn ready() -> Vec<(Option<String>, Win)> {
    notepads()
        .into_iter()
        .filter(|win| locate_document(win).is_ok())
        .map(|win| (document_text(&win), win))
        .collect()
}

/// Every window on screen that answers to [`KEYS`], matched the way `resolve` matches a name.
fn notepads() -> Vec<Win> {
    let keys: Vec<String> = KEYS.iter().map(|key| key.to_lowercase()).collect();
    enumerate(true)
        .into_iter()
        .filter(|win| {
            let app = win.app.to_lowercase();
            let bundle = win.bundle.to_lowercase();
            let title = win.title.to_lowercase();
            keys.iter().any(|key| {
                let key = key.as_str();
                app.contains(key) || bundle.contains(key) || title.contains(key)
            })
        })
        .collect()
}

/// Which of `candidates` to work in, as an index: empty first, then a document whose text could not
/// be read, then the owner's own words; widest first inside each, so the ring lands in the window
/// the owner would be looking at. `may_hold_words` is what keeps the owner's document out of the
/// typing path at all.
fn pick(candidates: &[(Option<&str>, i64)], may_hold_words: bool) -> Option<usize> {
    candidates
        .iter()
        .enumerate()
        .filter(|(_, (words, _))| may_hold_words || !holds_words(words))
        .min_by_key(|(_, (words, area))| (rank(words), -area))
        .map(|(index, _)| index)
}

/// Whether a document holds a line this check typed itself, and nothing else.
///
/// [`LINE`] is this check's own sixteen characters, so a body that trims to exactly that is the
/// check's own leftover, not the owner's writing. Anything else is not called ours — the line with
/// words around it, or two copies of it. Emptying a document on a near-match is the one mistake here
/// that would cost the owner their text, so the match is the whole body and nothing less.
fn ours(words: &str) -> bool {
    words.trim() == LINE
}

/// What the document holds, as numbers, so a body that prints the same in a console can still be
/// told apart afterwards.
///
/// The first real pass left sixteen characters and the second pass found seventeen, and no log line
/// said which one was extra: 「dTako 到 Windows 了」 and 「Tako 到 Windows 了」 print almost alike. One
/// code point per character is the reading that names the difference.
fn codepoints(body: &str) -> String {
    if body.is_empty() {
        return "（空）".to_string();
    }
    body.chars()
        .map(|it| (it as u32).to_string())
        .collect::<Vec<String>>()
        .join(",")
}

/// One log line about what a document holds at a given moment of the check.
fn say_body(body: &Option<String>, when: &str) {
    match body.as_deref() {
        Some(text) => note!(
            "Tako self-check: {}正文 {} 个字：{}",
            when,
            text.chars().count(),
            codepoints(text)
        ),
        None => note!("Tako self-check: {}正文读不到（这个窗口不给读）", when),
    }
}

/// Whether the field has to be emptied before typing into it: only when what is in it is this
/// check's own leftover. An empty field needs no clearing, and the owner's words are never typed
/// into at all.
fn clear_first(before: &Option<String>) -> bool {
    before
        .as_deref()
        .map(str::trim)
        .is_some_and(|words| !words.is_empty() && ours(words))
}

/// Whether a document holds words that are somebody's own: empty is empty, `None` is "no idea",
/// and a body that is exactly this check's own line is this check's, not the owner's.
fn holds_words(words: &Option<&str>) -> bool {
    matches!(words, Some(text) if !text.trim().is_empty() && !ours(text))
}

/// Empty, then unknown, then the owner's own words.
fn rank(words: &Option<&str>) -> u8 {
    if holds_words(words) {
        2
    } else if words.is_none() {
        1
    } else {
        0
    }
}

fn area(win: &Win) -> i64 {
    (win.rect.right - win.rect.left) as i64 * (win.rect.bottom - win.rect.top) as i64
}

/// Put one sentence in the bubble, from the main thread: this runs on a thread of its own and the
/// bubble is a window. Then report what the bubble itself says about having said it.
fn say(app: &AppHandle, text: &str) {
    note!("Tako self-check: {text}");
    let handle = app.clone();
    let line = text.to_string();
    let _ = app.run_on_main_thread(move || {
        let hold = crate::say::hold_ms_for(&line);
        crate::say::show(&handle, &line, hold);
    });
    report_bubble(text);
}

/// What the card says about itself, now that it has been asked to speak.
///
/// The bubble is the one place the owner reads the verdict, and until now nothing reported whether
/// it ever reached the screen — the same gap the ring had. The sentence is handed to the main
/// thread, so this waits the same moment the ring waits, reads back the window's own answer, and
/// then waits out the hold to see the card leave rather than be told it will.
fn report_bubble(text: &str) {
    std::thread::sleep(Duration::from_millis(120));
    let Some(said) = crate::say::last_shown() else {
        note!("Tako self-check: 气泡没说话（没有 say 窗口）");
        return;
    };
    note!(
        "Tako self-check: 气泡 {}x{} @ ({}, {}) visible={} 上屏 {} ms 前（要停 {} ms）",
        said.w,
        said.h,
        said.x,
        said.y,
        said.visible,
        said.at.elapsed().as_millis(),
        said.hold_ms
    );
    report_beside(&said);
    let until = Instant::now() + Duration::from_millis(said.hold_ms + 800);
    while Instant::now() < until {
        if let Some(gone) = crate::say::last_gone() {
            if gone.serial == said.serial {
                note!(
                    "Tako self-check: 气泡已收 visible={} 在屏上挂了 {} ms（从请求算 {} ms）",
                    gone.visible, gone.held_ms, gone.after_ms
                );
                report_drawn(text);
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(60));
    }
    note!(
        "Tako self-check: 气泡没自己收（等了 {} ms 还没回话）",
        said.hold_ms + 800
    );
}

/// What the page says about how it wrote the sentence.
///
/// Until now "字一个个出来" was the one part of the bubble nobody could check: the shell knew how
/// long the writing should take, but not whether the card ever stood half written. The page now
/// reports every character with its own clock, so this quotes the first step, the second step and
/// the last one — a card that jumped straight to the whole sentence has no second step and says so.
fn report_drawn(text: &str) {
    let Some(drawn) = crate::say::last_drawn() else {
        note!("Tako self-check: 气泡页面没报进度（say.html 没回话）");
        return;
    };
    let (_, _, writing) = crate::say::pace(text);
    let second = match drawn.second_ms {
        Some(ms) => format!("第 2 字 @ {ms} ms"),
        None => "第 2 字没等到（页面一次跳到头）".to_string(),
    };
    note!(
        "Tako self-check: 气泡页面自己报 {} 次：第 1 字 @ {} ms，{}，第 {} 字 @ {} ms；壳算写 {} ms",
        drawn.reports, drawn.first_ms, second, drawn.chars, drawn.last_ms, writing
    );
}

/// Whether the card really sits where `place` says it should: the gap clear of the body, centred on
/// it, inside the screen.
///
/// The card reports where it landed, but the arithmetic that put it there was invisible — an
/// 8 px gap in the wrong place and an 8 px gap in the right place read exactly alike. This quotes
/// the body rectangle the placement used, so the two numbers can be compared afterwards.
fn report_beside(said: &crate::say::Said) {
    let (Some(body), Some(screen)) = (said.body, said.screen) else {
        note!("Tako self-check: 气泡旁边没人（show 没拿到章鱼的矩形）");
        return;
    };
    let gap = crate::say::GAP;
    let above = body.y - (said.y + said.h);
    let below = said.y - (body.y + body.h);
    let off = (said.x + said.w / 2) - (body.x + body.w / 2);
    let side = if above == gap {
        format!("上方，缝 {above} px 正好")
    } else if below == gap {
        format!("下方，缝 {below} px（上面放不下，翻下来）")
    } else {
        format!("没接上：上方缝 {above} px、下方缝 {below} px（应为 {gap}）")
    };
    note!(
        "Tako self-check: 章鱼 {}x{} @ ({}, {})；气泡在它{}，中心偏 {} px；屏 {}x{} @ ({}, {})",
        body.w, body.h, body.x, body.y, side, off, screen.w, screen.h, screen.x, screen.y
    );
}

/// Whether a `reach` answer says the step happened.
fn ok(value: &Value) -> bool {
    value.get("ok").and_then(|v| v.as_bool()) == Some(true)
}

/// The one thing to tell the owner about an answer that failed.
fn reason(value: &Value) -> String {
    if let Some(error) = value.get("error").and_then(|v| v.as_str()) {
        return error.to_string();
    }
    if value.get("needsFront").and_then(|v| v.as_bool()) == Some(true) {
        return "这一步要真键鼠，记事本得在前台".to_string();
    }
    "没有说为什么".to_string()
}

/// `WindowFromPoint`'s argument, spelled out for the same reason `reach.rs` spells out its own two
/// calls: the crate keeps a few of these behind features this shell does not build, and a `POINT` is
/// two `i32`s in that order by the ABI.
#[repr(C)]
struct Spot {
    x: i32,
    y: i32,
}

extern "system" {
    fn WindowFromPoint(spot: Spot) -> isize;
    fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
}

/// Which process owns the topmost window at a screen point, if any window is there at all.
///
/// A window carrying `WS_EX_TRANSPARENT` is skipped by this call, which is the property being asked
/// about: a ring that answers through that flag is invisible here; one that does not answers with
/// this check's own pid.
fn top_pid_at(x: i32, y: i32) -> Option<u32> {
    let hwnd = unsafe { WindowFromPoint(Spot { x, y }) };
    if hwnd == 0 {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    (pid != 0).then_some(pid)
}

/// The log's word for what the point under the ring's centre says about the ring.
fn through_word(pid: Option<u32>, ours: u32) -> &'static str {
    match pid {
        Some(pid) if pid == ours => "没过：圈自己吃掉了圈心那一下",
        Some(_) => "过了：圈心那个点是别人家的窗",
        None => "没问成：圈心那里没有窗口",
    }
}

/// What the bubble says when the window already holds the owner's words.
///
/// A document whose text could not be read at all is not this case: `None` is "no idea", and the
/// check goes on to fill the way it always did — `fill`'s own read-back is what reports that window.
fn not_ours(chars: usize) -> String {
    format!(
        "手停在第 3 步之前：圈画了、点中了，但这个记事本里已经有 {chars} 个字，那是你自己的东西，就不往里填了——开一个空白记事本，再按一次「试一下手」"
    )
}

/// Whether the line is in the document, by `fill`'s own read-back and, failing that, by this
/// check's.
///
/// Two criteria used to live here: `fill` counted characters and said `verified`, and this check
/// compared byte lengths and said nothing. On a window whose text one of the two reads returns
/// empty they could disagree — the hands reporting a landed line, the bubble reporting a window
/// that dropped it — and the bubble is the one the owner reads. One read, one answer: `fill` typed
/// the words, so its read-back is the verdict, and this check only reads for itself when `fill`
/// could not read at all (`verified` absent).
fn landed(fill: &Value, before: &Option<String>, after: &Option<String>) -> bool {
    if let Some(verified) = fill.get("verified").and_then(|v| v.as_bool()) {
        return verified;
    }
    match (before, after) {
        (Some(before), Some(after)) => after.chars().count() > before.chars().count(),
        _ => false,
    }
}

/// What the bubble says. Wording is a function so it can be tested instead of watched.
///
/// `landed` is the read-back: the words were found in the document afterwards. A `fill` that
/// reports `ok` while the document did not grow is the failure this check exists to catch — the
/// characters were delivered to a frame that dropped them, and calling that a working hand is how
/// a broken fill stays "green" for months.
/// Whether `fill` stopped because the owner's hands came back.
///
/// Acceptance reads this as a stop, not as a pass: the line is half written, and a bubble that says
/// 「过得去」 over half a line is the same inflated score as calling a dropped `WM_CHAR` a fill.
fn interrupted(fill: &Value) -> bool {
    fill.get("stoppedBy").and_then(|v| v.as_str()) == Some("user")
}

/// Whether `fill` stopped because the window's input method was composing.
///
/// A stop of its own kind, not a failure of the window: every route that does not press a key was
/// tried and none of them moved the document, and the one left would have handed the line to the
/// IME. The words are not in the document, so it is not a pass either — but it is not the window
/// dropping anything, and the bubble must not say it did.
fn stopped_at_the_ime(fill: &Value) -> bool {
    fill.get("stoppedBy").and_then(|v| v.as_str()) == Some("ime")
}

fn verdict(ringed: bool, click: &Value, fill: &Value, landed: bool) -> String {
    if !ringed {
        return "手卡在第 1 步：位置找到了，圈没画出来".to_string();
    }
    if !ok(click) {
        return format!("手卡在第 2 步：圈画出来了，点没落下去（{}）", reason(click));
    }
    if !ok(fill) {
        return format!("手卡在第 3 步：圈画了、点中了，字没进去（{}）", reason(fill));
    }
    if interrupted(fill) {
        let chars = fill.get("chars").and_then(|v| v.as_u64()).unwrap_or(0);
        let rest = fill
            .get("rest")
            .and_then(|v| v.as_str())
            .map(|left| left.chars().count())
            .unwrap_or(0);
        return format!(
            "手停下了：圈画了、点中了，打了 {} 个字以后你接手了，剩下的 {} 个字没再打——这一行没写完",
            chars, rest
        );
    }
    if stopped_at_the_ime(fill) {
        // The reason is long — three routes tried, the fourth one refused — and the bubble is
        // 320x92. That sentence goes to the log beside the fill it belongs to; what the owner gets
        // here is the switch to flip.
        return "手停在输入法上：圈画了、点中了，这个窗口的输入法在转换中，真键没敢按——把输入法切到英文，再按一次「试一下手」".to_string();
    }
    // The line went in and something else went in with it: `off_by` counted the extras and left them
    // on the answer. The branch below reads `verified` and would say 「字没进去」 over a document
    // that holds the whole line — 12-22 12:38, the one reading this check still lacks. Say what is
    // true instead, and name the switch that is worth flipping before the next press.
    if let Some(extra) = fill.get("extra").and_then(|v| v.as_u64()) {
        return format!(
            "手进去了，没落干净：点中了、字也在里面，正文还多出 {extra} 个别的字——多半是输入法带的，切到英文再按一次「试一下手」"
        );
    }
    if !landed {
        // `fill` knows which route it took — a dropped `WM_CHAR`, or real keys the window did not
        // take — and says so in `note`. Repeating that beats guessing "it dropped the post" about a
        // fill that was never posted.
        return match fill.get("note").and_then(|v| v.as_str()) {
            Some(note) => format!("手卡在第 3 步：圈画了、点中了，字没进去（{}）", note),
            None => {
                "手卡在第 3 步：圈画了、点中了，字投递出去但正文里没有（这个窗口不吃后台投递）"
                    .to_string()
            }
        };
    }
    let chars = fill.get("chars").and_then(|v| v.as_u64()).unwrap_or(0);
    format!("手过得去：圈画了、点中了、{} 个字填进去了。记事本里该多一行“{}”", chars, LINE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reading_handed_over_is_the_last_block_in_the_file() {
        let text = "=== 2026-12-23 08:00:00 ===\nfirst press\n=== 2026-12-23 09:00:00 ===\nsecond press\n";
        assert_eq!(
            last_section(text).as_deref(),
            Some("=== 2026-12-23 09:00:00 ===\nsecond press")
        );
        // A file with no block in it is not a reading, and must not be handed over as one.
        assert_eq!(last_section("just a stray line\n"), None);
    }

    #[test]
    fn a_copied_reading_says_paste_it_and_a_missed_one_says_where_it_is() {
        let copied = handed_over(Some(1234));
        assert!(copied.contains("剪贴板"), "{copied}");
        assert!(copied.contains("1234"), "{copied}");
        assert!(copied.contains("粘给我"), "{copied}");
        let kept = handed_over(None);
        assert!(kept.contains(LOG_HINT), "{kept}");
        assert!(!kept.contains("复制"), "{kept}");
    }

    #[test]
    fn a_finished_check_names_all_three_and_the_line_it_wrote() {
        let click = json!({ "ok": true, "method": "postMessage" });
        let fill = json!({ "ok": true, "chars": 9, "stoppedBy": null });
        let line = verdict(true, &click, &fill, true);
        assert!(line.starts_with("手过得去："), "{line}");
        assert!(line.contains("圈画了"), "{line}");
        assert!(line.contains("9 个字"), "{line}");
        assert!(line.contains(LINE), "the owner is told what to look for: {line}");
    }

    #[test]
    fn a_check_the_owner_took_over_says_so_instead_of_claiming_success() {
        let click = json!({ "ok": true });
        let fill = json!({
            "ok": true,
            "chars": 4,
            "rest": " 到 Windows 了",
            "stoppedBy": "user",
        });
        // Even with growth in the document, a stop is not a pass: half a line is not the line.
        let line = verdict(true, &click, &fill, true);
        assert!(!line.contains("手过得去"), "a cut-short fill is not a pass: {line}");
        assert!(line.starts_with("手停下了："), "{line}");
        assert!(line.contains("4 个字"), "{line}");
        assert!(line.contains("剩下的 12 个字"), "says how much is left: {line}");
        assert!(line.contains("没写完"), "{line}");
    }

    #[test]
    fn a_fill_stopped_at_the_input_method_says_which_switch_to_flip() {
        let click = json!({ "ok": true, "method": "postMessage" });
        // `fill`'s own answer for a composing IME: nothing was written, and it says why.
        let fill = json!({
            "ok": true,
            "method": "none",
            "verified": false,
            "stoppedBy": "ime",
            "note": "三条后台写入路都试过了，正文没动；这个窗口的输入法在转换中，真键会被它当成自己的输入，没往里打——先把输入法切到英文再让我填",
        });
        let line = verdict(true, &click, &fill, false);
        assert!(line.starts_with("手停在输入法上："), "{line}");
        assert!(!line.contains("第 3 步"), "not the window dropping it: {line}");
        assert!(!line.contains("手过得去"), "{line}");
        assert!(line.contains("切到英文"), "the owner is told what to do: {line}");
        // The bubble is 320x92: the long reason belongs in the log, not in the sentence.
        assert!(line.chars().count() <= 80, "{} characters: {line}", line.chars().count());
    }

    #[test]
    fn a_fill_that_landed_with_other_words_says_the_line_is_in_there() {
        let click = json!({ "ok": true, "method": "postMessage" });
        // 12-22 12:38 on the owner's desk: the line went in, six characters of somebody else's
        // pinyin went in with it. `fill` counts them and leaves the count on the answer.
        let fill = json!({
            "ok": true,
            "method": "postMessage",
            "chars": 16,
            "verified": false,
            "extra": 6,
            "note": "字符投递了，正文比这句话多 6 个字符——别的字符也进去了",
        });
        let line = verdict(true, &click, &fill, false);
        assert!(line.contains("6 个别的字"), "says how many extras: {line}");
        assert!(!line.contains("没进去"), "the line did go in: {line}");
        assert!(!line.contains("第 3 步"), "not the window dropping it: {line}");
        assert!(line.contains("切到英文"), "the owner is told what to do: {line}");
        assert!(line.chars().count() <= 60, "{} characters: {line}", line.chars().count());
    }

    #[test]
    fn a_fill_that_was_posted_but_never_landed_is_not_a_working_hand() {
        let click = json!({ "ok": true, "method": "postMessage" });
        // The posting path's own answer: the characters were delivered, `verified: false`.
        let fill = json!({ "ok": true, "method": "postMessage", "chars": 16, "verified": false });
        let line = verdict(true, &click, &fill, false);
        assert!(line.contains("第 3 步"), "{line}");
        assert!(!line.contains("手过得去"), "{line}");
        assert!(line.contains("正文里没有"), "{line}");
    }
    #[test]
    fn a_document_that_already_has_words_is_not_typed_into() {
        let line = not_ours(2576);
        assert!(line.contains("2576"), "says how much is there: {line}");
        assert!(line.contains("就不往里填了"), "{line}");
        assert!(line.contains("空白记事本"), "says what to open instead: {line}");
        assert!(!line.contains("手过得去"), "and does not call it a pass: {line}");
    }

    #[test]
    fn a_blank_notepad_wins_over_the_one_holding_the_owners_words() {
        // What the check used to do: take the widest Notepad, which is the 881x911 window of the
        // file the owner had open, and tell them to open a blank one it would never pick.
        let candidates = [(Some("_说明.txt 的正文"), 802_071), (Some(""), 480_000)];
        assert_eq!(pick(&candidates, false), Some(1));
    }

    #[test]
    fn a_document_that_could_not_be_read_comes_before_the_owners_words() {
        let candidates = [(Some("_说明.txt 的正文"), 802_071), (None, 300_000)];
        assert_eq!(pick(&candidates, false), Some(1), "unknown beats the owner's file");
    }

    #[test]
    fn when_every_notepad_holds_words_nothing_is_offered_for_typing() {
        let candidates = [(Some("_说明.txt 的正文"), 802_071)];
        assert_eq!(pick(&candidates, false), None);
        assert_eq!(pick(&candidates, true), Some(0), "but it is still what the bubble names");
    }

    #[test]
    fn the_widest_blank_notepad_wins() {
        let candidates = [(Some(""), 480_000), (Some("  \n"), 900_000)];
        assert_eq!(pick(&candidates, false), Some(1));
    }

    #[test]
    fn a_landed_line_is_judged_by_fills_own_read_back() {
        // Real keys went in, `fill` read the document back and found the line. This check's own
        // read came back empty — believing that instead is how a working fill gets called broken.
        let fill = json!({ "ok": true, "method": "sendInput", "chars": 16, "verified": true });
        let landed = landed(&fill, &Some("旧的正文".to_string()), &None);
        assert!(landed, "fill read it back itself");
        let line = verdict(true, &json!({ "ok": true }), &fill, landed);
        assert!(line.starts_with("手过得去："), "{line}");
    }

    #[test]
    fn a_real_typing_the_window_refused_is_reported_in_fills_words() {
        let note = "真键鼠打完了，正文和打之前一样——这个窗口没吃进去";
        let fill = json!({
            "ok": true,
            "method": "sendInput",
            "chars": 16,
            "verified": false,
            "note": note,
        });
        let landed = landed(&fill, &Some("旧的正文".to_string()), &Some("旧的正文".to_string()));
        assert!(!landed);
        let line = verdict(true, &json!({ "ok": true }), &fill, landed);
        assert!(line.contains("第 3 步"), "{line}");
        assert!(line.contains("没吃进去"), "fill's own words: {line}");
        assert!(
            !line.contains("不吃后台投递"),
            "nothing was posted, so the drop is not the post's: {line}"
        );
    }

    #[test]
    fn a_fill_that_could_not_read_back_falls_back_to_this_checks_read() {
        let fill = json!({ "ok": true, "method": "sendInput", "chars": 16 });
        let before = Some("旧的正文".to_string());
        assert!(landed(&fill, &before, &Some("旧的正文Tako 到 Windows 了".to_string())));
        assert!(!landed(&fill, &before, &before));
        assert!(!landed(&fill, &before, &None));
    }

    #[test]
    fn each_failed_step_names_itself_and_carries_the_reason() {
        let good = json!({ "ok": true });
        let no_ring = verdict(false, &good, &good, true);
        assert!(no_ring.contains("第 1 步"), "{no_ring}");
        assert!(!no_ring.contains("手过得去"), "{no_ring}");

        let refused = json!({ "ok": false, "error": "没找到窗口“记事本”" });
        let no_click = verdict(true, &refused, &good, false);
        assert!(no_click.contains("第 2 步"), "{no_click}");
        assert!(no_click.contains("没找到窗口"), "{no_click}");

        let no_fill = verdict(true, &good, &refused, false);
        assert!(no_fill.contains("第 3 步"), "{no_fill}");
        assert!(no_fill.contains("没找到窗口"), "{no_fill}");
    }

    #[test]
    fn a_needs_front_answer_is_explained_without_the_key_name() {
        let blocked = json!({ "ok": false, "needsFront": true, "why": "not_front" });
        let said = reason(&blocked);
        assert!(said.contains("前台"), "{said}");
        assert!(!said.contains("needsFront"), "{said}");
        assert_eq!(reason(&json!({ "ok": false })), "没有说为什么");
    }

    #[test]
    fn a_body_is_printed_by_code_point_so_one_extra_character_can_be_named() {
        assert_eq!(codepoints("dA"), "100,65");
        assert_eq!(codepoints(""), "（空）", "an empty body is said, not printed as nothing");
        assert_eq!(
            codepoints(LINE).split(',').count(),
            LINE.chars().count(),
            "one number per character, not per byte"
        );
        assert_eq!(
            codepoints(&format!("d{LINE}")).split(',').next(),
            Some("100"),
            "the extra character a console hides comes first, as it did in the real pass"
        );
    }

    #[test]
    fn a_document_holding_nothing_but_our_own_line_is_ours() {
        assert!(ours(LINE));
        assert!(ours(&format!("{LINE}\n")), "Notepad's trailing newline is not a word");
        assert!(ours(&format!("  {LINE}  ")));
        assert!(!ours(&format!("旧的正文{LINE}")), "words around it are the owner's");
        assert!(!ours(&format!("{LINE}{LINE}")), "two copies are not the one we clean");
        assert!(!ours(""), "an empty field is empty, not ours");
    }

    #[test]
    fn our_own_leftover_counts_as_empty_when_a_window_is_chosen() {
        let seen = [(Some(LINE), 900_000)];
        assert!(!holds_words(&seen[0].0), "nothing of the owner's is in it");
        assert_eq!(rank(&seen[0].0), 0, "it sorts with the empty windows");
        assert_eq!(pick(&seen, false), Some(0), "and may be typed into");
    }

    #[test]
    fn the_field_is_cleared_only_for_our_own_leftover() {
        assert!(clear_first(&Some(LINE.to_string())));
        assert!(clear_first(&Some(format!("{LINE}\r\n"))));
        assert!(!clear_first(&Some(String::new())), "an empty field needs no clearing");
        assert!(
            !clear_first(&Some("旧文".to_string())),
            "the owner's words are never emptied"
        );
        assert!(!clear_first(&None), "no idea is not ours");
    }

    #[test]
    fn a_second_press_while_one_walks_does_nothing() {
        assert!(begin(), "the first press takes the slot");
        assert!(!begin(), "a second press while it walks does not");
        end();
        assert!(begin(), "after it has reported, the next press goes again");
        end();
    }

    #[test]
    fn only_the_aside_answer_is_called_a_second_double_click() {
        let aside = alone_line(&Asking::Code(crate::alone::PROBE_ASIDE));
        assert!(aside.contains("自己退了"), "{aside}");
        let took = alone_line(&Asking::Code(0));
        assert!(!took.contains("自己退了"), "a second shell is not a pass: {took}");
        assert!(took.contains("退出码 0"), "says which code came back: {took}");
        let stuck = alone_line(&Asking::TooSlow);
        assert!(!stuck.contains("自己退了"), "a child with no answer is not a pass: {stuck}");
        assert!(stuck.contains("没问成"), "{stuck}");
        let never = alone_line(&Asking::NeverStarted("起不来（no such file）".to_string()));
        assert!(!never.contains("自己退了"), "a child that never ran is not a pass: {never}");
        assert!(never.contains("没问成"), "{never}");
        assert!(never.contains("no such file"), "and it carries the reason: {never}");
    }

    #[test]
    fn a_guard_that_never_ran_is_not_blamed_on_a_second_shell() {
        // `CreateMutexW` failing leaves the probe with no answer either way. Worded as code `0` it
        // would name a second tray nobody opened, which is the one thing this check must not do.
        let unsure = alone_line(&Asking::Code(crate::alone::PROBE_UNSURE));
        assert!(unsure.contains("没问成"), "{unsure}");
        assert!(
            !unsure.contains("第二份也拿到了名字"),
            "the guard not running is not the name being taken: {unsure}"
        );
        assert!(!unsure.contains("自己退了"), "{unsure}");
        assert!(
            unsure.contains("退出码 4"),
            "says which code came back, so the log can be read against alone.rs: {unsure}"
        );
    }

    #[test]
    fn a_notepad_this_check_did_not_open_is_left_alone() {
        // The common case on the owner's desktop: they had Notepad open, the check worked in it, and
        // closing it afterwards would be closing their document.
        let line = close_ours(None);
        assert!(line.contains("主人自己开的一个也没碰"), "{line}");
        assert!(!line.contains("已关"), "nothing was closed: {line}");
    }

    #[test]
    fn the_notepad_this_check_started_is_stopped_and_waited_for() {
        // `kill` on its own says the signal was sent; the answer the log needs is that the process
        // is gone, which is `wait` returning a status. A child that outlives the check is what made
        // a desktop with two Notepads on it after one press.
        let child = Command::new("cmd")
            .args(["/c", "ping", "-n", "30", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the test needs a process to stop");
        let line = close_ours(Some(child));
        assert!(line.contains("自己开的那个已关"), "{line}");
        assert!(
            !line.contains("没能关掉") && !line.contains("等不到"),
            "the signal and the wait both answered: {line}"
        );
        // Rust prints the status as `exit code: N` on Windows and `exit status: N` elsewhere, so what
        // is asserted is that the parenthesis carries a status at all, not the word in front of it.
        assert!(line.ends_with('）'), "carries what it left with: {line}");
    }

    #[test]
    fn a_ring_that_keeps_the_point_to_itself_is_not_click_through() {
        // The two readings that can be wrong in opposite directions. Ours is the failure: the ring
        // standing over the control it named and swallowing the point would leave `point` marking a
        // spot nobody can click. Somebody else's pid is the promise kept — the call skips a window
        // carrying `WS_EX_TRANSPARENT`, so a correct ring is invisible to it.
        assert_eq!(
            through_word(Some(4100), 4100),
            "没过：圈自己吃掉了圈心那一下"
        );
        assert_eq!(through_word(Some(7), 4100), "过了：圈心那个点是别人家的窗");
        // No answer is not a pass: the ring's centre was off every monitor, and saying "through"
        // would credit a mark that reached nothing.
        assert_eq!(through_word(None, 4100), "没问成：圈心那里没有窗口");
    }

    #[test]
    fn the_log_keeps_one_run_apart_from_the_next() {
        // Two presses an hour apart land in one file. Without the run's own header the second
        // reading would read as a continuation of the first, which is how a stale `输入法=无`
        // could be taken for the answer to a question asked later.
        let dir = std::env::temp_dir().join(format!("tako-log-{}", std::process::id()));
        let path = dir.join("selfcheck.log");
        let _ = std::fs::remove_dir_all(&dir);
        append_line(&path, "=== 2026-12-23 03:20:15 ===").expect("first line");
        append_line(&path, "Tako self-check: 单实例起点").expect("second line");
        append_line(&path, "=== 2026-12-23 04:20:15 ===").expect("third line");
        let read = std::fs::read_to_string(&path).expect("read back");
        let lines: Vec<&str> = read.lines().collect();
        assert_eq!(lines.len(), 3, "{read}");
        assert_eq!(lines[0], "=== 2026-12-23 03:20:15 ===");
        assert_eq!(lines[2], "=== 2026-12-23 04:20:15 ===");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_log_that_cannot_be_opened_is_not_the_checks_answer() {
        // The folder is taken by a file, so opening the log fails. That must stay an error, not a
        // panic in the middle of a press, and not a reason the bubble changes what it says.
        let dir = std::env::temp_dir().join(format!("tako-log-bad-{}", std::process::id()));
        let taken = dir.join("Tako");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a folder to work in");
        std::fs::write(&taken, b"not a folder").expect("a file where the folder goes");
        assert!(append_line(&taken.join("selfcheck.log"), "x").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_stamp_has_the_shape_of_a_date() {
        // Read from Windows rather than counted here: what the test can hold is the shape, and the
        // shape is what the log's other lines are read against.
        let stamp = now_text();
        assert_eq!(stamp.len(), 19, "{stamp}");
        let b = stamp.as_bytes();
        assert_eq!(&[b[4], b[7], b[10], b[13], b[16]], b"-- ::", "{stamp}");
        let digits: String = stamp.chars().filter(|c| c.is_ascii_digit()).collect();
        assert_eq!(digits.len(), 14, "14 digits, the rest is punctuation: {stamp}");
        let month: u32 = stamp[5..7].parse().expect("a month");
        let day: u32 = stamp[8..10].parse().expect("a day");
        assert!((1..=12).contains(&month), "{stamp}");
        assert!((1..=31).contains(&day), "{stamp}");
    }
}
