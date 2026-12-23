# 差异清单 MISSING.md 复核（S386，2026-12-21）

原清单在服务器 `/opt/claude/补齐/MISSING.md`，对照的是 Chrome 109/159。Moli 的身份是 154，所以本次改用 Google Chrome 正式版 154.0.8037.92 重测，并用 159 交叉核对。被测为 S385 最终 arm64 SDK（`ce9b4e87b7`）。

环境限制：真 Chrome 跑在 Linux arm64、无 GPU、无 Windows 字体；与字体、显卡、系统主题有关的取值不能作为 Windows 目标值。

共 106 项：确认要补 49、部分成立 12、只差报错文字 16、不用补 22、改配置即可 5、本机测不了 1、已有决定 1。

## 按来源归类

判断方法：用真 Chrome 154 的实测值填满 `fingerprint.profile`，再让 Moli 读一遍。配好就一致的归甲；页面自己改完会读回来的值，配置给不了，归丙。

| 类别 | 数量 | 编号 |
| --- | --- | --- |
| 甲 配置即可 | 7 | F6 C1 E37 E41 E45 E46 R3 |
| 乙 缺配置入口 | 9 | F5 E14 E15 E18 E19 E38 E52 E22 V1 |
| 丙 原生必补 | 59 | F1 F2 F3 F4 F7 S2 C2 C3 C4 C5 C6 C8 E1 E2 E3 E5 E6 E7 E8 E9 E10 E11 E12 E13 E16 E20 E21 E24 E25 E27 E34 E35 E39 E42 E43 E48 E49 E55 G0 G1 G2 W2 W3 C9 C10 U3 U4 U5 U6 E23 E40 G4 T1 T3 V2 V3 V5 W5 W7 |
| 丁 渲染结果 | 8 | E26 E32 E33 E30 W4 W6 R1 R2 |
| 戊 不用补 | 23 | S1 C7 E4 E17 E36 E47 E53 E59 G3 G7 W1 E28 E29 E40b G5 G6 G8 T2 V4 V6 I1 I2 W8 |

WebGL 的分界：配置后 WebGL1 参数 83/83、WebGL2 参数 133/133、扩展列表与真 Chrome 一致；下列读回与配置无关，全部不对：

| 页面操作 | 真 Chrome | Moli（已填满配置） |
| --- | --- | --- |
| `clearColor(.25,.5,.75,1)` 后读 `COLOR_CLEAR_VALUE` | `[0.25,0.5,0.75,1]` | `[0,0,0,0]` |
| `enable(BLEND)` 后读 `getParameter` / `isEnabled` | `true` / `true` | `false` / `null` |
| `depthFunc(LEQUAL)` 后读 `DEPTH_FUNC` | 515 | 513 |
| `viewport(1,2,3,4)` 后读 `VIEWPORT` | `[1,2,3,4]` | `[0,0,16,16]` |
| 绑定 buffer / texture 后读当前绑定 | 就是刚绑定的对象 | 不是 |
| `activeTexture(TEXTURE3)` 后读 | 33987 | 33984 |
| `vertexAttribPointer` 后读 `getVertexAttrib` | 实际值 | `undefined` |
| 编译写错的着色器 | 失败并有日志 | 报告成功、无日志 |
| 传非法枚举后 `getError()` | 1280 | 0 |
| `loseContext()` 后 `isContextLost()` | true | false |
| `getContextAttributes()` | 含 `powerPreference` 等 | 缺字段 |

着色器、`getError()`、`getContextAttributes()` 是本次新发现，原清单没有。WebGL1 的 `readPixels` 没有配置键，只有 WebGL2 有 `webgl2Data`。

## 建议批次

