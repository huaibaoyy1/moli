"""发布契约回归；参数由unittest接收，失败返回非零，不执行Cargo、strip或创建Core引擎。"""

from __future__ import annotations

import contextlib
import ctypes
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

import release


class ReleaseTests(unittest.TestCase):
    """只验证发布库契约；无外部服务或构建依赖，真实平台加载需另行验收。"""

    def test_library_names_and_target_directory(self):
        """检查平台库名和自定义target目录；无参数/返回，失败抛AssertionError，不访问动态库。"""
        cases = {"x86_64-pc-windows-msvc": "huaibao.dll", "aarch64-apple-darwin": "libhuaibao.dylib", "aarch64-unknown-linux-gnu": "libhuaibao.so"}
        with patch.dict(release.os.environ, {"CARGO_TARGET_DIR": "target/custom"}):
            for target, name in cases.items():
                self.assertEqual(release.library_name(target), name)
                self.assertEqual(release.default_binary_path(target), release.REPO_ROOT / "target/custom/release" / name)
        with self.assertRaises(release.ReleaseError):
            release.library_name("wasm32-unknown-unknown")

    def test_build_only_embed(self):
        """检查Cargo仅构建Core；无参数/返回，失败抛AssertionError，不真正执行构建。"""
        with patch.object(release, "run_checked") as run:
            release.build_release()
        run.assert_called_once_with(["cargo", "build", "--locked", "--release", "--package", "moli-embed"])

    def test_version_and_manifest(self):
        """检查版本来源与输入边界；无参数/返回，失败抛AssertionError，不使用CLI版本。"""
        self.assertEqual(release.MANIFEST_PATH, release.REPO_ROOT / "moli-embed/Cargo.toml")
        self.assertEqual(release.normalize_version("v0.1.0-rc.1"), "0.1.0-rc.1")
        self.assertTrue(release.SEMVER_PATTERN.fullmatch(release.manifest_version()))
        for version in ("../1.0.0", "01.0.0", "1.0", "1.0.0\n"):
            with self.assertRaises(release.ReleaseError):
                release.normalize_version(version)

    def test_abi_exports_and_version(self):
        """检查ABI探针不创建引擎；无参数/返回，失败抛AssertionError，仅mock加载。"""
        library = SimpleNamespace(**{name: Mock() for name in release.ABI_EXPORTS})
        library.moli_abi_version.return_value = release.ABI_VERSION
        with patch.object(ctypes, "CDLL", return_value=library):
            self.assertEqual(release.verify_library(Path("core.dll")), release.ABI_VERSION)
        self.assertEqual(library.moli_abi_version.argtypes, [])
        self.assertEqual(library.moli_abi_version.restype, ctypes.c_uint32)
        library.moli_engine_new.assert_not_called()
        library.moli_engine_submit.assert_not_called()
        self.assertEqual(release.ABI_VERSION, 2)
        self.assertEqual(release.ABI_EXPORTS, ("moli_abi_version", "moli_engine_new", "moli_engine_submit", "moli_buffer_free"))

    def test_bad_abi_or_exports_fail(self):
        """检查加载、缺符号、错误ABI均阻止发布；无参数/返回，失败抛AssertionError，无真实加载。"""
        libraries = [SimpleNamespace(), *[SimpleNamespace(**{name: Mock(return_value=version) for name in release.ABI_EXPORTS}) for version in (1, 99)]]
        for library in libraries:
            with patch.object(ctypes, "CDLL", return_value=library), self.assertRaises(release.ReleaseError):
                release.verify_library(Path("core.dll"))
        with patch.object(ctypes, "CDLL", side_effect=OSError("invalid image")), self.assertRaises(release.ReleaseError):
            release.verify_library(Path("core.dll"))

    def test_mac_strip_and_sign_are_mandatory(self):
        """检查strip后签名及验证顺序；无参数/返回，失败抛AssertionError，不执行原生命令。"""
        with tempfile.TemporaryDirectory() as raw:
            binary = Path(raw) / "libhuaibao.dylib"
            binary.write_bytes(b"fixture")
            with patch.object(release, "find_strip_tool", return_value="strip"), patch.object(release, "run_checked") as run:
                self.assertEqual(release.strip_and_sign(binary, "aarch64-apple-darwin"), (7, 7))
                self.assertEqual([call.args[0][0] for call in run.call_args_list], ["strip", "codesign", "codesign"])
            with patch.object(release, "find_strip_tool", return_value="strip"), patch.object(release, "run_checked", side_effect=release.ReleaseError("sign failed")), self.assertRaises(release.ReleaseError):
                release.strip_and_sign(binary, "aarch64-apple-darwin")

    def test_archives_contain_library_header_and_licenses(self):
        """检查三平台归档契约；无参数/返回，失败抛AssertionError，mock原生校验但真实创建归档。"""
        for target in ("x86_64-pc-windows-msvc", "aarch64-apple-darwin", "x86_64-unknown-linux-gnu"):
            with self.subTest(target=target), tempfile.TemporaryDirectory() as raw:
                root = Path(raw)
                binary = root / release.library_name(target)
                binary.write_bytes(b"fixture")
                with patch.object(release, "strip_and_sign", return_value=(7, 7)), patch.object(release, "run_checked") as run:
                    archive, before, after = release.package_release(version="0.1.0", target=target, binary=binary, output_dir=root / "dist")
                self.assertEqual((before, after), (7, 7))
                command = run.call_args.args[0]
                self.assertEqual(command[2], "--verify-library")
                self.assertNotIn("--version", command)
                extension = ".zip" if "windows" in target else ".tar.gz"
                self.assertEqual(archive.name, f"huaibao-{target}{extension}")
                package = f"huaibao-v0.1.0-{target}"
                release.verify_archive(archive, [f"{package}/{name}" for name in (binary.name, "moli.h", "ABI_VERSION", "VERSION", "LICENSE-MIT", "LICENSE-APACHE")], target)
                self.assertEqual(binary.read_bytes(), b"fixture")
                with self.assertRaises(release.ReleaseError):
                    release.verify_archive(archive, [f"{package}/moli.exe"], target)
                with self.assertRaises(release.ReleaseError):
                    release.package_release(version="0.1.0", target=target, binary=binary, output_dir=root / "dist")

    def test_failed_verification_does_not_publish(self):
        """检查ABI失败无归档残留；无参数/返回，失败抛AssertionError，不执行原生命令。"""
        with tempfile.TemporaryDirectory() as raw:
            root = Path(raw)
            binary = root / "huaibao.dll"
            binary.write_bytes(b"fixture")
            with patch.object(release, "strip_and_sign", return_value=(7, 7)), patch.object(release, "run_checked", side_effect=release.ReleaseError("bad ABI")), self.assertRaises(release.ReleaseError):
                release.package_release(version="0.1.0", target="x86_64-pc-windows-msvc", binary=binary, output_dir=root / "dist")
            self.assertEqual(list((root / "dist").iterdir()), [])

    def test_missing_license_material_fails(self):
        """检查许可缺失直接失败；无参数/返回，失败抛AssertionError，不忽略许可错误。"""
        with tempfile.TemporaryDirectory() as raw, patch.object(release, "REPO_ROOT", Path(raw)), self.assertRaises(release.ReleaseError):
            release.copy_release_materials(Path(raw))

    def test_command_failure_propagates(self):
        """检查原生命令错误传递；无参数/返回，失败抛AssertionError，不真正启动命令。"""
        with contextlib.redirect_stdout(io.StringIO()), patch.object(release.subprocess, "run", side_effect=subprocess.CalledProcessError(9, ["strip"])), self.assertRaises(release.ReleaseError):
            release.run_checked(["strip"])

    def test_main_rejects_version_and_target_before_build(self):
        """检查错误版本/目标不触发构建；无参数/返回，失败抛AssertionError，不启动子进程。"""
        args = SimpleNamespace(verify_library=None, version="0.1.0", expected_target="aarch64-pc-windows-msvc", skip_build=False)
        with contextlib.redirect_stderr(io.StringIO()), patch.object(release, "parse_args", return_value=args), patch.object(release, "manifest_version", return_value="0.2.0"), patch.object(release, "build_release") as build:
            self.assertEqual(release.main(), 1)
            build.assert_not_called()
        with contextlib.redirect_stderr(io.StringIO()), patch.object(release, "parse_args", return_value=args), patch.object(release, "manifest_version", return_value="0.1.0"), patch.object(release, "rust_host_target", return_value="x86_64-pc-windows-msvc"), patch.object(release, "build_release") as build:
            self.assertEqual(release.main(), 1)
            build.assert_not_called()

    def test_verify_cli_never_builds(self):
        """检查ABI入口独立于发布版本；无参数/返回，失败抛AssertionError，仅mock库校验。"""
        with contextlib.redirect_stdout(io.StringIO()), patch.object(sys, "argv", ["release.py", "--verify-library", "core.dll"]), patch.object(release, "verify_library", return_value=release.ABI_VERSION), patch.object(release, "build_release") as build:
            self.assertEqual(release.main(), 0)
            build.assert_not_called()

    def test_workflow_uploads_huaibao_core_and_node(self):
        """检查发布工作流与产物名；无参数和返回值，静态断言失败时抛错。"""
        workflows = release.REPO_ROOT / ".github/workflows"
        self.assertEqual({path.name for path in workflows.iterdir() if path.suffix in {".yml", ".yaml"}}, {"build-core.yml"})
        workflow = (workflows / "build-core.yml").read_text(encoding="utf-8")
        self.assertIn("cargo build --locked --release -p moli-embed", workflow)
        self.assertIn("name: huaibao-node-${{ matrix.platform }}-${{ matrix.arch }}", workflow)
        self.assertIn("core: huaibao.dll", workflow)
        self.assertEqual(workflow.count("core: libhuaibao.so"), 2)
        upload = workflow.split("actions/upload-artifact@", 1)[1]
        self.assertIn("bindings/node/release/build/huaibao.node", upload)
        self.assertIn("bindings/node/release/build/${{ matrix.core }}", upload)
        self.assertNotIn(".exe", upload)

    def test_readmes_use_bindings_and_installers_are_retired(self):
        """检查六语言当前入口不再下载CLI；无参数/返回，失败抛AssertionError，只静态读取文档。"""
        paths = ["README.md", *[f"docs/README.{language}.md" for language in ("zh-CN", "ja", "fr", "es", "de")]]
        example_path = "Huaibao/examples/page-options/node-release.mjs"
        example = (release.REPO_ROOT / example_path).read_text(encoding="utf-8")
        self.assertIn('from "../../../bindings/node/release/index.js"', example)
        self.assertIn("await browser.close()", example)
        for path in paths:
            with self.subTest(path=path):
                content = (release.REPO_ROOT / path).read_text(encoding="utf-8")
                self.assertNotIn("moli-installer", content)
                self.assertNotIn("releases/latest/download", content)
                self.assertIn("cargo build --locked --release -p moli-embed", content)
                self.assertIn("cargo build --locked --profile quick-dev -p moli --features protocol-server,raster-pdf", content)
                self.assertIn(example_path, content)
                for library in ("huaibao.dll", "libhuaibao.so", "libhuaibao.dylib"):
                    self.assertIn(library, content)
        self.assertFalse((release.REPO_ROOT / "scripts/install.sh").exists())
        self.assertFalse((release.REPO_ROOT / "scripts/install.ps1").exists())

    def test_cli_skills_are_dev_only(self):
        """检查CLI skill仅指向源码dev构建；无参数/返回，失败抛AssertionError，不执行skill流程。"""
        for name in ("moli-webfetch", "moli-websearch", "moli-cdp-server"):
            content = (release.REPO_ROOT / "skills" / name / "SKILL.md").read_text(encoding="utf-8")
            self.assertIn("Development-only CLI tool.", content)
            self.assertIn("cargo build --locked --profile quick-dev -p moli --features protocol-server,raster-pdf", content)
            self.assertIn("Huaibao/RELEASE_RESOURCE_USAGE.md", content)
            self.assertNotIn("moli-installer", content)
            self.assertNotIn("latest prebuilt release", content)


if __name__ == "__main__":
    unittest.main()
