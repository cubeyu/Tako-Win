//! The ink ring: the mark a `point` leaves on the element it found.
//!
//! Until now the ring was a Win32 layered window painted pixel by pixel in `hands.rs`, and the
//! thread serving the brain slept 900 ms inside it — long enough that the "after" frame was taken
//! with the ring already destroyed. This is the same mark in a window of its own instead: no
//! border, transparent, always on top, out of the taskbar, click-through, painted by the page so
//! the shape lives in one place instead of in a per-pixel alpha loop.
//!
//! `ring_for` and the two clamps that keep it on a screen are the only parts with a right answer,
//! so they are the only parts with tests.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

/// Clear space between the element and the ring's window edge. The outline sits on the element's
/// own edge; without the pad the half of the stroke outside that edge would be clipped.
const PAD: i32 = 6;

/// Ring thickness, in physical pixels.
const STROKE: f32 = 2.5;

/// How long the ring stays up. The old marker used the same 900 ms; the panel's sentence says it
/// disappears by itself, so this number is part of the promise.
pub(crate) const HOLD_MS: u64 = 900;

/// How long past the requested hold a queued paint is still waited for. The window is asked for on
/// the UI thread, and during `point` that thread has other work; this is the grace for that queue,
/// not for a window that will never paint.
const SHOW_WAIT_MS: u64 = 400;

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

/// The part of `screen` a person can see inside `room`.
///
/// An element taller than the screen has no rectangle that both surrounds it and fits on screen:
/// the notepad this check ran against was 1080 px tall on a 960 px display, and the ring's bottom
/// edge landed at 1112, below the desktop, where nothing draws. Marking the part that is on screen
/// is the honest half of that choice; the other half is a ring nobody can check, because half of it
/// is not there.
fn seen(screen: Rect, room: Rect) -> Option<Rect> {
    let left = screen.x.max(room.x);
    let top = screen.y.max(room.y);
    let right = (screen.x + screen.w).min(room.x + room.w);
    let bottom = (screen.y + screen.h).min(room.y + room.h);
    if right <= left || bottom <= top {
        return None;
    }
    Some(Rect {
        x: left,
        y: top,
        w: right - left,
        h: bottom - top,
    })
}

/// Shift the ring inside `room`. Its window is `PAD` wider than the element on each side, so an
/// element whose visible part ends at the screen edge would still hang `PAD` px over it: what has to
/// stay on screen is the outline, not just the element under it.
fn fitted(ring: Ring, room: Rect) -> Ring {
    let x = ring
        .x
        .clamp(room.x, (room.x + room.w - ring.w).max(room.x));
    let y = ring
        .y
        .clamp(room.y, (room.y + room.h - ring.h).max(room.y));
    Ring { x, y, ..ring }
}

/// The ring for `screen`, kept inside the room a person can see.
fn in_room(screen: Rect, room: Rect) -> Option<Ring> {
    let ring = ring_for(seen(screen, room)?)?;
    Some(fitted(ring, room))
}

/// The ring for `screen`, inside the work area of the monitor the element is on — the part of the
/// screen the taskbar leaves alone. The whole element when the platform will not say where that
/// monitor is, which is what every mark before this one looked like.
fn placed(screen: Rect, window: &WebviewWindow) -> Option<Ring> {
    let mid_x = (screen.x + screen.w / 2) as f64;
    let mid_y = (screen.y + screen.h / 2) as f64;
    let room = window
        .monitor_from_point(mid_x, mid_y)
        .ok()
        .flatten()
        .map(|monitor| {
            let area = monitor.work_area();
            Rect {
                x: area.position.x,
                y: area.position.y,
                w: area.size.width as i32,
                h: area.size.height as i32,
            }
        });
    match room {
        Some(room) => in_room(screen, room),
        None => ring_for(screen),
    }
}

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
/// The element the last mark was asked for — the screen rect, not the ring, because the ring is
/// decided where the monitor is known and a repaint has to make the same decision again.
static LAST: Mutex<Option<Rect>> = Mutex::new(None);

