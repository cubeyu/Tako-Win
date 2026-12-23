"""Protected-folder denial recognizer (`file_access.py`): which stderr text really means
"the owner's own Desktop / Documents / Downloads are blocked", versus an ordinary missing
file or a shell shape the guard should not trust.

Run: python3 tests/test_file_access.py. These are pure string rules; no model, no window,
no network, and no folder is probed on disk.
"""
import atexit
import os
import pathlib
import shutil
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-file-access-test-")
    atexit.register(shutil.rmtree, _home, True)
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import file_access  # noqa: E402

DENIED = "Operation not permitted"


class MessageShape(unittest.TestCase):
    """The error text must carry both the denial wording and a protected folder."""

    def test_denied_text_with_home_folder_is_recognized(self):
        self.assertTrue(file_access.protected_denial("cat: ~/Desktop/report.pdf: Operation not permitted"))

    def test_denial_wording_is_case_insensitive(self):
        self.assertTrue(file_access.protected_denial("Operation Not Permitted", path="~/Desktop/a"))
        self.assertTrue(file_access.protected_denial("OPERATION NOT PERMITTED", path="~/Desktop/a"))

    def test_denial_wording_may_sit_in_the_middle(self):
        self.assertTrue(file_access.protected_denial("sh: ~/Desktop/a: operation not permitted: denied"))

    def test_other_error_text_is_not_a_denial(self):
        self.assertFalse(file_access.protected_denial("~/Downloads/report: No such file or directory"))

    def test_empty_text_is_not_a_denial(self):
        self.assertFalse(file_access.protected_denial("", path="~/Desktop/a"))

    def test_none_text_is_not_a_denial(self):
        self.assertFalse(file_access.protected_denial(None, path="~/Desktop/a"))

    def test_denial_wording_without_a_folder_is_not_a_denial(self):
        self.assertFalse(file_access.protected_denial(DENIED))


class ProtectedFolders(unittest.TestCase):
    """Only the three protected folders count; an ordinary `/tmp/Desktop` does not."""

    def test_documents_and_downloads_are_protected(self):
        self.assertTrue(file_access.protected_denial(DENIED, path="~/Documents/a"))
        self.assertTrue(file_access.protected_denial(DENIED, path="~/Downloads/a"))

    def test_folder_name_is_case_insensitive(self):
        self.assertTrue(file_access.protected_denial(DENIED, path="~/desktop/a"))

    def test_folder_may_be_followed_by_quote_or_colon(self):
        self.assertTrue(file_access.protected_denial(DENIED, path='~/Desktop"x'))
        self.assertTrue(file_access.protected_denial(DENIED, path="~/Desktop:x"))

    def test_folder_with_trailing_slash_counts(self):
        self.assertTrue(file_access.protected_denial(DENIED, path="~/Desktop/"))

    def test_folder_name_stuck_to_a_suffix_does_not_count(self):
        self.assertFalse(file_access.protected_denial(DENIED, path="~/Desktopfoo"))
        self.assertFalse(file_access.protected_denial(DENIED, path="~/Documents123"))

    def test_desktop_under_tmp_is_not_protected(self):
        self.assertFalse(file_access.protected_denial(DENIED, path="/tmp/Desktop/a"))


class CommandGuard(unittest.TestCase):
    """A command is trusted only when its first word reads a file; shell metacharacters
    and unparsable shapes are refused even when the rest looks like a denial."""

    def test_whitelist_readers_pass(self):
        for reader in ("cat", "head", "tail", "stat", "file", "less", "more"):
            with self.subTest(reader=reader):
                self.assertTrue(
                    file_access.protected_denial(DENIED, path="~/Desktop/a", command=f"{reader} ~/Desktop/a")
                )

    def test_unlisted_first_word_is_refused(self):
        self.assertFalse(file_access.protected_denial(DENIED, path="~/Desktop/a", command="ls ~/Desktop/a"))

    def test_first_word_is_case_sensitive(self):
        self.assertFalse(file_access.protected_denial(DENIED, path="~/Desktop/a", command="CAT ~/Desktop/a"))

    def test_shell_metacharacters_refused(self):
        for bad in ("cat a | grep x", "cat a && cat b", "cat a; cat b", "cat a\ncat b"):
            with self.subTest(command=bad):
                self.assertFalse(file_access.protected_denial(DENIED, path="~/Desktop/a", command=bad))

    def test_unclosed_quote_fails_parsing(self):
        self.assertFalse(file_access.protected_denial(DENIED, path="~/Desktop/a", command="cat '~/Desktop/a"))

    def test_empty_command_is_refused(self):
        self.assertFalse(file_access.protected_denial(DENIED, path="~/Desktop/a", command=""))

    def test_single_reader_word_without_a_path_passes(self):
        self.assertTrue(file_access.protected_denial(DENIED, path="~/Desktop/a", command="cat"))

    def test_extra_spaces_between_words_are_accepted(self):
        self.assertTrue(file_access.protected_denial(DENIED, path="~/Desktop/a", command="head  -n  1  ~/Desktop/a"))


if __name__ == "__main__":
    unittest.main()
