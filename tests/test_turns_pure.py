"""Turn panel parsing rules (`turns.py`): usage fields, step act words, intent rows,
row numbers, receipt parsing and list-only filtering.

Run: python3 tests/test_turns_pure.py. A made-up home keeps the file apart from anything real.
These are plain dict/string rules; no model, no window, no network, and no turn runs here.
"""
import atexit
import os
import pathlib
import shutil
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-turns-pure-test-")
    atexit.register(shutil.rmtree, _home, True)
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import turns  # noqa: E402

NL = chr(10)


class UsageFields(unittest.TestCase):
    def test_none_usage_has_only_none_fields(self):
        self.assertEqual(turns.usage_fields(None), {"input": None, "cached": None, "output": None, "total": None})

    def test_full_usage_keeps_numbers_and_drops_string_limits(self):
        usage = {
            "last": {"inputTokens": 12, "cachedInputTokens": 3, "outputTokens": 5},
            "total": {"totalTokens": 20},
            "costUsd": 0.01,
            "limits": {"max": 8, "ratio": 0.5, "note": "x"},
        }
        out = turns.usage_fields(usage)
        self.assertEqual(out["input"], 12)
        self.assertEqual(out["cached"], 3)
        self.assertEqual(out["output"], 5)
        self.assertEqual(out["total"], 20)
        self.assertEqual(out["cost_usd"], 0.01)
        self.assertEqual(out["limit_max"], 8)
        self.assertEqual(out["limit_ratio"], 0.5)
        self.assertNotIn("limit_note", out)

    def test_no_cost_or_limits_adds_no_extra_keys(self):
        out = turns.usage_fields({"last": {"inputTokens": 1}})
        self.assertNotIn("cost_usd", out)
        self.assertFalse([k for k in out if k.startswith("limit_")])


class ActOf(unittest.TestCase):
    def test_fixed_step_kind_words(self):
        self.assertEqual(turns.act_of({"type": "commandExecution"}), "run")
        self.assertEqual(turns.act_of({"type": "webSearch"}), "search")
        self.assertEqual(turns.act_of({"type": "fileChange"}), "file")
        self.assertEqual(turns.act_of({"type": "mcpToolCall"}), "run")

    def test_tool_call_maps_known_tool_to_its_word(self):
        for tool, word in {"fill_input": "write", "list_windows": "look", "read_wechat": "read",
                           "listen": "listen", "entrust": "write"}.items():
            self.assertEqual(turns.act_of({"type": "dynamicToolCall", "tool": tool}), word)

    def test_unknown_tool_falls_back_to_run(self):
        self.assertEqual(turns.act_of({"type": "dynamicToolCall", "tool": "nope"}), "run")

    def test_unknown_kind_is_empty(self):
        self.assertEqual(turns.act_of({"type": "weird"}), "")
        self.assertEqual(turns.act_of({}), "")


class IntentRows(unittest.TestCase):
    def test_empty_rows_are_empty(self):
        self.assertEqual(turns._intent_rows(None), [])
        self.assertEqual(turns._intent_rows([]), [])

    def test_me_and_her_side_with_stringy_text_and_name(self):
        rows = [{"is_me": True, "text": "hi", "who": ""}, {"is_me": False, "text": "yo", "who": "阿青"}]
        self.assertEqual(turns._intent_rows(rows), [
            {"from": "me", "text": "hi", "name": ""},
            {"from": "her", "text": "yo", "name": "阿青"},
        ])

    def test_missing_text_and_name_become_empty_string(self):
        self.assertEqual(turns._intent_rows([{"is_me": True}]), [{"from": "me", "text": "", "name": ""}])


class RowNumber(unittest.TestCase):
    def test_plain_digit_row(self):
        self.assertEqual(turns._row_number("2", None), 2)

    def test_circled_row_number(self):
        self.assertEqual(turns._row_number(None, "②"), 2)


class Receipts(unittest.TestCase):
    def test_later_line_wins_and_folded_target_is_kept(self):
        text = NL.join(["第2条 改好：写完了", "② 没改：卡住", "第4条 并入第3条"])
        self.assertEqual(turns.receipts(text), {2: ("没改", "卡住", None), 4: ("并入", "", 3)})

    def test_folded_into_two_digit_target(self):
        self.assertEqual(turns.receipts(NL.join(["① 并入③", "第2条 并入第12条"])),
                         {1: ("并入", "", 3), 2: ("并入", "", 12)})

    def test_empty_text_is_empty_map(self):
        self.assertEqual(turns.receipts(""), {})


class WithoutListed(unittest.TestCase):
    def test_listed_progress_lines_are_left_out(self):
        text = NL.join(["第2条 改好：写完了", "② 没改：卡住", "第4条 在改：还在弄", "第5条 并入第1条", "第3条 没做：原因"])
        out = turns.without_listed(text)
        self.assertIn("② 没改：卡住", out)
        self.assertIn("第3条 没做：原因", out)
        self.assertNotIn("改好", out)
        self.assertNotIn("在改", out)
        self.assertNotIn("并入", out)

    def test_plain_lines_are_kept(self):
        text = NL.join(["一段总结", "第1条 要你定：选哪个"])
        self.assertEqual(turns.without_listed(text), text)

    def test_empty_text_returns_itself(self):
        self.assertEqual(turns.without_listed(""), "")


class ShownRows(unittest.TestCase):
    def test_folded_rows_are_not_shown(self):
        items = [{"state": "改好"}, {"state": "并入"}, {"state": "在改"}]
        self.assertEqual(turns.shown_rows(items), [{"state": "改好"}, {"state": "在改"}])

    def test_empty_is_empty(self):
        self.assertEqual(turns.shown_rows([]), [])


class TooOld(unittest.TestCase):
    def test_newer_codex_message_is_too_old(self):
        self.assertTrue(turns.too_old(turns.TurnFailed({"message": "requires a newer version of codex 9"})))

    def test_other_failure_is_not_too_old(self):
        self.assertFalse(turns.too_old(turns.TurnFailed({"message": "thread too heavy"})))
        self.assertFalse(turns.too_old(TimeoutError()))


if __name__ == "__main__":
    unittest.main()
