# 执行计划

## S360–S365 鼠标轨迹按真人数据校准（20261210，用户改为由本会话直接实施）

方案与完整要求：[S-mouse-trajectory-calibration.md](S-mouse-trajectory-calibration.md)。用户 2026-12-10 决定：录制 → 分析对比 → A（拟合 profile）与 B（回放变形，可选模式）都做；`getCoalescedEvents` 空数组与整数坐标两处问题本任务不修，只记风险。

```text
S360 录制工具 -> S361 用户录制(人工) -> S362 分析与基线对比 -> S363 A 拟合profile -> S364 B 回放库/replay
                                                        \-> S365(可选) 拖动滑块
```

- S360 录制工具：【状态】已完成（`9dcd48d1a8`）；【文件】scripts/mouse-calibration/recorder.html（单文件，去掉了 serve.mjs）；【证据】旧 SDK 在 Moli 中自动走 3 个试次，3/3 有效，每试次约 260 条事件、约 85 条 pointerrawupdate，secureContext=true。
- S360 补充（20261210）：录制改为不限条数、随时开始/停止（Esc 或停止按钮，未完成试次记 `stopped`），新增滚轮模式；【证据】旧 SDK 冒烟：点击 3/3 有效、第 4 条 stopped、滚轮 1 条有效（旧 SDK 无原生 wheel，用 scrollTop 代替）、第 2 条 stopped。
- S361 用户录制：【状态】已完成（用户 2026-12-10 录三批：`rec-20261210-0656.json` 旧版点击模式 51 条、`rec-20261210-0740.json` 自由操作 101 步、`rec-20261210-0908.json` 自由操作 306 步，均在被忽略的 doc/evidence/mouse-calibration/）；后续补录按 PLAN/S-mouse-trajectory-calibration.md“接手必读 B”处理。
- S362 分析与基线对比：【状态】已完成；【证据】selftest 16/16；真实数据分析见 S367（第一批 search 27 条）、S369（瞄准段拆分 33→57）、S370（两批 240 条）。
- S363 A 拟合 profile（含滚轮节奏）：【状态】已完成（S366 编译实测原生与 JS 逐点一致；S370 修复 Fitts 主运动口径，判别 AUC 0.975→0.933）；滚轮段待用户录滚轮模式后个人化。
- S364 B 回放：【状态】已完成（S366 端到端实测；S369 60Hz 重采样，个人库 240 条；S370 留出判别 AUC 0.701）；已知限制：原生时间缩放 0.8–1.25 倍使帧间隔伸缩。
- S365 拖动滑块（可选）：【状态】未开始；【前置】S362。

## S366 编译后实测与修复（20261210）

- 【状态】已完成（开发版验收；待合并 main）；【前置】S355–S364 合并进 main（PR #2，`43258cf03a`），Actions 运行 48469815425 三平台编译通过。
- 【证据（arm64 SDK 实测）】原生与 JS 逐点对比 S359 12 组/profile 3 组/回放 3 组/200 随机端点最大误差 4.5e-13；输入相关 Node 示例 8 个与页面示例 5 个 PASS；录制页冒烟带原生滚轮 24 次 wheel；端到端回放 41 个 trusted pointermove、页面时间 629ms、真实 28ms。`scripts/huaibao-input-regression.cjs` 修复前 7 过 3 败（失败项正是下列两处 Rust 问题）。
- 【修复】① serde_v8 不遵守 `deny_unknown_fields` → `input.rs` 新增 `Shape`/`check_shape` 逐层检查 mouseMove/wheel/profile/回放库；② `nearest` 误用 `scrollIntoViewIfNeeded` 的居中逻辑 → `scroll_into_view.rs` 新增 `scroll_axis_to_nearest_edge`。记录见 HUAIBAO_UPDATES S366、MOLI_IMPROVEMENTS S366。
- 【修复后证据】Actions 运行 48474432295（`51cea5d3c4`）三平台编译通过；arm64 SDK 实测：`scripts/huaibao-input-regression.cjs` 10/10 通过；原生与 JS 逐点对比 19 组全过（最大误差 4.5e-13）；输入相关 Node 示例 8 个、页面示例 5 个 PASS；录制冒烟（滚轮试次 37 次 wheel、有效）与端到端回放（24 个 trusted pointermove、页面 349ms/真实 17ms）通过。未执行：CI 只做 `cargo build` 不跑 `cargo test`、本机无 cargo，新 Rust 单测未实际运行（其断言的行为已由上述黑盒对等与回归在真实产物上覆盖）；Codex 浏览器 oracle 阻塞。

## S367 自由操作录制与 perform 串联执行（20261210）

- 【状态】已完成（纯 JS 工具；开发版 SDK 冒烟通过）；【前置】S366；用户 2026-12-10 要求改录制页、加自由操作模式，录好的数据同时用于生成（A）和可选回放（B）。
- 【文件】scripts/mouse-calibration/{recorder.html,analyze.mjs,fit.mjs,build-library.mjs,human.mjs,synthetic.mjs,pipeline-test.mjs}、Huaibao/HUAIBAO_INPUT.md、doc/references/HUAIBAO_UPDATES.md、PLAN/S-mouse-trajectory-calibration.md。
- 【证据】`node scripts/mouse-calibration/pipeline-test.mjs` 60/60；`selftest.mjs` 16/16；`node scripts/ghost-cursor.test.mjs` pass 9 fail 0；第一批录制重新分析 search 27、参与统计 24；arm64 SDK 冒烟（录制页点击预览 3/3 有效、自由操作 perform 16 步 0 点错全 trusted、虚拟 35.3s/真实 3.6s；视口滚动 perform 两次命中 trusted）；`node scripts/huaibao-docs-check.mjs` 见 HUAIBAO_UPDATES S367。
- 【后续】已由 S369/S370 承接（第二、三批录制与评估完成）。

## S380 country/locale/时区按 Page 独立生效（20261219）

- 【状态】已完成（arm64 SDK 验收通过；Windows/x64 只构建未运行）。提交 d552802ee0、b7050f485e、002c4b1014，Actions 50432117833。
- 【前置】用户 2026-12-19 要求核对 country 的日期格式。实测发现 locale 未生效、Proxy 泄露等问题。用户要求：每个 Page 独立；不用 JS 层可发现的 Proxy，改在 Rust 层实现；一、二两组（引擎 locale、时区）先做；全部验收通过后合并。
- 【文件】
  - `moli-renderer-v8/src/context_bootstrap/date_locale_runtime{.rs,/bindings.rs,/intl.rs,/intl/locales.rs,/overrides.rs,/locale_methods.rs,/temporal_now.rs,/date/constructor.rs,/date/prototype.rs}`
  - `native_bridge/document.rs`、`script_vm/{document_settings,related_page,post_parse}.rs`、`worker/thread/bootstrap.rs`
  - `moli-time/src/clock.rs`、`moli-browser-profile/src/page_options.rs`
  - `vendor/v8-152.2.0/{src/icu.rs,MOLI_VENDORING.md}`
  - 文档：`Huaibao/MOLI_CONFIGURATION.md`、`bindings/node/index.d.ts`
  - 验收脚本：`scripts/gc-bench/{country-date-probe,s380-*}.cjs`
- 【证据】见 MOLI_IMPROVEMENTS 2026-12-19 / S380。
- 【未做】第三至五组：`navigator.language` 默认跟随、界面文案本地化、字体/语音/键盘，待用户决定。

## S381 Node 绑定加固（20261219）

```text
审查实测(已完成) -> 2 宿主控制防劫持 \
                 -> 3 超时只关单个 Page  +-> CI 编译 -> arm64 验收 -> 文档/更新记录 -> 合并(用户决定)
                 -> 4 退出段错误        /
```

- 【状态】已验收（arm64 SDK）；三平台构建通过，Windows/x64 只构建未运行；待用户决定是否合并。提交 39ac4fc38c、e85b96df3e（首次运行 50447856695 因 `v8str` 需 'static 失败），Actions 50448943318。
- 【前置】用户 2026-12-19 要求审查 Node 绑定；决定做第 2、3、4 条，第 1 条（隐藏 `window.huaibao`）因破坏现有页面调用不做，第 5 条（`evaluate(fn, ...args)`）暂不做。
- 【文件】
  - 2：`moli-renderer-v8/src/context_bootstrap/{huaibao.rs,shared/slots.rs}`、`execution.rs`、`script_vm/{support,runtime_evaluation}.rs`、`runtime/{owner.rs,owner/page_commands.rs,page_surface/commands.rs}`、`moli-core/src/{page/js_evaluation.rs,runtime/embed_support.rs}`、`moli-embed/src/{owner.rs,owner/page.rs}`、`bindings/node/{index.js,index.d.ts}`
  - 3：同上 moli-embed/moli-core/renderer 文件
  - 4：`vendor/v8-152.2.0/src/platform_ext.cc`
  - 文档与示例：`Huaibao/HUAIBAO_PAGE_CONCURRENCY.md`、`Huaibao/examples/host-controls/timeout-node.mjs`、`Huaibao/examples/README.md`、`Huaibao/PUBLIC_FILES.json`、`.gitignore`（仅示例白名单一行）
- 【证据】审查阶段（旧 SDK `dl-s380b`）：页面替换 `window.huaibao` 后宿主 `clock.state()` 返回 `"REPLACED"`；任一操作超 60 秒作废整个 engine；段错误 3/3 复现，gdb 栈为 `render_runtime` 线程 `OwnedIsolate::drop -> v8__Platform__UnwrapClockPlatform` 访问 exit 已析构的静态表。修复后验收见 MOLI_IMPROVEMENTS / HUAIBAO_UPDATES 2026-12-19 / S381。
- 【未做】`page-concurrency-regression.mjs`（需 dev 产物）；主文档只有响应头时关闭要等网络超时，已记 PLAN/DEBT.md。

## S379 按 Chromium 对照修可检测差异（20261217）

