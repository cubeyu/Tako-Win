"""Greeting line rules (`greetings.py`): how a model line is kept, what counts as a secret, and the per-app/chat state.

Run: python3 tests/test_greetings.py. A made-up home keeps the file apart from anything real.
These are plain functions over strings and a small JSON state in a temp folder; no model, no window, no door.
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
    _home = tempfile.mkdtemp(prefix="tako-greetings-test-")
    atexit.register(shutil.rmtree, _home, True)
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import greetings  # noqa: E402
from greetings import Greetings  # noqa: E402


class FitLine(unittest.TestCase):
    def test_strips_a_leading_number_and_bullet(self):
        self.assertEqual(greetings.fit("1. 小心，合并单元格正在暗处潜伏。"), "小心，合并单元格正在暗处潜伏。")
        self.assertEqual(greetings.fit("2、按钮太多就别找了"), "按钮太多就别找了")
        self.assertEqual(greetings.fit("3) 这窗口手感不错"), "这窗口手感不错")
        self.assertEqual(greetings.fit("- 别客气，我手多"), "别客气，我手多")

    def test_strips_surrounding_quotes(self):
        self.assertEqual(greetings.fit("「吸盘已就位，等你发话。」"), "吸盘已就位，等你发话。")
        self.assertEqual(greetings.fit("“黏稳了。这回折腾点什么？”"), "黏稳了。这回折腾点什么？")
        self.assertEqual(greetings.fit("‘想客气又不想太客气？这我拿手。’"), "想客气又不想太客气？这我拿手。")

    def test_too_short_is_dropped(self):
        self.assertEqual(greetings.fit("你好"), "")

    def test_too_long_is_dropped(self):
        self.assertEqual(greetings.fit("字" * 31), "")

    def test_blacklisted_sending_is_dropped(self):
        self.assertEqual(greetings.fit("我帮你发送给别人"), "")

    def test_a_link_is_dropped(self):
        self.assertEqual(greetings.fit("看这个 https://example.com 就懂了"), "")

    def test_the_word_assistant_is_dropped(self):
        self.assertEqual(greetings.fit("助手这就来帮你看看"), "")

    def test_a_trailing_colon_is_dropped(self):
        self.assertEqual(greetings.fit("你想说什么："), "")

    def test_curly_brackets_are_dropped(self):
        self.assertEqual(greetings.fit("带{花括号}的一句闲话"), "")

    def test_a_plain_kept_line_survives(self):
        self.assertEqual(greetings.fit("  难的先甩给我，反正我没有骨头。 "), "难的先甩给我，反正我没有骨头。")


class AskFor(unittest.TestCase):
    def test_short_app_name_is_kept(self):
        self.assertEqual(greetings.ask_for("Excel"), "软件：Excel")

    def test_long_app_name_is_truncated_to_forty(self):
        app = "平" * 50
        self.assertEqual(greetings.ask_for(app), "软件：" + "平" * 40)


class Secret(unittest.TestCase):
    def test_a_plain_secret_matches(self):
        reply = greetings.secret("在吗")
        self.assertIn(reply, greetings.SECRETS[("在吗", "在不在")])

    def test_punctuation_and_space_are_ignored(self):
        reply = greetings.secret("在吗？")
        self.assertIn(reply, greetings.SECRETS[("在吗", "在不在")])

    def test_an_emoji_secret_matches(self):
        reply = greetings.secret("🐙")
        self.assertIn(reply, greetings.SECRETS[("🐙",)])

    def test_an_unrelated_message_is_none(self):
        self.assertIsNone(greetings.secret("帮我把这列数据排一下序"))


class PerAppState(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.mkdtemp(prefix="tako-greetings-state-")
        self.addCleanup(shutil.rmtree, self.folder, True)

    def make(self):
        return Greetings(self.folder)

    def test_next_pops_lines_once_and_then_gives_none(self):
        g = self.make()
        g.take("记事本", "第一句备用，顶到面板上空着。\n第二句接着，够一句是一句。")
        self.assertEqual(g.next("记事本"), "第一句备用，顶到面板上空着。")
        self.assertEqual(g.next("记事本"), "第二句接着，够一句是一句。")
        self.assertIsNone(g.next("记事本"))

    def test_take_keeps_fit_lines_and_drops_the_rest(self):
        g = self.make()
        g.take("记事本", "短行\n" + "正常一句备用，留在本子里。\n" + "正常一句备用，留在本子里。\n" + "我帮你发送给别人")
        self.assertEqual(g._app("记事本")["lines"], ["正常一句备用，留在本子里。"])

    def test_wants_more_is_false_with_an_empty_app(self):
        self.assertFalse(self.make().wants_more(""))

    def test_wants_more_is_false_once_there_are_enough_lines(self):
        g = self.make()
        g.take("记事本", "第一句够一句是一句。\n第二句接着备用，不麻烦模型。\n第三句收尾，留着等开口。")
        self.assertFalse(g.wants_more("记事本"))

    def test_wants_more_is_fresh_after_the_retry_window(self):
        g = self.make()
        g.take("记事本", "只有这一句备用，先顶一阵子。")
        now = time.time()
        self.assertTrue(g.wants_more("记事本", now))
        later = now + greetings.RETRY_AFTER + 1
        self.assertTrue(g.wants_more("记事本", later))
        self.assertFalse(g.wants_more("记事本", later + 10))


class ChatState(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.mkdtemp(prefix="tako-greetings-chat-")
        self.addCleanup(shutil.rmtree, self.folder, True)

    def make(self):
        return Greetings(self.folder)

    def test_chat_lines_are_old_after_the_retry_window(self):
        g = self.make()
        now = time.time()
        self.assertTrue(g.chat_lines_are_old(now))
        self.assertFalse(g.chat_lines_are_old(now + 10))

    def test_take_chat_lines_keeps_old_when_the_answer_is_thin(self):
        g = self.make()
        g.take_chat_lines("只有两句，凑不成一批。\n还是两句，再多也不够。")
        self.assertNotIn("chat_lines", g.state)

    def test_take_chat_lines_stores_a_full_batch(self):
        g = self.make()
        lines = "\n".join([
            "回消息最难的是第一个字。",
            "话到嘴边卡住了？丢给我。",
            "我不插嘴，章鱼也懂分寸。",
        ])
        g.take_chat_lines(lines)
        self.assertEqual(g.state["chat_lines"], [
            "回消息最难的是第一个字。",
            "话到嘴边卡住了？丢给我。",
            "我不插嘴，章鱼也懂分寸。",
        ])
        self.assertEqual(g.state["chat_said"], g.state["chat_lines"])


class Occasion(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.mkdtemp(prefix="tako-greetings-occasion-")
        self.addCleanup(shutil.rmtree, self.folder, True)

    def make(self):
        return Greetings(self.folder)

    def test_an_ordinary_day_has_no_occasion_line(self):
        g = self.make()
        now = time.strptime("2026-03-08 10:00:00", "%Y-%m-%d %H:%M:%S")
        self.assertIsNone(g._occasion(now))

    def test_a_holiday_line_lands_once_a_day(self):
        g = self.make()
        valentine = time.strptime("2026-02-14 10:00:00", "%Y-%m-%d %H:%M:%S")
        self.assertEqual(g._occasion(valentine), greetings.DAYS[(2, 14)])
        self.assertIsNone(g._occasion(valentine))

    def test_the_count_birthday_easteregg_lands_at_the_round_number(self):
        g = self.make()
        now = time.strptime("2026-03-08 10:00:00", "%Y-%m-%d %H:%M:%S")
        for _ in range(99):
            g._occasion(now)
        line = g._occasion(now)
        self.assertEqual(line, "第 100 次黏上了。我没数，是吸盘数的。")


if __name__ == "__main__":
    unittest.main()
