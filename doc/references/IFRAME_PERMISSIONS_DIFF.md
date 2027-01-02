# iframe 限制与权限：Moli 与 Chrome 的差异（S399，2027-01-02）

第一至七节是**修复前**的调查结果；现状以“修复结果”为准。

## 修复结果

| 内容 | 结果 |
| --- | --- |
| A1～A8 | 全部与 Chrome 一致 |
| 沙箱：表单、弹窗、跳转（515 组动作） | 一致；跳转报错与返回值也一致 |
| 权限策略与 `permissions.query` | 默认范围、`allow` 写法、响应头、逐层继承都参与计算 |
| CSP（响应头、`<meta>`、`csp` 属性、继承、违规事件） | 六种载体都生效；被 `frame-src` 拦下时显示错误页；含控制字符的指令整条忽略 |
| `X-Frame-Options`、`frame-ancestors` | 生效 |
| `Referer`、`document.referrer`、`referrerpolicy` | 498 项里只剩 13 项不同，全是 `import()` |
| `srcdoc` | 没写 doctype 也是标准模式；策略从发起方继承 |
| cookie | 沙箱、`data:` 按跨站；`blob:` 按内嵌来源 |
| `document.domain`、`originAgentCluster` | 一致，只差 `createHTMLDocument('').domain` |
| 跨源 `contentDocument`、`iframe instanceof Node` | 一致（修复前能读到跨源页面内容） |
| Trusted Types | 按节点所在文档检查，借用父页方法不能绕过 |
| Trusted Types 与 `eval`、定时器 | 被拦时的文字取第一条限制它的策略；`default` 策略自己抛错时统一为 `EvalError`；缺回调时补全文字；`setTimeout('')` 返回 0 |
| `contentWindow.chrome.app` | 新文档提交时才出现；204、`mailto:` 等没有新文档时一直没有；`javascript:` 的一直没有 |

| WPT（只计 Chrome 159 通过的子项） | 修复前 | 修复后 |
| --- | ---: | ---: |
| 沙箱、权限、CSP 沙箱与继承、Trusted Types 等 532 个用例 | 全过 365，子项 4002/4704 | 全过 426，子项 4340/4704 |
| `srcdoc`、CSP、来源策略、跨源窗口等 850 个用例 | 全过 485，子项 1745/3059，4 个卡死 | 全过 591，子项 2332/3059 |
| `document.domain` 与源隔离 77 个用例 | 全过 23，子项 196/318 | 全过 56，子项 266/318 |

三组都没有退步、崩溃或卡死。没过的主要是弹窗、Service Worker、源隔离集群、`Origin` 接口、CSP 哈希新写法和 Trusted Types 细节。

### 没有改的差异

| 差异 | 原因 |
| --- | --- |
| 没写 `SameSite` 的 cookie：Chrome 当作 `Lax`，跨站子请求不带；Moli 照带 | 影响全部跨站请求，**待用户决定** |
| 子框架里**动态插入**的 `<script type="module">` 不执行；空白框架里的 `import()` | 用户明确先不做；静态模块与普通框架里的 `import()` 正常 |
| 跨站子框架未经点击跳走顶层页，Chrome 会拦 | 见 `PLAN/DEBT.md` |
| `<object>`/`<embed>`：请求头 `Sec-Fetch-Dest`、被拦时的 `error` 事件、PDF 不发请求 | 少见 |
| `credentialless` 仍发 cookie；`crossOriginIsolated` 的父子关系 | 少见 |
| `data:` 页面没写编码时 Chrome 按 `windows-1252` 解码，Moli 按 UTF-8 | 少见 |
| 响应头里带控制字符时 Moli 整页载入失败 | 网络层拒收，正常网站不会发 |
| 只写 `'trusted-types-eval'`、没写 `'unsafe-eval'` 时，Chrome 159 拦普通字符串 `eval`，Moli 放行 | Chromium 156 源码就是放行，157 以后才收紧；升级默认身份时再改 |
| 父页要求 Trusted Types 而子页没要求时，Chrome 仍会调用子页的默认策略 | 不影响是否拦截 |
| 弹窗是简化窗口；没有点击时弹窗、自动播放、`AudioContext` 放行 | 不属于 iframe |
| 沙箱里 `<a download>` 未拦；`about:xyz`、`ABOUT:BLANK`、`about:blank?参数`；`loading="lazy"` 的框架 Moli 立即载入；历史后退时的策略；违规事件的个别时机 | 少见 |
| USB、麦克风、摄像头、支付等功能本身；159 新增的 5 个功能名 | Moli 没有这些功能，或 156 还没有 |

