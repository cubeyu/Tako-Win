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
///
/// Written twice, so `the_page_writes_at_the_speed_the_shell_waits_for` reads them back out of the
/// page and fails the build when the two drift apart. A card that fills at 55 ms a character while
/// the shell waits for 70 is hidden mid-word, and nothing else would ever say so.
const REVEAL_PER_CHAR_MS: u64 = 55;
const PAUSE_MS: u64 = 180;

/// The same punctuation `say.html` takes a breath after.
const BREAKS: &str = "，。！？；：、…—,.!?;:";

/// The page, at build time, for the test above. Not loaded at run time — the window loads it from
/// the bundle; this copy exists so a test can hold the two speeds together.
const PAGE: &str = include_str!("../assets/say.html");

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

/// What a sentence costs to write: characters, punctuation beats, and the milliseconds those two
/// add up to.
///
/// One function, because three places need this arithmetic — the hold, the log line that says how
/// long the writing takes, and the tests that keep it the same arithmetic — and three copies of it
/// would disagree the first time a constant moved.
pub(crate) fn pace(text: &str) -> (u64, u64, u64) {
    let mut chars = 0;
    let mut pauses = 0;
    for ch in text.chars() {
        chars += 1;
        if BREAKS.contains(ch) {
            pauses += 1;
        }
    }
    (chars, pauses, chars * REVEAL_PER_CHAR_MS + pauses * PAUSE_MS)
}

/// How long to leave the bubble up for `text`: as long as it takes to write it, plus a tail.
///
/// Derived rather than guessed — a fixed three seconds cuts a long line off half-written. The whole
/// sentence is charged, including the part the card's three-line clamp will never show, because the
/// writing does not stop there either.
pub(crate) fn hold_ms_for(text: &str) -> u64 {
    (pace(text).2 + TAIL_MS).clamp(HOLD_BASE_MS, HOLD_MAX_MS)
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

/// What the page says about its own writing.
///
/// The shell asks for a sentence and hides the card again; the writing in between is the page's
/// business, and nothing carried it back. `say.html` now reports every character it puts up with its
/// own clock, so the card filling one letter at a time is a number in the log instead of something a
/// reader has to be told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Drawn {
    /// The sentence these reports belong to, so a slow report from a card already replaced is not
    /// counted as this one's progress.
    pub serial: u64,
    /// How many reports arrived. Fewer than the characters means the card was cut short.
    pub reports: u64,
    /// The most characters the page ever had up at once.
    pub chars: u64,
    /// The page's clock at its first character.
    pub first_ms: u64,
    /// The page's clock at its second character. `None` means the page went from nothing to
    /// everything in one report, which is exactly what this field exists to catch.
    pub second_ms: Option<u64>,
    /// The page's clock at the last character reported.
    pub last_ms: u64,
}

impl Drawn {
    fn new(serial: u64) -> Drawn {
        Drawn {
            serial,
            reports: 0,
            chars: 0,
            first_ms: 0,
            second_ms: None,
            last_ms: 0,
        }
    }

    /// Fold one report in. Kept apart from the command so the counting can be tested without a page.
    fn note(&mut self, shown: u64, ms: u64) {
        self.reports += 1;
        if self.reports == 1 {
            self.first_ms = ms;
            self.chars = shown;
            self.last_ms = ms;
            return;
        }
        if self.second_ms.is_none() && shown > self.chars {
            self.second_ms = Some(ms);
        }
        if shown > self.chars {
            self.chars = shown;
            self.last_ms = ms;
        }
    }
}

static DRAWN: Mutex<Option<Drawn>> = Mutex::new(None);

/// What the page last said about its writing. `None` until a sentence has been asked for.
pub(crate) fn last_drawn() -> Option<Drawn> {
    DRAWN.lock().ok().and_then(|slot| *slot)
}

/// Called by the page once per character: how many are up, and how long the page has been writing.
#[tauri::command]
pub(crate) fn say_progress(shown: u64, ms: u64) {
    let serial = SHOWN.load(Ordering::SeqCst);
    if let Ok(mut slot) = DRAWN.lock() {
        if let Some(drawn) = slot.as_mut() {
            if drawn.serial == serial {
                drawn.note(shown, ms);
            }
        }
    }
}

