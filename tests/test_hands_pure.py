"""Pure helper in `hands.py` that builds the reply payload without IO or desktop side effect.

`Hands._reply` only assembles the `success` flag and the `contentItems` list the app
sends back to the model. The observer, bridge, fill and card paths all touch state,
files or the desktop and stay out of this file.

Run: python3 tests/test_hands_pure.py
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
    _home = tempfile.mkdtemp(prefix="tako-hands-pure-")
    atexit.register(shutil.rmtree, _home, True)
    pathlib.Path(_home, "config.json").write_text(json.dumps({"name": "Alex"}))
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import hands  # noqa: E402


class ReplyPayload(unittest.TestCase):
    def test_plain_text_is_the_only_item(self):
        reply = hands.Hands._reply("hello")
        self.assertTrue(reply["success"])
        items = reply["contentItems"]
        self.assertEqual(len(items), 1)
        self.assertEqual(items[0], {"type": "inputText", "text": "hello"})

    def test_image_appends_an_image_item(self):
        reply = hands.Hands._reply("hi", image="BASE64ABC")
        self.assertTrue(reply["success"])
        items = reply["contentItems"]
        self.assertEqual(len(items), 2)
        self.assertEqual(items[0], {"type": "inputText", "text": "hi"})
        self.assertEqual(
            items[1],
            {"type": "inputImage", "imageUrl": "data:image/jpeg;base64,BASE64ABC"},
        )

    def test_failure_flag_is_passed_through(self):
        reply = hands.Hands._reply("err", ok=False)
        self.assertFalse(reply["success"])
        self.assertEqual(
            reply["contentItems"], [{"type": "inputText", "text": "err"}]
        )

    def test_empty_image_string_adds_no_image_item(self):
        reply = hands.Hands._reply("x", image="")
        self.assertTrue(reply["success"])
        self.assertEqual(len(reply["contentItems"]), 1)
        self.assertNotIn("imageUrl", reply["contentItems"][0])


if __name__ == "__main__":
    unittest.main()
