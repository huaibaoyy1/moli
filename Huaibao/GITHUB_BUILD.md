# GitHub自动构建及源码提交

活跃入口：`.github/workflows/build-core.yml`，push到main或workflow_dispatch触发。目标只有Windows x64、Linux x64、Linux arm64，每包包含Node运行包装、类型声明、file-checksum模块、huaibao.node，以及Windows的huaibao.dll或Linux的libhuaibao.so。不构建官方EXE；旧工作流位于disabled-workflows时不会执行，但旧workflows目录中的删除也必须提交到GitHub。

Node绑定目录是源码依赖，不能整个忽略。Rust Core单独可能先编出来，但缺bindings会使Node步骤或完整工作流失败。取消忽略只让Git看见文件，不会自动加入索引、commit或push；本地未跟踪不等于已核实远端一定没有（本轮未查询/推送远端）。

| 应提交 | 不应提交 |
| --- | --- |
| bindings/node的JS、index.d.ts、package.json、README、build-package.mjs、两个平台构建脚本、src/addon.cc及后续新增源码 | bindings/node/build、bindings/node/release、node_modules及编译的node/dll/so/dylib/obj/o/pdb/lib/exp |
| 根Cargo.toml/Cargo.lock/rust-toolchain、构建入口、moli-embed及Core实际依赖的所有Rust源码和所引用资源 | target/dist、站点本地数据、私有profile、临时采样和缓存 |
| 新build-core.yml、输入检查器，以及旧活跃workflow的删除 | 不要把disabled-workflows文件复制回workflows来恢复官方EXE任务 |

本地依赖Node >=22及Git；以下检查不加载Core、不创建页面、不联网：

```powershell
node .github/scripts/check-core-inputs.mjs
node .github/scripts/check-core-inputs.mjs --tracked
node .github/scripts/check-core-inputs.mjs --self-test
```

第一条检查18个关键输入存在且未被ignore，成功输出required=18及untracked列表；第二条还要求这些输入在Git索引，未跟踪则非零退出并列全。第三条验证缺新增JS模块/缺绑定目录的故障分支。该清单覆盖SDK与关键入口，不替代Cargo对全部workspace成员/传递源码/资源的完整检查；新增构建输入须同步清单。

先用`git status --short`审阅，再把绑定源码、工作流、构建入口和所需Rust二开一起加入提交；例如：

```powershell
git add -A -- .gitignore AGENTS.md .github/workflows .github/scripts/check-core-inputs.mjs bindings/node build-windows.bat build-node-windows.bat Cargo.toml Cargo.lock rust-toolchain moli-embed
node .github/scripts/check-core-inputs.mjs --tracked
git diff --cached --stat
```

上述是关键入口的示例，不代表只提交它们就包含全部Core改动。其他Rust新增模块、include资源和vendor依赖按本次修改审阅后同步提交；即使不构建EXE，workspace保留的成员清单也不能任意漏传。确认暂存内容后自行commit/push，本次助手只改规则和工作流，没有代你执行git add/commit/push。

GitHub在Node安装后、Rust/原生编译前运行--tracked检查，缺输入时先失败；构建成功再以真实release包验证库与addon存在、创建Page/evaluate/关闭，最后上传三份artifact。源码自检、声明打包自检与实际三平台远端构建是三种不同证据，本轮没有触发远端Actions。

本指南是Huaibao目录中显式放行的构建文档；其余本地手册/测试资产保持原忽略范围，避免把本地站点数据一起上传。需要公开更多资料时逐项审阅后放行。
