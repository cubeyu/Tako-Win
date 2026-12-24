"""Pure data branches of ontology: prompt_item, OntologyView decode/find/resolve.

No model, network, desktop or disk door file; only dict/list transforms and the
vendor engine's pure label/redirect helpers.
"""
import os
import sys
import tempfile
import unittest
from pathlib import Path

os.environ.setdefault("TAKO_HOME", tempfile.mkdtemp(prefix="tako-ontology-"))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "Sources/brain"))

import ontology  # noqa: E402


def _item(**over):
    row = {"id": "project:1", "kind": "project", "at": 1,
           "source_updated_at": 2, "sources": ["x:1"]}
    row.update(over)
    return row


class PromptItem(unittest.TestCase):
    def test_evidence_becomes_sources_and_provenance_is_dropped(self):
        out = ontology.prompt_item({
            "id": "a", "name": "甲",
            "evidence": [{"ref": "e:1"}, {"ref": "e:1"}],
            "provenance": {"tool": "x"},
        })
        self.assertEqual(out["sources"], ["e:1"])
        self.assertNotIn("evidence", out)
        self.assertNotIn("provenance", out)

    def test_no_evidence_keeps_no_sources_key(self):
        out = ontology.prompt_item({"id": "a", "name": "甲"})
        self.assertNotIn("sources", out)

    def test_citation_wraps_every_ref_and_order_is_preserved(self):
        out = ontology.prompt_item(
            {"id": "a", "evidence": [{"ref": "e:2"}, {"ref": "e:1"}, {"ref": "e:2"}]},
            citation=lambda ref: f"[{ref}]")
        self.assertEqual(out["sources"], ["[e:2]", "[e:1]"])

    def test_disagreement_merges_sources_evidence_and_source(self):
        item = {
            "id": "p:1", "name": "项目",
            "evidence": [{"ref": "e:1"}, {"ref": "e:2"}],
            "disagreements": {
                "status": {"value": "进行中", "sources": ["s:1"],
                           "evidence": [{"ref": "e:2"}], "source": "s:3"},
                "note": {"no_value": 1},
            },
        }
        out = ontology.prompt_item(item)
        self.assertNotIn("note", out["disagreements"])
        dispute = out["disagreements"]["status"]
        self.assertEqual(dispute["value"], "进行中")
        self.assertEqual(dispute["sources"], ["s:1", "e:2", "s:3"])

    def test_empty_disagreements_do_not_add_a_key(self):
        out = ontology.prompt_item({"id": "a", "name": "甲", "disagreements": {}})
        self.assertNotIn("disagreements", out)


class Decode(unittest.TestCase):
    def test_dict_and_list_item_rows_both_decode_name_falls_back_to_id(self):
        as_dict = ontology.OntologyView.decode(
            {"items": {"p:1": _item(id="p:1", name="")}, "redirects": {}})
        self.assertEqual(as_dict.items["p:1"]["name"], "p:1")
        as_list = ontology.OntologyView.decode(
            {"items": [_item(name="")], "redirects": {}})
        self.assertEqual(as_list.items["project:1"]["name"], "project:1")

    def test_unsupported_schema_version_rejected(self):
        with self.assertRaises(ValueError):
            ontology.OntologyView.decode({"schema_version": 2, "items": []})

    def test_items_must_be_a_collection(self):
        with self.assertRaises(ValueError):
            ontology.OntologyView.decode({"items": "nope"})

    def test_unknown_kind_rejected(self):
        with self.assertRaises(ValueError):
            ontology.OntologyView.decode({"items": [_item(kind="robot")]})

    def test_duplicate_id_rejected(self):
        with self.assertRaises(ValueError):
            ontology.OntologyView.decode(
                {"items": [_item(id="p:1"), _item(id="p:1")]})

    def test_at_must_be_numeric(self):
        with self.assertRaises(ValueError):
            ontology.OntologyView.decode({"items": [_item(at="soon")]})

    def test_sources_must_be_a_list(self):
        with self.assertRaises(ValueError):
            ontology.OntologyView.decode({"items": [_item(sources="x:1")]})

    def test_redirect_target_must_be_string(self):
        with self.assertRaises(ValueError):
            ontology.OntologyView.decode({"items": [_item()], "redirects": {"p:1": 7}})


class ResolveAndFind(unittest.TestCase):
    def _view(self):
        return ontology.OntologyView.decode(
            {"items": [_item(id="project:1", name="剪辑项目")],
             "redirects": {"p1": "project:1", "loop": "loop2", "loop2": "loop"}})

    def test_resolve_direct_and_follows_redirect_chain(self):
        view = self._view()
        self.assertEqual(view.resolve("project:1"), "project:1")
        self.assertEqual(view.resolve("p1"), "project:1")

    def test_resolve_missing_target_is_none(self):
        view = self._view()
        self.assertIsNone(view.resolve("project:9"))

    def test_resolve_redirect_cycle_is_none(self):
        view = self._view()
        self.assertIsNone(view.resolve("loop"))

    def test_find_backtick_exact_and_redirect(self):
        view = self._view()
        self.assertEqual(view.find("`project:1`"), ["project:1"])
        self.assertEqual(view.find("p1"), ["project:1"])

    def test_find_unknown_label_is_empty(self):
        view = self._view()
        self.assertEqual(view.find("`project:9`"), [])


if __name__ == "__main__":
    unittest.main()