/// What the last paint actually put on screen. `show` can only answer "queued"; this is the
/// window's own answer, read back right after it was shown, so a log can tell "asked for" from
/// "there" without a screenshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shot {
    /// Which mark this answer belongs to. Without it a shot cannot be told apart from the previous
    /// mark's, and a hold would start counting from a ring nobody asked for any more.
    pub serial: u64,
    pub visible: bool,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// When the window answered. This is the instant the hold counts from.
    pub at: Instant,
}

static SHOWN: Mutex<Option<Shot>> = Mutex::new(None);

/// What became of the last ring once its hold was over. `show` promises the mark leaves on its own;
/// this is that promise read back from the window, so a run can say "it went away after 903 ms"
/// instead of "it was asked to".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Gone {
    pub visible: bool,
    pub after_ms: u64,
    /// How long the ring was on screen, when its paint was read back at all. `after_ms` counts from
    /// the request and this counts from the window; the difference is however long the UI thread
    /// took to get to the paint, which is exactly the part a request-time number would hide.
    pub held_ms: Option<u64>,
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

    /// Whether this mark is still open: it owns the window and nobody has ended it. A paint queued
    /// before the mark finished must not show the window again, because no timer would be left to
    /// take that ring down — the same stuck ring `repaint` was fixed against, reached another way.
    fn is_open(&self, serial: u64) -> bool {
        serial == self.serial && self.until.is_some()
    }

    /// Which mark owns the window now. Reads 0 before the first one, which no paint can match.
    fn newest(&self) -> u64 {
        self.serial
    }

    /// The ring for `serial` is on screen as of `at`: the hold counts from there, not from the
    /// request. `paint` is queued, so a busy UI thread would otherwise spend part of the 900 ms
    /// before the ring existed, and the mark would arrive already half gone.
    fn up_since(&mut self, serial: u64, at: Instant) {
        if self.is_newest(serial) {
            self.until = Some(at + Duration::from_millis(HOLD_MS));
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
    if ring_for(screen).is_none() {
        return false;
    }
    let Some(app) = APP.lock().ok().and_then(|slot| slot.clone()) else {
        return false;
    };
    if app.get_webview_window("ink").is_none() {
        return false;
    }
    if let Ok(mut slot) = LAST.lock() {
        *slot = Some(screen);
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
    if up
        .run_on_main_thread(move || paint(&painter, screen, serial, true))
        .is_err()
    {
        return false;
    }

    // Hiding waits on a thread of its own: the caller posts a result to the brain straight away,
    // and a sleep here would hold the whole command loop for the life of the mark.
    let down = app.clone();
    std::thread::spawn(move || {
        let began = Instant::now();
        // The hold starts when the ring lands, not when it was asked for. The paint is queued onto
        // the UI thread, and during this very check that thread is busy: a timer counted from the
        // request would take down a ring the owner had barely been given.
        let up_at = wait_for_shot(serial, began);
        std::thread::sleep(rest_of_hold(up_at, Instant::now()));
        let after_ms = began.elapsed().as_millis() as u64;
        let held = held_for(serial, began);
        let hider = down.clone();
        let _ = down.run_on_main_thread(move || hide(&hider, serial, after_ms, held));
    });
    true
}

/// The instant this mark's own ring landed, if it lands before the wait runs out.
///
/// The shot carries its serial, so a newer mark's paint cannot be taken for this one's: only the
/// window's answer to *this* request may start this hold. `None` also covers the mark being taken
/// over, where the timer is only waiting to be told it is stale.
fn wait_for_shot(serial: u64, began: Instant) -> Option<Instant> {
    let deadline = began + Duration::from_millis(HOLD_MS + SHOW_WAIT_MS);
    loop {
        if let Some(shot) = shot_for(serial, began) {
            return Some(shot.at);
        }
        // A newer mark owns the window: this one's ending is not worth waiting out.
        let newest = MARKS
            .lock()
            .map(|marks| marks.is_newest(serial))
            .unwrap_or(false);
        if !newest || Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// This mark's own read-back of the window, if there is one: the serial has to match, and the shot
/// has to come from after the request started, so a previous mark's answer cannot pass for it.
fn shot_for(serial: u64, began: Instant) -> Option<Shot> {
    SHOWN
        .lock()
        .ok()
        .and_then(|slot| *slot)
        .filter(|shot| shot.serial == serial && shot.at >= began)
}

/// How long the ring has been on screen, read from the window just before it was taken down.
fn held_for(serial: u64, began: Instant) -> Option<u64> {
    shot_for(serial, began).map(|shot| shot.at.elapsed().as_millis() as u64)
}

/// How much of the hold is left, once the ring is on screen at `up_at`.
fn rest_of_hold(up_at: Option<Instant>, now: Instant) -> Duration {
    match up_at {
        Some(at) => (at + Duration::from_millis(HOLD_MS)).saturating_duration_since(now),
        // No paint came to wait for: the window was never seen, so there is nothing to hold up.
        None => Duration::ZERO,
    }
}

/// Draw the last ring again. The page finishes loading after the first mark may already have been
/// asked for; without this the first `point` of a session would show an empty window.
pub(crate) fn repaint(app: &AppHandle) {
    let last = LAST.lock().ok().and_then(|slot| *slot);
    let Some(screen) = last else {
        return;
    };
    // A page that loads late must not put a ring back up: past the hold the window is hidden and the
    // mark is over, and no timer is left to take a repainted ring down.
    let marks = MARKS
        .lock()
        .map(|marks| (marks.newest(), marks.still_up(Instant::now())));
    let Ok((serial, up)) = marks else {
        return;
    };
    if up {
        // `false`: the timer for this mark is already running, so a repaint draws without pushing
        // the ending out — the one timer that exists would then never agree with `until`.
        paint(app, screen, serial, false);
    }
}

fn paint(app: &AppHandle, screen: Rect, serial: u64, anchoring: bool) {
    let Some(window) = app.get_webview_window("ink") else {
        return;
    };
    // Where the ring goes is decided here rather than in `show`: this is the main thread, so the
    // monitor can be asked without waiting on the thread that is running the check.
    let Some(ring) = placed(screen, &window) else {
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
        serial,
        visible: window.is_visible().unwrap_or(false),
        x: ring.x,
        y: ring.y,
        w: ring.w,
        h: ring.h,
        // Taken before the read-back below, so the hold can be counted from no later than the frame
        // the owner can already see.
        at: Instant::now(),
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
    // The hold counts from here: from the window's own account of being up, not from the request.
    if anchoring {
        if let Ok(mut marks) = MARKS.lock() {
            marks.up_since(serial, shot.at);
        }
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

fn hide(app: &AppHandle, serial: u64, after_ms: u64, held_ms: Option<u64>) {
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
        held_ms,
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
    fn a_finished_mark_refuses_late_paints() {
        let now = Instant::now();
        let mut marks = Marks::new();
        assert!(!marks.is_open(0), "no mark has been asked for");
        let serial = marks.begin(now + Duration::from_millis(HOLD_MS));
        assert!(marks.is_open(serial));
        marks.finished(serial);
        // The window is hidden and its timer has run: a paint arriving now would stand forever.
        assert!(!marks.is_open(serial));
    }

    #[test]
    fn the_hold_starts_when_the_ring_lands() {
        let now = Instant::now();
        let mut marks = Marks::new();
        let serial = marks.begin(now + Duration::from_millis(HOLD_MS));
        // The paint took 300 ms to reach the UI thread: the mark is due 900 ms from *then*.
        marks.up_since(serial, now + Duration::from_millis(300));
        assert!(marks.still_up(now + Duration::from_millis(HOLD_MS)));
        assert!(marks.still_up(now + Duration::from_millis(1200 - 1)));
        assert!(!marks.still_up(now + Duration::from_millis(1200)));
    }

    #[test]
    fn an_older_ring_cannot_push_the_deadline() {
        let now = Instant::now();
        let mut marks = Marks::new();
        let first = marks.begin(now + Duration::from_millis(HOLD_MS));
        marks.begin(now + Duration::from_millis(HOLD_MS));
        // The first mark's paint lands after a second one took the window: the newer deadline stands.
        marks.up_since(first, now + Duration::from_millis(5000));
        assert!(!marks.still_up(now + Duration::from_millis(HOLD_MS)));
    }

    #[test]
    fn the_hider_waits_only_what_is_left_of_the_hold() {
        let now = Instant::now();
        let hold = Duration::from_millis(HOLD_MS);
        // Freshly on screen: the whole hold is still ahead.
        assert_eq!(rest_of_hold(Some(now), now), hold);
        // 300 ms of it already spent: 600 left.
        assert_eq!(
            rest_of_hold(Some(now - Duration::from_millis(300)), now),
            Duration::from_millis(HOLD_MS - 300)
        );
        // Already past its hold: nothing left to wait for.
        assert_eq!(rest_of_hold(Some(now - hold), now), Duration::ZERO);
        // No paint at all: a window nobody saw is not held up on its behalf.
        assert_eq!(rest_of_hold(None, now), Duration::ZERO);
    }

    #[test]
    fn a_window_off_the_origin_keeps_its_own_coordinates() {
        // Second monitor: x starts at 1920, and the pad must not pull the ring back to the left.
        let ring = ring_for(rect(2400, 100, 60, 20)).unwrap();
        assert_eq!(ring.x, 2400 - PAD);
        assert_eq!(ring.y, 100 - PAD);
    }

    #[test]
    fn an_element_that_fits_is_marked_where_it_is() {
        // The clamp must not move a ring that is already on screen: that is every mark before this
        // one, and none of them may shift by a pixel.
        let room = rect(0, 0, 1707, 960);
        let element = rect(100, 200, 120, 40);
        assert_eq!(in_room(element, room).unwrap(), ring_for(element).unwrap());
        // A second monitor's room does not start at the origin, and its coordinates stay its own.
        let second = rect(1920, 0, 1920, 1040);
        let far = rect(2400, 100, 60, 20);
        assert_eq!(in_room(far, second).unwrap(), ring_for(far).unwrap());
    }

    #[test]
    fn the_part_of_an_element_that_is_on_screen_is_the_part_marked() {
        // What the check ran against: an 899x1080 notepad on a 960 px screen. The element is cut
        // to the screen, so the outline's bottom edge lands on the screen edge instead of 152 px
        // below it, while the top and left edges stay on the element.
        let room = rect(0, 0, 1707, 960);
        let element = rect(780, 195, 899, 1080);
        assert_eq!(seen(element, room).unwrap(), rect(780, 195, 899, 765));
        let ring = in_room(element, room).expect("the part on screen is a rect");
        assert_eq!(ring.x, 780 - PAD);
        // Two pads: one around the ring's window, one pulled back because the window hangs over
        // the edge of the screen even when the element stops exactly at it.
        assert_eq!(ring.y, 195 - PAD - PAD);
        assert_eq!(ring.y + ring.h, 960);
        assert!(ring.h < 1080, "the part off screen is not marked");
    }

    #[test]
    fn an_element_nobody_can_see_gets_no_ring() {
        // Scrolled away: UIA still knows where it is, and the honest answer is "not on screen",
        // not a ring at the edge naming a place the element is not.
        let room = rect(0, 0, 1707, 960);
        assert!(in_room(rect(100, 1200, 50, 40), room).is_none());
        assert!(in_room(rect(-400, 100, 380, 40), room).is_none());
        // A two-pixel sliver is not an element either: the same floor `ring_for` already keeps.
        assert!(in_room(rect(100, 958, 60, 40), room).is_none());
    }

    #[test]
    fn the_work_area_is_the_limit_not_the_screen() {
        // The taskbar is part of the screen and not part of the room: a ring must not sit under it.
        let room = rect(0, 0, 1707, 912);
        let ring = in_room(rect(100, 900, 200, 40), room).unwrap();
        assert_eq!(ring.y + ring.h, 912);
    }
}
