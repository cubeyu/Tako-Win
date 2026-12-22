//! The hands: what this machine does to other windows when the brain asks.
//!
//! The brain already speaks to a native side over HTTP — `GET /native/next`
//! (a 20 second long poll), `POST /native/result` — which the Mac app answers
//! in Swift (`Sources/native/Operate.swift`, `Hands.swift`). Nothing in Python
//! has to change for Windows: this module is that answering side.
//!
//! One worker thread long-polls `/native/next`, runs the handful of commands
//! this batch implements, and posts the result back. Every fallible call is
//! wrapped so a bad window, a dead app or a COM hiccup answers `ok:false`
//! instead of killing the thread.
//!
//! Boundaries for the click/input side (step/fill not ported yet, but the line
//! is written here so it isn't lost):
//! - First path: `PostMessage` (`WM_LBUTTONDOWN`/`WM_LBUTTONUP` with client
//!   coordinates, `WM_CHAR`, `WM_KEYDOWN`/`WM_KEYUP`) — the target need not be
//!   in front, the real pointer is never touched, and the owner typing elsewhere
//!   is unaffected.
//! - Only if `PostMessage` fails (returns 0, or the window does nothing) fall
//!   back to `SendInput`; before that fallback the answer must carry the
//!   "needs real pointer/keyboard" marker back to the panel (`needsFront`, the
//!   key `hands.py`'s `_unless_needs_front` reads). See `needs_front(..)`, kept
//!   here reserved for that future step/fill fallback — it is not called yet.
//! - Where the two paths work: classic Win32 controls (Notepad, Explorer, most
//!   WinForms/WPF) take background `PostMessage`; WeChat, Electron, Chromium
//!   self-drawn surfaces and games do not — there PostMessage is a no-op and
//!   only a screenshot plus real input can act.
//! - `point` draws the ring in a window of its own (`ink.rs`): click-through,
//!   out of the taskbar, never focused, shown around the found element and
//!   hidden again after 900 ms. It marks the spot on screen; it does not click
//!   or type.
//!   `fill`/`step` and the other real click/keyboard input paths are still not
//!   ported.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tauri::AppHandle;

use crate::capture::{ChainCapture, WindowRef};
use crate::phash::Hash;
use crate::policy::{Consent, Privacy};
use crate::recorder::win_capture::GdiCapture;
use crate::runner::{shots_json, ShotTaken, StepRecorder};
use crate::text::{OcrProcess, UiaText};

use windows::core::{BSTR, PWSTR, VARIANT};
use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IScrollItemProvider, IUIAutomation, IUIAutomationElement, IUIAutomationTreeWalker,
    UIA_ButtonControlTypeId, UIA_CheckBoxControlTypeId, UIA_ComboBoxControlTypeId, UIA_DataItemControlTypeId,
    UIA_DocumentControlTypeId, UIA_EditControlTypeId, UIA_HyperlinkControlTypeId, UIA_ImageControlTypeId,
    UIA_ListItemControlTypeId, UIA_MenuItemControlTypeId, UIA_PaneControlTypeId, UIA_RadioButtonControlTypeId,
    IUIAutomationTextPattern, UIA_ScrollItemPatternId, UIA_SliderControlTypeId, UIA_SplitButtonControlTypeId,
    IUIAutomationValuePattern, UIA_TabItemControlTypeId, UIA_TextControlTypeId, UIA_TextPatternId,
    UIA_ValuePatternId, UIA_ValueValuePropertyId,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, GWL_EXSTYLE, HWND_TOP, IsIconic, IsWindowVisible, SendMessageTimeoutW, SetWindowPos,
    ShowWindow, SMTO_ABORTIFHUNG, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_RESTORE, WM_GETTEXT,
    WM_GETTEXTLENGTH, WS_EX_TOOLWINDOW,
};
use windows::Win32::System::SystemInformation::GetTickCount64;

/// Answer the brain's native side for as long as the app lives.
///
/// The `app` handle is kept in the signature (the Mac side keeps it too) but
/// this thread never touches a Tauri window: no cross-thread UI calls here.
pub fn serve(_app: AppHandle, base: String, token: String) {
    std::thread::spawn(move || {
        // UIA talks COM; initializing once for the worker thread keeps every
        // later Automation call off the COM init dance. RPC_E_CHANGED_MODE is
        // tolerated: the thread was already in another apartment. The thread
        // lives for the app's lifetime, so COM is never uninitialized here.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };

        let next_url = format!("{base}/native/next?t={token}");
        let result_url = format!("{base}/native/result?t={token}");

        // The task tier's frames are taken on this thread: it already owns the
        // COM apartment the UIA walks use, and a capture on a second thread
        // would need a second one and race the first.
        let mut steps = Steps::new();

        loop {
            match poll_command(&next_url) {
                Poll::None => continue,
                Poll::Failed => std::thread::sleep(Duration::from_secs(1)),
                Poll::Command(command) => {
                    let id = command.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let result = run(&command, &mut steps);
                    post_result(&result_url, &id, &result);
                }
            }
        }
    });
}

/// Ask for the hands' own check, from the tray.
///
/// On a thread of its own, with its own COM apartment and its own `Steps`. The polling thread is
/// parked in a twenty second long poll, and it must not be the thing that answers a menu click;
/// the two `Steps` never touch each other, because a frame is named by the millisecond it was taken.
pub(crate) fn ask_self_check(app: AppHandle) {
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let mut steps = Steps::new();
        crate::selfcheck::run(&app, &mut steps);
    });
}

// ---------------------------------------------------------------------------
// Long polling
// ---------------------------------------------------------------------------

enum Poll {
    /// 20 seconds without a command: the server answered `{}`. Poll again at once.
    None,
    /// Connection failed / reset / bad JSON: back off a second so we don't spin.
    Failed,
    /// A real command envelope.
    Command(Value),
}

