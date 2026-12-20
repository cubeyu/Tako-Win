//! The speech bubble: a small card that floats beside the octopus.
//!
//! The goo window is 180×180 and holds nothing but canvas, so a bubble cannot live inside it —
//! growing that window would move the body and drag the docking geometry along with it. This is a
//! third window instead: frameless, transparent, always on top, out of the taskbar, never focused.
//!
//! `place` is the only part with a right answer, so it is the only part with tests.

use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{AppHandle, Manager};

/// The bubble's window as configured, used when the live size cannot be read back.
const SAY_W: i32 = 320;
const SAY_H: i32 = 92;

/// Clear space between the body's window and the bubble.
const GAP: i32 = 8;

/// How long a sentence stays up before it fades away, unless a newer one replaces it.
const HOLD_MS: u64 = 3000;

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

/// Bumped on every sentence, so the timer from an older one cannot hide a newer one.
static SHOWN: AtomicU64 = AtomicU64::new(0);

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
            let (x, y) = place(body, size, screen);
            let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
        }
    }

    let _ = window.show();

    let ticket = SHOWN.fetch_add(1, Ordering::SeqCst) + 1;
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(hold_ms));
        if SHOWN.load(Ordering::SeqCst) == ticket {
            if let Some(window) = handle.get_webview_window("say") {
                let _ = window.hide();
            }
        }
    });
}

/// Say one sentence. Returns whether there was a bubble to say it in.
#[tauri::command]
pub(crate) fn say_text(app: AppHandle, text: String) -> bool {
    let there = app.get_webview_window("say").is_some();
    if there {
        show(&app, &text, HOLD_MS);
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
}