- 【状态】已完成（arm64 SDK 验收通过；Windows/x64 只构建未运行）。提交 d3620b696f + d0d52db2c2，Actions 50086262394。
- 【前置】首次浏览器对照（服务器无头 Chromium 130）。用户 2026-12-17 回复“先做这批吧”。
- 【范围】
  - `location.hash`。
  - `document.createEvent` 接口表与 `BeforeUnloadEvent`。
  - `getClientRects` 改为返回 `DOMRectList`。
  - `HTMLDocument` 命名属性。
  - 无 Location 的 3xx：撤出，留在 DEBT。
  - `setMatrix.length` 改回 1（随本批编译）。
- 【文件】
  - moli-dom：`document_nodes.rs`。
  - moli-renderer-v8：`context_bootstrap/{dom_rect_list.rs(新), event_document.rs, events.rs, location_runtime/install.rs, range_algorithms/geometry.rs, range_surface/geometry.rs, remaining_surface/bulk_only.rs, bulk_surface/shell_declarations/shell_01.rs}`、`native_bridge/{document/named_properties.rs(新), document.rs, bindings/node_template.rs, element/geometry/rects.rs, identity.rs, named_access.rs}`。
  - 测试：`forms.rs`、`misc.rs`、`detached_document_and_element_surfaces.rs`。
  - WPT fixture：`form-submit-event-basic.html`。
  - 脚本：`scripts/gc-bench/{s379-probe,s379-named-edge,s379-create-event}.cjs`、`oracle-diff.py`。
- 【证据】
  - s379-probe：与 Chromium 相同 144 项，剩余 9 项为撤出项或驱动差异。
  - named-edge 15/15，createEvent 全表一致。
  - chromium-oracle：一致项 61→71。
  - 回归全部通过。
  - 性能：每次读取 document 属性多约 1.0–1.5 微秒。
- 【下一步】
  - 字体与文本度量（需新增 profile 配置，待用户决定）。
  - 可另查 document 属性读取本身偏慢、引擎作废后 close 段错误。

## S378 上游未接提交第一批：反检测与稳定性（20261217）

- 【状态】已完成（arm64 SDK 验收通过；Windows/x64 只构建未运行）；【前置】S377；用户 2026-12-17 回复“可以 按照第一批做吧”。
- 【范围】12 项：
  - F7 方法 length（扩展到同类 23 处）。
  - F6 Streams catch。
  - B9 onerror。
  - B10 描述符。
  - F3 iframe quirks。
  - N2 Worker Fetch Metadata。
  - D5 WorkerNavigator。
  - N3 statusText（最小版）。
  - S8 动画扫描。
  - S1 布局深度。
  - S7 iframe 泄漏。
  - S9 XHR 流式失败。
  - B19 实测本地不存在，已撤下。
