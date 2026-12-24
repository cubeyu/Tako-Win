"""Battery question state helpers (`judge.py`): how recent messages are packed into the
judge state, and how a judge's answers turn into a short Chinese note for the draft prompt.

Run: python3 tests/test_judge.py. These are pure helpers over dicts and strings; no model,
no window, no network, and no disk file is touched.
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
    _home = tempfile.mkdtemp(prefix="tako-judge-test-")
    atexit.register(shutil.rmtree, _home, True)
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import judge  # noqa: E402


class StateBuilding(unittest.TestCase):
    """`build_state`: keep only her/me rows, carry name/reply_to, truncate to the latest keep."""

    def test_empty_messages_leave_an_empty_chat(self):
        state = judge.build_state([], "恋人")
        self.assertEqual(state["chat"]["relationship"], "恋人")
        self.assertEqual(state["chat"]["messages"], [])
        self.assertNotIn("latest_from", state["chat"])
        self.assertNotIn("is_group", state["chat"])
        self.assertNotIn("reply_to", state["chat"])

    def test_none_messages_are_treated_as_empty(self):
        state = judge.build_state(None, "x")
        self.assertEqual(state["chat"]["messages"], [])

    def test_non_dict_rows_are_skipped(self):
        state = judge.build_state([42, "x", None, {"from": "me", "text": "ok"}], "r")
        self.assertEqual([row["text"] for row in state["chat"]["messages"]], ["ok"])

    def test_is_me_falls_back_when_from_is_missing(self):
        state = judge.build_state(
            [{"is_me": True, "text": "我发的"}, {"is_me": False, "text": "她发的"}], ""
        )
        self.assertEqual([row["from"] for row in state["chat"]["messages"]], ["me", "her"])

    def test_missing_text_becomes_empty_string(self):
        state = judge.build_state([{"from": "her", "text": None}], "r")
        self.assertEqual(state["chat"]["messages"][0]["text"], "")

    def test_name_is_kept_only_when_non_empty(self):
        with_name = judge.build_state(
            [{"from": "her", "text": "a", "name": "她"}], "r"
        )
        self.assertEqual(with_name["chat"]["messages"][0]["name"], "她")
        no_name = judge.build_state(
            [{"from": "her", "text": "a", "name": ""}], "r"
        )
        self.assertNotIn("name", no_name["chat"]["messages"][0])

    def test_reply_to_is_kept_only_when_non_empty(self):
        with_reply = judge.build_state(
            [{"from": "me", "text": "b", "reply_to": "old"}], "r"
        )
        self.assertEqual(with_reply["chat"]["messages"][0]["reply_to"], "old")
        no_reply = judge.build_state(
            [{"from": "me", "text": "b", "reply_to": ""}], "r"
        )
        self.assertNotIn("reply_to", no_reply["chat"]["messages"][0])

    def test_only_the_latest_keep_rows_survive(self):
        msgs = [{"from": "her", "text": f"m{i}"} for i in range(12)]
        state = judge.build_state(msgs, "r", keep=5)
        self.assertEqual(len(state["chat"]["messages"]), 5)
        self.assertEqual(state["chat"]["messages"][0]["text"], "m7")
        self.assertEqual(state["chat"]["latest_from"], "her")

    def test_is_group_is_true_when_any_row_carries_a_name(self):
        plain = judge.build_state(
            [{"from": "her", "text": "a"}, {"from": "me", "text": "b"}], "r"
        )
        self.assertFalse(plain["chat"]["is_group"])
        grouped = judge.build_state(
            [{"from": "her", "text": "a", "name": "她"}, {"from": "me", "text": "b"}], "r"
        )
        self.assertTrue(grouped["chat"]["is_group"])

    def test_reply_to_takes_the_latest_row_that_carries_one(self):
        msgs = [
            {"from": "her", "text": "a", "reply_to": "r1"},
            {"from": "me", "text": "b"},
            {"from": "her", "text": "c", "reply_to": "r2"},
        ]
        state = judge.build_state(msgs, "r")
        self.assertEqual(state["chat"]["reply_to"], "r2")

    def test_blank_relationship_becomes_empty_string(self):
        state = judge.build_state([{"from": "me", "text": "x"}], "")
        self.assertEqual(state["chat"]["relationship"], "")


class NoulLines(unittest.TestCase):
    """`_noul_line`: each yes/no question has its own true/false wording, threshold 0.5."""

    def test_literal_question_splits_on_half(self):
        self.assertEqual(
            judge._noul_line("literal_question", 0.4),
            "对方这句可能有潜台词，别只按字面回",
        )
        self.assertEqual(
            judge._noul_line("literal_question", 0.5),
            "对方这句是字面意思，没有明显潜台词",
        )

    def test_should_reply_now_splits_on_half(self):
        self.assertEqual(
            judge._noul_line("should_reply_now", 0.4),
            "手里暂时没有能直接回应的事实",
        )
        self.assertEqual(
            judge._noul_line("should_reply_now", 0.5),
            "手里有可以直接回应的事实",
        )

    def test_tension_resolved_splits_on_half(self):
        self.assertEqual(
            judge._noul_line("tension_resolved", 0.4), "紧张还没化解"
        )
        self.assertEqual(
            judge._noul_line("tension_resolved", 0.5), "这轮的紧张已经化解"
        )


class GuidanceText(unittest.TestCase):
    """`guidance_text`: one Chinese line per answered question, capped at five."""

    def test_empty_and_none_answers_yield_an_empty_string(self):
        self.assertEqual(judge.guidance_text({}), "")
        self.assertEqual(judge.guidance_text(None), "")

    def test_answered_questions_keep_the_battery_order(self):
        answers = {
            "literal_question": {"noul": 1.0},
            "true_intent": {"choice": "agree"},
            "danger_level": {"score": 4.0},
            "should_reply_now": {"noul": 0.0},
            "best_action": {"choice": "explain"},
        }
        lines = judge.guidance_text(answers).splitlines()
        self.assertEqual(
            lines,
            [
                "对方这句是字面意思，没有明显潜台词",
                "对方真实意图：同意",
                "紧张程度：4/9（对方在抱怨或试探，需要认真接住；回应怠慢就容易往坏处走。）",
                "手里暂时没有能直接回应的事实",
                "更该做的动作：解释自己这边",
            ],
        )

    def test_unknown_choice_label_produces_no_line(self):
        self.assertEqual(
            judge.guidance_text({"true_intent": {"choice": "nope"}}), ""
        )

    def test_score_bins_carry_their_scene(self):
        self.assertIn(
            "紧张程度：0/9（寒暄或普通问话，对方没有任何情绪，气氛轻松平常。）",
            judge.guidance_text({"danger_level": {"score": 0.0}}),
        )
        self.assertIn(
            "紧张程度：9/9（已经在争执或冷战，再回一句都可能把话说死，难以挽回。）",
            judge.guidance_text({"danger_level": {"score": 9.0}}),
        )

    def test_score_rounds_to_the_nearest_bin(self):
        # 8.6 rounds up to bin 9.
        self.assertIn(
            "紧张程度：9/9", judge.guidance_text({"danger_level": {"score": 8.6}})
        )

    def test_out_of_range_score_is_dropped(self):
        self.assertEqual(judge.guidance_text({"danger_level": {"score": 12}}), "")

    def test_bool_values_are_not_treated_as_numbers(self):
        self.assertEqual(
            judge.guidance_text({"danger_level": {"score": True}}), ""
        )
        self.assertEqual(
            judge.guidance_text({"literal_question": {"noul": False}}), ""
        )

    def test_unanswered_questions_do_not_get_a_placeholder(self):
        answers = {"literal_question": {"noul": 1.0}}
        self.assertEqual(
            judge.guidance_text(answers),
            "对方这句是字面意思，没有明显潜台词",
        )

    def test_output_is_capped_at_five_lines(self):
        answers = {
            "literal_question": {"noul": 1.0},
            "true_intent": {"choice": "agree"},
            "danger_level": {"score": 4.0},
            "should_reply_now": {"noul": 0.0},
            "best_action": {"choice": "explain"},
            "she_needs": {"choice": "care"},
            "tension_resolved": {"noul": 0.0},
        }
        self.assertEqual(len(judge.guidance_text(answers).splitlines()), 5)


class RankQuestion(unittest.TestCase):
    """`build_rank_question`: candidate replies keyed reply_a/reply_b/reply_c."""

    def test_none_candidates_leave_empty_criteria(self):
        question = judge.build_rank_question(None)
        self.assertEqual(question["id"], "best_reply")
        self.assertEqual(question["type"], "choice")
        self.assertEqual(question["criteria"], {})
        self.assertIn("Background material", question["instructions"])

    def test_blank_candidates_are_filtered_but_values_keep_their_spacing(self):
        # Existing behavior: str() is applied before the strip filter, and a kept value
        # is not trimmed. This pins the current output so a later cleanup cannot silently
        # change the wire shape.
        question = judge.build_rank_question(["  甲 ", "乙", None, "  ", "丙"])
        self.assertEqual(
            question["criteria"],
            {"reply_a": "  甲 ", "reply_b": "乙", "reply_c": "None"},
        )

    def test_at_most_three_candidates_are_keyed(self):
        question = judge.build_rank_question(["甲", "乙", "丙", "丁"])
        self.assertEqual(list(question["criteria"].keys()), ["reply_a", "reply_b", "reply_c"])
        self.assertEqual(question["criteria"]["reply_c"], "丙")


class Payloads(unittest.TestCase):
    """`question_payload` / `rank_payload`: serialize a battery or ranking question."""

    def test_noul_carries_a_false_true_pair(self):
        question = next(q for q in judge.JUDGE_QUESTIONS if q["type"] == "noul")
        payload = judge.question_payload(question)
        self.assertEqual(payload["id"], question["id"])
        self.assertEqual(payload["type"], "noul")
        self.assertEqual(
            payload["criteria"],
            {"false": "话里有潜台词，需要揣摩", "true": "字面意思，没有潜台词"},
        )

    def test_choice_criteria_map_every_option_to_a_label(self):
        question = next(q for q in judge.JUDGE_QUESTIONS if q["type"] == "choice")
        payload = judge.question_payload(question)
        self.assertEqual(len(payload["criteria"]), len(question["options"]))
        self.assertTrue(all(label for label in payload["criteria"].values()))

    def test_score_criteria_is_the_ten_scenes_low_to_high(self):
        question = next(q for q in judge.JUDGE_QUESTIONS if q["type"] == "score")
        payload = judge.question_payload(question)
        self.assertEqual(len(payload["criteria"]), 10)
        self.assertEqual(payload["criteria"][0], question["levels"][0]["scene"])
        self.assertEqual(payload["criteria"][9], question["levels"][9]["scene"])

    def test_rank_payload_criteria_is_a_shallow_copy(self):
        source = judge.build_rank_question(["甲", "乙", "丙"])
        rank = judge.rank_payload(source)
        rank["criteria"]["reply_a"] = "改过"
        self.assertEqual(source["criteria"]["reply_a"], "甲")


if __name__ == "__main__":
    unittest.main()
