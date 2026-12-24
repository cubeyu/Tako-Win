"""`tako_mcp_server.py` 的纯函数：客户端放行名单、记录子串过滤、工具结果打包。

Run: python3 tests/test_mcp_server.py. A made-up home keeps the file apart from
anything real. These touch no network, no window, no model, no disk write beyond
TAKO_HOME; the door-forwarding and center-memory paths are covered elsewhere.
"""
import json
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-mcp-server-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import tako_mcp_server as server  # noqa: E402


class Allowed(unittest.TestCase):
    """`_allowed`: per-client consent, default off; `*` opens the door to everyone."""

    def test_missing_or_non_list_is_closed(self):
        self.assertFalse(server._allowed({}, "cursor"))
        self.assertFalse(server._allowed({"context_clients": []}, "cursor"))
        self.assertFalse(server._allowed({"context_clients": "cursor"}, "cursor"))
        self.assertFalse(server._allowed({"context_clients": 1}, "cursor"))

    def test_named_client_matches_case_insensitively_with_trim(self):
        self.assertTrue(server._allowed({"context_clients": ["Cursor"]}, "cursor"))
        self.assertTrue(server._allowed({"context_clients": ["Cursor"]}, "Cursor"))
        self.assertTrue(server._allowed({"context_clients": [" cursor ", "claude"]}, "CURSOR"))

    def test_star_opens_for_everyone(self):
        self.assertTrue(server._allowed({"context_clients": ["*"]}, "anyone"))

    def test_not_listed_is_closed(self):
        self.assertFalse(server._allowed({"context_clients": ["claude"]}, "cursor"))

    def test_non_string_entries_are_ignored(self):
        # Numbers, None and non-str rows are skipped; a legal string still counts.
        self.assertTrue(server._allowed({"context_clients": [1, None, "cursor"]}, "cursor"))
        self.assertFalse(server._allowed({"context_clients": [1, None]}, "cursor"))


class Matched(unittest.TestCase):
    """`_matched`: substring filter over rows the center already handed back."""

    def setUp(self):
        self.rows = [
            {"asked": "Tako 到 Windows", "where": "记事本"},
            {"asked": "天气怎么样", "where": "面板"},
            {"asked": "帮我写代码", "where": "编辑器"},
        ]

    def test_empty_query_keeps_rows_up_to_limit(self):
        self.assertEqual(len(server._matched(self.rows, "", 8)), 3)
        self.assertEqual(len(server._matched(self.rows, "", 1)), 1)

    def test_substring_hit(self):
        hits = server._matched(self.rows, "天气", 8)
        self.assertEqual([row["where"] for row in hits], ["面板"])

    def test_match_is_case_insensitive(self):
        hits = server._matched(self.rows, "TAKO", 8)
        self.assertEqual([row["where"] for row in hits], ["记事本"])

    def test_miss_is_empty(self):
        self.assertEqual(server._matched(self.rows, "不存在的词", 8), [])

    def test_result_is_a_copy_truncated_to_limit(self):
        hits = server._matched(self.rows, "", 2)
        self.assertEqual(len(hits), 2)
        self.assertIsNot(hits, self.rows)


class ToolResult(unittest.TestCase):
    """`_tool_result`: one text block carrying the whole state; isError only on failure."""

    def test_success_carries_state_without_is_error(self):
        state = {"ok": True, "text": "hi"}
        out = server._tool_result(state)
        self.assertEqual(out["content"], [{"type": "text", "text": json.dumps(state, ensure_ascii=False)}])
        self.assertNotIn("isError", out)
        self.assertEqual(json.loads(out["content"][0]["text"]), state)

    def test_failed_ok_flag_marks_error(self):
        out = server._tool_result({"ok": False, "error": "连不上"})
        self.assertTrue(out["isError"])
        self.assertEqual(out["content"][0]["type"], "text")

    def test_present_error_marks_error_even_when_ok(self):
        out = server._tool_result({"ok": True, "error": "有个错"})
        self.assertTrue(out["isError"])

    def test_error_text_round_trips(self):
        state = {"ok": False, "error": "Tako 那边没有回应。"}
        out = server._tool_result(state)
        self.assertEqual(json.loads(out["content"][0]["text"]), state)


if __name__ == "__main__":
    unittest.main()
