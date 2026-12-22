# S388 第二份差异清单复核（20261222）

- 【来源】用户 2026-12-21 23:44 更新的 `MISSING.md`，要求“把下一批的总结一下告诉我”。
- 【状态】用户同意后已实现，结果见 [EXECUTION_PLAN.md](EXECUTION_PLAN.md) 的 S388；下表“Moli 现状”是实现前的采集值。
- 【方法】同一脚本 `scripts/gc-bench/missing-probe/batch2.js` 在 Google Chrome 154.0.8037.92 正式版（Linux arm64，有界面）和 S387 的 arm64 SDK 上各跑一次。清单以 Chrome 109/159 为准，Moli 的目标版本是 154，两者冲突时以 154 实测为准。
- 【限制】没有 Windows 版 Chrome 154 可对照。与系统、显卡、字体有关的项只能说明 Linux 上的结果。

## 甲、需要改代码（与配置无关）

| 编号 | 项 | Chrome 154 实测 | Moli 现状 |
| --- | --- | --- | --- |
| A1 | `fetch()` 的 RequestInit 校验：`mode: 'navigate'`、非法 `cache`、`only-if-cached`、非法 `referrerPolicy`、非法 `referrer`、流式正文缺 `duplex`、`integrity` 不符 | 拒绝，各有固定文案 | 全部放行并发出请求 |
| A2 | `fetch()` 的 `headers`、`signal`、`priority` 文案 | 带 `Failed to read the 'x' property from 'RequestInit'` | 缺前缀或枚举名不同 |
| A3 | `fetch()`、`new Request()` 非法 URL | `Failed to parse URL from …` | 自有文案 |
| A4 | `fetch()` 网络失败、端口被禁、`ftp:` | 统一 `Failed to fetch` | 露出内部文案 |
| A5 | 主机名含空格（`http://a b/`、`wss://x y`）：`URL`、`Request`、`WebSocket`、`EventSource`、XHR、`Worker`、`SharedWorker`、`sendBeacon`、`import()`、`window.open()`、`a.href` | 空格编码为 `%20`，不判为非法 | 判为非法；`a.href` 的 `protocol` 为空 |
| A6 | `history.pushState/replaceState` 报错中的非法主机名 | `http://a%b/` 写成 `http://a%25b/`，`http://a<b/` 写成 `http://a%3Cb/` | 原样输出；其余文案一致 |
| A7 | `serviceWorker.register()`、`getRegistration()` 的非法 URL、404、scope 报错 | 固定文案，跨源为 `SecurityError` | 自有文案，一律 `TypeError` |
| A8 | `import()` 的裸模块名、404、非法 URL | `Failed to resolve module specifier 'x'`、`Failed to fetch dynamically imported module: …` | 露出内部文案 |
| A9 | `window.open()` 非法 URL | 文案含编码后的 URL | 文案不含 URL |
| A10 | `permissions.query({name: 'push'})` 缺 `userVisibleOnly` | `NotSupportedError` | 返回 `prompt` |
| A11 | `navigator.getGamepads()` | 4 个 `null` | 空数组 |
| A12 | `navigator.scheduling.isInputPending()` | `false` | `undefined` |
| A13 | `document.fullscreenEnabled` | `true` | `false` |
| A14 | `screen.isExtended` | `false` | `null` |
| A15 | `chrome.loadTimes()` 的 `npnNegotiatedProtocol`、`connectionInfo` | `unknown`、`http/1.1` | 空串、`unknown` |
| A16 | `getEntriesByType('visibility-state')` | 1 条 | 空 |
| A17 | `isSecureContext` | 可枚举访问器 | 不可枚举的普通值 |
| A18 | `ontouchend`、`ontouchmove`、`ontouchcancel` | 都不存在 | 存在 |
| A19 | `VideoDecoder`、`AudioDecoder`、`VideoEncoder`、`AudioEncoder` 的 `isConfigSupported()` | 返回结果 | 抛 `Illegal invocation` |
| A20 | `navigator.plugins.namedItem(0)` | `null` | 返回第一个插件 |
| A21 | `Navigator.prototype.getAutoplayPolicy` | 不存在 | 存在 |
| A22 | `performance.now()` 单次开销（本机） | 0.50 微秒 | 2.40 微秒；`Date.now()` 两端都是 0.16 |

## 乙、靠配置返回，未配置时的默认值要定