**没测**：Windows 版、需要真实点击才放行的开关、沙箱加 `blob:`（Chrome 没有回应）。

回归脚本在 [`doc/evidence/s399/iframe/`](../evidence/s399/iframe/) 与 [`full/`](../evidence/s399/full/)，用法 `node X.cjs moli <SDK 目录>`，与 `chrome159/` 里的样本比对，不需要重新下载 Chrome。

对照 Google Chrome 159.0.8154.112（Linux，有界面）与 Moli（`dc583cbea0`，arm64）。第一轮只手挑了约 195 项，第二轮改为自动枚举：

| 部分 | 内容 | 规模 |
| --- | --- | --- |
| 设置后有什么变化 | 13 种来源、沙箱每个开关、`allow` 各种写法、响应头、其他属性、多层嵌套、主页策略继承 | 137 种设置，每种约 1850 项（窗口、文档、`navigator` 下全部属性、方法、构造函数，80 个功能名，47 个许可名） |
| 真实动作 | 表单、弹窗、下载、跳转、对话框等 57 种动作 × 12 种沙箱组合，以服务器是否收到请求为准 | 515 组 |
| `src` 写法 | 空、特殊协议、错误地址、各种状态码与类型、禁止嵌入的响应头、跳转 | 60 种 |
| 载入后改属性 | 改 `allow`、`sandbox`、`srcdoc`、`name` 后，重载前后各看一次；移除后的状态；属性反射 | 92 项 |

以“普通同源 iframe”为基准，只看因设置而改变的结果，所以两边本来就有的版本差异不会混进来。脚本与 Chrome 样本在 [`doc/evidence/s399/full/`](../evidence/s399/full/)，修复后不必再装 Chrome 就能重比。

## 一、严重问题

| 编号 | 现象 | 说明 |
| --- | --- | --- |
| A1 | **进程崩溃** | 开启 Trusted Types，页面写过 `document.domain`，再跨框架写 `innerHTML`。调用栈为空时仍取第 0 帧：`context_host/security_policy.rs` 的 `dispatch_trusted_types_csp_violation_events_with_location_best_effort`、`content_security_policy.rs` 的 `current_script_violation_location` |
| A2 | **异步回调归错框架** | 子框架 `fetch` 完成后父页再 `await`，父页被当成子框架。后果：Trusted Types 限制失效、`new Worker` 报错。`frameElement` 在多个框架同时跑异步代码时偶发为 `null`，推测同源 |
| A3 | **沙箱拦不住跳转和弹窗** | 见第二节 |
| A4 | **`<html>`/`<body>` 不属于自己的窗口** | 子框架里只要还有 iframe，`contentDocument.body instanceof contentWindow.Element` 就是 `false`。一行代码就能测出来，用例 `realm.cjs` |
| A5 | **iframe 里点 `<a href="#x">` 会整页重新请求** | Chrome 只改锚点。在载入期间点击会死循环：6 秒约 400 次请求，`goto` 永远不完成 |
| A6 | **`X-Frame-Options` 完全不起作用** | `DENY`、跨源 `SAMEORIGIN` 的页面照样载入并执行脚本；CSP `frame-ancestors` 正常 |
| A7 | 载入期间跳 `mailto:` 等外部协议，`goto` 不返回、页面关不掉 | 同步 `location.href='mailto:…'` 即可复现 |
| A8 | iframe 当前是跨源页面时，设 `srcdoc` 抛 `SecurityError` | Chrome 正常换成新内容 |

A1、A2、A4、A5 在 `sdk-0.1.3` 上也确认存在；其余未在旧版上单独确认。

## 二、沙箱

只要缺对应开关，Chrome 就拦下；Moli 全部放行：

