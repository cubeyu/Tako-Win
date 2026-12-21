//! The ink ring: the mark a `point` leaves on the element it found.
//!
//! Until now the ring was a Win32 layered window painted pixel by pixel in `hands.rs`, and the
//! thread serving the brain slept 900 ms inside it — long enough that the "after" frame was taken
//! with the ring already destroyed. This is the same mark in a window of its own instead: no
//! border, transparent, always on top, out of the taskbar, click-through, painted by the page so
//! the shape lives in one place instead of in a per-pixel alpha loop.
//!
//! `ring_for` is the only part with a right answer, so it is the only part with tests.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize};

/// Clear space between the element and the ring's window edge. The outline sits on the element's
/// own edge; without the pad the half of the stroke outside that edge would be clipped.
const PAD: i32 = 6;

/// Ring thickness, in physical pixels.
const STROKE: f32 = 2.5;

/// How long the ring stays up. The old marker used the same 900 ms; the panel's sentence says it
/// disappears by itself, so this number is part of the promise.
pub(crate) const HOLD_MS: u64 = 900;

/// A rectangle in physical pixels, origin at the desktop's top-left — the shape the Win32 calls in
/// `hands.rs` hand back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Where the ring's window goes and what the page is asked to draw inside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ring {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub radius: f32,
    pub stroke: f32,
}

/// The window and the ring for one element. `None` when the element has no area: a caret or a
/// collapsed container would give the window nothing to draw in, and a 1-pixel window standing on
/// screen for a second reads as a glitch, not a mark.
pub(crate) fn ring_for(screen: Rect) -> Option<Ring> {
    if screen.w <= 4 || screen.h <= 4 {
        return None;
    }
    let w = screen.w + PAD * 2;
    let h = screen.h + PAD * 2;
    // Small elements get the softest corner that still reads as rounded; large ones stop growing
    // at 14 so a whole-window rect stays a rectangle instead of turning into a pill.
    let radius = ((w.min(h)) as f32 * 0.18).clamp(6.0, 14.0);
    Some(Ring {
        x: screen.x - PAD,
        y: screen.y - PAD,
        w,
        h,
        radius,
        stroke: STROKE,
    })
}

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static LAST: Mutex<Option<Ring>> = Mutex::new(None);

/// What the last paint actually put on screen. `show` can only answer "queued"; this is the
/// window's own answer, read back right after it was shown, so a log can tell "asked for" from
/// "there" without a screenshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shot {
    pub visible: bool,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

static SHOWN: Mutex<Option<Shot>> = Mutex::new(None);

/// What became of the last ring once its hold was over. `show` promises the mark leaves on its own;
/// this is that promise read back from the window, so a run can say "it went away after 903 ms"
/// instead of "it was asked to".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Gone {
    pub visible: bool,
    pub after_ms: u64,
}

static GONE: Mutex<Option<Gone>> = Mutex::new(None);

/// The window belongs to one mark at a time.
///
/// Two things go wrong without this. A second `point` inside the first mark's hold would have its
/// ring taken down by the first mark's timer, so the mark the owner just asked for leaves early. And
/// `repaint` — which fires whenever the page finishes loading — would put a stored ring back up
/// after its hold was over, with no timer left to take it down: a ring standing on the desktop for
/// as long as the app runs. The serial decides who may hide it; `until` decides whether there is
/// anything to draw at all.
struct Marks {
    serial: u64,
    until: Option<Instant>,
}

impl Marks {
    const fn new() -> Self {
        Marks {
            serial: 0,
            until: None,
        }
    }

    /// Start a mark that is due to come down at `until`, and return the serial that owns it.
    fn begin(&mut self, until: Instant) -> u64 {
        self.serial += 1;
        self.until = Some(until);
        self.serial
    }

    /// Whether `serial` is still the mark the window belongs to. An older mark's timer must not
    /// take down a ring someone asked for afterwards.
    fn is_newest(&self, serial: u64) -> bool {
        serial == self.serial
    }

    /// Whether the newest mark is still inside its hold. `None` before the first mark and after the
    /// window was taken down: either way there is nothing to draw.
    fn still_up(&self, now: Instant) -> bool {
        matches!(self.until, Some(until) if now < until)
    }

    /// The newest mark is over: the window is hidden and no repaint may bring it back.
    fn finished(&mut self, serial: u64) {
        if self.is_newest(serial) {
            self.until = None;
        }
    }
}

static MARKS: Mutex<Marks> = Mutex::new(Marks::new());

/// Keep the handle the hands thread cannot hold: `hands::serve` runs off the UI thread on purpose.
pub(crate) fn attach(app: AppHandle) {
    if let Ok(mut slot) = APP.lock() {
        *slot = Some(app);
    }
}

