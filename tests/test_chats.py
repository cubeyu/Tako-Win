"""`chats.py` 的纯函数分支：消息行渲染、应用名归一、钉钉会话键与包名判定。

Run: python3 tests/test_chats.py. A made-up home keeps the file apart from anything real.
These are plain functions over dicts and strings; no file is written, no model, no window, no network.
"""
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-chats-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import chats  # noqa: E402
import settings  # noqa: E402


class RenderLines(unittest.TestCase):
    """`render` joins rows into one transcript line per message."""

    def test_string_time_passes_through(self):
        row = {"time": "2026-12-24 10:00", "who": "我", "text": "hi"}
        self.assertEqual(chats.render([row]), "[2026-12-24 10:00] 我: hi")

    def test_numeric_time_goes_through_clock(self):
        row = {"time": 0, "who": "他", "text": "hello"}
        self.assertEqual(chats.render([row]), f"[{settings.clock(0)}] 他: hello")

    def test_no_file_key_adds_no_path_suffix(self):
        row = {"time": "t", "who": "他", "text": "x"}
        self.assertEqual(chats.render([row]), "[t] 他: x")

    def test_a_real_file_path_is_shown(self):
        row = {"time": "t", "who": "他", "text": "x", "file": "/tmp/a.txt"}
        self.assertEqual(chats.render([row]), "[t] 他: x（本机路径：/tmp/a.txt）")

    def test_an_empty_file_says_not_downloaded_yet(self):
        row = {"time": "t", "who": "他", "text": "x", "file": ""}
        self.assertEqual(chats.render([row]), "[t] 他: x（这个文件微信还没下到本机）")

    def test_rows_are_joined_with_newlines(self):
        rows = [
            {"time": "t1", "who": "a", "text": "m1"},
            {"time": 1, "who": "b", "text": "m2"},
        ]
        self.assertEqual(
            chats.render(rows),
            f"[t1] a: m1\n[{settings.clock(1)}] b: m2",
        )

    def test_long_text_is_cut_to_the_message_limit(self):
        row = {"time": "t", "who": "w", "text": "字" * (settings.MAX_MESSAGE_CHARS + 100)}
        body = chats.render([row]).split(": ", 1)[1]
        self.assertEqual(len(body), settings.MAX_MESSAGE_CHARS)


class NamedChatApp(unittest.TestCase):
    """`named_chat_app` maps a caller-given app name onto the internal kind."""

    def test_wechat_aliases_resolve(self):
        for alias in ("微信", "WeChat", "wechat", "WECHAT", settings.WECHAT):
            self.assertEqual(chats.named_chat_app(alias), "wechat")

    def test_dingtalk_aliases_resolve(self):
        for alias in ("钉钉", "DingTalk", "dingtalk", settings.DINGTALK):
            self.assertEqual(chats.named_chat_app(alias), "dingtalk")

    def test_unknown_app_is_none(self):
        self.assertIsNone(chats.named_chat_app("xxx"))


class DingTalkChat(unittest.TestCase):
    """`dingtalk_chat` keys a DingTalk conversation by its normalized window name."""

    def test_key_and_username_use_the_normalized_name(self):
        key, meta = chats.dingtalk_chat(" 林 小林 👥 ")
        self.assertEqual(key, "dingtalk:林小林")
        self.assertEqual(meta["username"], "dingtalk:林小林")
        self.assertEqual(meta["kind"], "dingtalk")

    def test_display_name_keeps_spaces_but_trims_the_edges(self):
        _, meta = chats.dingtalk_chat(" 林 小林 👥 ")
        self.assertEqual(meta["name"], "林 小林 👥")


class ChatAppBundle(unittest.TestCase):
    """`chat_app` decides which reader follows a bundle id."""

    def test_dingtalk_bundle_is_dingtalk(self):
        self.assertEqual(chats.chat_app(settings.DINGTALK), "dingtalk")

    def test_unknown_bundle_is_none(self):
        self.assertIsNone(chats.chat_app("other.bundle"))

    def test_wechat_bundle_needs_the_wechat_export(self):
        original = chats.HAS_WECHAT
        try:
            chats.HAS_WECHAT = False
            self.assertIsNone(chats.chat_app(settings.WECHAT))
            chats.HAS_WECHAT = True
            self.assertEqual(chats.chat_app(settings.WECHAT), "wechat")
        finally:
            chats.HAS_WECHAT = original


if __name__ == "__main__":
    unittest.main()