| 动作 | 需要的开关 | Chrome | Moli |
| --- | --- | --- | --- |
| `top.location.href`、`assign`、`replace`、`hash` | `allow-top-navigation` | 抛 `SecurityError` | 跳走顶层页 |
| `target="_top"`/`"_parent"` 的链接、表单、`window.open` | 同上 | 无反应或返回 `null` | 跳走顶层页 |
| `window.open`、`target="_blank"` 链接与表单 | `allow-popups` | 返回 `null`，不发请求 | 打开并发请求 |
| 表单 `submit()`、`requestSubmit()`、`<form method=dialog>` | `allow-forms` | 不提交，不触发 `submit` 事件 | 正常提交 |
| 跳转兄弟框架（没有沙箱的跨源框架也一样） | 不允许 | 抛 `SecurityError` | 跳转成功 |
| `javascript:` 链接与 `location`（来源为 `null` 时） | — | 不执行 | 执行 |
| 嵌套的子框架、沙箱弹窗 | 继承外层 | 弹窗被拦 | 弹窗可开 |

接口层面（缺 `allow-same-origin` 或对应开关时）：

- 应抛错而 Moli 放行：`PresentationRequest`、`requestStorageAccess()`；`hasStorageAccess()`、`hasUnpartitionedCookieAccess()` 应为 `false`。
- 报错类型或文字不同：指针锁、方向锁、`document.domain`、文件选择器、`getUserMedia`、`SharedWorker`、`localStorage`、`sessionStorage`、`caches`（少了 `Failed to read the '…' property from 'Window':` 前缀）。
- 跨源访问抛错同样少了 `Failed to read a named property '…' from 'Window':` 前缀。
- 沙箱框架刚插入、还是空白页时，外层就应按跨源处理；Moli 当成同源，能列出全部属性。
- 带凭据的请求：来源为 `null` 的框架不应发送 cookie，Moli 会发。

正确的部分：对话框、`document.write`、下载拦截、`sandbox.supports()`、载入后改 `sandbox` 要重载才生效、来源变为 `null`、`document.cookie` 读写。

## 三、权限策略（`allow` 与响应头）

`allowsFeature` 共比对 9790 次，一致 5836 次。Moli 返回写死的列表，实际只有 `gamepad`、`fullscreen`、`tools` 三项参与计算，其余设置都不起作用。

**Chrome 的规则（由样本归纳，可直接作为实现依据）**

1. 每个功能有默认范围。默认 `*`（跨源也允许）只有这些：`aria-notify`、`ch-save-data`、`ch-ua`、`ch-ua-mobile`、`ch-ua-platform`、`ch-ua-high-entropy-values`、`deferred-fetch-minimal`、`gamepad`、`picture-in-picture`、`private-state-token-issuance`、`private-state-token-redemption`、`storage-access`、`sync-xhr`，以及 159 新增的 `focus-without-user-activation`、`media-playback-while-not-visible`。其余默认只给自己。
2. 父页没有的权限，子框架无论怎么写都没有；多层时逐层都要放开。
3. `allow="名字"` 等于只给 `src` 的来源。跳转到别的来源后就不再有。
4. `'none'` 与别的值同时出现时，`'none'` 被忽略；同一功能写两次以第一次为准；不带引号的 `none`、`camera: *`、`camera=(self)`、逗号分隔、大写的功能名都无效，该功能不授权。
5. `allowfullscreen`、`allowpaymentrequest` 等于补一条 `*`，已有 `allow` 中同名条目时以 `allow` 为准。
6. `srcdoc`、`about:blank`、`blob:` 按父页来源计算；`data:` 与沙箱按不透明来源计算。
7. `Permissions-Policy` 响应头：语法有错时整条作废；同名取最后一条；`(none)`、字符串值、缺值等于全部禁止。与旧 `Feature-Policy` 同时出现时，同名以新头为准。
8. `iframe.featurePolicy` 在设置 `allow` 后立即反映新值，文档内的结果要重载后才变。

**不允许时，各接口的表现**