/// Put the ring over `screen` and take it down again after `HOLD_MS`.
///
/// False means it cannot be drawn at all — no window with that label, or the UI thread is gone —
/// so `point` can say the mark did not happen instead of claiming it did. Whether the paint itself
/// lands is not knowable from here; it is queued, not awaited.
pub(crate) fn show(screen: Rect) -> bool {
    let Some(ring) = ring_for(screen) else {
        return false;
    };
    let Some(app) = APP.lock().ok().and_then(|slot| slot.clone()) else {
        return false;
    };
    if app.get_webview_window("ink").is_none() {
        return false;
    }
    if let Ok(mut slot) = LAST.lock() {
        *slot = Some(ring);
    }
    // A new mark makes the old one's ending stale: "the last ring" now means this one.
    if let Ok(mut slot) = GONE.lock() {
        *slot = None;
    }

    // Claimed before the paint is queued, so the timer that comes down 900 ms from now is already
    // the newest one by the time anything could ask again.
    let serial = match MARKS.lock() {
        Ok(mut marks) => marks.begin(Instant::now() + Duration::from_millis(HOLD_MS)),
        Err(_) => 0,
    };

    let up = app.clone();
    let painter = up.clone();
    if up.run_on_main_thread(move || paint(&painter, ring)).is_err() {
        return false;
    }

    // Hiding waits on a thread of its own: the caller posts a result to the brain straight away,
    // and a sleep here would hold the whole command loop for the life of the mark.
    let down = app.clone();
    std::thread::spawn(move || {
        let began = Instant::now();
        std::thread::sleep(Duration::from_millis(HOLD_MS));
        // How long it really stayed, not the number it was asked for: a sleep overshoots, and the
        // sentence about this mark should quote the window, not the request.
        let after_ms = began.elapsed().as_millis() as u64;
        let hider = down.clone();
        let _ = down.run_on_main_thread(move || hide(&hider, serial, after_ms));
    });
    true
}

/// Draw the last ring again. The page finishes loading after the first mark may already have been
/// asked for; without this the first `point` of a session would show an empty window.
pub(crate) fn repaint(app: &AppHandle) {
    let last = LAST.lock().ok().and_then(|slot| *slot);
    let Some(ring) = last else {
        return;
    };
    // A page that loads late must not put a ring back up: past the hold the window is hidden and the
    // mark is over, and no timer is left to take a repainted ring down.
    let up = MARKS
        .lock()
        .map(|marks| marks.still_up(Instant::now()))
        .unwrap_or(false);
    if up {
        paint(app, ring);
    }
}

fn paint(app: &AppHandle, ring: Ring) {
    let Some(window) = app.get_webview_window("ink") else {
        return;
    };
    let _ = window.set_size(PhysicalSize::new(ring.w.max(1) as u32, ring.h.max(1) as u32));
    let _ = window.set_position(PhysicalPosition::new(ring.x, ring.y));
    let _ = window.set_ignore_cursor_events(true);
    let _ = window.eval(&format!(
        "window.takoRing && window.takoRing({}, {}, {}, {})",
        ring.w, ring.h, ring.radius, ring.stroke
    ));
    let _ = window.show();
    // The window's own account of itself, taken after `show`: where it landed and whether it is
    // on screen. Everything above is a request; only this part can be reported back.
    let mut shot = Shot {
        visible: window.is_visible().unwrap_or(false),
        x: ring.x,
        y: ring.y,
        w: ring.w,
        h: ring.h,
    };
    if let Ok(pos) = window.outer_position() {
        shot.x = pos.x;
        shot.y = pos.y;
    }
    if let Ok(size) = window.inner_size() {
        shot.w = size.width as i32;
        shot.h = size.height as i32;
    }
    if let Ok(mut slot) = SHOWN.lock() {
        *slot = Some(shot);
    }
}

/// The last thing `paint` saw, for the check that has no eye of its own.
pub(crate) fn last_shown() -> Option<Shot> {
    SHOWN.lock().ok().and_then(|slot| *slot)
}

/// How the last ring ended: whether it was still up when its hold ran out, and how long it stayed.
/// `None` until a mark has been taken down.
pub(crate) fn last_gone() -> Option<Gone> {
    GONE.lock().ok().and_then(|slot| *slot)
}

fn hide(app: &AppHandle, serial: u64, after_ms: u64) {
    // A newer mark took the window over while this one was waiting out its hold: its ring is not
    // this timer's to remove, and the newer one keeps its own ending.
    let newest = MARKS
        .lock()
        .map(|marks| marks.is_newest(serial))
        .unwrap_or(true);
    if !newest {
        return;
    }
    let Some(window) = app.get_webview_window("ink") else {
        finish(serial);
        return;
    };
    let _ = window.hide();
    // Read back, not assumed. A window that will not answer counts as still up, because that is the
    // side the owner notices: a ring left standing over the control it named.
    let gone = Gone {
        visible: window.is_visible().unwrap_or(true),
        after_ms,
    };
    if let Ok(mut slot) = GONE.lock() {
        *slot = Some(gone);
    }
    finish(serial);
}

