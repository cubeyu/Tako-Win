//! Drowsiness: the body dozes off when nobody has touched it for a while.
//!
//! The goo's window is click-through for its whole life, so the page never hears a mouse; the one
//! trustworthy "someone is touching it" signal is the pointer sitting inside the body's rectangle,
//! which `goo::mouse_loop` already reads every 30 ms for the drag. This module is only the clock over
//! that signal, kept out of the thread so it can be tested without a desktop.

use std::time::{Duration, Instant};

/// Two minutes untouched reads as "it fell asleep" and still happens inside one sitting.
pub const NAP_AFTER: Duration = Duration::from_secs(120);

/// What a call decided, so the caller knows whether the page needs telling anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// Nothing changed; stay quiet.
    Quiet,
    /// It just dozed off: tell the page `sleeping`.
    FellAsleep,
    /// It had been asleep and was touched: tell the page `idle`.
    Woke,
}

/// The nap clock. One per body.
pub struct Drowse {
    after: Duration,
    last_touch: Instant,
    asleep: bool,
}

impl Drowse {
    pub fn new(after: Duration, now: Instant) -> Self {
        Self {
            after,
            last_touch: now,
            asleep: false,
        }
    }

    /// The pointer is on the body, or the body is being dragged: it is being touched.
    pub fn touch(&mut self, now: Instant) -> Turn {
        self.last_touch = now;
        if self.asleep {
            self.asleep = false;
            Turn::Woke
        } else {
            Turn::Quiet
        }
    }

    /// A poll tick: falls asleep once `after` has passed since the last touch.
    pub fn poll(&mut self, now: Instant) -> Turn {
        if self.asleep || now.duration_since(self.last_touch) < self.after {
            return Turn::Quiet;
        }
        self.asleep = true;
        Turn::FellAsleep
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(base: Instant, secs: u64) -> Instant {
        base + Duration::from_secs(secs)
    }

    #[test]
    fn quiet_right_until_the_threshold() {
        let t0 = Instant::now();
        let mut d = Drowse::new(NAP_AFTER, t0);
        assert_eq!(d.poll(at(t0, 0)), Turn::Quiet);
        assert_eq!(d.poll(at(t0, 119)), Turn::Quiet);
        assert!(!d.asleep);
        assert_eq!(d.poll(at(t0, 120)), Turn::FellAsleep);
        assert!(d.asleep);
    }

    #[test]
    fn a_touch_pushes_the_threshold() {
        let t0 = Instant::now();
        let mut d = Drowse::new(NAP_AFTER, t0);
        assert_eq!(d.touch(at(t0, 100)), Turn::Quiet);
        // 100 + 120 is when it may sleep; before that it stays up even though 2 minutes have
        // passed since the clock was made.
        assert_eq!(d.poll(at(t0, 200)), Turn::Quiet);
        assert_eq!(d.poll(at(t0, 219)), Turn::Quiet);
        assert_eq!(d.poll(at(t0, 220)), Turn::FellAsleep);
    }

    #[test]
    fn a_touch_while_asleep_wakes_it() {
        let t0 = Instant::now();
        let mut d = Drowse::new(NAP_AFTER, t0);
        assert_eq!(d.poll(at(t0, 120)), Turn::FellAsleep);
        assert_eq!(d.touch(at(t0, 130)), Turn::Woke);
        assert!(!d.asleep);
        // Woken at 130: it gets a fresh two minutes, not the old one.
        assert_eq!(d.poll(at(t0, 200)), Turn::Quiet);
        assert_eq!(d.poll(at(t0, 250)), Turn::FellAsleep);
    }

    #[test]
    fn touch_while_awake_is_quiet() {
        let t0 = Instant::now();
        let mut d = Drowse::new(NAP_AFTER, t0);
        assert_eq!(d.touch(at(t0, 10)), Turn::Quiet);
        assert_eq!(d.touch(at(t0, 60)), Turn::Quiet);
        assert!(!d.asleep);
    }

    #[test]
    fn an_asleep_body_reports_nothing_more() {
        let t0 = Instant::now();
        let mut d = Drowse::new(NAP_AFTER, t0);
        assert_eq!(d.poll(at(t0, 120)), Turn::FellAsleep);
        // Polling while it sleeps must not keep telling the page the same thing.
        assert_eq!(d.poll(at(t0, 900)), Turn::Quiet);
        assert_eq!(d.poll(at(t0, 3600)), Turn::Quiet);
        assert!(d.asleep);
    }
}
