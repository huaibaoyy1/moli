#!/usr/bin/env bash
# 安装编译 Core 所需的 Clang 22；多余参数作为额外的 apt 包名。
set -euo pipefail
sudo apt-get update
sudo apt-get install -y --no-install-recommends cmake curl ca-certificates gnupg python3 nasm gdb binutils
# 预编译V8使用libc++ ABI2；桥接必须用支持相同调用约定的Clang及固定头文件。
curl --fail --location --silent --show-error --retry 3 --max-time 120 -o "$RUNNER_TEMP/llvm.asc" https://apt.llvm.org/llvm-snapshot.gpg.key
test "$(gpg --batch --show-keys --with-colons "$RUNNER_TEMP/llvm.asc" | awk -F: '$1 == "fpr" { print $10; exit }')" = 6084F3CF814B57C1CF12EFD515CF4D18AF4F7421
sudo install -m 644 "$RUNNER_TEMP/llvm.asc" /usr/share/keyrings/huaibao-llvm.asc
echo 'deb [signed-by=/usr/share/keyrings/huaibao-llvm.asc] https://apt.llvm.org/jammy/ llvm-toolchain-jammy-22 main' | sudo tee /etc/apt/sources.list.d/huaibao-llvm.list
sudo apt-get update
sudo apt-get install -y --no-install-recommends clang-22 libclang-22-dev "$@"
clang++-22 --version
