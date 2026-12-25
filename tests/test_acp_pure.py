"""`tako_acp.py` 里不碰窗口、不碰网络、不起进程的纯函数单测。

Run: python3 tests/test_acp_pure.py. A made-up home keeps the file apart from anything real.
These are builders over strings, dicts and paths; no model, no window, no network, no disk
write beyond TAKO_HOME.
"""
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-acp-pure-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import tako_acp as acp  # noqa: E402

NL = chr(10)


class HandFailureKind(unittest.TestCase):
    """`_hand_failure_kind`: 失败原因按固定优先级归类，认不出落 other。"""

    def test_timeout_words(self):
        self.assertEqual(acp._hand_failure_kind("没等到回应"), "timeout")
        self.assertEqual(acp._hand_failure_kind("操作超时了"), "timeout")
        self.assertEqual(acp._hand_failure_kind("timeout"), "timeout")

    def test_not_found_words(self):
        self.assertEqual(acp._hand_failure_kind("找不到这个窗口"), "not_found")
        self.assertEqual(acp._hand_failure_kind("这段字不在正文里"), "not_found")

    def test_refused_words(self):
        self.assertEqual(acp._hand_failure_kind("被底线拒绝了"), "refused")
        self.assertEqual(acp._hand_failure_kind("密码不能填"), "refused")

    def test_gone_words(self):
        self.assertEqual(acp._hand_failure_kind("窗口没了"), "gone")
        self.assertEqual(acp._hand_failure_kind("gone"), "gone")

    def test_other_when_nothing_matches(self):
        self.assertEqual(acp._hand_failure_kind("手滑了一下"), "other")
        self.assertEqual(acp._hand_failure_kind(""), "other")
        self.assertEqual(acp._hand_failure_kind(None), "other")

    def test_order_timeout_beats_not_found(self):
        # 同一句带两类词时，排在前面的分类优先。
        self.assertEqual(acp._hand_failure_kind("找不到而且超时"), "timeout")


class FailureReason(unittest.TestCase):
    """`_failure_reason`: 命中否定词返回去空白原句，否则空串。"""

    def test_hit_returns_stripped(self):
        self.assertEqual(acp._failure_reason("操作超时"), "操作超时")
        self.assertEqual(acp._failure_reason("  找不到目标  "), "找不到目标")
        self.assertEqual(acp._failure_reason("没做成"), "没做成")

    def test_miss_returns_empty(self):
        self.assertEqual(acp._failure_reason("一切顺利"), "")
        self.assertEqual(acp._failure_reason(""), "")
        self.assertEqual(acp._failure_reason(None), "")


class ParseStep(unittest.TestCase):
    """`_parse_step`: 按「动作：窗口名」拆成 (action, title, window)；认不出动作时 action 为 None。"""

    def test_fill_with_window(self):
        self.assertEqual(
            acp._parse_step("填入输入框：记事本"),
            ("fill", "在窗口里填字：记事本", "记事本"),
        )

    def test_look_with_window(self):
        self.assertEqual(
            acp._parse_step("看了窗口：浏览器"),
            ("look", "看窗口：浏览器", "浏览器"),
        )

    def test_point_without_window(self):
        self.assertEqual(
            acp._parse_step("在窗口上标了一下"),
            ("point", "在窗口上标了一下", ""),
        )

    def test_operate_without_window(self):
        self.assertEqual(
            acp._parse_step("操作窗口"),
            ("operate", "操作窗口", ""),
        )

    def test_unknown_action_keeps_sentence(self):
        self.assertEqual(
            acp._parse_step("随便说一句"),
            (None, "随便说一句", ""),
        )


class ResolveLink(unittest.TestCase):
    """`_resolve_link`: 剥 file:// 前缀并解转义，相对路径按 cwd 补全，空 uri 不落目录。"""

    def setUp(self):
        self.cwd = tempfile.mkdtemp(prefix="tako-acp-link-")

    def test_file_scheme_plain(self):
        self.assertEqual(acp._resolve_link("file:///tmp/a b.txt", self.cwd), "/tmp/a b.txt")

    def test_file_scheme_unescapes(self):
        self.assertEqual(acp._resolve_link("file:///tmp/a%20b.txt", self.cwd), "/tmp/a b.txt")

    def test_empty_uri_is_empty(self):
        self.assertEqual(acp._resolve_link("", self.cwd), "")
        self.assertEqual(acp._resolve_link(None, self.cwd), "")

    def test_relative_joins_cwd(self):
        self.assertEqual(
            acp._resolve_link("rel/doc.md", self.cwd),
            str(pathlib.Path(self.cwd) / "rel/doc.md"),
        )

    def test_absolute_stays_absolute(self):
        self.assertEqual(acp._resolve_link("/abs/doc.md", self.cwd), "/abs/doc.md")


class Compose(unittest.TestCase):
    """`_compose`: 把 ContentBlock 列表拼成正文与 files；非字典块忽略。"""

    def setUp(self):
        self.cwd = tempfile.mkdtemp(prefix="tako-acp-compose-")

    def test_mixed_blocks(self):
        prompt = [
            {"type": "text", "text": "你好"},
            {"type": "resource_link", "uri": "file:///tmp/a%20b.txt"},
            {"type": "resource", "resource": {"uri": "u1", "text": "材料一段"}},
            {"type": "image"},
            {"type": "audio"},
            "not-a-dict",
        ]
        text, files = acp._compose(prompt, self.cwd)
        expected = NL.join([
            "你好",
            "（下面这段来自 u1）",
            "材料一段",
            "（这一轮带了 2 张图片/音频，ACP 这条路还递不了，只能递文件路径。）",
        ])
        self.assertEqual(text, expected)
        self.assertEqual(files, ["/tmp/a b.txt"])

    def test_empty_prompt(self):
        self.assertEqual(acp._compose([], self.cwd), ("", []))

    def test_resource_truncation_marker(self):
        long = "字" * 20001
        prompt = [{"type": "resource", "resource": {"uri": "u2", "text": long}}]
        text, files = acp._compose(prompt, self.cwd)
        self.assertIn("（超出 20000 字，已截断）", text)
        self.assertEqual(files, [])


class Version(unittest.TestCase):
    def test_version_is_non_empty_string(self):
        self.assertIsInstance(acp._version(), str)
        self.assertTrue(acp._version().strip())


if __name__ == "__main__":
    unittest.main()
