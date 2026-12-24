"""`judge_api.py` 的纯函数分支：退避时限、候选计数、JSON 解析与题面折叠。

Run: python3 tests/test_judge_api.py. A made-up home keeps the file apart from anything real.
These are plain functions over dicts and strings; no model, no window, no network, no secret file.
"""
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-judge-api-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import judge_api  # noqa: E402


class RetryAfter(unittest.TestCase):
    """`_retry_after`: honour the header, otherwise back off exponentially."""

    def test_positive_header_is_parsed(self):
        self.assertEqual(judge_api._retry_after({"Retry-After": "1.5"}, 3), 1.5)

    def test_zero_header_is_zero(self):
        self.assertEqual(judge_api._retry_after({"retry-after": "0"}, 3), 0.0)

    def test_negative_header_clamps_to_zero(self):
        self.assertEqual(judge_api._retry_after({"Retry-After": "-4"}, 3), 0.0)

    def test_garbage_header_falls_back_to_backoff(self):
        self.assertEqual(judge_api._retry_after({"Retry-After": "abc"}, 3), 2 ** 3)

    def test_no_header_uses_exponential_backoff(self):
        self.assertEqual(judge_api._retry_after({}, 0), 1)
        self.assertEqual(judge_api._retry_after({}, 2), 4)


class CandidateCount(unittest.TestCase):
    """`_candidate_count`: noul carries a false/true pair; others count their criteria."""

    def test_noul_counts_two(self):
        self.assertEqual(judge_api._candidate_count([{"type": "noul"}]), 2)

    def test_choice_counts_dict_criteria(self):
        questions = [{"type": "choice", "criteria": {"a": 1, "b": 2, "c": 3}}]
        self.assertEqual(judge_api._candidate_count(questions), 3)

    def test_score_counts_list_criteria(self):
        questions = [{"type": "score", "criteria": [1, 2, 3, 4]}]
        self.assertEqual(judge_api._candidate_count(questions), 4)

    def test_empty_is_zero(self):
        self.assertEqual(judge_api._candidate_count([]), 0)

    def test_mixed_questions_sum(self):
        questions = [{"type": "noul"}, {"type": "choice", "criteria": {"a": 1, "b": 2}}]
        self.assertEqual(judge_api._candidate_count(questions), 4)


class LoadJson(unittest.TestCase):
    """`_load_json`: parse the body, return None on anything that is not JSON."""

    def test_object_parses(self):
        self.assertEqual(judge_api._load_json('{"a": 1}'), {"a": 1})

    def test_array_parses(self):
        self.assertEqual(judge_api._load_json("[1, 2]"), [1, 2])

    def test_number_parses(self):
        self.assertEqual(judge_api._load_json("42"), 42)

    def test_bad_text_is_none(self):
        self.assertIsNone(judge_api._load_json("not json"))

    def test_none_is_none(self):
        self.assertIsNone(judge_api._load_json(None))


class QuestionsObject(unittest.TestCase):
    """`_questions_object`: fold a list into an id-keyed object, id stays out of the body."""

    def test_id_is_lifted_to_the_key(self):
        out = judge_api._questions_object([{"id": "q1", "type": "noul", "x": 1}])
        self.assertEqual(out, {"q1": {"type": "noul", "x": 1}})

    def test_missing_id_is_numbered(self):
        out = judge_api._questions_object([{"type": "noul", "x": 2}])
        self.assertEqual(out, {"q1": {"type": "noul", "x": 2}})

    def test_non_dict_rows_are_skipped(self):
        out = judge_api._questions_object([{"id": "a", "v": 1}, "str", 3, None])
        self.assertEqual(out, {"a": {"v": 1}})

    def test_none_input_is_empty(self):
        self.assertEqual(judge_api._questions_object(None), {})

    def test_numbering_is_per_position(self):
        out = judge_api._questions_object([{"id": "q", "t": 1}, {"t": 2}])
        self.assertEqual(out, {"q": {"t": 1}, "q2": {"t": 2}})


if __name__ == "__main__":
    unittest.main()
