# Huaibao WebIDL 调试接管

## 启用条件

| 项目 | 当前用法 |
| --- | --- |
| 开发版 | `build-windows.bat quick exe` 生成 `target/quick-dev/moli.exe`。已有可用产物时直接运行 |
| 页面地址 | 所有可创建的 Window URL 均提供入口，包括普通域名、about:blank、file:、data: 和回环地址 |
| 默认与作用域 | dev/release DLL 的主 Window 和 iframe Window 默认提供 `huaibao.webidl`，每个 Realm 的注册独立。导航换新 Window 或 `page.reset()` 后重新注册 |
| 配置位置 | 无 PageOptions 字段，无需设置环境变量。打开 trace 用独立的 `serve` 启动参数 |
| 产物边界 | dev EXE、dev DLL、release DLL 使用同一页面入口。Worker 不提供此入口。DLL 还提供宿主原生命令，原生 trace 日志仅在开发版可用 |

<a id="webidl-host-run"></a>
## 正式 DLL 宿主控制

`await page.huaibao.webidl.run(source)` 接受同步 JS 函数体字符串，返回 `Promise<void>`。函数体的 `webidl` 参数提供 `webidlinstall`、`webidlcalloriginal`、`webidlrestore`、`webidlreorder` 和 `createFunction`。宿主第一次调用为当前主 Window 准备接管注册表。URL 无需额外配置。当前 iframe 和 Worker 无此宿主入口。

`webidl.state` 是当前 Realm 的私有对象，可用来保存 token。配置脚本结束后，宿主对象的安装、撤销、重排和创建函数权限失效。已创建的函数仍可调用，已安装的回调仍可使用有效 token 调用 `webidlcalloriginal`。控制对象和 token 用于宿主脚本，不应交给页面业务代码。导航换新 Window 或 `page.reset()` 后，宿主应重新配置。宿主脚本无需通过页面的 `huaibao` 查找能力。

暂停、关闭或正在重置的 Page 会拒绝调用。非字符串、语法错误、返回 Promise 或执行超时也会拒绝。配置脚本抛错前已完成的修改仍然有效。按正常任务边界处理脚本副作用。

从仓库根目录运行，依赖 Node.js 22、匹配的 Node addon 和 Core。默认使用 release 包装及 `target/release/huaibao.dll`，加 `--dev` 使用开发包和 `target/quick-dev/huaibao.dll`，`MOLI_LIBRARY_PATH` 可覆盖库路径。示例在空白 Page 直接执行页面脚本，验证主 Window 与 iframe 的接管和原实现转发、重排及函数创建，然后验证宿主入口和 reset。输出 `passed:true` 表示通过，断言失败会给出错误并退出。脚本在结束时关闭 Page 和 Browser。

```powershell
node Huaibao/examples/webidl-debug/host-node.mjs
```

直接使用 ABI 2 的宿主，在既有 `moli_engine_submit` 提交 `{op:'huaibaoWebIdl',page,source}`，成功结果为 `null`。 [完整宿主示例](examples/webidl-debug/host-node.mjs)

## 直接运行完整示例

示例包含 [HTML 页面](examples/webidl-debug/index.html) 和 [完整脚本](examples/webidl-debug/probe.js)。它会注册 getter、setter、普通方法和 Promise 方法，验证原实现转发、异常与撤销，并把结果写为 JSON。DLL 中可以在 `page.evaluate(source)` 执行相同页面脚本，`source` 内直接访问 `huaibao.webidl`。 [DLL 页面调用示例](examples/webidl-debug/host-node.mjs)

两终端都从项目根启动。终端一需要 Python 3：

```powershell
python -m http.server 8765 --bind 127.0.0.1 --directory Huaibao/examples/webidl-debug
```

终端二用开发版打开网址：

```powershell
.\target\quick-dev\moli.exe fetch http://127.0.0.1:8765/ --http-no-proxy '*' --wait load --timeout 10000 --wait-script '!!globalThis.webidlDebugResult' --eval 'JSON.stringify(globalThis.webidlDebugResult)'
```

预期 `getter`、`setter`、`method`、`promise`、`originalFunction`、`forwarding`、`illegalReceiver`、`callbackError` 和 `restore` 都为 `true`，同时 `passed: true`。端口占用时，两处 `8765` 一起换成空闲端口。若输出 `passed: false`，查看返回的断言字段或 `error`。脚本在 `finally` 撤销注册，`fetch` 自动退出，终端一按 `Ctrl+C` 停止 HTTP 服务。

## `webidlinstall(target, callback)`

开发作用域回归为 `node scripts/webidl-scope-regression.mjs`，Worker 日志回归为 `node scripts/worker-console-regression.mjs`，二者默认连接 `http://127.0.0.1:19335` 的开发 EXE，可设置 `MOLI_ENDPOINT`。前者通过本地响应覆盖测试非回环 HTTP/HTTPS，无需真实联网，兼验 about:blank、data:、iframe 与 END 动态上限；后者验证实时和缓冲日志不重复及真实脚本/对象 ID，均在 finally 关闭自建 Context。

