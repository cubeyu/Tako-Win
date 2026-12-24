"""`settings.py` 的纯函数分支：路径展开、命令拆分、时钟形状、笔记块与会话键。

Run: python3 tests/test_settings.py. A made-up home keeps the file apart from anything real.
These are plain builders over strings and dicts; no file is written, no model, no window, no network.
"""
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-settings-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import settings  # noqa: E402


class ConfiguredPath(unittest.TestCase):
    """`configured_path` turns a configured string into a path; empty and non-str fall back to None."""

    def test_string_expands_user(self):
        path = settings.configured_path("~/bin/tool")
        self.assertEqual(str(path), os.path.expanduser("~/bin/tool"))

    def test_empty_string_is_none(self):
        self.assertIsNone(settings.configured_path(""))

    def test_none_is_none(self):
        self.assertIsNone(settings.configured_path(None))

    def test_non_string_is_none(self):
        self.assertIsNone(settings.configured_path(7))
        self.assertIsNone(settings.configured_path(["a"]))


class CommandSplit(unittest.TestCase):
    """`command` on this host wraps the executable in a one-element argv."""

    def test_plain_executable_is_one_element(self):
        self.assertEqual(settings.command("codex"), ["codex"])

    def test_cmd_shim_stays_one_element_off_windows(self):
        # WINDOWS is False on this host; the cmd.exe wrapper branch does not apply.
        self.assertEqual(settings.command("thing.cmd"), ["thing.cmd"])
        self.assertEqual(settings.command("x.bat"), ["x.bat"])

    def test_non_string_is_stringified(self):
        self.assertEqual(settings.command(123), ["123"])


class ClockShape(unittest.TestCase):
    """`clock` formats a timestamp as `MM-DD HH:MM` in the configured zone."""

    def test_shape_is_month_day_hour_minute(self):
        import datetime

        ts = datetime.datetime(2026, 12, 24, 15, 30, tzinfo=settings.ZONE).timestamp()
        stamp = settings.clock(ts)
        self.assertRegex(stamp, r"\d{2}-\d{2} \d{2}:\d{2}")
        self.assertEqual(len(stamp), 11)
        self.assertEqual(stamp, "12-24 15:30")


class VoiceBlock(unittest.TestCase):
    """`voice_block` wraps the owner's notes; an empty note leaves an empty block."""

    def test_empty_notes_are_empty(self):
        self.assertEqual(settings.voice_block(""), "")

    def test_note_carries_owner_and_text(self):
        block = settings.voice_block("笔记内容")
        self.assertIn(settings.OWNER, block)
        self.assertIn("笔记内容", block)
        self.assertNotEqual(block, "")


class ConversationKey(unittest.TestCase):
    """`conversation_key` prefers the chat username; otherwise it keys off the events object."""

    def test_username_wins(self):
        self.assertEqual(settings.conversation_key({"username": "u1"}, [1]), "u1")

    def test_empty_chat_falls_back_to_events(self):
        key = settings.conversation_key({}, [1])
        self.assertTrue(key.startswith("events:"))

    def test_none_chat_falls_back_to_events(self):
        key = settings.conversation_key(None, [1])
        self.assertTrue(key.startswith("events:"))

    def test_distinct_events_get_distinct_keys(self):
        ev_a, ev_b = [1], [2]
        self.assertNotEqual(
            settings.conversation_key({}, ev_a),
            settings.conversation_key({}, ev_b),
        )


class ReadOnlyTools(unittest.TestCase):
    """`read_only_tools` keeps only well-formed read-only MCP servers."""

    def test_well_formed_server_is_kept(self):
        found = {
            "web": {
                "read_only": True,
                "command": "~/bin/tool",
                "args": ["-q"],
                "env": {"K": "v"},
                "about": "  只读工具  ",
            }
        }
        out = settings.read_only_tools(found)
        self.assertEqual(set(out.keys()), {"web"})
        self.assertEqual(out["web"]["command"], os.path.expanduser("~/bin/tool"))
        self.assertEqual(out["web"]["args"], ["-q"])
        self.assertEqual(out["web"]["env"], {"K": "v"})
        self.assertEqual(out["web"]["about"], "只读工具")

    def test_named_tako_is_dropped(self):
        found = {"tako": {"read_only": True, "command": "x", "args": [], "env": {}}}
        self.assertEqual(settings.read_only_tools(found), {})

    def test_not_marked_read_only_is_dropped(self):
        found = {"web2": {"read_only": False, "command": "x", "args": [], "env": {}}}
        self.assertEqual(settings.read_only_tools(found), {})

    def test_blank_command_is_dropped(self):
        found = {"web3": {"read_only": True, "command": "   ", "args": [], "env": {}}}
        self.assertEqual(settings.read_only_tools(found), {})

    def test_non_string_args_are_dropped(self):
        found = {"web4": {"read_only": True, "command": "x", "args": [1], "env": {}}}
        self.assertEqual(settings.read_only_tools(found), {})

    def test_non_string_env_values_are_dropped(self):
        found = {"web5": {"read_only": True, "command": "x", "args": [], "env": {"k": 1}}}
        self.assertEqual(settings.read_only_tools(found), {})

    def test_non_string_about_is_dropped(self):
        found = {"web6": {"read_only": True, "command": "x", "args": [], "env": {}, "about": 5}}
        self.assertEqual(settings.read_only_tools(found), {})

    def test_illegal_name_characters_are_dropped(self):
        found = {"web/路径": {"read_only": True, "command": "x", "args": [], "env": {}}}
        self.assertEqual(settings.read_only_tools(found), {})

    def test_about_is_capped_at_300(self):
        found = {"web7": {"read_only": True, "command": "x", "args": [], "env": {}, "about": "y" * 320}}
        out = settings.read_only_tools(found)
        self.assertEqual(len(out["web7"]["about"]), 300)

    def test_non_dict_found_is_empty(self):
        self.assertEqual(settings.read_only_tools(None), {})


if __name__ == "__main__":
    unittest.main()
