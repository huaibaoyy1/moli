"""真实ABI2回归；参数为库路径及--release或dev专用--deadline，输出JSON，失败非零；release不调用诊断，不启动Node或浏览器oracle。"""

from __future__ import annotations

import argparse
import ctypes
import hashlib
import json
import os
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path


class Buffer(ctypes.Structure):
    """保持C ABI的data/len布局；仅由本库释放，不能修改或重复释放。"""

    _fields_ = [("data", ctypes.POINTER(ctypes.c_uint8)), ("len", ctypes.c_size_t)]


Done = ctypes.CFUNCTYPE(None, ctypes.c_void_p, ctypes.c_uint64, ctypes.c_int32, Buffer)


class Probe:
    """保活回调及所有context记录；参数为实际动态库路径，错误向上传递，收尾必须确认全部owner退出。"""

    def __init__(self, path: Path):
        """加载实际库并绑定ABI2；参数为库路径，无返回，版本/加载失败抛错，禁止调用旧签名。"""
        self.library = ctypes.CDLL(str(path))
        self.library.moli_abi_version.argtypes = []
        self.library.moli_abi_version.restype = ctypes.c_uint32
        assert self.library.moli_abi_version() == 2, "requires real ABI2 Core"
        self.library.moli_engine_new.argtypes = [Done, ctypes.c_void_p, ctypes.POINTER(Buffer)]
        self.library.moli_engine_new.restype = ctypes.c_int32
        self.library.moli_engine_submit.argtypes = [ctypes.c_uint64, ctypes.c_void_p, ctypes.c_size_t, Done, ctypes.c_void_p, ctypes.POINTER(Buffer)]
        self.library.moli_engine_submit.restype = ctypes.c_int32
        self.library.moli_buffer_free.argtypes = [Buffer]
        self.library.moli_buffer_free.restype = None
        self.lock = threading.Lock()
        self.records = {}
        self.callback_errors = []
        self.buffers_freed = 0
        self.engines = set()
        self.callback = Done(self.completed)
        self.assertions = 1

    def equal(self, actual, expected, label):
        """比较实际/期望并计数；无返回，失败抛断言，不能把等待超时视为成功。"""
        assert actual == expected, f"{label}: {actual!r} != {expected!r}"
        self.assertions += 1

    def take(self, buffer):
        """复制并释放一个拥有的C buffer；参数为原始buffer，返回bytes，异常仍释放，禁止重复调用同一所有权。"""
        try:
            return ctypes.string_at(buffer.data, buffer.len) if buffer.len else b""
        finally:
            self.library.moli_buffer_free(buffer)
            if buffer.data:
                with self.lock:
                    self.buffers_freed += 1

    def completed(self, context, engine, status, buffer):
        """只记录原生完成并交回buffer；参数依ABI2，返回空，捕获所有异常避免穿过FFI，回调对象长期保活。"""
        token = int(context or 0)
        try:
            body = self.take(buffer).decode("utf-8")
            with self.lock:
                record = self.records[token]
                record["calls"] += 1
                record["result"] = {"engine": engine, "status": status, "body": body, "at": time.monotonic()}
                record["event"].set()
        except BaseException as error:
            with self.lock:
                self.callback_errors.append(f"callback {token}: {error!r}")

    def record(self):
        """分配唯一整数context；无参数，返回token，无悬垂内存解引用，所有记录保留到实际进程结束。"""
        with self.lock:
            token = len(self.records) + 1
            self.records[token] = {"event": threading.Event(), "calls": 0, "accepted": None}
            return token

    def submit(self, engine=None, request=None, *, callback=True, null_request=False):
        """提交创建或命令；参数为engine/JSON及边界开关，返回token/接受码/错误，输入按ABI只活到提交返回。"""
        token = self.record()
        error = Buffer()
        done = self.callback if callback else Done()
        if engine is None:
            code = self.library.moli_engine_new(done, token, ctypes.byref(error))
        else:
            raw = request.encode() if isinstance(request, str) else json.dumps(request, separators=(",", ":")).encode()
            data = None if null_request else ctypes.create_string_buffer(raw)
            code = self.library.moli_engine_submit(engine, data, len(raw), done, token, ctypes.byref(error))
        message = self.take(error).decode("utf-8")
        with self.lock:
            self.records[token]["accepted"] = code == 0
        self.equal(bool(message), code != 0, "submission error ownership")
        return token, code, message

    def wait(self, token, timeout=10):
        """等待token完成；参数为token/秒，返回原生结果，超时抛错而不宣称取消，调用方保留context。"""
        record = self.records[token]
        assert record["event"].wait(timeout), f"test deadline token {token}; Core cancellation is not implied"
        self.equal(record["calls"], 1, "accepted completion exactly once")
        self.equal(self.callback_errors, [], "callback never throws across FFI")
        return record["result"]

    def command(self, engine, request):
        """接受并等待一条成功命令；参数为engine/JSON，返回解码JSON，提交或业务失败抛错，等待最多10秒。"""
        token, code, message = self.submit(engine, request)
        self.equal(code, 0, f"command accepted: {message}")
        result = self.wait(token)
        self.equal(result["engine"], engine, "completion engine preserves uint64 handle")
        self.equal(result["status"], 0, f"command succeeded: {result['body']}")
        return json.loads(result["body"])

    def create(self):
        """异步启动owner；无参数，返回回调的uint64句柄，失败抛错，登记后必须关闭。"""
        token, code, message = self.submit()
        self.equal(code, 0, f"creation accepted: {message}")
        result = self.wait(token)
        self.equal(result["status"], 0, "creation completion success")
        self.equal(json.loads(result["body"]), None, "creation result is JSON null")
        assert 0 < result["engine"] < 2**64, "creation callback uint64 engine"
        self.assertions += 1
        self.engines.add(result["engine"])
        return result["engine"]

    def close(self, engine, op="closeEngine"):
        """等待真实owner退出；参数为engine及关闭命令，返回空，原生错误抛出，退出后删除本地owner记录。"""
        self.equal(self.command(engine, {"op": op}), None, "owner exit returns null")
        self.engines.remove(engine)

    def rejected(self, engine=None, request=None, **kwargs):
        """验证提交拒绝；参数透传submit，返回错误文本，意外接受抛错，最终全量检查不得发生回调。"""
        token, code, message = self.submit(engine, request, **kwargs)
        assert code != 0, f"expected rejected token {token}"
        self.assertions += 1
        self.equal(self.records[token]["calls"], 0, "rejected submission has no callback")
        return message


