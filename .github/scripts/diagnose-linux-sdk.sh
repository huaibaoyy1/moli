#!/bin/bash
# 仅在Linux运行检查失败后采集原生栈；无参数，输出ELF及线程栈文件，保留原失败，不改编译产物。
set -eu
case "$(uname -s)" in Linux) ;; *) exit 0 ;; esac
DIAG_DIR=".codex_artifacts/$(date -u +%Y%m%d_%H%M%S)/temp"
mkdir -p "$DIAG_DIR"
CORE=bindings/node/release/build/libhuaibao.so
ADDON=bindings/node/release/build/huaibao.node
if [ ! -f "$CORE" ] || [ ! -f "$ADDON" ]; then echo 'No completed SDK available for diagnosis'; exit 0; fi
{
  file "$CORE" "$ADDON"
  readelf -h "$CORE"
  readelf -d "$CORE"
  nm -D --defined-only "$CORE" | grep -E 'v8|cxx|moli_' | head -n 80 || true
  ldd "$CORE"
} > "$DIAG_DIR/elf.txt" 2>&1
cat "$DIAG_DIR/elf.txt"
set +e
gdb --batch -ex 'set pagination off' -ex run -ex 'thread apply all bt 20' --args node .github/scripts/smoke-node-sdk.cjs > "$DIAG_DIR/stack.txt" 2>&1
GDB_STATUS=$?
set -e
cat "$DIAG_DIR/stack.txt"
echo "gdb status=$GDB_STATUS"
