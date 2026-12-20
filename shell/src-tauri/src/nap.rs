//! Drowsiness: the body dozes off when nobody has touched it for a while, stirs now and then while it
//! is still awake, and spits a small blot of ink when it has been still even longer.
//!
//! The goo's window is click-through for its whole life, so the page never hears a mouse; the one
//! trustworthy "someone is touching it" signal is the pointer sitting inside the body's rectangle,
//! which `goo::mouse_loop` already reads every 30 ms for the drag. This module is only the clock over
//! that signal, kept out of the thread so it can be tested without a desktop.

use std::time::{Duration, Instant};

/// Two minutes untouched reads as "it fell asleep" and still happens inside one sitting.
pub const NAP_AFTER: Duration = Duration::from_secs(120);

/// Forty seconds untouched and it pokes one arm out for a moment, then pulls it back in.
pub const STIR_AFTER: Duration = Duration::from_secs(40);

/// Ninety seconds untouched and it spits one small blot on the floor, holds it, then takes it back.
/// Rarer than a stir: two idle gestures at the same cadence read as a tic, not as an animal.
pub const INK_AFTER: Duration = Duration::from_secs(90);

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
    stir_after: Duration,
    ink_after: Duration,
    last_touch: Instant,
    last_stir: Instant,
    last_ink: Instant,
    asleep: bool,
}

impl Drowse {
    pub fn new(after: Duration, stir_after: Duration, ink_after: Duration, now: Instant) -> Self {
        Self {
            after,
            stir_after,
            ink_after,
            last_touch: now,
            last_stir: now,
            last_ink: now,
            asleep: false,
        }
    }

    /// The pointer is on the body, or the body is being dragged: it is being touched.
    pub fn touch(&mut self, now: Instant) -> Turn {
        self.last_touch = now;
        // A touch restarts the idle gestures too: a body being petted has no reason to stretch or to sulk.
        self.last_stir = now;
        self.last_ink = now;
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

    /// A poll tick's second question: has it been still long enough to stir? True once per `stir_after`
    /// stretch of stillness, and never while it sleeps — a sleeping body does not stretch.
    pub fn stir(&mut self, now: Instant) -> bool {
        if self.asleep {
            return false;
        }
        let quiet_since = self.last_touch.max(self.last_stir);
        if now.duration_since(quiet_since) < self.stir_after {
            return false;
        }
        self.last_stir = now;
        true
    }

    /// The third question on the same tick: has it been still long enough to spit a blot of ink? True once
    /// per `ink_after` stretch of stillness, and never while it sleeps. A stir and a squirt can land on the
    /// same tick in principle; the page drops the squirt in that case, and it comes round again a cycle
    /// later, which is cheaper than teaching this clock about the other gesture.
    pub fn squirt(&mut self, now: Instant) -> bool {
        if self.asleep {
            return false;
        }
        let quiet_since = self.last_touch.max(self.last_ink);
        if now.duration_since(quiet_since) < self.ink_after {
            return false;
        }
        self.last_ink = now;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(base: Instant, secs: u64) -> Instant {
        base + Duration::from_secs(secs)
    }

    fn clock(t0: Instant) -> Drowse {
        Drowse::new(NAP_AFTER, STIR_AFTER, INK_AFTER, t0)
    }

    #[test]
    fn quiet_right_until_the_threshold() {
        let t0 = Instant::now();
        let mut d = clock(t0);
        assert_eq!(d.poll(at(t0, 0)), Turn::Quiet);
        assert_eq!(d.poll(at(t0, 119)), Turn::Quiet);
        assert!(!d.asleep);
        assert_eq!(d.poll(at(t0, 120)), Turn::FellAsleep);
        assert!(d.asleep);
    }

    #[test]
    fn a_touch_pushes_the_threshold() {
        let t0 = Instant::now();
        let mut d = clock(t0);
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
        let mut d = clock(t0);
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
        let mut d = clock(t0);
        assert_eq!(d.touch(at(t0, 10)), Turn::Quiet);
        assert_eq!(d.touch(at(t0, 60)), Turn::Quiet);
        assert!(!d.asleep);
    }

    #[test]
    fn an_asleep_body_reports_nothing_more() {
        let t0 = Instant::now();
        let mut d = clock(t0);
        assert_eq!(d.poll(at(t0, 120)), Turn::FellAsleep);
        // Polling while it sleeps must not keep telling the page the same thing.
        assert_eq!(d.poll(at(t0, 900)), Turn::Quiet);
        assert_eq!(d.poll(at(t0, 3600)), Turn::Quiet);
        assert!(d.asleep);
    }

    #[test]
    fn it_stirs_once_the_stillness_is_long_enough() {
        let t0 = Instant::now();
        let mut d = clock(t0);
        assert!(!d.stir(at(t0, 39)));
        assert!(d.stir(at(t0, 40)));
        // The same stillness must not fire again on the very next tick.
        assert!(!d.stir(at(t0, 41)));
        assert!(!d.stir(at(t0, 79)));
        // Forty seconds after the last stir it pokes out again.
        assert!(d.stir(at(t0, 80)));
    }

    #[test]
    fn a_touch_restarts_the_stir_clock() {
        let t0 = Instant::now();
        let mut d = clock(t0);
        assert_eq!(d.touch(at(t0, 30)), Turn::Quiet);
        assert!(!d.stir(at(t0, 40)));
        assert!(!d.stir(at(t0, 69)));
        assert!(d.stir(at(t0, 70)));
    }

    #[test]
    fn a_sleeping_body_never_stirs() {
        let t0 = Instant::now();
        let mut d = clock(t0);
        assert_eq!(d.poll(at(t0, 120)), Turn::FellAsleep);
        assert!(!d.stir(at(t0, 121)));
        assert!(!d.stir(at(t0, 600)));
    }

    #[test]
    fn it_spits_once_the_longer_stillness_is_met() {
        let t0 = Instant::now();
        let mut d = clock(t0);
        assert!(!d.squirt(at(t0, 0)));
        assert!(!d.squirt(at(t0, 89)));
        assert!(d.squirt(at(t0, 90)));
        // The same stillness must not fire again on the next tick, and a stir in between changes nothing.
        assert!(d.stir(at(t0, 100)));
        assert!(!d.squirt(at(t0, 101)));
        assert!(!d.squirt(at(t0, 179)));
        assert!(d.squirt(at(t0, 180)));
    }

    #[test]
    fn a_touch_restarts_the_ink_clock() {
        let t0 = Instant::now();
        let mut d = clock(t0);
        assert_eq!(d.touch(at(t0, 80)), Turn::Quiet);
        assert!(!d.squirt(at(t0, 90)));
        assert!(!d.squirt(at(t0, 169)));
        assert!(d.squirt(at(t0, 170)));
    }

    #[test]
    fn a_sleeping_body_never_spits() {
        let t0 = Instant::now();
        let mut d = clock(t0);
        assert_eq!(d.poll(at(t0, 120)), Turn::FellAsleep);
        assert!(!d.squirt(at(t0, 121)));
        assert!(!d.squirt(at(t0, 900)));
    }
}
