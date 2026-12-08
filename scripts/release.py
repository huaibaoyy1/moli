#!/usr/bin/env python3
"""构建并打包供语言绑定加载的Core动态库；参数见CLI，失败返回非零，不启动页面。"""

from __future__ import annotations

import argparse
import ctypes
import os
import re
import shlex
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile
from pathlib import Path
from typing import Sequence


REPO_ROOT = Path(__file__).resolve().parent.parent
MANIFEST_PATH = REPO_ROOT / "moli-embed" / "Cargo.toml"
ABI_VERSION = 2
ABI_EXPORTS = ("moli_abi_version", "moli_engine_new", "moli_engine_submit", "moli_buffer_free")
SEMVER_PATTERN = re.compile(
    r"^(0|[1-9][0-9]*)\."
    r"(0|[1-9][0-9]*)\."
    r"(0|[1-9][0-9]*)"
    r"(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$"
)
TARGET_PATTERN = re.compile(r"^[A-Za-z0-9_.-]+$")


class ReleaseError(RuntimeError):
    """发布前置条件或命令失败；异常携带原因，调用方必须返回非零。"""


def display_command(command: Sequence[str]) -> str:
    """将命令参数渲染为日志字符串；返回文本，无副作用，不用于shell执行。"""
    return shlex.join(str(part) for part in command)


def run_checked(
    command: Sequence[str], *, capture_output: bool = False
) -> subprocess.CompletedProcess[str]:
    """在仓库执行参数数组；返回成功结果，缺命令或非零退出抛ReleaseError，不经过shell。"""
    rendered = display_command(command)
    print(f"+ {rendered}", flush=True)
    try:
        return subprocess.run(
            [str(part) for part in command],
            cwd=REPO_ROOT,
            check=True,
            text=True,
            stdout=subprocess.PIPE if capture_output else None,
            stderr=subprocess.PIPE if capture_output else None,
        )
    except FileNotFoundError as error:
        raise ReleaseError(f"command not found: {command[0]}") from error
    except subprocess.CalledProcessError as error:
        if error.stdout:
            print(error.stdout, end="", file=sys.stderr)
        if error.stderr:
            print(error.stderr, end="", file=sys.stderr)
        raise ReleaseError(
            f"command failed with exit code {error.returncode}: {rendered}"
        ) from error


def normalize_version(raw_version: str) -> str:
    """校验输入版本并去掉v前缀；返回SemVer，无效输入抛ReleaseError，禁止路径字符。"""
    version = raw_version.removeprefix("v")
    if not SEMVER_PATTERN.fullmatch(version):
        raise ReleaseError(f"invalid semantic version: {raw_version}")
    return version


def manifest_version() -> str:
    """读取Core manifest版本；无参数，返回字符串，缺字段抛ReleaseError，IO错误向上传递。"""
    with MANIFEST_PATH.open("rb") as manifest_file:
        manifest = tomllib.load(manifest_file)
    try:
        value = manifest["package"]["version"]
    except (KeyError, TypeError) as error:
        raise ReleaseError(f"package.version is missing from {MANIFEST_PATH}") from error
    if not isinstance(value, str):
        raise ReleaseError(f"package.version in {MANIFEST_PATH} is not a string")
    return value


def rust_host_target() -> str:
    """读取本机Rust三元组；无参数，返回受限字符串，命令或解析失败抛ReleaseError，不交叉打包。"""
    output = run_checked(["rustc", "-vV"], capture_output=True).stdout
    for line in output.splitlines():
        if line.startswith("host: "):
            target = line.removeprefix("host: ").strip()
            if not TARGET_PATTERN.fullmatch(target):
                break
            return target
    raise ReleaseError("could not determine the Rust host target from `rustc -vV`")


def resolve_repo_path(raw_path: str) -> Path:
    """将输入路径相对仓库解析；返回绝对Path，文件系统错误向上传递，不创建文件。"""
    path = Path(raw_path).expanduser()
    if not path.is_absolute():
        path = REPO_ROOT / path
    return path.resolve()


def default_binary_path(target: str) -> Path:
    """按本机target返回动态库路径；参数为Rust三元组，不检查存在性，不支持未知平台。"""
    target_dir = resolve_repo_path(os.environ.get("CARGO_TARGET_DIR", "target"))
    return target_dir / "release" / library_name(target)


def library_name(target: str) -> str:
    """由Rust目标返回Core库名；未知平台抛ReleaseError，只接受受支持本机平台。"""
    if "-windows-" in target:
        return "huaibao.dll"
    if target.endswith("-apple-darwin"):
        return "libhuaibao.dylib"
    if "-linux-" in target:
        return "libhuaibao.so"
    raise ReleaseError(f"unsupported release target: {target}")