fn poll_command(url: &str) -> Poll {
    let resp = match ureq::get(url).timeout(Duration::from_secs(40)).call() {
        Ok(resp) => resp,
        Err(_) => return Poll::Failed,
    };
    let body = match resp.into_string() {
        Ok(text) => text,
        Err(_) => return Poll::Failed,
    };
    let value: Value = match serde_json::from_str(&body) {
        Ok(value) => value,
        Err(_) => return Poll::Failed,
    };
    let is_command = value
        .get("id")
        .and_then(|v| v.as_str())
        .is_some_and(|id| !id.is_empty())
        && value.get("command").is_some();
    if is_command {
        Poll::Command(value)
    } else {
        Poll::None
    }
}

fn post_result(url: &str, id: &str, result: &Value) {
    let body = json!({ "id": id, "result": result });
    let text = match serde_json::to_string(&body) {
        Ok(text) => text,
        Err(_) => return,
    };
    let _ = ureq::post(url)
        .set("Content-Type", "application/json")
        .send_string(&text);
}

// ---------------------------------------------------------------------------
// Window model
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub(crate) struct Win {
    pub(crate) hwnd: HWND,
    #[allow(dead_code)]
    pub(crate) pid: u32,
    /// Executable full path, lowercased. Windows has no bundle id.
    pub(crate) bundle: String,
    /// Executable file name without `.exe`.
    pub(crate) app: String,
    pub(crate) title: String,
    pub(crate) rect: RECT,
    stuck: bool,
}

impl Win {
    pub(crate) fn id(&self) -> i64 {
        self.hwnd.0 as isize as i64
    }

    fn frame(&self) -> Value {
        json!({
            "x": self.rect.left,
            "y": self.rect.top,
            "w": self.rect.right - self.rect.left,
            "h": self.rect.bottom - self.rect.top,
        })
    }
}

fn hwnd_isize(hwnd: HWND) -> isize {
    hwnd.0 as isize
}

fn wide_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    OsString::from_wide(&buf[..len]).to_string_lossy().into_owned()
}

fn window_title(hwnd: HWND) -> String {
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len as usize) + 1];
    let copied = unsafe { GetWindowTextW(hwnd, &mut buf) };
    if copied <= 0 {
        return String::new();
    }
    wide_to_string(&buf)
}

fn exe_info(pid: u32) -> (String, String) {
    let handle = match unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, BOOL(0), pid) } {
        Ok(handle) => handle,
        Err(_) => return (String::new(), String::new()),
    };
    let mut buf = vec![0u16; 260];
    let mut size = buf.len() as u32;
    let path = match unsafe { QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut size) } {
        Ok(_) => wide_to_string(&buf),
        Err(_) => String::new(),
    };
    let _ = unsafe { CloseHandle(handle) };

    let bundle = path.to_lowercase();
    let app = path
        .rsplit('\\')
        .next()
        .map(|name| name.strip_suffix(".exe").unwrap_or(name).to_string())
        .unwrap_or_default();
    (bundle, app)
}

/// Whether DWM has cloaked the window (another desktop, hidden, etc.).
fn is_cloaked(hwnd: HWND) -> bool {
    let mut attr: i32 = 0;
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut attr as *mut _ as *mut core::ffi::c_void,
            4,
        )
    }
    .is_ok()
        && attr != 0
}

fn stuck_hwnd() -> Option<HWND> {
    crate::bridge::stuck_window().map(|raw| HWND(raw as *mut core::ffi::c_void))
}

/// Build the window record best-effort. `on_screen_only` mirrors the Mac's
/// `optionOnScreenOnly` pass: hide tool windows, cloaked, tiny and our own.
fn from_hwnd(hwnd: HWND, on_screen_only: bool) -> Option<Win> {
    if hwnd.0.is_null() {
        return None;
    }

    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;

    let mut pid: u32 = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };

    if on_screen_only {
        if unsafe { IsWindowVisible(hwnd) }.0 == 0 {
            return None;
        }
        let exstyle = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
        if (exstyle & (WS_EX_TOOLWINDOW.0 as isize)) != 0 {
            return None;
        }
        if is_cloaked(hwnd) {
            return None;
        }
        if width < 120 || height < 60 {
            return None;
        }
    }

    if pid == unsafe { GetCurrentProcessId() } {
        return None;
    }

    let title = window_title(hwnd);
    let (bundle, app) = exe_info(pid);
    let stuck = matches!(stuck_hwnd(), Some(stuck) if hwnd_isize(stuck) == hwnd_isize(hwnd));

    Some(Win {
        hwnd,
        pid,
        bundle,
        app,
        title,
        rect,
        stuck,
    })
}

/// Top-level windows. `on_screen_only` = the first pass; the second pass keeps
/// hidden/cloaked windows but drops empty titles later, like `Operate.swift`.
pub(crate) fn enumerate(on_screen_only: bool) -> Vec<Win> {
    struct EnumCtx {
        list: Vec<Win>,
        on_screen: bool,
    }

    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut EnumCtx);
        if let Some(win) = from_hwnd(hwnd, ctx.on_screen) {
            ctx.list.push(win);
        }
        BOOL(1)
    }

    let mut ctx = EnumCtx {
        list: Vec::new(),
        on_screen: on_screen_only,
    };
    let lparam = std::ptr::addr_of_mut!(ctx) as isize;
    unsafe {
        let _ = EnumWindows(Some(callback), LPARAM(lparam));
    }
    ctx.list
}

// ---------------------------------------------------------------------------
// Resolve: which window a request means
// ---------------------------------------------------------------------------