- `target` 是当前 Realm 的原生函数。getter 和 setter 从 `Object.getOwnPropertyDescriptor(X.prototype, 'x')` 取 `.get` 或 `.set`，实例方法取 `X.prototype.method`。通过 WebIDL 模板安装并能复用原生品牌检查的成员可注册。构造器、V8 内建函数、无模板登记的手写绑定不支持。
- `callback` 是当前 Realm 的 JS 函数，`this` 是通过原生 receiver 校验的实例。getter 无参数，使用回调返回值。setter 传入第一个原始值，省略时为 `undefined`，回调返回值被忽略。普通方法接收全部实际参数，使用回调返回值。受支持的 Promise 成员保留 Promise 合同，普通返回值兑现为 Promise，异常按原入口转换为拒绝。
- 成功同步返回不透明 token。无效或跨 Realm 的目标、缺省或非函数的参数、跨 Realm 的回调以及重复注册会抛出 `TypeError`。例如 `huaibao.webidl.webidlinstall(Array.prototype.push, () => 0)` 会报 `Unsupported WebIDL debug target`。同一目标换回调前先撤销旧 token。
- 调试回调命中后接替实现体。原实现体内的参数转换与副作用由调试代码负责。注册不改原型、函数引用、属性描述符及构造语义。非法 receiver 保持原错误。合法跨 Realm 借用按原实现执行，iframe 导航创建的新 Realm 独立注册。

## `webidlcalloriginal(token, receiver, ...args)`

保存的原生函数引用在调用时仍会进入同一个 WebIDL 适配器。记录后转发时，使用 `webidlcalloriginal` 指定本次使用原生实现。`token` 必须是当前 Realm 仍有效的注册 token，`receiver` 必须显式传入，`args` 原样传给原生入口。缺省参数按原生入口处理。缺少 token 或 receiver，以及无效、已撤销、跨 Realm 的 token 均抛 `TypeError`。

返回原生调用结果，包括 getter 的值、setter 的 `undefined`、方法的返回值或原生 Promise。原生的 receiver 校验、参数转换、错误和副作用均生效。每次调用只绕过对应入口的这一次接管，原生副作用触发的后续 WebIDL 调用仍按正常规则分派。异步回调可以在 `await` 后调用，届时 token 必须仍有效。

```js
const token = huaibao.webidl.webidlinstall(Node.prototype.appendChild, function (...args) {
  console.log('appendChild', args[0]);
  return huaibao.webidl.webidlcalloriginal(token, this, ...args);
});
try {
  const parent = document.createElement('div');
  const child = document.createElement('span');
  parent.appendChild(child); // 记录一次，同时真正插入节点。
} finally {
  huaibao.webidl.webidlrestore(token);
}
```

## `webidlrestore(token)`

成功撤销返回 `true`。未知、已撤销、跨 Realm、缺省或 `null` 返回 `false`。撤销后下一次调用恢复原实现。已经运行的回调继续执行。

## `webidlreorder(prototype, orderedMembers)`

操作当前 Realm 已登记的原生原型。列表是自有字符串成员的最终顺序和集合，原有 `constructor` 和符号属性保留。字符串项复用已有成员及描述符。漏掉原有成员则删除它的自有属性，继承的同名属性仍可见。新增或替换用对象项，只有替换现有成员时必须给 `replace: true`。

| kind | 其他字段 |
| --- | --- |
| `property` | `name`、`type` 与 `get`、`set` 之中至少一个。getter 长度为 0，setter 长度为 1 |
| `method` | `name`、`call`。可选 `args` 是必填参数类型数组，省略为空。可选 `returns`，省略时返回 `undefined` |
| `constant` | `name`、`value` 为数值、布尔值或 `null`，在原型和接口对象上都安装只读常量 |

当前转换支持 `boolean`、`DOMString`、`USVString`、`ByteString`、`object`、`any`、`byte`、`octet`、`short`、`unsigned short`、`long`、`unsigned long`、`float`、`double` 及非限制版本 `unrestricted float`、`unrestricted double`。可选参数、字典和联合类型要在迁入正式 WebIDL 声明时定义。非法 receiver 在进入实现前抛 `TypeError`。新增的函数形状由 V8 原生入口生成，已有字符串项的函数身份保留。

成功返回 `true`。重复名字、缺定义的未知成员、跨 Realm 目标/实现、触碰不可配置成员等在提交前拒绝。新增常量本身不可配置，应先验证最终顺序。此接口用于当前 Realm 的实验。稳定后的顺序和声明可移入 Rust 生成模板，在对象创建时按目标顺序安装。

```powershell
.\target\quick-dev\moli.exe fetch 'data:text/html,<p>reorder</p>' --eval-file Huaibao/examples/webidl-debug/reorder.js
```

从仓库根运行，预期 `passed:true`，实际验收访问器、方法、常量、非法调用和不可配置成员拒绝。 [可执行脚本](examples/webidl-debug/reorder.js)

## `createFunction(options, callback)`

