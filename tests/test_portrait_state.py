"""Pure portrait state / history transformations not covered by test_portrait.py.

Run: python3 -B tests/test_portrait_state.py

Expected values come from the real function output captured against the migrated
implementation in Sources/brain/portrait.py. The module imports only the Python
standard library; these tests touch no disk, network, model or window.
"""
import pathlib
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "Sources/brain"))

import portrait  # noqa: E402


def style_evidence(value):
    return {key: value for key in portrait.STYLE_LABELS}


class MoodHistoryTests(unittest.TestCase):
    """historical_mood: recency-weighted emotion tally over past rows."""

    def test_no_signals_returns_none(self):
        self.assertIsNone(portrait.historical_mood([], {}))

    def test_rows_with_empty_emotion_are_skipped(self):
        rows = [("a", {"emotion": []}, 1, 0), ("b", {}, 2, 1)]
        self.assertIsNone(portrait.historical_mood(rows, {}))

    def test_single_row_labels_dominant_and_keeps_count(self):
        rows = [("a", {"emotion": [{"label": "愉快", "probability": .8}]}, 1, 0)]
        result = portrait.historical_mood(rows, {"愉快": "(＾▽＾)"})
        self.assertEqual(result, {"label": "愉快", "rawLabel": "愉快",
                                   "kaomoji": "(＾▽＾)", "sampleCount": 1,
                                   "scope": "analyzed-history"})

    def test_recency_weighting_picks_the_dominant_emotion(self):
        rows = [("a", {"emotion": [{"label": "愉快", "probability": .8}]}, 1, 0),
                ("b", {"emotion": [{"label": "愉快", "probability": .6},
                                   {"label": "平静", "probability": .4}]}, 2, 1)]
        result = portrait.historical_mood(rows, {})
        self.assertEqual(result["rawLabel"], "愉快")
        self.assertEqual(result["sampleCount"], 2)
        self.assertEqual(result["scope"], "analyzed-history")

    def test_raw_label_falls_back_to_label_and_kaomoji_looks_up_dominant(self):
        rows = [("a", {"emotion": [{"label": "平静", "rawLabel": "neutral",
                                    "probability": .9}]}, 1, 0)]
        result = portrait.historical_mood(rows, {"neutral": "(￣▽￣)"})
        self.assertEqual(result["rawLabel"], "neutral")
        self.assertEqual(result["label"], "平静")
        self.assertEqual(result["kaomoji"], "(￣▽￣)")


class StyleTraitsTests(unittest.TestCase):
    """style_traits: average the six style axes over rows that carry evidence."""

    def test_empty_rows_return_empty_list(self):
        self.assertEqual(portrait.style_traits([]), [])

    def test_rows_without_evidence_are_skipped_in_sample_count(self):
        rows = [("a", {"styleEvidence": style_evidence(.8)}, 1, 0),
                ("b", {"styleEvidence": style_evidence(.2)}, 2, 1),
                ("c", {"other": 1}, 3, 2),
                ("d", {"styleEvidence": None}, 4, 3)]
        traits = portrait.style_traits(rows)
        self.assertEqual(len(traits), 6)
        self.assertEqual([item["sampleCount"] for item in traits], [2] * 6)
        self.assertEqual([item["label"] for item in traits],
                         list(portrait.STYLE_LABELS.values()))

    def test_axis_average_rounds_to_nearest_integer(self):
        rows = [("a", {"styleEvidence": style_evidence(v)}, 1, 0)
                for v in (.9, .3, .3)]
        trait = portrait.style_traits(rows)[0]
        self.assertEqual(trait["val"], 50)
        self.assertEqual(trait["sampleCount"], 3)


class SummarySignalsTests(unittest.TestCase):
    """summary_from_signals: accumulate broad intents, then hand off to aggregate."""

    def test_empty_rows_return_none(self):
        self.assertIsNone(portrait.summary_from_signals([], None, []))

    def test_broad_intents_are_summed_before_sentence_build(self):
        rows = [("a", {"intentBroad": [{"label": "核对", "probability": .7}]}, 1, 0),
                ("b", {"intentBroad": [{"label": "核对", "probability": .3},
                                       {"label": "帮忙", "probability": .5}]}, 2, 1)]
        summary = portrait.summary_from_signals(rows, {"label": "愉快"},
                                                [{"word": "安排", "count": 2}])
        self.assertIn("已分析2条", summary)
        self.assertIn("常见交流意图为核对", summary)
        self.assertIn("情绪信号以愉快为主", summary)


class TailCoverageTests(unittest.TestCase):
    """covers_tail_emotions: the stored mood must already know every tail emotion."""

    def test_empty_tails_are_covered(self):
        self.assertTrue(portrait.covers_tail_emotions(portrait.empty_state(), []))

    def test_state_covering_tail_labels_passes(self):
        state = portrait.empty_state()
        state["moodCount"] = 1
        state["mood"] = {"happy": {"label": "愉快"}}
        tail = [[{"label": "愉快", "rawLabel": "happy", "probability": .8}]]
        self.assertTrue(portrait.covers_tail_emotions(state, tail))

    def test_unknown_tail_label_fails(self):
        state = portrait.empty_state()
        state["moodCount"] = 1
        state["mood"] = {"happy": {"label": "愉快"}}
        tail = [[{"label": "难过", "rawLabel": "sad", "probability": .8}]]
        self.assertFalse(portrait.covers_tail_emotions(state, tail))

    def test_insufficient_mood_count_fails(self):
        state = portrait.empty_state()
        state["moodCount"] = 0
        state["mood"] = {"happy": {}}
        tail = [[{"label": "愉快", "rawLabel": "happy", "probability": .8}]]
        self.assertFalse(portrait.covers_tail_emotions(state, tail))


