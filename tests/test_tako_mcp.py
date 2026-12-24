"""`tako_mcp.py` — the stdio MCP server's schema match, metadata gate, and envelope rules.

Run: python3 tests/test_tako_mcp.py. These are plain dict / list / string rules over
stdlib only; no socket, no door file, no model, and no real Tako process is touched.
"""
import contextlib
import io
import json
import pathlib
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
BRAIN = ROOT / "Sources/brain"
sys.path.insert(0, str(BRAIN))

import tako_mcp  # noqa: E402

PREFIX = tako_mcp.PREFIX


def _stdout(fn):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        fn()
    return json.loads(out.getvalue()), err.getvalue()


class MatchesSchema(unittest.TestCase):
    def test_enum_member_is_kept(self):
        self.assertTrue(tako_mcp.matches("a", {"type": "string", "enum": ["a", "b"]}))

    def test_value_outside_enum_is_dropped(self):
        self.assertFalse(tako_mcp.matches("c", {"type": "string", "enum": ["a", "b"]}))

    def test_object_required_fields_present(self):
        schema = {"type": "object", "properties": {"x": {"type": "integer"}}, "required": ["x"]}
        self.assertTrue(tako_mcp.matches({"x": 1}, schema))

    def test_object_missing_required_field_is_dropped(self):
        schema = {"type": "object", "properties": {"x": {"type": "integer"}}, "required": ["x"]}
        self.assertFalse(tako_mcp.matches({}, schema))

    def test_extra_keys_are_allowed_by_default(self):
        schema = {"type": "object", "properties": {"x": {"type": "integer"}}}
        self.assertTrue(tako_mcp.matches({"x": 1, "y": "z"}, schema))

    def test_extra_keys_are_dropped_when_denied(self):
        schema = {"type": "object", "properties": {"x": {"type": "integer"}}, "additionalProperties": False}
        self.assertFalse(tako_mcp.matches({"x": 1, "y": 2}, schema))

    def test_nested_field_wrong_type_is_dropped(self):
        schema = {"type": "object", "properties": {"x": {"type": "integer"}}}
        self.assertFalse(tako_mcp.matches({"x": "str"}, schema))

    def test_array_elements_all_match(self):
        self.assertTrue(tako_mcp.matches([1, 2], {"type": "array", "items": {"type": "integer"}}))

    def test_array_with_one_bad_element_is_dropped(self):
        self.assertFalse(tako_mcp.matches([1, "x"], {"type": "array", "items": {"type": "integer"}}))

    def test_number_takes_int_and_float(self):
        self.assertTrue(tako_mcp.matches(1, {"type": "number"}))
        self.assertTrue(tako_mcp.matches(1.5, {"type": "number"}))
        self.assertFalse(tako_mcp.matches("x", {"type": "number"}))

    def test_integer_rejects_fraction(self):
        self.assertTrue(tako_mcp.matches(1, {"type": "integer"}))
        self.assertFalse(tako_mcp.matches(1.5, {"type": "integer"}))

    def test_string_and_boolean_types(self):
        self.assertTrue(tako_mcp.matches("x", {"type": "string"}))
        self.assertFalse(tako_mcp.matches(1, {"type": "string"}))
        self.assertTrue(tako_mcp.matches(True, {"type": "boolean"}))
        self.assertFalse(tako_mcp.matches(1, {"type": "boolean"}))

    def test_unknown_kind_is_dropped(self):
        self.assertFalse(tako_mcp.matches(1, {"type": "weird"}))

    def test_object_value_must_be_a_dict(self):
        self.assertFalse(tako_mcp.matches("x", {"type": "object"}))
        self.assertFalse(tako_mcp.matches(None, {"type": "object"}))

    def test_array_value_must_be_a_list(self):
        self.assertFalse(tako_mcp.matches({}, {"type": "array"}))

    def test_empty_schema_matches_nothing(self):
        self.assertFalse(tako_mcp.matches("anything", {}))


class ResultEnvelope(unittest.TestCase):
    def test_tool_error_text_is_wrapped(self):
        self.assertEqual(tako_mcp.tool_error("炸了"),
                         {"content": [{"type": "text", "text": "炸了"}], "isError": True})


class UniquePairs(unittest.TestCase):
    def test_distinct_pairs_become_a_dict(self):
        self.assertEqual(tako_mcp.unique([("a", 1), ("b", 2)]), {"a": 1, "b": 2})

    def test_duplicate_key_raises(self):
        with self.assertRaises(ValueError):
            tako_mcp.unique([("a", 1), ("a", 2)])


class FiniteNumber(unittest.TestCase):
    def test_plain_numbers_parse_to_float(self):
        self.assertEqual(tako_mcp.number("1.5"), 1.5)
        self.assertEqual(tako_mcp.number(2), 2.0)

    def test_nan_and_infinity_raise(self):
        for raw in ("nan", "inf", "-inf"):
            with self.assertRaises(ValueError):
                tako_mcp.number(raw)

    def test_non_numeric_string_raises(self):
        for raw in ("abc", ""):
            with self.assertRaises(ValueError):
                tako_mcp.number(raw)


