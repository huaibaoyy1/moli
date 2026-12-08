#!/bin/sh
set -eu
cd "$(dirname "$0")"
PROFILE=${1:-quick}
if [ "$#" -gt 1 ]; then echo "Usage: build-posix.sh [quick|release]" >&2; exit 2; fi
case "$PROFILE" in
  quick) OUTPUT=build ;;
  release) OUTPUT=release/build ;;
  *) echo "Usage: build-posix.sh [quick|release]" >&2; exit 2 ;;
esac
NODE_INCLUDE=${NODE_INCLUDE:-/usr/include/node}
UV_INCLUDE=${UV_INCLUDE:-$NODE_INCLUDE}
if [ ! -f "$NODE_INCLUDE/node_api.h" ]; then
  echo "Missing node_api.h; set NODE_INCLUDE to your Node 22+ headers directory." >&2
  exit 1
fi
mkdir -p "$OUTPUT"
if [ "$(uname -s)" = Darwin ]; then
  "${CXX:-c++}" -std=c++17 -O2 -fPIC -shared -undefined dynamic_lookup -pthread -DNAPI_VERSION=8 -DNODE_GYP_MODULE_NAME=huaibao -I"$NODE_INCLUDE" -I"$UV_INCLUDE" src/addon.cc -o "$OUTPUT/huaibao.node"
else
  "${CXX:-c++}" -std=c++17 -O2 -fPIC -shared -pthread -DNAPI_VERSION=8 -DNODE_GYP_MODULE_NAME=huaibao -I"$NODE_INCLUDE" -I"$UV_INCLUDE" src/addon.cc -ldl -o "$OUTPUT/huaibao.node"
fi
# 发布包在构建时去除开发接口，避免运行时保留空诊断方法。
node ./build-package.mjs "$PROFILE"
echo "Built $OUTPUT/huaibao.node. Build moli-embed separately with Cargo; this command does not build Rust Core."
