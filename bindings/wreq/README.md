# @huaibao/wreq

带 Chrome 154 指纹的 Node.js 请求库。TLS 握手、HTTP/2 参数、请求头的取值与顺序都按真实浏览器发送，用法与内置 `fetch` 基本相同。

它是独立模块，不需要 Moli，也不带页面、渲染或 V8。

| 平台 | 原生文件 |
| --- | --- |
| Windows x64 | `native/wreq.win32-x64.node` |
| Linux x64（glibc） | `native/wreq.linux-x64.node` |
| Linux arm64（glibc） | `native/wreq.linux-arm64.node` |

需要 Node.js 20 以上。三个平台的文件在同一个包里，运行时自动选择；其他平台（macOS、Alpine 等）会报 `Unsupported platform`。

## 安装

```bash
npm install ./huaibao-wreq-0.1.2.tgz
```

也可以不安装：解压后保留 `dist/` 与 `native/` 的相对位置，直接 `require('./package/dist/wreq.cjs')`。

## 快速开始

```js
import { fetch } from "@huaibao/wreq";

const response = await fetch("https://example.com/");
console.log(response.status, await response.text());
```

CommonJS：

```js
const { fetch } = require("@huaibao/wreq");
```

不写任何选项时，等同于 **Windows 上的 Chrome 154 在地址栏打开这个地址**。

## 打开页面与页面内请求

浏览器打开页面和页面里脚本发出的请求头不同，用 `resourceType` 区分：

| `resourceType` | 对应浏览器里的 | 适用 |
| --- | --- | --- |
| `document`（默认） | 地址栏或链接打开页面 | 取网页 |
| `fetch` | 脚本里的 `fetch()` | 接口 |
| `xhr` | 脚本里的 `XMLHttpRequest` | 接口，网站用 axios、jQuery 时选它 |

```js
import { createSession } from "@huaibao/wreq";

const session = await createSession({ browser: "chrome_154", os: "windows" });

// 打开页面（默认 document）
await session.fetch("https://example.com/");

// 页面内的接口请求
const response = await session.fetch("https://example.com/api", {
  method: "POST",
  resourceType: "fetch",
  headers: {
    "Content-Type": "application/json",
    Origin: "https://example.com",
    Referer: "https://example.com/",
  },
  body: JSON.stringify({ a: 1 }),
});
console.log(await response.json());
await session.close();
```

- `sec-fetch-site` 按 `Origin`（没有则按 `Referer`）与目标地址自动算出同源、同站或跨站。`Origin` 与 `Referer` 不会自动补，需要自己写。
- 模拟 `<img>` 标签加载图片时，在 `fetch` 基础上覆盖几个头，顺序会自动按图片请求排列：

```js
const image = await session.fetch("https://example.com/a.png", {
  resourceType: "fetch",
  headers: {
    Accept: "image/avif,image/webp,image/apng,image/svg+xml,image/*,*/*;q=0.8",
    "Sec-Fetch-Mode": "no-cors",
    "Sec-Fetch-Dest": "image",
    Priority: "u=2, i",
    Referer: "https://example.com/",
  },
});
const bytes = Buffer.from(await image.arrayBuffer());
```

- 自己写的同名请求头总是覆盖默认值；其余头仍按浏览器顺序排列。
- `fetch` 与 `xhr` 只支持 Chrome、Edge、Opera。
- 普通 `http://` 地址不发 `sec-ch-ua*` 与 `Sec-Fetch-*`，与浏览器一致（`localhost` 除外）。

### 请求头的顺序

顺序由库按真 Chrome 的规则排好，**随便怎么写都行**。页面脚本请求（`fetch`、`xhr`）里，Chrome 按头名的散列值把自定义头和 `sec-ch-ua*`、`User-Agent` 混排，与书写先后无关：

| 你写的 | 实际发出 |
| --- | --- |
| GET，`x1`、`x2`（先后随意） | `sec-ch-ua-platform, x2, user-agent, x1, sec-ch-ua, sec-ch-ua-mobile, accept, …` |
| GET，`Authorization` | `sec-ch-ua-platform, authorization, user-agent, sec-ch-ua, sec-ch-ua-mobile, accept, …` |
| POST，`Content-Type`、`Authorization`、`X-Requested-With` | `content-length, sec-ch-ua-platform, authorization, x-requested-with, user-agent, sec-ch-ua, content-type, sec-ch-ua-mobile, accept, origin, …` |

