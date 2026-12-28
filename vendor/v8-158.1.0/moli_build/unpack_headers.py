"""校验固定源码树后才写入头文件，忽略Gitiles动态打包时间与压缩差异；只使用Python标准库。"""

import hashlib
import io
from pathlib import Path, PurePosixPath
import shutil
import sys
import tarfile


def inspect_tar(archive):
    """archive为打开的tar；返回规范SHA256与文件映射；路径越界、链接或重复文件抛ValueError，不写磁盘。"""
    files = {}
    for member in archive.getmembers():
        path = PurePosixPath(member.name)
        if path.is_absolute() or ".." in path.parts or "\\" in member.name or ":" in member.name:
            raise ValueError("invalid header archive path")
        if member.isdir():
            continue
        name = path.as_posix()
        if not member.isfile() or name == "." or name in files:
            raise ValueError("header archive must contain unique regular files")
        files[name] = member
    digest = hashlib.sha256()
    # 只绑定路径和正文，跳过mtime、owner和tar排序；单文件流式读取，避免把整棵头文件树放入内存。
    for name, member in sorted(files.items()):
        content = hashlib.sha256()
        with archive.extractfile(member) as source:
            for block in iter(lambda: source.read(65536), b""):
                content.update(block)
        digest.update(name.encode("utf-8") + b"\0" + content.hexdigest().encode("ascii") + b"\0")
    return digest.hexdigest(), files


def unpack(source, destination, expected):
    """source为tar路径，destination为缓存目录，expected为源码树摘要；返回空；校验不符或IO错误抛出，校验前不创建任何头文件。"""
    with tarfile.open(source, "r:*") as archive:
        digest, files = inspect_tar(archive)
        if digest != expected:
            raise ValueError("libc++ source tree SHA256 mismatch: " + digest)
        for name, member in files.items():
            target = Path(destination).joinpath(*PurePosixPath(name).parts)
            target.parent.mkdir(parents=True, exist_ok=True)
            with archive.extractfile(member) as reader, target.open("wb") as writer:
                shutil.copyfileobj(reader, writer, 65536)
        print("Verified libc++ source tree", digest, "files", len(files))


def self_test():
    """无参数；返回空，失败抛断言；只用内存tar覆盖打包差异、正文变化、越界、链接和重复文件，不写磁盘。"""
    def inspect(entries):
        """entries为名称/正文/mtime/类型元组；返回规范摘要；非法条目沿inspect_tar抛错，只构造内存对象。"""
        data = io.BytesIO()
        with tarfile.open(fileobj=data, mode="w") as archive:
            for name, body, mtime, kind in entries:
                member = tarfile.TarInfo(name)
                member.mtime, member.type, member.size = mtime, kind, len(body)
                member.uid, member.gid, member.mode = mtime, mtime, 0o600 + mtime % 8
                archive.addfile(member, io.BytesIO(body) if member.isfile() else None)
        data.seek(0)
        with tarfile.open(fileobj=data, mode="r:") as archive:
            return inspect_tar(archive)[0]

    first = [("a", b"one", 1, tarfile.REGTYPE), ("dir/b", b"two", 2, tarfile.REGTYPE)]
    second = [("dir/b", b"two", 9, tarfile.REGTYPE), ("a", b"one", 10, tarfile.REGTYPE)]
    assert inspect(first) == inspect(second)
    assert inspect(first) != inspect([("a", b"changed", 1, tarfile.REGTYPE)])
    for invalid in [[("../escape", b"", 0, tarfile.REGTYPE)], [("/escape", b"", 0, tarfile.REGTYPE)], [("C:/escape", b"", 0, tarfile.REGTYPE)], [("link", b"", 0, tarfile.SYMTYPE)], [("link", b"", 0, tarfile.LNKTYPE)], [first[0], first[0]]]:
        try:
            inspect(invalid)
        except ValueError:
            pass
        else:
            raise AssertionError("unsafe archive accepted")
    print("PASS: stable source digest, changed content, traversal, links, duplicate files; no disk writes")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    elif len(sys.argv) == 4:
        unpack(*sys.argv[1:])
    else:
        raise SystemExit("usage: unpack_headers.py <archive> <destination> <source-sha256> | --self-test")