/// The window a request means: by id, app/bundle/title, or the stuck one.
/// Mirrors `Operate.swift resolve(_:)`.
pub(crate) fn resolve(command: &Value) -> Result<Win, Value> {
    let spec = command
        .get("window")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if spec.is_empty() {
        let stuck = stuck_hwnd().ok_or_else(|| {
            json!({ "ok": false, "error": "TAKO 现在没有粘在窗口上" })
        })?;
        return from_hwnd(stuck, false).ok_or_else(|| {
            json!({ "ok": false, "error": "TAKO 现在没有粘在窗口上" })
        });
    }

    // A task is tied to its window by id; the owner may have moved it off screen.
    if let Ok(id) = spec.parse::<i64>() {
        let all = enumerate(false);
        if let Some(win) = all.into_iter().find(|w| w.id() == id) {
            return Ok(win);
        }
        return Err(json!({ "ok": false, "error": format!("没找到窗口“{spec}”，它可能没打开") }));
    }

    let key = spec.to_lowercase();
    fn hits<'a>(list: &'a [Win], key: &str) -> Vec<&'a Win> {
        list.iter()
            .filter(|w| {
                w.app.to_lowercase().contains(key)
                    || w.bundle.to_lowercase().contains(key)
                    || w.title.to_lowercase().contains(key)
            })
            .collect()
    }
    let area = |w: &&Win| (w.rect.right - w.rect.left) * (w.rect.bottom - w.rect.top);

    let on_screen = enumerate(true);
    if let Some(win) = hits(&on_screen, &key).into_iter().max_by_key(area) {
        return Ok(win.clone());
    }
    let all: Vec<Win> = enumerate(false)
        .into_iter()
        .filter(|w| !w.title.is_empty())
        .collect();
    if let Some(win) = hits(&all, &key).into_iter().max_by_key(area) {
        return Ok(win.clone());
    }
    Err(json!({ "ok": false, "error": format!("没找到窗口“{spec}”，它可能没打开") }))
}

/// The "this step needs the real pointer/keyboard" answer shape, mirrored from
/// the Mac's `waitForFront`. `why`: `not_front` | `covered` | `hand_moving`.
/// Reserved for the step/fill fallback: when background `PostMessage` cannot
/// act and the only remaining way is real input, this goes back to the panel.
#[allow(dead_code)]
pub(crate) fn needs_front(win: &Win, why: &str) -> Value {
    let error = match why {
        "not_front" => format!("这一步后台做不了：要真键鼠，{} 不在前台", win.app),
        "covered" => format!("这一步后台做不了：{} 自己的另一个窗口盖着它", win.app),
        _ => format!("这一步后台做不了：要真键鼠，{} 在前台但用户的手一直在动", win.app),
    };
    json!({
        "ok": false,
        "needsFront": true,
        "why": why,
        "id": win.id(),
        "app": win.app,
        "bundle": win.bundle,
        "error": error,
    })
}

// ---------------------------------------------------------------------------
// Step evidence (the task tier of `recorder/`)
// ---------------------------------------------------------------------------

/// One pair of frames per action, owned by the polling thread.
///
/// This is the whole of the task tier: no process, no port, no timer. The
/// frames are taken where the window handle already is, so the cost is one
/// `PrintWindow` plus a file write per half-step, and a step that cannot be
/// captured costs nothing and says `capture_unavailable`.
///
/// The ambient tier (`Recorder`'s resident loop) is deliberately not started
/// here: it is a product with its own switch, and this round only wires the
/// tier that rides on the hands.
pub(crate) struct Steps {
    privacy: Privacy,
    capture: ChainCapture,
    ocr: OcrProcess,
    uia: UiaText,
    /// Hash of the previous frame in this session, for `changed`.
    previous: Option<Hash>,
    root: std::path::PathBuf,
    /// How many actions this session has reported, so `steps[i]` has an index.
    taken: u32,
}

impl Steps {
    pub(crate) fn new() -> Steps {
        let root = std::env::var_os("LOCALAPPDATA")
            .map(|p| std::path::PathBuf::from(p).join("Tako").join("timeline"))
            .unwrap_or_else(|| std::env::temp_dir().join("tako-timeline"));
        let mut privacy = Privacy::default();
        // The task tier is the default one in `docs/TIMELINE.md`: two frames
        // per action, only while the hands are acting. `Consent::Explicit` is
        // written out because enabling capture is a decision, not a default
        // that drifted; the five switches in the panel land later.
        privacy.set_enabled(true, Some(Consent::Explicit));
        privacy.set_paused(false);
        privacy.root = root.clone();
        Steps {
            privacy,
            capture: ChainCapture {
                desktop: Box::new(GdiCapture::desktop()),
                window: Box::new(GdiCapture::window()),
                last_backend: None,
            },
            // No OCR binary ships with this build: `text::read` tries UIA, then
            // OCR (which answers "not wired"), then gives up honestly.
            ocr: OcrProcess::new(std::path::PathBuf::from("")),
            uia: UiaText::new(),
            previous: None,
            root,
            taken: 0,
        }
    }

    fn target(win: &Win) -> WindowRef {
        WindowRef {
            hwnd: win.id() as isize,
            title: win.title.clone(),
            process: win.bundle.clone(),
            minimized: unsafe { IsIconic(win.hwnd) }.0 != 0,
        }
    }

    pub(crate) fn before(&mut self, win: &Win) -> ShotTaken {
        let mut recorder = StepRecorder {
            privacy: &self.privacy,
            capture: &mut self.capture,
            ocr: &mut self.ocr,
            uia: &mut self.uia,
            previous: self.previous,
            root: self.root.clone(),
        };
        let taken = recorder.before(&Self::target(win), "before");
        self.previous = recorder.previous;
        taken
    }

    pub(crate) fn after(&mut self, win: &Win) -> ShotTaken {
        let mut recorder = StepRecorder {
            privacy: &self.privacy,
            capture: &mut self.capture,
            ocr: &mut self.ocr,
            uia: &mut self.uia,
            previous: self.previous,
            root: self.root.clone(),
        };
        let taken = recorder.after(&Self::target(win), "after");
        self.previous = recorder.previous;
        taken
    }

    /// Hang the pair on the step that is already going back to the brain:
    /// `steps[i].shots` on `/agent/job`, `_meta.shots` on ACP's `tool_call`.
    pub(crate) fn attach(&mut self, result: &mut Value, action: &str, win: &Win, before: ShotTaken, after: ShotTaken) {
        self.taken += 1;
        result["step"] = json!(self.taken);
        result["shots"] = shots_json(self.taken, action, &win.title, &before, &after);
    }
}