后面的 `sec-fetch-*`、`referer`、`accept-encoding`、`accept-language`、`cookie`、`priority` 位置固定。

- `content-length` 自动添加；`Content-Type`、`Origin`、`Referer` 需要自己写，写在哪都行。
- `xhr` 与 `fetch` 只在自定义头较多、散列位置冲突时排法不同；此时 `xhr` 的结果与书写先后有关，请按网站脚本设置的先后写。
- 从开发者工具复制来的 `Accept: */*`、`Accept-Language`，以及成对的 `Pragma: no-cache` 与 `Cache-Control: no-cache`，视为浏览器自己加的，排在浏览器的默认位置。
- 带 `Range` 时 `Accept-Encoding` 固定发 `identity`；带 `If-None-Match` 等条件头而没写 `Cache-Control` 时，自动加 `Cache-Control: max-age=0`。两者都与 Chrome 相同。

查看实际发出的顺序：

```js
import { fetch } from "@huaibao/wreq";

const response = await fetch("https://tls.peet.ws/api/all", {
  resourceType: "fetch",
  headers: { x1: "1", x2: "2" },
});
const { http2 } = await response.json();
console.log(http2.sent_frames.find((frame) => frame.frame_type === "HEADERS").headers);
```

要完全自己决定顺序，用 `disableDefaultHeaders: true`，此时只发送自己写的头，按书写先后排列：

```js
await session.fetch("https://example.com/api", {
  disableDefaultHeaders: true,
  headers: [
    ["User-Agent", "my-app/1.0"],
    ["Accept", "*/*"],
    ["Accept-Encoding", "gzip, deflate, br, zstd"],
  ],
});
```

## 换成新版 Chrome（157、159……）

不需要重新编译，传配置即可。配置格式与 Moli 的 `emulation: { file }` **完全相同**，同一个 JSON 文件两边都能用。

以内置的 `chrome_154` 为底，只写有变化的字段，没写的保持 154 原样：

```json
{
  "schemaVersion": 1,
  "base": "chrome_154",
  "tls": {
    "curvesList": "X25519MLKEM768:X25519:P-256:P-384"
  },
  "http2": {
    "initialWindowSize": 6291456
  }
}
```

用文件：

```js
import { createSession } from "@huaibao/wreq";

const session = await createSession({
  emulation: { file: "./chrome-157.json", chromeVersion: 157 },
});
```

或直接传对象：

```js
import { createSession } from "@huaibao/wreq";

const session = await createSession({
  emulation: {
    chromeVersion: 157,
    schemaVersion: 1,
    base: "chrome_154",
    tls: { greaseSigalgsEnabled: true },
  },
});
```

真 Chrome 154–162 默认状态下的 TLS 与 HTTP/2 参数相同，因此**目前用 155–162 只写 `chromeVersion` 即可**：

```js
import { fetch } from "@huaibao/wreq";

await fetch("https://example.com/", { emulation: { chromeVersion: 159 } });
```

`chromeVersion: 159` 已与官方正式版 Google Chrome 159 在 `tls.peet.ws/api/all` 上对照：`ja4`、`peetprint`、HTTP/2 指纹与全部请求头一致。157、158、160 与 Chrome for Testing（关闭实验功能）对照一致。`ja3` 每次连接都不同，真 Chrome 也是如此，不能用来比较。

`chromeVersion` 负责请求头：把 `User-Agent` 的版本改成 157，并按 Chromium 的规则算出对应的 `sec-ch-ua`，155 起还会给 `Accept` 补上 `image/jxl`，都不用自己填。它**不会**改 TLS；新版 Chrome 的 TLS 没变时，只写 `emulation: { chromeVersion: 157 }` 就够。

### 可配置的字段