| 批次 | 内容 | 编号 |
| --- | --- | --- |
| 1 跨域窗口 | 跨域跳转、`frameElement`、索引访问、`SecurityError`、跨域内嵌空白子帧 | U3 U4 U5 G0 E23 |
| 2 报错文字 | 前缀、参数原文；改动小，可一次改完 | C4 C5 C6 C8 E1 E2 E3 E5 E6 E7 E8 E9 E10 E11 E12 U6 |
| 3 小接口与标签 | 缺失的属性、方法、返回值 | E27 E34 E35 E43 E55 E18 E19 E38 E40 E52 V3 V5 G4 W2 W3 C9 C10 E16 E22 |
| 4 计时与媒体 | Resource/Navigation Timing、定时器下限、codec 能力、WebRTC SDP | S2 E48 T1 T3 E14 E15 E39 F7 |
| 5 2D 画布与字体加载 | 位图、`Path2D`、颜色函数、混合模式、evenodd、径向渐变、字体失败、SVG 文本 | F2 F3 E21 E42 G1 C2 E24 E25 E26 E30 E32 E39 F4 E49 W7 G2 |
| 6 WebGL 状态 | 上下文丢失、`getVertexAttrib`、状态参数、清屏读回 | F1 C1 C3 E13 E20 W4 W5 |
| 7 真实渲染 | 文字抗锯齿、音频合成、WebGL 出图；工作量最大 | R1 E33 W6 R2 |

## 注入脚本里应当撤掉的

按 154 身份，下列补丁会制造新的矛盾：C7、E4（不该抛错）、E17、E53（不该有的接口）、E18（应改值，不该删）、E36、W1（不该有）、G7（SETTINGS 已正确，不要覆盖）。

## 逐项结论

