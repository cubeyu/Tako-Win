"""Feedback report rules (`feedback.py`): fixed-word failure kind, redaction and extract parsing.

Run: python3 tests/test_feedback.py. A made-up home keeps the file apart from anything real.
These are plain string rules over dicts and strings; no model, no window, no network,
and no report is ever sent from a test.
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
    _home = tempfile.mkdtemp(prefix="tako-feedback-test-")
    atexit.register(shutil.rmtree, _home, True)
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import feedback  # noqa: E402


class FailureKind(unittest.TestCase):
    def test_each_keyword_group_maps_to_its_kind(self):
        cases = {
            "动了鼠标就停了": "owner_moved",
            "窗口不在前台": "not_front",
            "里面有几个窗口": "several",
            "没搜到这个群": "no_chat",
            "光标不在输入框": "no_cursor",
            "密码不对": "credential",
            "回车就是发送": "send",
            "主人没批": "declined",
            "没有权限": "permission",
            "要登录": "login",
            "看不到被盖住": "unseen",
            "超时了没回话": "timeout",
            "上传中": "upload",
            "没找到这个文件": "not_found",
            "出错了": "broke",
        }
        for reason, kind in cases.items():
            self.assertEqual(feedback.failure_kind(reason), kind)

    def test_unmatched_reason_is_other(self):
        self.assertEqual(feedback.failure_kind("随便一句不搭界的话"), "other")
        self.assertEqual(feedback.failure_kind(None), "other")
        self.assertEqual(feedback.failure_kind(""), "other")

    def test_first_rule_that_fits_wins(self):
        # "动了鼠标" belongs to owner_moved; "找不到" would be not_found, but the
        # first matching group in FAILURE_KINDS keeps the answer.
        self.assertEqual(feedback.failure_kind("我动了鼠标，也没找到入口"), "owner_moved")


class Scrub(unittest.TestCase):
    def test_recognized_names_are_replaced(self):
        self.assertEqual(
            feedback.scrub("小麦和希屿一起吃饭", names=["小麦", "希屿"]),
            "[名字]和[名字]一起吃饭",
        )

    def test_short_name_is_left_alone(self):
        self.assertEqual(feedback.scrub("阿和吃饭", names=["阿"]), "阿和吃饭")

    def test_longer_name_matches_first(self):
        # Names are sorted by length descending; the single-character "麦" is dropped
        # by the length filter before replacement.
        self.assertEqual(feedback.scrub("王小麦和麦", names=["王小麦", "麦"]), "[名字]和麦")

    def test_email_is_redacted(self):
        self.assertEqual(feedback.scrub("a@b.com 发到 12345678"), "[邮箱] 发到 [数字]")

    def test_links_are_redacted(self):
        self.assertEqual(feedback.scrub("看 https://example.com/x 或 www.example.com"), "看 [链接] 或 [链接]")

    def test_local_paths_are_redacted(self):
        self.assertEqual(feedback.scrub("路径 /Users/cubeyu/桌面 文件 ~/tmp/abc"), "路径 [路径] 文件 [路径]")

    def test_accounts_are_redacted(self):
        self.assertEqual(feedback.scrub("账号 wxid_abc123 与 张三@chatroom"), "账号 [账号] 与 [账号]")

    def test_long_number_goes_but_short_code_stays(self):
        self.assertEqual(feedback.scrub("电话 138 1234 5678 编号 12345"), "电话 [数字] 编号 12345")

    def test_empty_text_strips_to_nothing(self):
        self.assertEqual(feedback.scrub("   "), "")


class ParseExtract(unittest.TestCase):
    def test_valid_json_keeps_only_vocabulary(self):
        answer = json.dumps({
            "tags": [{"app": "文档", "task": "改文档", "result": "完成"}],
            "wants": ["记住我的习惯"],
            "stuck": ["理解错了"],
        })
        self.assertEqual(
            feedback.parse_extract(answer),
            ["文档|改文档|完成", "想要|记住我的习惯", "卡在|理解错了"],
        )

    def test_out_of_vocabulary_words_are_dropped(self):
        answer = json.dumps({
            "tags": [{"app": "不存在的类", "task": "改文档", "result": "完成"}],
            "wants": ["胡编一个"],
            "stuck": [],
        })
        self.assertEqual(feedback.parse_extract(answer), [])

    def test_non_dict_tag_item_is_skipped(self):
        answer = json.dumps({"tags": ["x", {"app": "文档", "task": "改文档", "result": "完成"}], "wants": []})
        self.assertEqual(feedback.parse_extract(answer), ["文档|改文档|完成"])

    def test_malformed_answer_is_empty(self):
        self.assertEqual(feedback.parse_extract("前言 {不合法的 json"), [])
        self.assertEqual(feedback.parse_extract("not json at all"), [])
        self.assertEqual(feedback.parse_extract(None), [])
        self.assertEqual(feedback.parse_extract(""), [])

    def test_tags_are_capped_at_twenty(self):
        tags = [{"app": "文档", "task": "改文档" if i % 2 else "填表单", "result": "完成" if i % 3 else "放弃"}
                for i in range(21)]
        self.assertEqual(len(feedback.parse_extract(json.dumps({"tags": tags}))), 20)


class WhereItBroke(unittest.TestCase):
    """`where_it_broke`: type and place only; the exception message never leaves."""

    def test_plain_exception_names_type_and_place(self):
        try:
            raise ValueError("boom")
        except ValueError as e:
            out = feedback.where_it_broke(e)
        self.assertTrue(out.startswith("ValueError|"))
        self.assertIn("test_feedback.py", out)
        self.assertNotIn("boom", out)

    def test_matching_code_is_attached(self):
        class WithCode(Exception):
            code = "abc-1"

        try:
            raise WithCode("x")
        except WithCode as e:
            out = feedback.where_it_broke(e)
        self.assertTrue(out.startswith("WithCode:abc-1|"))

    def test_illegal_code_is_dropped(self):
        class BadCode(Exception):
            code = "bad code!"

        try:
            raise BadCode("y")
        except BadCode as e:
            out = feedback.where_it_broke(e)
        self.assertTrue(out.startswith("BadCode|"))
        self.assertNotIn("bad code", out)

    def test_exception_without_traceback_is_just_type(self):
        out = feedback.where_it_broke(RuntimeError("standalone"))
        self.assertEqual(out, "RuntimeError")


if __name__ == "__main__":
    unittest.main()
