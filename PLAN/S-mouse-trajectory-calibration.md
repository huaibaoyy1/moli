# 鼠标轨迹按真人数据校准：录制 → 分析对比 → 调参（A）/ 回放（B）

> 状态：S360 录制页、S362 分析脚本已完成（`9dcd48d1a8`），等待用户录制（S361）。执行方：2026-12-10 用户改为由本会话直接实施（原定交给另一个 AI）。
> 本文是该任务的唯一入口；阶段状态同步到 `PLAN/EXECUTION_PLAN.md` 的 S360–S365。
> 执行前先读仓库根 `AGENTS.md`（项目规则）和本文“项目规则提醒”一节。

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
- B 需要的 PageOptions 字段：`moli-embed/src/options.rs` 以及向 Page 传递的链路。
- 文档：`Huaibao/HUAIBAO_INPUT.md`、`Huaibao/HUAIBAO_CONTROLS.md`、`Huaibao/MOLI_CONFIGURATION.md`（B）、`bindings/node/index.d.ts`、`doc/references/HUAIBAO_UPDATES.md`、`doc/references/MOLI_IMPROVEMENTS.md`（B）。

**禁止**
- AI 不得启动或连接本机 Chrome/Chromium/Edge、CDP 端口或 Playwright/Puppeteer（`AGENTS.md` 浏览器规则）。录制页由**用户自己手动**在日常浏览器中打开，AI 只提供文件和静态服务。录制数据是人工输入样本，**不是**浏览器 oracle 证据，不能拿来宣称“与 Chrome 一致”。
- 录制原始数据、回放库属于用户个人行为特征：只能放在被忽略的 `doc/evidence/mouse-calibration/`，**不得提交**、不得放进 `Huaibao/`、不得写进 `Huaibao/PUBLIC_FILES.json`。手册示例只用脚本生成的合成小库。
- 不修第 0 节列出的两处问题，也不为它们写兼容或绕过代码。
- 不改标准 Web API（`PointerEvent`、`dispatchEvent` 等）的实现和原型；新能力只挂在 `huaibao.input` 和 PageOptions 下。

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
| S364 | B：`build-library.mjs`、`mode:'replay'` | S363 | — | 源码+文档+测试 |
| S365 | 可选：拖动滑块录制与校准 | S362 | 可与 S363 并行（文件不交叉时） | 同上 |

## 3. S360 录制工具

### 3.1 文件与启动

- 实施时简化为单文件 `scripts/mouse-calibration/recorder.html`（内联脚本），不需要静态服务：`file://` 是安全上下文，`pointerrawupdate` 可用。
- 用户操作：**自己**在日常使用的浏览器里双击打开该文件，窗口最大化，缩放 100%，不开开发者工具（开着会改变视口和帧率）；每轮结束点“下载 JSON”，把文件放到 `doc/evidence/mouse-calibration/`。
- 自动化自检入口 `window.__recorder.{begin,export}` 只供 Moli 冒烟测试使用。

### 3.2 试次设计

每个试次两步：
1. 屏幕上出现一个起点圆（直径 16px），用户点击它。这样每次都从静止状态出发，起点位置已知。
2. 起点消失、目标出现，用户移动并点击目标。

