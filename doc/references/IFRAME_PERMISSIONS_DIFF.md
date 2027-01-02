# iframe 权限与 Trusted Types 差异（S399 调研，2027-01-02，未修改代码）

对照：Google Chrome 159.0.8154.112 与 Moli（`dc583cbea0`，arm64）。主页面 6 种、iframe 32 种设置，共 59 个框架，每个约 195 项。11564 项里有 3133 项不同，主要由下面几个原因造成。证据与脚本在 [`doc/evidence/s399/`](../evidence/s399/)。

Moli 的默认身份是 156，159 多出或减少的功能名属于版本差异，不算缺陷。

## 严重缺陷（`sdk-0.1.3` 同样存在）

| 编号 | 现象 | 复现 | 原因 |
| --- | --- | --- | --- |
| A1 | **进程崩溃** | 开启 Trusted Types，页面写过 `document.domain`，再跨框架写 `innerHTML` | 调用栈为空时仍取第 0 帧：`context_host/security_policy.rs` 的 `dispatch_trusted_types_csp_violation_events_with_location_best_effort`、`content_security_policy.rs` 的 `current_script_violation_location` |
| A2 | **父页被当成子框架** | 子框架 `fetch().then(() => parent.postMessage())`，父页收到后再 `await` 一次 | 见下 |
| A3 | 沙箱 iframe 能把顶层页面导航走 | `sandbox="allow-scripts"` 里写 `top.location.href`；Chrome 抛 `SecurityError` | 未检查 `allow-top-navigation` |

A2 的后果：父页的 Trusted Types 限制失效；若子框架已移除，父页 `new Worker` 报 “execution context is no longer available”。推测原因：`policy_child_window_handle` 优先读全局对象上的“当前子框架”标记，子框架 `fetch` 完成时设置的标记被父页后续的 Promise 回调沿用。负债清单里“Promise/microtask 与 child Realm identity”一条此前没有稳定复现，现在有了：`owner-lost.cjs`。

## 权限设置不起作用

`document.featurePolicy`、`iframe.featurePolicy` 返回写死的列表；`allow`、`Permissions-Policy`、`Feature-Policy`、`sandbox` 都不影响它。实际只有 `gamepad`、`fullscreen`、`tools` 三项参与继承计算。

| 跨源 iframe 没有写 `allow` 时 | Chrome | Moli |
| --- | --- | --- |
| `allowsFeature('camera')` 等 | `false`，允许的功能约 15 个 | `true`，75 个 |
| `permissions.query`：`geolocation`、`camera`、`microphone`、`notifications`、`midi`、`clipboard-read` 等 | `denied` | `prompt` |
| `permissions.query`：`clipboard-write`、`screen-wake-lock` | `denied` | `granted` |
| `Notification.permission` | `denied` | `default` |
| `usb`/`hid`/`serial` 取设备、传感器、`PaymentRequest`、`wakeLock`、MIDI、加密媒体、键盘布局 | 抛 `SecurityError` 或 `NotAllowedError` | 正常返回 |
| `geolocation` | 错误 1，提示被权限策略禁用 | 错误 2，位置不可用 |

同源 iframe 写 `'none'`、页面响应头禁用、主页面禁用后子框架继承，也都不起作用，包括 `sync-xhr`。

## 沙箱与特殊来源

- 沙箱框架读 `document.cookie` 应抛错；Moli 能读到，用响应头 `sandbox` 时还会读到主站的 cookie。
- 沙箱框架 `window.open` 应返回 `null`，Moli 返回窗口；`caches`、`locks`、`serviceWorker` 应抛错；`hasStorageAccess` 应为 `false`。
- `localStorage`、`sessionStorage` 会抛错，但文字不同。
- `about:blank`、`srcdoc`、`data:` 里 `history.pushState` 被误拦，Chrome 允许。
- 跨源 iframe 的 `navigator.storage.getDirectory()` 被误拦，Chrome 允许。
- `document.referrer`：跨源与 `srcdoc` 框架应只有来源，Moli 给了完整地址。

## Trusted Types

设置在 iframe 自己的响应头、`<meta>`、`csp` 属性上时，拦截与 Chrome 一致。不一致的是继承：

| 主页面怎么开启 | `about:blank`、`srcdoc` 子框架 | `blob:`、`data:` 子框架 |
| --- | --- | --- |
| 响应头 | 一致 | **Moli 不继承** |
| `<meta>` | **Moli 不继承** | **Moli 不继承** |

- 另有一处细节：同一组页面里只要有一个开启强制，Chrome 在没开启的同源 iframe 里也会调用 `default` 策略，结果字符串会变；Moli 不会。
- A2 会让主页面已开启的限制失效。

## 不算缺陷

- `getGamepads()` 是 8 个空位还是 4 个、剪贴板报 “Document is not focused”、定位一直等待用户选择，取决于运行环境。
- 顶层页面的 `permissions.query` 与 Chrome 一致，只有 `top-level-storage-access` 应抛 `TypeError`。

## 修复建议

1. A1、A3：小，各一处检查加回归用例。
2. 权限：中。把现有的三项继承计算扩展成完整功能表（名称、默认范围），`featurePolicy`、`permissions.query` 与各接口统一查询它。
3. 沙箱与特殊来源、Trusted Types 继承：中，逐项补。
4. A2：大，要改异步回调的文档归属，影响面广，单独做并跑全部单测。

未测：Windows、iframe 动态修改 `allow` 后重新加载、`Permissions-Policy-Report-Only`、多层嵌套。