// ---------------------------------------------------------------------------
// Command dispatch
// ---------------------------------------------------------------------------

fn run(command: &Value, steps: &mut Steps) -> Value {
    // A freefall session is running its own input engine on this desktop. Two engines do not
    // take turns well: they race for focus and the person loses track of who is acting. Answer
    // honestly and do nothing (`agent::busy()`).
    if crate::agent::busy() {
        return json!({
            "ok": false,
            "busy": "freefall",
            "error": "freefall 正在这个桌面上干活，UIA 执行器这次不动手",
        });
    }
    let name = command.get("command").and_then(|v| v.as_str()).unwrap_or("");
    match name {
        "windows" => cmd_windows(),
        "resolve" => cmd_resolve(command),
        "titles" => json!({ "ok": false, "lines": [], "others": [] }),
        "look" => cmd_look(command),
        "point" => cmd_point(command, steps),
        "bringForward" => cmd_bring_forward(command),
        "isBack" => cmd_is_back(command),
        "click" | "fill" => crate::reach::run(name, command, steps),
        // followTo / followDone / script / openDocument / closeDocument /
        // closeFileChooser / entrustedSync / filePermission / endSteps /
        // listenStart / listenStop / about / step / fill / chatMessages /
        // openChat / arrivalWatching / entrustedWake / refreshSystemSources …
        // none of these have been ported to Windows yet.
        _ => json!({ "ok": false, "error": "Windows 上还没有这条命令" }),
    }
}

fn cmd_windows() -> Value {
    let windows: Vec<Value> = enumerate(true)
        .into_iter()
        .map(|w| {
            json!({
                "id": w.id(),
                "app": w.app,
                "title": w.title,
                "stuck": w.stuck,
            })
        })
        .collect();
    json!({ "ok": true, "windows": windows })
}

fn cmd_resolve(command: &Value) -> Value {
    match resolve(command) {
        Ok(w) => json!({
            "ok": true,
            "id": w.id(),
            "app": w.app,
            "bundle": w.bundle,
            "title": w.title,
            "frame": w.frame(),
            "stuck": w.stuck,
        }),
        Err(error) => error,
    }
}

// ---------------------------------------------------------------------------
// UI Automation: look / point
// ---------------------------------------------------------------------------

struct UiaNode {
    name: String,
    value: String,
    role: i32,
    /// The Win32 window class, read only for `Pane` nodes (see `uia_node`): classic Notepad reports
    /// its page as a `Pane` whose class is `Edit`, and the role alone cannot tell that from a frame.
    class: String,
    rect: Option<RECT>,
    element: IUIAutomationElement,
}

fn bstr_string(b: BSTR) -> String {
    String::try_from(&b).unwrap_or_default()
}

fn variant_text(v: &VARIANT) -> String {
    BSTR::try_from(v)
        .map(|b| bstr_string(b))
        .unwrap_or_default()
}

fn role_name(role: i32) -> &'static str {
    match role {
        x if x == UIA_ButtonControlTypeId.0 => "Button",
        x if x == UIA_CheckBoxControlTypeId.0 => "CheckBox",
        x if x == UIA_ComboBoxControlTypeId.0 => "ComboBox",
        x if x == UIA_EditControlTypeId.0 => "Edit",
        x if x == UIA_HyperlinkControlTypeId.0 => "Hyperlink",
        x if x == UIA_ListItemControlTypeId.0 => "ListItem",
        x if x == UIA_MenuItemControlTypeId.0 => "MenuItem",
        x if x == UIA_RadioButtonControlTypeId.0 => "RadioButton",
        x if x == UIA_SliderControlTypeId.0 => "Slider",
        x if x == UIA_TabItemControlTypeId.0 => "TabItem",
        x if x == UIA_TextControlTypeId.0 => "Text",
        x if x == UIA_DataItemControlTypeId.0 => "DataItem",
        x if x == UIA_DocumentControlTypeId.0 => "Document",
        x if x == UIA_SplitButtonControlTypeId.0 => "SplitButton",
        x if x == UIA_PaneControlTypeId.0 => "Pane",
        x if x == UIA_ImageControlTypeId.0 => "Image",
        _ => "Custom",
    }
}

/// Roles the Mac lists as pressable; the Windows equivalents below.
fn is_pressable(role: i32) -> bool {
    matches!(
        role,
        x if [
            UIA_ButtonControlTypeId.0,
            UIA_CheckBoxControlTypeId.0,
            UIA_ComboBoxControlTypeId.0,
            UIA_EditControlTypeId.0,
            UIA_HyperlinkControlTypeId.0,
            UIA_ListItemControlTypeId.0,
            UIA_MenuItemControlTypeId.0,
            UIA_RadioButtonControlTypeId.0,
            UIA_SliderControlTypeId.0,
            UIA_TabItemControlTypeId.0,
            UIA_DataItemControlTypeId.0,
            UIA_SplitButtonControlTypeId.0,
        ]
        .contains(&x)
    )
}

fn uia_node(el: &IUIAutomationElement) -> Option<UiaNode> {
    unsafe {
        let name = el.CurrentName().map(bstr_string).unwrap_or_default();
        let value = el
            .GetCurrentPropertyValue(UIA_ValueValuePropertyId)
            .map(|v| variant_text(&v))
            .unwrap_or_default();
        let role = el.CurrentControlType().map(|r| r.0).unwrap_or(0);
        // One extra cross-process call, and only where the answer is used: a `Pane` may be the page
        // (class `Edit`) or a frame, and the class is the only thing that separates them.
        let class = if role == UIA_PaneControlTypeId.0 {
            el.CurrentClassName().map(bstr_string).unwrap_or_default()
        } else {
            String::new()
        };
        let rect = el.CurrentBoundingRectangle().ok();
        Some(UiaNode {
            name,
            value,
            role,
            class,
            rect,
            element: el.clone(),
        })
    }
}

