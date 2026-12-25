"""Pure functions in `office.py` that have no IO, subprocess or desktop side effect.

The adapter resolution (`_claude_acp_settings`) and the session/permission paths
live in `test_office_acp.py`; this file only pins the small string/dict helpers
the other scenes call on, so a change to their wording shows up here first.

Run: python3 tests/test_office_pure.py
"""
import atexit
import json
import os
import pathlib
import shutil
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-office-pure-")
    atexit.register(shutil.rmtree, _home, True)
    pathlib.Path(_home, "config.json").write_text(json.dumps({"name": "Alex"}))
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import office  # noqa: E402

BACKSLASH = chr(92)


class CleanText(unittest.TestCase):
    def test_non_string_is_unset(self):
        self.assertIsNone(office._clean_text(None))
        self.assertIsNone(office._clean_text(b"abc"))
        self.assertIsNone(office._clean_text(123))

    def test_empty_and_blank_are_unset(self):
        self.assertIsNone(office._clean_text(""))
        self.assertIsNone(office._clean_text("   "))
        self.assertIsNone(office._clean_text(chr(9) + chr(10)))

    def test_value_is_stripped_but_kept(self):
        self.assertEqual(office._clean_text("  hello  "), "hello")
        self.assertEqual(office._clean_text("a b"), "a b")


class SafeRelParts(unittest.TestCase):
    def test_slash_and_backslash_normalize(self):
        self.assertEqual(office._safe_rel_parts("a/b"), ["a", "b"])
        self.assertEqual(office._safe_rel_parts(BACKSLASH.join(["a", "b"])), ["a", "b"])

    def test_dot_and_empty_segments_drop(self):
        self.assertEqual(office._safe_rel_parts("./a"), ["a"])
        self.assertEqual(office._safe_rel_parts("a/./b"), ["a", "b"])
        self.assertEqual(office._safe_rel_parts("a//b"), ["a", "b"])

    def test_escape_and_absolute_are_rejected(self):
        self.assertIsNone(office._safe_rel_parts("a/../b"))
        self.assertIsNone(office._safe_rel_parts("/abs"))
        self.assertIsNone(office._safe_rel_parts(BACKSLASH + "abs"))
        self.assertIsNone(office._safe_rel_parts(""))
        self.assertIsNone(office._safe_rel_parts("."))


class NpmModuleName(unittest.TestCase):
    def test_scoped_spec_drops_version(self):
        self.assertEqual(office._npm_module_name("@scope/name@0.115.0"), "@scope/name")
        self.assertEqual(office._npm_module_name("@scope/name"), "@scope/name")

    def test_bare_spec_drops_version(self):
        self.assertEqual(office._npm_module_name("plain@1.2"), "plain")
        self.assertEqual(office._npm_module_name("plain"), "plain")

    def test_subpath_is_kept(self):
        self.assertEqual(office._npm_module_name("a/b@2"), "a/b")


class FailureInfo(unittest.TestCase):
    def test_unauthorized(self):
        self.assertEqual(office.failure_info("Login required"), "unauthorized")
        self.assertEqual(office.failure_info("401 unauthorized"), "unauthorized")

    def test_quota(self):
        self.assertEqual(office.failure_info("your quota is full"), "usageLimitExceeded")
        self.assertEqual(office.failure_info("credit balance low"), "usageLimitExceeded")

    def test_network(self):
        self.assertEqual(office.failure_info("Network timeout"), "httpConnectionFailed")
        self.assertEqual(office.failure_info("Econn refused"), "httpConnectionFailed")

    def test_other(self):
        self.assertEqual(office.failure_info("something else"), "other")
        self.assertEqual(office.failure_info(""), "other")


class McpContent(unittest.TestCase):
    def test_text_and_image_are_extracted(self):
        result = {"success": True, "contentItems": [
            {"type": "inputText", "text": "hello"},
            {"type": "inputImage", "imageUrl": "data:image/png;base64,AAA"},
        ]}
        self.assertEqual(office.mcp_content(result), {
            "content": [
                {"type": "text", "text": "hello"},
                {"type": "image", "data": "AAA", "mimeType": "image/png"},
            ],
            "isError": False,
        })

    def test_empty_content_falls_back_to_text(self):
        result = {"success": False, "contentItems": []}
        self.assertEqual(office.mcp_content(result), {
            "content": [{"type": "text", "text": ""}],
            "isError": True,
        })

    def test_none_result_is_not_an_error(self):
        self.assertEqual(office.mcp_content(None), {
            "content": [{"type": "text", "text": ""}],
            "isError": False,
        })


class ToolName(unittest.TestCase):
    def test_meta_dict_tool_name(self):
        self.assertEqual(office._tool_name({"_meta": {"x": {"toolName": "ToolA"}}}), "ToolA")

    def test_title_falls_back(self):
        self.assertEqual(office._tool_name({"title": "ToolC"}), "ToolC")

    def test_empty_meta_returns_empty(self):
        self.assertEqual(office._tool_name({"_meta": {}}), "")
        self.assertEqual(office._tool_name({}), "")


if __name__ == "__main__":
    unittest.main()
