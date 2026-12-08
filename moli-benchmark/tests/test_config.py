from __future__ import annotations

import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import moli_benchmark.config as config


class ConfigTests(unittest.TestCase):
    def test_moli_binary_prefers_quick_dev_on_each_platform(self) -> None:
        """默认开发 CLI 不受旧 release 文件或文件时间影响。"""
        with tempfile.TemporaryDirectory() as temp:
            repo_root = Path(temp)
            release_bin = repo_root / "target" / "release" / "moli"
            release_bin.parent.mkdir(parents=True)
            release_bin.write_text("old release", encoding="utf-8")
            for platform, name in (("nt", "moli.exe"), ("posix", "moli")):
                dev_bin = repo_root / "target" / "quick-dev" / name
                dev_bin.parent.mkdir(parents=True, exist_ok=True)
                dev_bin.write_text("dev", encoding="utf-8")
                with self.subTest(platform=platform), patch.object(config, "REPO_ROOT", repo_root), patch.dict(os.environ, {}, clear=True), patch.object(config.os, "name", platform):
                    self.assertEqual(config.moli_binary(), dev_bin)

    def test_explicit_override_precedes_environment(self) -> None:
        """参数路径优先于环境；不要求使用仓库中的开发文件。"""
        with tempfile.TemporaryDirectory() as temp:
            binary = Path(temp) / "custom-moli"
            binary.write_text("custom", encoding="utf-8")
            with patch.dict(os.environ, {"MOLI_BIN": str(binary)}):
                self.assertEqual(config.moli_binary(), binary.resolve())
            with patch.dict(os.environ, {"MOLI_BIN": "missing-environment-binary"}):
                self.assertEqual(config.moli_binary(str(binary)), binary.resolve())

    def test_missing_override_is_rejected(self) -> None:
        """不存在的显式路径必须失败，不能回退到其他可执行文件。"""
        with tempfile.TemporaryDirectory() as temp:
            with self.assertRaisesRegex(RuntimeError, "MOLI_BIN does not exist"):
                config.moli_binary(str(Path(temp) / "missing"))

    def test_missing_default_explains_dev_build(self) -> None:
        """没有 CLI 时提示可执行的开发构建命令。"""
        with tempfile.TemporaryDirectory() as temp:
            with patch.object(config, "REPO_ROOT", Path(temp)), patch.dict(os.environ, {}, clear=True), patch.object(config.shutil, "which", return_value=None):
                with self.assertRaisesRegex(RuntimeError, "--profile quick-dev.*protocol-server,raster-pdf"):
                    config.moli_binary()

    def test_path_override_remains_available(self) -> None:
        """默认开发产物缺失时保留既有 PATH 查找规则。"""
        with tempfile.TemporaryDirectory() as temp:
            binary = Path(temp) / "moli-custom"
            with patch.object(config, "REPO_ROOT", Path(temp)), patch.dict(os.environ, {}, clear=True), patch.object(config.shutil, "which", return_value=str(binary)):
                self.assertEqual(config.moli_binary(), binary.resolve())


if __name__ == "__main__":
    unittest.main()