/// Walk the subtree with depth / node / time caps, like `Controller.survey`.
fn walk_tree(
    walker: &IUIAutomationTreeWalker,
    element: &IUIAutomationElement,
    depth: i32,
    visited: &mut i32,
    began: Instant,
    nodes: &mut Vec<UiaNode>,
) {
    if depth >= 40 || *visited >= 6000 || began.elapsed() > Duration::from_millis(2500) {
        return;
    }
    *visited += 1;
    if let Some(node) = uia_node(element) {
        nodes.push(node);
    }

    let mut child = match unsafe { walker.GetFirstChildElement(element) } {
        Ok(child) => Some(child),
        Err(_) => None,
    };
    while let Some(current) = child {
        walk_tree(walker, &current, depth + 1, visited, began, nodes);
        child = match unsafe { walker.GetNextSiblingElement(&current) } {
            Ok(next) => Some(next),
            Err(_) => None,
        };
    }
}

fn uia_root(hwnd: HWND) -> Result<(IUIAutomation, IUIAutomationElement), String> {
    let automation: IUIAutomation = unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_ALL) }
        .map_err(|_| "没有界面自动化权限，看不到窗口里的东西".to_string())?;
    let root = unsafe { automation.ElementFromHandle(hwnd) }
        .map_err(|_| "没有界面自动化权限，看不到窗口里的东西".to_string())?;
    Ok((automation, root))
}

/// Normalize whitespace and case for matching, the way the Mac's `Hands.normalize` does.
fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

fn cmd_look(command: &Value) -> Value {
    let win = match resolve(command) {
        Ok(win) => win,
        Err(error) => return error,
    };

    // A minimized / hidden window gives UIA nothing real to read.
    if unsafe { IsWindowVisible(win.hwnd) }.0 == 0
        || (win.rect.right - win.rect.left) <= 0
        || (win.rect.bottom - win.rect.top) <= 0
    {
        return json!({ "ok": false, "error": "这个窗口现在看不到（可能最小化了、应用被隐藏，或不在当前桌面）" });
    }

    let (automation, root) = match uia_root(win.hwnd) {
        Ok(pair) => pair,
        Err(error) => return json!({ "ok": false, "error": error }),
    };
    let walker = match unsafe { automation.RawViewWalker() } {
        Ok(walker) => walker,
        Err(_) => return json!({ "ok": false, "error": "没有界面自动化权限，看不到窗口里的东西" }),
    };

    let mut nodes: Vec<UiaNode> = Vec::new();
    let mut visited = 0i32;
    walk_tree(&walker, &root, 0, &mut visited, Instant::now(), &mut nodes);

    let mut lines: Vec<String> = Vec::new();
    let mut elements: Vec<String> = Vec::new();
    let origin = win.rect;

    for node in &nodes {
        let label = if !node.name.is_empty() { node.name.clone() } else { node.value.clone() };
        if label.chars().count() > 1 && lines.join("\n").chars().count() < 9000 {
            lines.push(label);
        }

        if !is_pressable(node.role) || elements.len() >= 300 {
            continue;
        }
        let Some(rect) = node.rect else { continue };
        let w = rect.right - rect.left;
        let h = rect.bottom - rect.top;
        if w <= 2 || h <= 2 {
            continue;
        }
        let x = rect.left - origin.left;
        let y = rect.top - origin.top;
        if x + w < 0 || y + h < 0 || x > (origin.right - origin.left) || y > (origin.bottom - origin.top) {
            continue;
        }
        let shown = if node.value.is_empty() || node.value == node.name {
            String::new()
        } else {
            format!(" = \"{}\"", node.value)
        };
        elements.push(format!(
            "[{}] {} \"{}\"{} ({},{},{},{})",
            elements.len(),
            role_name(node.role),
            node.name,
            shown,
            x,
            y,
            w,
            h
        ));
    }

    json!({
        "ok": true,
        "id": win.id(),
        "app": win.app,
        "title": win.title,
        "text": lines.join("\n"),
        "elements": elements.join("\n"),
    })
}

// ---------------------------------------------------------------------------
// Overlay ring: the mark a `point` asks for, drawn without taking the foreground
// ---------------------------------------------------------------------------

/// Draw the ink ring over `screen` (physical pixels).
///
/// The ring has a window of its own now (`ink.rs`): frameless, transparent, click-through, out of
/// the taskbar, never focused. It used to be a Win32 layered window painted pixel by pixel right
/// here, and that path slept the whole 900 ms on this thread — the one serving the brain — so
/// `point` answered late while the second frame was still taken after the ring was destroyed. Now
/// the window is shown and hides itself; `false` still means nothing was drawn at all, which is
/// what lets `point` say so instead of reporting a mark nobody can see.
fn show_marker(screen: RECT) -> bool {
    crate::ink::show(crate::ink::Rect {
        x: screen.left,
        y: screen.top,
        w: screen.right - screen.left,
        h: screen.bottom - screen.top,
    })
}

fn cmd_point(command: &Value, steps: &mut Steps) -> Value {
    let win = match resolve(command) {
        Ok(win) => win,
        Err(error) => return error,
    };
    // The picture before the ink ring goes up, then the ring, then the picture
    // of it: the panel's "what it saw" must include what it acted on. A step
    // that never acted (no text, no element, no marker) still reports its
    // before frame and says the after half is missing — `not_acted` — instead
    // of pretending the window looked the same.
    let before = steps.before(&win);
    let mut out = point_within(command, &win);
    let acted = out.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let after = if acted {
        steps.after(&win)
    } else {
        ShotTaken::missing("not_acted")
    };
    steps.attach(&mut out, "mark", &win, before, after);
    out
}