| 接口 | Chrome |
| --- | --- |
| `permissions.query` | `geolocation`、`camera`、`microphone`、`midi`、`clipboard-read`、`clipboard-write`、`display-capture`、`idle-detection`、`local-fonts`、`local-network`、`local-network-access`、`loopback-network`、`screen-wake-lock`、`window-management`、`captured-surface-control` 都是 `denied`；`notifications`、`push` 只看是否跨源 |
| `Notification.permission` | 跨源时 `denied`，与策略无关 |
| 全部传感器、`PaymentRequest` | 构造时抛 `SecurityError` |
| `usb`、`hid`、`serial` 的 `getDevices`/`getPorts`/`request…` | `SecurityError` |
| MIDI、加密媒体、XR、键盘布局、本地字体、闲置检测 | `SecurityError` |
| `wakeLock`、屏幕共享、计算压力、屏幕详情、通行密钥、`otp`、`digital`、`identity` | `NotAllowedError` |
| 定位 | 错误 1，`Geolocation has been disabled in this document by permissions policy.` |
| 全屏 | `TypeError: Disallowed by permissions policy`，`fullscreenEnabled` 为 `false` |
| 画中画 | `pictureInPictureEnabled` 为 `false` |
| 同步 XHR | `send()` 抛 `NetworkError` |
| 高精度 UA 信息 | 只剩 `brands`、`mobile`、`platform` |
| 翻译、摘要、语言模型、语言检测 | `availability()` 为 `unavailable` |

跨源框架还有两条与策略无关：文件选择器提示 `Cross origin sub frames aren't allowed to show a file picker.`；保存的密码只能在全部同源时读取。

## 四、地址、来源与请求头

| 项目 | Chrome | Moli |
| --- | --- | --- |
| `document.referrer`（跨源、`srcdoc`、`data:`） | 只有来源 | 完整地址 |
| `document.referrer`（空白框架、`no-referrer`） | 空 | 完整地址 |
| `referrerpolicy` 属性 | 影响 `Referer` 与 `document.referrer` | **不起作用** |
| `srcdoc`、`about:blank` 框架发出的请求 | `Referer` 为父页地址 | 不带 `Referer` |
| 沙箱框架发出的请求 | 不带 `Referer` | 带完整地址 |
| **`pushState`/`replaceState` 改址后的请求（顶层页也一样）** | `Referer` 是新地址 | 仍是旧地址 |
| `about:blank` 框架 `document.open()` 之后 | 地址变成调用方的地址 | 仍是 `about:blank` |
| `srcdoc`、空白、`data:` 里 `pushState` 当前地址 | 允许 | 抛错 |
| `srcdoc` 里 `replaceState('/路径')` | 抛错 | 成功并改了地址 |
| `srcdoc` 没写 doctype 时的 `compatMode` | `CSS1Compat` | `BackCompat` |
| `data:` 框架里的同源页 `isSecureContext` | `false` | `true` |
| `navigation.activation`（沙箱、`data:`） | `null` | 对象 |
| 沙箱框架的 `location.origin` | 地址的来源 | `null` |
| 导航计时 `nextHopProtocol`、`responseStatus` | `http/1.1`、`200` | 空、`0` |
| `credentialless` | 不发 cookie，cookie 为空 | 照常发送 |
| `csp` 属性 | 带 `Sec-Required-CSP` | 不带 |
| `<object>`、`<embed>` | `Sec-Fetch-Dest: object/embed` | `iframe` |
| 沙箱里再嵌同源页 | `Sec-Fetch-Site: cross-site`，不带 `Referer` | `same-origin`，带 `Referer` |
| 子页 `COOP+COEP`，父页没有 | `crossOriginIsolated` 为 `false` | `true` |
| 父子都有 `COOP+COEP` | 子页为 `true` | `false` |

## 五、`src` 的特殊写法

- `mailto:`、`ftp:`、`file:`、`chrome:`、`view-source:`、未知协议、无效 `blob:`：Chrome 保留可访问的空白页；Moli 的 `contentDocument` 变成 `null`，再访问就抛 `TypeError: no access`。`about:srcdoc`、`about:xyz`、`ABOUT:BLANK` 同样。
- 域名不存在、拒绝连接、被 `frame-ancestors` 拦下、跳转死循环：Chrome 触发 `load`；Moli 不触发任何事件，等 `onload` 的页面会一直等。
- `about:blank` 类地址：Chrome 插入时同步触发 `load`，Moli 稍后才触发。
- `<meta http-equiv="refresh">` 由脚本插入时 Moli 不跳转；`<a download>` 不发请求；`<object type="application/pdf">` 不发请求。

