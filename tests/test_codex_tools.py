"""`codex_tools.py` 的纯函数分支：写权限根判定、输出截断与沙箱配置串。

Run: python3 tests/test_codex_tools.py. A made-up home keeps the file apart from anything real.
These are plain functions over paths and strings; no command runs, no file is written, no network.
"""
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-codex-tools-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import codex_tools  # noqa: E402


class Inside(unittest.TestCase):
    """`inside`: a path is writable only when it equals a root or sits under it."""

    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="tako-root-")

    def test_equal_root_is_inside(self):
        self.assertTrue(codex_tools.inside(self.root, [self.root]))

    def test_child_path_is_inside(self):
        child = os.path.join(self.root, "child", "note.txt")
        self.assertTrue(codex_tools.inside(child, [self.root]))

    def test_sibling_name_is_rejected(self):
        sibling = self.root + "bar"
        self.assertFalse(codex_tools.inside(sibling, [self.root]))

    def test_prefix_boundary_does_not_match(self):
        parent = os.path.dirname(self.root)
        other = os.path.join(parent, self.root + "x")
        self.assertFalse(codex_tools.inside(other, [self.root]))

    def test_multi_root_hit(self):
        other = tempfile.mkdtemp(prefix="tako-other-")
        self.assertTrue(codex_tools.inside(os.path.join(other, "x"), [self.root, other]))

    def test_multi_root_miss(self):
        other = tempfile.mkdtemp(prefix="tako-other-")
        self.assertFalse(codex_tools.inside("/etc/hosts", [self.root, other]))


class Clip(unittest.TestCase):
    """`_clip`: keep the head and tail, collapse the middle of an over-long output."""

    def test_short_text_is_kept(self):
        self.assertEqual(codex_tools._clip("abc"), "abc")

    def test_long_text_keeps_head_and_tail_with_marker(self):
        long = "x" * 50000
        out = codex_tools._clip(long)
        half = codex_tools.OUTPUT_LIMIT // 2
        self.assertTrue(len(out) > codex_tools.OUTPUT_LIMIT)
        self.assertEqual(out[:half], "x" * half)
        self.assertEqual(out[-half:], "x" * half)
        self.assertIn("中间省略", out)


class Profile(unittest.TestCase):
    """`profile`: render the sandbox write policy for the given writable roots."""

    def test_each_root_is_a_subpath(self):
        roots = ["/tmp/foo", "/home/u"]
        out = codex_tools.profile(roots)
        self.assertIn('(subpath "/tmp/foo")', out)
        self.assertIn('(subpath "/home/u")', out)

    def test_policy_denies_file_write_excepted(self):
        out = codex_tools.profile(["/tmp/foo"])
        self.assertIn("deny file-write*", out)
        self.assertIn('literal "/dev/null"', out)
        self.assertIn('literal "/dev/zero"', out)


if __name__ == "__main__":
    unittest.main()