def exercise(probe, deadline, release):
    """执行真实创建/错误/队列/关闭；参数为探针及deadline/release开关，返回摘要，失败抛错；release不伪造诊断证据。"""
    observer = probe.create()
    assert "callback" in probe.rejected(callback=False)
    probe.rejected(2**64 - 1, {"op": "newPage"})
    probe.rejected(observer, "not JSON")
    probe.rejected(observer, {"op": "newPage"}, callback=False)
    probe.rejected(observer, {"op": "newPage"}, null_request=True)
    engine = probe.create()
    page = probe.command(engine, {"op": "newPage"})["page"]
    invalid, code, _ = probe.submit(engine, {"op": "unknown"})
    probe.equal(code, 0, "valid JSON with unknown command is accepted")
    probe.equal(probe.wait(invalid)["status"] != 0, True, "unknown command completes with error")
    probe.equal(probe.command(engine, {"op": "evaluate", "page": page, "script": "42"}), {"kind": "value", "value": 42}, "owner recovers after command error")
    pending, code, _ = probe.submit(engine, {"op": "evaluate", "page": page, "script": "new Promise(resolve=>setTimeout(()=>resolve(17),50))"})
    probe.equal(code, 0, "pending operation accepted")
    closing, code, _ = probe.submit(engine, {"op": "closeEngine"})
    probe.equal(code, 0, "close queues after pending operation")
    result = probe.wait(pending)
    exited = probe.wait(closing)
    probe.equal(json.loads(result["body"]), {"kind": "value", "value": 17}, "close preserves earlier result")
    probe.equal(exited["status"], 0, "normal close succeeds")
    probe.equal(exited["at"] >= result["at"], True, "normal close completes after queued operation")
    probe.engines.remove(engine)
    probe.rejected(engine, {"op": "newPage"})

    entered = threading.Event()

    class Handler(BaseHTTPRequestHandler):
        """本地执行屏障；收到请求证明未决Promise已执行，响应不依赖任何外网。"""

        def do_GET(self):
            """处理本地GET；无参数/返回，异常由server报告，先响应再通知测试已抵达屏障。"""
            self.send_response(200)
            self.end_headers()
            self.wfile.write(b"ready")
            entered.set()

        def log_message(self, *_):
            """屏蔽HTTP默认噪声；参数为日志字段，无返回和错误，验收只输出JSON。"""

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    serving = threading.Thread(target=server.serve_forever, daemon=True)
    serving.start()
    try:
        engine = probe.create()
        page = probe.command(engine, {"op": "newPage"})["page"]
        url = f"http://127.0.0.1:{server.server_port}/entered"
        pending, code, _ = probe.submit(engine, {"op": "evaluate", "page": page, "script": f"new Promise(()=>{{fetch({json.dumps(url)})}})"})
        probe.equal(code, 0, "unresolved Promise accepted")
        assert entered.wait(10), "unresolved Promise did not reach real local HTTP barrier"
        probe.assertions += 1
        probe.equal(probe.records[pending]["calls"], 0, "owner remains blocked on unresolved Promise")
        queued = [probe.submit(engine, {"op": "evaluate", "page": page, "script": "1"}) for _ in range(40)]
        accepted = [token for token, code, _ in queued if code == 0]
        rejected = [token for token, code, _ in queued if code != 0]
        probe.equal(len(accepted), 32, "bounded owner queue accepts exactly 32 waiting commands")
        probe.equal(len(rejected), 8, "queue overflow rejects excess commands")
        probe.close(engine, "shutdownEngine")
        for token in [pending, *accepted]:
            probe.equal(probe.wait(token)["status"] != 0, True, "shutdown cancels every accepted pending command once")
        probe.rejected(engine, {"op": "newPage"})
    finally:
        server.shutdown()
        server.server_close()
        serving.join(3)

    elapsed = None
    if deadline:
        engine = probe.create()
        page = probe.command(engine, {"op": "newPage"})["page"]
        start = time.monotonic()
        # 前两条各25秒小于renderer的30秒边界；第三条从提交计60秒，在执行约10秒时只能由Core绝对deadline失效。
        prelude = [probe.submit(engine, {"op": "evaluate", "page": page, "script": f"new Promise(resolve=>setTimeout(()=>resolve({value}),25000))"}) for value in (1, 2)]
        for _, code, _ in prelude:
            probe.equal(code, 0, "deadline prelude accepted")
        token, code, _ = probe.submit(engine, {"op": "evaluate", "page": page, "script": "new Promise(()=>{})"})
        probe.equal(code, 0, "deadline operation accepted")
        result = probe.wait(token, 70)
        elapsed = time.monotonic() - start
        for value, (before, _, _) in enumerate(prelude, 1):
            completed = probe.wait(before)
            probe.equal(completed["status"], 0, "prelude completes before renderer timeout")
            probe.equal(json.loads(completed["body"]), {"kind": "value", "value": value}, "prelude preserves queued evaluation result")
        probe.equal(result["status"] != 0 and result["body"] == "engine response timed out; engine invalidated", True, f"Core absolute deadline invalidates owner, not renderer await timeout: {result['body']}")
        probe.equal(59 <= elapsed <= 70, True, f"real 60-second timeout was preserved; actual={elapsed:.3f}s, result={result['body']}")
        end = time.monotonic() + 10
        while time.monotonic() < end:
            stats = probe.command(observer, {"op": "runtimeStats"})
            if stats["liveEngineHandles"] == 1 and stats["registeredIsolates"] == 0:
                break
            time.sleep(0.02)
        else:
            raise AssertionError("timed-out owner did not finish teardown")
        probe.engines.remove(engine)
        probe.rejected(engine, {"op": "newPage"})

    if not release:
        stats = probe.command(observer, {"op": "runtimeStats"})
        probe.equal(stats["liveEngineHandles"], 1, "only observer remains after real owner exit")
        probe.equal(stats["registeredIsolates"], 0, "all Page isolates released")
    probe.close(observer)
    probe.rejected(observer, {"op": "newPage"})
    probe.equal(probe.engines, set(), "all test owners confirmed closed")
    for token, record in probe.records.items():
        probe.equal(record["calls"], 1 if record["accepted"] else 0, f"final completion ownership token {token}")
    probe.equal(probe.callback_errors, [], "all callback buffers decoded and freed without exception")
    accepted_count = sum(record["accepted"] for record in probe.records.values())
    rejected_count = len(probe.records) - accepted_count
    probe.equal(probe.buffers_freed, accepted_count + rejected_count, "exactly one owned buffer freed per completion or rejection")
    return {"passed": probe.assertions, "failed": 0, "mode": "release" if release else "dev", "acceptedRequests": accepted_count, "rejectedRequests": rejected_count, "callbackCount": sum(record["calls"] for record in probe.records.values()), "buffersFreed": probe.buffers_freed, "queuedAccepted": 32, "queuedRejected": 8, "remainingOwners": 0, "ownerLifecycleEvidence": "real close/shutdown completions and closed-handle rejection", "nativeDiagnosticsCovered": not release, "registeredIsolatesAfterBusinessClose": None if release else 0, "deadlineSeconds": elapsed, "coreDeadlineTriggered": True if deadline else None}


