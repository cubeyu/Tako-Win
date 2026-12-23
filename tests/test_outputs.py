"""Output organizers (`outputs.py`): folder-name normalization, file listing and since-snapshot comparison.

Run: python3 tests/test_outputs.py. A made-up home keeps the file apart from anything real.
These are plain string rules and temporary-directory comparisons; no model, no window, no network,
and no external process (no LibreOffice, no sips, no Spotlight).
"""
import atexit
import os
import pathlib
import shutil
import sys
import tempfile
import time
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-outputs-test-")
    atexit.register(shutil.rmtree, _home, True)
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import outputs  # noqa: E402


class FolderName(unittest.TestCase):
    def test_missing_chat_falls_back_to_tako(self):
        self.assertEqual(outputs.folder_name(None), "tako")
        self.assertEqual(outputs.folder_name({}), "tako")

    def test_chinese_is_kept(self):
        self.assertEqual(outputs.folder_name({"name": "会议记录"}), "会议记录")

    def test_spaces_become_one_dash(self):
        self.assertEqual(outputs.folder_name({"name": "My Report 2026"}), "My-Report-2026")

    def test_path_symbols_become_dashes(self):
        self.assertEqual(outputs.folder_name({"name": "a/b/c.docx"}), "a-b-c-docx")
        self.assertEqual(outputs.folder_name({"name": "hello.world"}), "hello-world")
        self.assertEqual(outputs.folder_name({"name": "a:b;c"}), "a-b-c")

    def test_leading_and_trailing_dashes_are_stripped(self):
        self.assertEqual(outputs.folder_name({"name": "  空格 前缀 后缀  "}), "空格-前缀-后缀")

    def test_emoji_is_stripped(self):
        self.assertEqual(outputs.folder_name({"name": "emoji😀face"}), "emoji-face")
        self.assertEqual(outputs.folder_name({"name": "😀hello😀"}), "hello")

    def test_underscore_and_digits_are_kept(self):
        self.assertEqual(outputs.folder_name({"name": "under_score_123"}), "under_score_123")

    def test_pure_illegal_name_falls_back_to_tako(self):
        self.assertEqual(outputs.folder_name({"name": ""}), "tako")
        self.assertEqual(outputs.folder_name({"name": "----"}), "tako")
        self.assertEqual(outputs.folder_name({"name": "///"}), "tako")
        self.assertEqual(outputs.folder_name({"name": "  --  "}), "tako")

    def test_runs_of_illegal_chars_collapse_to_one_dash(self):
        self.assertEqual(outputs.folder_name({"name": "a//b"}), "a-b")

    def test_name_is_capped_at_twenty_four(self):
        self.assertEqual(outputs.folder_name({"name": "x" * 30}), "x" * 24)
        long_chinese = "中文标题" * 10
        name = outputs.folder_name({"name": long_chinese})
        self.assertEqual(len(name), 24)
        self.assertTrue(name.startswith("中文标题"))


class FilesIn(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.mkdtemp(prefix="tako-files-")
        self.addCleanup(shutil.rmtree, self.folder, True)
        root = pathlib.Path(self.folder)
        (root / "a.txt").write_text("1")
        (root / ".hidden").write_text("2")
        sub = root / "sub"
        sub.mkdir()
        (sub / "b.md").write_text("3")
        (sub / ".hid2").write_text("4")

    def test_lists_regular_files_and_skips_hidden_ones(self):
        found = outputs.files_in(self.folder)
        rel = sorted(pathlib.Path(p).relative_to(self.folder).as_posix() for p in found)
        self.assertEqual(rel, ["a.txt", "sub/b.md"])

    def test_missing_folder_is_empty(self):
        self.assertEqual(outputs.files_in(pathlib.Path(self.folder) / "nope"), {})


class MadeSince(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.mkdtemp(prefix="tako-since-")
        self.addCleanup(shutil.rmtree, self.folder, True)
        root = pathlib.Path(self.folder)
        (root / "a.txt").write_text("1")
        sub = root / "sub"
        sub.mkdir()
        (sub / "b.md").write_text("3")
        self.before = outputs.files_in(self.folder)

    def rel(self, paths):
        return sorted(pathlib.Path(p).relative_to(self.folder).as_posix() for p in paths)

    def test_unchanged_folder_is_empty(self):
        self.assertEqual(outputs.made_since(self.folder, self.before), [])

    def test_new_file_is_listed(self):
        (pathlib.Path(self.folder) / "sub" / "new.png").write_text("5")
        self.assertEqual(self.rel(outputs.made_since(self.folder, self.before)), ["sub/new.png"])

    def test_changed_file_is_listed_after_mtime_changes(self):
        snapshot = outputs.files_in(self.folder)
        target = pathlib.Path(self.folder) / "a.txt"
        time.sleep(0.02)
        target.write_text("111")
        os.utime(target, None)
        self.assertEqual(self.rel(outputs.made_since(self.folder, snapshot)), ["a.txt"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
