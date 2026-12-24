"""`hub.py` 的纯函数：报文组装、地址归属、相对链接拼接、ask 条目取舍。

Run: python3 tests/test_hub_packet.py. A made-up home keeps the file apart from anything real.
These read only in-memory dictionaries and module constants; no model, no window, no network,
no disk write beyond TAKO_HOME. `held_items` / `line` / `endpoint` are covered by test_hub.py.
"""
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-hub-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import hub  # noqa: E402

AT = 1735689600


class EntrustPacket(unittest.TestCase):
    def test_bare_packet_carries_only_core_fields(self):
        packet = hub.entrust_packet({"id": "i1", "text": "样稿的事", "at": AT})
        self.assertEqual(packet["op"], "entrust")
        self.assertEqual(packet["request_id"], "tako:i1")
        self.assertEqual(packet["text"], "样稿的事")
        self.assertIsInstance(packet["at"], (int, float))
        self.assertGreater(packet["at"], 0)
        for optional in ("due", "people", "quote"):
            self.assertNotIn(optional, packet)

    def test_created_is_used_and_people_and_quote_are_kept(self):
        item = {"id": "i2", "text": "报价", "at": AT, "created": 1735680000,
                "due": 1735776000, "place": {"chat": "林青"}, "quote": "见到林青提醒样稿"}
        packet = hub.entrust_packet(item)
        self.assertEqual(packet["at"], 1735680000)
        self.assertEqual(packet["due"], "2025-01-02T08:00:00+08:00")
        self.assertEqual(packet["people"], ["林青"])
        self.assertEqual(packet["quote"], "见到林青提醒样稿")

    def test_revision_packet_carries_version_and_sets_defaults(self):
        item = {"id": "i3", "text": "报价", "at": AT, "created": 1735680000,
                "due": 1735776000, "place": {"chat": "林青"}}
        packet = hub.entrust_packet(item, revision=3, event_id="e9")
        self.assertEqual(packet["entrust_version"], 1)
        self.assertEqual(packet["revision"], 3)
        self.assertEqual(packet["event_id"], "e9")
        # The revision path keeps the item's own `at`, not its created stamp.
        self.assertEqual(packet["at"], AT)
        self.assertEqual(packet["people"], ["林青"])

        bare = hub.entrust_packet({"id": "i4", "text": "空", "at": AT}, revision=1)
        self.assertEqual(bare["revision"], 1)
        self.assertIsNone(bare["event_id"])
        self.assertIsNone(bare["due"])
        self.assertEqual(bare["people"], [])

    def test_quote_is_truncated_to_two_thousand(self):
        packet = hub.entrust_packet({"id": "i5", "text": "长", "at": AT, "quote": "字" * 2005})
        self.assertEqual(len(packet["quote"]), 2000)


class BaseOf(unittest.TestCase):
    def test_scheme_and_netloc_kept_for_http_and_https(self):
        self.assertEqual(hub.base_of("http://127.0.0.1:8766/api/ontology"), "http://127.0.0.1:8766")
        self.assertEqual(hub.base_of("https://example.com:443/x"), "https://example.com:443")

    def test_other_schemes_and_blanks_are_empty(self):
        for url in ("ftp://x", "", None):
            self.assertEqual(hub.base_of(url), "")


class Link(unittest.TestCase):
    def test_relative_link_is_joined_to_base(self):
        self.assertEqual(hub._link({"link": "/a/b"}, "http://x.com"), "http://x.com/a/b")

    def test_absolute_http_links_are_kept(self):
        self.assertEqual(hub._link({"link": "https://y.com/z"}, "http://x.com"), "https://y.com/z")

    def test_non_http_and_relative_without_base_are_empty(self):
        self.assertEqual(hub._link({"link": "ftp://x"}, "http://x.com"), "")
        self.assertEqual(hub._link({"link": "/rel"}, ""), "")
        self.assertEqual(hub._link({}, "http://x.com"), "")


class Ask(unittest.TestCase):
    def test_https_url_becomes_an_action_url(self):
        item = hub._ask({"action": {"label": "去", "url": "https://y.com/a"}}, "http://x.com")
        self.assertEqual(item["kind"], "ask")
        self.assertEqual(item["act"], {"label": "去", "url": "https://y.com/a"})

    def test_single_line_command_becomes_an_action_command(self):
        item = hub._ask({"action": {"label": "跑", "command": "run cmd"}}, "http://x.com")
        self.assertEqual(item["act"], {"label": "跑", "command": "run cmd"})

    def test_multiline_command_and_blank_label_are_rejected(self):
        multiline = hub._ask({"action": {"label": "看", "command": "do thing\nnext"}}, "http://x.com")
        self.assertNotIn("act", multiline)
        blank = hub._ask({"action": {"label": "  "}}, "http://x.com")
        self.assertNotIn("act", blank)

    def test_link_is_passed_through(self):
        item = hub._ask({"link": "https://y.com/p"}, "http://x.com")
        self.assertEqual(item["link"], "https://y.com/p")


if __name__ == "__main__":
    unittest.main()
