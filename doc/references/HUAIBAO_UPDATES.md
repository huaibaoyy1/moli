# Huaibao 更新记录

## 2026-12-19 / S381 宿主控制防劫持与 page.setDefaultTimeout（arm64 SDK 已验收）

- 问题：Node 的 `page.huaibao.clock/timers/input` 原来拼成 `huaibao.xxx()` 字符串交给 `evaluate`，解析的是页面上的 `window.huaibao`。页面替换或修改它后，宿主拿到的是页面伪造的结果（实测 `clock.state()` 返回 `"REPLACED"`）。超时不可配置。
- 变化：
  - 新增原生命令 `huaibaoControl {page, group, method, args}`。各 Window Realm 安装 `huaibao` 时把原生方法复制进私有槽，宿主表达式以 `huaibao` 形参绑定这张表，页面无法读取或修改；组名、方法名只接受纯 ASCII 字母。Node 侧方法名、参数、返回值、同步 TypeError 合同不变。
  - 新增 `page.setDefaultTimeout(ms)`，语义见 MOLI_IMPROVEMENTS S381。原生因硬截止关闭 Page 时，Node 侧同步标记为已关闭，之后 `close()` 直接 resolve。
  - 页面内 `huaibao.*` 的用法与可见性不变（用户 2026-12-19 决定不隐藏 `window.huaibao`）。
