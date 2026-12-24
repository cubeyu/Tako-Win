"""`records.py` 的纯函数分支：引用归一与记忆承诺判定。

Run: python3 tests/test_records.py. A made-up home keeps the file apart from anything real.
These are plain functions over dicts and paths; no file is written, no model, no window, no network.
"""
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-records-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import records  # noqa: E402
from outputs import RECORDS  # noqa: E402


class CitationNormalization(unittest.TestCase):
    """`current_citation` resolves an old record path to the current output folder."""

    def test_non_string_is_returned_as_is(self):
        self.assertIsNone(records.current_citation(None))
        self.assertEqual(records.current_citation({"a": 1}), {"a": 1})
        self.assertEqual(records.current_citation(7), 7)

    def test_known_entry_prefixes_resolve_to_the_current_folder(self):
        folder = records.folder()
        for prefix in ("entry", "owner", "job", "entrusted"):
            source = f"/old/box/{RECORDS}/2026-12-24.md#{prefix}-123"
            self.assertEqual(records.current_citation(source), f"{folder}/2026-12-24.md#{prefix}-123")

    def test_unknown_position_prefix_is_kept(self):
        source = f"/old/box/{RECORDS}/2026-12-24.md#other-1"
        self.assertEqual(records.current_citation(source), source)

    def test_a_record_in_another_folder_is_kept(self):
        source = "/old/box/notes/2026-12-24.md#entry-1"
        self.assertEqual(records.current_citation(source), source)

    def test_an_illegal_day_name_is_kept(self):
        source = f"/old/box/{RECORDS}/2026-12-2.md#entry-1"
        self.assertEqual(records.current_citation(source), source)

    def test_a_path_without_a_hash_is_kept(self):
        source = f"/old/box/{RECORDS}/2026-12-24.md"
        self.assertEqual(records.current_citation(source), source)

    def test_an_empty_position_is_kept(self):
        source = f"/old/box/{RECORDS}/2026-12-24.md#"
        self.assertEqual(records.current_citation(source), source)


class MemoryEntrustRole(unittest.TestCase):
    """`memory_entrust` tells a promise apart as the local memory role."""

    def test_explicit_memory_role_is_memory(self):
        self.assertTrue(records.memory_entrust({"r": "entrusted_memory"}))

    def test_a_missing_endpoint_is_memory(self):
        self.assertTrue(records.memory_entrust({"entrust_endpoint": None}))

    def test_a_memory_endpoint_is_memory(self):
        self.assertTrue(records.memory_entrust({"entrust_endpoint": "https://h/api/memory"}))

    def test_a_memory_endpoint_with_fragment_is_memory(self):
        self.assertTrue(records.memory_entrust({"entrust_endpoint": "https://h/api/memory#x"}))

    def test_a_non_memory_endpoint_is_not_memory(self):
        self.assertFalse(records.memory_entrust({"entrust_endpoint": "https://h/api/notes"}))

    def test_an_empty_item_is_not_memory(self):
        self.assertFalse(records.memory_entrust({}))

    def test_a_legacy_entrust_is_not_memory(self):
        self.assertFalse(records.memory_entrust({"r": "entrusted"}))


if __name__ == "__main__":
    unittest.main()