| 编号 | 归类 | 结论 | 说明 |
| --- | --- | --- | --- |
| F1 | 丙 原生必补 | 确认要补 | `loseContext()` 无效果，不派发事件 |
| F2 | 丙 原生必补 | 确认要补 | 抛 `TypeError` |
| F3 | 丙 原生必补 | 确认要补 | 返回 `undefined` |
| F4 | 丙 原生必补 | 确认要补 | 不存在的本机字体也算加载成功 |
| F5 | 乙 缺配置入口 | 确认要补 | `full` 模式设 `innerHeight` 只改读数，`clientHeight` 仍是 1080；改用 `emulation-only` 虽一致，却会丢掉画布和 WebGL 配置 |
| F6 | 甲 配置即可 | 改配置即可 | 1.48GB 对 4.4GB，可用 `memory` 配置；默认值建议改 |
| F7 | 丙 原生必补 | 确认要补 | SDP 只有 227 字节，缺 ICE/DTLS 字段 |
| S1 | 戊 不用补 | 不用补 | 已和 Chrome 一致 |
| S2 | 丙 原生必补 | 确认要补 | `fetch` 没有 Resource Timing 条目 |
| C1 | 甲 配置即可 | 确认要补 | 默认配置下 WebGL1 的 `VENDOR`/`RENDERER` 为空串。真 Chrome 中 `VENDOR` 是 `WebKit`，`WebKit WebGL` 是 `RENDERER`，清单写反 |
| C2 | 丙 原生必补 | 确认要补 | 方法返回 `undefined`；154 还多 `colorType`、`toneMapping` 两个字段，清单值已过时 |
| C3 | 丙 原生必补 | 确认要补 | 全部返回 `undefined` |
| C4 | 丙 原生必补 | 只差报错文字 | 露出内部解析器文本；空选择器的真实文本是 `The provided selector is empty.` |
| C5 | 丙 原生必补 | 只差报错文字 | 缺前缀与标签名 |
| C6 | 丙 原生必补 | 只差报错文字 | 把参数名 `position` 当成了值 |
| C7 | 戊 不用补 | 不用补 | 真 Chrome 154、159 都**不抛**，照清单补会变错 |
| C8 | 丙 原生必补 | 只差报错文字 | 缺前缀 |
| E1 | 丙 原生必补 | 只差报错文字 | 4 个方法都缺前缀，`Hierarchy Error` 文本不对 |
| E2 | 丙 原生必补 | 只差报错文字 | 缺前缀和 token 原文 |
| E3 | 丙 原生必补 | 只差报错文字 | 缺非法字符 |
| E4 | 戊 不用补 | 不用补 | 真 Chrome 154、159 都**不抛** |
| E5 | 丙 原生必补 | 只差报错文字 | 两个方法名写在一起，且无具体 URL |
| E6 | 丙 原生必补 | 只差报错文字 | 应为 `Invalid URL` |
| E7 | 丙 原生必补 | 只差报错文字 | 文本不同 |
| E8 | 丙 原生必补 | 只差报错文字 | 只剩 `ResizeObserver` 是 Firefox 风格 |
| E9 | 丙 原生必补 | 只差报错文字 | 只缺前缀；真 Chrome 不含 encoding 名 |
| E10 | 丙 原生必补 | 只差报错文字 | 已经会抛，只缺前缀 |
| E11 | 丙 原生必补 | 只差报错文字 | `http://` 地址已一致（会转成 `ws://`）；只有 `ftp` 的文本不同 |
| E12 | 丙 原生必补 | 只差报错文字 | 真 Chrome 也**不支持**多参数 `:lang()`，同样抛错，只差文本 |
| E13 | 丙 原生必补 | 确认要补 | 同 C3 |
| E14 | 乙 缺配置入口 | 确认要补 | 不存在的 codec 也报支持；`smooth` 恒为 false |
| E15 | 乙 缺配置入口 | 确认要补 | vp9、av1、aac、mp3 都报不支持 |
| E16 | 丙 原生必补 | 确认要补 | 返回 0；应钳到约 ±33554430 |
| E17 | 戊 不用补 | 不用补 | 真 Chrome 154、159 **也没有**这些接口，补了会露馅 |
| E18 | 乙 缺配置入口 | 部分成立 | 真 Chrome 154 **有**这个属性，值为 2；Moli 为 null，应改值而不是删除 |
| E19 | 乙 缺配置入口 | 部分成立 | 缺 `getSupportedConstraints`（36 项）、`quota` 偏小、`pictureInPictureEnabled` 应为 true；设备列表为空与本机 Chrome 相同 |
| E20 | 丙 原生必补 | 确认要补 | 测的 26 个状态参数中 22 个返回 null，Chrome 只有 2 个 |
| E21 | 丙 原生必补 | 确认要补 | 随 F2/F3 |
| E24 | 丙 原生必补 | 确认要补 | 6 种颜色函数全被忽略 |
| E25 | 丙 原生必补 | 确认要补 | `normal normal` 与行高未规整；宽度依赖字体 |
| E26 | 丁 渲染结果 | 确认要补 | 开真实绘制后仍全按普通覆盖 |
| E27 | 丙 原生必补 | 确认要补 | `className` 多了 setter；缺 `emptyHTML`。`policyNames` 真 Chrome 也没有 |
| E32 | 丁 渲染结果 | 确认要补 | tiny-skia 抛错；original 画成黑色 |
| E33 | 丁 渲染结果 | 确认要补 | 开 `audioRendering` 后波形幅度只有 0.04，应为 1.0 |
| E34 | 丙 原生必补 | 部分成立 | 5 个标签只有 `search` 错；其余与 Chrome 一致，清单写的 Chrome 值不对 |
| E35 | 丙 原生必补 | 部分成立 | 只有 `window` 上缺；`document` 与元素已一致 |
| E36 | 戊 不用补 | 不用补 | 真 Chrome 也没有这些；真正的名字 `oncontentvisibilityautostatechange` 已有 |
| E37 | 甲 配置即可 | 改配置即可 | 由 profile 决定；默认扩展数 39/3 与 Chrome 35/29 不同 |
| E38 | 乙 缺配置入口 | 部分成立 | `matchMedia`、`CSS.supports` 抽测一致；`featurePolicy.features()` 为 0 项（应 75）；`accelerometer` 权限应为 granted |
| E39 | 丙 原生必补 | 部分成立 | 2D 上下文缺 13 个属性；`canPlayType` 对 theora 误报。`<a>.href` 在 Linux 版无差异，须 Windows 复核 |
| E41 | 甲 配置即可 | 改配置即可 | 语言、网速、内存都可配置 |
| E42 | 丙 原生必补 | 部分成立 | `Path2D`、`AudioBuffer.copyTo/FromChannel`、`createImageBitmap(Blob)` 真缺；`replacement` 编码真 Chrome 也抛错 |
| E43 | 丙 原生必补 | 部分成立 | 真缺 `scheduler`、`launchQueue`、`originAgentCluster`、`offscreenBuffering`、`webkitMediaStream`，`prompt` 多 `prototype`；`openDatabase`、`CanvasFilter`、`PaymentInstruments` 真 Chrome 已没有 |
| E45 | 甲 配置即可 | 本机测不了 | 抽测的 4 种字体一致；`fontKerning` 宽度需 Windows 字体 |
| E46 | 甲 配置即可 | 改配置即可 | 需 Windows 字体实测表 |
| E47 | 戊 不用补 | 不用补 | 无 GPU 时真 Chrome 也返回 null；有 GPU 的机器才需要造适配器 |
| E48 | 丙 原生必补 | 确认要补 | `responseStart`、`transferSize`、`nextHopProtocol` 为空，其他阶段已有值 |
| E49 | 丙 原生必补 | 确认要补 | 空来源也算加载成功；真 Chrome 抛 `SyntaxError`，清单写的 `NetworkError` 不对 |
| E52 | 乙 缺配置入口 | 确认要补 | 映射为空，应 48 项 |
| E53 | 戊 不用补 | 不用补 | 这 10 个接口 **159 才有，154 没有**，身份是 154 时不能补 |
| E55 | 丙 原生必补 | 部分成立 | 真缺 `crashReport`、`documentPictureInPicture`、`viewport`、`fence`、5 个 `GPU*` 常量对象和 6 个 `on*`；`SharedArrayBuffer`、`navigator.install` 真 Chrome 也没有 |
| E59 | 戊 不用补 | 不用补 | 初始空白子帧两边都是 1；若指导航后的子帧，请给复现页面 |
| G0 | 丙 原生必补 | 确认要补 | 跨域时应为 null |
| G1 | 丙 原生必补 | 确认要补 | 返回 `undefined` |
| G2 | 丙 原生必补 | 确认要补 | 四个方法都为 0 |
| G3 | 戊 不用补 | 已有决定 | 2026-12-19 已决定保留，避免破坏现有调用 |
| G7 | 戊 不用补 | 不用补 | 默认值已与真 Chrome 154 相同；用外部套件改成 `3:100;4:2097152` 反而不对 |
| W1 | 戊 不用补 | 不用补 | 真 Chrome 的 Worker 里**也没有** `OfflineAudioContext` |
| W2 | 丙 原生必补 | 确认要补 | 缺失 |
| W3 | 丙 原生必补 | 确认要补 | 缺失 |
| C9 | 丙 原生必补 | 确认要补 | 采样率越界不抛 |
| C10 | 丙 原生必补 | 确认要补 | 参数类型错误不抛 |
| U3 | 丙 原生必补 | 确认要补 | 返回 `undefined`，应抛 `SecurityError` |
| U4 | 丙 原生必补 | 确认要补 | 取不到子帧 |
| U5 | 丙 原生必补 | 确认要补 | `href=` 与 `replace()` 都抛错，页面跳转流程会中断 |
| U6 | 丙 原生必补 | 只差报错文字 | `RegExp` 已一致；只差 `getRandomValues` |
| E22 | 乙 缺配置入口 | 确认要补 | 6 种系统色与 Chrome 不同；目标值须在 Windows 上采集 |
| E23 | 丙 原生必补 | 部分成立 | 同源子帧已一致；**跨域 iframe 里再嵌空白或 srcdoc 子帧**仍被拒绝访问 |
| E28 | 戊 不用补 | 不用补 | 已一致，均为 true |
| E29 | 戊 不用补 | 不用补 | 已一致，均为空串 |
| E30 | 丁 渲染结果 | 确认要补 | `evenodd` 无效，`isPointInPath` 恒为 false |
| E40 | 丙 原生必补 | 部分成立 | 只剩 `-4e37px` 应为 `-4e+37px`；`transition`、`font-family` 已一致 |
| E40b | 戊 不用补 | 不用补 | 已一致，都是 `rgb(1, 0, 1)` |
| G4 | 丙 原生必补 | 确认要补 | `toString` 会露出 JS 源码 |
| G5 | 戊 不用补 | 不用补 | 真 Chrome 也只有 3 个，getter 就在 `window` 实例上 |
| G6 | 戊 不用补 | 不用补 | 真 Chrome 也是两个对象 |
| G8 | 戊 不用补 | 不用补 | 现为 5.3ms 与 17.4ms，Chrome 4.1 与 16.6，已接近 |
| T1 | 丙 原生必补 | 确认要补 | 2.0µs，Chrome 0.3µs；绝对值不大 |
| T2 | 戊 不用补 | 不用补 | 已修好，Worker 与主线程同速 |
| T3 | 丙 原生必补 | 确认要补 | 嵌套 `setTimeout(0)` 没有 4ms 下限，间隔 0.1ms |
| V1 | 乙 缺配置入口 | 确认要补 | 恒为 0；配置里没有这个字段 |
| V2 | 丙 原生必补 | 部分成立 | 1260 对 1226；属于已登记的 C8、C11 |
| V3 | 丙 原生必补 | 确认要补 | 两个标签都不对 |
| V4 | 戊 不用补 | 不用补 | 解析结果已一致，只差句末一个句号 |
| V5 | 丙 原生必补 | 确认要补 | 缺标签 |
| V6 | 戊 不用补 | 不用补 | 154 确实有，159 才移除，应保留 |
| I1 | 戊 不用补 | 不用补 | 未复现：跨域 iframe 内两个脚本都执行了 |
| I2 | 戊 不用补 | 不用补 | 未复现：执行时地址与 `top` 都正确 |
| W4 | 丁 渲染结果 | 确认要补 | 连清屏颜色都读不到 |
| W5 | 丙 原生必补 | 确认要补 | 只剩 `WEBGL_lose_context` 取不到 |
| W6 | 丁 渲染结果 | 确认要补 | 依赖字体 |
| W7 | 丙 原生必补 | 确认要补 | Worker 里没有 `FontFace` 与 `fonts` |
| W8 | 戊 不用补 | 不用补 | 无 GPU 时真 Chrome 也是 null |
| R1 | 丁 渲染结果 | 确认要补 | 开真实绘制也只有 2 个灰阶，Chrome 约 220 |
| R2 | 丁 渲染结果 | 确认要补 | `drawArrays` 不出图，需要完整的软件渲染器 |
| R3 | 甲 配置即可 | 改配置即可 | profile 未命中时才发生 |

## 复现

```sh
cd scripts/gc-bench/missing-probe
DISPLAY=:97 node run.cjs chrome /root/.claude/tools/chrome/stable-154/chrome chrome.json
node run.cjs moli <SDK目录> moli.json
OPT='{"canvasBackend":"tiny-skia","audioRendering":true}' node run.cjs moli <SDK目录> moli-render.json
T=$PWD/config-tests.js OPTF=<PageOptions.json> node run.cjs moli <SDK目录> config.json  # 配置归类
node cross-origin-nav.cjs moli <SDK目录> href
node init-script.cjs <SDK目录>
```
