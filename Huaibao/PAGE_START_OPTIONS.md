# Page 启动代理与资源配置

Moli 通过 `moli serve` 提供 CDP。JavaScript 侧使用 `puppeteer-core` 或 Playwright
连接 CDP，然后在创建 Page 前配置代理和资源规则。

日常调试先从 [开发版 EXE 打开本地网址](examples/README.md#开发版-exe-配置) 开始。下文保留协议封装流程，宿主侧完整 PageOptions 以 [Moli 配置手册](MOLI_CONFIGURATION.md#pageoptions-参数) 为准。

当前 CDP 没有一个名为 `page.startOptions` 的单一原生命令。下面的
`createConfiguredPage` 是 JavaScript 侧的组合封装：它把 BrowserContext 代理、
`Fetch.enable` 请求暂停、URL 规则和本地响应组合成一次 Page 启动流程。Moli 内部
的 `PageResourceOptions` 仍是 Rust 运行时对象，不会自动变成 CDP JSON 字段。

目录自动缓存由 Rust 运行时实现。Rust `Session::open_with_options` 和 Node `browser.newPage(options)` 都可传对应配置。仓库当前的封装也可通过 `Network.setPageResourceOptions` 提交 `resources.cacheDir` 和 `resources.reuseUrls`。下文保留的手写简版 `Fetch` 封装只演示请求接管。

## 启动 Moli 并连接 CDP

先启动服务：

```bat
moli serve
```

Node.js 连接示例：

```js
import puppeteer from "puppeteer-core";

const browser = await puppeteer.connect({
  browserURL: "http://127.0.0.1:9222",
});
```

也可以使用 Playwright：

```js
import { chromium } from "playwright";

const browser = await chromium.connectOverCDP("http://127.0.0.1:9222");
```

仓库现有 CDP smoke 使用 `puppeteer-core`，下面的完整配置辅助函数也以
`puppeteer-core` 为准。

## 配置对象

JavaScript 侧建议统一使用下面这个对象：

```js
const options = {
  // undefined：使用默认 BrowserContext 的代理。
  // "": 显式直连。
  // 也可以传 http://、https:// 或 socks5:// 代理。
  proxy: "http://127.0.0.1:7897",

  resources: {
    // 非空时，只允许这些 URL 模式的子资源继续请求。
    allowUrls: [
      "https://cdn.example.com/app/*.js",
      "https://config.example.com/*.json",
    ],

    // 显式屏蔽 URL。它与 allowUrls 独立，且优先级更高。
    blockUrls: [
      "https://cdn.example.com/app/ads.js",
    ],

    // 显式屏蔽资源类型。
    blockTypes: ["Stylesheet", "Image", "Font"],

    // 命中后直接返回本地内容，不进入 wreq。
    local: [
      {
        url: "https://cdn.example.com/app/main.js",
        file: "D:\\moli\\assets\\main.js",
        contentType: "application/javascript",
      },
    ],

  },
};
```

支持的 `blockTypes` 使用 CDP 的资源类型名称：

```text
Script, Stylesheet, Image, Font, Media, XHR, Fetch,
EventSource, TextTrack, Manifest, WebSocket
```

当前 WebSocket 仍属于延期迁移范围；HTTP 资源控制不要依赖 WebSocket 类型来替代
WebSocket 专用逻辑。

## 目录级自动资源缓存

如果没有提前下载 `main.js`，不需要传单文件路径。由 Rust Page 选项传目录和复用
URL，未命中时正常向 wreq 请求，完整成功后自动保存。

### 当前可用的 Rust 入口

下面代码放在已有异步宿主中，`session` 是 `Browser::session()` 返回的 Session：

```rust
use moli_core::runtime::PageResourceOptions;

let resources = PageResourceOptions::new()
    .resource_cache_dir(r"D:\moli\resource-cache")
    .reuse_url("https://cdn.example.com/app/main.js")
    .reuse_url("https://cdn.example.com/app/runtime-*.js")
    .allow_url("https://cdn.example.com/app/*.js")
    .block_url("https://cdn.example.com/app/ads.js");

let page = session.open_with_options(
    "https://example.com/",
    Some("http://127.0.0.1:7897".to_owned()),
    resources,
).await?;
```

要只传目录，可把要复用的 URL 填进下面 JSON 的 `urls`，然后仅使用
`PageResourceOptions::new().resource_cache_dir(path)`。目录为空且没有传 `reuse_url`
时不会自动缓存全部请求，避免把私有接口和无限流误存成静态文件。

`reuse_url` 与 `allow_url` 独立：前者选择需要保存的资源，后者限制网络可请求的
子资源。没有设置白名单时，未选中的资源仍正常请求。

### JavaScript 目录缓存配置

把 `options` 传给 `await browser.newPage(options)`，或使用 [当前仓库封装](examples/page-options/create-page.cjs)。创建时解析路径和规则。完整启动、可用目录、确认方法及示例见 [Moli 资源配置](MOLI_CONFIGURATION.md#resources-逐项配置与示例)。

```js
const options = {
  proxy: "http://127.0.0.1:7897",
  resources: {
    cacheDir: "D:\\moli\\resource-cache",
    reuseUrls: ["https://cdn.example.com/app/main.js"],
    allowUrls: ["https://cdn.example.com/app/*.js"],
    blockUrls: ["https://cdn.example.com/app/ads.js"],
  },
};
```

`cacheDir` 是相对 `baseDir` 或绝对路径，`reuseUrls` 决定哪些响应可尝试写入缓存。复制示例时按本机情况修改代理、目录和 URL 规则。

工作流程：

```text
Page 初始化 [前置：宿主已传目录；blocking 线程加载 JSON 索引]
  -> 选中 URL 请求 [前置：初始化成功]
    -> 显式 URL block 命中：拒绝
    -> 显式 local 命中：使用指定本地内容
    -> 实际命中且未过期：返回缓存，不进入 wreq
    -> 缺失/损坏/过期：重新检查 type/allow/offline
      -> 不通过：拒绝
      -> 通过：wreq 请求，绕过普通 HTTP 缓存
        -> 完整 200、未取消且无重定向：存内存、body 文件、JSON
        -> 失败/截断/取消：不存缓存
同目录首次读盘/写盘串行；独立 URL 的网络请求可并行。
网络失败可重试；持久化失败保留成功响应和内存副本并记录 warning。
```

这里不会每次请求扫描缓存目录。URL 查找是内存索引查找；进程第一次命中一个已有
`.bin` 文件时只读盘一次，随后该响应体也会保留在内存中。这样可以避免重复磁盘
读取，同时不会在 Page 启动时把整个缓存目录的大文件全部加载进内存。达到内存
预算后会淘汰旧 body，被淘汰条目下一次使用时可能再读盘；这不是每次查询目录。

首次使用目录时会自动创建：

```text
D:\moli\resource-cache\
  resource-cache.json
  entries\<sha256(body)>.bin
```

默认 TTL 为 10 分钟，单体最大 20 MiB，驻留 body 总预算 128 MiB。不限于 JS/CSS，
但只保存选中 URL 的 HTTP(S) GET 子资源、无重定向的完整 200 响应。

### 配置缓存有效期

`resource-cache.json` 会在首次启动时自动生成。可以直接修改 TTL：

```json
{
  "version": 1,
  "ttlMs": 600000,
  "maxBodyBytes": 20971520,
  "maxMemoryBytes": 134217728,
  "urls": ["https://cdn.example.com/app/main.js"],
  "entries": {}
}
```

- `ttlMs`：缓存有效期，`600000` 即 10 分钟。
- `maxBodyBytes`：单个响应允许写入缓存的最大字节数。
- `maxMemoryBytes`：驻留 body 的总预算，必须不小于 `maxBodyBytes`，不是进程内存上限。
- `urls`：目录内的复用 URL 模式，与 Page 的 `reuse_url` 合并；空列表不代表全部请求。
- `entries`：程序维护的完整 URL 索引，含 `file/status/headers/bodyBytes/expiresAt`。
  不要把示例中的空对象覆盖已有索引，否则已有文件不会再被查到。

例如将 `ttlMs` 改为 `3600000` 表示以后新保存的条目缓存 1 小时，`0` 表示不再
保存新响应；已有条目仍按自己的 `expiresAt` 过期。同进程同目录共享一个索引和
写入锁，修改 JSON 后需关闭所有使用该目录的 Page/缓存实例再重建，或重启进程。
只在另一活跃 Page 旁新建 Page 不会重读配置。运行中手改 JSON 可能被写回覆盖。

### 自动缓存与其他规则的关系

```text
blockUrls 命中
  -> 直接拒绝，即使缓存目录中已有旧文件
否则 local 命中
  -> 使用显式本地响应
否则实际缓存命中且未过期
  -> 直接复用缓存，不进入 wreq
否则 blockTypes / allowUrls 判断
  -> 通过后由 wreq 请求，并在响应阶段写入缓存
```

因此，缓存目录是“自动学习和复用”机制，不会解除显式 `blockUrls`。资源过期后，
下一次请求会重新走资源策略，通过后才走 wreq，成功后更新对应 URL 的缓存条目。
当缓存已经过期而类型被屏蔽或 URL 不在白名单内时，不会擅自下载刷新。

### 使用边界

- 此缓存按完整 URL（含查询串）复用，用于明确选择的公共静态文件，不是完整的
  HTTP Vary/Cookie 缓存。不要用宽泛的 `*` 缓存登录接口或用户私有响应。
- POST、带 body 的 GET、Range、Authorization/请求认证、no-store 请求与主文档
  导航不走此自动缓存。响应头的 HTTP 新鲜度不会代替手动 TTL。
- 不回放旧 Set-Cookie；已解压 body 去掉 Content-Encoding/Transfer-Encoding，
  Content-Length 按保存的字节重新生成。
- 多 Page 同目录代表主动共享资源；代理、账号或内容版本需要隔离时传不同目录。
  未命中的网络请求仍使用当前 Page 的代理，不修改其他 Page。
- 目录是宿主可信路径，只保证同一进程的并发写入协调，不支持多进程同时维护它。
- 旧内容文件暂不自动 GC，更新较多时磁盘可持续增长；关闭缓存后可清空整个目录。

## 代理的实际粒度

CDP 的代理参数属于 `Target.createBrowserContext`，不是 `Page.navigate` 的参数。
因此要实现：

```text
Page A -> proxy-a
Page B -> proxy-b
```

应创建两个 BrowserContext，每个 Context 只创建一个或一组使用同一代理的 Page：

```js
const contextA = await browser.createBrowserContext({
  proxyServer: "http://proxy-a.example:8080",
});
const pageA = await contextA.newPage();

const contextB = await browser.createBrowserContext({
  proxyServer: "socks5://proxy-b.example:1080",
});
const pageB = await contextB.newPage();

await pageA.goto("https://example.com/");
await pageB.goto("https://example.org/");
```

代理取值约定：

- `proxy === undefined`：使用默认 BrowserContext/服务配置。
- `proxy === ""`：显式直连。
- `proxy` 为 `http://...`、`https://...` 或 `socks5://...`：当前 Context 的代理。

不要在同一个 Context 中创建两个需要不同代理的 Page；代理是 Context 级别。

## 完整辅助函数

下面的函数把代理和资源策略作为一次 Page 启动配置传入。它使用 CDP
`Fetch.enable`，因此 allow、block、本地替换和资源类型屏蔽可以在同一个地方控制。

```js
import fs from "node:fs/promises";
import puppeteer from "puppeteer-core";

function wildcardToRegExp(pattern) {
  const escaped = pattern.replace(/[.+^${}()|[\]\\]/g, "\\$&");
  return new RegExp(`^${escaped.replaceAll("*", ".*").replaceAll("?", ".")}$`);
}

function matchesAny(url, patterns) {
  return patterns.some(pattern => wildcardToRegExp(pattern).test(url));
}

function isSubresource(resourceType) {
  return resourceType !== "Document";
}

async function createConfiguredPage(browser, options = {}) {
  const { proxy, resources = {} } = options;
  const context = proxy === undefined
    ? browser.defaultBrowserContext()
    : await browser.createBrowserContext({ proxyServer: proxy });
  const page = await context.newPage();
  const cdp = await page.target().createCDPSession();

  const allowUrls = resources.allowUrls ?? [];
  const blockUrls = resources.blockUrls ?? [];
  const blockTypes = new Set(resources.blockTypes ?? []);
  const local = await Promise.all((resources.local ?? []).map(async entry => ({
    ...entry,
    body: entry.body ?? await fs.readFile(entry.file),
  })));

  await cdp.send("Fetch.enable", {
    patterns: [{ urlPattern: "*", requestStage: "Request" }],
  });

  cdp.on("Fetch.requestPaused", async event => {
    try {
      const url = event.request.url;
      const resourceType = event.resourceType;
      const localEntry = local.find(entry => matchesAny(url, [entry.url]));

      // 固定优先级：显式 block URL > local > block type > allow > network。
      if (matchesAny(url, blockUrls)) {
        await cdp.send("Fetch.failRequest", {
          requestId: event.requestId,
          errorReason: "BlockedByClient",
        });
        return;
      }

      if (localEntry) {
        await cdp.send("Fetch.fulfillRequest", {
          requestId: event.requestId,
          responseCode: 200,
          responseHeaders: [
            {
              name: "Content-Type",
              value: localEntry.contentType ?? "application/octet-stream",
            },
            {
              name: "Content-Length",
              value: String(localEntry.body.length),
            },
          ],
          body: Buffer.from(localEntry.body).toString("base64"),
        });
        return;
      }

      if (blockTypes.has(resourceType)) {
        await cdp.send("Fetch.failRequest", {
          requestId: event.requestId,
          errorReason: "BlockedByClient",
        });
        return;
      }

      if (allowUrls.length > 0 && isSubresource(resourceType) &&
          !matchesAny(url, allowUrls)) {
        await cdp.send("Fetch.failRequest", {
          requestId: event.requestId,
          errorReason: "BlockedByClient",
        });
        return;
      }

      await cdp.send("Fetch.continueRequest", {
        requestId: event.requestId,
      });
    } catch (error) {
      // Page 关闭或 CDP session 断开时，请求可能已经自动终止。
      console.error("request policy failed:", error);
    }
  });

  return { context, page, cdp };
}

const browser = await puppeteer.connect({
  browserURL: "http://127.0.0.1:9222",
});

const { context, page } = await createConfiguredPage(browser, {
  proxy: "http://127.0.0.1:7897",
  resources: {
    allowUrls: ["https://cdn.example.com/app/*.js"],
    blockUrls: ["https://cdn.example.com/app/ads.js"],
    blockTypes: ["Stylesheet", "Image"],
    local: [{
      url: "https://cdn.example.com/app/main.js",
      file: "D:\\moli\\assets\\main.js",
      contentType: "application/javascript",
    }],
  },
});

await page.goto("https://example.com/", { waitUntil: "domcontentloaded" });
console.log(await page.title());

await context.close();
await browser.disconnect();
```

## 只允许指定脚本

页面包含大量脚本时，不需要逐条写屏蔽规则，只填写允许的 URL：

```js
const { page, context } = await createConfiguredPage(browser, {
  proxy: "http://127.0.0.1:7897",
  resources: {
    allowUrls: [
      "https://static.example.com/js/runtime.js",
      "https://static.example.com/js/app-*.js",
    ],
  },
});

await page.goto("https://example.com/");
```

主文档 `Document` 不受这个子资源白名单限制；不匹配的脚本、CSS、图片等子资源
会在真正发包前失败，不会进入 wreq。

## 白名单与显式屏蔽不冲突

```js
const { page, context } = await createConfiguredPage(browser, {
  resources: {
    allowUrls: ["https://cdn.example.com/*.js"],
    blockUrls: ["https://cdn.example.com/ads.js"],
  },
});
```

`ads.js` 同时匹配 allow 和 block，最终仍然被屏蔽。白名单不会解除显式屏蔽。

## 本地文件复用

```js
const { page, context } = await createConfiguredPage(browser, {
  resources: {
    local: [
      {
        url: "https://cdn.example.com/app.js",
        file: "D:\\moli\\assets\\app.js",
        contentType: "application/javascript",
      },
    ],
  },
});
```

本地资源在 Page 启动时读入内存；命中后返回 `200`，不发起 wreq 请求。显式
`blockUrls` 仍然优先于本地覆盖。

## 直接使用 CDP Session

如果不使用 Puppeteer 的封装，可以直接调用 CDP：

```js
const browserCdp = await browser.target().createCDPSession();

const { browserContextId } = await browserCdp.send("Target.createBrowserContext", {
  proxyServer: "http://127.0.0.1:7897",
});

const { targetId } = await browserCdp.send("Target.createTarget", {
  url: "about:blank",
  browserContextId,
});

const target = await browser.waitForTarget(
  candidate => candidate._targetId === targetId,
);
const page = await target.page();
const pageCdp = await page.target().createCDPSession();

await pageCdp.send("Network.setBlockedURLs", {
  urls: ["https://cdn.example.com/ads.js"],
});
await page.goto("https://example.com/");
```

上面的 `Network.setBlockedURLs` 适合纯 URL 屏蔽。需要同时保证“显式 block
优先于 local”，或需要按资源类型和 URL 白名单控制时，应使用前面的
`Fetch.requestPaused` 辅助函数统一判断。

## 规则优先级

```text
当前请求 URL 命中 blockUrls
    -> Fetch.failRequest，拒绝
否则命中 local
    -> Fetch.fulfillRequest，返回本地内容，不进入 wreq
否则命中 blockTypes
    -> Fetch.failRequest，拒绝
否则 allowUrls 非空且当前请求为子资源但 URL 不匹配
    -> Fetch.failRequest，拒绝
否则
    -> Fetch.continueRequest，最终由 wreq 发包
```

这四组配置是独立的：

- 白名单只收窄默认允许的子资源，不会解除 `blockUrls`。
- `blockUrls` 是显式拒绝，优先级高于本地替换。
- 本地替换只绕过白名单和资源类型默认屏蔽。
- 主文档导航不受子资源白名单限制。

## 注意事项

- CDP 代理是 BrowserContext 级别；要让两个 Page 使用不同代理，创建两个
  BrowserContext。
- 不要同时对同一个 Page 使用多个 `Fetch.enable`/`page.route` 策略层，否则不同
  客户端可能争抢 `Fetch.requestPaused`。
- `Fetch.fulfillRequest` 的本地 body 需要 Base64 编码。
- 本地文件修改后需要重新创建配置并重新打开 Page。
- 自动目录复用由 Rust 内核实现；此 CDP 辅助函数不接受目录缓存选项。
- 当前 WebSocket 仍是延期迁移项；本文只配置 HTTP 资源请求。
- `Network.setBlockedURLs` 与 Fetch 自定义策略不要混用同一条需要本地替换的 URL，
  否则 Network 层可能先于 Fetch 拦截拒绝请求。
