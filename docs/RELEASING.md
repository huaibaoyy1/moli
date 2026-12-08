# Moli Core 发布

release 仅提供供外部语言加载的 Core 动态库；开发用 CLI、CDP/WebDriver 服务和调试入口留在 dev。取消发布 EXE 不表示内部 Inspector 或所有诊断实现已经完成裁剪。

| 系统 | Rust target | 归档内的 Core 库 | 稳定归档名 |
| --- | --- | --- | --- |
| Linux x86_64 | `x86_64-unknown-linux-gnu` | `libhuaibao.so` | `huaibao-x86_64-unknown-linux-gnu.tar.gz` |
| Linux ARM64 | `aarch64-unknown-linux-gnu` | `libhuaibao.so` | `huaibao-aarch64-unknown-linux-gnu.tar.gz` |
| macOS Intel | `x86_64-apple-darwin` | `libhuaibao.dylib` | `huaibao-x86_64-apple-darwin.tar.gz` |
| macOS Apple Silicon | `aarch64-apple-darwin` | `libhuaibao.dylib` | `huaibao-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `x86_64-pc-windows-msvc` | `huaibao.dll` | `huaibao-x86_64-pc-windows-msvc.zip` |
| Windows ARM64 | `aarch64-pc-windows-msvc` | `huaibao.dll` | `huaibao-aarch64-pc-windows-msvc.zip` |

每个归档包含 Core 库、C ABI 头 `moli.h`、`VERSION`、`ABI_VERSION`、README、本文档、项目许可、`license-metadata.json` 和完整 `licenses/`。不含 CLI、安装器或语言绑定；Node 绑定由对应平台的独立构建入口生成，其他语言直接消费 C ABI 或各自绑定。

## 版本和验证

包装版本来自 `moli-embed/Cargo.toml`，不再使用 CLI 的 `moli/Cargo.toml`。Core 标签使用 `core-vX.Y.Z`，与历史 CLI 的 `vX.Y.Z` 标签分离，避免新 Core 版本被旧 CLI 标签阻断。ABI 版本是独立的接口兼容号，目前为 `2`，不能将它当作包的 SemVer。

打包器仅运行 `cargo build --locked --release --package moli-embed`。本机 target 必须与请求相同；不接受跨平台库冒充本机产物。staging 库先 strip，macOS 随后重新进行 ad-hoc 签名并严格校验。它不是 Developer ID 签名或公证；Windows 目前没有 Authenticode 签名。只处理 staging 副本，不覆盖原始库。

验证进程通过标准库 `ctypes.CDLL` 加载打包库，检查 `moli_abi_version`、`moli_engine_new`、`moli_engine_submit` 和 `moli_buffer_free` 四个稳定ABI导出，并调用 `moli_abi_version()` 校验ABI2；不执行 DLL 的 `--version`，不创建引擎、V8 实例或页面。Core与语言addon必须成套更新，禁止旧同步ABI签名混用。探针在独立子进程执行，以便 Windows 释放 DLL 文件锁后再清理 staging。缺 strip、签名失败、加载失败、导出不全、ABI 不匹配、许可缺失或归档缺件均使发布失败，不生成最终归档。

当前 ABI 不导出包的 SemVer；`VERSION` 证明请求版本与当前 Core manifest 一致，不能证明任意手工传入的旧库对应哪个源码版本。正常发布流程必须使用同一次干净 checkout 构建出的库；`--skip-build --library` 仅用于明确知道产物来源的本地打包。

## 本地打包

1. 修改 `moli-embed/Cargo.toml` 的 `version` 并更新 `Cargo.lock`，提交到要发布的 ref。
2. 本机安装项目要求的 Rust、Python 3.11+、strip；macOS 还需要 codesign。
3. 运行：

   ```bash
   python scripts/release.py --version 0.1.0
   ```

   Windows 同样使用上面的命令；Linux/macOS 可使用 `python3`。结果写入 `dist/`，同名归档已存在时拒绝覆盖。`CARGO_TARGET_DIR` 会同步影响默认动态库路径。

4. 若仅检查已经构建的本机库的 ABI：

   ```powershell
   python scripts/release.py --verify-library target/release/huaibao.dll
   ```

   检查失败退出非零，不代表完成页面行为验收。

## GitHub Actions

推送到 main 或手动运行 Build Huaibao Core and Node SDK 后，从 Actions Artifacts 下载 Windows x64、Linux x64 或 Linux arm64 的 Node SDK。六平台 Core-only 归档由上面的本地打包器生成。 [三平台构建与加载](../Huaibao/RELEASE_RESOURCE_USAGE.md#github-actions-三平台构建)

## 本地轻量回归

```bash
python -m unittest discover -s scripts -p test_release.py -v
```

回归覆盖库名、包版本来源、构建参数、ABI/导出失败、strip/签名顺序、许可缺失、ZIP/tar 内容及工作流合同；mock 原生工具，不替代六平台真实构建、签名或发布验收。
