#!/bin/bash
# 仅在Linux打包验证失败后采集原生栈并对比绑定作用域；无参数，输出诊断文件，保留原失败，不把候选包发布为正常产物。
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
# A/B仅改临时副本中的dlopen作用域，失败后恢复原addon；不改变Core或源代码，结果不能当正式包通过。
cp "$ADDON" "$DIAG_DIR/original.node"
trap 'cp "$DIAG_DIR/original.node" "$ADDON"' EXIT
node - "$DIAG_DIR/candidate.cc" <<'JS'
const fs=require('node:fs'),assert=require('node:assert/strict');const file=process.argv[2],source=fs.readFileSync('bindings/node/src/addon.cc','utf8'),old='dlopen(path.c_str(), RTLD_NOW | RTLD_LOCAL)';assert.equal(source.split(old).length,2);fs.writeFileSync(file,source.replace(old,'dlopen(path.c_str(), RTLD_NOW | RTLD_LOCAL | RTLD_DEEPBIND)'));
JS
"${CXX:-c++}" -std=c++17 -O2 -fPIC -shared -pthread -DNAPI_VERSION=8 -DNODE_GYP_MODULE_NAME=huaibao -I"$NODE_INCLUDE" -I"$UV_INCLUDE" "$DIAG_DIR/candidate.cc" -ldl -o "$ADDON"
set +e
node .github/scripts/smoke-node-sdk.cjs > "$DIAG_DIR/deepbind.txt" 2>&1
CANDIDATE_STATUS=$?
set -e
cat "$DIAG_DIR/deepbind.txt"
echo "deepbind candidate status=$CANDIDATE_STATUS"
