"""Webfill page-code helpers (`webfill.py`): AppleScript quoting, payload packing,
window picking, answer parsing and file kind/type rules.

Run: python3 tests/test_webfill.py. A made-up home keeps the file apart from anything real.
These are pure string / dict / list rules; no model, no browser window, no network,
and no script is ever executed from a test.
"""
import atexit
import base64
import json
import os
import pathlib
import shutil
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-webfill-test-")
    atexit.register(shutil.rmtree, _home, True)
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import webfill  # noqa: E402


def _tail_call(code):
    """The four arguments in the final `})(step, field, data, mark)` call, as JSON values."""
    tail = code[code.rindex("(") + 1:code.rindex(")")]
    return json.loads("[" + tail + "]")


class Quoted(unittest.TestCase):
    def test_plain_text_is_wrapped_in_quotes(self):
        self.assertEqual(webfill.quoted("hello"), '"hello"')

    def test_empty_string_is_two_quotes(self):
        self.assertEqual(webfill.quoted(""), '""')

    def test_backslash_quote_and_newline_are_escaped(self):
        self.assertEqual(webfill.quoted('a"b\\c\nd'), '"a\\"b\\\\c\\nd"')


class PageCode(unittest.TestCase):
    def test_none_text_travels_as_null(self):
        step, field, data, mark = _tail_call(webfill.page_code("start", None, None, "m1"))
        self.assertEqual(step, "start")
        self.assertEqual(field, "")
        self.assertIsNone(data)
        self.assertEqual(mark, "m1")

    def test_text_travels_as_base64_utf8(self):
        _, _, data, _ = _tail_call(webfill.page_code("paste", "field-b", "你好 Tako", "m2"))
        self.assertEqual(base64.b64decode(data).decode(), "你好 Tako")

    def test_field_keeps_the_given_name(self):
        _, field, _, _ = _tail_call(webfill.page_code("check", "正文框", "x", "m3"))
        self.assertEqual(field, "正文框")


class Answer(unittest.TestCase):
    def test_valid_json_dict_passes_through(self):
        self.assertEqual(webfill.answer('{"ok": true}'), {"ok": True})

    def test_empty_or_none_answer_is_empty_dict(self):
        self.assertEqual(webfill.answer(""), {})
        self.assertEqual(webfill.answer(None), {})

    def test_unreadable_answer_keeps_a_short_raw_copy(self):
        out = webfill.answer("not json {")
        self.assertEqual(out, {"error": "unreadable", "raw": "not json {"})
        long_raw = webfill.answer("x" * 300)
        self.assertEqual(len(long_raw["raw"]), 200)


class ScriptingOff(unittest.TestCase):
    def test_recognizes_apple_events_blocked_in_english(self):
        self.assertTrue(webfill.scripting_off("JavaScript turned off in the browser"))
        self.assertTrue(webfill.scripting_off("Please allow JavaScript from Apple Events"))

    def test_recognizes_the_chinese_prompt(self):
        self.assertTrue(webfill.scripting_off("允许 JavaScript from Apple 事件 once"))

    def test_ordinary_error_is_not_scripting_off(self):
        self.assertFalse(webfill.scripting_off("窗口不在前台"))
        self.assertFalse(webfill.scripting_off(""))


class KindOf(unittest.TestCase):
    def test_all_video_files_are_video(self):
        self.assertEqual(webfill.kind_of(["a.mp4", "b.mkv"]), "video")

    def test_all_image_files_are_image(self):
        self.assertEqual(webfill.kind_of(["c.PNG", "d.jpg"]), "image")

    def test_mixed_or_unknown_files_return_empty(self):
        self.assertEqual(webfill.kind_of(["a.mp4", "b.png"]), "")
        self.assertEqual(webfill.kind_of(["readme.txt"]), "")
        self.assertEqual(webfill.kind_of(["x"]), "")
        self.assertEqual(webfill.kind_of([]), "")


class TypeOf(unittest.TestCase):
    def test_known_extension_maps_to_mime(self):
        self.assertEqual(webfill.type_of("a.png"), "image/png")
        self.assertEqual(webfill.type_of("b.PDF"), "application/pdf")

    def test_missing_or_unknown_extension_is_empty(self):
        self.assertEqual(webfill.type_of("noext"), "")
        self.assertEqual(webfill.type_of("x.xyz"), "")


class WhichWindow(unittest.TestCase):
    def setUp(self):
        self.output = "\n".join([
            "111\t10\t20\t300\t220\thttps://a.example/页面\t记事本",
            "222\t400\t20\t700\t220\thttps://b.example/\t其他窗口",
        ])

    def test_frame_match_wins_when_unique(self):
        self.assertEqual(
            webfill.which_window(self.output, "记事本", {"x": 10, "y": 20, "w": 290, "h": 200}),
            ("111", "https://a.example/页面"),
        )

    def test_title_match_wins_without_frame(self):
        self.assertEqual(webfill.which_window(self.output, "其他窗口", None),
                         ("222", "https://b.example/"))

    def test_single_window_falls_back(self):
        single = "222\t400\t20\t700\t220\thttps://b.example/\t其他窗口"
        self.assertEqual(webfill.which_window(single, None, None),
                         ("222", "https://b.example/"))

    def test_no_match_returns_none(self):
        self.assertIsNone(webfill.which_window("", None, None))
        self.assertIsNone(webfill.which_window("bad line only", None, None))
        self.assertIsNone(webfill.which_window(self.output, "不存在的标题", None))


class UploadCode(unittest.TestCase):
    def test_none_data_travels_as_null(self):
        step, field, data, mark = _tail_call(webfill.upload_code("start", None, None, "m1"))
        self.assertEqual(step, "start")
        self.assertEqual(field, "")
        self.assertIsNone(data)
        self.assertEqual(mark, "m1")

    def test_dict_data_is_json_encoded(self):
        _, _, data, _ = _tail_call(webfill.upload_code("step", "f", {"k": 1}, "m2"))
        self.assertEqual(json.loads(data), {"k": 1})

    def test_plain_string_data_is_kept_as_is(self):
        _, _, data, _ = _tail_call(webfill.upload_code("step", "f", "plain string", "m3"))
        self.assertEqual(data, "plain string")


class Scripts(unittest.TestCase):
    def test_windows_script_quoted_the_bundle_id(self):
        script = webfill.windows_script("com.google.Chrome")
        self.assertIn('tell application "com.google.Chrome"', script)

    def test_run_script_packs_window_id_and_quoted_page_code(self):
        script = webfill.run_script("com.google.Chrome", 42, "start", "f", "x", "m")
        self.assertIn("window id 42", script)
        self.assertIn("tell application \"com.google.Chrome\"", script)
        self.assertTrue(script.endswith('"'))

    def test_upload_script_casts_window_id_to_int(self):
        script = webfill.upload_script("com.google.Chrome", "7", "step", "f", "d", "m")
        self.assertIn("window id 7", script)


if __name__ == "__main__":
    unittest.main(verbosity=2)