| `tls` 字段 | 说明 |
| --- | --- |
| `cipherList` | 加密套件，冒号分隔 |
| `preserveTls13CipherList` | 是否按写出的顺序发送 TLS 1.3 套件 |
| `curvesList` | 密钥交换组：`X25519MLKEM768`、`X25519Kyber768Draft00`、`X25519`、`P-256`、`P-384`、`P-521` |
| `sigalgsList` | 签名算法，冒号分隔 |
| `alpnProtocols` | `["h2", "http/1.1"]` |
| `minTlsVersion`、`maxTlsVersion` | `"1.2"` 或 `"1.3"` |
| `greaseEnabled`、`greaseSigalgsEnabled` | 是否插入 GREASE |
| `permuteExtensions`、`extensionPermutation` | 随机打乱扩展，或指定固定顺序 |
| `enableEchGrease` | 是否发送 ECH GREASE |
| `alpsUseNewCodepoint` | ALPS 是否用新编号 |
| `trustAnchors` | Trust Anchor ID 列表（已编码字节） |

| `http2` 字段 | 说明 |
| --- | --- |
| `headerTableSize`、`initialWindowSize`、`maxConcurrentStreams`、`maxFrameSize`、`maxHeaderListSize`、`enablePush` | SETTINGS 各项 |
| `initialConnectionWindowSize` | 连接级窗口 |
| `settingsOrder` | SETTINGS 顺序，1、2、3、4、5、6、8、9 各写一次 |
| `pseudoHeaderOrder` | `method`、`authority`、`scheme`、`path` 的顺序 |

写错字段名、取值不支持、文件不存在都会**直接报错**，不会悄悄退回默认指纹。

`file` 在每次创建会话、连接配置或单次 `fetch` 时读取；请求多时放在会话上，避免反复读文件。

**边界**：配置只能使用原生库已经支持的算法和扩展。如果将来的 Chrome 加入全新的算法或 TLS 扩展，仍需升级原生库。

## 会话与 Cookie

直接用 `fetch` 时，请求之间不保留 Cookie。需要保持登录状态时用会话：

```js
import { createSession } from "@huaibao/wreq";

const session = await createSession({ proxy: "http://user:pass@127.0.0.1:8080" });
session.setCookie("token", "abc", "https://example.com/");
await session.fetch("https://example.com/");
console.log(session.getCookies("https://example.com/"));
console.log(session.getAllCookies());
await session.clearCookies();
await session.close();
```

`withSession` 会在回调结束后自动关闭：

```js
import { withSession } from "@huaibao/wreq";

const html = await withSession(async (session) => {
  const response = await session.fetch("https://example.com/");
  return response.text();
});
```

## 代理与连接复用

代理支持 `http://`、`https://`、`socks4://`、`socks5://`、`socks5h://`（由代理解析域名）。

不需要 Cookie、只想复用连接时，建一个 `Transport` 给多次请求共用：

```js
import { createTransport, fetch } from "@huaibao/wreq";

const transport = await createTransport({
  browser: "chrome_154",
  proxy: "socks5h://127.0.0.1:1080",
  poolMaxIdlePerHost: 16,
  connectTimeout: 10_000,
});
await fetch("https://example.com/", { transport });
await transport.close();
```

指纹、代理、证书设置属于连接：传了 `transport` 后，单次请求里的这些选项不再生效。

## WebSocket

```js
import { websocket } from "@huaibao/wreq";

const socket = await websocket("wss://example.com/ws", {
  browser: "chrome_154",
  headers: { Origin: "https://example.com" },
});
socket.onmessage = (event) => console.log(event.data);
socket.send("hello");
socket.close();
```

`session.websocket(url)` 会带上会话的 Cookie、代理与指纹。

## 常用选项

| 选项 | 默认 | 说明 |
| --- | --- | --- |
| `browser` | `"chrome"`（即 154） | 浏览器预设；`getProfiles()` 列出全部，含 Edge、Firefox、Safari、Opera、OkHttp |
| `os` | `"windows"` | `windows`、`macos`、`linux`、`android`、`ios` |
| `resourceType` | `"document"` | `document`、`fetch` 或 `xhr` |
| `emulation` | 无 | 见上文；也可用 `tlsOptions`、`http1Options`、`http2Options`、`headers`、`origHeaders` 做底层覆盖 |
| `timeout` | `30000` | 毫秒 |
| `redirect` | `"follow"` | `follow`、`manual`、`error` |
| `signal` | 无 | `AbortSignal`，用于取消 |
| `resolve` | 无 | 指定域名对应的 IP：`{ "example.com": "1.2.3.4" }` |
| `trustStore` | `"combined"` | `combined`、`mozilla`、`defaultPaths` |
| `insecure` | `false` | 跳过证书校验，只应在调试时使用 |
| `compress` | `true` | 是否自动解压响应 |
| `disableDefaultHeaders` | `false` | 只发送自己写的请求头，顺序也由自己决定 |
| `captureDiagnostics` | `false` | 在 `response.diagnostics` 给出耗时与连接地址 |

