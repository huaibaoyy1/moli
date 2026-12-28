"""给 V8 源码打上逐步日志补丁。

用法：python3 apply.py <v8 源码目录>。锚点对不上就报错退出，升级 V8 后需要人工核对。
只给开发版编译 V8 时使用，正式包仍用官方预编译 V8。
"""

import pathlib
import shutil
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = pathlib.Path(sys.argv[1])

# Windows 默认按本地编码读写并改写换行，统一成 UTF-8 与 LF。
sys.stdout.reconfigure(encoding="utf-8")
sys.stderr.reconfigure(encoding="utf-8")


def read(path):
    return path.read_text(encoding="utf-8")


def write(path, text):
    path.write_bytes(text.encode("utf-8"))


def edit(name, *pairs):
    path = ROOT / name
    text = read(path)
    for old, new in pairs:
        if text.count(old) != 1:
            sys.exit(f"{name}：锚点出现 {text.count(old)} 次，应为 1 次：{old[:80]!r}")
        text = text.replace(old, new)
    write(path, text)


shutil.copy(HERE / "moli_trace.h", ROOT / "src/runtime/moli_trace.h")

# 开关放在外部引用表里，处理程序每条指令只多一次读取；关闭时不进入运行时函数。
edit(
    "src/codegen/external-reference.h",
    (
        '  V(address_of_log_or_trace_osr, "v8_flags.log_or_trace_osr")                  \\\n',
        '  V(address_of_log_or_trace_osr, "v8_flags.log_or_trace_osr")                  \\\n'
        '  V(address_of_moli_trace_steps, "moli_trace_steps")                           \\\n',
    ),
)
edit(
    "src/codegen/external-reference.cc",
    (
        "ExternalReference ExternalReference::address_of_log_or_trace_osr() {",
        "uint8_t moli_trace_steps = 0;\n"
        "ExternalReference ExternalReference::address_of_moli_trace_steps() {\n"
        "  return ExternalReference(&moli_trace_steps);\n"
        "}\n\n"
        "ExternalReference ExternalReference::address_of_log_or_trace_osr() {",
    ),
)

# 只在指令入口上报：此刻累加器里就是同一帧上一条指令的结果，不需要出口事件。
edit(
    "src/interpreter/interpreter-assembler.cc",
    (
        "  CallRuntime(function_id, GetContext(), BytecodeArrayTaggedPointer(),\n"
        "              SmiTag(BytecodeOffset()), GetAccumulatorUnchecked());\n",
        "  if (function_id == Runtime::kTraceUnoptimizedBytecodeExit) return;\n"
        "  // Bind lazily loaded values before branching so that both paths agree.\n"
        "  GetInterpretedFramePointer();\n"
        "  TNode<Context> context = GetContext();\n"
        "  TNode<BytecodeArray> bytecode_array = BytecodeArrayTaggedPointer();\n"
        "  TNode<Smi> offset = SmiTag(BytecodeOffset());\n"
        "  TNode<Object> accumulator = GetAccumulatorUnchecked();\n"
        "  TNode<Uint8T> enabled = Load<Uint8T>(\n"
        "      ExternalConstant(ExternalReference::address_of_moli_trace_steps()));\n"
        "  Label trace(this, Label::kDeferred), done(this);\n"
        "  Branch(Word32NotEqual(enabled, Int32Constant(0)), &trace, &done);\n"
        "  BIND(&trace);\n"
        "  CallRuntime(function_id, context, bytecode_array, offset, accumulator);\n"
        "  Goto(&done);\n"
        "  BIND(&done);\n",
    ),
)

edit(
    "src/runtime/runtime-test.cc",
    (
        "RUNTIME_FUNCTION(Runtime_TraceEnter) {\n",
        "bool MoliTraceEnterExit(Isolate* isolate, bool enter,\n"
        "                        Tagged<Object> raw_result);\n\n"
        "RUNTIME_FUNCTION(Runtime_TraceEnter) {\n"
        "  if (MoliTraceEnterExit(isolate, true,\n"
        "                         ReadOnlyRoots(isolate).undefined_value())) {\n"
        "    return ReadOnlyRoots(isolate).undefined_value();\n"
        "  }\n",
    ),
    (
        "RUNTIME_FUNCTION(Runtime_TraceExit) {\n",
        "RUNTIME_FUNCTION(Runtime_TraceExit) {\n"
        "  {\n"
        "    HandleScope scope(isolate);\n"
        "    Handle<Object> result = args.at(0);\n"
        "    if (MoliTraceEnterExit(isolate, false, *result)) return *result;\n"
        "  }\n",
    ),
)

trace = "src/runtime/runtime-trace.cc"
edit(
    trace,
    (
        "#include <iomanip>\n",
        "#include <iomanip>\n#include <map>\n#include <memory>\n#include <string>\n"
        "#include <tuple>\n#include <unordered_map>\n#include <utility>\n#include <vector>\n",
    ),
    (
        '#include "src/execution/arguments-inl.h"\n',
        '#include "src/api/api-inl.h"\n'
        '#include "src/codegen/source-position-table.h"\n'
        '#include "src/execution/arguments-inl.h"\n',
    ),
    (
        '#include "src/logging/counters.h"\n',
        '#include "src/logging/counters.h"\n'
        '#include "src/objects/bytecode-array-inl.h"\n'
        '#include "src/objects/oddball-predicates-inl.h"\n'
        '#include "src/objects/script-inl.h"\n'
        '#include "src/objects/shared-function-info-inl.h"\n'
        '#include "src/runtime/moli_trace.h"\n',
    ),
    (
        "namespace v8 {\nnamespace internal {\n",
        "namespace v8 {\nnamespace internal {\n\n"
        + read(HERE / "moli_trace.inc")
        + "\n",
    ),
    (
        "RUNTIME_FUNCTION(Runtime_TraceUnoptimizedBytecodeEntry) {\n",
        "RUNTIME_FUNCTION(Runtime_TraceUnoptimizedBytecodeEntry) {\n"
        "  if (moli_trace_callback != nullptr) {\n"
        "    HandleScope scope(isolate);\n"
        "    MoliTraceStep(isolate, CheckedCast<BytecodeArray>(args.at(0)),\n"
        "                  args.smi_value_at(1) - BytecodeArray::kHeaderSize +\n"
        "                      kHeapObjectTag,\n"
        "                  args.at(2));\n"
        "    return ReadOnlyRoots(isolate).undefined_value();\n"
        "  }\n",
    ),
)
path = ROOT / trace
write(
    path,
    read(path)
    + """
extern "C" void moli_v8_set_trace(MoliTraceCallback callback,
                                  MoliTraceFilter filter, int steps) {
  v8::internal::moli_trace_callback = callback;
  v8::internal::moli_trace_filter = filter;
  v8::internal::moli_trace_steps = callback != nullptr && steps != 0;
}
""",
)
print("V8 逐步日志补丁已应用")
