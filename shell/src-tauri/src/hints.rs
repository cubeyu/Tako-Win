//! Lines the octopus says only the first time it meets someone.
//!
//! The memory cannot live in the page: a cleared WebView2 data folder takes `localStorage` with it,
//! and then the same hint greets the same person again as if it were their first launch. So the
//! record of what has been said is a small JSON file beside the app — `hints.json`, an array of ids,
//! oldest first.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

/// Where the record sits, under the app's own data folder.
const FILE: &str = "hints.json";

/// The line the very first launch gets, and its id in that record.
const HELLO_ID: &str = "hello";
const HELLO: &str = "第一次见面。把我拖到窗口边上，我就挂在那儿。";

/// How long the body is given to be up and painted before the bubble is placed beside it.
const GREET_DELAY_MS: u64 = 1500;

/// How many ids are kept. A hint file that only ever grows is a leak with a friendly name; this is
/// far more first-meetings than the product will ever have.
const KEEP: usize = 64;

/// The ids in `text`, oldest first. Anything unreadable reads as "nothing said yet" — a hint said
/// twice is a small annoyance, while a hint silently lost forever is not fixable from outside.
pub(crate) fn parse(text: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(text).unwrap_or_default()
}

/// `ids` as the file's bytes, pretty-printed so a person can open it and see what was said.
pub(crate) fn encode(ids: &[String]) -> String {
    let mut text = serde_json::to_string_pretty(ids).unwrap_or_else(|_| "[]".to_string());
    text.push('\n');
    text
}

/// Record that `id` has been said. Returns false when it already had been, which is the whole
/// answer the caller needs.
///
/// `id` is stored as given; an id that is already present keeps its old position rather than moving
/// to the end, so the file reads as the order things were first said in.
pub(crate) fn remember(ids: &mut Vec<String>, id: &str) -> bool {
    if ids.iter().any(|said| said == id) {
        return false;
    }
    ids.push(id.to_string());
    let over = ids.len().saturating_sub(KEEP);
    if over > 0 {
        ids.drain(..over);
    }
    true
}

fn store(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join(FILE))
}

fn read(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .map(|text| parse(&text))
        .unwrap_or_default()
}

fn write(path: &Path, ids: &[String]) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, encode(ids));
}

/// The four answers a hint can give. A launch that says nothing is the interesting case: without
/// this, "already met you" and "the bubble never came up" look exactly alike from outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Once {
    /// The line went up and the id is on record.
    Said,
    /// The id was already on record, so nothing was said.
    Already,
    /// There is no bubble window to say it in.
    NoBubble,
    /// There is nowhere to keep the record, so saying it would mean saying it every launch.
    NoStore,
}

impl Once {
    /// One line for the log. It names the id, because a second hint logging plain "说了" would read
    /// as this one; and it names the file whenever there is one, because "already said" is only
    /// checkable by a person who knows where to look.
    pub(crate) fn line(self, id: &str, at: Option<&Path>) -> String {
        let file = at
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| FILE.to_string());
        match self {
            Once::Said => format!("提示 {id} 说了，记进 {file}，往后不再说"),
            Once::Already => format!("提示 {id} 上次说过了，这次不吭声（{file} 里已有）"),
            Once::NoBubble => format!("提示 {id} 没说：没有 say 窗口"),
            Once::NoStore => format!("提示 {id} 没说：不知道 {FILE} 该放哪"),
        }
    }
}

/// Say `text` in the bubble the first time `id` comes up, and stay quiet about it afterwards.
///
/// Returns whether it was said. The bubble goes up first and the file is written after: a line
/// marked as said but never shown would be gone for good, while a file that failed to write only
/// costs one repeat next launch.
pub(crate) fn say_once(app: &AppHandle, id: &str, text: &str) -> bool {
    let path = store(app);
    let out = take(app, path.as_deref(), id, text);
    // The decision goes to the log, not just the fact that something happened: a launch that stays
    // quiet has to be able to say why, or "only says hello once" cannot be seen from outside.
    eprintln!("{}", out.line(id, path.as_deref()));
    out == Once::Said
}

