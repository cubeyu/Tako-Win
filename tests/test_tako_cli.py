"""`tako` CLI (`tako_cli.py`) — who hands it over and how a finished state maps to an exit code.

Run: python3 tests/test_tako_cli.py. These are plain env-var and dict rules over strings;
no model, no window, no network, no door file, and no real Tako process is touched.
"""
import contextlib
import io
import os
import pathlib
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
BRAIN = ROOT / "Sources/brain"
sys.path.insert(0, str(BRAIN))

import tako_cli  # noqa: E402


def _show(state, as_json=False):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = tako_cli.show(state, as_json)
    return code, out.getvalue(), err.getvalue()


class WhoHandsItOver(unittest.TestCase):
    def setUp(self):
        self._saved = dict(os.environ)

    def tearDown(self):
        os.environ.clear()
        os.environ.update(self._saved)

    def _who(self, env):
        os.environ.clear()
        os.environ.update(env)
        return tako_cli.who()

    def test_no_marker_is_a_plain_agent(self):
        self.assertEqual(self._who({}), "Agent")

    def test_claude_code_marker_names_claude(self):
        self.assertEqual(self._who({"CLAUDECODE": "1"}), "Claude")

    def test_codex_prefix_names_codex(self):
        self.assertEqual(self._who({"CODEX_SOME": "x"}), "Codex")

    def test_claude_marker_wins_over_codex(self):
        self.assertEqual(self._who({"CLAUDECODE": "1", "CODEX_SOME": "x"}), "Claude")

    def test_non_codex_prefix_is_not_codex(self):
        self.assertEqual(self._who({"OPENAI_CODEX": "x"}), "Agent")

    def test_empty_claude_code_value_is_not_marker(self):
        self.assertEqual(self._who({"CLAUDECODE": ""}), "Agent")


class ShowExitCodes(unittest.TestCase):
    def test_refused_state_is_one(self):
        code, _, _ = _show({"ok": False, "error": "连不上"})
        self.assertEqual(code, 1)

    def test_done_is_zero(self):
        code, _, _ = _show({"ok": True, "state": "done", "answer": "做完了"})
        self.assertEqual(code, 0)

    def test_failed_is_one(self):
        code, _, _ = _show({"ok": True, "state": "failed", "error": "没成功"})
        self.assertEqual(code, 1)

    def test_stopped_is_four(self):
        code, _, _ = _show({"ok": True, "state": "stopped", "id": "j1"})
        self.assertEqual(code, 4)

    def test_still_going_is_three(self):
        code, _, _ = _show({"ok": True, "state": "going", "id": "j2"})
        self.assertEqual(code, 3)

    def test_queued_state_is_three_too(self):
        code, _, _ = _show({"ok": True, "state": "queued", "id": "j3"})
        self.assertEqual(code, 3)

    def test_json_mode_still_maps_by_state(self):
        code, _, _ = _show({"ok": True, "state": "failed", "error": "x"}, as_json=True)
        self.assertEqual(code, 1)


class ShowOutputSplit(unittest.TestCase):
    def test_answer_goes_to_stdout(self):
        _, out, err = _show({"ok": True, "state": "done", "answer": "做完了"})
        self.assertEqual(out, "做完了\n")
        self.assertEqual(err, "")

    def test_refused_error_goes_to_stderr(self):
        _, out, err = _show({"ok": False, "error": "连不上"})
        self.assertEqual(out, "")
        self.assertEqual(err, "连不上\n")

    def test_refused_without_error_falls_back_to_plain_line(self):
        _, _, err = _show({"ok": False})
        self.assertEqual(err, "没成功\n")

    def test_failed_error_is_labeled_on_stderr(self):
        _, _, err = _show({"ok": True, "state": "failed", "error": "没成功"})
        self.assertEqual(err, "[error] 没成功\n")

    def test_trouble_note_and_cards_line_up_on_stderr(self):
        _, out, err = _show({"ok": True, "state": "done", "answer": "答",
                             "trouble": "小麻烦", "note": "注意", "cards": ["确认一下"]})
        self.assertEqual(out, "答\n")
        self.assertEqual(err, "[trouble] 小麻烦\n[note] 注意\n[等主人确认] 确认一下\n")

    def test_stopped_announces_id_without_still_going_hint(self):
        _, out, err = _show({"ok": True, "state": "stopped", "id": "j1", "answer": "停了"})
        self.assertEqual(out, "停了\n")
        self.assertEqual(err, "[已停] id=j1\n")
        self.assertNotIn("还在做", err)

    def test_still_going_names_id_and_state_on_stderr(self):
        _, _, err = _show({"ok": True, "state": "going", "id": "j2", "answer": "在弄"})
        self.assertIn("[还在做] id=j2 状态=going", err)

    def test_refused_branch_does_not_print_note(self):
        _, _, err = _show({"ok": False, "note": "x"})
        self.assertNotIn("note", err)


if __name__ == "__main__":
    unittest.main()