## 六、Trusted Types 与 CSP 继承

| 主页怎么开启 | `about:blank`、`srcdoc` | `blob:`、`data:` |
| --- | --- | --- |
| Trusted Types 响应头 | 一致 | **不继承** |
| Trusted Types `<meta>` | **不继承** | **不继承** |
| CSP 禁 `eval`（响应头或 `<meta>`） | 一致 | **不继承**（`eval`、`Function`、Worker 都放行） |

设置在 iframe 自己的响应头上时，`eval` 的拦截与 Chrome 一致。

### `srcdoc` 里的内容安全策略

18 种写法逐页对照（`csp.cjs`），没有策略的对照页两边完全一致；有策略时 310 项里 88 项不同。

| 写法 | Chrome | Moli |
| --- | --- | --- |
| `srcdoc` 里 `<meta>` 写 `default-src 'none'` | 不发任何资源请求 | 脚本不执行，但脚本、样式、图片、媒体请求照发，`sendBeacon` 也发 |
| `default-src 'self'` | 允许父页来源 | 把父页来源也拦了：`fetch`、`XMLHttpRequest`、子框架失败 |
| 没有允许内联样式 | `<style>` 与 `style` 属性不生效 | 照样生效 |
| `<meta>` 写在 `<body>` 里 | 忽略 | 当成有效策略，页面脚本全部不执行 |
| `csp` 属性加 `srcdoc` | 生效 | **完全不生效** |
| 父页用 `<meta>` 设策略 | `srcdoc` 继承 | **不继承** |
| 父页用响应头设策略 | 继承 | 脚本继承，内联样式没拦，子框架与表单被误拦 |
| `securitypolicyviolation` 事件 | 每次拦截都触发 | `srcdoc` 里从不触发 |

读取 `srcdoc`（`iframe.srcdoc`、`getAttribute`、`outerHTML` 里查 `default-src`）与 Chrome 一致。Chrome 样本里单独出现的 `es` 是上一页 `EventSource` 重连，不算差异。

### 交叉表：在哪里设置 × 设置了什么

`cross.cjs`（策略，90 格，一致 34 格）与 `cross2.cjs`（沙箱、允许名单、来源策略，70 格）。不设策略的对照格两边全部一致。

| 载体 | 自己写 `<meta>` | 父页响应头 | 父页 `<meta>` | `csp` 属性 | Trusted Types 继承 |
| --- | --- | --- | --- | --- | --- |
| `srcdoc` | 不对 | 样式、图片不对 | **不继承** | **不生效** | 响应头对，`<meta>` 不继承 |
| `about:blank` 写入 | 不对 | 样式、图片不对 | **不继承** | 一致 | 响应头对，`<meta>` 不继承 |
| `blob:` | 不对 | 样式、图片不对 | 样式、图片不对 | **不生效** | **都不继承** |
| `data:` | 不对 | 样式、图片不对 | 样式、图片不对 | **不生效** | **都不继承** |
| `javascript:` | 不对 | 样式、图片不对 | **没拦住执行** | 一致 | 响应头对，`<meta>` 没拦住 |
| 同源、跨源网址 | 不对 | 不适用 | 不适用 | **子页没同意也照样加载** | 不适用 |

**线索**：同一个页面单独打开时，样式、图片拦截和 `securitypolicyviolation` 都正确，放进 iframe 就全部失效。说明这些检查只接到主页面，没接到子框架，先查共同入口。

其他列：

- 允许名单：七种载体都不对，跨源与沙箱下始终是 75 项。
- 沙箱：表单、弹窗、`top.location.hash` 在各载体下都放行；沙箱加 `blob:` 在 Chrome 里没有回应，两次采集都如此，按“打不开”处理前需再确认。
- 来源策略：`javascript:` 框架的 `document.referrer` 应为空；同源框架没有理会 `no-referrer`、`origin`；`srcdoc`、`about:blank` 发出的请求应带父页地址。

