"""The proactivity ladder's comparison rules (`ladder.py`): who a reminder or meeting names, when the next line goes out.

Run: python3 tests/test_ladder.py. A made-up home keeps the file apart from anything real.
These are plain functions over strings and lists; no model, no window, no door.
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
    _home = tempfile.mkdtemp(prefix="tako-ladder-test-")
    atexit.register(shutil.rmtree, _home, True)
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import ladder  # noqa: E402


class NamesIn(unittest.TestCase):
    def test_longest_name_wins_when_one_sits_inside_another(self):
        self.assertEqual(ladder.names_in("下午找小林妈妈吃饭", ["小林", "小林妈妈"]), ["小林妈妈"])

    def test_a_name_not_in_the_text_is_not_kept(self):
        self.assertEqual(ladder.names_in("小林在开会", ["小林", "小林妈妈"]), ["小林"])

    def test_single_characters_are_a_gate(self):
        self.assertEqual(ladder.names_in("A 去找 B", ["A"]), [])

    def test_whitespace_between_chars_does_not_break_a_match(self):
        self.assertEqual(ladder.names_in("林 小 明 来 了", ["林小明"]), ["林小明"])

    def test_no_hit_returns_empty(self):
        self.assertEqual(ladder.names_in("下午去超市买牛奶", ["小林", "王芳"]), [])


class NextMeetingMoment(unittest.TestCase):
    def test_no_events_is_none(self):
        self.assertIsNone(ladder.next_meeting_moment([], time.time()))

    def test_only_past_events_is_none(self):
        now = time.time()
        past = [{"id": "p", "start": now - 3600}]
        self.assertIsNone(ladder.next_meeting_moment(past, now))

    def test_the_next_lead_time_is_returned(self):
        now = time.time()
        events = [{"id": "later", "start": now + 3600}, {"id": "soon", "start": now + 900}]
        moment = ladder.next_meeting_moment(events, now)
        self.assertIsNotNone(moment)
        self.assertAlmostEqual(moment, now + 900 - ladder.MEETING_LEAD, delta=1)


class MeetingLine(unittest.TestCase):
    def held(self):
        return [{"place": {"chat": "小林"}, "text": "把方案发给他"}]

    def test_within_the_lead_window_it_names_the_held_person(self):
        now = time.time()
        events = [{"id": "m1", "start": now + 300, "title": "和小林对齐", "attendees": ["小林"]}]
        found = ladder.meeting_line(events, self.held(), now, set())
        self.assertIsNotNone(found)
        key, item, line = found
        self.assertEqual(item, self.held()[0])
        self.assertEqual(line, "等下要见小林。把方案发给他")

    def test_outside_the_window_or_a_stranger_is_none(self):
        now = time.time()
        events = [{"id": "m2", "start": now + 3600, "title": "周会", "attendees": ["别人"]}]
        self.assertIsNone(ladder.meeting_line(events, self.held(), now, set()))

    def test_a_line_already_said_is_not_said_again(self):
        now = time.time()
        events = [{"id": "m1", "start": now + 300, "title": "和小林对齐", "attendees": ["小林"]}]
        key = ladder.opaque(f"m1|{events[0]['start']}")
        self.assertIsNone(ladder.meeting_line(events, self.held(), now, {key}))


class ReminderItems(unittest.TestCase):
    def test_a_reminder_naming_a_person_is_kept(self):
        reminders = [{"id": "r1", "title": "下午提醒小林交方案", "notes": "", "completed": False}]
        items = ladder.reminder_items(reminders, ["小林"], set(), [])
        self.assertEqual(list(items), ["r:" + ladder.opaque("r1")])
        kept = items["r:" + ladder.opaque("r1")]
        self.assertEqual(kept["place"]["chat"], "小林")
        self.assertEqual(kept["text"], "提醒事项里写着：下午提醒小林交方案")

    def test_completed_reminders_are_dropped(self):
        reminders = [{"id": "r1", "title": "提醒小林交方案", "completed": True}]
        self.assertEqual(ladder.reminder_items(reminders, ["小林"], set(), []), {})

    def test_a_dismissed_reminder_is_dropped(self):
        reminders = [{"id": "r1", "title": "提醒小林交方案", "completed": False}]
        dismissed = {ladder.opaque("r1")}
        self.assertEqual(ladder.reminder_items(reminders, ["小林"], dismissed, []), {})

    def test_something_already_held_is_not_said_twice(self):
        reminders = [{"id": "r1", "title": "提醒小林交方案", "completed": False}]
        held = [{"place": {"chat": "小林"}, "text": "提醒小林交方案"}]
        self.assertEqual(ladder.reminder_items(reminders, ["小林"], set(), held), {})


class Normalization(unittest.TestCase):
    def test_norm_strips_all_whitespace_and_lowers(self):
        nl, tab = chr(10), chr(9)
        self.assertEqual(ladder._norm("小林 妈妈"), "小林妈妈")
        self.assertEqual(ladder._norm("  A B  "), "ab")
        self.assertEqual(ladder._norm("林" + nl + "小" + tab + "明"), "林小明")

    def test_norm_handles_none_empty_and_non_string(self):
        self.assertEqual(ladder._norm(None), "")
        self.assertEqual(ladder._norm(""), "")
        self.assertEqual(ladder._norm(123), "123")
        self.assertEqual(ladder._norm("ABC"), "abc")

    def test_day_is_local_ymd(self):
        now = time.time()
        self.assertEqual(ladder._day(now), time.strftime("%Y-%m-%d", time.localtime(now)))

    def test_opaque_is_stable_hex_slice(self):
        one = ladder.opaque("m1|123")
        again = ladder.opaque("m1|123")
        other = ladder.opaque("m2|123")
        self.assertEqual(one, again)
        self.assertNotEqual(one, other)
        self.assertEqual(len(one), 16)
        self.assertTrue(all(c in "0123456789abcdef" for c in one))
        self.assertNotEqual(ladder.opaque(None), "")


if __name__ == "__main__":
    unittest.main()