/// The element `want` names, as a screen rect, drawing nothing.
///
/// `point` rings this rect; `reach` clicks or fills it. Both answer to the same
/// walk, so the rect the ring agreed with is the rect the click uses.
pub(crate) fn locate(win: &Win, want: &str) -> Result<RECT, Value> {
    let want = normalize(want);
    if want.is_empty() {
        return Err(json!({ "ok": false, "error": "没有要找的文字" }));
    }
    let (automation, root) =
        uia_root(win.hwnd).map_err(|error| json!({ "ok": false, "error": error }))?;
    let walker = unsafe { automation.RawViewWalker() }
        .map_err(|_| json!({ "ok": false, "error": "没有界面自动化权限，看不到窗口里的东西" }))?;

    let mut nodes: Vec<UiaNode> = Vec::new();
    let mut visited = 0i32;
    walk_tree(&walker, &root, 0, &mut visited, Instant::now(), &mut nodes);

    let found = nodes
        .iter()
        .find(|node| normalize(&format!("{} {}", node.name, node.value)).contains(&want))
        .or_else(|| {
            nodes
                .iter()
                .find(|node| normalize(&format!("{}{}", node.name, node.value)).contains(&want))
        })
        .ok_or_else(|| json!({ "ok": false, "error": "这段字不在这个窗口里，没有找到" }))?;

    if let Ok(pattern) =
        unsafe { found.element.GetCurrentPatternAs::<IScrollItemProvider>(UIA_ScrollItemPatternId) }
    {
        let _ = unsafe { pattern.ScrollIntoView() };
        std::thread::sleep(Duration::from_millis(150));
    }

    match unsafe { found.element.CurrentBoundingRectangle() } {
        Ok(rect) => Ok(rect),
        Err(_) => found
            .rect
            .ok_or_else(|| json!({ "ok": false, "error": "这段字不在这个窗口里，没有找到" })),
    }
}

/// The window's own typing area: the biggest `Edit`/`Document`/`Edit`-classed `Pane` inside it.
///
/// `locate` looks for words; this looks for the thing words go into, which is what a check on an
/// empty Notepad needs and what a text search cannot answer. UIA only — the coordinate path is not
/// taken, not even as a fallback.
pub(crate) fn locate_document(win: &Win) -> Result<RECT, Value> {
    let (automation, root) =
        uia_root(win.hwnd).map_err(|error| json!({ "ok": false, "error": error }))?;
    let walker = unsafe { automation.RawViewWalker() }
        .map_err(|_| json!({ "ok": false, "error": "没有界面自动化权限，看不到窗口里的东西" }))?;

    let mut nodes: Vec<UiaNode> = Vec::new();
    let mut visited = 0i32;
    walk_tree(&walker, &root, 0, &mut visited, Instant::now(), &mut nodes);

    let areas = nodes
        .iter()
        .filter(|node| is_text_area(node))
        .filter_map(|node| node.rect);
    widest(areas).ok_or_else(|| {
        // Where it looked, when it found nothing: a window that answers at all but shows no typing
        // area is usually a shell whose real content lives in a child HWND the walk did not enter,
        // and "0 controls" and "88 controls, none of them typed into" need different next steps.
        let typed = nodes.iter().filter(|node| is_text_area(node)).count();
        json!({ "ok": false, "error": format!("这个窗口里没有能打字的地方（走了 {} 个控件，其中 {} 个是能打字的但没给出位置）", nodes.len(), typed) })
    })
}

/// What the window's typing area holds right now.
///
/// The one honest answer to "did the fill land". A posting path can only say the characters were
/// delivered (`verified: false`); on Win11's Notepad the posting goes to a frame that passes it to
/// nobody, so `ok` alone reads as success while the document is untouched. UIA's text pattern is
/// what the owner's own screen shows; when there is no typing area, or no pattern to read it with,
/// the answer is `None` and nothing may claim the text arrived.
///
/// Some windows have the text pattern and some only promise it: the CI runner's classic Notepad
/// answers `Unsupported Pattern.`, and until this fallback existed every read there said `?` — which
/// reads as an empty document to `may_replace`, to `ours`, and to `fill`'s read-back chain, so the one
/// thing the run existed to answer became unanswerable. The control itself still answers
/// `WM_GETTEXT`; that is the same window the writes go to, asked in its own words.
pub(crate) fn document_text(win: &Win) -> Option<String> {
    match text_pattern_text(win) {
        Some(text) => Some(text),
        None => message_text(text_area_hwnd(win)?),
    }
}

/// The document as UIA's text pattern reports it, when the window has that pattern at all.
fn text_pattern_text(win: &Win) -> Option<String> {
    let area = text_area(win)?;
    let pattern = unsafe {
        area.element
            .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
    }
    .ok()?;
    let range = unsafe { pattern.DocumentRange() }.ok()?;
    let text = unsafe { range.GetText(-1) }.ok()?;
    Some(bstr_string(text))
}

/// The document as the control itself reports it: `WM_GETTEXTLENGTH` then `WM_GETTEXT`.
///
/// `Some("")` and `None` are different answers here and the difference is the whole point: an empty
/// document is one the hands may write into, an unreadable one is not. A window that does not pump
/// messages is given the same one second `fill`'s write allows, so a hung window can slow this read
/// down but never stall the check on it.
fn message_text(hwnd: HWND) -> Option<String> {
    const WAIT_MS: u32 = 1000;
    let mut out = 0usize;
    unsafe {
        SendMessageTimeoutW(hwnd, WM_GETTEXTLENGTH, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, WAIT_MS, Some(&mut out))
    };
    // Zero characters and "no reply at all" are the same value in this message, so zero is read as
    // an empty document. A window that never answers is caught where it matters: every write path
    // reports its own timeout as a write that did not happen, and nothing downstream treats this
    // read as proof that the text arrived.
    let want = out;
    if want == 0 {
        return Some(String::new());
    }
    // Room for the characters asked for plus the terminator `WM_GETTEXT` writes.
    let mut buf = vec![0u16; want + 1];
    unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_GETTEXT,
            WPARAM(want + 1),
            LPARAM(buf.as_mut_ptr() as isize),
            SMTO_ABORTIFHUNG,
            WAIT_MS,
            Some(&mut out),
        )
    };
    if out == 0 {
        return None;
    }
    // The reply is the number of characters copied, which can be short of what was asked for.
    buf.truncate(out.min(want));
    Some(String::from_utf16_lossy(&buf))
}

