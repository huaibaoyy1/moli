from __future__ import annotations

import asyncio
import json
import re
import time
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any

from .chrome_dcl import _recv_command_response
from .sampling import _process_tree, snapshot_resources

HEADER_RE = re.compile(r"^[0-9a-fA-F]+-[0-9a-fA-F]+\s+")
SMAPS_KEYS = ("Size", "Rss", "Pss", "Anonymous", "Private_Dirty", "Shared_Clean")


def mib(value: int | float | None) -> float | None:
    """将 value 字节数换成 MiB，返回浮点数或 None；纯换算，无预期异常。"""
    if value is None:
        return None
    return value / 1024 / 1024


def mapping_category(path: str) -> str:
    """按 path 映射名返回归因类别；保留历史路径识别，仅分类而不加载文件。"""
    if not path:
        return "anonymous_unnamed"
    if path == "[heap]":
        return "heap"
    if path.startswith("[stack"):
        return "thread_stacks"
    if path.startswith("[anon:"):
        lower = path.lower()
        if "v8" in lower:
            return "anon_v8_named"
        return "anonymous_named"
    if path.startswith("[vdso") or path.startswith("[vvar") or path.startswith("[vsyscall"):
        return "kernel_virtual"
    if path.startswith("/dev/zero") or path.startswith("memfd:") or path.startswith("/memfd:"):
        return "anonymous_memfd"
    base = Path(path).name
    lower = path.lower()
    if path.endswith("/target/release/moli") or base == "moli":
        return "moli_binary"
    if "libv8" in lower or "rusty_v8" in lower:
        return "v8_shared_library"
    if path.startswith("/usr/lib") or path.startswith("/lib") or ".so" in base:
        return "shared_libraries"
    if path.startswith("/"):
        return "file_backed_other"
    return "special_other"


def bucket_name(size: int) -> str:
    """按 size 字节数返回固定大小区间；无 IO 或预期异常。"""
    if size < 64 * 1024:
        return "<64K"
    if size < 256 * 1024:
        return "64K-256K"
    if size < 1024 * 1024:
        return "256K-1M"
    if size < 4 * 1024 * 1024:
        return "1M-4M"
    if size < 16 * 1024 * 1024:
        return "4M-16M"
    if size < 64 * 1024 * 1024:
        return "16M-64M"
    if size < 1024 * 1024 * 1024:
        return "64M-1G"
    return ">=1G"


def smaps_summary(root_pid: int) -> dict[str, Any]:
    """读取 root_pid 进程树的 smaps 并返回聚合；忽略消失进程，保留解析容错。"""
    categories: dict[str, dict[str, int]] = defaultdict(lambda: {key: 0 for key in SMAPS_KEYS})
    top_mappings: list[dict[str, Any]] = []
    anonymous_histogram: dict[str, dict[str, int]] = defaultdict(
        lambda: {"count": 0, "size": 0, "rss": 0, "pss": 0}
    )
    mapping_count = 0
    anonymous_mapping_count = 0
    for pid in _process_tree(root_pid):
        try:
            lines = Path(f"/proc/{pid}/smaps").read_text(encoding="utf-8", errors="replace").splitlines()
        except OSError:
            continue
        current: dict[str, Any] | None = None
        for line in lines:
            if HEADER_RE.match(line):
                if current is not None:
                    record_mapping(current, categories, top_mappings, anonymous_histogram)
                    mapping_count += 1
                    if current["category"] == "anonymous_unnamed":
                        anonymous_mapping_count += 1
                parts = line.split(None, 5)
                start_s, end_s = parts[0].split("-", 1)
                path = parts[5] if len(parts) >= 6 else ""
                current = {
                    "pid": pid,
                    "range": parts[0],
                    "start": int(start_s, 16),
                    "end": int(end_s, 16),
                    "perms": parts[1] if len(parts) > 1 else "",
                    "offset": parts[2] if len(parts) > 2 else "",
                    "dev": parts[3] if len(parts) > 3 else "",
                    "inode": parts[4] if len(parts) > 4 else "",
                    "path": path,
                    "category": mapping_category(path),
                    **{key: 0 for key in SMAPS_KEYS},
                }
                continue
            if current is None or ":" not in line:
                continue
            key, raw = line.split(":", 1)
            if key not in SMAPS_KEYS:
                continue
            pieces = raw.split()
            if not pieces:
                continue
            try:
                current[key] = int(pieces[0]) * 1024
            except ValueError:
                pass
        if current is not None:
            record_mapping(current, categories, top_mappings, anonymous_histogram)
            mapping_count += 1
            if current["category"] == "anonymous_unnamed":
                anonymous_mapping_count += 1
    return {
        "categories": {name: dict(values) for name, values in sorted(categories.items())},
        "anonymous_histogram_by_vma_size": dict(sorted(anonymous_histogram.items())),
        "top_mappings": sorted(top_mappings, key=lambda row: row.get("Pss", 0), reverse=True)[:40],
        "mapping_count": mapping_count,
        "anonymous_mapping_count": anonymous_mapping_count,
    }


