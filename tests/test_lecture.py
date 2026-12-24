"""Pure string branches of lecture: _lecture_text builds the note/transcript summary.

No model, network, desktop or disk worker; only an in-memory dict to one string.
"""
import os
import sys
import tempfile
import unittest
from pathlib import Path

os.environ.setdefault("TAKO_HOME", tempfile.mkdtemp(prefix="tako-lecture-"))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "Sources/brain"))

import lecture  # noqa: E402

Lectures = lecture.Lectures
NL = chr(10)


class LectureText(unittest.TestCase):
    def test_notes_and_heard_become_lines(self):
        out = Lectures._lecture_text({
            "title": "民法总论", "notes": ["第一节重点", "第二节难点"], "heard": ["听到一句", "听到第二句"],
        })
        self.assertIn("《民法总论》", out)
        self.assertIn(NL.join(["笔记：", "- 第一节重点", "- 第二节难点"]), out)
        self.assertIn(NL.join(["转写全文：", "听到一句", "听到第二句"]), out)

    def test_empty_notes_and_heard_use_placeholders(self):
        out = Lectures._lecture_text({"title": "听课", "notes": [], "heard": []})
        self.assertIn(NL.join(["笔记：", "（还没有）"]), out)
        self.assertEqual(out.split("转写全文：", 1)[1], NL)

    def test_notes_with_empty_heard(self):
        out = Lectures._lecture_text({"title": "课", "notes": ["一条笔记"], "heard": []})
        self.assertIn("- 一条笔记", out)
        self.assertEqual(out.split("转写全文：", 1)[1], NL)

    def test_empty_notes_with_heard(self):
        out = Lectures._lecture_text({"title": "课", "notes": [], "heard": ["只有一句转写"]})
        self.assertIn(NL.join(["笔记：", "（还没有）"]), out)
        self.assertIn(NL.join(["转写全文：", "只有一句转写"]), out)

    def test_title_is_passed_through(self):
        out = Lectures._lecture_text({"title": "《》& 特殊: 字符", "notes": [], "heard": []})
        self.assertIn("《《》& 特殊: 字符》", out)

    def test_input_dict_is_not_mutated(self):
        lecture = {"title": "T", "notes": ["n1"], "heard": ["h1"]}
        Lectures._lecture_text(lecture)
        self.assertEqual(lecture, {"title": "T", "notes": ["n1"], "heard": ["h1"]})


if __name__ == "__main__":
    unittest.main()