def build_release() -> None:
    """无参数，仅构建Core发布库；成功无返回，Cargo失败抛ReleaseError，不构建CLI。"""
    command = ["cargo", "build", "--locked", "--release", "--package", "moli-embed"]
    run_checked(command)


def find_strip_tool(target: str) -> str:
    """按target查找STRIP或平台工具；返回可执行路径，全部缺失抛ReleaseError，不跳过strip。"""
    configured = os.environ.get("STRIP")
    candidates = [configured] if configured else []
    if "-windows-" in target:
        candidates.append("llvm-strip")
        if program_files := os.environ.get("ProgramFiles"):
            llvm_strip = Path(program_files) / "LLVM" / "bin" / "llvm-strip.exe"
            candidates.append(str(llvm_strip))
        candidates.append("strip")
    else:
        candidates.append("strip")

    for candidate in candidates:
        if not candidate:
            continue
        resolved = shutil.which(candidate)
        if resolved:
            return resolved
        candidate_path = Path(candidate)
        if candidate_path.is_file():
            return str(candidate_path.resolve())

    names = ", ".join(candidates)
    raise ReleaseError(f"no compatible strip tool found (tried: {names})")


def strip_and_sign(binary: Path, target: str) -> tuple[int, int]:
    """裁剪staging库并修复macOS签名；返回前后字节数，命令失败抛ReleaseError，不修改原始库。"""
    before = binary.stat().st_size
    run_checked([find_strip_tool(target), str(binary)])

    if target.endswith("-apple-darwin"):
        # strip会使Mach-O旧签名失效，必须重新签名并校验后才能发布。
        run_checked(["codesign", "--force", "--sign", "-", str(binary)])
        run_checked(["codesign", "--verify", "--strict", str(binary)])

    after = binary.stat().st_size
    return before, after


def verify_library(binary: Path) -> int:
    """加载本机库并校验四个导出及ABI；返回ABI号，加载/符号/版本失败抛ReleaseError，不创建引擎。"""
    try:
        library = ctypes.CDLL(str(binary))
        for name in ABI_EXPORTS:
            getattr(library, name)
        library.moli_abi_version.argtypes = []
        library.moli_abi_version.restype = ctypes.c_uint32
        version = library.moli_abi_version()
    except (OSError, AttributeError) as error:
        raise ReleaseError(f"cannot load Core ABI exports from {binary}: {error}") from error
    if version != ABI_VERSION:
        raise ReleaseError(f"Core ABI mismatch: expected {ABI_VERSION}, got {version}")
    return version


def copy_release_materials(package_dir: Path) -> None:
    """复制许可、ABI头与说明到打包目录；成功无返回，缺材料抛ReleaseError，复制失败向上传递。"""
    files = [
        REPO_ROOT / "README.md",
        REPO_ROOT / "docs" / "RELEASING.md",
        REPO_ROOT / "LICENSE-APACHE",
        REPO_ROOT / "LICENSE-MIT",
        REPO_ROOT / "license-metadata.json",
        REPO_ROOT / "moli-embed" / "include" / "moli.h",
    ]

    for source in files:
        if not source.is_file():
            raise ReleaseError(f"required release file is missing: {source}")
        shutil.copy2(source, package_dir / source.name)

    licenses_dir = REPO_ROOT / "licenses"
    if not licenses_dir.is_dir():
        raise ReleaseError(f"required license directory is missing: {licenses_dir}")
    shutil.copytree(licenses_dir, package_dir / licenses_dir.name)


def write_archive(
    package_dir: Path, archive_path: Path, package_name: str, target: str
) -> None:
    """按target写ZIP或tar.gz；参数为staging/归档/包名/target，无返回，IO错误向上传递。"""
    if "-windows-" in target:
        with zipfile.ZipFile(
            archive_path,
            mode="w",
            compression=zipfile.ZIP_DEFLATED,
            compresslevel=9,
        ) as archive:
            for source in sorted(package_dir.rglob("*")):
                if source.is_file():
                    relative = source.relative_to(package_dir).as_posix()
                    archive.write(source, arcname=f"{package_name}/{relative}")
        return

    with tarfile.open(
        archive_path,
        mode="w:gz",
        format=tarfile.PAX_FORMAT,
        compresslevel=9,
    ) as archive:
        archive.add(package_dir, arcname=package_name, recursive=True)