- 【文件】
  - moli-fetch/src/{request,runtime}.rs、moli-fetch/src/blocking/mod.rs。
  - moli-layout/src/builder.rs。
  - moli-webapi-declare/src/{declaration,prototype}.rs、tests/declare.rs。
  - moli-renderer-v8 下 IDB/canvas/classList/xpath/svg 声明、stream_adapter/utils.rs、script_vm/runtime_bindings.rs、worker/thread/dispatch/event_core.rs、host/events/callbacks.rs、child_documents/initial_empty.rs、popups/{navigation,lifecycle}.rs、worker 脚本加载三处、network/policy.rs、navigator declarations.rs、network_host/{browser_response,response/materialize,xhr/*}.rs、element/animations.rs 与 specified_values.rs、child_frame_runtime/{window/proxy_state,document}.rs、script_vm/{runtime_observability,child_document_modulator}.rs、subresource_fetch/streaming.rs，以及相关测试。
  - 新增验收脚本 scripts/gc-bench/s378-accept.cjs。
- 【证据】
  - 修复前 S376 SDK 跑 s378-accept：前 15 项只通过 3 项（均为回归项），S8 耗时 9,951 ms，S7 内存增长 982 MB，S1 段错误退出。
  - Actions 50030136625（提交 5231e7851a）三平台通过。arm64 上：
    - s378-accept 18/18。
    - 深度边界 254 层正常、260 层截断。
    - s376 17/17、s373 13/13、input 10/10、clock 17/17、barrier 通过。
- 【下一步】第二批（F9 字体列表需新增公开配置、F1 UA 样式表、F8 fetch 资源计时、S3 Taffy pin）等用户决定。

## S377 上游 b21b4f05..bdc114a0 未接提交盘点（20261217，只审不改）

- 【状态】已完成（只审）；【前置】S375；用户 2026-12-17 要求“从第 1 项开始，用子代理，目前只审先不做，后续再决定做哪些”。
- 【范围】3,300 个提交。去掉 S375 已审的 44 个；纯 CDP/协议/CI/文档的 521 个按 S217 的范围排除；其余 2,735 个分三组（渲染 854、网络存储 888、DOM/运行时 993），由 3 个只读子代理审查，主线程合并、去重，并复核 10 项。
- 【证据】合并报告：doc/reports/UPSTREAM_UNPORTED_AUDIT_20261217.md；分组报告与逐提交分类：doc/reports/upstream-unported-20261217/（均只在本地）。
- 【结论】
  - 约 25 个 P1 批次：深层 DOM/SVG 栈溢出、Taffy 网格死循环、OPFS 死锁、iframe realm 泄漏、Sec-Fetch/statusText/WS 头大小写等服务端可见差异、UA 样式表/DOMRectList/document 命名属性/iframe quirks/FontFace 等页面可检测差异。
  - 7 项需用户决定：Cookie 默认 Lax、30 秒总超时、内存压力节流（关联 S371）、TouchEvent、WorkerNavigator、Taffy/Stylo 升级、输入事件域。
  - 渲染组 246 个依赖上游新布局架构，整体 DEFER。
- 【未覆盖】
  - 约 1,200 个只按标题或代码前像判断：G1 架构 DEFER 246、G2 待核 214、G3 未核 340，三组 refactor 496。
  - 没有编译、运行和 oracle。
- 【下一步】用户从报告第 6 节挑选批次后，再按 AGENTS 的上游同步流程逐批接入。

## S376 修复审查第 1–6 项（20261217）

- 【状态】已完成（arm64 SDK 验收通过；Windows/x64 只构建未运行）；【前置】S375；用户 2026-12-17 选定“先修 1-6”。
- 【文件】
  - 1：moli-webidl/src/{non_shared_buffer.rs,lib.rs}、moli-renderer-v8/src/blob/parts.rs、context_bootstrap/file_api/file.rs。
  - 2：context_bootstrap/stream_adapter/{readable_state,tee,pipe_owner}.rs。
  - 3：vendor/v8-152.2.0/{src/regexp.rs,src/regexp_ext.cc,MOLI_VENDORING.md}、moli-v8-test-util/tests/regexp_bindings.rs、moli-v8-util/src/{regexp.rs,lib.rs}、native_bridge/element/forms/{validation.rs,validation/pattern.rs}。
  - 4：network_host/async_fetch.rs。
  - 5：xml_serializer.rs。
  - 6：native_bridge/element/media/attributes.rs。
  - 新增验收脚本 scripts/gc-bench/s376-accept.cjs；文档 doc/references/{MOLI_IMPROVEMENTS,UPSTREAM_SYNC}.md、PLAN/DEBT.md。
- 【证据】
  - 修复前 S373 SDK 跑 s376-accept：6/17 通过；pattern 灾难性回溯实测卡住 12 秒。
  - Actions 50002449093（提交 414b12315e）三平台通过。arm64 上：
    - s376-accept 17/17。
    - s373-accept 13/13。
    - huaibao-input 10/10。
    - huaibao-clock 17/17。
    - worker-clock-barrier 2 轮通过。
- 【下一步】审查剩余第 7–18 项等用户另定；DEBT 新增的 follow 模式过滤、内部数组同类写法待排期。

## S375 Codex 上游移植质量审查（20261217）

- 【状态】已完成（只读审查，未改源码、未编译）；【前置】S183–S196、S218–S222、S311；用户 2026-12-17 担心 Codex 的同步没做好，要求用子代理审查。
- 【方法】3 个只读子代理按 layout、网络/消息、DOM/CSS 分域，逐提交对照上游 diff 与本地落点；主线程抽查 11 条关键结论，全部成立。
- 【结论】
  - layout 无接错。
  - 网络/消息：1 处接错（Blob/File 构造）、1 处文档称已接实际未接（`650a15fa7e`）、若干半截。
  - DOM/CSS：主体完整，漏接同域修复（pattern 隔离匹配、XMLSerializer 校验）、媒体 getter 半截。
  - 共 18 项待修，按严重度排序。
- 【文件】doc/reports/UPSTREAM_PORT_REVIEW_20261217.md（本地，未入库）。
- 【下一步】等用户选择要修的项；修复与 S374 合并后统一编译、回归。

## S374 上游小优化：B2、C1、C6（B3 拒绝）（20261217）

- 【状态】已完成（随 S376 合并编译 50002449093，arm64 验收：B2 receiver 回归通过，C1/C6 缓存命中探针内容完整、服务器只收到 1 次请求）；【前置】S372；用户 2026-12-17 选定“先做 B2 B3 C1 C6”，同时要求用子代理审查 Codex 已接的上游批次（结果另记 S375）。
- 【文件】
  - moli-webapi-declare/src/brand.rs、moli-webapi-declare/tests/brand.rs（B2）。
  - moli-renderer-v8/src/network/request_client.rs（C1）。
  - moli-fetch/src/runtime.rs（C6）。
  - PLAN/DEBT.md、doc/references/{MOLI_IMPROVEMENTS,UPSTREAM_SYNC}.md（顺带补回 S373 误删的“必须守住的本地合同”标题）。
- 【证据】无（未编译）。B3 不做的理由见 MOLI_IMPROVEMENTS S374。
- 【下一步】与审查发现的修复合并后，统一编译一次并回归 s373-accept、huaibao-input、huaibao-clock、worker-clock-barrier、gc-bench。

## S373 上游第一批移植：A1 最小版、A2、A3、B1（20261217）

- 【状态】已完成（arm64 SDK 验收通过；Windows/x64 只构建未运行）；【前置】S372；用户 2026-12-16 选定“做第一批，A1 用最小版”。
- 【文件】
  - 新增：moli-renderer-v8/src/html_timer.rs、scripts/gc-bench/s373-accept.cjs。
  - A2：moli-renderer-v8/src/{lib.rs,host/timers.rs}、worker/{abort.rs,global_scope/timers.rs,global_scope/xhr.rs,thread/state.rs,thread/timers.rs,thread/dispatch/worker_messages.rs}、moli-time/src/timers.rs。
  - A1：native_bridge/context_host/{mod.rs,core/bootstrap.rs,host_environment/configuration.rs}、script_vm/input_dispatch/{mouse,keyboard,touch}.rs、context_bootstrap/navigator_runtime/navigator/{accessors,declarations}.rs。
  - A3：context_bootstrap/specs/{registry,types}.rs、context_bootstrap/assets/constructor_templates.rs、context_bootstrap/canvas{.rs,/constructors.rs,/objects.rs}。
  - B1：moli-fetch/src/runtime.rs。
  - 文档：doc/references/{MOLI_IMPROVEMENTS,UPSTREAM_SYNC}.md。
- 【证据】
  - 旧 SDK 基线 `node scripts/gc-bench/s373-accept.cjs`：直接运行时，进程在 `WEBGL_debug_renderer_info()` 处 panic；跳过该调用后 5/13 通过。
  - 第一次构建 49937743628：Windows/arm64 编译通过，因 MOLI_IMPROVEMENTS 链接未入库报告导致文档打包断言失败；x64 下载 V8 预编译库失败。由 e8f5a9ce25 修复。
  - 第二次构建 49941831279：三平台通过。arm64 SDK 上：
    - s373-accept 13/13。
    - huaibao-input-regression 10/10。
    - huaibao-clock-regression 17/17。
    - worker-clock-barrier 2 轮通过。
    - pipeline-test 67/67、ghost-cursor 9/9。
- 【下一步】用户决定是否提交 S372 的 `.gitignore` 放行与两份报告；A1 的消费与 frame 传播、其余 A4–A7/B2–B5/C/D 候选等用户另定。

## S372 官方上游增量盘点（20261216）

- 【状态】已完成（只读盘点与探针，未改源码、未编译）；【前置】S310/S311；用户 2026-12-16 要求“先别做，仔细看完后整合详细报告，再决定做哪些”。
- 【文件】doc/reports/UPSTREAM_SYNC_20261216.md、doc/reports/UPSTREAM_SYNC_20261216_INDEX.md（新，`.gitignore` 单独放行）、doc/references/UPSTREAM_SYNC.md、scripts/gc-bench/{timer-nesting,upstream-probe}.cjs。
- 【证据】`git fetch upstream main --tags` 后 `bdc114a0..23132df7` 824 提交 / 2,009 路径，逐条 `git apply --check`（34 条可直接套用）；旧 SDK（Actions 48474432295）探针：userActivation 点击后仍 false、嵌套 100 层 setTimeout(0) 9.6ms、CanvasRenderingContext2D 可构造、style 自有属性 754、Worker 全局自有属性 214、offsetX/layerX 取整。
- 【下一步】等用户按报告第四节 A1–A7、B1–B5、C1–C6、D 逐项决定；选定后每批单独立 S 阶段、编译和回归。Codex 浏览器 oracle 本轮阻塞（A5–A7 的“应为”待对照）。

## S371 空闲 Page 内存压力维护周期 1 秒改 3 秒（20261210）

- 【状态】已完成（3 秒版随 S373 构建 49941831279 在 arm64 实测：小堆空闲 8.0→3.0%，大堆空闲 225%→约 59–102%，释放后 10 秒内回落；超阈值保护未复测）；【前置】无；用户 2026-12-10 问“isolate 事件循环短超时轮询是否导致并发 CPU 升高”，复核排除轮询，定位到每秒 moderate 内存压力。
- 【过程】方案 A（去掉 moderate，提交 2d7de8c5，Actions 48522305971）arm64 实测空闲大堆 CPU 225%→0.1%，但用户试用后认为“不太行”，决定撤回方案 A、保留原逻辑并把周期改为 3 秒。
- 【文件】moli-renderer-v8/src/runtime/owner_maintenance.rs、scripts/gc-bench/{gc-compare,gc-critical,small-idle}.cjs、doc/references/{MOLI_IMPROVEMENTS,UPSTREAM_SYNC}.md。
- 【下一步】用户同意后触发 Actions，用 `scripts/gc-bench/` 对照 1 秒基线测空闲 CPU、释放后内存与超阈值保护。

## S370 判别评估与 Fitts 拟合口径修复（20261210）

- 【状态】已完成（纯 JS 工具）；【前置】S369；用户 2026-12-10 问“继续参数拟合还是训练模型”，先用判别评估量化差距再决定，第三批录制 306 步。
- 【文件】scripts/mouse-calibration/{discriminate.mjs(新),analyze.mjs,fit.mjs,pipeline-test.mjs}、Huaibao/HUAIBAO_INPUT.md、doc/references/HUAIBAO_UPDATES.md、PLAN/S-mouse-trajectory-calibration.md。
- 【证据】`pipeline-test.mjs` 67/67；`selftest.mjs` 16/16；`ghost-cursor.test.mjs` pass 9 fail 0；`discriminate.mjs` 两批 240 条：缺省 0.997、个人 profile 0.933（修复前 0.975）、回放留出 0.701（AdaBoost AUC）。
- 【后续候选】生成器跳帧采样模型（JS+原生，需编译）；收尾/修正段建模；回放重复风险评估。是否训练生成模型待上述完成后按仅形状 AUC 再定。

## S369 自由操作瞄准段拆分与回放帧重采样（20261210）

- 【状态】已完成（纯 JS 工具；arm64 SDK 实测通过）；【前置】S367；用户 2026-12-10 确认以自由操作为主，要求四处一起改：瞄准段拆分、前置挪开动作进 session/perform、回放按目标帧率重采样、目标宽度沿移动方向。
- 【文件】scripts/mouse-calibration/{analyze.mjs,fit.mjs,human.mjs,build-library.mjs,synthetic.mjs,pipeline-test.mjs}、Huaibao/HUAIBAO_INPUT.md、doc/references/HUAIBAO_UPDATES.md、PLAN/S-mouse-trajectory-calibration.md。
- 【证据】`pipeline-test.mjs` 67/67；`selftest.mjs` 16/16；`ghost-cursor.test.mjs` pass 9 fail 0；第二批录制可用瞄准移动 33→57；arm64 SDK 个人参数 + 回放 `perform` 14/14 命中 trusted、pointermove 间隔中位 16.7ms。
- 【后续】继续录自由操作（累计 500 步以上）；可选：从自由操作滚轮拟合滚轮参数、`preMove.pauseMs` 支持“不停顿”概率、`replay.rs` 缩放后按帧对齐（需编译）。

## S368 冒烟发现的 Moli 布局/事件缺陷（20261210）

- 【状态】未开始（修复需改 Rust 并编译，等用户指示）；【前置】无。
- ① `overflow:auto` 且内容溢出的容器存在时，文档中其后的绝对定位元素的子元素矩形为 0×0（`offsetWidth` 也为 0），`overflow:scroll`/`hidden`、内容不溢出、菜单位于滚动容器内时均正常。最小复现：`<div style="overflow:auto;height:100px"><div style="height:300px"></div></div><div style="position:relative"><b>按钮</b><div style="position:absolute;top:40px;width:170px"><div>选项一</div></div></div>`。影响：真实网站下拉菜单类元素 `click/pointerDown` 报 `NoClickableRect`。疑点：`moli-layout/src/pass.rs` `compute_world_layout_with_scrollbars` 第二轮只清理变化路径缓存，绝对定位子树缓存命中后子盒最终几何未写回。
- ② 元素滚动（滚轮或 `scrollTop` 赋值）不向该元素派发 `scroll`/`scrollend`；视口滚动正常。当前只有 `native_bridge/context_host/rendering_updates.rs` 的 Document 级派发，缺规范的 pending scroll event targets。
- 【恢复条件】用户同意编译后：先写 moli-layout 单测复现①，修根因；②补元素级 scroll 事件；新增回归后在 SDK 上复跑本阶段两条最小复现与 S367 冒烟（去掉 `overflow-y:scroll` 绕过）。

## S357–S359 鼠标输入拟人化（20261210）

用户 2026-12-10 要求：元素输入按方案 B 定位（click 一起改）；新增原生滚轮；鼠标轨迹改为更拟人。三阶段必须串行，均由主线程完成。

- S357 元素输入定位规则：【状态】进行中（源码、手册、d.ts、回归脚本已写，未编译）；【涉及文件】moli-renderer-v8/src/script_vm/{element_click.rs,element_click/actions.rs}、moli-renderer-v8/src/native_bridge/element{.rs,/geometry.rs,/geometry/scroll_into_view.rs}、Huaibao/HUAIBAO_INPUT.md、bindings/node/index.d.ts、scripts/huaibao-input-regression.cjs、HUAIBAO_UPDATES.md；【证据】旧行为实测与回归脚本对旧 SDK 5/5 失败（见 HUAIBAO_UPDATES S357）；【恢复条件】编译后用新 SDK 运行回归脚本 5/5 通过，CDP 元素点击回归不变。
- S358 原生滚轮 `huaibao.input.wheel`：【状态】进行中（源码、手册、示例、d.ts、回归已写，未编译）；【涉及文件】moli-renderer-v8/src/context_bootstrap/huaibao/input.rs、script_vm/element_click/actions.rs（`huaibao_mouse_position`）、bindings/node/{index.js,index.d.ts}、Huaibao/{HUAIBAO_INPUT,HUAIBAO_CONTROLS,HUAIBAO_QUICKSTART}.md、scripts/huaibao-input-regression.cjs；【证据】文档检查 native 33/examples 76 通过；回归对旧 SDK 9/9 失败（变异对照）；【恢复条件】编译后新 SDK 回归 9/9 与 `run.mjs --case input.wheel` 通过。
- S359 轨迹拟人化：【状态】进行中（ghost.rs 与 ghost-cursor.mjs 新算法、手册、d.ts 已写，未编译；JS 统计见 HUAIBAO_UPDATES S359）；【恢复条件】编译后 Rust 单测（含金标准）、ghost-path-regression、新 SDK 上 move-analysis 复测通过；【前置】S358；【现状证据】mouseMoveTo 实测速度恒定（每段 min=med=max 0.2–0.3px/ms）、900px 耗时 3.0–4.4s、事件间隔 6–300ms 随种子变化、单步最大 87px、除首尾外坐标均为小数、点数 11–71 与距离无关；【计划】Fitts 时长、钟形（最小加加速度）速度、约 16.7ms 采样、整数坐标、长距离概率过冲回调；原生与 `scripts/ghost-cursor.mjs` 同步并更新等价测试与手册。

## S356 导航来源一致性修复（20261210）

- 【阶段】：S356；【阶段目标】：主框架脚本导航的 `document.referrer` 与实际 `Referer` 一致、遵守发起文档来源策略；宿主 `goto` 等同地址栏输入（不发 Referer、Sec-Fetch-Site none、Sec-Fetch-User ?1）；【前置依赖】：用户 2026-12-10 要求“先修复，攒多一点再触发编译”；【是否可并行】：必须串行；【当前状态】：进行中（源码与单测已写，未编译、单测未运行）；【证据】：修复前实测见 MOLI_IMPROVEMENTS S356（arm64 SDK 与官方 v1.1.31 CDP 对照，本地HTTP回显）；【覆盖进度】：源码100%，验证0%；【涉及文件】：moli-fetch/src/{request.rs,blocking/mod.rs}、moli-renderer-v8/src/runtime/page_vm/followed_navigation.rs 及其 tests.rs、moli-renderer-v8/src/native_bridge/context_host/navigation.rs、moli-renderer-v8/src/script_vm/child_frame_runtime.rs、moli-renderer-v8/src/runtime/{page_commands.rs,page_surface/commands.rs}、moli-renderer-v8/src/context_bootstrap{.rs,/navigation_serialize.rs}、moli-core/src/runtime/embed_support.rs、moli-embed/src/{owner.rs,owner/page.rs}、Huaibao/examples/host-controls/reset_approval.rs、Huaibao/HUAIBAO_NETWORK.md、bindings/node/index.d.ts、HUAIBAO_UPDATES.md、MOLI_IMPROVEMENTS.md；【所属子代理】：主线程；【是否主线程完成】：是。恢复条件：与 S355 一起触发编译；`cargo test -p moli-fetch`、`-p moli-renderer-v8` 跟随导航单测通过；arm64 SDK 用 `referer-check.cjs` 复测：goto 无 Referer/Sec-Fetch-Site none/User ?1/document.referrer 空，页面 `location.href` 跳转 document.referrer 等于 Referer，`<meta name="referrer" content="no-referrer">` 页面跳转不发 Referer；Codex 浏览器 oracle 可用时补采。待用户决定：是否删除 `goto` 的 `referrerPolicy` 选项；`Sec-Fetch-User` 与 `input.click` 跳转拒绝两项另行处理。

## S355 同一Page连续导航内存泄漏修复（20261209）

- 【阶段】：S355；【阶段目标】：同一Page连续导航内存收敛，作为后续Page轻量回收的前置条件；【前置依赖】：用户确认“必须先修泄漏”并同意弱引用方案，要求暂不编译；【是否可并行】：必须串行；【当前状态】：进行中（JS堆泄漏已修复并实测；残留增长经bpftrace定位为会话历史无上限，已按用户确认实现历史上限50条与同URL同源assign转replace，未编译、单测未运行）；【证据】：Actions 48419649667 linux-arm64产物实测，见MOLI_IMPROVEMENTS S355：JS堆12000次内1.6–11MB不增长，RSS 10500次316MB（修复前620MB），接管12项与行为回归43项全部通过，`MALLOC_ARENA_MAX=1`下残留走势不变；【覆盖进度】：源码100%，JS堆泄漏验证完成，原生残留0%，Windows单测未跑；【超时时间】：90分钟；【步数上限】：120；【涉及文件】：moli-webapi-declare/src/debug.rs、moli-webapi-declare/src/__private.rs、moli-session-history/src/{joint,lib,tests}.rs、moli-history/src/{window,tests}.rs、moli-page-types/src/navigation_history.rs、moli-protocol/src/conn/state/{navigation,tests}.rs、moli-renderer-v8/src/context_bootstrap/location_navigation.rs、Huaibao/HUAIBAO_NETWORK.md、UPSTREAM_SYNC.md、本计划、MOLI_IMPROVEMENTS.md；【所属子代理】：主线程；【是否主线程完成】：是。恢复条件：用户同意后编译；`cargo test -p moli-session-history -p moli-history -p moli-page-types`与`moli-protocol`历史状态单测通过；同一Page不同URL导航200次后`history.length`与`navigation.entries().length`为50、`history.back()`正常，同URL导航20次后`history.length`不变；`cargo test -p moli-webapi-declare --profile quick-dev`通过；Actions arm64 SDK同一Page连续导航12000次RSS与JS堆收敛；多次导航后`configure_webidl`在主文档与iframe仍生效、非法目标报原错误。若仍有残留增长，改用dev版`moli serve`的CDP HeapProfiler对比堆快照继续定位。

## S354 原生调用热路径与TextEncoder优化（20261209）

- 【阶段】：S354；【阶段目标】：在不改变公开行为的前提下降低每次原生WebIDL调用的固定开销（私有键缓存、Attr守卫、宿主槽单次查找、品牌名字表FNV、接管快速返回）并优化TextEncoder.encode；【前置依赖】：S353后用户要求“全做、在二开基础上做、不在本机验证”；【是否可并行】：必须串行；【当前状态】：进行中（源码与文档已提交PR，待用户Windows编译与回归）；【证据】：本机arm64 SDK/官方v1.1.31对照与perf结论见MOLI_IMPROVEMENTS S354；源码未编译；【覆盖进度】：源码100%（跨源外形懒安装未做，见更新记录），验证0%；【超时时间】：120分钟；【步数上限】：150；【涉及文件】：moli-v8-util/src/symbols.rs、moli-webapi-declare/src/{brand,debug}.rs、moli-renderer-v8/src/util.rs、moli-renderer-v8/src/native_bridge/document/attributes/attr_object/instance/accessors.rs、moli-renderer-v8/src/context_bootstrap/constructors/text_codecs.rs、moli-wpt-compat textencoder-basic用例及manifest、本计划、MOLI_IMPROVEMENTS.md、DEBT.md；【所属子代理】：主线程；【是否主线程完成】：是。恢复条件：Windows quick构建通过，`cargo test -p moli-v8-util`、`-p moli-webapi-declare`、`-p moli-curl`及`textencoder-basic`等定向WPT通过，再做30并发CPU/内存对照。

## S353 WebSocket curl运行时按需启动（20261209）

- 【阶段】：S353；【阶段目标】：Page创建时不再预建只服务WebSocket的curl线程/Multi，首个WebSocket连接时才启动，行为与错误合同不变；【前置依赖】：用户确认“用了才启动”；【是否可并行】：必须串行；【当前状态】：进行中（源码已随S354提交PR，按用户要求不在本机验证，待用户Windows编译与回归）；【证据】：worktree分支`worktree-lazy-curl-runtime`改动`moli-curl/src/runtime.rs`、`moli-curl/src/websocket/connector.rs`，新增2个moli-curl单测，尚未运行；【覆盖进度】：源码100%，验证0%；【超时时间】：60分钟；【步数上限】：60；【涉及文件】：上述2个源码文件、本计划、MOLI_IMPROVEMENTS.md；【所属子代理】：主线程；【是否主线程完成】：是。恢复条件：`cargo test -p moli-curl --profile quick-dev`与`cargo check -p moli-fetch`通过，再按AGENTS.md跑quick构建与WebSocket定向回归。

## S352 Huaibao手册公开与SDK交付（20261209）

- 【阶段】：S352；【阶段目标】：按用户确认，把现有Huaibao手册/必要示例与AI入口公开并纳入SDK文档交付，修正失效链接和本机依赖，复用既有二进制；【前置依赖】：用户询问后明确要求提供对应手册；【是否可并行】：与S351状态读取独立，主线程串行编辑；【当前状态】：已验收；【证据】：09c22fac7/48162548850三平台带手册包success，Core/addon摘要保持；实际ZIP含110文件/103文档，506链接和包内Win命令通过；见S-public-manuals.md；【覆盖进度】：100%；【超时时间】：90分钟；【步数上限】：120；【涉及文件】：S-public-manuals.md所列白名单、入口/打包器/工作流及示例；【所属子代理】：主线程；【是否主线程完成】：是。

## S351 Linux发布包运行崩溃（20261209）

- 【阶段】：S351；【阶段目标】：定位/修复远端Linux SDK smoke原生崩溃，并保留编译包避免重复构建取文件；【前置依赖】：S350发布及用户修复请求；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：7045d484f/run48150361083三平台完整编译+SDK烟测及上传全部成功；固定源码包取消Google依赖，32输入/内容/许可及局部check已核；见S-ci-sdk-loader.md；【覆盖进度】：100%；【超时时间】：180分钟；【步数上限】：240（用户追加产物保留及源站退步修复，扩展执行范围）；【涉及文件】：S-ci-sdk-loader.md所列源码、moli_build构建分册/固定源码包及历史计划3分册；【所属子代理】：主线程；【是否主线程完成】：是。


历史阶段按长度分册；下列原阶段标题保留，既有锚点仍可定位。

## S350 提交推送用户公开仓库（20261209）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S349 Node类型注释及GitHub输入（20261209）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S348 独立布局样式字体开关（20261209）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S347 Canvas仅配置返回及音频默认停计算（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S346 指纹返回与执行后端边界（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S345 DLL默认基础开关（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S344 600KB脚本与VM缓存内存对照（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S343 跨Page独立命令调度（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S342 单Browser多Page与iframe隔离单位（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S341 最新clean入口CPU与内存来源（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S340 EXE/DLL一致执行与CPU峰值定位（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S339 实际输入补测与CSS写入优化（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S338 稳定子文档读取试验（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S337 Web API优化方案（20261208，仅方案）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S336 简化auditor后的30并发剩余CPU（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S335 15并发DLL峰值来源调查（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S334 同次 iframe 文档访问刷新去重（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S333 DLL峰值中的Moli成本（20261208）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S332 DLL内部CPU采样（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S331 五路并发 CPU 热点（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S330 并发内存增长定位（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S329 旧计算核心与宿主通知接入（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S328 旧版完整性核对（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S327 原生选择与剩余延迟（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S326 原生完整区间覆盖核查（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S325 逐任务身份与线程耗时（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S324 主文档 Worker 回传与推进分段证据（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S323 iframe 原生 Worker 后端继承（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S322 Worker 时钟同步与 Page 消息互相等待（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S321 DLL 输入耗时核查（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S320 原生后台 Worker 完成通知（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S319 清理输入分段日志（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S318 开发版原生输入超时分段诊断（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S317 布局以外的运行时开销和开发构建（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S316 新增运行时路径静态性能筛查（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S315 原生后台 Worker 与页面虚拟时钟解耦（20261207）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S314 正式 DLL 页面 WebIDL 入口（20261206）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S313 统一 Huaibao 交付产物命名（20261206）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S312 停用 GitHub 上游 EXE 与其它旧工作流（20261206）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S311 首批上游运行时修复（20261206）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S310 官方上游 2026-12-06 增量盘点

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S309 GitHub 三平台 Core 与 Node 构建（20261206）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S308 开发 DLL 重编和过期编译缓存清理（20261206）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S307 单次 click 和分离按压的事件时间戳（20261206）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S306 Huaibao WebIDL 分组与原生函数创建（20261206）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S305 本地 JS 响应正文跨 Page 复用核对（20261205）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S304 原始 JS 文件的 V8 编译缓存试验（20261205）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S303 混淆 JS 的 V8 代码缓存验收（20261205）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S302 600 KiB V8 跨 Isolate 代码缓存试验（20261205）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S301 已启用自动推进的脚本晚发对照（20261205）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S300 Node DLL 导航耗时拆解（20261205）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S299 trace采集还原规则固化（20261203）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S298 新日志独立 collect 脚本（20261203）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S297 WebIDL 日志独立 JS（20261203）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S296 手写 WebIDL trace 补齐（20261203）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S295 OffscreenCanvas 构造调用 trace（20261203）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S294 Worker 原生 trace 与 console 核对（20261203）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S293 JS 递归栈溢出恢复（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S292 Blob Worker 原生栈溢出复测（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S291 注册页响应交付定位（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S290 iframe 子文档就绪状态修复（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S289 常驻 EXE 与 Node DLL 调用成本估算（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S288 正式 DLL 宿主 WebIDL 控制（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S287 正式 DLL 裁剪与导出审计（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S286 Browser 池 CPU 峰值与并行度对照（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S285 DLL Browser 池与 Page 重用实测（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S284 DLL 浏览器和页面创建计时（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S283 自动推进分批与调度优化（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S282 自动推进定时器吞吐核查（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S281 宿主 Cookie、独立时区及 WebIDL 原型编辑（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S280 Page HTTP 超时、重试和最终失败通知（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S279 DLL 重置与重建内存对照（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S278 DLL 热创建耗时口径复核（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S277 开发 DLL 重置与销毁重建耗时对照（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S276 Page 会话重置与主文档事前批准（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S275 DLL Page 创建基线与 reset 成本核查（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S274 正文决策与 Page 清理核查（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S273 复用 Page 的换文档边界核查（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S272 拒绝首页后换 Page 回归（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S271 Huaibao 宿主会话控制（20261202）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S270 Window 内部入口暴露排查（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S269 Huaibao 原生网络耗时采集（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S268 统一 Accept-Encoding 发送与请求观察（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S267 Huaibao 网络请求耗时口径核查（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S266 WebIDL 接管的原实现调用（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S265 清理过期增量编译缓存（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S264 advance 调度热路径优化（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S263 advance 调度成本只读核查（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S262 布局推进开销分项采样（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S261 布局树构造复用与多结构验证（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S260 主文档简单文本排版复用（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S259 首轮静态 iframe 几何复用（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S258 repro-main 主文档推进实测（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S257 repro-page 推进成本核查（20261201）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S256 恢复用户确认的 20:37 构建（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S255 撤回 S254 iframe 局部布局（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S254 叶子iframe文档的几何增量刷新（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S253 几何布局重复刷新与失效范围修正（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S252 复杂布局及嵌套Shadow/iframe推进验证（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S251 原样页面与混合任务实际推进（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S250 repro-frame长延时UI推进方案（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S249 撤回布局优化与interval合并（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S248 长延时UI推进语义与验证（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S247 原生布局工作状态复用（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S246 按需布局几何读取成本核查（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S245 默认语音与clock.shift（20261130）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S244 官方对照资料来源核查（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S243 浏览器主页兼容性对照流程核查（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S242 原生元素点击与按下释放（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S241 原生深层DOM查询实施（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S240 DLL 原生深层查询接口方案核查（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S239 原生坐标点击使用示例（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S238 closed Shadow DOM 与 iframe 点击能力核查（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S237 ICU4X 中文词典接入与 EXE 修复（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S236 Huaibao 示例 AI 使用入口与完整性核查（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S235 中文文本 ICU4X 警告定位（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S234 开发 WebIDL 作用域与 Worker console（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S233 Worker 原生区间计算接入（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S232 底层分块搜索（20261129）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S181 官方上游接入调查（20261027）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S182 上游原型方法落点规则（20261027）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S183 官方SVG setStdDeviation实现迁移（20261027）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S184 官方Cookie Unicode日期修复迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S185 官方Cookie Unicode日期实施（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S186 官方navigator.languages冻结迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S187 官方Fetch resolver/abort root生命周期迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S188 官方Blob边界修复迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S189 官方Blob构造输入转换迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S190 官方resolver/abort root串行迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S191 官方Worker Fetch abort reason迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S192 官方MessagePort transfer顺序迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S193 child surface/cache回收迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S194 网络body/取消/timing/Bytes内部迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S195 MessagePort完整顺序迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S196 layout内部性能迁移（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S197 上游适配统一验收（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S198 SVG滤镜标量属性实现（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S199 renderer测试图按需编译（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S200 renderer测试辅助独立化（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S201 API参数与纯算法边界（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S202 网络与文件纯逻辑边界（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S203 定向 API 与 WPT 验证规则（20261028）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S150 外部fingerprint未转交（20261018）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S149 常驻池closed恢复（20261018）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S148 dev/CDP 50路导航并发核验（20261018）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S147 外部moli.js Browser连接池（20261018）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S123 指纹与本地资产一次加载（20261015）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S122 Page 启动与加载内存代码归因（20261015）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S121 Core 无画面输出裁剪审查（20261015）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S118 release并发内存实测（2026-10-15）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S119 Node异步完成通知方案（2026-10-15）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S106 异步ABI2与Node完成通知实施（20261015）

详见 [EXECUTION_PLAN_HISTORY_20261209_1.md](EXECUTION_PLAN_HISTORY_20261209_1.md) 中同名阶段，原证据与状态完整保留。

## S120 Browser/Page分组实测（20261015）

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S132-C 原生及Moli合同（限定范围）

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S133-C 原生及Moli限定合同

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S133-O 实时浏览器对照

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S134-C 原生与Moli限定合同

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S134-W 完整WPT送键时序

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S134-O 实时浏览器对照

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S134-S 后续SVG内部几何与命中

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S135-C 功能与整合

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S135-O 实时浏览器

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S136-C 功能与整合

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S136-O 实时浏览器

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S161 可选Worker启动计数填充（20261019）

详见 [EXECUTION_PLAN_HISTORY_20261209_2.md](EXECUTION_PLAN_HISTORY_20261209_2.md) 中同名阶段，原证据与状态完整保留。

## S162 Starbucks 56/74根因调查（20261019）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S163 WebRTC候选结束与56修复

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S164 Renderer编译边界评估

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S165 上游Actions编译历史核查

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S166 最新剩余差异核对

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S167 Canvas原生能力核查

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S168 Canvas配置方案核对

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S169 74的xi异常核查

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S170 Canvas后端核查

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S171 Canvas引擎选项比较

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S172 可拆卸Canvas后端实施

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S173 CDP与DLL创建配置统一

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S174 配置使用手册与更新记录分工

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S175 嵌套配置逐层说明与分支示例

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S176 Page启动脚本与Window数量兼容方案核对

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S177 固定Window裁减候选核查

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S178 DLL持久初始化与子Realm同步可见性

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S179 前置JS修复20/43/59/61

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S180 Dev原生WebIDL调用日志

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S204 dev layout 卡顿定位（20261031）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S205 Starbucks gift 正常资源入口与 3 秒超时归因（20261031）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S206 Starbucks gift 连续滚动卡顿归因（20261031）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S207 Page创建时自动推进虚拟时钟（20261031）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S208 自动时钟网站兼容性修复（20261031）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S209 e-food Trusted Types错误定位与修复（20261031）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S210 NamedNodeMap attributes.length receiver修复（20261031）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S212 Walmart PX 请求头与重放差异

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S213 Moli CDP Kasada `/tl` 对照

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S214 Walmart TimerCallback watchdog 卡顿

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S215 Walmart DevTools 第二包缺失

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S216 官方上游更新盘点（2026-11-28）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S217 运行时上游优化详细清单（2026-11-28）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S218 官方运行时首批实现（2026-11-28）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S231 自有文件校验的共享池实现（2026-11-29）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S230 Page 原生计算与共享线程池方案（2026-11-29）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S229 示例源码与资产集中到 Huaibao（2026-11-29）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S228 指纹配置复核与维护检查（2026-11-29）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S227 指纹配置手册与可运行示例（2026-11-29）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S226 全套配置手册与可运行示例（2026-11-29）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S225 使用手册迁入 Huaibao（2026-11-28）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S224 Huaibao WebIDL 通用注册（2026-11-28）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S223 Huaibao WebIDL 占位实现调试接管（2026-11-28）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S222 DOM 反射 setter 空命名空间写入（2026-11-28）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S221 官方 Shadow DOM 与现有属性反射（2026-11-28）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S220 上游文件读取、消息端口及表单（2026-11-28）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。

## S219 官方运行时后续适配（2026-11-28）

详见 [EXECUTION_PLAN_HISTORY_20261209_3.md](EXECUTION_PLAN_HISTORY_20261209_3.md) 中同名阶段，原证据与状态完整保留。


## S382 Firefox 身份调研（20261219）

- 【状态】调研完成，待用户决定开发范围；计划书见 [S-firefox-persona.md](S-firefox-persona.md)。
- 【前置】用户 2026-12-19 要求：通过配置项让 Page 表现为 Firefox，不二开 Gecko/SpiderMonkey；先列出 V8 内部做不到的项、需要改动的模块与精度问题，写成文档再决定开发。Mac/Safari 后续再看。
- 【文件】`PLAN/S-firefox-persona.md`；对照脚本 `scripts/gc-bench/{firefox-probe.html,firefox-math-probe.html,firefox-oracle.cjs,firefox-diff.cjs,tls-hello-capture.cjs}`。
- 【证据】Firefox 162.0.1 官方 Linux aarch64 包（SHA512 校验通过）、无头 Chromium 130.0.6723.31、S381 arm64 SDK，2026-12-19 采集，结果在 `doc/evidence/firefox-oracle-20261219/`（本地）。

## S383 时钟精度修复（20261219）

- 【状态】已验收（arm64 SDK）；构建 Actions 50495883374，验收与回归见 MOLI_IMPROVEMENTS 2026-12-19 / S383。
- 【前置】用户 2026-12-19 决定先修 S382 §3.8 的两个时钟问题，再考虑 Math 库替换。
- 【文件】`moli-time/src/resolution.rs`、`moli-renderer-v8/src/context_bootstrap/{shared/time.rs,performance_runtime.rs,performance_runtime/install/entries.rs,chrome_runtime.rs}`、`moli-renderer-v8/src/worker/global_scope/performance.rs`；验收脚本 `scripts/gc-bench/s383-accept.cjs`。
- 【证据】`resolution.rs` 单测 7/7（rustc 单独编译，连跑 5 次）；验收脚本在旧 SDK `dl-s381` 上失败 7 项。

## S384 浏览器身份改造交接（20261219）

- 【状态】文档完成，开发未开始，等用户决定先做哪个工作包。
- 【文件】总入口 [S-persona-handoff.md](S-persona-handoff.md)（Firefox、Safari、Mac 版 Chrome 的工作包、文件落点、验收与复现命令）；Firefox 依据 [S-firefox-persona.md](S-firefox-persona.md)；新增脚本 `scripts/gc-bench/{jsc-oracle.cjs,mac-chrome-check.cjs}`。
- 【证据】jsc 2.52.6 与 S383 SDK 实测，结果在 `doc/evidence/firefox-oracle-20261219/`（本地）。
- 【阻塞项】Windows/Mac 真机数据；真机采集入口尚未制作。
- 【20261219 补充】API 表面全量采集：`doc/references/persona-surface/`（Firefox 实测、Safari 由 MDN 数据推得、Chrome Worker 缺口）；覆盖表与未采集项见交接文档 §2.5。
- 【20261219 Chrome 154 复核】改用 Google Chrome 正式版 154.0.8037.92 对照：Math、报错、TLS、HTTP/2 设置一致；确认并登记 C1–C16 共 16 项缺陷（§2.6），均未修，等用户定范围。证据 `doc/evidence/chrome154-oracle-20261219/`（本地）。

## S385 默认 Chrome 身份 C1–C6（20261219）

- 【状态】已验收（arm64 SDK）；Windows 与 linux-x64 的最终编译等用户同意。
- 【前置】用户 2026-12-19 指示“先修 C1-C6”；C7–C16 未授权。
- 【文件】`moli-fetch/src/{blocking/mod.rs,blocking/priority.rs,wreq_transport.rs,wreq_transport/wire_headers.rs}`、`moli-renderer-v8/src/{runtime/page_vm/followed_navigation.rs,network/request_client.rs,network_host/headers/,network_host/image.rs,worker/global_scope/import_scripts.rs}`、四个 `webgl_*.rs`；验收脚本 `scripts/gc-bench/{s385-accept.cjs,headers-diff.cjs}`。
- 【证据】Actions 50515065950；验收 30/30、10 套回归通过，详见 MOLI_IMPROVEMENTS 2026-12-19 / S385。
- 【后续，均待用户决定】窗口初始化提速（跨源外壳与脱离节点方法改为用到才装、全局模板快照小样）；第三方依赖编译缓存；C7–C16。

## S386 差异清单复核（20261221）

- 【状态】复核完成，未改产品代码，等用户定批次。
- 【前置】用户 2026-12-21 上传 `/opt/claude/补齐/MISSING.md` 要求查看。
- 【文件】结论见 [S386-missing-triage.md](S386-missing-triage.md)；探针 `scripts/gc-bench/missing-probe/`。
- 【证据】S385 arm64 SDK 对 Google Chrome 154.0.8037.92 与 159，Linux arm64 有界面，2026-12-21 采集。

## S387 补齐差异清单（20261221 开始）

- 【状态】已完成，A–G 全部实现并在 arm64 SDK 上验收；未合并 main，未编译 Windows 与 linux-x64。
- 【前置】用户 2026-12-21 决定：渲染结果用配置返回，不做真实渲染；乙类既可配置，又要有符合 Chrome 154 的默认值；乙、丙两类全部做。
- 【依据】[S386-missing-triage.md](S386-missing-triage.md)。
- 【批次】均由主线程串行完成，每批单独提交，只编 arm64 验收：

```
A 跨域窗口（U3 U4 U5 G0 E23）
B 报错文字（16 项）
C WebGL 状态（F1 C3 E13 E20 W5，新发现的着色器、getError、getContextAttributes，WebGL1 readPixels 配置键）
D 2D 画布、字体、SVG 文本（C2 G1 E24 E25 E30 命中判断 E39 E42 F2 F3 E21 F4 E49 W7 G2）
E 计时、音频、WebRTC（S2 E48 T1 T3 C9 C10 F7）
F 缺的接口与标签（E16 E27 E34 E35 E40 E43 E55 G4 V2 V3 V5 W2 W3）
G 乙类默认值与配置入口（F5 V1 E14 E15 E18 E19 E22 E38 E52）
```

- 【提交】74f09217e9 至 5f2f7f6b6e，分支 `claude/webidl-template-leak`。
- 【证据】Actions 50983228616（只编 linux-arm64）；结果见 [MOLI_IMPROVEMENTS S387](../doc/references/MOLI_IMPROVEMENTS.md)，剩余差异见 [DEBT.md](DEBT.md) 的 S387 各条。
- 【后续】第二份清单见下方 S388。

## S388 第二批差异、注入范围与单元测试（20261222 开始）

- 【状态】已完成（arm64 已验收；未合并 main，未构建其他平台）
- 【前置】用户 2026-12-22 同意清单全部项目；画布与字体度量默认值、`window` 名字顺序不做；不在本机编译。
- 【依据】[S388-missing-batch2-triage.md](S388-missing-batch2-triage.md)。
- 【批次】均由主线程串行完成：

```
A performance.now() 开销与 Windows 对比脚本
B addInitScript 覆盖 Worker、已加载 iframe
C 清单甲类 A1–A22、window 多余名字、不能 new 的接口、mediaDevices.devices
D 构建流程增加默认关闭的单测选项，逐条对照 Chrome 154 处理失败用例
```

- 【提交】776de78a18 至 e75a978206，分支 `claude/webidl-template-leak`。
- 【证据】单测 Actions 51178582444（9049 条全部通过）；arm64 构建 Actions 51178576912；探针 101 个、回归 10 组结果见 [MOLI_IMPROVEMENTS.md](../doc/references/MOLI_IMPROVEMENTS.md) 的 S388。
- 【后续】合并 main 前需用户同意触发全平台与 dev EXE 构建；懒加载图片是否加载待用户决定；剩余差异见 [DEBT.md](DEBT.md) 的 S388 各条。

## S389 独立请求库（20261225）

- 【状态】已迁出：20261226 移到独立仓库 `huaibaoyy1/huaibao-wreq`（含全部历史、说明与验收记录），本仓库不再包含。两边互不引用，只有外部指纹配置的 JSON 格式约定相同。

## S390 默认身份改为 Chrome 156（20261226）

- 【状态】已随 S391 编译，单测 9049 条全部通过（Actions 51941311326）；[DEBT.md](DEBT.md) 中 S390 的接口差异仍未补，未用真 Chrome 156 对照默认身份。
- 【已改】默认 `User-Agent`、CDP 版本、`sec-ch-ua` 系列（品牌列表由版本推算）为 156；导航、`prefetch` 与图片请求的 `Accept` 补 `image/jxl`；相关单测断言与手册示例。TLS/H2 仍用内置 `chrome_154`，真 Chrome 154–162 二者相同，不需升级底层。
- 【依据】同一测试页实测真 Chrome 154.0.8037.92 与 156.0.8078.80（Linux arm64，关闭实验）：请求头只有上述 `Accept` 与音视频 `Accept-Encoding` 不同；JS 接口新增 11 项、无移除。
- 【下次修复时做】先补 [DEBT.md](DEBT.md) 的“S390 与 Chrome 156 的接口差异”，再编 arm64，跑单测与 `scripts/page-options-regression.mjs`，用真 Chrome 156 对照默认身份。

## S391 linux-x64 打开网页即崩溃（20261226）

- 【状态】已修复，随 `sdk-0.1.1` 发布。
- 【现象】`sdk-0.1.0` 的 linux-x64 包第一次 `goto` http 页面、使用 WebSocket、或配置本地资源与缓存目录时进程终止：`Check failed: IsManagedByPartitionAlloc(object_addr)`。
- 【根因】指针压缩版 V8 包自带 PartitionAlloc shim，动态库内的 `malloc`、`free` 被它接管，`strdup`、`realpath` 仍来自 glibc；libcurl 等用本库的 `free` 释放系统堆内存时触发检查。arm64 与 Windows 的 V8 包没有该 shim。
- 【修复】`moli-renderer-v8/Cargo.toml` 让 linux-x64 改用普通版 V8 包；冒烟测试增加 `.github/scripts/smoke-native-io.cjs`。
- 【证据】GitHub x64 机器：旧包打开网页、WebSocket、资源目录各 3 次全部崩溃（Actions 51940024226、51943312827）；新包后两项各 25 次全部通过，另 3 次各打开 20 个网页也正常（Actions 51943168606）。构建 Actions 51940024223，提交 `5ea42fdd4f`。
- 【代价】linux-x64 失去指针压缩：20 个空白页的常驻内存约 155 MB 变为 183 MB，每页再持有 10 万个对象时约 335 MB 变为 502 MB（Actions 51943385980），与 arm64 同一水平。

## S392 移植上游 8 处兼容性修复（20261227）

- 【状态】arm64 已验收，在分支 `claude/webidl-template-leak`；未合并，未编其余平台。
- 【前置】盘点上游到 `c85ba0b56b`，用 `sdk-0.1.1` 的 arm64 包实测，8 处问题都能复现。用户同意先改这 8 处、只测 arm64；V8 升级到 158 另开一批。
- 【已改】
  - 描述符编号超过 1024 时 WebSocket 连接失败：`.cargo/config.toml` 为 Linux 的 C 依赖定义 `HAVE_POLL`，libcurl 改用 `poll()`。上游 `ba6ad896eb` 是把 curl 从 8.19 换到 8.23，另带 40 多个提交，本批不跟。
  - `document.all` 改为实时集合，每次返回同一对象（`ff6afc3893`）。
  - 赋值 `location` 后、新文档提交前仍读到当前文档的地址；期间新增的历史条目保留（`f8e10f2479`）。
  - `new Worker` 遵守文档的 `worker-src` 及回退指令，被拒绝时异步派发 `error`（`e6a74d0b4b`）。
  - `PerformanceObserver.supportedEntryTypes` 每次返回同一个冻结数组（`5f2527326d`）。
  - `atob` 拒绝不完整的填充（`9f0ef333e9`）。
  - 视频、音频首个请求带 `Range: bytes=0-`，`Accept-Encoding` 随之为 `identity`（`46bc4429eb`）。
  - 样式表声明的字体以样式表地址为 `Referer`（`e6b3083726`）。
  - 验收中补修：策略含 `'strict-dynamic'` 时放行 Worker（对照 Chromium 源码）；跟随跳转前先发布旧文档的事件（`cf8e4fcab6`，SDK 不走该路径）。
- 【证据】arm64 包 Actions 52103739188（`9b1cf1eb48`）：`scripts/gc-bench/s392-accept.cjs` 16 项通过，占用 1500 个描述符时连接正常；原有回归 10 组、页面选项 83 项通过。单测 9059 条全部通过（Actions 52103742057）；渲染核心之外的新增测试 Actions 52103739699、52105122999 通过；协议服务另有 3 条旧测试失败，改动前的 `cdfebffb01` 上同样失败（Actions 52106975504），见 [DEBT.md](DEBT.md)。
- 【性能】与 `sdk-0.1.1` 交替 7 轮取中位数：4000 节点页面读 `document.all` 由 17.7 ms 变为 0.006 ms，改动 DOM 后再读由 15.9 ms 变为 0.15 ms，`supportedEntryTypes` 由 4.4 µs 变为 0.9 µs；启动、开页、跳转、执行、内存均在波动范围内。脚本 `scripts/gc-bench/s392-perf-compare.cjs`。
- 【未验证】未编 linux-x64 与 Windows；未用真 Chrome 逐项对照。编其余平台前先问用户。
- 【回滚】还原提交 `9925fe2a28` 至 `c4386df88a`。

## S393 升级 V8 158 与 Temporal 精度（20261227）

- 【状态】arm64 已验收，在分支 `claude/webidl-template-leak`；未合并，未编其余平台。
- 【前置】S392 完成后用户要求“开始升级 V8 到 158，顺便把 Temporal 精度修了”；范围为先只编译和测试 arm64，不合并、不发布。
- 【已改】
  - vendor V8 由 152.2.0（15.2.124.1）换为 denoland 官方 158.1.0（15.8.62.23），以上游 `6c16bfbed6` 的目录为底三方合并本地桥接；`deno_v8` 用官方 0.6.0，`serde_v8` 0.323.0，删除 `vendor/deno_v8-0.3.0`。没有用上游的 `moli_v8` 包。
  - libc++ 头文件与配置换成 rusty_v8 `v158.1.0` 固定的提交，来源与摘要见 `vendor/v8-158.1.0/moli_build/README.md`。
  - `platform_ext.cc` 补齐 `v8__Platform__NewCustomPlatform` 新增的 `wrap_page_allocator` 参数。C 链接不检查参数个数，漏改能通过编译但会传错值，下次升级必须人工核对。
  - 合成模块求值改为返回 Promise（158 起不返回会中止进程）；Wasm 循环依赖在实例化前拒绝。
  - 去掉 158 已默认开启的 JS 开关。158 默认开启的 JS 特性与 Chrome 156 自带的 15.6.75.54 相同。
  - `Temporal.Now` 由 `moli_v8_platform::install_isolation_policy` 按 Realm 安装取时函数：普通页面 100 微秒，跨源隔离页面 5 微秒，返回整数纳秒。依据 Chromium 156.0.8078.99 的 `V8Initializer::InitializeContext`。`Date` 按 `gin::V8Platform` 固定用 5 微秒档。
- 【证据】arm64 包 Actions 52114418195（`673fe1e644`）：`scripts/gc-bench/s393-v8-158.cjs` 15 项、`s392-accept.cjs`、原有回归 10 组、页面选项 83 项全部通过。单测 9059 条全部通过（Actions 52114429895），没有出现跨 isolate 报错。V8 绑定测试与升级前对照，见 [DEBT.md](DEBT.md) 中的 6 个旧失败。
- 【性能】见 [MOLI_IMPROVEMENTS.md](../doc/references/MOLI_IMPROVEMENTS.md) 的 S393。
- 【未验证】未编 linux-x64 与 Windows；Temporal 精度依据 Chromium 源码，未用真 Chrome 实测。linux-x64 发布前必须重跑 `.github/scripts/smoke-native-io.cjs`。编其余平台前先问用户。
- 【回滚】还原 `53dde4864d` 至本节所在提交。

## S394 对照手册、开发版日志与 Chrome 差异修复（20261227）

- 【状态】Moli 一侧已完成：开发版日志、差异修复、内部属性剔除、手册。Chrome 一侧的同类日志未开始，用户说先不管。
- 【分支】`claude/webidl-template-leak`，未合并。只编译了 linux-arm64，未编 linux-x64 与 Windows，未发布。
- 【前置】用户要求手册能让其他 AI 接手：发现不同时，用 `huaibao` 原生 hook 顶替实现，确认是缺陷后写入待修复清单，再由维护会话修 Rust。
- 【硬性界限】日志只在开发版 exe 里，不得进入正式 DLL，不得让 DLL 变慢；网页不得看到任何内部属性，`window.huaibao` 除外。
- 【已否决】给网页 JS 插记号、注入脚本替换网页函数。用户认为侵入网页 JS 不可取，相关工具已删除，不要再提。
- 【日志】
  - V8 补丁在 `vendor/v8-158.1.0/moli_build/step_trace/`，由 `build-v8-trace.yml` 编译一次（约 1 小时），产物给开发版反复用；改补丁或升级 V8 才需要重编。
  - 写入端在 `vendor/v8-158.1.0/src/step_trace_ext.cc`，原生调用在 `moli-trace`、`moli-webapi-declare/src/trace.rs`，查看工具是 `scripts/trace-view.mjs`。
  - 正式包由 `build-core.yml` 检查，发现日志代码直接失败。
- 【修复】见[更新记录](../doc/references/MOLI_IMPROVEMENTS.md)；没修的在 [DEBT.md](DEBT.md) 的“S394 修复后仍有的差异”。
- 【证据】对照 Chrome 159.0.8154.112 与 156.0.8078.80（Linux arm64）：
  - `trusted-types` 九种环境只差 159 新增的 `createParserOptions`；`engine-visible`、`observable-array`、`detached-nodes` 零差异；`set-html` 只差 `Sanitizer` 的修改方法与 159 新增成员；`scan` 两边都有的 10528 项里不同的从 53 项降到 12 项，没有一项变坏。
  - `own-keys` 扫描 5609 个对象，没有内部名字；2048 个内部名字的陷阱在页面和 iframe 里都没有触发。
  - 单测 9066 条全过（Actions 52161328548），正式包 52159905770，开发版 52159911996，带日志 V8 52138859000；14 组回归与 83 项页面选项全过。
  - 日志命中：重度混淆脚本里埋 10 种差异，全部找到，重复运行无差异；10 个 canvas 交叉画图能指出是哪个、缺哪一轮。
- 【下一步】用户决定：合并并编译 linux-x64、Windows；是否继续做 Chrome 一侧的日志；Windows 开发版要逐步日志时，需另编一份 Windows 的带日志 V8。

## S395 清理内部残留、内嵌 JS 与接口不符（进行中，2026-12-28）

- 分支 `claude/webidl-template-leak`，未合并、未发布，只编过 linux-arm64。CSS 差异按用户要求不处理，半成品在本地引用 `refs/wip/css-chrome156`。
- 已写完：标准 API 不再内嵌 JS（`huaibao` 与 `workerGlobalCount` 按用户决定保留）；事件处理函数统一按登记先后派发；动画、AudioWorklet、URLPattern、VideoFrame、`Observable` 改为 Rust；各接口的参数校验与报错按 Chrome 156 原文；内部不再读取网页可改写的属性。
- 最近一次通过的正式包：52327535138（`3af1b88d94`）。之后的提交以 `f2617d172c` 为最新，单测 52339345959 进行中。
- 对照用例：`scripts/chrome-diff` 的 error-text、call-errors、graph、own-keys、bad-receiver；同步报错回归 `script_vm/tests/browser_api/error_text_chrome156.txt`，事件初始化 `event_init_*`，`Observable` 用 `observable*`。
- 恢复条件：单测全过 → 编 arm64 正式包 → 重跑上述对照与全套回归 → 编开发版 exe → 更新本节与更新记录。

## S396 WebRTC 应答方模拟（代码已完成，待最终包验收，2026-12-28 用户批准）

- 应答方与连接过程全部在 Rust 里模拟，不访问网卡、真实 IP、STUN，不发 UDP。
- 已完成：描述的保存与校验、信令状态机、`addTrack`、`getStats`、同一窗口内两个连接互通（ICE、DTLS、连接状态依次变化，数据通道收发消息）；对端不在本页时停在 `checking` 后变 `failed`。限制见 [DEBT.md](DEBT.md)。
- 依据：Chrome 156 实录 `doc/evidence/s396/`。
- 恢复条件：最终包上用 `probe-*.js` 与 Chrome 各跑一遍，并跑 `scripts/webrtc-gathering-regression.mjs`。

### S396 断点（2026-12-28 更新）

- 状态：已合并进 `main`（PR #7），随 `sdk-0.1.2` 发布，构建自 `769c420160`（run 52399098113）。linux-arm64 已验收；linux-x64 与 Windows 只过冒烟测试，没有跑完整回归。
- 单测：run 52387720475 全部通过。
- 正式包：run 52385701559（`5e43635f93`）。之后的 `30d37532de` 只改带调试协议的构建，不影响正式包。
- 对照 Chrome 156：结构 19396 项差 132，基本是保留的蓝牙与分享接口；约 4500 个对象的自有属性里没有 Moli 内部名字；IndexedDB、Trusted Types、ServiceWorker 事件、脱离文档的节点为 0 差异；内部调用探测 161 项差 12。
- WebRTC 探针 11 组：9 组一致，1 组只差随机凭据，1 组只差两端事件的先后。
- 时钟、内存、输入与隔离回归脚本全部通过；性能与 2026-12-27 的包相比最多慢 2%。
- 未做：`scripts/audio-ownership-probe.js`、`scripts/webrtc-gathering-regression.mjs`、本阶段最终代码的开发版 exe、部分新接口的回归单测。
- 剩余差异见 [DEBT.md](DEBT.md)。

## S397 Windows 开发版接入函数与逐步日志（已完成，随 `sdk-0.1.3` 发布，2026-12-28 用户要求）

- 原因：`sdk-0.1.2` 的 Windows 开发版链接官方 V8，只有原生调用日志，没有函数进出和逐步记录。
- 已完成：`build-v8-trace.yml` 新增 `win32-x64`；`build-core.yml` 新增 `platforms=win32-x64-dev`，只编 Windows 开发版并链接带日志 V8；`scripts/step-trace-regression.mjs` 在真实页面上核对每一档日志，arm64 开发版已通过。
- 已完成：原生函数兜底记录（`function.rs` 的 `FunctionCallback` 适配处）、Chrome 日志采集与比对、还原工具。提交 7eea7bdd0a 的 arm64 开发版已验：回归脚本通过，9171 个接口成员漏记 0，开关日志网页结果一致，1760 万条日志可处理。
- 发现并修正：未捕获 `DOMException` 的报错文字写反（d40880e1da），**`sdk-0.1.2` 正式包受影响**，需随新版发布。
- Windows 开发版：带日志 V8 run 52408159589，开发版 run 52421111711（`ed5e2a04be`），在 Windows 上三档日志检查通过，已换进 Release `sdk-0.1.2` 并重新下载核对摘要。
- 含修正的 arm64 开发版 run 52419679584、arm64 SDK run 52421535333（`5a741663af`）已验收：7 种未捕获报错与 Chrome 156 逐字相同；与 0.1.2 对照约 4.5 万项无差异；10 套回归脚本通过；SDK 内无日志字样。
- 单测 run 52421539430：渲染核心 9123 条、存储 42 条全部通过。
- 还原复现：重度混淆脚本还原 154 步、缺失 0 步，原脚本与还原脚本在 Chrome 156 中画布、文字宽度、SHA-256 相同。
- `sdk-0.1.3`：构建自 `54d63707e3`（run 52593385568）。linux-arm64 重跑验收通过：7 种未捕获报错与 Chrome 156 逐字相同，与 0.1.2 对照约 3.4 万项无差异，10 套回归脚本通过。linux-x64 与 Windows SDK 通过冒烟测试，Windows 开发版三档日志检查通过。
- 注意：带日志 V8 的产物只保留 90 天，过期后开发版构建会报错并提示重编；正式包不依赖它。

## S398 页面 WebSocket 改用 wreq，移除 curl（arm64 已验收，待用户决定三平台与发布，2027-01-02 用户批准）

- 原因：网页请求早已走 wreq，只有页面 WebSocket 还用 curl，TLS 指纹与 Chrome 完全不同。
- 已完成：`moli-fetch/src/wreq_transport/websocket.rs` 负责握手，`moli-websocket/src/frames.rs` 自写帧编解码；删除 `moli-curl` 包和 `curl`、`curl-sys`、`libnghttp2-sys` 等依赖；流式响应不再套 curl 的 `Easy2` 容器。
- 正式包：run 53231168032（arm64，`dc583cbea0`）。此后的提交只改回归脚本与文档。
- 单测：run 53231170349，渲染核心 9123 条、存储 42 条全部通过。首轮发现一处退步并已修：连续发送大量数据时读取轮不到，服务器的关闭帧处理过晚；现在每帧让出一次。
- TLS：与 Chrome 156.0.8078.80 的 ClientHello 比对 4 次，套件与扩展 0 差异，不再发送 17613。
- 黑盒：`scripts/websocket-regression.cjs` 20 项在新包和 `sdk-0.1.3` 上都通过（收发长度、分片、背压、畸形帧、握手被拒、代理、证书校验、关页断开）。
- 稳定性：4000 次开关后描述符和线程数回到起点，内存与 0.1.3 相同；占用 1500 个描述符后仍能连接。
- 旧回归：10 套通过；与 0.1.3 对照约 3.4 万项，除随机值外无差异（用修复前的包 run 53228314733 对照）。
- 网络单测：`moli-websocket` 78 条全过；`moli-fetch` 387 条通过，17 条失败，改动前就失败，见 [DEBT.md](DEBT.md)。
- 恢复条件：用户同意后 `platforms=all` 编译，再合并、发布。

## S399 iframe 限制与权限审查；深层选择器提速（2027-01-02）

**审查**（完成）

- 第二轮覆盖 137 种 iframe 设置，每种自动枚举约 1850 项；另有 515 组真实动作、60 种 `src` 写法、92 项载入后改属性。
- 结论、Chrome 判定规则与修复顺序：[IFRAME_PERMISSIONS_DIFF.md](../doc/references/IFRAME_PERMISSIONS_DIFF.md)。
- 证据：`doc/evidence/s399/full/`，含 Chrome 159 样本，修复后直接比对，不必重新下载 Chrome。
- 补查：90 格策略交叉表、70 格设置交叉表、850 个漏跑的 WPT 用例，数据在 `doc/evidence/s399/`。WPT 重跑工具：`scripts/wpt-chrome/run.cjs`。

**修复**（arm64 已验收，提交 `bd1bf02d30`；三平台编译与合并待用户同意）

| 内容 | 主要提交 |
| --- | --- |
| 卡死、崩溃、锚点、错误页、`X-Frame-Options` | `0bf4e95f05`、`23d8eb972b` |
| 子框架 CSP 拦截、违规事件、继承、`csp` 属性 | `12332e7601`、`cc54537421`、`2f1ca1b2be`、`9e7eac0a1e` |
| `sandbox`、权限名单与查询 | `21170cbd86`、`0b43d44793` |
| `Referer`、`document.referrer`、cookie、`srcdoc` 标准模式 | `a05c6d0af8`、`a23ede8a9c`、`0ac87589c5` |
| 元素归属、跨源 `contentDocument` 泄漏 | `21e264510c` |
| Trusted Types 按节点所在文档检查 | `2879c36fff` |
| `eval` 报错文字、默认策略缺回调、空定时器、`chrome.app` 出现时机 | `134beefb89`、`d01dc64fe1`、`bd1bf02d30` |

- 单测：全量通过（Actions 53282792775）；网络包 `moli-cookie-jar` 171 项全过，`moli-fetch` 仍只有改动前就有的 17 条失败。
- WPT：三组 1459 个用例全过数 873 → 1074，无退步、崩溃、卡死。
- 与 Chrome 159 对照（修复前 → 后的不同项）：`srcdoc` CSP 310 项 88 → 17；载体交叉表 2477 项 576 → 217；`referrer` 498 项 179 → 13；沙箱动作 518 项一致 296 → 444。
- `default` 策略与 `eval` 10077 项：除按 156 保留放行的 `'trusted-types-eval'` 外一致（对照 Chromium 156.0.8078.79 源码）。
- 回归：输入 10 项全过；选择器随机页面 85276 条命中与修复前相同。
- 剩余差异见 [IFRAME_PERMISSIONS_DIFF.md](../doc/references/IFRAME_PERMISSIONS_DIFF.md) 的“没有改的差异”，简化见 [DEBT.md](DEBT.md)。
- 恢复条件：用户同意后 `platforms=all` 编译，再合并、发布；“没写 `SameSite` 的 cookie”等用户决定。

**选择器**（arm64 已验收，提交 `142b24988e`：单测 9123 项、随机页面 368757 条命中新旧相同、深层查询 14 项、原生点击 19 项、输入回归 10 项全过；三平台编译与合并待用户同意）：见 [MOLI_IMPROVEMENTS.md](../doc/references/MOLI_IMPROVEMENTS.md)。
