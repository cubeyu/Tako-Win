//! The speech bubble: a small card that floats beside the octopus.
//!
//! The goo window is 180×180 and holds nothing but canvas, so a bubble cannot live inside it —
//! growing that window would move the body and drag the docking geometry along with it. This is a
//! third window instead: frameless, transparent, always on top, out of the taskbar, never focused.
//!
//! `place` and `hold_ms_for` are the only parts with a right answer, so they are the only parts
//! with tests.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

/// The bubble's window as configured, used when the live size cannot be read back.
const SAY_W: i32 = 320;
const SAY_H: i32 = 92;

/// Clear space between the body's window and the bubble.
pub(crate) const GAP: i32 = 8;

/// How long a sentence stays up at the very least, unless a newer one replaces it.
const HOLD_BASE_MS: u64 = 3000;

/// Time the bubble needs to reach the end of a sentence. These two numbers are the ones
/// `say.html` writes with (`REVEAL_MS`, `PAUSE_MS`); the card is hidden on this side, so the shell
/// has to know how long the writing takes instead of being told.
const REVEAL_PER_CHAR_MS: u64 = 55;
const PAUSE_MS: u64 = 180;

/// The same punctuation `say.html` takes a breath after.
const BREAKS: &str = "，。！？；：、…—,.!?;:";

/// Left over after the last character lands, so the sentence is readable rather than snatched away.
const TAIL_MS: u64 = 1600;

/// Ceiling, so a pasted paragraph does not park a card on the desktop for a minute.
const HOLD_MAX_MS: u64 = 12_000;

/// A rectangle in physical pixels, origin at the desktop's top-left — the same shape the Win32
/// calls this crate already speaks hand back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Where the bubble's top-left goes.
///
/// Above the body by default, centred on it. When the top of the screen is too close it flips
/// below; when neither side fits it stays above and is clamped. Horizontally it is clamped into
/// the screen, so a body parked against an edge does not push half the sentence off the desktop.
///
/// The screen rect carries its own origin, which is what keeps a second monitor at x=1920 from
/// being clamped back onto the first.
pub(crate) fn place(goo: Rect, size: (i32, i32), screen: Rect) -> (i32, i32) {
    let (w, h) = size;

    let mut x = goo.x + goo.w / 2 - w / 2;
    let mut y = goo.y - h - GAP;

    if y < screen.y {
        let below = goo.y + goo.h + GAP;
        y = if below + h <= screen.y + screen.h {
            below
        } else {
            screen.y
        };
    }

    let max_x = (screen.x + screen.w - w).max(screen.x);
    let max_y = (screen.y + screen.h - h).max(screen.y);
    x = x.clamp(screen.x, max_x);
    y = y.clamp(screen.y, max_y);

    (x, y)
}

/// How long to leave the bubble up for `text`: as long as it takes to write it, plus a tail.
///
/// Derived rather than guessed — a fixed three seconds cuts a long line off half-written. The whole
/// sentence is charged, including the part the card's three-line clamp will never show, because the
/// writing does not stop there either.
pub(crate) fn hold_ms_for(text: &str) -> u64 {
    let mut reveal = 0;
    for ch in text.chars() {
        reveal += REVEAL_PER_CHAR_MS;
        if BREAKS.contains(ch) {
            reveal += PAUSE_MS;
        }
    }
    (reveal + TAIL_MS).clamp(HOLD_BASE_MS, HOLD_MAX_MS)
}

/// Bumped on every sentence, so the timer from an older one cannot hide a newer one.
static SHOWN: AtomicU64 = AtomicU64::new(0);

/// What the last sentence actually put on screen. `show` can only answer "asked"; this is the
/// window's own account, read back after it was shown, so a log can say the card was there without
/// a screenshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Said {
    /// Which sentence this answer belongs to. A card from an older sentence is not this one's, and
    /// quoting its size would make a bubble nobody saw look reported.
    pub serial: u64,
    pub visible: bool,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// How long this sentence was asked to stay up, so a reader can tell "went away on time" from
    /// "went away early".
    pub hold_ms: u64,
    /// When the window answered. The hold counts from here.
    pub at: Instant,
    /// The body rectangle this sentence was placed against, as it was read at that moment. Without
    /// it "8 px above the octopus" is arithmetic nobody can hold up to the pixels: the card reports
    /// where it landed, but not what it landed next to.
    pub body: Option<Rect>,
    /// The screen that rectangle was measured against, because a clamp to an edge is a decision,
    /// and a card against the right edge looks misplaced until the screen is quoted too.
    pub screen: Option<Rect>,
}

