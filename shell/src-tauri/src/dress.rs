//! What the body is wearing, kept where a restart can find it.
//!
//! The page already owns the wardrobe: `goo-1-core.js` holds `AXES` (what can be worn on each axis)
//! and `DRESS` (what is worn now), and `window.tako.dress()` swaps any listed value. What the page
//! cannot do is remember — WebView2's storage goes away with its data folder — so the outfit lives
//! in `dress.json` beside the app, an object of axis → value. An absent file means the page's own
//! defaults, which is a blob with nothing on.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use tauri::{AppHandle, Manager};

/// Where the outfit sits, under the app's own data folder.
const FILE: &str = "dress.json";

/// One axis of the wardrobe: the name the page uses and the values it will accept. The first listed
/// value is what the axis looks like when nobody has chosen, so an untouched axis and a saved
/// `none` mean the same thing.
struct Axis {
    key: &'static str,
    values: &'static [&'static str],
}

/// Mirrors `AXES` in `goo-1-core.js`. A value the page would refuse would still be saved here and
/// then silently dropped on restore, so it is refused at the door: the file only ever holds things
/// the body can actually put on. Strict equality also turns away `" bowTie "` — a space is not a
/// different way to wear a bow, it is a typo.
const AXES: [Axis; 1] = [Axis {
    key: "accessory",
    values: &["none", "bowTie"],
}];

impl Axis {
    fn unworn(&self) -> &'static str {
        self.values[0]
    }

    fn wears(&self, value: &str) -> bool {
        self.values.iter().any(|v| *v == value)
    }
}

/// Keep only known axes carrying a value that axis lists. Everything else is dropped rather than
/// defaulted, so a half-written patch changes the axis it names and leaves the rest of the outfit
/// alone.
pub(crate) fn sanitize(patch: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for axis in AXES.iter() {
        if let Some(Value::String(value)) = patch.get(axis.key) {
            if axis.wears(value) {
                out.insert(axis.key.to_string(), Value::String(value.clone()));
            }
        }
    }
    out
}

/// `stored` with `patch` laid over it: the axes named in `patch` win, the rest of the outfit stays.
pub(crate) fn merge(stored: &Map<String, Value>, patch: &Map<String, Value>) -> Map<String, Value> {
    let mut out = stored.clone();
    for (key, value) in patch {
        out.insert(key.clone(), value.clone());
    }
    out
}

/// The file's outfit. Anything unreadable reads as "nothing has been worn" — a default body is a
/// small loss, while an outfit nobody can take off is a much worse one.
pub(crate) fn parse(text: &str) -> Map<String, Value> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(map)) => sanitize(&map),
        _ => Map::new(),
    }
}

/// `dress` as the file's bytes, pretty-printed so a person can open it and edit it by hand.
pub(crate) fn encode(dress: &Map<String, Value>) -> String {
    let mut text = serde_json::to_string_pretty(dress).unwrap_or_else(|_| "{}".to_string());
    text.push('\n');
    text
}

/// Whether every axis in `dress` is at its unworn value, i.e. the blob is already dressed the way
/// the page draws it by itself.
fn nothing_worn(dress: &Map<String, Value>) -> bool {
    AXES.iter().all(|axis| match dress.get(axis.key) {
        Some(Value::String(value)) => value == axis.unworn(),
        _ => true,
    })
}

/// The eval that puts `dress` on, or nothing to say when the body is already wearing it — an empty
/// file, or one that only records `none`, would otherwise cost a pointless repaint on every launch.
pub(crate) fn script(dress: &Map<String, Value>) -> Option<String> {
    if dress.is_empty() || nothing_worn(dress) {
        return None;
    }
    let patch = serde_json::to_string(dress).ok()?;
    Some(format!("window.tako && window.tako.dress && window.tako.dress({patch})"))
}

fn store(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join(FILE))
}

fn read(path: &Path) -> Map<String, Value> {
    std::fs::read_to_string(path)
        .map(|text| parse(&text))
        .unwrap_or_default()
}

fn write(path: &Path, dress: &Map<String, Value>) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, encode(dress));
}

/// The eval that puts the stored outfit back, for the moment the body's page is up. Called from the
/// shell's page-load hook on `Finished`: the page dresses itself the instant it is told, and a page
/// told before its own scripts have run would paint one bare frame first.
pub(crate) fn restore(app: &AppHandle) -> Option<String> {
    let path = store(app)?;
    script(&read(&path))
}