class ValidMetadata(unittest.TestCase):
    def _caps(self, **over):
        caps = {"roots": {}, "sampling": {}, "elicitation": {}, "extensions": {}, "experimental": {}}
        caps.update(over)
        return {tako_mcp.CAPABILITIES: caps}

    def test_missing_capabilities_is_rejected(self):
        self.assertFalse(tako_mcp.valid_metadata({}))

    def test_capabilities_must_be_a_dict(self):
        self.assertFalse(tako_mcp.valid_metadata({tako_mcp.CAPABILITIES: "x"}))

    def test_clean_capabilities_pass(self):
        self.assertTrue(tako_mcp.valid_metadata(self._caps()))

    def test_root_entry_must_be_a_dict(self):
        self.assertFalse(tako_mcp.valid_metadata(self._caps(roots=5)))

    def test_extension_value_must_be_a_dict(self):
        self.assertFalse(tako_mcp.valid_metadata(self._caps(extensions={"a": 5})))

    def test_extension_key_needs_a_slash(self):
        self.assertFalse(tako_mcp.valid_metadata(self._caps(extensions={"noslash": {}})))

    def test_extension_key_bad_characters_are_rejected(self):
        self.assertFalse(tako_mcp.valid_metadata(self._caps(extensions={"bad/key ": {}})))

    def test_namespaced_extension_key_passes(self):
        self.assertTrue(tako_mcp.valid_metadata(
            self._caps(extensions={"io.modelcontextprotocol/x": {}})))

    def test_sampling_field_must_be_a_dict(self):
        self.assertFalse(tako_mcp.valid_metadata(self._caps(sampling={"context": 5})))

    def test_elicitation_field_must_be_a_dict(self):
        self.assertFalse(tako_mcp.valid_metadata(self._caps(elicitation={"form": 5})))

    def test_experimental_value_must_be_a_dict(self):
        self.assertFalse(tako_mcp.valid_metadata(self._caps(experimental={"k": 5})))

    def test_client_info_must_be_a_dict(self):
        meta = self._caps()
        meta[PREFIX + "clientInfo"] = 5
        self.assertFalse(tako_mcp.valid_metadata(meta))

    def test_client_info_fields_must_be_strings(self):
        meta = self._caps()
        meta[PREFIX + "clientInfo"] = {"name": 5, "version": "1"}
        self.assertFalse(tako_mcp.valid_metadata(meta))

    def test_client_info_missing_field_is_rejected(self):
        meta = self._caps()
        meta[PREFIX + "clientInfo"] = {"name": "x"}
        self.assertFalse(tako_mcp.valid_metadata(meta))

    def test_bad_log_level_is_rejected(self):
        meta = self._caps()
        meta[PREFIX + "logLevel"] = "verbose"
        self.assertFalse(tako_mcp.valid_metadata(meta))

    def test_default_and_debug_log_level_pass(self):
        self.assertTrue(tako_mcp.valid_metadata(self._caps()))
        meta = self._caps()
        meta[PREFIX + "logLevel"] = "debug"
        self.assertTrue(tako_mcp.valid_metadata(meta))


class EnvelopeOutput(unittest.TestCase):
    def setUp(self):
        self._saved = set(tako_mcp.pending)
        tako_mcp.pending.clear()

    def tearDown(self):
        tako_mcp.pending.clear()
        tako_mcp.pending.update(self._saved)

    def test_send_adds_jsonrpc_and_drops_pending_id(self):
        tako_mcp.pending.add(7)
        message, _ = _stdout(lambda: tako_mcp.send({"id": 7, "method": "ping"}))
        self.assertEqual(message["jsonrpc"], "2.0")
        self.assertEqual(message["method"], "ping")
        self.assertNotIn(7, tako_mcp.pending)

    def test_error_without_id_or_data(self):
        message, _ = _stdout(lambda: tako_mcp.error(None, -32700, "Parse error"))
        self.assertEqual(message["error"], {"code": -32700, "message": "Parse error"})
        self.assertNotIn("id", message)

    def test_error_carries_extra_data(self):
        message, _ = _stdout(lambda: tako_mcp.error(11, -32022, "Unsupported",
                                                    supported=["a"], requested="z"))
        self.assertEqual(message["id"], 11)
        self.assertEqual(message["error"]["data"], {"supported": ["a"], "requested": "z"})

    def test_modern_reply_adds_result_type_and_server_info(self):
        message, _ = _stdout(lambda: tako_mcp.reply(3, True, {"protocolVersion": "x"}))
        result = message["result"]
        self.assertEqual(result["resultType"], "complete")
        self.assertEqual(result["_meta"][PREFIX + "serverInfo"],
                         {"name": "tako", "version": "1"})

    def test_legacy_reply_leaves_result_as_is(self):
        message, _ = _stdout(lambda: tako_mcp.reply(3, False, {"a": 1}))
        self.assertEqual(message["result"], {"a": 1})
        self.assertNotIn("resultType", message["result"])


if __name__ == "__main__":
    unittest.main()