static SAID: Mutex<Option<Said>> = Mutex::new(None);

/// How the last sentence ended: whether the card was still up when its hold ran out, and how long
/// it stayed, counted from the window's own answer rather than from the request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Gone {
    pub serial: u64,
    pub visible: bool,
    pub after_ms: u64,
    pub held_ms: u64,
}

static GONE: Mutex<Option<Gone>> = Mutex::new(None);

/// The last thing `show` saw, for a check that has no eye of its own.
pub(crate) fn last_shown() -> Option<Said> {
    SAID.lock().ok().and_then(|slot| *slot)
}

/// How the last sentence ended. `None` until a sentence has been taken down.
pub(crate) fn last_gone() -> Option<Gone> {
    GONE.lock().ok().and_then(|slot| *slot)
}

/// Put `text` in the bubble, place it beside the octopus, show it, and hide it again after
/// `hold_ms` unless something newer has taken its place.
pub(crate) fn show(app: &AppHandle, text: &str, hold_ms: u64) {
    let Some(window) = app.get_webview_window("say") else {
        return;
    };

    // `{:?}` on a `&str` is a quoted Rust literal — the same escaping JS accepts. That is what keeps
    // a sentence with quotes or a backslash in it from ending the eval early.
    let _ = window.eval(format!("window.takoSay && window.takoSay({text:?})"));

    let size = window
        .outer_size()
        .map(|s| (s.width as i32, s.height as i32))
        .unwrap_or((SAY_W, SAY_H));

    let mut body_seen = None;
    let mut screen_seen = None;
    if let Some(goo) = app.get_webview_window("goo") {
        let pos = goo.outer_position().ok();
        let span = goo.outer_size().ok();
        let monitor = goo.current_monitor().ok().flatten();
        if let (Some(pos), Some(span), Some(monitor)) = (pos, span, monitor) {
            let body = Rect {
                x: pos.x,
                y: pos.y,
                w: span.width as i32,
                h: span.height as i32,
            };
            let origin = monitor.position();
            let screen_size = monitor.size();
            let screen = Rect {
                x: origin.x,
                y: origin.y,
                w: screen_size.width as i32,
                h: screen_size.height as i32,
            };
            body_seen = Some(body);
            screen_seen = Some(screen);
            let (x, y) = place(body, size, screen);
            let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
        }
    }

    let _ = window.show();

    let ticket = SHOWN.fetch_add(1, Ordering::SeqCst) + 1;
    // The card's own account of itself, taken after `show`: where it landed and whether it is on
    // screen. Everything above this line is a request; only this part can be reported back.
    let at = Instant::now();
    let mut read_back = Said {
        serial: ticket,
        visible: window.is_visible().unwrap_or(false),
        x: 0,
        y: 0,
        w: size.0,
        h: size.1,
        hold_ms,
        at,
        body: body_seen,
        screen: screen_seen,
    };
    if let Ok(pos) = window.outer_position() {
        read_back.x = pos.x;
        read_back.y = pos.y;
    }
    if let Ok(span) = window.outer_size() {
        read_back.w = span.width as i32;
        read_back.h = span.height as i32;
    }
    if let Ok(mut slot) = SAID.lock() {
        *slot = Some(read_back);
    }

    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(hold_ms));
        if SHOWN.load(Ordering::SeqCst) == ticket {
            if let Some(window) = handle.get_webview_window("say") {
                let _ = window.hide();
                // Read back, not assumed. A window that will not answer counts as still up, because
                // that is the side the owner notices: a card left standing on the desktop.
                let gone = Gone {
                    serial: ticket,
                    visible: window.is_visible().unwrap_or(true),
                    after_ms: hold_ms,
                    held_ms: at.elapsed().as_millis() as u64,
                };
                if let Ok(mut slot) = GONE.lock() {
                    *slot = Some(gone);
                }
            }
        }
    });
}