dev/release 页面使用 `huaibao.webidl.createFunction`。DLL 宿主在 `page.huaibao.webidl.run(source)` 函数体内使用 `webidl.createFunction`。同步返回当前 Realm 的 V8 函数，调用者决定保存或安装到哪个属性。函数创建完成即可按声明的模式使用。

| 参数 | 类型与行为 |
| --- | --- |
| `options.name` | 必填字符串，用于 `name` 和 V8 原生函数文本。空字符串创建匿名函数 |
| `options.length` | 0 到 2147483647 的整数，省略或 `undefined` 为 0，只设置函数元数据。回调收到全部实际参数 |
| `options.mode` | `call`（省略或 `undefined`）：直接调用，`new` 抛 `TypeError`。 `construct`：用 `new`，直接调用抛 `TypeError`。 `both`：允许两种调用 |
| `callback` | 必填，同 Realm 的 JS 函数。接收 V8 提供的 receiver 和实际参数。构造初始化用普通 `function` 读取实例 `this` |

`options` 必须是对象，`null` 等非法配置、错误类型或跨 Realm 回调抛 `TypeError`。属性读取和回调抛出的异常原样传播。普通调用直接返回回调结果，包括原 Promise。构造时按 V8 行为处理返回值，返回对象可替换默认实例，返回原始值时保留默认实例。函数的 `name`、`length`、`prototype` 以及 `instanceof` 由 V8 设置。回调保存在函数内部，随函数可达性回收。

```js
const { createFunction } = huaibao.webidl;
const a = createFunction({ name: 'a', length: 1 }, value => value * 2);
const b = createFunction({ name: 'b', mode: 'construct' }, function (value) { this.value = value; });
const both = createFunction({ name: 'both', mode: 'both' }, value => ({ value }));
```

`a(3)` 返回 6，`new a()` 抛 `TypeError`，`new b(3)` 的 `value` 为 3，`both(3)` 和 `new both(3)` 都返回 `{value: 3}`。对 `a` 用 `Function.prototype.toString.call(a)` 可得到 `function a() { [native code] }`。

按[完整示例](#直接运行完整示例)启动本地 HTTP 页，再从仓库根运行以下命令。预期输出 `passed:true` 和断言列表；任何失败都会报告断言名。EXE 执行完退出，测试结束停止 HTTP 服务。正式 DLL 的同功能用法见 [宿主示例](examples/webidl-debug/host-node.mjs)。

```powershell
.\target\quick-dev\moli.exe fetch http://127.0.0.1:8765/ --http-no-proxy '*' --wait load --timeout 10000 --eval-file Huaibao/examples/webidl-debug/create-function.js
```

## 同时查看原生 trace

保留前面的 Python 服务。另一个终端从仓库根启动被测 Moli EXE，日志写在该进程启动目录。此示例通过 Moli 自己的本地 HTTP 会话导航：

```powershell
.\target\quick-dev\moli.exe serve --host 127.0.0.1 --port 8767 --http-no-proxy '*' --trace 1 --trace_stack top
```

用第三个终端打开同一示例，读页面标题，再关闭本次创建的会话：

```powershell
$base = 'http://127.0.0.1:8767'
$contentType = 'application/json'
$session = (Invoke-RestMethod -Method Post -Uri "$base/session" -ContentType $contentType -Body '{"capabilities":{"alwaysMatch":{"browserName":"moli"}}}').value.sessionId
try {
    Invoke-RestMethod -Method Post -Uri "$base/session/$session/url" -ContentType $contentType -Body '{"url":"http://127.0.0.1:8765/"}' | Out-Null
    $title = $null
    for ($attempt = 1; $attempt -le 25; $attempt++) {
        $title = (Invoke-RestMethod -Uri "$base/session/$session/title").value
        if ($title -in 'WebIDL debug: PASS', 'WebIDL debug: FAIL') { break }
        Start-Sleep -Milliseconds 200
    }
    if ($title -ne 'WebIDL debug: PASS') { throw "示例未通过：$title" }
    $title
} finally {
    Invoke-RestMethod -Method Delete -Uri "$base/session/$session" | Out-Null
}
$log = Get-ChildItem -File -Filter 'moli-webidl-*.log' | Sort-Object LastWriteTime -Descending | Select-Object -First 1
Select-String -LiteralPath $log.FullName -Pattern '/probe\.js:'
```

预期页面标题 `WebIDL debug: PASS`。在日志中查 `CSSCounterStyleRule.suffix`、`SVGAnimationElement.beginElement` 和 `Blob.text`，可看到 `returned`、`illegal_receiver` 与 `threw`，抛错的行带完整报错文字。`Blob.text` 只记录返回了 `Promise`，不展开其兑现值或拒绝原因。`by` 字段说明结果是谁给的：`huaibao-hook` 是接管函数，`huaibao-original` 是接管函数里调回的原实现，`native` 是没被接管。结束后在前两个终端分别按 `Ctrl+C`。

更多配置见 [Moli 原生 WebIDL 日志](MOLI_CONFIGURATION.md#dev原生webidl调用日志)。