/// The decision itself, with the window and the file passed in, so the order that matters is
/// readable in one place: no bubble before no record, and the record written only after the line
/// is up.
fn take(app: &AppHandle, at: Option<&Path>, id: &str, text: &str) -> Once {
    if app.get_webview_window("say").is_none() {
        return Once::NoBubble;
    }
    let Some(path) = at else {
        return Once::NoStore;
    };
    let mut ids = read(path);
    if !remember(&mut ids, id) {
        return Once::Already;
    }
    crate::say::show(app, text, crate::say::hold_ms_for(text));
    write(path, &ids);
    Once::Said
}

/// Say the first-launch line, once the body has had a moment to come up. Called from `goo::start`,
/// which is the first moment there is a window to speak beside.
pub(crate) fn greet(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(GREET_DELAY_MS));
        say_once(&app, HELLO_ID, HELLO);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_id_is_remembered() {
        let mut ids = Vec::new();
        assert!(remember(&mut ids, "hello"));
        assert_eq!(ids, vec!["hello".to_string()]);
    }

    #[test]
    fn the_same_id_is_not_said_twice() {
        let mut ids = Vec::new();
        assert!(remember(&mut ids, "hello"));
        assert!(!remember(&mut ids, "hello"));
        assert_eq!(ids.len(), 1);
    }

    #[test]
    fn a_second_id_does_not_displace_the_first() {
        let mut ids = Vec::new();
        remember(&mut ids, "hello");
        assert!(remember(&mut ids, "hands"));
        assert_eq!(ids, vec!["hello".to_string(), "hands".to_string()]);
    }

    #[test]
    fn old_ids_fall_off_the_front() {
        let mut ids = Vec::new();
        for n in 0..KEEP + 3 {
            assert!(remember(&mut ids, &format!("hint-{n}")));
        }
        assert_eq!(ids.len(), KEEP);
        assert_eq!(ids.first().unwrap(), "hint-3");
        assert_eq!(ids.last().unwrap(), &format!("hint-{}", KEEP + 2));
        // The ones that fell off are free to be said again.
        assert!(remember(&mut ids, "hint-0"));
    }

    #[test]
    fn what_is_written_is_what_is_read() {
        let ids = vec!["hello".to_string(), "夹生 的 id".to_string(), "a\"b\\c".to_string()];
        assert_eq!(parse(&encode(&ids)), ids);
    }

    #[test]
    fn a_damaged_file_reads_as_nothing_said() {
        assert!(parse("").is_empty());
        assert!(parse("null").is_empty());
        assert!(parse("{").is_empty());
        assert!(parse("[1, 2]").is_empty());
        assert!(parse("\"hello\"").is_empty());
        // An empty array is the ordinary first run.
        assert!(parse("[]").is_empty());
    }

    #[test]
    fn an_empty_record_is_still_a_json_array() {
        assert_eq!(encode(&[]), "[]\n");
    }

    #[test]
    fn each_answer_names_itself_the_hint_and_the_file() {
        let at = Path::new("hints.json");
        let said = Once::Said.line("hello", Some(at));
        let already = Once::Already.line("hello", Some(at));
        let quiet = [
            Once::NoBubble.line("hello", None),
            Once::NoStore.line("hello", None),
        ];
        // Every answer leads with the id, so a second hint cannot be mistaken for this one.
        for line in [&said, &already, &quiet[0], &quiet[1]] {
            assert!(line.starts_with("提示 hello "), "{line}");
        }
        // The whole point of the log: "said" and "stayed quiet" must not read the same.
        assert_ne!(said, already);
        assert!(said.contains("往后不再说"), "{said}");
        assert!(already.contains("上次说过"), "{already}");
        // Where it is kept is part of the answer, so a person can go and look.
        assert!(said.contains("hints.json"), "{said}");
        assert!(already.contains("hints.json"), "{already}");
    }
}