def record_mapping(
    row: dict[str, Any],
    categories: dict[str, dict[str, int]],
    top_mappings: list[dict[str, Any]],
    anonymous_histogram: dict[str, dict[str, int]],
) -> None:
    """将 row 映射累计到分类、头部列表及直方图；参数容器原地更新，无返回值。"""
    bucket = categories[row["category"]]
    for key in SMAPS_KEYS:
        bucket[key] += int(row.get(key) or 0)
    top_mappings.append(
        {
            key: row[key]
            for key in (
                "pid",
                "range",
                "start",
                "end",
                "perms",
                "offset",
                "inode",
                "path",
                "category",
                *SMAPS_KEYS,
            )
        }
    )
    if row["category"] == "anonymous_unnamed":
        size_bucket = bucket_name(int(row.get("Size") or 0))
        histogram = anonymous_histogram[size_bucket]
        histogram["count"] += 1
        histogram["size"] += int(row.get("Size") or 0)
        histogram["rss"] += int(row.get("Rss") or 0)
        histogram["pss"] += int(row.get("Pss") or 0)


def snapshot(label: str, root_pid: int, extra: dict[str, Any] | None = None) -> dict[str, Any]:
    """按 label 与 root_pid 采集资源和 smaps，返回含 extra 的快照；系统采样错误向上传递。"""
    resources = snapshot_resources(root_pid)
    result = {
        "label": label,
        "timestamp": time.time(),
        "resources": resources,
        "smaps": smaps_summary(root_pid),
    }
    if extra is not None:
        result["extra"] = extra
    print(
        f"SNAP {label}: rss={mib(resources.get('rss_bytes')):.1f}MiB "
        f"pss={mib(resources.get('pss_bytes')):.1f}MiB "
        f"threads={resources.get('thread_count')}",
        flush=True,
    )
    return result