- 调用方迁移：无需修改；需要长 Promise/慢页面时调用 `setDefaultTimeout`。
- 使用章节：[HUAIBAO_CONTROLS.md 调用路径](../../Huaibao/HUAIBAO_CONTROLS.md)、[超时与卡死的Page](../../Huaibao/HUAIBAO_PAGE_CONCURRENCY.md#page-timeout)、`bindings/node/index.d.ts` 的 `Page.setDefaultTimeout`；示例 [timeout-node.mjs](../../Huaibao/examples/host-controls/timeout-node.mjs)。
- 已验证：`s381-accept` 中 5 项防劫持检查全部通过（修改子对象、替换全局、`delete` 后换成抛错 getter、替换 `JSON` 与 `Promise.prototype.then`、导航与 iframe 后的新 Realm，且页面读不到私有表）；非法组名被拒绝；其余证据见 MOLI_IMPROVEMENTS S381。
- 未验证：Windows/x64 只构建未运行；页面仍可通过 `'huaibao' in window` 识别 Moli（已知并接受）。

## 2026-12-10 / S370 判别评估工具与 Fitts 拟合口径修复（工具已验收）

- 问题：profile 的 Fitts 与速度曲线描述“主运动”，生成器再叠加修正子运动时长；`fit.mjs` 却按含修正的总时长拟合，修正时间被算两次，按个人 profile 合成的轨迹时长约为真实两倍、速度峰值过早。
- 变化（纯 JS 工具，无原生/公开 API 变更）：`analyze.mjs` 新增主运动时长/速度曲线与主运动口径 `fittsPrimary`（报告的 Fitts 仍为总时长口径）；`fit.mjs` 改用主运动口径；新增 `discriminate.mjs` 判别评估（缺省算法、个人 profile、回放留出三组，含仅形状一轮）。
- 调用方迁移：已有 `profile.json` 需用 `fit.mjs` 重新生成，旧文件的 fitts/velocityShape 偏大偏早；结构不变。
- 使用章节：[个人校准](../../Huaibao/HUAIBAO_INPUT.md#input-personal-profile)第 7 步；方案见 [S-mouse-trajectory-calibration 6.8](../../PLAN/S-mouse-trajectory-calibration.md)。
- 已验证：`pipeline-test.mjs` 67/67（新增总时长一致检查，变异对照可拦下旧口径）、`selftest.mjs` 16/16、`ghost-cursor.test.mjs` 9/0；两批自由操作 240 条判别：个人 profile AUC 0.975→0.933（AdaBoost），回放（留出）0.701，缺省算法 0.997。
- 未验证：判别只用简单分类器，不代表任何真实检测系统；回放重复使用风险未评估；跳帧采样模型未做（需改生成器与原生、需编译）；Codex 浏览器 oracle 阻塞。

## 2026-12-10 / S369 自由操作瞄准段拆分、前置挪开动作、回放帧重采样（工具已验收，待更多录制）

- 问题：第二批自由操作录制 101 步按 S367 规则只得到 33 条可用移动（“边移动边滚动”整条排除 42 步、“找目标”26 步）；实际多数是点完先把鼠标挪开再瞄准的真实习惯。回放库沿用录制时 144Hz 的派发节奏，与 Moli 声明的 60Hz 不一致。宽目标按短边算 Fitts 宽度。
- 变化（只改 `scripts/mouse-calibration/` 纯 JS 工具，无原生/公开 API 变更）：
  - `analyze.mjs`：每步拆成前置动作与瞄准移动，瞄准段作为真实样本；统计前置挪开的概率、幅度、方向与停顿；中途停顿只在瞄准段内统计；瞄准段目标宽度沿移动方向取值；报告列出瞄准段拒绝原因。
  - `fit.mjs`：`session.preMove = {probability, amplitudePx, directionBins, pauseMs}`，`DEFAULT_SESSION` 同步。
  - `human.mjs` 的 `perform`：不需滚动的点击按 `session.preMove` 概率先挪开再瞄准。
  - `build-library.mjs`：`--frame-ms`（缺省 60Hz）按帧重采样原始采样，帧距写入 `library.source.frameMs`（原生库结构不变，`source` 本就允许任意 JSON）。
- 调用方迁移：旧 `session.json` 缺 `preMove` 时 `perform` 不做挪开动作（按缺省 session 使用时概率 0.15）；建议用 `fit.mjs` 重新生成。`build-library.mjs` 缺省输出从“录制派发节奏”变为 60Hz 重采样。
- 使用章节：[个人校准](../../Huaibao/HUAIBAO_INPUT.md#input-personal-profile)；方案细节见 [S-mouse-trajectory-calibration 6.7](../../PLAN/S-mouse-trajectory-calibration.md)。
- 已验证：`pipeline-test.mjs` 67/67、`selftest.mjs` 16/16、`ghost-cursor.test.mjs` 9 通过 0 失败；第二批数据可用瞄准移动 57 条、profile 仅滚轮段缺省；arm64 SDK 上个人 profile/session + 回放库 `perform` 14 次点击命中且 trusted，页面 pointermove 间隔中位 16.7ms。
- 已知限制与未验证：原生回放 0.8–1.25 倍时间缩放让帧间隔伸缩（需改 `replay.rs`、需编译）；挪开后停顿多数为 0，对数正态无法表示，暂用缺省 60ms；自由操作中的 373 次滚轮尚未用于拟合滚轮参数；覆盖表 48 格中仅 7 格 ≥3 条，回放多数仍会兜底合成；Codex 浏览器 oracle 阻塞。

## 2026-12-10 / S367 自由操作录制、动作节奏拟合与 perform 串联执行（工具已验收，待第二批真实录制）

- 问题：第一批真实录制（51 条点击）中 27 条是目标在起点抬起后才出现导致的“找目标”移动；“抖动”拟合的是路径高频残差而非手抖，会与弯曲/修正重复；帧距照搬录制环境的 144Hz 会与 Moli 指纹声明的刷新率冲突；点击模式只覆盖单次移动，学不到真实网页里动作之间的停顿与滚动衔接。
- 变化（只改 `scripts/mouse-calibration/` 纯 JS 工具，无原生/公开 API 变更，`huaibao` 与 Node SDK 不变）：
  - 录制页：目标与起点同时预览；距离 40–1300px 对数均匀、方向 0–360° 连续随机；新增“自由操作”模拟网站模式（当前/下一个目标提示，整段记录任务、滚动、点错与打断）。
  - `analyze.mjs`：`search` 标记与 `usable()` 统一剔除；`distanceBin` 按档统计连续距离；`holdRms` 静止微动；`analyzeFree`/`summarizeFree`/`analyzeAll`，自由操作中的移动作为真实样本参与统计、拟合与建库。
  - `fit.mjs`：手抖幅度取静止 RMS；`--frame-ms`（缺省 60Hz）；新增 `DEFAULT_SESSION`/`fitSession`，CLI 同时写 `session.json`。
  - `build-library.mjs`：纳入自由操作的移动，覆盖表固定列出全部距离档。
  - `human.mjs`：新增 `perform(page, actions, options)`，按 profile/session（或回放库）把停顿、滚动、移动、点击串成连贯操作，只调已有原生入口、全程虚拟时钟。
- 调用方迁移：`profile.json` 结构不变（schemaVersion 1），旧录制文件仍可分析（无 `previewAt` 的点击试次照常处理，旧数据中的“找目标”试次会被剔除，有效样本数下降属预期）。`fit.mjs` 拟合的 `sampling.frameMs` 不再取录制值。
- 使用章节：[个人校准](../../Huaibao/HUAIBAO_INPUT.md#input-personal-profile)（录制三模式、session、perform 例与已知限制）；方案细节见 [S-mouse-trajectory-calibration 6.6](../../PLAN/S-mouse-trajectory-calibration.md)。
- 已验证：`pipeline-test.mjs` 60/60、`selftest.mjs` 16/16、`ghost-cursor.test.mjs` 9 通过 0 失败；第一批录制重新分析 search 27 条；arm64 SDK（Actions 48474432295 产物）冒烟：录制页点击预览、自由操作 16 步由 `perform` 自动完成（4 步需滚动）、视口滚动场景两次点击命中且 trusted；导出数据经 analyze/fit/build-library 处理。
- 发现的 Moli 缺陷（未修复，记入执行计划 S368）：内容溢出的 `overflow:auto` 容器存在时其后绝对定位元素子盒矩形 0×0（下拉选项不可点）；元素滚动不派发 `scroll` 事件。
- 未验证：真实用户的第二批录制与 A/B 统计对比；Codex 浏览器 oracle 阻塞。

## 2026-12-10 / S366 编译后实测与修复：嵌套未知字段、视口外元素居中（开发版已验收）

- 实测（Actions 运行 48469815425，三平台编译通过；arm64 SDK 在本机执行）：
  - 通过：原生与独立 JS 逐点对比 S359 12 组、profile 3 组、回放 3 组、200 个随机端点 profile，最大误差 4.5e-13（容差 1e-8）；输入相关 Node 手册示例 8 个、页面示例 5 个（含新增 `input.loadTraceLibrary`、profile 例）全部 PASS；录制页冒烟带原生滚轮（滚轮试次 24 次 trusted wheel、判定有效）；端到端“录制→建库→loadTraceLibrary→mouseMoveTo({replay})”：页面收到 41 个 trusted pointermove、末点为目标、页面时间跨度 629ms、真实耗时 28ms（虚拟时钟快进）。
  - `scripts/huaibao-input-regression.cjs` 9 例 6 过 3 败，原因如下。
- 问题与修复：
  1. **嵌套未知字段被静默接受**：serde_v8 反序列化结构体时按字段名逐个取属性、不遍历其它键，`#[serde(deny_unknown_fields)]` 不生效。受影响：`mouseMove` 的点（手册写“不接收未知字段”，旧代码起就未生效）、`wheel` 的步骤、`profile` 所有嵌套段、回放库每条轨迹。修复：`input.rs` 新增静态结构表 `Shape` 与 `check_shape`，四个入口在 serde_v8 解析前逐层检查——每层必须是普通对象（自身 Realm 的 `Object.prototype` 或 null 原型）且只含列出的自有键（含不可枚举/Symbol），与独立 JS 的 `object()` 一致。**行为变化**：`mouseMove` 的点、`wheel` 的步骤现在必须是普通对象，类实例或自定义原型对象会抛 TypeError（此前只要有对应数值字段即可）。
  2. **视口外元素仍被居中滚动**：标准 `nearest` 对齐实现错误，详见 [MOLI_IMPROVEMENTS S366](MOLI_IMPROVEMENTS.md)。
  3. 回归脚本自身问题：wheel 用例在 `mouseMove` 后没清空事件记录，把 mouseMove 的 pointermove 误判为 wheel 移动了鼠标；探针确认 wheel 不派发任何指针事件。已修正脚本，并新增“嵌套未知字段一律拒绝”用例。
- 同步：`HUAIBAO_INPUT.md` 的 mouseMove、wheel 参数说明补“每项为普通对象”。
- 修复后验证：Actions 运行 48474432295（`51cea5d3c4`）三平台编译通过；arm64 SDK 实测：`scripts/huaibao-input-regression.cjs` 10/10 通过；原生与 JS 逐点对比 19 组全过（最大误差 4.5e-13）；输入相关 Node 示例 8 个、页面示例 5 个 PASS；录制冒烟（滚轮试次 37 次 wheel、有效）与端到端回放（24 个 trusted pointermove、页面 349ms/真实 17ms）通过。未执行：CI 只做 `cargo build` 不跑 `cargo test`、本机无 cargo，新 Rust 单测未实际运行（其断言的行为已由上述黑盒对等与回归在真实产物上覆盖）；Codex 浏览器 oracle 阻塞。

## 2026-12-10 / S363–S364 个人鼠标校准：profile 合成、真人轨迹回放、滚轮节奏（开发版已验收，待真实录制对比）

- 问题：S359 的轨迹参数是人群常识值，没有和任何真人对比过；用户要求按自己录制的鼠标数据调参（A），并能回放录下的轨迹（B），滚轮也要按自己的习惯。
- 新增公开能力（[当前用法](../../Huaibao/HUAIBAO_INPUT.md#input-personal-profile)）：
  - `generatePath/mouseMoveTo` 新增可选 `targetWidth`、`profile`、`replay`；不传时行为与 S359 完全相同（含随机数抽取顺序，S359 金标准不变）。`profile` 与 `spreadOverride` 互斥；`replay` 与 `spreadOverride`、`moveSpeed` 互斥；显式 null 拒绝。
  - 新方法 [`input.loadTraceLibrary(library)`](../../Huaibao/HUAIBAO_INPUT.md#input-loadtracelibrary)：校验回放库并注册到 Core 进程级注册表，返回 `trace-library-<序号>`；同进程 Page 共用，最多 8 个、LRU 淘汰。Node 包装同名返回 Promise。
  - 回放与 profile 合成得到的点列和 S359 一样交给 Page 虚拟时钟推进，不真实等待。
- 工具（`scripts/mouse-calibration/`，纯 JS）：录制页改为不限条数、随时开始/停止（Esc），新增滚轮模式；`analyze.mjs` 增加主运动到达比例、修正时长、滚轮节奏；新增 `fit.mjs`（拟合 profile，样本 <30 的参数用缺省并列入 `source.fallbacks`）、`build-library.mjs`（建回放库并打印覆盖表）、`human.mjs`（`sampleClick` 点击落点/停顿/按住时长，`wheelSteps` 滚轮步骤）、`pipeline-test.mjs`（端到端自检）。
- 与原方案差异：回放库不走 PageOptions，改为 `loadTraceLibrary` 注册（无 embed/core 传递链改动，`MOLI_CONFIGURATION.md` 无需改动）；回放几何变换简化为“沿弦等比缩放 + 侧向 U(0.9,1.1)”，不做低通分解；profile 未加 64KB 体积上限（各数组长度已限定）。详见 [方案](../../PLAN/S-mouse-trajectory-calibration.md)。
- 调用方迁移：无破坏性变化；`scripts/ghost-cursor.mjs` 新增命名导出 `loadTraceLibrary`（JS 注册表与原生独立）。
- 同步：`ghost.rs` 新增子模块 `ghost/profile.rs`、`ghost/replay.rs`，与 `scripts/ghost-cursor.mjs` 逐步同算法（Rust 单测含 JS 生成的金标准）；`input.rs` 选项解析重构（`plain_object`/`own_value`，profile 与库经 serde_v8 + `deny_unknown_fields` 解析再做范围校验）；`index.js`、`index.d.ts`（`MouseProfile`、`TraceLibrary`、`MouseReplayOptions`、`loadTraceLibrary`）、`HUAIBAO_INPUT.md`、`HUAIBAO_CONTROLS.md`、`HUAIBAO_QUICKSTART.md`；`scripts/ghost-path-regression.mjs` 新增 profile/回放的原生与 JS 对等用例；顺带把 S359 时漏改的 `scripts/ghost-cursor.test.mjs` 4 项过时断言改为 S359 金标准。
- 已验证（纯 JS）：`pipeline-test.mjs` 43/43（拟合 Fitts b 147.4/150、滚轮段内间隔 46.0/45ms，用拟合 profile 重生成的 MT 分布 KS=0.115；回放 20 个种子两两不同、兜底与不带 replay 逐点一致、库校验与 LRU 淘汰）；`selftest.mjs` 16/16；`ghost-cursor.test.mjs` 9 通过 3 跳过（宿主 vm 能力）0 失败；手册两个新页面示例用 JS 实现顶替 `huaibao.input` 执行通过；`node scripts/huaibao-docs-check.mjs` 通过（native 34、examples 79、missing 0）；旧 SDK 在 Moli 中跑录制页冒烟：点击 3/3 有效、停止时未完成试次记 `stopped`、滚轮模式结构正确（旧 SDK 无原生 wheel，用 scrollTop 代替），导出能被 analyze/fit/build-library 处理。
- 未验证：未编译；Rust 单测、`ghost-path-regression.mjs` 原生对等、新 SDK 上手册示例与冒烟中的原生滚轮待构建后运行；没有真实录制数据，A/B 与真人的统计对比待 S361；Codex 浏览器 oracle 阻塞。

## 2026-12-10 / S359 鼠标轨迹拟人化：generatePath/mouseMoveTo 新算法（进行中，未编译）

- 问题（旧 SDK 实测 `mouseMoveTo` 派发给页面的 pointermove，3 个距离×3 个种子）：速度全程恒定（每段 min=med=max 0.2–0.3px/ms，无加减速）；900px 用时 3.0–4.4s；帧间隔随种子在 4–300ms 间变化，单步最大跳 87px；点数 11–71 与距离无关；除首尾外坐标均为小数；LCG 对相邻小种子首个输出几乎相同，seed 1..5 总在同一侧弯曲。
- 新行为（[当前用法](../../Huaibao/HUAIBAO_INPUT.md#input-generatepath)）：Fitts 时长；沿弧长的最小加加速度钟形速度（峰值约 30–50%）；约 16.7ms 帧采样带 ±6% 抖动；中间点整数像素且省略不变帧；控制点按运动方向排序；≥200px 约 35% 概率过冲 3–8%（≤40px）再修正；种子经 fmix32 打散。新算法下 JS 统计（seed 1–5）：50px≈0.3s/17 点，300px 0.6–0.9s，900px 0.8–1.2s/46–68 点；首末段速度约为峰值 3%；帧距中位 16.6–17.2ms；单步最大 35px；过冲 6/15（800px 200 种子中 72 次）。
- 选项语义变化（调用方迁移）：`moveSpeed` 由“速度参数+点数启发”改为平均速度 px/ms，极小值不再因点数超限拒绝，只在自然时长超 86400000000ms 时拒绝；`durationMs` 由“按比例缩放时间”改为“决定总时长，帧距不变、点数随之变化”；`spreadOverride` 缺省由 `min(200,max(2,距离))` 改为 `min(120,max(2,距离×0.25))`。同一 seed 生成的轨迹与旧版不同；依赖旧轨迹逐点值的脚本需更新。方法签名、返回结构、端点与时长合同不变。
- 同步：`moli-renderer-v8/src/context_bootstrap/huaibao/input/ghost.rs` 与 `scripts/ghost-cursor.mjs` 逐步同算法（Rust 单测含 JS 生成的金标准值）；`HUAIBAO_INPUT.md`、`HUAIBAO_CONTROLS.md`、`index.d.ts`。`node scripts/huaibao-docs-check.mjs` 通过。
- 未验证：未编译，Rust 单测与 `scripts/ghost-path-regression.mjs`（原生与 JS 1e-8 对比）待构建后运行；Codex 浏览器 oracle 阻塞，未与真人或 Chrome 轨迹数据做统计对照。

## 2026-12-10 / S358 新增原生滚轮 `input.wheel`（进行中，未编译）

- 原因：S357 后视口外元素仍由原生瞬时滚动露出，页面看不到 wheel；用户要求补原生滚轮供后续拟人滚动使用。
- 新增公开方法（[当前用法](../../Huaibao/HUAIBAO_INPUT.md#input-wheel)）：页面 `huaibao.input.wheel(steps)`、Node `page.huaibao.input.wheel(steps)`，`steps` 为 1..10000 项 `{deltaX?,deltaY?,timeOffsetMs}`。每步在原生鼠标当前位置（从未输入为 (0,0)）复用引擎已有的 wheel 派发：trusted WheelEvent（deltaMode=0），未被 preventDefault 时滚动最近可滚容器并派生 scroll；走 `mouseMove` 同一时钟推进事务，返回与冻结合同相同。
- 已知差异（未处理）：默认滚动瞬时完成，没有 Chrome 平滑滚动动画；不派发旧式 `mousewheel`（Moli 引擎原有行为，CDP `mouseWheel` 同样如此）。
- 同步：`HUAIBAO_INPUT.md` 新章节与双端示例、总手册方法表、`HUAIBAO_QUICKSTART.md`、`bindings/node/index.js`、`index.d.ts`（新增 `WheelStep` 类型）。破坏性变化：无，纯新增。
- 回归：`scripts/huaibao-input-regression.cjs` 新增 4 个 wheel 用例（视口滚动与 trusted/坐标、容器优先、preventDefault、非法参数），对旧 SDK 4/4 失败；`node scripts/huaibao-docs-check.mjs` 通过（native 33、examples 76）。
- 未验证：未编译，新 SDK 运行与手册示例执行待构建后完成；Codex 浏览器 oracle 阻塞。

## 2026-12-10 / S357 元素输入定位规则：不再强制居中滚动与瞬移（进行中，未编译）

- 问题（arm64 SDK `sdk-arm64-leakfix` 实测）：`input.click`/`pointerDown`/带目标的 `pointerUp` 每次都先 `scrollIntoView` 居中（元素已可见也滚：top=900 的按钮使 `scrollY` 0→380，只有 scroll 没有 wheel 事件，按下点固定在视口正中 y=540），再瞬移到中心补一次 mousemove；先用 `mouseMoveTo` 把鼠标沿轨迹移到按钮内 (130,108) 后，`pointerDown` 仍在 5ms 内瞬移到 (160,120) 再按。
- 新行为（[当前用法](../../Huaibao/HUAIBAO_INPUT.md#element-input-position)）：鼠标当前位置已命中目标（含后代、未被遮挡）时原地操作，不滚动、不补 mousemove；否则按最小距离滚入视口（已完整可见不滚，视口外只滚到刚好露出），取可见矩形中心并验证命中后移动过去再操作。CDP 元素点击仍走原居中路径，未改。
- 调用方迁移：无需改调用；想要拟人点击时先 `mouseMoveTo` 移入元素再点击/按下。依赖“点击前页面被居中滚动”的脚本需自行滚动。
- 回归：`scripts/huaibao-input-regression.cjs` 前 5 个黑盒用例；对旧 SDK 运行 5/5 失败且失败点均为旧行为（变异对照通过），新 SDK 待编译后运行。
- 未验证：未编译；Codex 浏览器 oracle 阻塞。

## 2026-12-10 / S356 宿主 goto 改为浏览器发起导航（进行中，未编译）

- 问题：默认 `page.goto(url)` 实为在当前文档执行 `location.assign(url)`，会把上一页当 `Referer` 发出（同源完整URL、跨源origin），首次导航 `Sec-Fetch-Site` 为 `cross-site`；带 `referrerPolicy:'no-referrer'` 时虽不发 `Referer`，`Sec-Fetch-Site` 仍是 `same-origin`。Chrome 的 CDP `Page.navigate`（puppeteer `page.goto`）等同地址栏输入：不发 `Referer`、`Sec-Fetch-Site: none`、`Sec-Fetch-User: ?1`。实测见 [MOLI_IMPROVEMENTS S356](MOLI_IMPROVEMENTS.md)。
- 新行为：`goto` 一律走宿主导航（`HostNavigate`），请求不带 initiator：不发 `Referer`（含重定向）、`Sec-Fetch-Site: none`、`Sec-Fetch-User: ?1`、新文档 `document.referrer` 为空；同 URL 替换当前历史条目。`moli-core` 的 `EmbeddedPage::goto_with_policy(url, approval, no_referrer)` 改为 `goto_with_approval(url, approval)`，`RendererPageCommand::HostNavigate` 去掉 `no_referrer`。
- 调用方迁移：多数调用无需改动。依赖“goto 带上一页 Referer”的调用改为在页面里发起导航（`page.evaluate("location.href = '/next'")`）。`referrerPolicy:'no-referrer'` 仍被 SDK 与 ABI 接受但不再改变行为（与省略等价），是否删除待用户确认（删除会让传该字段的 ABI 调用因 `deny_unknown_fields` 报错）。Rust 宿主示例 `reset_approval.rs` 已改用新方法。
- 使用章节：[HUAIBAO_NETWORK.md](../../Huaibao/HUAIBAO_NETWORK.md) `goto` 段、`bindings/node/index.d.ts` 的 `goto` 注释已同步。
- 未验证：未编译、未运行；Codex 浏览器 oracle 不可用（阻塞），浏览器侧行为依据规范与 Chrome 已知行为。

## 2026-12-09 / S352 手册公开与SDK入口（已验收）

- 现有主手册、各分册、AI快速入口和必要示例按同一清单上传/装配SDK；SDK内以README和Huaibao/AI_QUICKSTART.md说明宿主/页面、dev/release及源码依赖。未增加或修改huaibao运行接口，Core/addon复用已验证产物。
- 本机/业务专用片段与内部历史证据继续留本地；公开示例改用自带profile与通用CDP辅助函数。包内本地HTML示例、链接锚点及文档静态检查通过；远端最终验收结果见后项。
- 已公开7431d96a3，三平台带文档包在Actions 48161768656全部装配/上传成功，每包103个文档/示例文件，原生库及addon摘要保持不变。仅补文档未调用编译器，实际库来自已通过全部三平台SDK烟测的7045d484f；包内元信息分别记录手册与库源码SHA。当前使用入口是Huaibao/AI_QUICKSTART.md和README.md。

## 2026-12-09 / S348 独立布局、样式、字体开关（开发版已验收）

- 新PageOptions三成员与部分reset覆盖、Node类型、quick透传、手册及可运行例同步；不新增或更改huaibao方法/标准原型。Node桥接ABI未变，现有.node复用，开发Core已更新。
- 最终三轮各100项、旧56项/14项定向WPT、双后端、SVG5断言、EXE与Codex IAB CSS样例通过；layout/fonts关闭但保留styles时order仍0/0/83。小样例120次读写全开约95–109ms，推荐组合约3.8–4.1ms，几何按关闭合同为零；不外推真实站点并发收益。release及全量未验。[使用说明](../../Huaibao/HUAIBAO_RENDERING_OPTIONS.md) · 报告（内部历史记录：`doc/reports/RENDERING_OPTIONS_20261209.md`） · 证据（内部历史记录：`doc/evidence/S348_RENDERING_OPTIONS_20261209.json`）。


## 2026-12-08 / S347 配置输出与默认停计算（开发版已验收）

- 配置输出模式及默认关闭音频计算已在当前手册/总索引/Node类型/示例同步；不是新增huaibao全局方法。Node SDK保持ABI，原huaibao.node复用，开发Core已替换；quick EXE示例补齐canvasBackend/audioRendering透传。
- 三轮各56项、14项定向WPT及双后端回归通过；开发EXE/DLL构建成功，Codex IAB接口形状对照完成；release/真实并发降幅未验证。[当前用法](../../Huaibao/HUAIBAO_PROFILE_RENDERING.md) · 报告（内部历史记录：`doc/reports/PROFILE_RENDERING_20261208.md`） · 证据（内部历史记录：`doc/evidence/S347_PROFILE_RENDERING_20261208.json`）。


## 2026-12-08 / S346 配置输出与计算后端边界说明（源码核对）

- 澄清既有profile覆盖不等于关闭执行后端：Canvas读取可提前返回配置，但前序绘制可能已经执行；离线音频仍构造采样及AudioBuffer；WebGL参数模拟不能直接按真实GPU开销估计。当前[指纹手册](../../Huaibao/PAGE_FINGERPRINT.md#canvaswebgl-和音频分区)补充说明，无新增字段/用法或默认行为变化。
- DLL目前尚无完整layout/CSS/本地字体执行开关；阻断资源不是关闭计算。用户希望按Page控制未需要部分，本轮只核实现状，没有擅自实现关闭后的缺值/回退合同。证据见S346（内部历史记录：`doc/evidence/S346_PROFILE_BACKEND_BOUNDARY_20261208.json`），未作新的动态性能测量。

## 2026-12-08 / S343 Node各Page控制独立推进（开发版已验收）

- page.huaibao的clock/input等普通宿主操作沿本Page FIFO执行，不再被同Browser其他Page的goto/evaluate Promise堵住；network/fileChecksum独立control仍可在本Page等待时交付。无新增方法或配置，同Page顺序及Realm合同不改，跨Page先后由调用者显式await协调。
- 共享Browser的每任务finally仅关闭自己的Page；外层等待全部任务后统一关闭Browser，否则会取消其他Page。当前[并行与关闭手册](../../Huaibao/HUAIBAO_PAGE_CONCURRENCY.md)、[可执行示例](../../Huaibao/examples/page-concurrency.mjs)及网络死锁说明同步。原生改动、三轮34项及产物边界见[Moli记录](MOLI_IMPROVEMENTS.md)与S343报告（内部历史记录：`doc/reports/PAGE_CONCURRENCY_20261208.md`）。未重编release，不将旧产物视为支持。

本文件固定记录Huaibao扩展的新增、修改、移除、原因、影响/迁移与实际验证。当前方法和可用示例请读[Huaibao使用手册](../../Huaibao/HUAIBAO_CONTROLS.md)及其分册；历史中的“本文/当时”仅表示对应版本，不作为当前调用合同。Moli PageOptions等配置变更另记[Moli更新记录](MOLI_IMPROVEMENTS.md)。

## 2026-12-07～08 / S332 开发DLL CPU采样（Windows已验收）

- 增加开发版宿主 browser.huaibao.diagnostics.cpu.start()/stop()，默认关闭，通过Rust/V8 owner路由按注册代次采样，无CDP依赖，不安装到页面或原型。进程内同一Core库共享会话，返回分isolate CPU profile及dataLoss；预算与错误见[当前手册](../../Huaibao/HUAIBAO_DIAGNOSTICS.md)和[完整示例](../../Huaibao/examples/diagnostics/cpu.mjs)。
- 正式release在编译期删除CPU模块与命令，Node发布包同时剔除入口与类型；常规WebIDL等原有功能保留。
- 开发EXE/DLL/Node、普通release DLL及Node发布包均已构建；直接DLL75个原预热任务、三轮内部采样无丢失，开发公共接口45项、release6项及默认bundled Core通过，完整示例实际运行。Windows验收，其他平台未运行；不把V8活动权重当完整Rust CPU比例，也没有宣称新的性能收益。报告与证据（内部历史记录：`doc/reports/DLL_CPU_20261207.md`） · 阶段（内部历史记录：`PLAN/S-dll-cpu.md`）。

## 2026-12-07 / S329 原生搜索详情通知与完整区间（Windows开发版已验收）

- 按用户最终确认，全部在Rust提取参数，start固定0，end取同一JS任务及微任务中同TARGET、同候选构造的最大源码END与HEX_WIDTH表值的较大值；已提交的重复Worker仍不创建后端。该规则替代S325/S326当时的固定查表方案。第8个未参与计算的计时参数同时接受整数和小数。
- 新增宿主`page.huaibao.workers.fileChecksum.onFound(handler)`及`onUnsupportedWidth(handler)`，分别交付命中详情和未知宽度。命中仍先向网页Worker派发原候选字符串，然后异步通知宿主；未知宽度只通知宿主、不计算或派发网页message/error。正常未命中继续message(false)。[当前合同、字段及示例](../../Huaibao/HUAIBAO_WORKERS.md#native-file-checksum-callbacks)。
- 两订阅均返回幂等async stop，handler返回false解绑，异常仅记录lastError并停止该订阅；不补历史事件，导航保留订阅但退休旧文档通知，reset/close清理。回调可await page.close，包括当前evaluate正在等待永不完成的Worker Promise。C ABI纯Rust控制通道支持正式DLL源码，SDK只传参和交付；未新建CDP依赖。
- 开发EXE/DLL/Node已构建；140项native结果与3进程78项回调/生命周期回归通过。机器证据（内部历史记录：`doc/evidence/S329_NATIVE_CALLBACKS_20261207.json`）。最终场景多轮和完整验收见阶段记录（内部历史记录：`PLAN/S-native-checksum-complete.md`）；release及其他平台未构建。

## 2026-12-07 / S325 原生搜索正常未命中的消息分类（Windows开发版已验收）

- 用户确认后，native搜索正常未命中从error改为标准message事件的布尔false；命中仍为候选字符串，输入/计算及编码错误仍error。调用方用`event.data === false`处理未命中，不再依赖onerror处理该结果。该消息合同变更已获明确授权。
- 用户最终确认固定查表上限，允许未命中：native从0搜索到HEX_WIDTH表值，移除旧的脚本END/max扩展；首个脚本END与后续重复Worker均不能扩大区间。Rayon切块、TARGET首次接收者及退役取消保持。[当前用法](../../Huaibao/HUAIBAO_WORKERS.md#去重回传和生命周期) · [仅native完整示例](../../Huaibao/examples/worker-backends/native-results.mjs) · 执行与证据（内部历史记录：`PLAN/S-timer-task-identity.md`）。开发EXE/DLL/Node已构建，100项native合同、17项时钟、EXE9项及14项Rust/1项文档测试通过。20轮预热无71次后备链；源识别仍存在整数计时值漏接管，另由S327核查，不宣称全部延迟消除。未验证release或其他平台。

## 2026-12-06 / S314 正式 DLL 页面 WebIDL 入口

- release DLL 的主 Window 和 iframe Window 默认安装 `huaibao.webidl`，与 dev 共用原生注册、转发、撤销、重排和函数创建。页面代码可直接调用，例如通过 `page.evaluate(source)` 执行。注册随 Realm 生命周期清理。 [使用手册](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md)
- `page.huaibao.webidl.run(source)` 继续作为 DLL 宿主入口。原生 trace 日志仍由开发版提供。新 Windows 正式版和既有 Windows 开发版均验证页面接管、iframe、函数创建、重排和宿主调用。Linux 构建未验证。 [DLL 示例](../../Huaibao/examples/webidl-debug/host-node.mjs) · 验收记录（内部历史记录：`PLAN/S-release-page-webidl.md`）

## 2026-12-06 / S306 WebIDL 分组与原生函数创建

- 开发版页面的接管、转发、撤销和重排从 `huaibao.webidlinstall(...)` 等平铺调用迁移为 `huaibao.webidl.webidlinstall(...)` 等分组调用，组内方法名和参数保持一致。DLL 宿主沿用 `page.huaibao.webidl.run(source)`。 [当前用法](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md)
- 两个入口的 WebIDL 对象新增 `createFunction(options, callback)`，支持直接调用、仅构造和两者都支持的模式。V8 提供函数文本和元数据，回调留在创建 Realm。 [函数创建示例](../../Huaibao/examples/webidl-debug/create-function.js)
- 实施与验证状态见 S306 阶段记录（内部历史记录：`PLAN/S-huaibao-webidl-functions.md`）。

## 2026-12-02 / S288 DLL 宿主 WebIDL 控制

- 新增 `page.huaibao.webidl.run(source)`，经现有 ABI 2 向当前主 Window 交付一次同步宿主配置，可接管、调用原实现、撤销或重排。正式版页面全局继续使用原有接口表面。 [时序与用法](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md#webidl-host-run)
- Node 宿主替代传输回归、示例静态检查及 Rust 语法解析通过。按用户要求本轮仅改源码，dev/release DLL 构建与实际运行留待后续。 实施记录（内部历史记录：`PLAN/S-host-webidl.md`）

## 2026-12-02 / S281 宿主 Cookie 与开发版 WebIDL 重排

- `page.huaibao.setCookie('a=1; b=2')` 批量写入原生 jar；空白页面在第一次宿主导航前按目标主机写入。 [宿主控制](../../Huaibao/HUAIBAO_CONTROLS.md#host-session-controls)
- 新增 `huaibao.webidlreorder`，可重排、删减、新增或显式替换原型成员。已有成员保持原描述符和引用，新增 getter/setter 与方法经原生 receiver 检查和类型转换。 [调试手册](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md#webidlreorderprototype-orderedmembers)
- quick EXE、DLL 实际回环与原型表面验收通过，未构建发布版。 运行证据（内部历史记录：`doc/evidence/S281_EMBED_SURFACES_20261202.json`）

## 2026-12-02 / S280 最终请求失败回调

- Node 宿主新增 `page.huaibao.network.onRequestFailed(handler)`。Rust 完成配置所允许的尝试后才交付最终传输错误，控制通道允许宿主按需关闭 Page，旧会话的订阅在重置时关闭。 [失败回调](../../Huaibao/HUAIBAO_NETWORK.md#network-onrequestfailed)
- 开发 EXE、原生回环、宿主类型检查和 SDK 替代传输回归通过，DLL 未构建或运行。 验收证据（内部历史记录：`doc/evidence/S280_PAGE_HTTP_POLICY_20261202.json`）

## 2026-12-02 / S276 Page 重置和解析前正文批准

- 新增 `page.reset(options?)`。同宿主句柄换成空白独立会话。顶层字段合并，省略值沿用最近成功配置，原生代号切断旧请求控制和宿主订阅。 [重置手册](../../Huaibao/HUAIBAO_CONTROLS.md#page-reset)
- `network.onResponse` 支持一次 `beforeParse` 批准。Cookie 与正文先暂存，明确 true 才放行同一响应；`goto` 提供 `no-referrer`。现用 V8 无并行 Page 独立时区入口，重置变更 timeZone 暂未接入。 [网络手册](../../Huaibao/HUAIBAO_NETWORK.md#network-onresponse)
- 开发 EXE、原生回环、既有调用回归、SDK 时序、宿主包类型和文档检查已通过。正式 DLL 未构建或运行，时区未交付。 验收证据（内部历史记录：`doc/evidence/S276_RESET_AND_APPROVAL_20261202.json`）

## 2026-12-02 / S271 宿主 Cookie、页面暂停与正文监听

- 新增 `cookies()` 及按域过滤，读取当前嵌入 Page 的完整 Cookie 存储和安全属性。新增 `pause()`、`resume()` 与暂停期间原生 `dom()` 读回。页面任务在 owner 边界暂停，已交给传输层的 HTTP 可完成，页面事件待恢复后交付。 [宿主会话操作](../../Huaibao/HUAIBAO_CONTROLS.md#host-session-controls)
- 新增 `network.onResponse()` 和 `mainDocument` 可选筛选，`goto()` 的宿主结果会等当前已发布回调处理。返回 false 或外部 `stop()` 移除订阅，不对历史补发。 [正文监听](../../Huaibao/HUAIBAO_NETWORK.md#network-onresponse)
- 开发 EXE、宿主 Core 原生回环、Node SDK 时序模拟、宿主包类型检查和手册检查通过。DLL 未构建或运行。 验收证据（内部历史记录：`doc/evidence/S271_HUAIBAO_HOST_CONTROLS_20261202.json`）

## 2026-12-01 / S269 网络请求耗时采集

- 新增页面和 Node SDK 的 `huaibao.network.startTiming()` 与 `getTimings()`。默认关闭，启动时清空旧记录并按 Page 保存最多 1024 条。使用真实单调时钟记录每一跳的排队、响应头、读完正文和总时间。页面只返回发起方和目标均同源的条目，宿主可读取该 Page 的全部条目并导出 JSON。 [网络控制手册](../../Huaibao/HUAIBAO_NETWORK.md#network-starttiming)
- 开发 EXE 本地验收覆盖 Fetch、XHR、冻结时钟、HTTP 跳转、失败、导航、回填、重开及 iframe 权限。已接入现有 Node 控制通道，DLL 与 Node 宿主运行待验证。 运行证据（内部历史记录：`doc/evidence/S269_NETWORK_TIMING_20261201.json`）

## 2026-12-01 / S266 WebIDL 接管转发原实现

- 新增开发版 Window/iframe 的 `huaibao.webidlcalloriginal(token, receiver, ...args)`，同 Realm 有效 token 指定原生调用，只绕过该次调用的接管分派，保留原生返回、异常、Promise 和副作用。普通接管与撤销沿用现有入口。 [调试接管手册](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md#webidlcalloriginaltoken-receiver-args)
- 开发 EXE 验证三类 getter、cookie setter、dispatchEvent、appendChild、setTimeout，嵌套事件、异常清理、撤销和跨 Realm token、子 Realm 独立注册均通过。手册示例 9/9。 验证记录（内部历史记录：`doc/evidence/S266_WEBIDL_FORWARD_20261201.json`）

## 2026-11-30 / S249 撤回interval合并推进（开发EXE及定向回归已验收）

- 按用户明确要求移除S248的coalesceIntervals实现、SDK类型字段、Core示例入口和专项脚本；当前手册/索引已删除对应章节与用法，未保留兼容实现。
- [clock.advance](../../Huaibao/HUAIBAO_CLOCK.md#clock-advance)恢复此前逐期完整执行；[clock.shift](../../Huaibao/HUAIBAO_CLOCK.md#clock-shift)及原生输入保留。options仍沿原合同忽略未知键，没有新增旧字段特殊分支。
- 开发EXE构建退出0，31+1时间/138布局单元、7页面/12shift/19输入/30页面例通过，不构建DLL。旧S248定向通过不能证明用户现场可靠，原始记录及撤回快照保留；最终范围见S249证据（内部历史记录：`doc/evidence/S249_LAYOUT_CLOCK_ROLLBACK_20261130.md`）。

## 2026-11-30 / S248 advance终点interval合并（已按用户要求撤回）

用户报告实际运行出现问题，2026-11-30明确要求全部回退。本节原实现、性能数字和通过项仅作历史记录，不能表示当前支持；当前源码/手册/示例正在恢复到该批次之前，见S249回退记录（内部历史记录：`PLAN/S-layout-clock-rollback.md`）。撤回前源码及示例保存在快照（内部历史记录：`doc/evidence/S249_ROLLBACK_BEFORE_20261130.zip`）。


- 新增 `clock.advance(ms,{coalesceIntervals:true})` 单次选项，默认/false完整执行。仅同Page Window/iframe interval在终点按ID一次，Date/performance为真实终点逻辑时间；timeout链、Worker/input、RAF/idle和真实任务不合并，结束冻结，互斥/预算/取消/暂停沿用。
- 三条有序索引和RAII合并视图不改原始未执行期限，失败/关闭释放即恢复；实际执行后算术保留未来相位，不回放被合并历史。Node SDK类型同步，共享Core无CDP依赖，未增加DLL ABI。
- 时间型UI可一次算终态；任意固定+=、数组/网络副作用不能自动归约，仍用完整advance。示例用0.2ms业务终点容差处理原生时间收敛，不修改TimeClamper或伪造width。该历史方案已撤回；当前可用接口见[时钟分册](../../Huaibao/HUAIBAO_CLOCK.md)，完整例（内部历史记录：`Huaibao/examples/clock-coalesced/run.mjs`）从总索引进入。
- Core宿主Instant实测10秒/1ms同时间型回调：完整10000次2188.699ms，合并1次2.1376ms，终态style100%/computed300px/offset及rect300；6秒/2.3ms实际周期2ms，合并2.1383ms同终态。固定累加的完整10000次仍全部执行并到100%，没有伪造业务变量。
- 最终quick EXE、36+1时间底层、15专项、146布局单元、14布局差分、19输入、12shift及30页面例通过；未构建/运行实际DLL/release、Node DLL宿主例或全量WPT/renderer重型测试。见S248证据（内部历史记录：`doc/evidence/S248_CLOCK_COALESCED_20261130.md`），普通布局收益另见[Moli记录](MOLI_IMPROVEMENTS.md)。

## 2026-11-30 / S245 clock.shift（开发EXE及Core嵌入已验收）

- 新增页面 `await huaibao.clock.shift(deltaMs)`、Node `await page.huaibao.clock.shift(deltaMs)`，返回 `{now,performanceNow,dropped,frozen:true}`。Rust同步批量修改Window/iframe用户timer索引，timeout删除，interval跳过历史轮次并保留第一个未来周期；不逐轮执行回调，后续advance不会补跑已丢轮次。
- Worker/input队列及RAF/idle/真实内部任务保持；shift不唤醒或同步Worker，结束冻结，与advance及原生输入推进互斥。调用方显式 `await clock.advance(periodMs)`执行一个业务周期，不根据多个interval推断周期。共享Core不依赖CDP，无新增DLL ABI。
- 已同步[时钟手册](../../Huaibao/HUAIBAO_CLOCK.md#clock-shift)、SDK类型、索引和[完整例](../../Huaibao/examples/clock-shift/run.mjs)。最终quick EXE、leaf测试31+1、12项页面回归、七个profile分支和30页面例通过；Core实测advance18000回调665.6024ms，shift跳过18000轮0.6878ms，再advance1ms仅2次新周期回调。仅构建EXE，DLL/release、Node38宿主例及独立浏览器oracle未验，见S245证据（内部历史记录：`doc/evidence/S245_SHIFT_VOICES_20261130.md`）。语音默认值见[Moli更新记录](MOLI_IMPROVEMENTS.md)。

## 2026-11-29 / S242 原生元素点击与按下释放（开发EXE及Core嵌入已验收）

- 新增页面 `huaibao.input.click(target)`、`pointerDown(target)`、`pointerUp(target?)`，target为真实Element或深层CSS；Node SDK同名方法接受CSS。Rust原生选择目标、滚入视口、验证遮挡/文档身份、组合frame矩阵并复用pointer/mouse/capture/默认动作，当前鼠标左键，不调用公开Element.click或JS派发。
- pointerDown保留按钮状态，pointerUp省略目标按当前位置释放，mouseMove/mouseMoveTo保留按压掩码。离散输入结束恢复调用前时钟状态，旧advance/轨迹的结束冻结合同保持；失败清理按压/capture，文档退役不把剩余事件发往后继文档，不自动重试。
- 补齐 [输入手册](../../Huaibao/HUAIBAO_INPUT.md#input-click)、[公共页面探针](../../Huaibao/examples/input/pointer-probe.js)、[EXE运行器](../../Huaibao/examples/input/pointer-run.mjs)、[Core嵌入完整例](../../Huaibao/examples/input/embed.rs)、SDK类型及索引。DLL入口默认按需真实布局的变更另见 [Moli更新记录](MOLI_IMPROVEMENTS.md#2026-11-29--s242-嵌入page默认真实按需布局)。
- 最终quick EXE、19原生输入场景、29页面例、Core EmbeddedPage默认路径及29方法/66标记例/23指纹读取静态检查通过。本轮未构建/运行实际DLL，Node37宿主例、正式release及完整WPT/浏览器oracle未验。持续按压期间frame自身动态变位的已有矩阵快照捷径已登记DEBT，未宣称该场景完整通过。见S242证据（内部历史记录：`doc/evidence/S242_NATIVE_POINTER_20261129.md`）。

## 2026-11-29 / S241 原生深层DOM查询（开发EXE已验收）

- 新增 `huaibao.dom.getShadowRoot(host)` 和 `queryAll(selector)`：返回真实open/closed ShadowRoot或跨shadow/已加载后代iframe查询的静态Element数组。原生读取、分树匹配和去重，返回对象沿用各自Realm与原生方法；标准查询、shadowRoot和同源属性访问器不变，无CDP或页面hook依赖。
- DLL通过现有page.evaluate在页面内消费对象再返回JSON，没有新增Node远程节点句柄或page.huaibao.dom包装。退出活动树的旧frame不会被queryAll扫描；仍被引用且保留Realm的离树对象可以继续显式读取，旧查询函数不能重新扫描活动Page。
- 新增 [当前分册](../../Huaibao/HUAIBAO_DOM.md)、[完整公共页面探针](../../Huaibao/examples/dom/probe.js) 和 [EXE运行器](../../Huaibao/examples/dom/run.mjs)，同步主索引、配置手册、AI入口和逐方法检查。新增方法需更新到包含实现的产物，无旧接口迁移。
- 最终quick EXE exit0，14深层场景、全部26页面例和文档检查26方法/60标记例/23指纹读取通过；343个本地文件链接目标存在。按用户要求未构建或运行新DLL，正式release、完整WPT及独立浏览器oracle未验证。见 S241证据（内部历史记录：`doc/evidence/S241_DEEP_DOM_20261129.md`）。

## 2026-11-29 / S239 原生坐标点击使用示例（开发EXE已验收）

- 新增 [完整点击脚本](../../Huaibao/examples/input/click.mjs) 及 [输入手册说明](../../Huaibao/HUAIBAO_INPUT.md#coordinate-click)，从示例索引和AI入口进入。使用已有CDP Input序列，没有新增huaibao方法；明确根视口坐标、iframe换算、closed查询边界和Node/DLL入口缺口。
- 复用现有EXE实际运行默认例，iframe closed按钮收到trusted点击，输出passed=true；clickAt参数/序列自检和文档检查通过。本轮不编译、不运行外站或DLL，见证据（内部历史记录：`doc/evidence/S239_CLICK_EXAMPLE_20261129.md`）。

## 2026-11-29 / S236 AI 示例入口与完整性核查（文档及 EXE 页面例已验收）

- 新增 [AI使用入口](../../Huaibao/AI_QUICKSTART.md)，主索引和示例索引均可进入。说明完整仓库/产物依赖、最短运行命令、页面与Node差异、配置用例提取和清理；其他AI不需要先读取旧聊天。没有修改公开API或配置用法。
- 当前检查器覆盖24个原生方法、56个标记例（page24/node32）、23个字面量指纹读取；323个本地文件链接目标存在。复用当前EXE运行24页面例全部通过。本轮未运行Node/DLL、发布包和全部专项例；`--all`与`missing=0`均不代表全配置、全分支或所有产物已验证。见S236证据（内部历史记录：`doc/evidence/S236_AI_EXAMPLES_20261129.md`）。

## 2026-11-29 / S234 dev WebIDL 全 URL 入口（EXE 已验收）

- 删除 huaibao.webidlinstall/webidlrestore 的回环 URL 判断及安装链冗余 URL 参数，开发版 Window/iframe 对所有可创建的页面 URL 安装。dev/release 编译边界和 Worker 不公开 huaibao 的约定沿用，注册/撤销、品牌及 Realm 合同未改。
- 新 EXE 已验证 about:blank、data、普通域名 HTTP/HTTPS 和 iframe 注册、getter 接管及撤销。file 导航受引擎独立能力策略阻止，未运行 file 页；WebIDL 安装代码不再接受 URL 参数。默认 EXE 已更新，最终新增行为按用户要求只构建 EXE。见 [当前用法](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md)及S234 证据（内部历史记录：`doc/evidence/S234_WORKER_WEBIDL_20261129.md`）。

## 2026-11-29 / S233 Worker 原生消息接管（开发 EXE/DLL 已验收）

- 移除 S231 的 huaibao.workers.tryFileChecksum 固定文本/字节入口。调用方使用标准 new Worker 和 onmessage，创建 Page 时选 workerBackends.fileChecksum=native，原生提取并提交旧算法的参数，结果是 event.data 候选字符串。页面 Worker 原型和方法由既有安装器管理。
- EXE/DLL 共用配置、目标去重、结果 owner、取消和运行时收尾均通过最终开发产物运行验证；共享原生 Worker 消息标记 trusted，脚本构造/dispatch 事件仍为 untrusted。底层13+1、定向WPT fixture14子测试和文档检查通过，正式release及完整WPT未验。见 实际证据（内部历史记录：`doc/evidence/S233_NATIVE_WORKER_20261129.md`）、[Worker 用法](../../Huaibao/HUAIBAO_WORKERS.md#file-checksum-backends)及[Moli 配置更新](MOLI_IMPROVEMENTS.md)。

## 2026-11-29 / S231 自有文件校验窗口入口（开发 EXE 验收）

- 新增 `huaibao.workers.tryFileChecksum(source, bytes, signal?)`。仅已启用的回环顶层窗口和固定自有脚本匹配后提交原生 SHA-256。返回 `null` 时，示例应用从同一份文本创建标准 Worker。原生任务在提交文档内结算，文档退役撤回其任务。 [Worker 用法](../../Huaibao/HUAIBAO_WORKERS.md#file-checksum-backends) · [配置更新](MOLI_IMPROVEMENTS.md)
- 文档检查覆盖 25 个原生方法、58 个示例和 23 处指纹读取。最终开发 EXE 的本地双页运行通过 JS/Rust 摘要一致、源码不符回到 JS、取消、超额和重新开页。 验收证据（内部历史记录：`doc/evidence/S231_FILE_CHECKSUM_20261129.md`）

## 2026-11-29 / S229 示例本体集中到 Huaibao

- 可运行的 [Huaibao 逐方法示例入口](../../Huaibao/examples/run.mjs)、[Page 入参脚本和配套资产](../../Huaibao/examples/README.md#page-入参和共用脚本) 及 [输入轨迹预览](../../Huaibao/examples/input/ghost-cursor-demo.html) 统一收录在 `Huaibao/`。原先的工具引用同步到新位置。多语言首页共用一份发布包 Page 例。
- 现有 EXE/Node 产物实际运行 56 个方法例，新 Page 路径分别验证 EXE 打开本地页和 Node 传入完整 JSON。本地资源例读回 `shared-options`。未编译产物或运行 CDP、发布包及外站例。 验收记录（内部历史记录：`PLAN/S-huaibao-example-location.md`）

## 2026-11-29 / S226 配置与示例统一验收

- [示例总索引](../../Huaibao/examples/README.md) 收录页面、WebIDL、CLI 初始化、配置 JSON 和宿主 SDK 用例。新增随仓交付的 [WebIDL 完整测试页](../../Huaibao/examples/webidl-debug/index.html) 和 [CLI 配置测试页](../../Huaibao/examples/cli-config/index.html)。页面用例运行器默认用开发版 EXE 打开本地网址；`--mode node` 验证需要宿主 SDK 的例子，`--mode both` 运行两类；`--output` 显式保存结果。
- 复用已有开发版 EXE：手册原样页面脚本 24/24；已有 DLL 和 Node addon：SDK 例 32/32。独立 CLI 配置验证启动脚本及 UA，省略启动脚本正确失败。WebIDL 独立示例 8/8，`top`/`full` 均有目标记录，`off` 不产出目标记录。未构建 EXE/DLL、未运行外站或发布产物。 手册示例运行（内部历史记录：`doc/evidence/S226_HUAIBAO_EXAMPLES_20261129.json`） · CLI 配置示例（内部历史记录：`doc/evidence/S226_CLI_CONFIG_20261129.json`） · WebIDL 示例与 trace（内部历史记录：`doc/evidence/S226_WEBIDL_MANUAL_20261129.json`）

## 2026-11-28 / S224 默认启用的 WebIDL 通用调试入口（开发版验收）

- 开发版回环 Window 默认提供 `huaibao.webidlinstall` 和 `huaibao.webidlrestore`。移除 S223 的环境变量和旧命名。模板生成器统一登记可复用品牌校验的原生成员，移除三项名单。程序改用新名称，现有注册只在当前 Realm 内有效。 [用法及支持范围](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md)
- 开发版不带环境变量通过 37 项。覆盖原名单外的 `suffix`、`prefix`、`endElement`，以及 `hasPointerCapture` 和返回 Promise 的 `Blob.text`。注册前后原函数身份、形状和非法 receiver 合同通过，原生形状与 Codex Chrome 158 对照一致。未运行全量 WPT 或正式构建。 验收证据（内部历史记录：`doc/evidence/S224_DEV_EXE_20261128.json`）

## 2026-11-28 / S223 WebIDL 占位调试（开发版验收）

- 新增 `huaibao.debug.webidl.install(target, callback)` 和 `restore(token)`。开发人员可以在回环页面测试少数已有同步占位成员，分派在原生品牌检查之后，保留函数身份、原型描述符和可构造性。缺省关闭，使用示例及当前支持目标见 [WebIDL 调试手册](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md)。
- `build-windows.bat quick exe` exit 0，开发版 25/25。与 Codex Chrome 158 逐字段对照三个原生函数的形状，注册前后均一致。另验禁用、非回环 URL 和同源 iframe 导航后的注册隔离。正式包和全量 WPT 未运行。 验证证据（内部历史记录：`doc/evidence/S223_DEV_EXE_20261128.json`）

## 2026-10-19 / S175：嵌套参数文档规则（已验收：文档静态）

通用规则现要求对象、对象数组、类型联合/互斥和条件依赖递归说明及逐分支例子，同样约束Huaibao未来新增或变更的init/options等参数。当前问题及完整改动在[Moli更新记录](MOLI_IMPROVEMENTS.md)，资源用法归Moli配置手册，不在本文件复制教程。Huaibao方法、分册与运行时没有变化，使用手册无需改动；本轮静态核对既有24方法/56示例无缺失；Moli嵌套说明、20例与规则的验收见文档证据（内部历史记录：`doc/evidence/MOLI_NESTED_CONFIGURATION_DOCS_20261019.json`）。没有运行或构建，保持两类日志分工。

## 2026-10-19 / S174：使用与更新分离（已验收：文档静态）

问题：总手册混有当前用法、日期流水、旧测量及已过时的待验文字。改动：将下列更新表和精度/输入验收说明移入本文件，使用手册保留全部原有代码块和方法分册入口，补普通Worker不公开huaibao的当前边界；Page创建配置转链Moli配置使用手册。无方法、ABI、运行时或构建变化；静态核对通过：14段原示例保留、24原生方法与56分册示例覆盖、18代码块语法、255本地路径/37锚点均无缺项。未重跑浏览器或真实站点；文档证据（内部历史记录：`doc/evidence/MOLI_CONFIGURATION_DOCS_20261019.json`）区分静态与运行验证。

后续每条记录写明日期/阶段、旧行为与新行为、原因、影响与调用方迁移、对应手册章节、实际验证和未验证项。只有扩展变化写本文件；跨Moli配置/运行时的变更分别在两个更新文件写对应部分并互链，不重复整份报告。当前使用手册直接改成新用法，历史留在此处。

## 从旧总手册迁入的更新表

下表按记录时的版本和验收边界原样保留，能力是否已被后续替代请读当前使用分册。表中原指向“本文”的引用已改为明确的使用手册链接。

| 日期 / 阶段 | 扩展变更及当时状态 | 使用入口与实际证据 |
| --- | --- | --- |
| 2026-10-17 / S137 | 文档限定已验收：23个原生方法、2个Node独有入口及3个请求决策别名逐项详述，无运行接口变更 | [公共启动](../../Huaibao/HUAIBAO_QUICKSTART.md)与五册独立章节；源码覆盖0缺失，手册原文54例真实执行通过，另有lastError/stop/第二次请求案例。报告（内部历史记录：`doc/reports/HUAIBAO_MANUAL_20261017.md`）与原始结果（内部历史记录：`doc/evidence/HUAIBAO_MANUAL_20261017_EXAMPLES_1.json`）；仅当前dev本地fixture，不构建、不改运行时，不代表release或实时浏览器验收 |
| 2026-10-15 / S125-Core | 原生 `events.create/dispatch` 已验收；标准派发保留原行为 | [事件使用示例](../../Huaibao/HUAIBAO_CONTROLS.md#自定义-trusted-事件)与[专项手册](../../Huaibao/HUAIBAO_EVENTS.md)；S125 报告（内部历史记录：`doc/reports/API_OWNERSHIP_20261015.md`）。完整 Popup oracle 为独立阻塞项，不宣称全部平台一致 |
| 2026-10-16 / S126 | 时钟、timer 控制、快速轨迹、HTTP(S) 发送前接管及 Node 回填已验收 | [使用手册各节](../../Huaibao/HUAIBAO_CONTROLS.md)；S126 报告（内部历史记录：`doc/reports/HUAIBAO_CONTROLS_20261016.md`）、最终证据（内部历史记录：`doc/evidence/HUAIBAO_CONTROLS_20261016_FINAL.json`）。本地样本不代表真实站点或所有几何字段通过 |
| 2026-10-16 / S127 文档域 | 统一扩展总手册、维护总记录与同次更新规则；无新增运行接口 | 补入口索引、页面/Node 示例和参数错误说明；本域进度（内部历史记录：`PLAN/S-maintenance-docs.md`）。导航生命周期修复、开发Core同步及验证状态见[Moli改进记录](MOLI_IMPROVEMENTS.md)，release包保持原已验收版本 |
| 2026-10-16 / S132 | performance.now原生单调原点/100与5µs路径已验收Moli合同；clock.state及事件共用时间轴，推进规则保持 | [时间用法](../../Huaibao/HUAIBAO_CONTROLS.md#时间戳精度与推进)及报告（内部历史记录：`doc/reports/PERFORMANCE_CLOCK_20261016.md`）：时间36/clock17/输入300+300+50及配置115通过；Codex浏览器实时对照阻塞，release未重编 |
| 2026-10-16～17 / S134 | 原生与Moli限定合同已验收；既有mouseMove共享输入字段、screen位移、逐目标边界事件及iframe路由修正，无新增方法/参数 | [轨迹/两点screen示例](../../Huaibao/HUAIBAO_CONTROLS.md#快速鼠标轨迹)及S134报告（内部历史记录：`doc/reports/INPUT_EVENTS_20261016.md`）；第四quick、事件16/几何7/300点输入通过，默认devCore已同步。两个端点不自动补中间点，纯移动不产生click/焦点改变；HTML WPT112/113，送键时序仍FAIL，Codex实时oracle阻塞，SVG后续，release未重编 |
| 2026-10-17 / S135 | 原生/独立JS限定合同已验收：generatePath/mouseMoveTo及单文件ESM生成器，默认devCore已同步 | [输入参数/示例](../../Huaibao/HUAIBAO_INPUT.md)与S135报告（内部历史记录：`doc/reports/GHOST_PATH_20261017.md`）；Core双11/11、12数值向量、JS标准Node12/12及旧回归通过。真实浏览器预览/oracle、release未验，human_mouse/HumanMoveMouse待定 |
| 2026-10-17 / S136 | 原生/Moli合同已验收：共享MouseEvent整数、Pointer分支与movement long投影；生成器/时间合同保持 | [await说明](../../Huaibao/HUAIBAO_CONTROLS.md#原生生成轨迹与直接移动)与专项报告（内部历史记录：`doc/reports/MOUSE_COORDINATES_20261017.md`）；旧12项4/8到新14/14，ghost11/旧回归通过，默认dev已同步。WPT仍112/113，实时oracle/release未验，不新增扩展入口 |

## 从旧总手册迁入的分项验收说明

### S135轨迹生成验收

`huaibao.input.generatePath(from, to, options?)` 在Rust中同步生成普通点数组，不派发事件、不推进时间。`huaibao.input.mouseMoveTo(from, to, options?)` 在Rust中生成后直接进入既有原生输入/时钟步进，返回与mouseMove相同的Promise结果。Node同名方法均返回Promise，参数经既有ABI传入Core；不在包装中执行生成器、不依赖CDP。quick及默认devCore已同步，真实Core两Node环境各11/11、12向量逐点最大误差约5.69e-14；独立JS标准Node12/12。实际证据及浏览器oracle/release未验收边界见S135报告（内部历史记录：`doc/reports/GHOST_PATH_20261017.md`）。

### S136坐标投影验收

S136坐标投影原生/Moli合同已验收：生成器返回的x/y是曲线f64数学值；普通MouseEvent的screen/client/page/x/y按Chromium原生getter向下取整，offset独立round；PointerEvent常规移动保留小数，click/auxclick/contextmenu走整数分支，movementX/Y则两类都按long整数。不能将生成器点列/所有事件/时间统一取整或仅格式化预览。`Date.now()`本来为整数毫秒，截图末尾打印它不等于event.timeStamp；高精度时间沿原有100/5µs策略及浮点表示保持。新quick及默认devCore已同步，专项14/14、ghost11/11及旧回归通过；实时浏览器/release仍未验，详见坐标专项（内部历史记录：`doc/reports/MOUSE_COORDINATES_20261017.md`）。

### S132精度验收

参数、Promise返回、maxTasks/timeoutMs错误及暂停保留剩余延迟合同沿上文；这里不新增任何配置。64次每次0.005ms冻结推进，旧Core隔离页面只有4个值，新Core样本56个值；17类推进/暂停/Worker回归及300点轨迹通过。Date增加10000ms、interval100次保持精确；返回的performance差值可有一个收敛桶误差，本次隔离样本10000.005ms。原型/非法receiver/不可构造及公开own键检查通过；Codex浏览器双端实测仍阻塞，详情见S132报告（内部历史记录：`doc/reports/PERFORMANCE_CLOCK_20261016.md`）。

## Worker 调用入口与数量配置的分界

普通Worker脚本不公开huaibao；S153的Window workers.controlTimers用法及限定验收见[Worker分册](../../Huaibao/HUAIBAO_WORKERS.md)和该分册所链接的实际报告。旧总索引中“S153待验收”已按分册验收状态去除，未据此扩大为完整浏览器/所有Worker控制支持。workerGlobalCount是Moli PageOptions，更新记MOLI_IMPROVEMENTS，用法见MOLI_CONFIGURATION，不在这里复制参数教程。