/// Say one sentence. Returns whether there was a bubble to say it in.
#[tauri::command]
pub(crate) fn say_text(app: AppHandle, text: String) -> bool {
    let there = app.get_webview_window("say").is_some();
    if there {
        show(&app, &text, hold_ms_for(&text));
    }
    there
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1080,
    };
    const SIZE: (i32, i32) = (SAY_W, SAY_H);

    fn body_at(x: i32, y: i32) -> Rect {
        Rect {
            x,
            y,
            w: 180,
            h: 180,
        }
    }

    #[test]
    fn sits_centred_above_the_body() {
        let (x, y) = place(body_at(800, 600), SIZE, SCREEN);
        assert_eq!(x, 800 + 90 - SAY_W / 2);
        assert_eq!(y, 600 - SAY_H - GAP);
    }

    #[test]
    fn flips_below_when_the_top_is_too_close() {
        let (_, y) = place(body_at(800, 20), SIZE, SCREEN);
        assert_eq!(y, 20 + 180 + GAP);
    }

    #[test]
    fn stays_inside_when_neither_side_fits() {
        // 200 px of screen cannot hold 92 px above and below a 180 px body.
        let short = Rect {
            x: 0,
            y: 0,
            w: 1920,
            h: 200,
        };
        let (_, y) = place(body_at(800, 10), SIZE, short);
        assert_eq!(y, 0);
    }

    #[test]
    fn does_not_hang_off_a_side() {
        let (left, _) = place(body_at(0, 600), SIZE, SCREEN);
        assert_eq!(left, 0);
        let (right, _) = place(body_at(1740, 600), SIZE, SCREEN);
        assert_eq!(right, 1920 - SAY_W);
    }

    #[test]
    fn respects_a_second_monitor_origin() {
        // Monitor two starts at x=1920; the bubble must not be clamped back onto monitor one.
        let second = Rect {
            x: 1920,
            y: 0,
            w: 1920,
            h: 1080,
        };
        let (x, _) = place(body_at(2600, 600), SIZE, second);
        assert_eq!(x, 2600 + 90 - SAY_W / 2);
    }

    #[test]
    fn short_sentences_get_the_floor() {
        assert_eq!(hold_ms_for(""), HOLD_BASE_MS);
        assert_eq!(hold_ms_for("好"), HOLD_BASE_MS);
        // Three characters write in 165 ms, well under the floor.
        assert_eq!(hold_ms_for("我在这"), HOLD_BASE_MS);
    }

    #[test]
    fn hold_covers_writing_time() {
        let text = "这是一段用来测试逐字浮现速度的话。它应当按字推进，并在标点之后停半拍，然后再继续。";
        let chars = text.chars().count() as u64;
        let pauses = text.chars().filter(|c| BREAKS.contains(*c)).count() as u64;
        let writing = chars * REVEAL_PER_CHAR_MS + pauses * PAUSE_MS;
        assert_eq!(hold_ms_for(text), writing + TAIL_MS);
        assert!(hold_ms_for(text) > writing);
    }

    #[test]
    fn punctuation_buys_time() {
        // Above the floor, a comma is worth a beat more than a plain character.
        let plain = "字".repeat(60);
        let with_pause = format!("{}，{}", "字".repeat(30), "字".repeat(29));
        assert_eq!(with_pause.chars().count(), 60);
        assert_eq!(hold_ms_for(&with_pause) - hold_ms_for(&plain), PAUSE_MS);
    }

    #[test]
    fn long_sentences_stop_at_the_ceiling() {
        assert_eq!(hold_ms_for(&"字".repeat(10_000)), HOLD_MAX_MS);
        // The ceiling is far above anything the three-line card can show.
        assert_eq!(hold_ms_for(&"字".repeat(70)), 70 * REVEAL_PER_CHAR_MS + TAIL_MS);
    }
}
