"""`entrusted.py` 的模块级纯函数：节奏判定、等待时长、稍后话术、称谓年龄、去空白比对与时间往返。

Run: python3 tests/test_entrust.py. A made-up home keeps the file apart from anything real.
These are plain builders over strings, numbers and timestamps; no model, no window, no network, no disk write beyond TAKO_HOME.
"""
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-entrust-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import entrusted  # noqa: E402


class PaceMode(unittest.TestCase):
    """`pace_mode`: 整句是在说多久来一次才给节奏，带具体事物的句子留给回合。"""

    def test_today(self):
        self.assertEqual(entrusted.pace_mode("今天别找我"), "today")
        self.assertEqual(entrusted.pace_mode("今天别提醒我"), "today")

    def test_fewer(self):
        self.assertEqual(entrusted.pace_mode("少提醒我"), "fewer")
        self.assertEqual(entrusted.pace_mode("以后少找我"), "fewer")
        self.assertEqual(entrusted.pace_mode("你提醒得太多了"), "fewer")

    def test_normal(self):
        self.assertEqual(entrusted.pace_mode("照常提醒我"), "normal")

    def test_unrelated_is_none(self):
        self.assertIsNone(entrusted.pace_mode("今天天气怎么样"))
        # 整句带着具体事物（喝水），不是在说节奏，留给回合判断。
        self.assertIsNone(entrusted.pace_mode("以后少提醒我喝水"))


class WaitAfter(unittest.TestCase):
    """`wait_after`: 推迟一次翻一倍，封顶一天。"""

    def test_first_wait_is_half_hour(self):
        self.assertEqual(entrusted.wait_after(1), 1800)
        self.assertEqual(entrusted.wait_after(0), 1800)

    def test_doubles_each_time(self):
        self.assertEqual(entrusted.wait_after(2), 3600)
        self.assertEqual(entrusted.wait_after(3), 7200)

    def test_caps_at_one_day(self):
        self.assertEqual(entrusted.wait_after(7), 86400)
        self.assertEqual(entrusted.wait_after(8), 86400)


class LaterLine(unittest.TestCase):
    """`later_line`: 稍后话术按等待时长分档。"""

    def test_under_an_hour_is_half_hour(self):
        self.assertEqual(entrusted.later_line(1800), "好，半小时后再说。")
        self.assertEqual(entrusted.later_line(3599), "好，半小时后再说。")

    def test_hours_use_chinese_or_number(self):
        self.assertEqual(entrusted.later_line(3600), "好，一小时后再说。")
        self.assertEqual(entrusted.later_line(7200), "好，两小时后再说。")
        self.assertEqual(entrusted.later_line(14400), "好，四小时后再说。")
        # 没在中文映射表里的小时数，回落成数字。
        self.assertEqual(entrusted.later_line(10800), "好，3小时后再说。")

    def test_one_day_and_over_is_tomorrow(self):
        self.assertEqual(entrusted.later_line(86400), "好，明天再说。")
        self.assertEqual(entrusted.later_line(99999), "好，明天再说。")


class WithAge(unittest.TestCase):
    """`with_age`: 满一天的承诺带上距今天数；自称「你」的插到主语后，其余挂括号。"""

    def test_you_prefixed_goes_after_subject(self):
        now = 1_700_000_000
        created = now - 5 * 86400
        self.assertEqual(entrusted.with_age("你问过他排期", created, now), "你 5 天前问过他排期")

    def test_you_plural_keeps_paren(self):
        now = 1_700_000_000
        created = now - 5 * 86400
        self.assertEqual(entrusted.with_age("你们约过", created, now), "你们约过（5 天前）")

    def test_other_text_uses_paren(self):
        now = 1_700_000_000
        created = now - 5 * 86400
        self.assertEqual(entrusted.with_age("这事再说", created, now), "这事再说（5 天前）")

    def test_under_a_day_keeps_text(self):
        now = 1_700_000_000
        self.assertEqual(entrusted.with_age("你好", now - 3600, now), "你好")


class SameWords(unittest.TestCase):
    """`same_words`: 去掉全部空白后比对；空值不算相等。"""

    def test_whitespace_insensitive(self):
        self.assertTrue(entrusted.same_words("你 好", "你好"))
        self.assertTrue(entrusted.same_words("abc", "abc "))

    def test_empty_and_mismatch(self):
        self.assertFalse(entrusted.same_words("", "x"))
        self.assertFalse(entrusted.same_words(None, "y"))
        self.assertFalse(entrusted.same_words("abc", "abd"))


class TimeRoundtrip(unittest.TestCase):
    """`display_time` / `due_time`: 时间戳与带时区 ISO 串往返一致。"""

    def test_roundtrip_is_exact(self):
        stamp = 1_735_000_000.123456
        shown = entrusted.display_time(stamp)
        self.assertIn("+", shown)
        self.assertEqual(entrusted.due_time(shown), stamp)

    def test_empty_is_none(self):
        self.assertIsNone(entrusted.due_time(None))
        self.assertIsNone(entrusted.due_time(""))

    def test_naive_string_gets_zone(self):
        self.assertIsInstance(entrusted.due_time("2026-12-24 10:00:00"), float)


if __name__ == "__main__":
    unittest.main()
