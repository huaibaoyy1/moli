"""离线检查开发工具的CLI定位；不启动浏览器、网络或Rust构建。"""

from __future__ import annotations

import argparse
import importlib.util
import os
import sys
import types
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]


def load_module(name: str, relative: str):
    """name/relative指定测试模块；返回已导入模块，加载错误直接抛出；不会执行main入口。"""
    spec = importlib.util.spec_from_file_location(name, ROOT / relative)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def unavailable_connect(*_args, **_kwargs):
    """接收任意连接参数；不返回，始终抛断言；防止路径测试意外访问网络。"""
    raise AssertionError("offline path tests must not connect")


class DevCliPathTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        """无参数；准备仅导入用的WebSocket替身和被测模块，加载错误向外传播；不替代行为验收。"""
        client = types.ModuleType("websockets.asyncio.client")
        client.ClientConnection = object
        client.connect = unavailable_connect
        errors = types.ModuleType("websockets.exceptions")
        errors.ConnectionClosed = type("ConnectionClosed", (Exception,), {})
        playwright = types.ModuleType("playwright.async_api")
        playwright.async_playwright = unavailable_connect
        cls.modules_patch = patch.dict(sys.modules, {
            "websockets": types.ModuleType("websockets"),
            "websockets.asyncio": types.ModuleType("websockets.asyncio"),
            "websockets.asyncio.client": client,
            "websockets.exceptions": errors,
            "playwright": types.ModuleType("playwright"),
            "playwright.async_api": playwright,
        })
        cls.modules_patch.start()
        cls.addClassCleanup(cls.modules_patch.stop)
        cls.smoke = load_module("dev_cli_smoke", "moli-cdp-smoke/moli_cdp_smoke/config.py")
        cls.frontend = load_module("dev_cli_frontend", "moli-frontend-smoke/moli_frontend_smoke/config.py")
        cls.webdriver = load_module("dev_cli_webdriver", "moli-webdriver-smoke/moli_webdriver_smoke/config.py")
        cls.bindgen = load_module("dev_cli_bindgen", "scripts/js-bindgen-smoke.py")
        cls.webmcp = load_module("dev_cli_webmcp", "moli-playground/webmcp/webmcp_client.py")
        cls.perf = [load_module(f"dev_cli_perf_{index}", f"moli-cdp-smoke/perf/{name}.py") for index, name in enumerate(("cdp_noop_baseline", "computed_style_custom_properties", "cmd_breakdown"))]

    def test_smoke_selects_quick_dev(self) -> None:
        """无参数；验证开发默认路径，失败抛断言；文件存在性和mtime使用离线替身。"""
        expected = ROOT / "target" / "quick-dev" / ("moli.exe" if os.name == "nt" else "moli")
        with patch.dict(os.environ, {}, clear=True), patch.object(Path, "exists", autospec=True, side_effect=lambda value: value == expected), patch.object(Path, "stat", return_value=types.SimpleNamespace(st_mtime=1)):
            self.assertEqual(self.smoke.moli_binary(), expected)

    def test_smoke_does_not_fall_back_to_release(self) -> None:
        """无参数；验证旧release文件不再成为fallback，失败抛断言；不读真实文件。"""
        with patch.dict(os.environ, {}, clear=True), patch.object(Path, "exists", autospec=True, side_effect=lambda value: "release" in value.parts):
            with self.assertRaisesRegex(RuntimeError, "missing dev Moli CLI"):
                self.smoke.moli_binary()

    def test_frontend_and_webdriver_use_dev_cli(self) -> None:
        """无参数；验证两个共享定位器使用开发产物，失败抛断言；不运行浏览器。"""
        expected = ROOT / "target" / "quick-dev" / ("moli.exe" if os.name == "nt" else "moli")
        for module in (self.frontend, self.webdriver):
            with patch.dict(os.environ, {}, clear=True), patch.object(Path, "exists", autospec=True, side_effect=lambda value: value == expected), patch.object(Path, "is_file", autospec=True, side_effect=lambda value: value == expected), patch.object(Path, "stat", return_value=types.SimpleNamespace(st_mtime=1)):
                self.assertEqual(module.moli_binary(), expected)

    def test_bindgen_builds_dev_when_missing(self) -> None:
        """无参数；验证缺失时的真实构建请求为开发CLI，失败抛断言；构建进程用替身捕获。"""
        binary = ROOT / "target" / "quick-dev" / "fixture-moli"
        with patch.object(self.bindgen, "run") as run, patch.object(Path, "exists", side_effect=[False, True]):
            self.assertEqual(self.bindgen.ensure_moli(binary, True), binary.resolve())
        run.assert_called_once()
        command = run.call_args.args[0]
        self.assertNotIn("--release", command)
        self.assertEqual(command[command.index("--profile") + 1], "quick-dev")
        self.assertIn("protocol-server,raster-pdf", command)

    def test_perf_defaults_and_overrides(self) -> None:
        """无参数；验证三个性能工具默认值与覆盖值，失败抛断言；不启动工具。"""
        expected = str(ROOT / "target" / "quick-dev" / ("moli.exe" if os.name == "nt" else "moli"))
        for module, name in zip(self.perf, ("resolve_moli_bin", "resolve_moli_bin", "default_moli_bin")):
            with patch.dict(os.environ, {}, clear=True):
                self.assertEqual(getattr(module, name)(), expected)
            with patch.dict(os.environ, {"MOLI_BIN": "custom-dev-cli"}, clear=True):
                self.assertEqual(getattr(module, name)(), "custom-dev-cli")

    def test_webmcp_default_and_explicit_dev_reach_file_validation(self) -> None:
        """无参数；验证默认/显式dev定位并保留缺文件错误，失败抛断言；在网络与临时目录创建前退出。"""
        for override in (None, str(ROOT / "target" / "debug" / "custom-moli")):
            seen = []
            args = argparse.Namespace(cdp_endpoint=None, moli_bin=override)
            with patch.object(Path, "is_file", autospec=True, side_effect=lambda value: seen.append(value) or False):
                with self.assertRaisesRegex(self.webmcp.DemoError, "Build the dev CLI first"):
                    with self.webmcp.moli_server(args):
                        self.fail("missing binary must fail before startup")
            expected = Path(override).resolve() if override else (ROOT / "target" / "quick-dev" / ("moli.exe" if sys.platform == "win32" else "moli")).resolve()
            self.assertEqual(seen, [expected])


if __name__ == "__main__":
    unittest.main()
