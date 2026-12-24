"""`claude_runtime.py` 的纯逻辑：CLI 命令行拼装 `_argv`、用量归一化 `_token_usage`。

Run: python3 tests/test_claude_runtime.py. A made-up home keeps the file apart from anything real.
These build an in-memory runtime only; the subprocess is never started, so no model, window,
network, credential file, or disk write beyond TAKO_HOME is touched.
"""
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-claude-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import claude_runtime  # noqa: E402

BASE_FLAGS = ["-p", "--output-format", "stream-json", "--verbose", "--input-format", "stream-json"]


class Argv(unittest.TestCase):
    """`_argv`：把会话、权限模式、允许工具拼成 CLI 命令行。"""

    def _runtime(self) -> claude_runtime.ClaudeRuntime:
        # __init__ only builds in-memory dicts; the subprocess is started in `start()`, not here.
        return claude_runtime.ClaudeRuntime("claude-cli")

    def test_base_flags_without_session(self):
        argv = self._runtime()._argv(None)
        self.assertEqual(argv, ["claude-cli", *BASE_FLAGS])

    def test_fresh_session_gets_session_id(self):
        argv = self._runtime()._argv("sess-1")
        self.assertEqual(argv, ["claude-cli", *BASE_FLAGS, "--session-id", "sess-1"])

    def test_resume_continues_the_session(self):
        argv = self._runtime()._argv("sess-1", resume=True)
        self.assertEqual(argv, ["claude-cli", *BASE_FLAGS, "--resume", "sess-1"])
        self.assertNotIn("--session-id", argv)

    def test_resume_without_session_adds_no_session_flag(self):
        argv = self._runtime()._argv(None, resume=True)
        self.assertEqual(argv, ["claude-cli", *BASE_FLAGS])

    def test_permission_mode_is_appended(self):
        argv = self._runtime()._argv(None, permission_mode="bypass")
        self.assertEqual(argv, ["claude-cli", *BASE_FLAGS, "--permission-mode", "bypass"])

    def test_empty_permission_mode_is_dropped(self):
        argv = self._runtime()._argv(None, permission_mode="")
        self.assertEqual(argv, ["claude-cli", *BASE_FLAGS])

    def test_allowed_tools_are_joined(self):
        argv = self._runtime()._argv(None, allowed_tools=["a", "b"])
        self.assertEqual(argv, ["claude-cli", *BASE_FLAGS, "--allowedTools", "a,b"])

    def test_empty_allowed_tools_is_dropped(self):
        for empty in (None, []):
            argv = self._runtime()._argv(None, allowed_tools=empty)
            self.assertEqual(argv, ["claude-cli", *BASE_FLAGS])

    def test_resume_wins_over_session_id_when_both_given(self):
        argv = self._runtime()._argv("sess-9", resume=True, permission_mode="ask", allowed_tools=["x"])
        self.assertEqual(argv, ["claude-cli", *BASE_FLAGS, "--resume", "sess-9",
                                "--permission-mode", "ask", "--allowedTools", "x"])


class TokenUsage(unittest.TestCase):
    """`_token_usage`：把上游 usage 字典归一化成 last/total 两段。"""

    def test_maps_fields_and_sums_total(self):
        usage = {"input_tokens": 10, "output_tokens": 4, "cache_read_input_tokens": 3}
        self.assertEqual(
            claude_runtime.ClaudeRuntime._token_usage(usage),
            {"last": {"inputTokens": 10, "cachedInputTokens": 3, "outputTokens": 4},
             "total": {"totalTokens": 14}},
        )

    def test_missing_cached_input_is_none(self):
        usage = {"input_tokens": 7, "output_tokens": 2}
        self.assertEqual(
            claude_runtime.ClaudeRuntime._token_usage(usage),
            {"last": {"inputTokens": 7, "cachedInputTokens": None, "outputTokens": 2},
             "total": {"totalTokens": 9}},
        )

    def test_empty_dict_yields_none_fields_and_zero_total(self):
        self.assertEqual(
            claude_runtime.ClaudeRuntime._token_usage({}),
            {"last": {"inputTokens": None, "cachedInputTokens": None, "outputTokens": None},
             "total": {"totalTokens": 0}},
        )

    def test_non_dict_returns_empty(self):
        for bad in (None, [1, 2], "nope"):
            self.assertEqual(claude_runtime.ClaudeRuntime._token_usage(bad), {})


if __name__ == "__main__":
    unittest.main()