/// Put a value into the window's typing area through UIA, the way a screen reader would.
///
/// The only write UIA offers is "this is the new value" — no append, and no caret. Callers that
/// mean to add a line must check the document is empty first; this function does exactly what it
/// says and nothing about what that means for the owner's text.
pub(crate) fn set_document_value(win: &Win, text: &str) -> Option<()> {
    let area = text_area(win)?;
    let pattern = unsafe {
        area.element
            .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
    }
    .ok()?;
    unsafe { pattern.SetValue(&BSTR::from(text)) }.ok()?;
    Some(())
}

/// The typing area itself, the node both the read and the writes go to: the largest `Edit` /
/// `Document` in the window, since Notepad's Find box and status line are smaller and also `Edit`.
fn text_area(win: &Win) -> Option<UiaNode> {
    let (automation, root) = uia_root(win.hwnd).ok()?;
    let walker = unsafe { automation.RawViewWalker() }.ok()?;
    let mut nodes: Vec<UiaNode> = Vec::new();
    let mut visited = 0i32;
    walk_tree(&walker, &root, 0, &mut visited, Instant::now(), &mut nodes);
    nodes.into_iter().filter(is_text_area).max_by_key(|node| {
        node.rect
            .map(|rect| (rect.right - rect.left) as i64 * (rect.bottom - rect.top) as i64)
            .unwrap_or(-1)
    })
}

/// The control's own window handle, for the messages that act on windows rather than on elements.
///
/// `WM_SETTEXT` takes an `hwnd`, and the class that answers it is not always `Edit` (Win11's Notepad
/// draws its page itself), so the handle is taken from the node UIA already found — the same one the
/// read-back uses, which is what makes the write and the check talk about the same control.
pub(crate) fn text_area_hwnd(win: &Win) -> Option<HWND> {
    let area = text_area(win)?;
    let hwnd = unsafe { area.element.CurrentNativeWindowHandle() }.ok()?;
    (!hwnd.0.is_null()).then_some(hwnd)
}

/// The window's title as it is now, for the one thing only the title can say: whether the app
/// believes the document changed. Notepad marks an edited document with a leading `*`.
pub(crate) fn title_now(hwnd: HWND) -> String {
    window_title(hwnd)
}

/// Whether a node is something the owner types into.
fn is_text_area(node: &UiaNode) -> bool {
    text_area_role(node.role, &node.class)
}

/// The role/class judgement `is_text_area` is: `Edit` and `Document` as they are, and a `Pane`
/// whose class is a Win32 `Edit` — classic Notepad's page, measured on the CI runner's Windows.
fn text_area_role(role: i32, class: &str) -> bool {
    role == UIA_EditControlTypeId.0
        || role == UIA_DocumentControlTypeId.0
        || (role == UIA_PaneControlTypeId.0 && class.eq_ignore_ascii_case("edit"))
}

/// The largest of these rects, by area; a rect with no area is not a target.
///
/// The biggest one is the document: Notepad's Find box and its status line are small and also `Edit`
/// or `Text`, and ringing one of those would mark the wrong thing.
fn widest(rects: impl Iterator<Item = RECT>) -> Option<RECT> {
    rects
        .filter(|rect| rect.right > rect.left && rect.bottom > rect.top)
        .max_by_key(|rect| (rect.right - rect.left) as i64 * (rect.bottom - rect.top) as i64)
}

fn point_within(command: &Value, win: &Win) -> Value {
    let want = normalize(command.get("text").and_then(|v| v.as_str()).unwrap_or(""));

    if want.is_empty() {
        return json!({ "ok": false, "error": "没有要找的文字" });
    }

    let (automation, root) = match uia_root(win.hwnd) {
        Ok(pair) => pair,
        Err(error) => return json!({ "ok": false, "error": error }),
    };
    let walker = match unsafe { automation.RawViewWalker() } {
        Ok(walker) => walker,
        Err(_) => return json!({ "ok": false, "error": "没有界面自动化权限，看不到窗口里的东西" }),
    };

    let mut nodes: Vec<UiaNode> = Vec::new();
    let mut visited = 0i32;
    walk_tree(&walker, &root, 0, &mut visited, Instant::now(), &mut nodes);

    // Exact first: name/value normalized contains the target. Tolerant pass:
    // the same comparison after whitespace folding on both sides.
    let found = nodes.iter().find(|node| {
        let here = normalize(&format!("{} {}", node.name, node.value));
        here.contains(&want)
    }).or_else(|| {
        nodes.iter().find(|node| {
            let here = normalize(&format!("{}{}", node.name, node.value));
            here.contains(&want)
        })
    });

    let Some(found) = found else {
        return json!({ "ok": false, "error": "这段字不在这个窗口里，没有标" });
    };

    // Bring the item into view if it supports it, then read its current rect.
    if let Ok(pattern) = unsafe {
        found.element.GetCurrentPatternAs::<IScrollItemProvider>(UIA_ScrollItemPatternId)
    } {
        let _ = unsafe { pattern.ScrollIntoView() };
        std::thread::sleep(Duration::from_millis(150));
    }
    let rect = match unsafe { found.element.CurrentBoundingRectangle() } {
        Ok(rect) => rect,
        Err(_) => match found.rect {
            Some(rect) => rect,
            None => return json!({ "ok": false, "error": "这段字不在这个窗口里，没有标" }),
        },
    };

    let x = rect.left - win.rect.left;
    let y = rect.top - win.rect.top;
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    let seen = unsafe { GetForegroundWindow() }.0 == win.hwnd.0
        && unsafe { IsWindowVisible(win.hwnd) }.0 != 0;

    // Draw the ink ring on screen. The overlay is click-through and never takes
    // the foreground; if it cannot be made we say so instead of claiming marked.
    let screen = RECT {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    };
    if !show_marker(screen) {
        return json!({ "ok": false, "error": "找到了位置，但画不出来" });
    }
    json!({ "ok": true, "seen": seen, "at": [x, y, w, h], "marked": true })
}