### 补跑的 WPT（此前漏掉的 850 个用例）

用例全过 485/850，子项 1745/3059。另有 4 个让进程卡死：`document_domain_setter.html`、`document-base-url-changes-about-srcdoc-2.https.html`、`document-base-url-changes-after-nav-about-srcdoc.https.window.html`、`nontraditional-about-srcdoc.html`。

没过最多的几类：源隔离集群 195、来源策略 194、`csp` 属性（embedded-enforcement）138、`Origin` 接口 123、跨源窗口对象 94、Worker 里的 CSP 72、CSP 新写法 `url-hashes` 66 与 `report-hash` 45。

`Origin` 接口、`url-hashes`、`report-hash`、源隔离集群可能晚于 156 才有，修之前先确认 156 的行为，不能直接照 159 做。

## 七、顺带发现，不限于 iframe

- 没有用户操作时，`new AudioContext().state` 应为 `suspended`，媒体 `play()` 应被拒绝；Moli 直接放行。Chrome 实际还会参考该站点的播放历史，这里测的是全新配置。
- 没有用户操作时，`window.open()` 返回的窗口缺 `document`、`eval`。

## WPT 基线（修复前）

WPT 只用来验证这次更新，不进正式包，也不作为编译关卡。只统计 Chrome 159 通过的子项（数据取自 wpt.fyi，WPT 版本 `52f566c6b3`），Chrome 自己不过的不算。

| 目录 | 用例全过 | 子项通过 |
| --- | ---: | ---: |
| `html/browsers/sandboxing` | 12/21 | 18/39 |
| `html/semantics/embedded-content/the-iframe-element` | 103/143 | 154/205 |
| `permissions-policy` | 65/98 | 77/123 |
| `x-frame-options` | 2/7 | 40/160 |
| `content-security-policy/sandbox` | 13/17 | 16/20 |
| `content-security-policy/inheritance` | 4/28 | 10/77 |
| `content-security-policy/frame-ancestors` | 32/35 | 34/42 |
| `trusted-types` | 208/252 | 3474/3690 |
| 合计 | 439/601 | 3823/4356 |

- 20 个用例放宽到 25 秒仍没有结果，其中 4 个让整个进程失去响应：`sandbox-document-open.html`、`sandbox-inherited-from-required-csp.html`、`iframe-getSVGDocument-content-type.html`、`DOMParser-parseFromString-regression.html`。原因未查。
- 43 个用例需要 WPT 的浏览器驱动（模拟点击、授权），没有运行，未计入。
- `the-iframe-element` 的失败中有 18 个是懒加载，与限制无关。
- WPT 覆盖不全：`allow` 对多数接口的影响、请求头和特殊 `src` 仍以前面的 Chrome 对照为准。

脚本与逐条失败记录在 [`doc/evidence/s399/wpt/`](../evidence/s399/wpt/)。

## 不算差异

- 剪贴板报 “Document is not focused”、`window.focus()`、`autofocus` 取决于窗口是否在前台。
- 一次拒绝授权后，Chrome 后续框架都会变成 `denied`；许可状态以没有触发过授权的单独采集为准。
- 沙箱框架加载 `blob:` 在本次 Chrome 里没有回应，未列入比对。

## 修复建议（已执行）

| 顺序 | 内容 | 工作量 |
| --- | --- | --- |
| 1 | A1、A4、A5、A6、A7、A8，以及改址后的 `Referer` | 各自独立，小到中 |
| 2 | 沙箱开关（第二节）：跳转、弹窗、表单统一在入口判断 | 中 |
| 3 | 权限策略（第三节）：建一张功能表，`featurePolicy`、`permissions.query` 与各接口都查它 | 中到大 |
| 4 | 地址与请求头（第四节）、特殊 `src`（第五节）、策略继承（第六节） | 中 |
| 5 | A2：改异步回调的归属，影响面最广，单独做 | 大 |

未测：Windows 版、`Permissions-Policy-Report-Only` 的上报内容、需要真实手势才放行的开关（`allow-top-navigation-by-user-activation` 等只测了没有手势的情况）。
