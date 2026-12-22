#!/usr/bin/env bash
# 用法：run-unit-tests.sh <测试可执行文件> <结果目录>
# 每个测试独立进程：V8 平台与 trace 是进程级状态，多线程同跑会互相干扰。失败的再跑一次，两次都失败才算失败。
set -uo pipefail
export TEST_BIN=$1 OUT=$2
cd "$(dirname "$0")/../../moli-renderer-v8"
mkdir -p "$OUT/logs"
run_one() {
  local log="$OUT/logs/${1//::/__}.log"
  if timeout 60 "$TEST_BIN" --exact "$1" --test-threads=1 > "$log" 2>&1; then rm "$log"; else echo "$1"; fi
}
export -f run_one
"$TEST_BIN" --list --format terse 2>/dev/null | sed -n 's/: test$//p' > "$OUT/all.txt"
test -s "$OUT/all.txt" || { echo "没有列出任何测试"; exit 1; }
xargs -P "$(nproc)" -I{} bash -c 'run_one "$1"' _ {} < "$OUT/all.txt" > "$OUT/first.txt"
xargs -P 2 -I{} bash -c 'run_one "$1"' _ {} < "$OUT/first.txt" | sort > "$OUT/failed.txt"
total=$(wc -l < "$OUT/all.txt") failed=$(wc -l < "$OUT/failed.txt")
summary="单测共 $total 个：通过 $((total - failed))，失败 $failed（首轮失败 $(wc -l < "$OUT/first.txt")）"
echo "$summary"; head -200 "$OUT/failed.txt"
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then echo "$summary" >> "$GITHUB_STEP_SUMMARY"; fi
[ "$failed" -eq 0 ]
