//! The colours the body is drawn with, kept where a restart can find them.
//!
//! The page already owns the palette: `goo-1-core.js` holds `PALETTE` and `window.tako.palette()`
//! repaints from any of its six tokens. What the page cannot do is remember — WebView2's storage
//! goes away with its data folder — so the chosen colours live in `palette.json` beside the app,
//! an object of token → colour. Absent file means the page's own defaults, which is the ordinary
//! first launch.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use tauri::{AppHandle, Manager};

/// Where the colours sit, under the app's own data folder.
const FILE: &str = "palette.json";

/// The tokens the page knows, in the order it declares them. A key outside this list would be
/// accepted by `applyPalette` and then ignored by every draw call — dropped here instead, so the
/// file only ever holds colours that do something.
pub(crate) const KEYS: [&str; 6] = ["ink", "gloss", "shadow", "eyeWhite", "recDot", "cover"];

/// A colour the page can actually paint with: a non-blank string without control characters. A
/// pasted-in colour with a newline in it is an accident, not a skin.
fn usable(value: &str) -> bool {
    !value.trim().is_empty() && !value.chars().any(|c| (c as u32) < 0x20)
}

/// Keep only known tokens with usable values. Everything else is dropped rather than defaulted, so
/// a half-written patch changes the tokens it names and leaves the rest of the skin alone.
pub(crate) fn sanitize(patch: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for key in KEYS {
        if let Some(Value::String(value)) = patch.get(key) {
            if usable(value) {
                out.insert(key.to_string(), Value::String(value.clone()));
            }
        }
    }
    out
}

/// `stored` with `patch` laid over it: the tokens named in `patch` win, the rest of the skin stays.
pub(crate) fn merge(stored: &Map<String, Value>, patch: &Map<String, Value>) -> Map<String, Value> {
    let mut out = stored.clone();
    for (key, value) in patch {
        out.insert(key.clone(), value.clone());
    }
    out
}

/// The file's colours. Anything unreadable reads as "no colours chosen" — a default skin is a
/// small loss, while a skin nobody can get rid of is a much worse one.
pub(crate) fn parse(text: &str) -> Map<String, Value> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(map)) => sanitize(&map),
        _ => Map::new(),
    }
}

/// `colors` as the file's bytes, pretty-printed so a person can open it and edit it by hand.
pub(crate) fn encode(colors: &Map<String, Value>) -> String {
    let mut text = serde_json::to_string_pretty(colors).unwrap_or_else(|_| "{}".to_string());
    text.push('\n');
    text
}

/// The eval that repaints the body with `colors`, or nothing to say when no colours were chosen.
pub(crate) fn script(colors: &Map<String, Value>) -> Option<String> {
    if colors.is_empty() {
        return None;
    }
    let patch = serde_json::to_string(colors).ok()?;
    Some(format!("window.tako && window.tako.palette && window.tako.palette({patch})"))
}

fn store(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join(FILE))
}

fn read(path: &Path) -> Map<String, Value> {
    std::fs::read_to_string(path)
        .map(|text| parse(&text))
        .unwrap_or_default()
}

fn write(path: &Path, colors: &Map<String, Value>) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, encode(colors));
}

/// The eval that puts the stored skin back, for the moment the body's page is up. Called from the
/// shell's page-load hook on `Finished`: the palette is applied by the page the instant it is told,
/// and a page told before its own scripts have run would paint one frame in the default skin first.
pub(crate) fn restore(app: &AppHandle) -> Option<String> {
    let path = store(app)?;
    script(&read(&path))
}

/// Change a token or two and keep the change. Returns the whole skin in force afterwards, so the
/// caller can show what actually stuck.
///
/// The page is repainted before the file is written. A file written but never shown would greet the
/// next launch in a skin the person never saw, while a repaint that failed to save only costs the
/// old colours once.
#[tauri::command]
pub fn palette_set(app: AppHandle, patch: Value) -> Value {
    let patch = match patch {
        Value::Object(map) => sanitize(&map),
        _ => Map::new(),
    };
    let Some(path) = store(&app) else {
        return Value::Object(patch);
    };
    let colors = merge(&read(&path), &patch);
    if let Some(text) = script(&colors) {
        if let Some(window) = app.get_webview_window("goo") {
            let _ = window.eval(text);
        }
    }
    if !patch.is_empty() {
        write(&path, &colors);
    }
    Value::Object(colors)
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

    #[test]
    fn a_known_colour_is_kept() {
        let colors = sanitize(&map(json!({ "ink": "#2b1d17" })));
        assert_eq!(colors.get("ink"), Some(&json!("#2b1d17")));
    }

    #[test]
    fn an_unknown_token_is_dropped() {
        let colors = sanitize(&map(json!({ "ink": "#2b1d17", "tentacle": "#ff0000" })));
        assert_eq!(colors.len(), 1);
        assert!(colors.get("tentacle").is_none());
    }

    #[test]
    fn a_value_that_is_not_a_colour_is_dropped() {
        let colors = sanitize(&map(json!({
            "ink": 12,
            "gloss": "   ",
            "shadow": "#000000\n"
        })));
        assert!(colors.is_empty());
    }

    #[test]
    fn a_patch_leaves_the_other_tokens_alone() {
        let stored = map(json!({ "ink": "#111112", "cover": "#ffffff" }));
        let patch = map(json!({ "ink": "#2b1d17" }));
        let colors = merge(&stored, &patch);
        assert_eq!(colors.get("ink"), Some(&json!("#2b1d17")));
        assert_eq!(colors.get("cover"), Some(&json!("#ffffff")));
    }

    #[test]
    fn what_is_written_is_what_is_read() {
        let colors = map(json!({
            "ink": "#2b1d17",
            "gloss": "rgba(255, 250, 240, 0.7)",
            "eyeWhite": "\"quoted\" 带中文"
        }));
        assert_eq!(parse(&encode(&colors)), colors);
    }

    #[test]
    fn a_damaged_file_reads_as_no_colours() {
        assert!(parse("").is_empty());
        assert!(parse("null").is_empty());
        assert!(parse("{").is_empty());
        assert!(parse("[]").is_empty());
        assert!(parse("42").is_empty());
        // An empty object is the ordinary first launch.
        assert!(parse("{}").is_empty());
    }

    #[test]
    fn an_empty_skin_is_still_a_json_object() {
        assert_eq!(encode(&Map::new()), "{}\n");
    }

    #[test]
    fn an_empty_skin_says_nothing_to_the_page() {
        assert!(script(&Map::new()).is_none());
    }

    #[test]
    fn the_script_names_every_chosen_token() {
        let colors = map(json!({ "ink": "#2b1d17", "cover": "#f4efe6" }));
        let text = script(&colors).expect("a script");
        assert!(text.starts_with("window.tako && window.tako.palette && window.tako.palette("));
        assert!(text.contains("\"ink\":\"#2b1d17\""));
        assert!(text.contains("\"cover\":\"#f4efe6\""));
        assert!(text.ends_with(')'));
    }
}
