"""Pure data branches of ontology_journal: journal_fields field filtering.

No model, network, desktop or disk door file; only dict/list transforms.
"""
import os
import sys
import tempfile
import unittest
from pathlib import Path

os.environ.setdefault("TAKO_HOME", tempfile.mkdtemp(prefix="tako-journal-"))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "Sources/brain"))

import ontology_journal  # noqa: E402

RESERVED = {"id", "kind", "at", "source_updated_at", "evidence", "disagreements", "certainty"}


class JournalFields(unittest.TestCase):
    def test_reserved_and_sources_are_dropped(self):
        out = ontology_journal.journal_fields({
            "id": "x", "kind": "project", "at": 1, "evidence": [],
            "disagreements": 0, "certainty": 0.5, "source_updated_at": 2,
            "sources": ["s:1"], "name": "甲",
        })
        self.assertEqual(out, {"name": "甲"})

    def test_other_fields_are_kept(self):
        out = ontology_journal.journal_fields({"name": "甲", "note": "n", "home": "办公楼"})
        self.assertEqual(out, {"name": "甲", "note": "n", "home": ["办公楼"]})

    def test_reserved_set_is_dropped(self):
        out = ontology_journal.journal_fields({k: 1 for k in RESERVED} | {"sources": ["x"], "name": "戊"})
        self.assertEqual(out, {"name": "戊"})

    def test_home_nonempty_string_becomes_list(self):
        out = ontology_journal.journal_fields({"home": "  办公楼  ", "name": "乙"})
        self.assertEqual(out, {"home": ["办公楼"], "name": "乙"})

    def test_home_blank_string_becomes_empty_empty_list(self):
        out = ontology_journal.journal_fields({"home": "   "})
        self.assertEqual(out, {"home": []})

    def test_home_absent_is_not_added(self):
        out = ontology_journal.journal_fields({"name": "丙"})
        self.assertEqual(out, {"name": "丙"})

    def test_home_non_string_passes_through(self):
        out = ontology_journal.journal_fields({"home": ["a", "b"]})
        self.assertEqual(out, {"home": ["a", "b"]})

    def test_original_dict_is_not_mutated(self):
        src = {"home": "  家  ", "name": "丁", "id": "z"}
        before = dict(src)
        ontology_journal.journal_fields(src)
        self.assertEqual(src, before)


if __name__ == "__main__":
    unittest.main()
