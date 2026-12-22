# GitHub自动构建及源码提交

活跃入口：`.github/workflows/build-core.yml`，push到main或workflow_dispatch触发。目标只有Windows x64、Linux x64、Linux arm64，每包包含Node运行包装、类型声明、file-checksum模块、huaibao.node，以及Windows的huaibao.dll或Linux的libhuaibao.so。不构建官方EXE；旧工作流位于disabled-workflows时不会执行，但旧workflows目录中的删除也必须提交到GitHub。

手动触发时用 `platforms` 选择范围，默认 `linux-arm64`，只编译 arm64，并用满该机器的全部核。测试阶段用默认值，验收通过并经维护者同意后再用 `all` 编译三个平台。推送到 main 始终编译三个平台。全平台构建会额外产出 `huaibao-dev-win32-x64`：同一提交、同一 `quick-dev` 配置的 `moli.exe` 与 `huaibao.dll`，用于对照 trace 日志。

```sh
gh workflow run build-core.yml --ref <分支>                      # 测试：只编译 arm64
gh workflow run build-core.yml --ref <分支> -f platforms=all     # 验收后：三个平台
```

Node绑定目录是源码依赖，不能整个忽略。Rust Core单独可能先编出来，但缺bindings会使Node步骤或完整工作流失败。取消忽略只让Git看见文件，不会自动加入索引、commit或push；远端是否已包含输入，以实际提交和Actions检出版本为准。

| 应提交 | 不应提交 |
| --- | --- |
| bindings/node的JS、index.d.ts、package.json、README、build-package.mjs、两个平台构建脚本、src/addon.cc及后续新增源码 | bindings/node/build、bindings/node/release、node_modules及编译的node/dll/so/dylib/obj/o/pdb/lib/exp |
| 根Cargo.toml/Cargo.lock/rust-toolchain、构建入口、moli-embed及Core实际依赖的所有Rust源码和所引用资源 | target/dist、站点本地数据、私有profile、临时采样和缓存 |
| 新build-core.yml、输入检查器，以及旧活跃workflow的删除 | 不要把disabled-workflows文件复制回workflows来恢复官方EXE任务；开发版EXE由build-core.yml的windows-dev任务产出 |

本地依赖Node >=22及Git；以下检查不加载Core、不创建页面、不联网：

```powershell
node .github/scripts/check-core-inputs.mjs
node .github/scripts/check-core-inputs.mjs --tracked
node .github/scripts/check-core-inputs.mjs --self-test
```

第一条检查构建入口、V8桥接输入及`PUBLIC_FILES.json`中的全部手册/示例存在且未被ignore，成功输出实际required数量及untracked列表；第二条还要求全部输入在Git索引，未跟踪则非零退出并列全。第三条验证缺手册/新增JS模块/绑定目录的故障分支。该清单不替代Cargo对全部workspace成员/传递源码/资源的完整检查；新增构建输入须同步清单。

先用`git status --short`审阅，再把绑定源码、工作流、构建入口和所需Rust二开一起加入提交；例如：

```powershell
git add -A -- .gitignore AGENTS.md .github/workflows .github/scripts bindings/node build-windows.bat build-node-windows.bat Cargo.toml Cargo.lock rust-toolchain moli-embed
node .github/scripts/check-core-inputs.mjs --tracked
git diff --cached --stat
```

上述是关键入口的示例，不代表只提交它们就包含全部Core改动。其他Rust新增模块、include资源和vendor依赖按本次修改审阅后同步提交；即使不构建EXE，workspace保留的成员清单也不能任意漏传。确认暂存内容后commit/push，再按对应提交查看Actions。

GitHub在Node安装后、Rust/原生编译前运行--tracked检查，缺输入时先失败；Core和addon编译成功后立即上传`huaibao-node-win32-x64`、`huaibao-node-linux-x64`或`huaibao-node-linux-arm64`对应artifact，保留7天，再执行最小SDK冒烟检查。后续运行崩溃仍可从该次Actions页面下载已编译包，无需为了拿文件重新编译；包存在不代表运行通过，须同时看该平台的smoke结果。Linux失败时另留1天的GDB/ELF诊断证据。

冒烟是本仓库新增的SDK检查，不是官方WPT或网站测试：只加载实际release包，创建Browser/Page，确认`page.evaluate('21 * 2')`返回42，再关闭Page/Browser并检查进程正常退出；不请求业务站点、不运行用户脚本。阶段名输出用于区分加载、初始化、执行和关闭失败。源码自检、声明打包自检和远端实际包运行是不同证据。旧流程已结束且没有上传的产物无法事后取回；修改工作流也不会改变已经运行中的旧版本步骤。

公开手册及可复用示例由`Huaibao/PUBLIC_FILES.json`统一列出，`.gitignore`按具体文件放行；旧.node/lib.rs、业务资料、私有profile和临时采集继续排除。SDK附带同一份源手册、AI入口、类型声明和本地HTML上手脚本，解压后可直接交给其他AI。

只更新手册时，可在Actions手动运行`Package existing SDKs with Huaibao manuals`（`.github/workflows/package-sdk-docs.yml`），填入已全部成功的原生构建run-id。该流程下载三个既有SDK，确认原生源码及运行包装器/声明未变、Core/addon装配前后SHA256一致，再上传带文档的三个SDK；不会调用Cargo或C++编译器。原产物过期或原生源码已变化会失败，不能把旧库伪装成新库。证据随`huaibao-documentation-package-evidence`交付，文档与二进制源码SHA分别记录。

Linux自定义libc++的V8桥接要求Clang >=21；CI固定使用Clang22，并核对LLVM APT签名主密钥指纹。手工构建先安装对应工具链，在仓库根目录执行`CC=clang-22 CXX=clang++-22 LIBCLANG_PATH=/usr/lib/llvm-22/lib cargo build --locked --release -p moli-embed`。与vendored V8 152.2.0一致的libc++头文件及配置源码包和许可证随仓库提交（约1.8MB），构建时不从Google下载；首次构建提取到Cargo OUT_DIR，固定上游提交及路径/正文SHA256（忽略动态tar时间、owner与压缩差异，校验后才写头文件，拒绝越界、链接和重复文件），缓存在Cargo的OUT_DIR；源码包提取需要Python 3；Rust/V8原有依赖及工具链安装仍可能联网，失败终止构建，不回退到g++。这只影响构建，不增加页面运行时下载/IO；ABI不匹配会在编译期拒绝。Node addon继续使用宿主标准库，不能全局注入这些头文件覆盖Node；Windows分支不改。自定义V8归档必须保持相同C++ ABI，源码/ASAN/其他平台组合须单独验证，不能把普通release烟测当作覆盖。
