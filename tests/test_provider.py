"""`provider.py` 的纯函数：服务清单、自有 Codex 的档位（effort）取舍、轻量模型回落。

Run: python3 tests/test_provider.py. A made-up home keeps the file apart from anything real.
These read only the in-memory brain dict and module config; no model, no window, no network,
no curl, no disk write beyond TAKO_HOME.
"""
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
if "TAKO_HOME" not in os.environ:
    _home = tempfile.mkdtemp(prefix="tako-provider-test-")
    os.environ["TAKO_HOME"] = _home
sys.path.insert(0, str(ROOT / "Sources/brain"))

import brain  # noqa: E402
import provider  # noqa: E402

VALID_EFFORTS = ("none", "minimal", "low", "medium", "high", "xhigh", "max", "ultra", "persistent")


class Services(unittest.TestCase):
    """`services`：四个预置服务按固定顺序在前，自定义中转站收尾。"""

    def test_order_and_tail(self):
        ids = [s["id"] for s in provider.services()]
        self.assertEqual(ids, ["deepseek", "qwen", "kimi", "glm", "custom"])

    def test_preset_carries_page(self):
        for service in provider.services():
            self.assertIn("name", service)
            self.assertIn("page", service)
        custom = next(s for s in provider.services() if s["id"] == "custom")
        self.assertEqual(custom["page"], "")


class OwnerEffort(unittest.TestCase):
    """`owner_effort`：只对主人自己的 Codex 取档位；provider 固定中档，其余不给档位。"""

    def _effort(self, own, cfg):
        orig_brain, orig_cfg = brain.current, provider.CONFIG
        brain.current = lambda: own
        provider.CONFIG = cfg
        self.addCleanup(setattr, brain, "current", orig_brain)
        self.addCleanup(setattr, provider, "CONFIG", orig_cfg)
        return provider.owner_effort()

    def test_codex_own_effort_wins(self):
        self.assertEqual(self._effort({"kind": "codex", "effort": "high"}, {}), "high")

    def test_config_effort_falls_back(self):
        self.assertEqual(self._effort({"kind": "codex"}, {"effort": "low"}), "low")

    def test_own_effort_beats_config(self):
        self.assertEqual(self._effort({"kind": "codex", "effort": "high"}, {"effort": "low"}), "high")

    def test_illegal_efforts_give_none(self):
        self.assertIsNone(self._effort({"kind": "codex", "effort": "nope"}, {"effort": "x"}))
        self.assertIsNone(self._effort({"kind": "codex"}, {}))

    def test_provider_is_medium(self):
        self.assertEqual(self._effort({"kind": "provider", "effort": "high"}, {}), "medium")

    def test_other_kind_gives_none(self):
        self.assertIsNone(self._effort({"kind": "acp"}, {}))

    def test_valid_effort_whitelist(self):
        for effort in VALID_EFFORTS:
            self.assertEqual(self._effort({"kind": "codex", "effort": effort}, {}), effort)


class LightModel(unittest.TestCase):
    """`light_model`：当前 provider 的轻量模型优先，回落它的主模型，再回落主人 Codex，都没有则 None。"""

    def _light(self, current, own):
        orig_cur, orig_own = provider.current, brain.current
        provider.current = lambda: current
        brain.current = lambda: own
        self.addCleanup(setattr, provider, "current", orig_cur)
        self.addCleanup(setattr, brain, "current", orig_own)
        return provider.light_model()

    def test_provider_light_model_first(self):
        self.assertEqual(self._light({"light_model": "lm-x", "model": "m-x"}, {}), "lm-x")

    def test_provider_falls_back_to_model(self):
        self.assertEqual(self._light({"model": "m-x"}, {}), "m-x")

    def test_own_codex_light_model(self):
        self.assertEqual(self._light(None, {"kind": "codex", "light_model": "own-lm"}), "own-lm")

    def test_own_codex_falls_back_to_model(self):
        self.assertEqual(self._light(None, {"kind": "codex", "model": "own-m"}), "own-m")

    def test_nothing_available_gives_none(self):
        self.assertIsNone(self._light(None, {"kind": "provider"}))


if __name__ == "__main__":
    unittest.main()