def verify_archive(archive_path: Path, expected_files: Sequence[str], target: str) -> None:
    """检查归档完整性及必需文件；参数为归档、成员名、target，失败抛ReleaseError，不解包执行。"""
    if "-windows-" in target:
        with zipfile.ZipFile(archive_path, mode="r") as archive:
            bad_member = archive.testzip()
            if bad_member:
                raise ReleaseError(
                    f"archive verification failed for ZIP member: {bad_member}"
                )
            members = set(archive.namelist())
    else:
        with tarfile.open(archive_path, mode="r:gz") as archive:
            members = set(archive.getnames())

    missing = set(expected_files) - members
    if missing:
        raise ReleaseError(
            f"archive verification failed: missing {sorted(missing)} in {archive_path.name}"
        )


def package_release(
    *, version: str, target: str, binary: Path, output_dir: Path
) -> tuple[Path, int, int]:
    """打包本机Core库；参数为已验证版本/target/库/输出目录，返回归档和大小；失败不发布半成品。"""
    package_name = f"huaibao-v{version}-{target}"
    extension = ".zip" if "-windows-" in target else ".tar.gz"
    archive_path = output_dir / f"huaibao-{target}{extension}"

    output_dir.mkdir(parents=True, exist_ok=True)
    if archive_path.exists():
        raise ReleaseError(f"release output already exists: {archive_path}")

    with tempfile.TemporaryDirectory(prefix=".huaibao-release-", dir=output_dir) as raw:
        staging_dir = Path(raw)
        package_dir = staging_dir / package_name
        package_dir.mkdir()

        packaged_binary_name = library_name(target)
        packaged_binary = package_dir / packaged_binary_name
        shutil.copy2(binary, packaged_binary)
        original_size, stripped_size = strip_and_sign(packaged_binary, target)
        # 在子进程加载，避免Windows锁住staging DLL，且不初始化V8或创建引擎。
        run_checked([sys.executable, str(Path(__file__).resolve()), "--verify-library", str(packaged_binary)])

        copy_release_materials(package_dir)
        (package_dir / "VERSION").write_text(f"{version}\n", encoding="utf-8")
        (package_dir / "ABI_VERSION").write_text(f"{ABI_VERSION}\n", encoding="utf-8")

        staged_archive = staging_dir / archive_path.name
        write_archive(package_dir, staged_archive, package_name, target)
        verify_archive(
            staged_archive,
            [f"{package_name}/{name}" for name in (packaged_binary_name, "moli.h", "VERSION", "ABI_VERSION", "LICENSE-APACHE", "LICENSE-MIT", "license-metadata.json")],
            target,
        )

        staged_archive.rename(archive_path)

    return archive_path, original_size, stripped_size


def parse_args() -> argparse.Namespace:
    """解析打包或ABI探针参数；返回Namespace，参数错误退出2，二者不能混用。"""
    parser = argparse.ArgumentParser(description=__doc__)
    operation = parser.add_mutually_exclusive_group(required=True)
    operation.add_argument("--version", help="Core package version, with optional v")
    operation.add_argument("--verify-library", metavar="PATH", help="verify a native Core library's exports and ABI without creating an engine")
    parser.add_argument(
        "--output-dir",
        default="dist",
        help="artifact output directory relative to the repository (default: dist)",
    )
    parser.add_argument(
        "--library",
        help="prebuilt Core dynamic library path (default: target/release/platform library)",
    )
    parser.add_argument(
        "--skip-build",
        action="store_true",
        help="package an existing Core library without running cargo build",
    )
    parser.add_argument(
        "--expected-target",
        help="fail unless the native rustc host target matches this value",
    )
    return parser.parse_args()


def main() -> int:
    """CLI入口；无参数，成功返回0、发布校验失败返回1；仅ABI探针加载库，不启动引擎。"""
    args = parse_args()
    try:
        if args.verify_library:
            abi = verify_library(resolve_repo_path(args.verify_library))
            print(f"Verified Core ABI: {abi}")
            return 0
        version = normalize_version(args.version)
        declared_version = manifest_version()
        if version != declared_version:
            raise ReleaseError(
                f"requested version {version} does not match "
                f"moli-embed/Cargo.toml ({declared_version})"
            )

        target = rust_host_target()
        if args.expected_target and target != args.expected_target:
            raise ReleaseError(
                f"expected Rust host target {args.expected_target}, got {target}"
            )

        if not args.skip_build:
            build_release()

        binary = (
            resolve_repo_path(args.library)
            if args.library
            else default_binary_path(target)
        )
        if not binary.is_file():
            raise ReleaseError(f"release Core library not found: {binary}")

        output_dir = resolve_repo_path(args.output_dir)
        archive, before, after = package_release(
            version=version,
            target=target,
            binary=binary,
            output_dir=output_dir,
        )

        print(f"Packaged target: {target}")
        print(f"Staged Core library: {before:,} -> {after:,} bytes after strip")
        print(f"Created: {archive}")
        return 0
    except ReleaseError as error:
        print(f"release error: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
