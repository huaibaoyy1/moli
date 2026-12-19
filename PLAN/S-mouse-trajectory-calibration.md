# 鼠标轨迹按真人数据校准：录制 → 分析对比 → 调参（A）/ 回放（B）

> 状态（2026-12-10）：S360–S370 全部完成。工具链（录制页、分析、拟合、建库、判别评估、`perform` 串联执行）可用，用户已录三批数据，个人 profile/session/回放库已生成；后续以补录自由操作和按评估结果改进为主。阶段证据见 `PLAN/EXECUTION_PLAN.md` 的 S360–S370。
> 本文是该任务的唯一入口。接手先读下面“接手必读”，再读仓库根 `AGENTS.md` 与第 10 节规则提醒；第 0–8 节是方案与实现细节（第 3–6 节按实际实现维护）。

## 接手必读：当前状态与标准流程

### A. 现状（2026-12-10）

- 数据（全部在被 git 忽略的 `doc/evidence/mouse-calibration/`，用户个人行为数据，**不得提交、不得复制到 `Huaibao/` 或临时目录长期保留**）：

| 文件 | 内容 | 是否参与拟合/建库 |
| --- | --- | --- |
| `rec-20261210-0656.json` | 旧版点击模式 51 条（目标在起点抬起后才出现，27 条为“找目标”） | **默认不用**：节奏刻板（到达后停顿 148ms，自由操作 79ms），混入会把参数拉偏 |
| `rec-20261210-0740.json` | 自由操作 101 步 | 用 |
| `rec-20261210-0908.json` | 自由操作 306 步 | 用 |
| `profile.json` / `session.json` / `library.json` | 由 0740+0908 生成（240 条瞄准移动、回放库 240 条、60Hz） | 当前使用的产物 |
| `report-*` | 分析报告 | 只读参考 |

- 判别评估（`discriminate.mjs`，240 条，AdaBoost AUC，0.5=分不出）：缺省算法 0.997；个人 profile 合成 0.933（仅形状 0.869）；**回放（留出）0.701**。结论：回放为主、profile 兜底是目前最接近真人的组合；profile 合成剩余差距主要在事件时间节奏（真实 60Hz 下慢速时跳帧）与收尾偏慢。
- 覆盖表 48 格中 31 格 ≥3 条，0 条的格：650px 向左下、1000px 向下、1000px 向右上。profile 仅 `wheel` 段为缺省（用户尚未录滚轮模式）。

### B. 用户每次传来新录制后的标准流程（仓库根执行）

1. `node scripts/mouse-calibration/analyze.mjs --validate <新文件>`：结构校验；再用一小段 `node -e` 统计各模式条数、自由操作步数、点错、打断（只打印数字）。
2. `node scripts/mouse-calibration/analyze.mjs --out doc/evidence/mouse-calibration/report-free <全部自由操作文件>`：看“参与统计”条数、search 数、瞄准段拒绝原因；异常比例（如 search 突增）先逐条查轨迹再下结论，不要直接改阈值。
3. `node scripts/mouse-calibration/fit.mjs --out doc/evidence/mouse-calibration/profile.json <同上>`：同目录生成 `session.json`；记录 `fallbacks`、`sessionFallbacks`。录了滚轮模式时把含滚轮试次的文件也加入。
4. `node scripts/mouse-calibration/build-library.mjs --out doc/evidence/mouse-calibration/library.json <同上>`：记录条数与覆盖表（`*` 为不足 3 条）。
5. `node scripts/mouse-calibration/discriminate.mjs --profile doc/evidence/mouse-calibration/profile.json <同上>`：与上表 A 的基线比较三组 AUC 与仅形状 AUC。
6. 向用户汇报：新增步数、可用瞄准移动、覆盖表变化与空格、三组 AUC 变化、仍为缺省的参数、下一步建议。更新 `PLAN/EXECUTION_PLAN.md` 对应阶段与本节表 A。
- 改了分析/拟合代码时先跑 `node scripts/mouse-calibration/pipeline-test.mjs`（当前 67/67）、`selftest.mjs`（16/16）、`node scripts/ghost-cursor.test.mjs`（pass 9 fail 0）。
- Moli 实测用已构建的 Node SDK（用户从 Actions 下载或本地产物），脚本放会话临时目录；不得启动本机浏览器。

### C. 推荐用法

