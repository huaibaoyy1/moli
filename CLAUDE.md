@AGENTS.md

# Claude Code 补充约定

`AGENTS.md` 主要是为 Codex 写的，Claude 在本仓库遵守其中其余规则；下面几条是 Claude 与 Codex 并行开发时的差异，只适用于 Claude，不改变 `AGENTS.md` 对 Codex 的约束。

- 浏览器对照（首选）：Google Chrome 正式版。服务器不常备，用时下载到作业临时目录，用完删除；官方源只提供最新正式版，与默认身份（156）版本不同时，只在版本差异本身上参考同版本的 Chrome for Testing。用 Xvfb 有界面运行，入口 `scripts/gc-bench/firefox-oracle.cjs chrome`，证据写明完整版本号与“Linux arm64”。平台相关项仍须 Windows 真机。不用 Chrome for Testing 或无头模式下结论，它们会产生假差异。
- 对照流程与工具：见[对照手册](doc/references/CHROME_DIFF_HANDBOOK.md)，新的行为对照用 `scripts/chrome-diff/run.cjs`，不再另写一次性脚本。
- 浏览器对照（旧脚本）：`AGENTS.md`“浏览器验收环境”中的 Codex 浏览器要求不适用于 Claude。Claude 用服务器上的 Playwright 无头 Chromium（模块 `/root/.claude/tools/ui-shot/node_modules/playwright`，浏览器 `/root/.cache/ms-playwright/chromium-1140`）作 oracle，不再因缺少 Codex 浏览器标“阻塞”。只打开本机测试服务器、用临时独立 profile，不连接用户个人电脑上的 Chrome。证据写明“服务器无头 Chromium <版本>”和采集时间，不写成“Chrome 通过”。该版本比 Moli 模拟的 Chrome 旧约 20 个大版本：长期稳定的行为可作 oracle，新特性只作参考并注明。对照脚本：`scripts/gc-bench/chromium-oracle.cjs`。
- 对齐范围：修某个功能前，先从三处机械列出完整清单，不凭经验挑用例：标准（IDL 属性、指令、取值）、WPT 全仓库按功能名搜索（不只同名目录）、真 Chrome 逐项采样。清单与已测内容用脚本相减，没测的逐条列出，或补测，或写明不测的原因。汇报时先写“没测的”，清单没清空不说“完整”。示例：`doc/evidence/s399/wpt/cover.py`。
- 编译：服务器没有 Rust 工具链，`build-windows.bat` 和本地 `cargo` 门槛无法执行。改了 Rust 就推送分支并运行 `gh workflow run build-core.yml --repo huaibaoyy1/moli --ref <分支>`，下载 `huaibao-node-linux-arm64` 产物做运行验收；Windows/x64 只能确认编译通过，报告里注明未运行。
- 构建范围：测试阶段只编译 arm64（上面命令的默认值）；arm64 验收通过后先问用户，同意后才加 `-f platforms=all` 编译 Windows 和 linux-x64。
- 分支：只在一个 `claude/*` 工作分支上开发（当前 `claude/webidl-template-leak`）；合并时向 `main` 开 PR，合并提交标题带 `[skip ci]`，何时合并由用户决定。
- 提交署名使用 `Claude <noreply@anthropic.com>`。