响应对象与标准 `Response` 一致（`text()`、`json()`、`arrayBuffer()`、`body` 流等），另有 `readable()`（Node 流）、`textStream()`、`cookies`、`contentLength`。

完整类型说明见包内 `dist/wreq.d.ts`。

## 性能

与官方 `wreq-js 3.3.0` 在同一台 4 核 arm64 机器、同一个本地 HTTPS 服务器上交替跑四轮取中位数：

| 场景 | 本库耗时 / CPU | wreq-js 耗时 / CPU | 耗时对比 |
| --- | --- | --- | --- |
| 100 个账号各建会话发 5 个请求，10 并发 | 585 / 297 毫秒 | 726 / 770 毫秒 | 快 24% |
| 新会话同时下载 200 张 100KB 图片 | 74 / 72 毫秒 | 163 / 176 毫秒 | 快 1.2 倍 |
| 一个会话 50 并发共 5000 个接口请求 | 527 / 845 毫秒 | 653 / 877 毫秒 | 快 24% |
| 下载 20 个 10MB 文件，2 并发 | 389 / 376 毫秒 | 441 / 424 毫秒 | 快 14% |
| 一个会话串行 1000 个接口请求 | 541 / 410 毫秒 | 567 / 414 毫秒 | 基本持平 |
| 不建会话直接 `fetch` 200 次，10 并发 | 495 / 297 毫秒 | 488 / 288 毫秒 | 持平 |

真实网络里耗时主要花在往返延迟上，差距会比本地小。提速来自三处：根证书只解析一次、冷启动只建一条连接、换用更快的内存分配器。

根证书只解析一次意味着：自定义根证书的 `SSL_CERT_FILE` 要在启动 Node 之前设置，运行中修改不会生效。

多次请求同一站点时请用会话或 `Transport`：直接 `fetch` 每次都要重新握手。

### 连接复用

- HTTP/2 站点全程共用一条连接。冷启动时同时发 200 个请求也只建一条（`wreq-js` 会建 200 条）；这一条只针对 Chrome、Edge、Opera 预设。
- HTTP/1.1 站点按并发数建连并复用，空闲 90 秒后关闭；上限用 `createTransport` 的 `poolMaxIdlePerHost`、`poolMaxSize`、`poolIdleTimeout` 调整。
- 服务器断开后，下一个请求自动重新建连，并尽量恢复 TLS 会话。

## 已知限制

- `text()` 按标准固定用 UTF-8 解码。GBK 等网页用 `new TextDecoder("gbk").decode(await response.arrayBuffer())`。
- 指纹只覆盖 TLS、HTTP/2 与请求头。TCP 层特征（TTL、窗口大小等）来自运行程序的系统：在 Linux 上模拟 Windows 的 Chrome 时，TCP 层仍是 Linux。
- Chrome 会对部分用户开启实验功能（例如 TLS 扩展 4832），这里按默认关闭处理。

- 不支持 HTTP/3。
- WebSocket 不支持压缩（permessage-deflate），因此握手比真 Chrome 少一个 `Sec-WebSocket-Extensions` 头；其余取值与顺序一致。
- 自定义头的排法取自 Chrome 154 并与 159 核对一致；更早的预设也用同一算法，未逐版核对。
- 重定向后不重新计算 `sec-fetch-site`；跨站跳转需要完全一致时，用 `redirect: "manual"` 自己逐跳请求。
- `http://` 目标走 HTTP 代理时发送 `Connection`，真 Chrome 发送 `Proxy-Connection`。

## 自行编译

推送 `bindings/wreq/` 下的改动会触发 GitHub Actions 的 `build-wreq.yml`，默认只编 Linux arm64。编三端：手动运行时选 `platforms=all`，或在提交说明里写 `[wreq all]`。产物 `wreq-npm-package` 即可安装的 `.tgz`。

## 许可

MIT。接口层源自 [wreq-js](https://github.com/sqdshguy/wreq-js)，网络层为 [wreq](https://github.com/0x676e67/wreq)。