def timeline_sample(
    label: str,
    root_pid: int,
    elapsed_ms: float,
    counter: dict[str, Any],
    include_smaps: bool,
    extra: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """按 elapsed_ms 和事件 counter 返回时间线采样；include_smaps 决定额外 IO，采样错误向上传递。"""
    resources = snapshot_resources(root_pid)
    result: dict[str, Any] = {
        "label": label,
        "elapsed_ms": elapsed_ms,
        "timestamp": time.time(),
        "rss_mib": round(mib(resources.get("rss_bytes")) or 0.0, 1),
        "pss_mib": round(mib(resources.get("pss_bytes")) or 0.0, 1),
        "thread_count": resources.get("thread_count"),
        "event_delta": serialize_counter(counter),
    }
    if include_smaps:
        summary = smaps_summary(root_pid)
        result["smaps_top_categories"] = compact_smaps_categories(summary)
        result["anonymous_histogram_by_vma_size"] = {
            name: {
                "count": values["count"],
                "pss_mib": round(values["pss"] / 1024 / 1024, 1),
                "rss_mib": round(values["rss"] / 1024 / 1024, 1),
                "size_mib": round(values["size"] / 1024 / 1024, 1),
            }
            for name, values in summary["anonymous_histogram_by_vma_size"].items()
        }
    if extra:
        result.update(extra)
    return result


def compact_heap_diagnostic(heap_result: dict[str, Any]) -> dict[str, Any]:
    """把 heap_result 压缩为 MiB 和上下文计数，返回诊断字典；保留错误信息，不触发采样。"""
    heap = heap_result.get("response", {}) if isinstance(heap_result, dict) else {}
    if not isinstance(heap, dict):
        heap = {}
    result: dict[str, Any] = {
        "elapsed_ms": heap_result.get("elapsed_ms") if isinstance(heap_result, dict) else None,
        "seen_count": heap_result.get("seen_count") if isinstance(heap_result, dict) else None,
        "used_mib": round(mib(heap.get("usedSize")) or 0.0, 1),
        "total_mib": round(mib(heap.get("totalSize")) or 0.0, 1),
        "physical_mib": round(mib(heap.get("totalPhysicalSize")) or 0.0, 1),
        "malloced_mib": round(mib(heap.get("mallocedMemory")) or 0.0, 1),
        "external_mib": round(mib(heap.get("externalMemory")) or 0.0, 1),
        "native_contexts": heap.get("numberOfNativeContexts"),
        "detached_contexts": heap.get("numberOfDetachedContexts"),
    }
    if isinstance(heap_result, dict) and heap_result.get("error"):
        result["error"] = heap_result.get("error")
    spaces = heap.get("heapSpaces")
    if isinstance(spaces, list):
        result["top_spaces"] = sorted(
            [
                {
                    "name": str(space.get("name")),
                    "used_mib": round(mib(space.get("usedSize")) or 0.0, 1),
                    "physical_mib": round(mib(space.get("physicalSize")) or 0.0, 1),
                    "size_mib": round(mib(space.get("size")) or 0.0, 1),
                }
                for space in spaces
                if isinstance(space, dict)
            ],
            key=lambda item: (item["physical_mib"], item["used_mib"]),
            reverse=True,
        )[:8]
    moli = heap.get("moli")
    if isinstance(moli, dict):
        result["moli_counters"] = moli
    return result


def compact_moli_diagnostic(diagnostics_result: dict[str, Any]) -> dict[str, Any]:
    """压缩 diagnostics_result 原生计数并返回字典；保留失败信息，不执行额外命令。"""
    response = diagnostics_result.get("response", {}) if isinstance(diagnostics_result, dict) else {}
    if not isinstance(response, dict):
        response = {}
    result: dict[str, Any] = {
        "elapsed_ms": diagnostics_result.get("elapsed_ms") if isinstance(diagnostics_result, dict) else None,
        "seen_count": diagnostics_result.get("seen_count") if isinstance(diagnostics_result, dict) else None,
        "response": response,
    }
    if isinstance(diagnostics_result, dict) and diagnostics_result.get("error"):
        result["error"] = diagnostics_result.get("error")
    return result


def compact_smaps_categories(summary: dict[str, Any]) -> list[dict[str, Any]]:
    """把 summary 分类转成精简列表；返回聚合展示数据，不重新读取进程。"""
    categories = []
    for name, values in summary["categories"].items():
        pss = values.get("Pss", 0)
        if not pss:
            continue
        categories.append(
            {
                "category": name,
                "pss_mib": round(pss / 1024 / 1024, 1),
                "rss_mib": round(values.get("Rss", 0) / 1024 / 1024, 1),
                "anonymous_mib": round(values.get("Anonymous", 0) / 1024 / 1024, 1),
            }
        )
    return sorted(categories, key=lambda item: item["pss_mib"], reverse=True)[:5]


def account_messages(counter: dict[str, Any], messages: list[dict[str, Any]]) -> None:
    """按 messages 原地累计 counter 事件及字节数；无返回值，不保留完整消息。"""
    for message in messages:
        method = message.get("method")
        if isinstance(method, str):
            counter["methods"][method] += 1
        params = message.get("params") if isinstance(message.get("params"), dict) else {}
        if method == "Network.responseReceived":
            resource_type = str(params.get("type"))
            counter["resource_types"][resource_type] += 1
            response = params.get("response") if isinstance(params.get("response"), dict) else {}
            url = response.get("url")
            if isinstance(url, str) and len(counter["urls_by_type"][resource_type]) < 12:
                counter["urls_by_type"][resource_type].append(url)
        elif method == "Network.loadingFinished":
            counter["loading_finished_count"] += 1
            encoded = params.get("encodedDataLength")
            if isinstance(encoded, (int, float)):
                counter["encoded_data_length_total"] += int(encoded)
        elif method == "Network.loadingFailed":
            counter["loading_failed_errors"][str(params.get("errorText"))] += 1


def new_counter() -> dict[str, Any]:
    """返回独立事件计数器；无参数、无 IO，各阶段不得共享可变计数器。"""
    return {
        "methods": Counter(),
        "resource_types": Counter(),
        "urls_by_type": defaultdict(list),
        "loading_failed_errors": Counter(),
        "loading_finished_count": 0,
        "encoded_data_length_total": 0,
    }


def serialize_counter(counter: dict[str, Any]) -> dict[str, Any]:
    """将 counter 的 Counter 容器转为可序列化字典并返回；不改变原始计数。"""
    return {
        "methods": dict(counter["methods"]),
        "resource_types": dict(counter["resource_types"]),
        "urls_by_type": {key: list(value) for key, value in counter["urls_by_type"].items()},
        "loading_failed_errors": dict(counter["loading_failed_errors"]),
        "loading_finished_count": counter["loading_finished_count"],
        "encoded_data_length_total": counter["encoded_data_length_total"],
    }


def is_dcl_event(message: dict[str, Any], session_id: str, frame_id: str | None) -> bool:
    """判断 message 是否属于 session_id/frame_id 的 DCL，返回布尔值；忽略其他事件。"""
    if message.get("sessionId") != session_id:
        return False
    if message.get("method") == "Page.domContentEventFired":
        return True
    if message.get("method") != "Page.lifecycleEvent":
        return False
    params = message.get("params") if isinstance(message.get("params"), dict) else {}
    if frame_id is not None and params.get("frameId") != frame_id:
        return False
    return params.get("name") in {"DOMContentLoaded", "domContentLoaded"}


async def recv_until_dcl(
    client: Any,
    session_id: str,
    frame_id: str | None,
    deadline: float,
    seen: list[dict[str, Any]],
    counter: dict[str, Any],
) -> int:
    """在 deadline 前接收指定会话及帧的 DCL并返回消息数；更新 counter，逾期抛 TimeoutError。"""
    message_count = 0
    account_messages(counter, seen)
    if any(is_dcl_event(message, session_id, frame_id) for message in seen):
        return len(seen)
    while True:
        remaining = deadline - time.perf_counter()
        if remaining <= 0:
            raise TimeoutError("timed out waiting for DCL")
        message = await asyncio.wait_for(client.recv(), timeout=remaining)
        message_count += 1
        account_messages(counter, [message])
        if is_dcl_event(message, session_id, frame_id):
            return message_count


async def drain_for(client: Any, seconds: float, counter: dict[str, Any]) -> int:
    """在 seconds 内接收 client 消息并更新 counter，返回数量；单次等待超时可继续，总时长有限。"""
    deadline = time.perf_counter() + seconds
    message_count = 0
    while True:
        remaining = deadline - time.perf_counter()
        if remaining <= 0:
            return message_count
        try:
            message = await asyncio.wait_for(client.recv(), timeout=min(0.1, remaining))
        except TimeoutError:
            continue
        message_count += 1
        account_messages(counter, [message])


async def drain_for_timeline(
    client: Any,
    seconds: float,
    counter: dict[str, Any],
    root_pid: int,
    interval: float,
    include_smaps: bool,
    *,
    session_id: str | None = None,
    include_runtime: bool = False,
    include_diagnostics: bool = False,
    command_deadline: float | None = None,
) -> tuple[int, list[dict[str, Any]]]:
    """按 interval 记录 seconds 内事件及内存，返回消息数和时间线；可选诊断受 command_deadline 约束。"""
    started = time.perf_counter()
    deadline = started + seconds
    next_sample = started
    message_count = 0
    samples: list[dict[str, Any]] = []
    slice_counter = new_counter()

    while True:
        now = time.perf_counter()
        if now >= next_sample:
            extra: dict[str, Any] = {}
            cdp_deadline = command_deadline if command_deadline is not None else time.perf_counter() + 5.0
            if include_runtime and session_id is not None:
                extra["runtime_heap"] = compact_heap_diagnostic(
                    await runtime_heap_usage(client, session_id, cdp_deadline, slice_counter)
                )
            if include_diagnostics:
                extra["moli_diagnostics"] = compact_moli_diagnostic(
                    await moli_diagnostics(client, cdp_deadline, slice_counter)
                )
            samples.append(
                timeline_sample(
                    "idle_timeline",
                    root_pid,
                    (now - started) * 1000.0,
                    slice_counter,
                    include_smaps,
                    extra,
                )
            )
            slice_counter = new_counter()
            next_sample = now + interval

        remaining = deadline - now
        if remaining <= 0:
            break
        timeout = min(0.05, remaining, max(0.001, next_sample - now))
        try:
            message = await asyncio.wait_for(client.recv(), timeout=timeout)
        except TimeoutError:
            continue
        message_count += 1
        account_messages(counter, [message])
        account_messages(slice_counter, [message])

    extra = {}
    cdp_deadline = command_deadline if command_deadline is not None else time.perf_counter() + 5.0
    if include_runtime and session_id is not None:
        extra["runtime_heap"] = compact_heap_diagnostic(
            await runtime_heap_usage(client, session_id, cdp_deadline, slice_counter)
        )
    if include_diagnostics:
        extra["moli_diagnostics"] = compact_moli_diagnostic(
            await moli_diagnostics(client, cdp_deadline, slice_counter)
        )
    samples.append(
        timeline_sample(
            "idle_timeline_final",
            root_pid,
            (time.perf_counter() - started) * 1000.0,
            slice_counter,
            include_smaps,
            extra,
        )
    )
    return message_count, samples


async def runtime_heap_usage(
    client: Any,
    session_id: str,
    deadline: float,
    counter: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """对 session_id 请求 V8 堆数据并返回诊断；deadline 限制等待，失败记录到 error。"""
    started = time.perf_counter()
    message_id = await client.send("Runtime.getHeapUsage", session_id=session_id)
    try:
        response, seen = await _recv_command_response(
            client,
            message_id,
            deadline=deadline,
            stage="Runtime.getHeapUsage",
        )
    except Exception as error:  # noqa: BLE001 - optional cross-engine diagnostic.
        return {
            "elapsed_ms": (time.perf_counter() - started) * 1000.0,
            "response": {},
            "seen_count": 0,
            "error": repr(error),
        }
    if counter is not None:
        account_messages(counter, seen)
    return {
        "elapsed_ms": (time.perf_counter() - started) * 1000.0,
        "response": response.get("result", {}),
        "seen_count": len(seen),
    }


async def target_infos(
    client: Any,
    deadline: float,
    counter: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """在 deadline 内请求 client 目标列表并返回数量摘要；可更新 counter，失败保留 error。"""
    started = time.perf_counter()
    message_id = await client.send("Target.getTargets")
    try:
        response, seen = await _recv_command_response(
            client,
            message_id,
            deadline=deadline,
            stage="Target.getTargets",
        )
    except Exception as error:  # noqa: BLE001 - optional diagnostic.
        return {
            "elapsed_ms": (time.perf_counter() - started) * 1000.0,
            "targetInfos": [],
            "targetCount": 0,
            "attachedCount": 0,
            "pageCount": 0,
            "seen_count": 0,
            "error": repr(error),
        }
    if counter is not None:
        account_messages(counter, seen)
    infos = response.get("result", {}).get("targetInfos", [])
    if not isinstance(infos, list):
        infos = []
    return {
        "elapsed_ms": (time.perf_counter() - started) * 1000.0,
        "targetInfos": infos,
        "targetCount": len(infos),
        "attachedCount": sum(1 for info in infos if isinstance(info, dict) and info.get("attached")),
        "pageCount": sum(1 for info in infos if isinstance(info, dict) and info.get("type") == "page"),
        "seen_count": len(seen),
    }


async def heap_profiler_collect_garbage(
    client: Any,
    session_id: str,
    deadline: float,
    repeat: int,
    counter: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """对 session_id 重复 repeat 次 GC并返回结果；累计 counter，命令错误及超时向上传递。"""
    started = time.perf_counter()
    seen_count = 0
    results: list[dict[str, Any]] = []
    for index in range(repeat):
        message_id = await client.send("HeapProfiler.collectGarbage", session_id=session_id)
        response, seen = await _recv_command_response(
            client,
            message_id,
            deadline=deadline,
            stage=f"HeapProfiler.collectGarbage[{index + 1}]",
        )
        if counter is not None:
            account_messages(counter, seen)
        seen_count += len(seen)
        results.append(response.get("result", {}))
    return {
        "elapsed_ms": (time.perf_counter() - started) * 1000.0,
        "repeat": repeat,
        "results": results,
        "seen_count": seen_count,
    }


async def moli_diagnostics(
    client: Any,
    deadline: float,
    counter: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """从 client 读取 Moli 原生诊断并返回；deadline 限制等待，不支持的实现返回 error。"""
    started = time.perf_counter()
    message_id = await client.send("HeapProfiler.moliDiagnostics")
    try:
        response, seen = await _recv_command_response(
            client,
            message_id,
            deadline=deadline,
            stage="HeapProfiler.moliDiagnostics",
        )
    except Exception as error:  # noqa: BLE001 - non-Moli targets may not expose this probe.
        return {
            "elapsed_ms": (time.perf_counter() - started) * 1000.0,
            "response": {},
            "seen_count": 0,
            "error": repr(error),
        }
    if counter is not None:
        account_messages(counter, seen)
    return {
        "elapsed_ms": (time.perf_counter() - started) * 1000.0,
        "response": response.get("result", {}),
        "seen_count": len(seen),
    }


async def moli_reset_idle_engine(
    client: Any,
    deadline: float,
    counter: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """请求 client 重置空闲引擎并返回结果；deadline 限制等待，错误保留供归因。"""
    started = time.perf_counter()
    message_id = await client.send("HeapProfiler.moliResetIdleEngine")
    try:
        response, seen = await _recv_command_response(
            client,
            message_id,
            deadline=deadline,
            stage="HeapProfiler.moliResetIdleEngine",
        )
    except Exception as error:  # noqa: BLE001 - diagnostic probe should preserve failed state.
        return {
            "elapsed_ms": (time.perf_counter() - started) * 1000.0,
            "response": {},
            "seen_count": 0,
            "error": repr(error),
        }
    if counter is not None:
        account_messages(counter, seen)
    return {
        "elapsed_ms": (time.perf_counter() - started) * 1000.0,
        "response": response.get("result", {}),
        "seen_count": len(seen),
    }


async def runtime_evaluate_json(
    client: Any,
    session_id: str,
    expression: str,
    deadline: float,
    stage: str,
) -> dict[str, Any]:
    """在 session_id 执行 expression 并返回解析值；stage 标识错误阶段，命令失败向上传递。"""
    started = time.perf_counter()
    message_id = await client.send(
        "Runtime.evaluate",
        {"expression": expression, "returnByValue": True},
        session_id=session_id,
    )
    response, seen = await _recv_command_response(client, message_id, deadline=deadline, stage=stage)
    value = response.get("result", {}).get("result", {}).get("value")
    try:
        parsed = json.loads(value) if isinstance(value, str) else value
    except json.JSONDecodeError:
        parsed = value
    return {
        "elapsed_ms": (time.perf_counter() - started) * 1000.0,
        "value": parsed,
        "seen_count": len(seen),
    }


def compact_snapshot(row: dict[str, Any]) -> dict[str, Any]:
    """把 row 的资源、堆和目标计数转为展示字典并返回；保留逐目标字段，不执行新采样。"""
    resources = row["resources"]
    categories = []
    for name, values in row["smaps"]["categories"].items():
        pss = values.get("Pss", 0)
        if pss:
            categories.append(
                {
                    "category": name,
                    "pss_mib": round(pss / 1024 / 1024, 1),
                    "rss_mib": round(values.get("Rss", 0) / 1024 / 1024, 1),
                    "anonymous_mib": round(values.get("Anonymous", 0) / 1024 / 1024, 1),
                }
            )
    extra = row.get("extra") or {}
    result: dict[str, Any] = {
        "label": row["label"],
        "rss_mib": round(mib(resources.get("rss_bytes")) or 0.0, 1),
        "pss_mib": round(mib(resources.get("pss_bytes")) or 0.0, 1),
        "threads": resources.get("thread_count"),
        "top_categories": sorted(categories, key=lambda item: item["pss_mib"], reverse=True)[:5],
    }
    top_anonymous = [
        {
            "range": mapping.get("range"),
            "perms": mapping.get("perms"),
            "size_mib": round(mib(mapping.get("Size")) or 0.0, 1),
            "rss_mib": round(mib(mapping.get("Rss")) or 0.0, 1),
            "pss_mib": round(mib(mapping.get("Pss")) or 0.0, 1),
            "private_dirty_mib": round(mib(mapping.get("Private_Dirty")) or 0.0, 1),
            "path": mapping.get("path") or "<anon>",
        }
        for mapping in row["smaps"].get("top_mappings", [])
        if mapping.get("category") == "anonymous_unnamed"
    ][:12]
    if top_anonymous:
        result["top_anonymous_mappings"] = top_anonymous
    anonymous_histogram = row["smaps"].get("anonymous_histogram_by_vma_size", {})
    if anonymous_histogram:
        result["anonymous_histogram_by_vma_size"] = {
            name: {
                "count": values["count"],
                "pss_mib": round(values["pss"] / 1024 / 1024, 1),
                "rss_mib": round(values["rss"] / 1024 / 1024, 1),
                "size_mib": round(values["size"] / 1024 / 1024, 1),
            }
            for name, values in anonymous_histogram.items()
        }
    if "heap" in extra:
        heap = extra["heap"].get("response", {})
        result["v8_heap_used_mib"] = round(mib(heap.get("usedSize")) or 0.0, 1)
        result["v8_heap_total_mib"] = round(mib(heap.get("totalSize")) or 0.0, 1)
        result["v8_heap_physical_mib"] = round(mib(heap.get("totalPhysicalSize")) or 0.0, 1)
        result["v8_malloced_mib"] = round(mib(heap.get("mallocedMemory")) or 0.0, 1)
        result["v8_external_mib"] = round(mib(heap.get("externalMemory")) or 0.0, 1)
        result["v8_native_contexts"] = heap.get("numberOfNativeContexts")
        spaces = heap.get("heapSpaces")
        if isinstance(spaces, list):
            top_spaces = sorted(
                [
                    {
                        "name": str(space.get("name")),
                        "used_mib": round(mib(space.get("usedSize")) or 0.0, 1),
                        "physical_mib": round(mib(space.get("physicalSize")) or 0.0, 1),
                        "size_mib": round(mib(space.get("size")) or 0.0, 1),
                    }
                    for space in spaces
                    if isinstance(space, dict)
                ],
                key=lambda item: (item["physical_mib"], item["used_mib"]),
                reverse=True,
            )
            result["v8_top_spaces"] = top_spaces[:8]
        moli = heap.get("moli")
        if isinstance(moli, dict):
            result["moli_counters"] = moli
    if "counts" in extra:
        result["counts"] = extra["counts"].get("value")
    if "gc" in extra:
        result["gc"] = extra["gc"]
    if "trim" in extra:
        result["trim"] = extra["trim"]
    if "resetIdleEngine" in extra:
        result["reset_idle_engine"] = extra["resetIdleEngine"]
    if "targets" in extra:
        targets = extra["targets"]
        target_infos_value = targets.get("targetInfos", []) if isinstance(targets, dict) else []
        result["targets"] = {
            "targetCount": targets.get("targetCount") if isinstance(targets, dict) else None,
            "attachedCount": targets.get("attachedCount") if isinstance(targets, dict) else None,
            "pageCount": targets.get("pageCount") if isinstance(targets, dict) else None,
            "elapsed_ms": targets.get("elapsed_ms") if isinstance(targets, dict) else None,
            "error": targets.get("error") if isinstance(targets, dict) else None,
            "targetInfos": target_infos_value[:8] if isinstance(target_infos_value, list) else [],
        }
    if "browserContextIds" in extra:
        result["browser_context_ids"] = extra["browserContextIds"]
    if "moliDiagnostics" in extra:
        diagnostics = extra["moliDiagnostics"]
        response = diagnostics.get("response", {}) if isinstance(diagnostics, dict) else {}
        result["moli_diagnostics"] = response if isinstance(response, dict) else {}
        if isinstance(diagnostics, dict) and diagnostics.get("error"):
            result["moli_diagnostics_error"] = diagnostics.get("error")
    if "idle_counter" in extra:
        result["idle_counter"] = extra["idle_counter"]
    if "timeline" in extra:
        result["timeline"] = extra["timeline"]
    if "perTargetHeap" in extra:
        result["per_target_heap"] = [
            {
                "index": row.get("index"),
                "targetId": row.get("targetId"),
                "sessionId": row.get("sessionId"),
                "browserContextId": row.get("browserContextId"),
                "heap": compact_heap_diagnostic(row.get("heap", {})),
            }
            for row in extra["perTargetHeap"]
            if isinstance(row, dict)
        ]
    return result


def compact_case(row: dict[str, Any]) -> dict[str, Any]:
    """把 row 消融结果压缩为展示字典并返回；保持错误及快照顺序，不执行新命令。"""
    return {
        "case": row["case"],
        "run": row["run"],
        "sequence_index": row.get("sequence_index"),
        "ok": row["ok"],
        "error": row.get("error"),
        "timings": row.get("timings", {}),
        "events": row.get("events", {}),
        "snapshots": [compact_snapshot(snapshot_row) for snapshot_row in row.get("snapshots", [])],
    }