| 编号 | 项 | 说明 |
| --- | --- | --- |
| B1 | `measureText()` 的宽度与各高度 | 未配置返回 0。清单里的固定 234px 已不再出现。可内置常见字体的度量表作为默认值 |
| B2 | `toDataURL()`、`toBlob()`、`convertToBlob()`（含 JPEG、WebP、WebGL 画布） | 未配置时 `toDataURL()` 返回 `data:,`。可改为返回对应尺寸和格式的空白图，内容仍靠配置 |
| B3 | 透明 PNG 解码后取像素、画布转图片再解码 | 默认画布模式不解码图片；开真实画布后端才有 |
| B4 | `OfflineAudioContext` 默认全 0 | `audioRendering: false` 所致，配置 `audio.offline` 或打开渲染 |
| B5 | `innerWidth/innerHeight` 与 `outerWidth/outerHeight` | 默认都是 1920×1080；真 Chrome 的外框更高、滚动条占宽度。可调整默认值 |
| B6 | `speechSynthesis.getVoices()` 数量 | 随机器，配置 `speechSynthesis.voices` |
| B7 | `mediaDevices.enumerateDevices()` | 本机没有设备，真 Chrome 也返回空数组。有设备的机器返回 3 项，目前没有配置入口，可补 |
| B8 | `gpu.requestAdapter()` | 本机没有显卡，真 Chrome 也是 `null`。没有配置入口，可补 |
| B9 | WebGL2 扩展列表 | 随显卡，配置 `canvas.webgl2Extensions` |
| B10 | `connection.rtt`、`connection.downlink` | 随网络，配置 `connection.*` |
| B11 | `deviceMemory` | 随机器，配置 `navigator.deviceMemory` |

## 丙、需要单独授权（会改动现有全局对象）

| 编号 | 项 | 说明 |
| --- | --- | --- |
| C8 | `window` 属性顺序 | 与 Chrome 不同；维护者 2026-12-22 确认不对齐 |
| C11 | `window` 比 Linux 版 Chrome 154 多 34 个名字 | 含 `clearImmediate`、`webkitStorageInfo`、`webkitAudioContext`、`WebMCPEvent`、`FileSystem*`。其中 `Bluetooth*` 以及 `navigator.bluetooth`、`canShare`、`share` 在 Windows 版上本来就有，不能照 Linux 删 |
| — | `window.huaibao` | 用户 2026-12-19 已决定保留 |

## 丁、已经一致

- 权限名校验与各权限的默认状态、存储配额、键盘布局、`doNotTrack` 与 `DNT` 请求头。
- `FontFace.load()`、`document.fonts.check()`、`createImageBitmap(canvas)`、`canPlayType()` 四项、媒体元素构造报错。
- `AES-CTR`、`wrapKey/unwrapKey`、WebRTC offer、`performance.timing`、主文档 `nextHopProtocol` 与 `activationStart`、`screenX/screenY`。
- `new URL()`、`WebSocket`、`EventSource`、`XMLHttpRequest`、`Worker`、`SharedWorker` 对 `http://[` 一类地址的报错。
- `Sec-CH-UA*` 大小写、`Priority`、JS 与请求头的 UA 版本、`trustedTypes`。
- `Highlight` 与 14 个窗口方法的 `toString()`、`plugins.namedItem()` 缺参报错。

## 戊、对 154 不成立，不应改

| 项 | Chrome 154 实测 |
| --- | --- |
| `openDatabase`、`CanvasPaintEvent`、`HTMLInstallElement`、`navigator.install`、`navigator.speechSynthesis` | 不存在 |
| `originAgentCluster`、`WebTransport*` | 存在，Moli 也有 |
| FLEDGE 旧接口（`joinAdInterestGroup` 等） | 仍在 |
| `plugins.refresh()` 后换新对象 | 仍是同一对象 |
| `Accept-Encoding` 不含 `zstd`、`Accept` 含 `image/jxl` | 154 含 `zstd`，不含 `image/jxl`；两端一致 |
| UA 品牌 `Not/A)Brand` | 154 为 `Not A(Brand` |
| `history.length` 为 2、`document.hasFocus()` 为 `false`、`serviceWorker.controller` 有值 | 取决于操作过程，相同条件下两端一致 |
| 只走 HTTP/1.1 | 取决于目标站与代理 |

## 己、无法在本机核实

- `moli.exe serve --trace 1` 日志为空：代码里日志默认级别 `info`，会写入。release 版 exe 或 `--log-level` 低于 `info` 时会得到 0 字节文件。需要 Windows 的 dev 版 exe 确认。
- `huaibao.input.mouseMoveTo` 与 Kasada 两节是第三方站点的采集结果。通用的浏览器差异已分别归入上面各项，不做针对该站点检测的处理。