`scripts/mouse-calibration/human.mjs` 的 `perform(page, actions, { profile, session, replay: { library: await page.huaibao.input.loadTraceLibrary(library), fallback: 'synthetic' }, seed, from })`，完整说明与可运行示例见 [`Huaibao/HUAIBAO_INPUT.md` 个人校准](../Huaibao/HUAIBAO_INPUT.md#input-personal-profile)。

### D. 用户已定决策（不要重新讨论，除非用户提起）

- A（拟合合成）与 B（回放）都做，B 可选；实际推荐回放为主、合成兜底（S370 评估）。
- 自由操作为主要数据来源（用户 2026-12-10 确认）；点击模式只用于定向补空格。
- 不修 `getCoalescedEvents()` 返回空数组与整数像素/dpr 坐标两处问题（第 0 节）。
- 回放注册表上限保持 8 个库。
- **编译只在用户明确要求时进行**（包括触发 Actions）；需要改 Rust 的方案先说明再等指示。
- 只用一个工作分支（当前 `claude/webidl-template-leak`）；用户说“合并”时开 PR 到 main，合并提交标题带 `[skip ci]`（push 到 main 会触发三平台构建），`gh` 命令加 `--repo huaibaoyy1/moli`；合并前不替用户 push 到 main。
- 冒烟发现的两个 Moli 缺陷（S368：`overflow:auto` 溢出时其后绝对定位子盒 0×0；元素滚动不派发 `scroll`）待用户同意编译后再修。

### E. 待办候选（按收益排序，均需用户点头）

1. 用户录“录制滚轮”20 次以上 → 滚轮节奏个人化（零代码）。
2. 合成收尾偏慢：末段减速时长比 0.48 vs 真实 0.36、总时长约长 22%（纯 JS，`fit.mjs`/修正段建模；若改生成器算法需原生同步并编译）。
3. 把 session 节奏（停顿、先挪开、滚动衔接）纳入判别评估（纯 JS）。
4. 生成器跳帧采样模型；回放时间缩放后按帧对齐（`ghost-cursor.mjs` 与 `ghost/profile.rs`/`replay.rs` 逐步同步，需编译）。
5. 回放重复使用风险评估；多人数据或 profile 随机化缓解“所有会话像同一个人”。
6. 是否训练生成模型：等 2–4 完成后若仅形状 AUC 仍明显高于 0.6 再议；240 条样本训练神经网络易记住样本。

## 0. 背景与用户决定

- S359（提交 `fdb768776a`）把 `huaibao.input.generatePath/mouseMoveTo` 改成了拟人算法：Fitts 时长、最小加加速度钟形速度、约 16.7ms 帧采样、中间点取整数像素、≥200px 约 35% 概率过冲再修正。参数是按运动学常识定的，**没有和任何真人轨迹对比过**。
- 用户 2026-12-10 决定：
  1. 录制用户本人的真实鼠标操作并导出，再分析对比；
  2. A（按数据拟合参数的合成轨迹）和 B（回放并变形用户录下的轨迹）**都做**，B 是可选模式；
  3. 以下两处已知问题**本任务不修**，只记录为风险（见第 8 节）：
     - 原生 `pointermove` 的 `getCoalescedEvents()` / `getPredictedEvents()` 返回空数组（真实 Chrome 中 trusted pointermove 至少包含自身，高回报率鼠标每帧多条）；
     - 中间点一律取整数像素；`devicePixelRatio≠1` 时真实 Chrome 的 `PointerEvent.clientX` 可能是 `1/dpr` 的倍数（推测，未经 oracle 确认）。

## 1. 范围与禁止项

**在范围内**
- `scripts/mouse-calibration/`：录制页、静态服务、分析、拟合、建库脚本（全部新建）。
- 轨迹算法：`moli-renderer-v8/src/context_bootstrap/huaibao/input/ghost.rs` 与 `scripts/ghost-cursor.mjs`（两份必须逐步一致）。
- 入口参数解析：`moli-renderer-v8/src/context_bootstrap/huaibao/input.rs`（`path_arguments`、`number_fields`）。
- B 的库注册：`huaibao.input.loadTraceLibrary`（`input.rs` + `ghost/replay.rs` 进程级注册表）与 Node 包装 `bindings/node/index.js`。原方案的 PageOptions 字段不做：避免改 embed/core/renderer 传递链，且库可在任何 Page 加载一次后共用。
- 文档：`Huaibao/HUAIBAO_INPUT.md`、`Huaibao/HUAIBAO_CONTROLS.md`、`Huaibao/HUAIBAO_QUICKSTART.md`、`bindings/node/index.d.ts`、`doc/references/HUAIBAO_UPDATES.md`。没有 PageOptions 变化，`MOLI_CONFIGURATION.md`/`MOLI_IMPROVEMENTS.md` 无需改动。

**禁止**
- AI 不得启动或连接本机 Chrome/Chromium/Edge、CDP 端口或 Playwright/Puppeteer（`AGENTS.md` 浏览器规则）。录制页由**用户自己手动**在日常浏览器中打开，AI 只提供文件和静态服务。录制数据是人工输入样本，**不是**浏览器 oracle 证据，不能拿来宣称“与 Chrome 一致”。
- 录制原始数据、回放库属于用户个人行为特征：只能放在被忽略的 `doc/evidence/mouse-calibration/`，**不得提交**、不得放进 `Huaibao/`、不得写进 `Huaibao/PUBLIC_FILES.json`。手册示例只用脚本生成的合成小库。
- 不修第 0 节列出的两处问题，也不为它们写兼容或绕过代码。
- 不改标准 Web API（`PointerEvent`、`dispatchEvent` 等）的实现和原型；新能力只挂在 `huaibao.input` 下。

## 2. 阶段总览

```text
S360 录制工具 ──> S361 用户录制(人工) ──> S362 分析与基线对比
                                              │
                                              ├──> S363 A: 拟合 profile + 合成算法扩展
                                              │         │
                                              │         └──> S364 B: 回放库 + replay 模式（依赖 A 的拟合参数做时间缩放与兜底）
                                              │
                                              └──> S365(可选) 拖动/滑块试次与对应校准
```

| 阶段 | 内容 | 前置 | 并行 | 产物 |
| --- | --- | --- | --- | --- |
| S360 | 单文件录制页+导出 | 无 | — | `scripts/mouse-calibration/recorder.html` |
| S361 | 用户录 1 轮起步（约 190 条轨迹+点击），用回放再补 1 轮 | S360 | 人工 | `doc/evidence/mouse-calibration/rec-*.json`（忽略） |
| S362 | 指标计算、与当前算法对比 | S361 | — | `analyze.mjs`、本地报告（忽略） |
| S363 | A：`fit.mjs`、`profile` 选项、算法扩展 | S362 | — | 源码+文档+测试 |
| S364 | B：`build-library.mjs`、`loadTraceLibrary`、`replay` 选项 | S363 | — | 源码+文档+测试 |
| 滚轮 | 录制页滚轮模式、`analyzeWheel`、profile.wheel、`wheelSteps` | S360 | 并入 S362/S363 | 同上 |
| S365 | 可选：拖动滑块录制与校准 | S362 | 可与 S363 并行（文件不交叉时） | 同上 |

## 3. S360 录制工具

### 3.1 文件与启动

- 实施时简化为单文件 `scripts/mouse-calibration/recorder.html`（内联脚本），不需要静态服务：`file://` 是安全上下文，`pointerrawupdate` 可用。
- 用户操作：**自己**在日常使用的浏览器里双击打开该文件，窗口最大化，缩放 100%，不开开发者工具（开着会改变视口和帧率）；每轮结束点“下载 JSON”，把文件放到 `doc/evidence/mouse-calibration/`。
- 录制不限条数：点“录制点击轨迹”“录制滚轮”或“自由操作”后一直记录，按 Esc 或右下角“停止”随时结束；停止后可下载，也可继续录（三种模式可交替）。停止时未完成的点击/滚轮试次标记 `valid:false, reason:'stopped'`；自由操作整段保留，未完成的那一步不计。多次下载的文件可以一起交给分析。
- 自动化自检入口 `window.__recorder.{begin(kind), stop(), export(), task(), phase()}` 只供 Moli 冒烟测试使用（`task()` 返回自由操作当前目标的选择器）。

### 3.2 试次设计

每个试次两步：
1. 起点圆（直径 16px）与半透明的目标预览同时出现（S367 起；`target.previewAt` 记录出现时刻）。用户先看清目标再点起点，每次都从静止状态出发、起点位置已知。
2. 起点消失、目标变实心（`target.shownAt`、`eventIndex` 记录激活时刻与事件下标），用户移动并点击目标。

- S367 前目标在起点抬起后约 1ms 才出现，第一批录制 51 条中 27 条是“手先动、眼睛再找目标”（起步方向错或大幅绕路），无法代表“知道目标在哪时”的移动，因此改为预览。
- 距离 D：40–1300px 按对数均匀连续随机（S367 起，旧版为 6 档离散值）；统计、拟合概率表与覆盖表按对数最近归入 `{60, 120, 240, 400, 650, 1000}` 档（`analyze.mjs` 的 `distanceBin`）。视口放不下的组合跳过。
- 目标宽度 W：`{12, 24, 48, 96}` px，圆形或按钮形交替（按钮形与真实页面更接近）；`nominal` 记录实际 `{d, w, angle}`。
- 方向：0–360° 连续随机（S367 起），起点随机放在保证目标在视口内的位置。
- 每批随机生成 48 个组合，用完再生成，不设上限。每个试次就是一条“移动轨迹+点击”。拟合时每个参数至少要 30 条有效样本，不足的参数用缺省值（`source.fallbacks` 列出）；回放库越大，可选的相近轨迹越多、重复越少，`build-library.mjs` 打印的覆盖表会标出少于 3 条的“距离×方向”格。
- 滚轮模式：可滚动区域中有一个红条，离屏幕中央的虚线框 600–4000px（随机向上或向下）；用滚轮把红条滚进框里再点它。点错或红条不在框内记 `valid:false`（`miss`/`outside-box`）。记录 wheel（deltaX/deltaY/deltaMode）、scroll（scrollTop）与点击事件；试次字段为 `{kind:'wheel', wheel:{startTop, barTop, barHeight, boxTop, boxHeight, viewHeight, shownAt, endTop}, events}`。
- 未点中目标、点击前离开窗口（`blur`/`visibilitychange`）、单次用时 >5s 的试次标记 `valid:false`，保留但不参与拟合。
- 每 40 个试次给一次可跳过的休息提示，避免疲劳偏差。

### 3.3 采集字段（必须全部记录，宁多勿少）

在 `document` 的捕获阶段监听，只读不改事件：
- `pointerrawupdate`、`pointermove`：`timeStamp`、`clientX/Y`（原样小数，不取整）、`screenX/Y`、`movementX/Y`、`buttons`、`pointerType`、`isTrusted`；对 `pointermove` 额外记录 `getCoalescedEvents()` 每项的 `timeStamp/clientX/clientY`，以及 `getPredictedEvents().length`。
- `mousemove`：`timeStamp`、`clientX/Y`（用于对比 MouseEvent 的整数投影）。
- `pointerdown`、`pointerup`、`click`：`timeStamp`、坐标、`button/buttons`、目标是否命中。
- `requestAnimationFrame` 回调时间（录制期间持续记录，用于判断 pointermove 与帧对齐的方式）。
- 试次事件：起点出现/点击时间、目标出现时间、目标几何（中心、W、形状）、`valid` 及原因；目标出现时的事件下标 `target.eventIndex`（起点的 down/up/click 可能与目标出现同一时间戳，按下标切分目标阶段）。
- 会话元数据：`schemaVersion`、`userAgent`、`navigator.userAgentData`（若可用）、`devicePixelRatio`、`screen.width/height/availWidth/availHeight`、`innerWidth/innerHeight`、`outerWidth/outerHeight`、`matchMedia('(pointer:fine)')`、录制开始时间（只到分钟）、用户手填的鼠标型号/回报率/惯用手/系统指针速度（可空）。
- 不记录：IP、Cookie、页面以外的任何内容。

### 3.4 导出格式（schemaVersion 1）

```json
{
  "schemaVersion": 1,
  "session": { "startedAt": "2026-12-11T10:30", "userAgent": "...", "devicePixelRatio": 1, "screen": { "width": 1920, "height": 1080 }, "inner": { "width": 1903, "height": 937 }, "device": { "mouse": "", "pollingHz": null, "hand": "right", "osPointerSpeed": null } },
  "frames": [16.6, 33.3],
  "trials": [
    {
      "id": 17, "valid": true, "reason": null,
      "start": { "x": 300, "y": 500, "shownAt": 1201.2, "clickedAt": 1650.4 },
      "target": { "x": 700, "y": 500, "w": 24, "shape": "circle", "shownAt": 1650.9 },
      "events": [
        { "type": "pointermove", "t": 1700.1, "x": 301.0, "y": 500.0, "sx": 301, "sy": 600, "mx": 1, "my": 0, "buttons": 0, "coalesced": [[1694.0, 300.5, 500.0], [1699.9, 301.0, 500.0]], "predicted": 0 },
        { "type": "pointerdown", "t": 2310.5, "x": 702.0, "y": 499.0, "button": 0, "hit": true }
      ]
    }
  ]
}
```

时间统一用 `event.timeStamp`（毫秒，`performance.now()` 时基），坐标单位为 CSS 像素。

### 3.5 S360 验收

- `node --check` 通过；在 Moli 中用 `huaibao.input.mouseMoveTo` + `click` 自动走完 3 个试次（Moli 是被测对象，可以用），导出 JSON 能被 `analyze.mjs --validate` 校验通过。这只证明工具能用，不代表数据真实。
- 静态服务拒绝路径穿越与非本机访问（写最小测试）。

## 4. S362 分析与基线对比

### 4.1 脚本

- `scripts/mouse-calibration/analyze.mjs <rec*.json...> [--out doc/evidence/mouse-calibration/report-<日期>]`：输出 `metrics.json`（逐试次指标）、`summary.json`（分布统计）、`report.md`（人读表格）。输出目录在被忽略区。
- 基线对比：对每个有效试次，用**相同起点和点击点**调用 `scripts/ghost-cursor.mjs` 的 `generatePath`（`seed` 取试次 id），按同一套指标计算合成轨迹，与真人分布并列比较。这一步是纯 JS，不需要编译 Moli。

### 4.2 预处理

- 运动学指标用**合并后的原始采样**（`coalesced`；为空时退回派发的 pointermove）；事件层指标用**派发的 pointermove**。
- 速度：先按 1ms 线性插值重采样，再用 15ms 窗口的中心移动平均平滑，然后求速度大小 v(t)（px/ms）。
- 运动起点 onset：目标出现后 v 首次连续 20ms 大于 0.05px/ms 的时刻。到达 arrival：pointerdown 之前 v 最后一次大于 0.05px/ms 的时刻。
- 运动轴：从 onset 时的位置指向点击点；有效距离 D_eff 为两者的距离。

### 4.3 指标（逐试次计算，再按 D/W/方向分组统计中位数、四分位数）

| 类别 | 指标 | 定义 |
| --- | --- | --- |
| 事件层 | 派发间隔 | 相邻派发 pointermove 的 `t` 差分布；与 rAF 帧距对比 |
| 事件层 | 合并条数 | 每个 pointermove 的 `coalesced.length` 分布 |
| 事件层 | 原始采样率 | 合并采样时间差的中位数 → 估计回报率 Hz |
| 事件层 | 坐标量化 | 派发坐标小数部分的取值集合（判断是否为整数或 1/dpr 的倍数） |
| 时间 | 反应时间 | onset − 目标出现 |
| 时间 | 移动时间 MT | arrival − onset；按 Fitts 回归 `MT = a + b·log2(D_eff/W + 1)`，输出 a、b、R²、残差标准差 |
| 速度 | 峰值速度 | max v，及其与 D_eff 的关系（幂律拟合 `v_peak = c·D^k`） |
| 速度 | 峰值时刻比 | (t_peak − onset)/MT |
| 速度 | 归一化速度曲线 | 把 [onset, arrival] 映射到 21 个等分点，v 除以峰值，按 D 分组取中位曲线 |
| 修正 | 子运动个数 | 主峰之后，v 先降到峰值 30% 以下、再回升超过峰值 10% 记一次 |
| 修正 | 过冲 | 沿运动轴的投影最大值减去点击点投影 > 2px 记为过冲；记录幅度与 D 的比值 |
| 形状 | 最大侧偏比 | 路径到运动轴的最大有符号距离 / D_eff（左正右负），按 8 个方向分组看偏向 |
| 抖动 | 抖动幅度与频率 | 路径减去 5Hz 低通后的残差：RMS（px）和主频（对 MT>400ms 的试次做 DFT） |
| 点击 | 停留时间 | pointerdown − arrival |
| 点击 | 按住时长 | pointerup − pointerdown；按住期间位移（px） |
| 点击 | 落点 | (点击点 − 目标中心)/W 的二维分布 |

### 4.4 对比与差距判定

- 对每个指标，用两样本 KS 统计量 D_KS 比较真人与合成的分布，并列出按 D 分组的中位数。
- `report.md` 每项标注：`接近`（D_KS<0.2）、`偏离`（0.2–0.4）、`明显偏离`（>0.4），并给出方向（例如“合成 MT 偏短 18%”）。
- 事件层的“合并条数”“坐标量化”差异属于第 0 节两处不修的问题，只记录，不计入 A 的目标。

### 4.5 S362 验收

- 用一个由脚本合成的小录制文件（已知参数）做自检：`analyze.mjs` 拟合出的 Fitts a/b 与生成参数误差 <10%。
- 对用户真实数据给出完整 `report.md`；本阶段不改算法。报告的结论只写数字和差距，不写“已像真人”。

## 5. S363 方案 A：按数据拟合的合成轨迹

### 5.1 拟合脚本与 profile

`scripts/mouse-calibration/fit.mjs <rec*.json...> --out doc/evidence/mouse-calibration/profile.json`，生成 `MouseProfile`（schemaVersion 1）：

```json
{
  "schemaVersion": 1,
  "fitts": { "a": 110, "b": 150, "residualSd": 0.12, "defaultWidth": 32 },
  "velocityShape": [0, 0.036, 0.13, 0.26, 0.41, 0.56, 0.71, 0.83, 0.92, 0.98, 1, 0.98, 0.92, 0.83, 0.71, 0.56, 0.41, 0.26, 0.13, 0.036, 0],
  "primaryReach": { "mean": 0.97, "sd": 0.03 },
  "submovement": { "probability": [[100, 0.15], [400, 0.35], [1000, 0.5]], "maxCount": 2, "durationMs": { "mu": 5.19, "sigma": 0.3 } },
  "overshoot": { "probability": [[150, 0], [200, 0.2], [600, 0.35], [1000, 0.4]], "ratio": { "mean": 0.05, "sd": 0.02 }, "maxPx": 40 },
  "curvature": { "bins": [{ "leftProbability": 0.5, "ratio": { "mean": 0.06, "sd": 0.03 } }, "……共 8 项"] },
  "tremor": { "frequencyHz": 10, "amplitudePx": 0.4 },
  "sampling": { "frameMs": 16.67, "jitterRatio": 0.06 },
  "click": { "dwellMs": { "mu": 5.19, "sigma": 0.4 }, "pressMs": { "mu": 4.55, "sigma": 0.3 }, "landing": { "sdRatio": 0.18 } },
  "wheel": { "notchDelta": 100, "intervalMs": { "mu": 3.81, "sigma": 0.4 }, "burstNotches": { "mu": 1.39, "sigma": 0.5 }, "pauseMs": { "mu": 5.86, "sigma": 0.5 }, "reverseProbability": 0.15 },
  "source": { "generatedAt": "2026-12-10T12:00", "clickTrials": 342, "wheelTrials": 40, "sessions": 2, "devicePixelRatio": 1, "estimatedPollingHz": 1000, "fallbacks": [] }
}
```

- 以上即 `fit.mjs` 导出的 `DEFAULT_PROFILE`（没有录制时也可直接用）；逐字段类型、范围见 `bindings/node/index.d.ts` 的 `MouseProfile` 和手册“个人校准”一节。
- `probability` 一类是按距离的分段线性表 `[[距离px, 概率], ...]`（1..32 项，距离严格递增）；对数正态参数 `mu/sigma` 以毫秒（或格数）的自然对数为单位。
- `velocityShape` 是 21 点归一化速度曲线（首尾为 0），运行时按梯形积分成进度曲线，替代固定的最小加加速度。
- `curvature.bins` 固定 8 项，按索引对应 0°、45°…315°（屏幕坐标、x 向右为 0°、顺时针），不带 `angle` 字段。
- `click`、`wheel` 可省略或为 null，只校验、不参与轨迹生成；`source` 不校验。
- 拟合规则：每个参数有效样本少于 `MIN_SAMPLES=30`（距离/方向分档每档少于 5）时用缺省值并写进 `source.fallbacks`。
- profile 是聚合参数，不含原始轨迹；是否提交由用户决定，默认放忽略区。

### 5.2 算法扩展（ghost.rs 与 ghost-cursor.mjs 同步）

`generatePath/mouseMoveTo` 新增两个可选参数：`profile`（MouseProfile 对象）和 `targetWidth`（Fitts 公式里的 W，正数 px；缺省用 `profile.fitts.defaultWidth`，没有 profile 时取 32）。不给 `profile` 时**行为与 S359 完全一致**（含随机数抽取顺序），已有的金标准测试不能变。

给了 `profile` 时：
1. 时长：`MT = (a + b·log2(弧长/W + 1))·exp(N(0, residualSd))`；`moveSpeed`、`durationMs` 的优先级不变（durationMs > moveSpeed > profile）。
2. 主运动只走到 `primaryReach` 比例的距离（有过冲时超过 1），速度曲线来自 `velocityShape`。
3. 按 `submovement.probability(D)` 决定 0..maxCount 次修正子运动，每次时长取对数正态分布，形状用最小加加速度，最后一次精确落到终点。
4. 过冲概率、幅度来自 `overshoot`，替代固定的 35% 和 3–8%。
5. 弯曲：按运动方向所在的 bin 决定偏向哪一侧（`leftProbability`）和最大侧偏比，再反解贝塞尔控制点的偏移量，不再随机选侧。
6. 抖动：替换每帧独立的白噪声，改为两个正弦分量（`frequencyHz` 与其 1.37 倍，权重 0.7/0.3，相位由种子决定），沿主运动法向，乘 `sin(π·t/T)` 使两端为 0；不做慢漂移。
7. 采样帧距与抖动来自 `sampling`。坐标量化保持整数像素（第 0 节决定不改）。
8. `click`/`wheel` 段不进入轨迹生成，由纯 JS 工具 `scripts/mouse-calibration/human.mjs` 使用（**不新增原生 API**）：`sampleClick(profile, rect, {seed})` 返回 `{x, y, dwellMs, pressMs}`（落点为整数像素、夹在矩形内缩 2px 内）；`wheelSteps(profile, totalDeltaY, {seed})` 返回可直接传给 `input.wheel` 的步骤。

随机数抽取顺序（两份实现注释一致）：过冲判定 → 过冲幅度或主运动到达比例（正态）→ 逐次修正判定 → [有修正]主终点侧偏（正态）→ 弯曲侧 → 侧偏比（正态）→ [无 moveSpeed]时长残差（正态）→ 每段修正时长（无 moveSpeed 时对数正态）→ 两个震颤相位 → 每帧帧距。

### 5.3 参数校验

- `profile` 必须是普通对象，按 schema 逐层校验：未知字段、缺必填字段、非有限数、概率不在 [0,1]、表格非单调递增的距离、`velocityShape` 长度不是 21 或首尾不为 0，均抛 `TypeError`（Node 为 Promise 拒绝）。现有 `number_fields` 只支持扁平数字，需要新写一个嵌套解析器（Rust 侧用 serde + `deny_unknown_fields` 再加数值校验即可），并保持“已知可选字段为 undefined 视为省略、显式 null 拒绝”的既有约定。
- 未做原方案的 64KB 体积上限：各数组长度已在校验中限定（概率表 ≤32、bins=8、velocityShape=21），只有 `source` 不校验；输入由页面/宿主自己传入，过大只影响调用方自身。shortcut: 解析先于长度校验，超大 `source` 会先被完整反序列化，若出现由不可信方提供 profile 的场景再加体积上限。

### 5.4 S363 验收

- Rust 单测：无 profile 时 S359 金标准不变；有 profile 时新增 JS 生成的金标准；校验失败的分支逐个测试。
- `scripts/ghost-path-regression.mjs` 加入带 profile 的原生与 JS 1e-8 对比用例。
- 用拟合出的 profile 重新跑 `analyze.mjs` 的基线对比：MT、峰值速度、峰值时刻比、最大侧偏比、子运动个数的 D_KS <0.2；过冲率与真人相差不超过 10 个百分点。达不到就在报告中如实列出，不得放宽阈值后宣称通过。
- 文档：`HUAIBAO_INPUT.md`（参数表、profile 字段逐项说明、可直接运行的双端示例，示例 profile 用合成数据）、`HUAIBAO_CONTROLS.md` 参数表、`index.d.ts` 新增 `MouseProfile` 类型且逐字段 JSDoc、`HUAIBAO_UPDATES.md` 记录；`node scripts/huaibao-docs-check.mjs` 通过。

## 6. S364 方案 B：回放用户录下的轨迹

回放不会真实等待：生成的点列交给 `mouseMoveTo` 既有的 Page 虚拟时钟推进，按 `timeOffsetMs` 推进逻辑时间并派发事件。实测（旧 SDK）2000ms 的轨迹真实耗时 69ms，页面 `performance.now()`/`Date.now()` 前进 2002ms、期间 100ms 定时器触发 20 次；完成后时钟冻结，需要时调用 `clock.resume()`。

### 6.1 建库

`node scripts/mouse-calibration/build-library.mjs [--out doc/evidence/mouse-calibration/library.json] rec-*.json`：
- 只收有效点击试次（滚轮试次跳过）。每条为 `{id, w, mt, points}`，`points` 是“运动起点 onset → 到达 arrival”之间**派发的 pointermove** `[t, x, y]`（时间相对 onset、坐标相对运动起点），首点固定 `[0,0,0]`，末点替换/追加为点击位置。合并采样（coalesced）不入库，留给将来 `getCoalescedEvents` 支持后再说。
- 库头部为 `schemaVersion: 1` 与 `source`（生成时间、会话、dpr、条数）；CLI 打印“距离档 × 8 方向”的覆盖表，少于 3 条的格子标 `*`。
- 文件放忽略区，不提交。

### 6.2 运行时算法（Rust `ghost/replay.rs` 与 JS `replayPath` 逐步一致）

1. **选样**：对每条记录打分 `score = |ln(D_new/D)|/ln(1.25) + |Δ角度|/30°`，取 `score ≤ 2` 的候选；按（分数, 库内序号）排序取前 8 条，用种子随机选 1 条。没有候选时不消耗随机数，按 `fallback` 处理：`'synthetic'`（缺省）退回 profile 或 S359 算法，结果与不带 replay 完全一致；`'error'` 抛 `TypeError`。
2. **几何变换**（实施简化：不做低通分解与额外 ±2° 旋转）：把录制点分解为沿录制弦方向的分量 `along` 和垂直分量 `perp`，按 `s = D_new/D` 等比缩放后映射到新弦方向，`perp` 再乘 U(0.9, 1.1)。终点由收尾步骤精确设为 to。
3. **时间变换**：`k = clamp(MT(D_new)/MT(D), 0.8, 1.25)·U(0.95, 1.05)`，MT 用 profile 的 Fitts 参数（没有 profile 时 a=110、b=150、W=32），W 为 `targetWidth` 或 `defaultWidth`；给了 `durationMs` 时整体缩放到该总时长。
4. **输出**：沿用 `generatePath` 的合同——首点为 from（时间 0）、末点精确为 to、时间单调不减、中间点取整且相邻不重复。
5. 随机数抽取顺序：选样 → 侧向缩放 → 时间扰动。

“变换+扰动”是为了避免同一条真人轨迹被原样重复使用；库越大越安全。

### 6.3 接口

- `huaibao.input.loadTraceLibrary(library)`（页面同步返回、Node 为 Promise）：校验后注册到 **Core 进程级**注册表，返回 `trace-library-<序号>`；同进程所有 Page 共用，最多 8 个，超出淘汰最久未使用的（被 replay 引用即刷新）；进程退出即丢失。校验：schemaVersion 1、1..10000 条、每条 2..10000 点、总点数 ≤2000000、首点 `[0,0,0]`、t 单调不减、终点距离 ≥1px、各层未知字段拒绝。
- `generatePath/mouseMoveTo` 新增 `replay: {library, fallback?}`：与 `spreadOverride`、`moveSpeed` 互斥；可与 `profile`（时间缩放与兜底）、`durationMs`、`targetWidth`、`seed` 同用；未知/已淘汰 id 抛 `TypeError`（零距离也校验）；显式 null 拒绝。
- 独立 JS：`scripts/ghost-cursor.mjs` 新增命名导出 `loadTraceLibrary`，`generatePath` 同样接受 `replay`；JS 注册表与原生互相独立。

### 6.4 S364 验收

- Rust 单测（`ghost/replay.rs`）：JS 生成的回放金标准、兜底与不带 replay 逐点相同、`fallback:'error'`、与 moveSpeed 互斥、库校验各分支、注册表淘汰。
- 对等：`scripts/ghost-path-regression.mjs` 的 `profile-and-replay-numeric-parity` 用同一合成小库、同一种子比较原生与 JS（1e-8），并检查 null/未知 id/非法 fallback/非法 targetWidth 均为 TypeError。
- 防重复：`pipeline-test.mjs` 对同一对端点用 20 个种子生成，20 条两两不同（已通过，JS）。
- 统计：用回放重跑 `analyze.mjs` 基线对比，各运动学指标的 D_KS 应不差于方案 A；如果更差，在报告中如实写明（等真实录制）。
- 文档：`HUAIBAO_INPUT.md` 的 `input.loadTraceLibrary` 一节与“个人校准”一节（双端示例用合成小库）、`HUAIBAO_CONTROLS.md` 方法表与参数表、`index.d.ts` 的 `TraceLibrary`/`MouseReplayOptions`/`loadTraceLibrary`、`HUAIBAO_UPDATES.md`。

### 6.5 滚轮校准

- 录制：录制页滚轮模式（第 3.2 节）。
- 分析：`analyze.mjs` 的 `analyzeWheel`/`summarizeWheel` 计算每格滚动量与 deltaMode、段内间隔、每段格数（相邻两格间隔 >250ms 视为分段）、段间停顿、是否回滚、反应时间、滚完到点击的时间；报告含“滚轮”一节。
- 拟合：`fit.mjs` 产出 `profile.wheel`（有效滚轮试次少于 10 时用缺省值）。
- 使用：`human.mjs` 的 `wheelSteps(profile, totalDeltaY, {seed})` 按 burst/间隔/停顿/回滚概率生成步骤，交给原生 `input.wheel(steps)`，同样走虚拟时钟。
- 原生 `input.wheel` 是瞬时滚动（无平滑动画）、不派发旧式 `mousewheel`，这两点不在本任务范围。

### 6.6 S367 自由操作模式与动作串联

目的：点击模式只覆盖“单次移动”，真实网页还包括动作之间的停顿、滚动找目标、滚完再移动、长距离中途停顿。S367 让同一份录制同时服务 A（生成）、B（回放）与动作衔接。

- 录制页“自由操作”：模拟网站（顶部导航、40 项可滚动侧栏 `#freeSide`、可滚动主区 `#freeMain` 内的表单/勾选/单选/下拉框/9 个商品卡片/翻页与提交）。底部提示当前目标（橙色实线框）与下一个目标（虚线框，提前显示便于规划）；选到下拉选项时先插入“打开下拉框”。整段为一个 `kind:'free'` 试次：`tasks[]` 每步 `{index, id, label, group, previewAt, shownAt, eventIndex, rectAtShown, scrollAtShown, clickedAt, rectAtClick, misses, done}`；指针事件带 `role`/`tid`（最近的 `[data-id]`），滚动容器的 scroll 事件带 `target:'main'|'side'`；离开窗口只记入 `interruptions[]`，分析时丢弃受影响的那一步，整段不作废。点错只计 `misses`。
- 分析（`analyze.mjs`）：`analyzeFree` 逐步算起步前停顿 `thinkMs`、停顿期间静止漂移、移动中途停顿（速度 <0.02px/ms 持续 ≥100ms 且期间无滚轮）、滚轮衔接（出现到首个滚轮 `leadMs`、末个滚轮到重新起步 `settleMs`）、是否边移动边滚动；无滚轮参与移动过程的步另构造为点击试次（`source:'free'`，目标取按下时的矩形）参与统计、拟合与建库。`analyzeAll` 统一入口；报告新增“自由操作（动作之间）”一节。
- “找目标”剔除：起步 80ms 后方向偏离目标 >60° 或过冲超过距离本身记 `search`，`usable()` 统一排除（summarize/compare/fit/build-library），报告列出数量。
- 手抖：改用到达后至按下之间的静止 RMS（`holdRms`）拟合 `tremor.amplitudePx`；原“抖动 RMS”实为路径高频残差（含弯曲与修正，已由 curvature/submovement 建模），报告改名“路径高频残差”，不再用于拟合。第一批录制该残差约 4.5Hz、1.66px，静止 RMS 仅 0.012px。
- 帧距：`fit.mjs --frame-ms` 指定目标环境帧距（缺省 60Hz），录制环境帧距（第一批 144Hz≈7ms）只写入 `source.recordedFrameMs`，避免指纹声明 60Hz 却按 144Hz 派发。
- `session.json`（`fitSession`）：`{schemaVersion:1, thinkMs, idle{moveProbability, driftPx}, midPause{probability, durationMs}, scroll{leadMs, settleMs}, source}`，对数正态参数同 profile；样本不足用 `DEFAULT_SESSION` 并列入 `source.fallbacks`。纯 JS 消费，不传给原生。
- `human.mjs` 的 `perform(page, actions, {profile, session, replay, seed, from, resume})`：动作 `{click:选择器}`/`{scroll:deltaY}`/`{wait:ms}`/`{move:{x,y}}`。click 先读目标矩形与其滚动容器可视区；不可见时停顿 leadMs → 鼠标不在容器上则先移进容器 → `wheelSteps` 滚动 → 停顿 settleMs → 重读（最多 4 轮）；然后 `sampleClick` 取落点与时序，`mouseMoveTo`（>200px 按 midPause 概率先到 55–80% 处停一下）→ dwell → `pointerDown(选择器)` → press → `pointerUp(选择器)`。只调用已有原生入口，全程虚拟时钟；结束（含失败）调用 `clock.resume()`。
- 验收（S367）：`pipeline-test.mjs` 60/60（合成自由操作还原起步前停顿 489/500ms、漂移比例 0.29/0.25、中途停顿比例 0.29/0.3、出现到滚动 385/400ms；中途停顿与滚完到移动含起步检测滞后，偏高 16–18%，容差 30%）；selftest 16/16；ghost-cursor.test 9/0；第一批真实录制重新分析标出 search 27 条（与人工筛选一致）；arm64 SDK 冒烟：录制页点击预览 3/3 有效，自由操作由 `perform` 自动完成 16 步（含 4 步需滚动，滚动 1–2 轮后目标位于可视区中部）、0 点错、全部 trusted，虚拟 35.3s/真实 3.6s，导出经 analyze/fit/build-library 处理；视口滚动场景两次点击命中、trusted。
- 冒烟发现的 Moli 缺陷（未修，需编译，见执行计划 S368）：① 页面存在内容溢出的 `overflow:auto` 容器时，其后的绝对定位元素的子元素矩形为 0×0（`overflow:scroll`/`hidden` 与不溢出时正常），下拉菜单选项因此 `NoClickableRect`；疑在 `moli-layout/src/pass.rs` 滚动条二次布局只清理变化路径缓存、绝对定位子树缓存命中后子盒几何未写回。冒烟中把两个滚动区临时设为 `overflow-y:scroll` 绕过。② 元素滚动（滚轮或 `scrollTop` 赋值）不派发 `scroll` 事件，只有 Document 级派发（`rendering_updates.rs`）；录制页在真实浏览器中不受影响，分析只用 wheel 事件。

### 6.7 S369 自由操作瞄准段拆分、前置动作、回放帧重采样、沿方向目标宽度

背景：第二批录制（`rec-20261210-0740.json`，自由操作 101 步、3.4 分钟）按 S367 的规则只得到 33 条可用移动：42 步因“边移动边滚动”整条排除，26 步判为“找目标”。逐条检查发现 34/100 步点完后先把鼠标挪开 50–300px（多向右/右下，最远点不在底部提示栏附近）再直线奔向目标，属真实习惯而非录制页假象。

- 瞄准段拆分（`analyzeFree`）：从按下往回找“离点击点距离”的峰值（新峰需高出 1px，平台取最晚点），峰值达到全程最大距离一半后距离回落超过 15px 即越过折返点，峰值处为瞄准起点；有滚轮时起点不早于末个滚轮 + 200ms（平滑滚动余量）。起点速度须 <0.3px/ms、离点击点 ≥20px，否则该步记 `aim` 拒绝原因（`start-moving`/`too-late`/`short`）。瞄准段构造成点击试次（只含段内 pointermove 与本步按下/抬起，点错的按下不进入）。第二批可用移动 33 → 57，search 26 → 5。
- 前置动作：无滚轮步中瞄准起点离点击点比任务开始时远 20px 以上记 `preMove`，幅度为起点前离起点的最大位移，方向为该最远点的绝对方向（8 档），停顿为瞄准起步前连续低于起步阈值的时长（含挪开动作末端低速蠕动，合成数据上固定偏高约 60ms）。中途停顿只在瞄准段内统计（否则折返处被误算）。`session.preMove = {probability, amplitudePx, directionBins[8], pauseMs}`；`perform` 对不需滚动的点击按概率先挪开（落点夹在视口内）再停顿后瞄准。第二批：比例 0.288（15/52）、幅度中位 269px、方向右 0.2/右下 0.53/下 0.13/右上 0.13；停顿中位 0（多数折返不停），对数正态无法表示 0，样本不足 10 退回缺省 60ms。
- 回放帧重采样（`build-library.mjs --frame-ms`，缺省 60Hz）：每帧取该帧之前最新的原始采样（时间戳为采样自身时间），没有新采样的帧不出点，帧相位按 id 黄金分割错开。原生回放时间缩放 0.8–1.25 倍仍会让间隔伸缩，严格对齐需改 `replay.rs`（需编译，未做）。
- 目标宽度：自由操作瞄准段取沿移动方向的宽度 `min(w/|ux|, h/|uy|)`，夹到 [4, 长边]。第二批 Fitts R² 仍为 0.27（点击模式 0.70），推测是自由操作目标形状与动作差异大，单一 Fitts 解释力有限，如实保留。
- 验收（S369）：`pipeline-test.mjs` 67/67（新增：先挪开比例与实际发生率 0.388/0.381、幅度 143/150px、停顿偏差 +62ms 在 −20..+80ms 内、先挪开的步 52/52 仍产出瞄准样本、60Hz 重采样间隔中位 17.0ms/10ms 重采样 10.0ms、沿方向宽度）；selftest 16/16；ghost-cursor.test 9/0；第二批数据 fit：profile 仅 `wheel` 用缺省，session 仅 `idle.driftPx`、`preMove.pauseMs` 用缺省；回放库 57 条。arm64 SDK：新库通过原生 `loadTraceLibrary` 校验；个人 profile/session + 回放 `perform` 14 次点击全部命中且 trusted、页面 pointermove 间隔中位 16.7ms（q10 15、q90 18.9）、虚拟 32.1s/真实 0.9s。

### 6.8 S370 判别评估与 Fitts 口径修复

- 第三批录制 `rec-20261210-0908.json`：自由操作 306 步、约 9 分钟、点错 13、滚轮 1087。与第二批合并：407 步、可用瞄准移动 240、search 16；profile 仅 `wheel` 缺省，session 无缺省；回放库 240 条，覆盖表 48 格中 31 格 ≥3 条（第二批单独为 7 格）。
- 新增 `discriminate.mjs`：真实移动（按 60Hz 重采样的库轨迹）与同起终点、同目标宽度、同 seed 的生成轨迹各提取 16 个点列特征（两边同一函数），逻辑回归与 AdaBoost 决策树桩成对 5 折交叉验证（同一真实移动与其合成样本总在同一折）；另跑去掉“点数/时长、帧间隔变异系数”的仅形状一轮；给 profile 时加“回放（留出）”组。
- 评估发现并修复 `fit.mjs` 口径错误：Fitts a/b 与 velocityShape 原按“起步→到达”总时长（含修正）拟合，而生成器把它们当作主运动、再叠加修正子运动时长，修正时间被算两次（合成时长/Fitts 难度 418 vs 真实 224，峰值时刻 0.13 vs 0.27）。`analyzeTrial` 新增 `primaryMt`、`primaryProfile`，`summarize` 新增 `fittsPrimary`（报告仍用总时长口径 `fitts`），`fit.mjs` 改用主运动口径。`pipeline-test` 删去失去意义的“b≈总时长真值”检查，新增“生成末点时间中位与真人总时长中位相差 <8%”（修复后 0.960；按旧口径的变异对照为 1.132，会被拦下）。
- 结果（两批自由操作，240 条）：

| 生成方式 | 全部特征 AUC（逻辑回归/AdaBoost） | 仅形状 AUC |
| --- | --- | --- |
| 缺省算法 | 0.987 / 0.997 | 0.971 / 0.995 |
| 个人 profile（修复前） | 0.938 / 0.975 | - |
| 个人 profile（修复后） | 0.897 / 0.933 | 0.745 / 0.869 |
| 回放（留出，236/240 找到相近轨迹） | 0.694 / 0.701 | 0.687 / 0.687 |

- 解读：个人 profile 剩余差距首先在事件时间节奏（真实 60Hz 下鼠标慢时整帧无新采样而跳帧，帧间隔变异系数 0.405 vs 0.363；生成器只有均匀帧抖动、无跳帧，需改生成器结构，原生同步需编译），其次是收尾偏慢（末段减速时长比 0.48 vs 0.36，总时长约长 22%）。回放天然带真实时间节奏，是当前最接近真实的方式；重复使用同一轨迹的风险未评估。

## 7. S365（可选）拖动滑块

验证码业务需要时再做：录制页加一组“按住滑块拖到目标刻度再松开”的试次（D 取 100–300px，目标容差 3–10px）。指标在第 4 节基础上增加：按下后到开始移动的延迟、拖动中的竖直漂移、接近目标时的减速与微调次数、松开前的停顿。A 和 B 各增加一个 drag 场景（按压期间 `mouseMoveTo` 本来就保留 `buttons=1`，无需新的原生能力）。

## 8. 已知风险与边界

- **两处不修的问题**（第 0 节）：即使轨迹形状完全贴近真人，读 `getCoalescedEvents()` 的检测仍能区分；dpr≠1 的指纹配置下，整数坐标可能不一致。完成 A/B 也不能宣称“无法区分”。
- **录制环境≠运行环境**：用户录制所用的浏览器、dpr、屏幕尺寸、鼠标回报率，可能与 Moli 页面的指纹配置不同。profile 和库的 `source` 必须记录录制环境；运行时视口差异大时（例如录制在 1920 宽、运行在 1280 宽），长距离样本会不足，应依赖兜底。
- **个人特征**：拟合的是一个人的习惯。多账号场景下所有会话共用同一套特征，本身可能成为关联信号；需要时应录制多个人，或在 profile 层面加随机化，这超出本任务范围，记为后续决策。
- **过拟合**：样本少时子运动、过冲等参数不稳定。每个参数在报告中给出样本数与置信区间，样本少于 30 的参数退回 S359 的默认值。
- **隐私**：原始录制和回放库能反映用户的操作习惯，只放忽略区；清理时删除整个 `doc/evidence/mouse-calibration/`。

## 9. 我的建议：怎么做（2026-12-10 按评估结果更新）

1. 以自由操作为主持续补录，累计到约 1000 条瞄准移动（约再录 1000 步）后回放收益基本饱和；换时间段分次录可减少疲劳偏差。滚轮模式单独录 20 次以上。
2. 日常使用回放为主、个人 profile 兜底（`replay:{library, fallback:'synthetic'}` + `profile` + `session`），不要只用 profile 合成。
3. 每批新数据按“接手必读 B”跑完并用判别评估对比基线；改进优先针对评估指出的特征，不要凭感觉调参。
4. 换鼠标、换电脑或改了系统缩放、指针速度后重新录制；profile 和库按设备分开保存。

## 10. 项目规则提醒（执行 AI 必读）

- 每个阶段开始和结束都更新 `PLAN/EXECUTION_PLAN.md` 对应的 S 编号；“已完成”必须附命令和原始输出。
- 公开参数、类型、PageOptions 变化必须在同一次改动中同步手册、示例、`index.d.ts` 和更新记录（`AGENTS.md`“使用手册与更新记录”一节）。
- Rust 改动按 `AGENTS.md`“构建与验证”：先 `build-windows.bat quick all` 或受影响 crate 的 `cargo check`，再跑定向测试；不要默认跑 workspace 级测试。
- 新增函数、配置字段和导出类型都要写中文语义注释（JSDoc/rustdoc）。
- 不得提交 `doc/evidence/mouse-calibration/` 下的任何文件；提交前用 `git status --ignored` 核对。

## 11. 交接提示词（可直接发给接手 AI）

```text
请先读仓库根 AGENTS.md，再读 PLAN/S-mouse-trajectory-calibration.md 的“接手必读”一节，从当前状态继续鼠标轨迹校准任务。
我会把新的录制文件放到 doc/evidence/mouse-calibration/，请按“接手必读 B”的标准流程分析、拟合、建库、判别评估，并按 B.6 汇报。
约束：录制与产物是我的个人数据，只放 doc/evidence/mouse-calibration/ 且不提交；不得启动或连接本机浏览器；
不修 getCoalescedEvents 空数组与坐标取整；编译（含触发 Actions）和合并都要等我明确说；需要改 Rust 的方案先说明。
每次结束更新 PLAN/EXECUTION_PLAN.md 与“接手必读 A”的现状表，给出命令、原始输出和未验证项。
```
