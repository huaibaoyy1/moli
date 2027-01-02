@AGENTS.md

# Claude Code 补充约定

`AGENTS.md` 主要是为 Codex 写的，Claude 在本仓库遵守其中其余规则；下面几条是 Claude 与 Codex 并行开发时的差异，只适用于 Claude，不改变 `AGENTS.md` 对 Codex 的约束。

- 浏览器对照（首选）：Google Chrome 正式版。固定放在 `/root/.claude/tools/chrome/<完整版本号>/chrome`，先用已有的，不重复下载、用完不删程序；只在确实需要新版本时才下载并放到同一目录。用完关闭自己启动的进程，清掉临时 profile（`/tmp/chrome-diff-*`）。官方源只提供最新正式版，与默认身份（156）版本不同时，只在版本差异本身上参考同版本的 Chrome for Testing。用 Xvfb 有界面运行，入口 `scripts/gc-bench/firefox-oracle.cjs chrome`，证据写明完整版本号与“Linux arm64”。平台相关项仍须 Windows 真机。不用 Chrome for Testing 或无头模式下结论，它们会产生假差异。
- 对照流程与工具：见[对照手册](doc/references/CHROME_DIFF_HANDBOOK.md)，新的行为对照用 `scripts/chrome-diff/run.cjs`，不再另写一次性脚本。
- 浏览器对照（旧脚本）：`AGENTS.md`“浏览器验收环境”中的 Codex 浏览器要求不适用于 Claude。Claude 用服务器上的 Playwright 无头 Chromium（模块 `/root/.claude/tools/ui-shot/node_modules/playwright`，浏览器 `/root/.cache/ms-playwright/chromium-1140`）作 oracle，不再因缺少 Codex 浏览器标“阻塞”。只打开本机测试服务器、用临时独立 profile，不连接用户个人电脑上的 Chrome。证据写明“服务器无头 Chromium <版本>”和采集时间，不写成“Chrome 通过”。该版本比 Moli 模拟的 Chrome 旧约 20 个大版本：长期稳定的行为可作 oracle，新特性只作参考并注明。对照脚本：`scripts/gc-bench/chromium-oracle.cjs`。
- 对齐范围：用户点一个方向时，由 Claude 找出同类的全部内容，不等用户逐条提醒，也不扩大到无关功能。
  1. 列清单：标准里的属性、指令、取值；WPT 全仓库按功能名搜索（不只同名目录）；源码里有没有对应处理。
     单层清单不够，必须再做交叉表：“在哪里设置”乘以“设置了什么”（iframe 就是 `srcdoc`、`blob:`、`data:`、`about:blank`、同源、跨源 × CSP、Trusted Types、沙箱、权限、来源策略）。每一格写“测过 / 不做及原因 / 没测”，不留空格。
     用户举的例子只当作一格：补它的同时，把同一行、同一列的其余格子一起查完，并主动说出用户没提到的分支。
  2. 跑这个功能的 WPT：`node scripts/wpt-chrome/run.cjs <SDK目录> <临时工作目录> --only <用例地址正则>`（先加 `--list` 确认范围）。WPT 不查的报错文字、默认名单等细节，用真 Chrome 对照。
  3. 交给用户一张表：要做哪些、哪些可以不做（Moli 本来没有的功能）及原因、哪些没测。用户定了再改。
  4. 改前用 `--out` 存结果，改完用 `--base` 比对，有退步不得请求合并。WPT 不进构建，不要求满分，不做全量跑；排除项在 `scripts/wpt-chrome/scope.json`，必须写原因。
- 编译：服务器没有 Rust 工具链，`build-windows.bat` 和本地 `cargo` 门槛无法执行。改了 Rust 就推送分支并运行 `gh workflow run build-core.yml --repo huaibaoyy1/moli --ref <分支>`，下载 `huaibao-node-linux-arm64` 产物做运行验收；Windows/x64 只能确认编译通过，报告里注明未运行。
- 构建范围：测试阶段只编译 arm64（上面命令的默认值）；arm64 验收通过后先问用户，同意后才加 `-f platforms=all` 编译 Windows 和 linux-x64。
- 分支：只在一个 `claude/*` 工作分支上开发（当前 `claude/webidl-template-leak`）；合并时向 `main` 开 PR，合并提交标题带 `[skip ci]`，何时合并由用户决定。
- 提交署名使用 `Claude <noreply@anthropic.com>`。