/// Put `text` in the bubble, place it beside the octopus, show it, and hide it again after
/// `hold_ms` unless something newer has taken its place.
pub(crate) fn show(app: &AppHandle, text: &str, hold_ms: u64) {
    let Some(window) = app.get_webview_window("say") else {
        return;
    };

    // The writing time is the one number the card and the shell both answer to, and until now it
    // lived in two files with nothing comparing them. Said out loud here, every sentence carries
    // its own arithmetic: `--self-check` prints this line, so the pace that reaches the screen is
    // quoted in the log instead of being read off a constant by whoever is looking.
    let (chars, pauses, reveal) = pace(text);
    eprintln!(
        "气泡 {chars} 字：逐字 {REVEAL_PER_CHAR_MS} ms ＋ {pauses} 个停顿 × {PAUSE_MS} ms ＝ 写 {reveal} ms；停 {hold_ms} ms"
    );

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
    // A fresh account for a fresh sentence: the reports that follow belong to this ticket and the
    // ones that straggle in from the sentence it replaced are dropped by `say_progress`.
    if let Ok(mut slot) = DRAWN.lock() {
        *slot = Some(Drawn::new(ticket));
    }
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

    /// What the page declares, right of `var NAME = `.
    fn declared<'a>(page: &'a str, name: &str) -> &'a str {
        let marker = format!("var {name} = ");
        page.split_once(&marker)
            .unwrap_or_else(|| panic!("say.html no longer declares {name}"))
            .1
            .trim_start()
    }

    fn number(page: &str, name: &str) -> u64 {
        let head = declared(page, name);
        head.chars()
            .take_while(|it| it.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or_else(|_| panic!("say.html's {name} is not a number: {head:.24}"))
    }

    fn quoted(page: &str, name: &str) -> String {
        let head = declared(page, name);
        let inner = head
            .strip_prefix('"')
            .unwrap_or_else(|| panic!("say.html's {name} is not a string: {head:.24}"));
        let end = inner
            .find('"')
            .unwrap_or_else(|| panic!("say.html's {name} is not closed: {head:.24}"));
        inner[..end].to_string()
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

    #[test]
    fn the_page_writes_at_the_speed_the_shell_waits_for() {
        // The card fills a character at a time on its own clock. If these two moves, the shell
        // hides the window mid-word or parks an empty card — and neither says anything.
        assert_eq!(number(PAGE, "REVEAL_MS"), REVEAL_PER_CHAR_MS);
        assert_eq!(number(PAGE, "PAUSE_MS"), PAUSE_MS);
    }

    #[test]
    fn the_page_takes_its_breath_after_the_same_characters() {
        // A character the page pauses after and the shell does not is writing time nobody waited
        // for; the other way round is a card standing empty after the sentence is done.
        assert_eq!(quoted(PAGE, "BREAK"), BREAKS);
    }

    #[test]
    fn the_logged_writing_time_is_what_the_hold_was_built_from() {
        let text = "第一句，第二句。第三句";
        let (chars, pauses, reveal) = pace(text);
        assert_eq!(chars, text.chars().count() as u64);
        assert_eq!(pauses, 2);
        assert_eq!(reveal, chars * REVEAL_PER_CHAR_MS + pauses * PAUSE_MS);
        // The number `show` prints and the number the hide timer runs on are one arithmetic.
        assert_eq!(hold_ms_for(text), (reveal + TAIL_MS).max(HOLD_BASE_MS));
    }

    #[test]
    fn the_page_tells_the_shell_how_far_it_has_written() {
        // The command is worth nothing if the page never calls it, or calls it without the two
        // things nobody outside the page can see: how many characters are up, and when.
        assert!(
            PAGE.contains("say_progress"),
            "say.html no longer reports progress"
        );
        assert!(
            PAGE.contains("__TAURI_INTERNALS__"),
            "say.html has no way back to the shell"
        );
        assert!(
            PAGE.contains("performance.now()"),
            "say.html reports no clock"
        );
    }

    #[test]
    fn a_page_that_writes_one_at_a_time_reports_every_step() {
        let mut drawn = Drawn::new(7);
        for n in 1..=49u64 {
            drawn.note(n, (n - 1) * REVEAL_PER_CHAR_MS);
        }
        assert_eq!(drawn.reports, 49);
        assert_eq!(drawn.chars, 49);
        assert_eq!(drawn.first_ms, 0);
        assert_eq!(drawn.second_ms, Some(REVEAL_PER_CHAR_MS));
        assert_eq!(drawn.last_ms, 48 * REVEAL_PER_CHAR_MS);
    }

    #[test]
    fn a_page_that_jumped_to_the_end_leaves_no_second_step() {
        // One report holding the whole sentence is a card that appeared, not one that was written;
        // the log has to be able to say which of the two happened.
        let mut drawn = Drawn::new(3);
        drawn.note(49, 2);
        assert_eq!(drawn.reports, 1);
        assert_eq!(drawn.chars, 49);
        assert_eq!(drawn.second_ms, None);
    }

    #[test]
    fn a_report_that_goes_backwards_does_not_rewind_the_count() {
        let mut drawn = Drawn::new(5);
        drawn.note(5, 220);
        drawn.note(3, 900);
        assert_eq!(drawn.chars, 5);
        assert_eq!(drawn.last_ms, 220);
        // The second step is the first report that grew, not the first report that arrived.
        drawn.note(6, 1_100);
        assert_eq!(drawn.second_ms, Some(1_100));
        assert_eq!(drawn.chars, 6);
        assert_eq!(drawn.last_ms, 1_100);
    }
}