def main():
    """解析参数并运行真实DLL；无参数，返回退出码，测试超时终止自身进程而不声称Core取消成功。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    parser.add_argument("--deadline", action="store_true")
    parser.add_argument("--release", action="store_true")
    args = parser.parse_args()
    if args.deadline and args.release:
        parser.error("--deadline uses dev runtimeStats to confirm timed-out owner teardown; run it with the dev Core")
    library = args.library.resolve(strict=True)
    watchdog = threading.Timer(150 if args.deadline else 45, lambda: (print(json.dumps({"failed": 1, "error": "test watchdog deadline; Core cancellation is not implied"}), flush=True), os._exit(2)))
    watchdog.daemon = True
    watchdog.start()
    started = time.monotonic()
    try:
        probe = Probe(library)
        summary = exercise(probe, args.deadline, args.release)
        summary.update({"requiredABI": 2, "libraryPath": str(library), "librarySha256": hashlib.sha256(library.read_bytes()).hexdigest(), "elapsedSeconds": round(time.monotonic() - started, 3), "browserOracle": "not used; ctypes invokes native Moli Core ABI2"})
        print(json.dumps(summary, ensure_ascii=False), flush=True)
        watchdog.cancel()
        return 0
    except BaseException as error:
        print(json.dumps({"failed": 1, "error": repr(error), "libraryPath": str(library), "CoreCancellationClaimed": False}), flush=True)
        # 回归失败时不能让Python先销毁仍可能被Rust访问的CFUNCTYPE/context；只结束本测试进程。
        os._exit(1)


if __name__ == "__main__":
    sys.exit(main())