- 距离 D：`{60, 120, 240, 400, 650, 1000}` px（超出视口的组合跳过）。
- 目标宽度 W：`{12, 24, 48, 96}` px，圆形或按钮形各半（按钮形与真实页面更接近）。
- 方向：8 个方向（每 45°），起点随机放在保证目标在视口内的位置。
- 6×4×8=192 种组合打乱顺序，每轮约 10 分钟。每个试次就是一条“移动轨迹+点击”。1 轮即可开始分析和做 A（每档距离约 32 条）；用回放（B）建议再录 1 轮、换个时间段，让每次可选的相近轨迹更多、重复更少。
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
  "velocityShape": [0, 0.08, 0.25, 0.48, 0.72, 0.9, 0.99, 1, 0.95, 0.85, 0.72, 0.58, 0.45, 0.34, 0.25, 0.17, 0.11, 0.07, 0.04, 0.02, 0],
  "primaryReach": { "mean": 0.96, "sd": 0.04 },
  "submovement": { "probability": [[100, 0.2], [400, 0.45], [1000, 0.6]], "maxCount": 2, "durationMs": { "mu": 5.1, "sigma": 0.3 } },
  "overshoot": { "probability": [[200, 0.1], [600, 0.3], [1000, 0.4]], "ratio": { "mean": 0.04, "sd": 0.02 }, "maxPx": 50 },
  "curvature": { "bins": [{ "angle": 0, "leftProbability": 0.7, "ratio": { "mean": 0.05, "sd": 0.03 } }] },
  "tremor": { "frequencyHz": 10, "amplitudePx": 0.4, "driftPx": 1.2 },
  "sampling": { "frameMs": 16.67, "jitterRatio": 0.05 },
  "click": { "dwellMs": { "mu": 5.2, "sigma": 0.4 }, "pressMs": { "mu": 4.5, "sigma": 0.3 }, "landing": { "sdRatio": 0.18 } },
  "source": { "trials": 342, "sessions": 2, "devicePixelRatio": 1, "pollingHz": 1000 }
}
```

- `probability` 一类是按距离的分段线性表 `[[距离px, 概率], ...]`；对数正态参数 `mu/sigma` 以毫秒的自然对数为单位。
- `velocityShape` 是 21 点归一化速度曲线（首尾为 0，最大为 1），运行时积分并归一化成进度曲线，替代固定的最小加加速度。
- `curvature.bins` 固定 8 项（0°、45°…315°，屏幕坐标、x 向右为 0°、顺时针）。
- profile 是聚合参数，不含原始轨迹；是否提交由用户决定，默认放忽略区。

### 5.2 算法扩展（ghost.rs 与 ghost-cursor.mjs 同步）

`generatePath/mouseMoveTo` 新增两个可选参数：`profile`（MouseProfile 对象）和 `targetWidth`（Fitts 公式里的 W，正数 px；缺省用 `profile.fitts.defaultWidth`，没有 profile 时取 32）。不给 `profile` 时**行为与 S359 完全一致**（含随机数抽取顺序），已有的金标准测试不能变。

给了 `profile` 时：
1. 时长：`MT = (a + b·log2(弧长/W + 1))·exp(N(0, residualSd))`；`moveSpeed`、`durationMs` 的优先级不变（durationMs > moveSpeed > profile）。
2. 主运动只走到 `primaryReach` 比例的距离（有过冲时超过 1），速度曲线来自 `velocityShape`。
3. 按 `submovement.probability(D)` 决定 0..maxCount 次修正子运动，每次时长取对数正态分布，形状用最小加加速度，最后一次精确落到终点。
4. 过冲概率、幅度来自 `overshoot`，替代固定的 35% 和 3–8%。
5. 弯曲：按运动方向所在的 bin 决定偏向哪一侧（`leftProbability`）和最大侧偏比，再反解贝塞尔控制点的偏移量，不再随机选侧。
6. 抖动：替换每帧独立的白噪声，改为若干个频率在 `frequencyHz` 附近的正弦分量（相位由种子决定）叠加慢漂移，幅度按 `tremor` 设置，两端衰减为 0。
7. 采样帧距与抖动来自 `sampling`。坐标量化保持整数像素（第 0 节决定不改）。
8. `click` 段不进入轨迹生成。停留时间、按住时长、落点由调用方使用：在 `scripts/mouse-calibration/` 提供一个纯 JS 工具 `sampleClick(profile, seed)`，返回 `{dwellMs, pressMs, landing:{dx,dy}}`；**不新增原生 API**。

随机数抽取顺序：profile 分支另写一份固定顺序，并在两份实现的注释里列明。

### 5.3 参数校验

- `profile` 必须是普通对象，按 schema 逐层校验：未知字段、缺必填字段、非有限数、概率不在 [0,1]、表格非单调递增的距离、`velocityShape` 长度不是 21 或首尾不为 0，均抛 `TypeError`（Node 为 Promise 拒绝）。现有 `number_fields` 只支持扁平数字，需要新写一个嵌套解析器（Rust 侧用 serde + `deny_unknown_fields` 再加数值校验即可），并保持“已知可选字段为 undefined 视为省略、显式 null 拒绝”的既有约定。
- profile 体积上限 64KB（JSON 序列化后），超出拒绝。

### 5.4 S363 验收

- Rust 单测：无 profile 时 S359 金标准不变；有 profile 时新增 JS 生成的金标准；校验失败的分支逐个测试。
- `scripts/ghost-path-regression.mjs` 加入带 profile 的原生与 JS 1e-8 对比用例。
- 用拟合出的 profile 重新跑 `analyze.mjs` 的基线对比：MT、峰值速度、峰值时刻比、最大侧偏比、子运动个数的 D_KS <0.2；过冲率与真人相差不超过 10 个百分点。达不到就在报告中如实列出，不得放宽阈值后宣称通过。
- 文档：`HUAIBAO_INPUT.md`（参数表、profile 字段逐项说明、可直接运行的双端示例，示例 profile 用合成数据）、`HUAIBAO_CONTROLS.md` 参数表、`index.d.ts` 新增 `MouseProfile` 类型且逐字段 JSDoc、`HUAIBAO_UPDATES.md` 记录；`node scripts/huaibao-docs-check.mjs` 通过。

## 6. S364 方案 B：回放用户录下的轨迹

回放不会真实等待：生成的点列交给 `mouseMoveTo` 既有的 Page 虚拟时钟推进，按 `timeOffsetMs` 推进逻辑时间并派发事件。实测（旧 SDK）2000ms 的轨迹真实耗时 69ms，页面 `performance.now()`/`Date.now()` 前进 2002ms、期间 100ms 定时器触发 20 次；完成后时钟冻结，需要时调用 `clock.resume()`。

### 6.1 建库

`scripts/mouse-calibration/build-library.mjs <rec*.json...> --profile profile.json --out doc/evidence/mouse-calibration/library.json`：
- 只收有效试次。每条记录：`D`、方向角、`W`、`MT`；以及**派发的 pointermove 序列**，每个事件为 `[t, x, y]`，时间相对 onset、坐标相对起点，同时附带该事件合并的原始采样（`coalesced`）。合并采样留给将来 `getCoalescedEvents` 支持后使用，本任务只回放派发序列。
- 截掉 onset 之前的静止段与 arrival 之后的点击段；保留起止阶段的慢速部分。
- 库头部记录 `schemaVersion`、`source`（同 profile）和覆盖表（D 档 × 8 方向的条数）。覆盖不足的格子（少于 8 条）在建库报告中列出。
- 库越大重复越少：1 轮约 190 条可用，2 轮更好；文件放忽略区，不提交。

### 6.2 运行时算法（`generateReplayPath`，Rust 与 JS 逐步一致）

1. **选样**：对每条库记录打分 `score = |ln(D_new/D)|/ln(1.25) + |Δ角度|/30°`，取 `score ≤ 2` 的候选；按分数排序取前 8 条，用种子随机选 1 条。没有候选时按 `replayFallback` 处理：`'synthetic'`（缺省）退回方案 A（有 profile 用 profile，否则 S359 算法），`'error'` 抛 `TypeError`。
2. **分解**：把选中的路径分成平滑分量（5Hz 低通）和残差（手抖）。
3. **几何变换**：平滑分量做相似变换（旋转+均匀缩放），把录制起点→录制终点精确映射到新起点→新终点；再额外旋转 ±2°，并把侧偏分量乘以 U(0.9, 1.1)，然后重新校正终点。残差只旋转、不缩放（手抖幅度与距离无关）。
4. **时间变换**：`k = MT_profile(D_new)/MT_profile(D)`，夹在 [0.8, 1.25]，再乘以 U(0.95, 1.05)；所有事件时间乘以 k。给了 `durationMs` 时改为整体缩放到该总时长。
5. **输出**：沿用 `generatePath` 的合同——首点为 from（时间 0）、末点精确为 to、时间单调不减、中间点取整且相邻不重复、最多 10000 点。

“变换+扰动”是为了避免同一条真人轨迹被原样重复使用；库越大越安全。

### 6.3 接口

- PageOptions 新增 `input` 对象（`moli-embed/src/options.rs`，同样 `deny_unknown_fields`）：
  ```json
  { "input": { "traceLibrary": { "file": "mouse/library.json" } } }
  ```
  `file` 相对 `baseDir`；在 Page 创建时于 blocking 池中读取并校验一次，解析结果放在只读 `Arc` 中供该 Page 使用；文件不存在或格式错误时 Page 创建失败并给出明确错误。为控制内存，库文件上限 32MB。只有 `file` 一种来源，不提供内联（库很大，经 Node JSON 传入成本高）。
- `generatePath/mouseMoveTo` 新增 `mode: 'synthetic' | 'replay'`（缺省 `'synthetic'`）和 `replayFallback: 'synthetic' | 'error'`（缺省 `'synthetic'`）。`mode:'replay'` 与 `spreadOverride`、`moveSpeed` 互斥，同时出现抛 `TypeError`；可以与 `profile`（用于时间缩放和兜底）、`durationMs`、`seed` 一起使用。Page 没有加载库时，`mode:'replay'` 按 `replayFallback` 处理。
- 独立 JS：`scripts/ghost-cursor.mjs` 新增命名导出 `generateReplayPath(from, to, library, options)`，用于对等测试和无 Moli 场景。

### 6.4 S364 验收

- Rust 单测与 JS 对等：同一个合成小库、同一个种子，原生与 JS 误差 1e-8；覆盖选样、兜底两分支、互斥参数报错、终点精确、时间单调、点数上限。
- 防重复：同一库对同一对端点连续用 20 个种子生成，任意两条轨迹不得逐点相同。
- 统计：用回放模式重跑 `analyze.mjs` 的基线对比，各运动学指标的 D_KS 应不差于方案 A；如果更差，在报告中如实写明。
- 文档：`MOLI_CONFIGURATION.md` 加 `input.traceLibrary`（类型、路径基准、生效时机、Page/iframe/Worker 作用域、错误、内存上限），`Huaibao/examples/MOLI_PAGE_OPTIONS.json` 只有在示例库为合成数据时才加入；`HUAIBAO_INPUT.md` 写 `mode/replayFallback`，并附双端示例（用脚本生成的合成小库）；`index.d.ts` 的 PageOptions 和 `MousePathOptions` 补齐 JSDoc；`MOLI_IMPROVEMENTS.md` 与 `HUAIBAO_UPDATES.md` 各记一条并互相链接。

## 7. S365（可选）拖动滑块

验证码业务需要时再做：录制页加一组“按住滑块拖到目标刻度再松开”的试次（D 取 100–300px，目标容差 3–10px）。指标在第 4 节基础上增加：按下后到开始移动的延迟、拖动中的竖直漂移、接近目标时的减速与微调次数、松开前的停顿。A 和 B 各增加一个 drag 场景（按压期间 `mouseMoveTo` 本来就保留 `buttons=1`，无需新的原生能力）。

## 8. 已知风险与边界

- **两处不修的问题**（第 0 节）：即使轨迹形状完全贴近真人，读 `getCoalescedEvents()` 的检测仍能区分；dpr≠1 的指纹配置下，整数坐标可能不一致。完成 A/B 也不能宣称“无法区分”。
- **录制环境≠运行环境**：用户录制所用的浏览器、dpr、屏幕尺寸、鼠标回报率，可能与 Moli 页面的指纹配置不同。profile 和库的 `source` 必须记录录制环境；运行时视口差异大时（例如录制在 1920 宽、运行在 1280 宽），长距离样本会不足，应依赖兜底。
- **个人特征**：拟合的是一个人的习惯。多账号场景下所有会话共用同一套特征，本身可能成为关联信号；需要时应录制多个人，或在 profile 层面加随机化，这超出本任务范围，记为后续决策。
- **过拟合**：样本少时子运动、过冲等参数不稳定。每个参数在报告中给出样本数与置信区间，样本少于 30 的参数退回 S359 的默认值。
- **隐私**：原始录制和回放库能反映用户的操作习惯，只放忽略区；清理时删除整个 `doc/evidence/mouse-calibration/`。

## 9. 我的建议：怎么做

1. 先录 1 轮（约 190 条轨迹+点击）开始分析；要用回放再补 1 轮，换个时间段录；如果业务涉及滑块，同时录一轮拖动（S365）。
2. 跑 S362，先拿到“当前算法 vs 你”的差距报告。哪些指标明显偏离，决定 A 优先改哪几项；不要一次改全部。
3. **先做 A**。B 的时间缩放和无候选时的兜底都依赖 A 的拟合参数，而且 A 不保存原始轨迹，泄露面更小。
4. A 达标后再做 B，作为可选模式：日常移动用 A，验证码点击、滑块这类高风险步骤用 `mode:'replay'`。
5. 换鼠标、换电脑或改了系统缩放、指针速度后要重新录制；profile 和库按设备分开保存。

## 10. 项目规则提醒（执行 AI 必读）

- 每个阶段开始和结束都更新 `PLAN/EXECUTION_PLAN.md` 对应的 S 编号；“已完成”必须附命令和原始输出。
- 公开参数、类型、PageOptions 变化必须在同一次改动中同步手册、示例、`index.d.ts` 和更新记录（`AGENTS.md`“使用手册与更新记录”一节）。
- Rust 改动按 `AGENTS.md`“构建与验证”：先 `build-windows.bat quick all` 或受影响 crate 的 `cargo check`，再跑定向测试；不要默认跑 workspace 级测试。
- 新增函数、配置字段和导出类型都要写中文语义注释（JSDoc/rustdoc）。
- 不得提交 `doc/evidence/mouse-calibration/` 下的任何文件；提交前用 `git status --ignored` 核对。

## 11. 交接提示词（可直接发给执行 AI）

```text
请阅读仓库根 AGENTS.md 和 PLAN/S-mouse-trajectory-calibration.md，按文中 S360→S361→S362→S363→S364 的顺序执行鼠标轨迹校准任务。
约束：不得启动或连接本机浏览器，录制页由我手动打开；录制数据只能放 doc/evidence/mouse-calibration/ 且不提交；
不修 getCoalescedEvents 空数组和坐标取整两个问题；不给 profile 时 generatePath 的输出必须与现有金标准完全一致。
每个阶段结束时更新 PLAN/EXECUTION_PLAN.md，并给出命令、原始输出和未验证项。S361 需要我人工录制，做完 S360 就停下来，等我录完。
```