/// Put something on, take it off, and keep the change. Returns the whole outfit in force
/// afterwards, so the caller can show what actually stuck.
///
/// The page is dressed before the file is written. A file written but never shown would greet the
/// next launch in something the person never saw, while a dress that failed to save only costs the
/// old outfit once.
#[tauri::command]
pub fn dress_set(app: AppHandle, patch: Value) -> Value {
    let patch = match patch {
        Value::Object(map) => sanitize(&map),
        _ => Map::new(),
    };
    let Some(path) = store(&app) else {
        return Value::Object(patch);
    };
    let dress = merge(&read(&path), &patch);
    if let Some(text) = script(&dress) {
        if let Some(window) = app.get_webview_window("goo") {
            let _ = window.eval(text);
        }
    }
    if !patch.is_empty() {
        write(&path, &dress);
    }
    Value::Object(dress)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn map(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => panic!("not an object"),
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tako-dress-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a temp dir");
        dir.join(FILE)
    }

    #[test]
    fn a_listed_value_is_kept() {
        let dress = sanitize(&map(json!({ "accessory": "bowTie" })));
        assert_eq!(dress.get("accessory"), Some(&json!("bowTie")));
    }

    #[test]
    fn an_unknown_axis_is_dropped() {
        let dress = sanitize(&map(json!({ "accessory": "bowTie", "hat": "none" })));
        assert_eq!(dress.len(), 1);
        assert!(dress.get("hat").is_none());
    }

    #[test]
    fn a_value_the_page_would_refuse_is_dropped() {
        let dress = sanitize(&map(json!({
            "accessory": "hat",
            "accessory2": 5
        })));
        assert!(dress.is_empty());
        // A space is a typo, not another way to wear a bow.
        assert!(sanitize(&map(json!({ "accessory": " bowTie " }))).is_empty());
    }

    #[test]
    fn a_patch_leaves_the_axes_it_does_not_name_alone() {
        let stored = map(json!({ "accessory": "bowTie", "hat": "cap" }));
        let patch = map(json!({ "hat": "none" }));
        let dress = merge(&stored, &patch);
        assert_eq!(dress.get("accessory"), Some(&json!("bowTie")));
        assert_eq!(dress.get("hat"), Some(&json!("none")));
    }

    #[test]
    fn what_is_written_is_what_is_read() {
        let dress = map(json!({ "accessory": "bowTie" }));
        assert_eq!(parse(&encode(&dress)), dress);
        // Nothing on round-trips as nothing on.
        assert!(parse(&encode(&Map::new())).is_empty());
    }

    #[test]
    fn a_damaged_file_reads_as_nothing_worn() {
        assert!(parse("").is_empty());
        assert!(parse("null").is_empty());
        assert!(parse("{").is_empty());
        assert!(parse("[]").is_empty());
        assert!(parse("42").is_empty());
        assert!(parse(r#"{"accessory": "hat"}"#).is_empty());
        assert!(parse(r#"{"accessory": 3}"#).is_empty());
        // An empty object is the ordinary first launch.
        assert!(parse("{}").is_empty());
    }

    #[test]
    fn an_empty_outfit_is_still_a_json_object() {
        assert_eq!(encode(&Map::new()), "{}\n");
    }

    #[test]
    fn an_empty_outfit_says_nothing_to_the_page() {
        assert!(script(&Map::new()).is_none());
        // A file that only records `none` has nothing to put back either.
        assert!(script(&map(json!({ "accessory": "none" }))).is_none());
    }

    #[test]
    fn the_script_names_the_axis_and_what_is_on_it() {
        let text = script(&map(json!({ "accessory": "bowTie" }))).expect("a script");
        assert!(text.starts_with("window.tako && window.tako.dress && window.tako.dress("));
        assert!(text.contains("\"accessory\":\"bowTie\""));
        assert!(text.ends_with(')'));
    }

    #[test]
    fn an_outfit_survives_the_file() {
        let path = temp("roundtrip");
        write(&path, &map(json!({ "accessory": "bowTie" })));
        assert_eq!(read(&path).get("accessory"), Some(&json!("bowTie")));
        // Taking it off is a write like any other, and a missing file reads as nothing worn.
        write(&path, &map(json!({ "accessory": "none" })));
        assert!(script(&read(&path)).is_none());
        let _ = std::fs::remove_dir_all(path.parent().expect("a parent"));
        assert!(read(&path).is_empty());
    }
}