/// Mark the window as free: from here a repaint draws nothing, because there is no mark to draw.
fn finish(serial: u64) {
    if let Ok(mut marks) = MARKS.lock() {
        marks.finished(serial);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    #[test]
    fn the_window_covers_the_element_on_every_side() {
        let ring = ring_for(rect(100, 200, 120, 40)).expect("a real element");
        assert_eq!(ring.x, 100 - PAD);
        assert_eq!(ring.y, 200 - PAD);
        assert_eq!(ring.w, 120 + PAD * 2);
        assert_eq!(ring.h, 40 + PAD * 2);
        // Left/right and top/bottom both have room for half a stroke plus the pad.
        assert!(ring.w - 120 >= 2 * PAD);
        assert!(ring.h - 40 >= 2 * PAD);
    }

    #[test]
    fn a_caret_gets_no_ring() {
        // Zero height is what a caret or a collapsed container reports; nothing to draw in.
        assert!(ring_for(rect(10, 10, 2, 0)).is_none());
        assert!(ring_for(rect(10, 10, 0, 0)).is_none());
        // Four pixels is the floor below which the window is the ring, not around it.
        assert!(ring_for(rect(10, 10, 4, 40)).is_none());
        assert!(ring_for(rect(10, 10, 5, 40)).is_some());
    }

    #[test]
    fn corners_stay_soft_and_bounded() {
        // A tiny element still reads as a rounded chip instead of a dot.
        assert_eq!(ring_for(rect(0, 0, 6, 6)).unwrap().radius, 6.0);
        // A tall element is limited by its width, not its height.
        let tall = ring_for(rect(0, 0, 20, 400)).unwrap();
        assert!(tall.radius <= 14.0);
        // A whole window is a rectangle, not a pill.
        assert_eq!(ring_for(rect(0, 0, 1200, 800)).unwrap().radius, 14.0);
    }

    #[test]
    fn the_ring_never_lands_off_the_element_it_names() {
        // The pad and the radius are derived, not guessed: whatever the element, the outline sits
        // inside the window with a margin of at least half a stroke on each side.
        for (w, h) in [(5, 5), (33, 12), (300, 24), (1440, 900)] {
            let ring = ring_for(rect(-50, -20, w, h)).unwrap();
            assert!(ring.radius <= ring.w as f32 / 2.0 - ring.stroke);
            assert!(ring.radius <= ring.h as f32 / 2.0 - ring.stroke);
            assert_eq!(ring.w, w + PAD * 2);
            assert_eq!(ring.h, h + PAD * 2);
        }
    }

    #[test]
    fn nothing_is_up_before_the_first_mark() {
        // No mark has been asked for, so a repaint has nothing to draw and finds no deadline.
        assert!(!Marks::new().still_up(Instant::now()));
    }

    #[test]
    fn a_mark_is_up_only_until_its_hold_runs_out() {
        let now = Instant::now();
        let mut marks = Marks::new();
        marks.begin(now + Duration::from_millis(HOLD_MS));
        // The page finished loading while the ring was still due up: draw it.
        assert!(marks.still_up(now));
        assert!(marks.still_up(now + Duration::from_millis(HOLD_MS - 1)));
        // The hold is over: a late page load must not put a ring up that nothing would take down.
        assert!(!marks.still_up(now + Duration::from_millis(HOLD_MS)));
    }

    #[test]
    fn a_second_mark_owns_the_window() {
        // Two `point`s inside one hold: the first timer must not cut the second ring short.
        let now = Instant::now();
        let mut marks = Marks::new();
        let first = marks.begin(now + Duration::from_millis(HOLD_MS));
        let second = marks.begin(now + Duration::from_millis(HOLD_MS));
        assert_ne!(first, second);
        assert!(!marks.is_newest(first));
        assert!(marks.is_newest(second));
    }

    #[test]
    fn a_finished_mark_leaves_nothing_to_repaint() {
        let now = Instant::now();
        let mut marks = Marks::new();
        let serial = marks.begin(now + Duration::from_millis(HOLD_MS));
        marks.finished(serial);
        assert!(!marks.still_up(now));
        // The older mark cannot clear a newer one.
        let older = marks.begin(now + Duration::from_millis(HOLD_MS));
        marks.begin(now + Duration::from_millis(HOLD_MS));
        marks.finished(older);
        assert!(marks.still_up(now));
    }

    #[test]
    fn a_window_off_the_origin_keeps_its_own_coordinates() {
        // Second monitor: x starts at 1920, and the pad must not pull the ring back to the left.
        let ring = ring_for(rect(2400, 100, 60, 20)).unwrap();
        assert_eq!(ring.x, 2400 - PAD);
        assert_eq!(ring.y, 100 - PAD);
    }
}