fn cmd_bring_forward(command: &Value) -> Value {
    let win = match resolve(command) {
        Ok(win) => win,
        Err(error) => return error,
    };
    // No SetForegroundWindow: that steals focus. Raise the window in z-order
    // and show it without activating; the real pointer is never touched.
    if unsafe { IsIconic(win.hwnd) }.0 != 0 {
        let _ = unsafe { ShowWindow(win.hwnd, SW_RESTORE) };
    }
    let _ = unsafe {
        SetWindowPos(
            win.hwnd,
            HWND_TOP,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )
    };
    json!({ "ok": true })
}

fn cmd_is_back(command: &Value) -> Value {
    let win = match resolve(command) {
        Ok(win) => win,
        Err(error) => return error,
    };

    let front = unsafe { GetForegroundWindow() }.0 == win.hwnd.0
        && unsafe { IsWindowVisible(win.hwnd) }.0 != 0;

    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    let _ = unsafe { GetLastInputInfo(&mut info) };
    let now = unsafe { GetTickCount64() };
    let input = now.saturating_sub(info.dwTime as u64) as f64 / 1000.0;

    // The Mac counts mouse move / press / wheel / key within one second as the
    // owner still at the machine; GetLastInputInfo covers all of those.
    let idle = input > 1.0;
    json!({ "ok": front && idle, "front": front, "app": win.app, "input": input })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win() -> Win {
        Win {
            hwnd: HWND(std::ptr::null_mut()),
            pid: 0,
            bundle: "c:\\windows\\system32\\notepad.exe".to_string(),
            app: "notepad".to_string(),
            title: "无标题 - 记事本".to_string(),
            rect: RECT::default(),
            stuck: false,
        }
    }

    fn shot(path: &str) -> ShotTaken {
        ShotTaken {
            id: None,
            path: Some(path.to_string()),
            width: 800,
            height: 600,
            bytes: 1234,
            phash: Some(Hash(0xDEAD_BEEF)),
            changed: Some(false),
            reason: None,
        }
    }

    #[test]
    fn the_task_tier_starts_on_without_the_ambient_one() {
        let steps = Steps::new();
        assert!(steps.privacy.enabled, "the task tier is the default tier");
        assert!(!steps.privacy.paused);
        assert_eq!(steps.privacy.mode, crate::policy::Mode::Task);
        assert!(!steps.root.as_os_str().is_empty(), "frames need somewhere to go");
        assert_eq!(steps.taken, 0);
    }

    #[test]
    fn a_step_carries_its_pair_of_shots_and_its_index() {
        let mut steps = Steps::new();
        let w = win();
        let mut result = json!({ "ok": true, "marked": true });
        steps.attach(&mut result, "mark", &w, shot("C:\\a\\before.bmp"), shot("C:\\a\\after.bmp"));
        assert_eq!(result["ok"], true, "the action's own answer is not lost");
        assert_eq!(result["step"], 1);
        assert_eq!(result["shots"]["step"], 1);
        assert_eq!(result["shots"]["action"], "mark");
        assert_eq!(result["shots"]["window"], "无标题 - 记事本");
        assert_eq!(result["shots"]["before"]["available"], true);
        assert_eq!(result["shots"]["after"]["available"], true);
        assert!(result["shots"].get("capture_unavailable").is_none());

        // The second action is step 2: the panel can order two pictures of the
        // same window without guessing which came first.
        let mut second = json!({ "ok": true });
        steps.attach(&mut second, "mark", &w, shot("C:\\a\\b2.bmp"), shot("C:\\a\\a2.bmp"));
        assert_eq!(second["step"], 2);
    }

    #[test]
    fn a_step_that_never_acted_says_the_after_half_is_missing() {
        let mut steps = Steps::new();
        let mut result = json!({ "ok": false, "error": "这段字不在这个窗口里，没有标" });
        let before = shot("C:\\a\\before.bmp");
        steps.attach(&mut result, "mark", &win(), before, ShotTaken::missing("not_acted"));
        assert_eq!(result["shots"]["before"]["available"], true);
        assert_eq!(result["shots"]["after"]["available"], false);
        assert_eq!(result["shots"]["after"]["reason"], "not_acted");
        assert_eq!(result["shots"]["capture_unavailable"], true);
    }

    #[test]
    fn the_document_is_the_biggest_thing_to_type_in() {
        let rect = |left: i32, top: i32, right: i32, bottom: i32| RECT { left, top, right, bottom };
        // A Find box, a rect the tree reports with no area, the page, and the status line.
        let found = widest(
            vec![
                rect(0, 0, 120, 24),
                rect(300, 300, 300, 420),
                rect(0, 80, 900, 700),
                rect(0, 700, 900, 724),
            ]
            .into_iter(),
        );
        assert_eq!(found, Some(rect(0, 80, 900, 700)), "the page, not the Find box or the status line");
        assert_eq!(widest(Vec::new().into_iter()), None, "nothing to type in says so");
    }

    #[test]
    fn a_pane_that_is_a_win32_edit_is_a_page_too() {
        // Measured on the CI runner's Windows (`.ci/eyes.txt`): classic Notepad reports its page as
        // `ControlType.Pane` with class `Edit`, and nothing else about it says "type here".
        assert!(text_area_role(UIA_PaneControlTypeId.0, "Edit"), "the classic page");
        assert!(text_area_role(UIA_PaneControlTypeId.0, "edit"), "class names are not case-sensitive");
        assert!(!text_area_role(UIA_PaneControlTypeId.0, "msctls_statusbar32"), "the status line is not a page");
        assert!(!text_area_role(UIA_PaneControlTypeId.0, ""), "a Pane with no class says nothing");
        assert!(text_area_role(UIA_EditControlTypeId.0, ""), "an Edit needs no class");
        assert!(text_area_role(UIA_DocumentControlTypeId.0, ""), "a Document needs no class");
        assert!(
            !text_area_role(UIA_TextControlTypeId.0, "Edit"),
            "a label whose class happens to read Edit is not a page"
        );
    }
}
