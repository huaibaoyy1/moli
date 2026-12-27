# Moli V8桥接构建输入

`libcxx-headers.tar.gz`及`libcxx-config.tar.gz`是构建所需的固定头文件源码，随仓库提交；构建机不从Google下载这些文件，不把归档写进运行时库。

- libc++：Chromium LLVM libcxx提交`9ba7713d3a0f1e179904c984bb626748b15e57d6`的`include/`；保留1703个源文件，适用[LLVM许可证](LLVM-LICENSE.txt)。来源：https://chromium.googlesource.com/external/github.com/llvm/llvm-project/libcxx/+/9ba7713d3a0f1e179904c984bb626748b15e57d6/ 。
- 配置：Chromium buildtools提交`2f41b66d4857c8efbfcb2a350f159944f71dbf7e`的`third_party/libc++/`；保留8个源文件，适用[Chromium许可证](CHROMIUM-LICENSE.txt)。来源：https://chromium.googlesource.com/chromium/src/buildtools/+/2f41b66d4857c8efbfcb2a350f159944f71dbf7e/third_party/libc++/ 。Chromium许可证正文来自[官方LICENSE blob](https://api.github.com/repos/chromium/chromium/git/blobs/2249a28657f86c645f8978b75babc1bd52aca318)。

两者对应rusty_v8 `v158.1.0`固定的子模块版本。更新V8时，核对其libc++/buildtools pin、C++标准、hardening和ABI配置后一起更新源码包、许可证和`moli_cxx.rs`内的内容摘要，并重跑三平台SDK烟测。

校验忽略tar时间、owner、mode、排序及压缩差异：按规范相对路径排序，对每项拼接`UTF8路径 + NUL + 文件SHA256十六进制 + NUL`，最后做SHA256。`unpack_headers.py`先校验整树且拒绝越界、链接和重复文件，再写入Cargo OUT_DIR；成功后记录`.ready`，中断可重试。

只验证校验器可在仓库根目录执行`python vendor/v8-158.1.0/moli_build/unpack_headers.py --self-test`，不写文件或加载Core。此项不代替实际C++编译和SDK运行验收。