class StateAdditionTests(unittest.TestCase):
    """add_result: append one result to the persisted portrait statistics state."""

    def result(self, **extra):
        result = {"emotion": [{"label": "愉快", "probability": .8}],
                  "intent": [{"label": "核对", "probability": .6}],
                  "intentBroad": [{"label": "核对", "probability": .6}],
                  "styleEvidence": style_evidence(.8)}
        result.update(extra)
        return result

    def test_uncovered_tail_raises_value_error(self):
        state = portrait.empty_state()
        tails = [({"emotion": [{"label": "难过", "rawLabel": "sad"}]}, .5)]
        with self.assertRaises(ValueError):
            portrait.add_result(state, self.result(), .5, "other", (1, 0), {},
                                tails=tails)

    def test_owner_side_only_counts_the_message(self):
        state = portrait.empty_state()
        portrait.add_result(state, self.result(), .5, "me", (1, 0), {"安排": 1})
        self.assertEqual(state["count"], 1)
        self.assertEqual(state["targetCount"], 0)
        self.assertEqual(state["scoreCount"], 0)
        self.assertIsNone(state["latest"])
        self.assertEqual(state["words"], {})
        self.assertEqual(state["styleCount"], 0)
        self.assertEqual(state["supported"], 0)

    def test_other_side_accumulates_emotion_intent_words_and_broad(self):
        state = portrait.empty_state()
        portrait.add_result(state, self.result(), .9, "other", (2, 1), {"会议": 2})
        self.assertEqual(state["count"], 1)
        self.assertEqual(state["targetCount"], 1)
        self.assertEqual(state["emotion"], {"愉快": .8})
        self.assertEqual(state["intent"], {"核对": .6})
        self.assertEqual(state["words"], {"会议": 2})
        self.assertEqual(state["broad"], {"核对": .6})
        self.assertEqual(state["styleCount"], 1)
        self.assertEqual(state["latest"], [2, 1])

    def test_score_is_weighted_against_prior_count(self):
        state = portrait.empty_state()
        portrait.add_result(state, self.result(), .9, "other", (1, 0), {})
        self.assertEqual(state["scoreSum"], .9)
        self.assertEqual(state["scoreWeighted"], 0.0)
        self.assertEqual(state["scoreCount"], 1)

    def test_latest_position_does_not_move_backwards(self):
        state = portrait.empty_state()
        portrait.add_result(state, self.result(), .5, "other", (1, 0), {})
        portrait.add_result(state, self.result(), .5, "other", (0, 0), {})
        self.assertEqual(state["latest"], [1, 0])

    def test_supported_axis_counts_evidence(self):
        good = {axis: {"E": .8, "I": .1, "insufficient": .05} if axis == "EI" else
                {"S": .7, "N": .2, "insufficient": .05} if axis == "SN" else
                {"T": .2, "F": .7, "insufficient": .05} if axis == "TF" else
                {"J": .7, "P": .2, "insufficient": .05}
                for axis in portrait.AXES}
        state = portrait.empty_state()
        portrait.add_result(state, {"personalityEvidence": good}, .5, "other", (1, 0), {})
        self.assertEqual(state["supported"], 1)
        self.assertEqual(state["axes"]["EI"], [.8, .1, 1, 0])

    def test_insufficient_axis_counts_against_the_unsupported_bucket(self):
        bad = {axis: dict(zip((l, r, "insufficient"), (.1, .1, .8)))
               for axis, (l, r) in portrait.AXES.items()}
        state = portrait.empty_state()
        portrait.add_result(state, {"personalityEvidence": bad}, .5, "other", (2, 1), {})
        self.assertEqual(state["supported"], 0)
        self.assertEqual(state["axes"]["EI"], [0.0, 0.0, 0, 1])

    def test_missing_personality_evidence_falls_into_insufficient(self):
        state = portrait.empty_state()
        portrait.add_result(state, {"personalityEvidence": None}, .5, "other", (1, 0), {})
        self.assertEqual(state["supported"], 0)
        self.assertEqual(state["axes"]["EI"], [0.0, 0.0, 0, 1])


class ScopeTests(unittest.TestCase):
    def test_scope_pairs_source_with_revision(self):
        self.assertEqual(portrait.api_portrait_scope("owner-1"), "owner-1:portrait-v2")


class ProgressAffinityTests(unittest.TestCase):
    """affinity_from_progress: recency aggregate over the persisted score state."""

    def test_two_scores_use_weighted_progress(self):
        result = portrait.affinity_from_progress(
            {"scoreCount": 2, "scoreSum": 1.0, "scoreWeighted": 1.0})
        self.assertEqual(result, 83)


if __name__ == "__main__":
    unittest.main()
