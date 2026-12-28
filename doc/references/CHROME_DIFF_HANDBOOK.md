# trace 对照手册：找出 Moli 与 Chrome 的差异

给接手排查的 AI 或开发者使用。目的只有一个：**找到 Moli 与真 Chrome 不一样的地方，确认是缺陷，写进待修复清单。** 改 Rust 由负责修复的会话照清单做，排查时不改。

只记录通用浏览器差异，不为某个站点的检测写特判。

## 流程

```text
1 用 trace 找出网页调用了哪些接口 -> 2 同一接口在 Chrome 和 Moli 各跑一遍小测试 -> 3 用 huaibao 原生 hook 顶替成 Chrome 的行为
   -> 4 重跑：差异消失 = 确认是缺陷 -> 5 写入待修复清单 -> 带着 hook 继续找下一处
```

**不改网页的 JS。** 不给网页代码插记录，也不注入脚本替换网页函数，这会让网页变慢、报错文字变化，还可能被网页发现。

**Moli 的日志能看到一切，但只有 Moli 这一侧。** 日志能说清 Moli 里每一步得到了什么，判断“Chrome 是不是这样”仍要用小测试在两边比（第 2 步）。Chrome 一侧的同类日志还没做，进展见 [EXECUTION_PLAN.md](../../PLAN/EXECUTION_PLAN.md) 的 S394。

顶替后差异还在，说明找错了原因，撤掉 hook 重新找，不登记。

## 第 1 步：用 trace 看网页在 Moli 里发生了什么

只有开发版 exe 有，正式的 DLL、Node 包里没有这些代码。网页原样运行，不改它的 JS。

**拿到开发版**：Linux arm64 用 `gh workflow run build-core.yml -f platforms=linux-arm64 -f dev_exe=true` 编译，产物是 `moli-dev-linux-arm64`。Windows 的开发版 `win32-x64-dev-exe` 随全平台构建产出，目前只有第一档日志，另外三档要先编一份 Windows 的带日志 V8。

### 四档日志，按需要选

| 档 | 启动参数 | 记录什么 | 同一页面用时 |
| --- | --- | --- | --- |
| 不开 | 无 | 无 | 37 ms |
| 原生调用 | `--trace 1` | 每次调用浏览器接口的参数、返回值、报错 | 41 ms |
| 加函数进出 | `--trace 1 --trace_calls 1` | 再加每个 JS 函数的参数、`this`、返回值 | 46 ms |
| 加指定范围的每一步 | `--trace 1 --trace_calls 1 --trace_steps 'app.js:120-180'` | 再加该范围内的函数每一次取值、运算、比较、判断 | 81 ms |
| 全部每一步 | `--trace_steps '*'` | 所有网页代码 | 约 110 ms |

`--trace_steps` 的写法是 `脚本名片段[:起始行[-结束行]][@函数名][!排除的函数,…]`，行号指**函数开始**的那一行，例如 `app.js`、`app.js:120-180`、`app.js@check`。压缩成一行的混淆脚本直接写脚本名。加 `--trace_stack full` 时，原生调用记录整条调用栈。

**重度混淆的脚本先排除解码函数。** 这类脚本的字符串解码函数会占掉绝大部分日志：实测一个 35 KB 的混淆脚本，全部记录是 913 万条、1.4 GB，排除 4 个解码函数后只有 2.4 万条。做法：先只开前三档跑一遍，用 `trace-view.mjs … --stats` 看哪几个函数条数最多，再写成 `--trace_steps 'app.js!_0x3878b0,_0x1f587a'`。被排除的函数仍记录参数和返回值，解出来的字符串照样看得到。

```bash
./moli serve --host 127.0.0.1 --port 8767 --http-no-proxy '*' --trace 1 --trace_calls 1 --trace_steps app.js
```

日志在启动目录：只开第一档时是 `moli-webidl-<时间戳>-001.log`，其余是 `moli-steps-<时间戳>-NNN.jsonl`。页面和每个 Worker 各一份。每行一条 JSON。

### 怎么查日志

```bash
node scripts/trace-view.mjs <日志文件> --failed                    # 只看报错、非法 receiver
node scripts/trace-view.mjs <日志文件> --at app.js:120             # 某一行发生的事
node scripts/trace-view.mjs <日志文件> --op CanvasRenderingContext2D   # 某类接口
node scripts/trace-view.mjs <日志文件> --object 7                  # 只跟踪 @7 这一个对象
node scripts/trace-view.mjs <日志文件> --hook                      # 只看被 hook 接管过的调用
node scripts/trace-view.mjs <日志文件> --stats                     # 各函数的条数，用来找该排除谁
```

混淆脚本解码字符串、再判断的过程，看起来是这样：

```text
76291 · LdaImmutableCurrentContextSlot () = 75            ← vm.js:2:99
76292 · BitwiseXor (37, 75) = 110                         ← vm.js:2:107
76335 · CallProperty2 (@10955 function apply, …) = "navigator"  ← vm.js:2:70
```

| 看什么 | 说明 |
| --- | --- |
| `@7` | 对象编号，同一对象全程不变。10 个 canvas 交叉画图时，按编号分开就知道是哪一个少画了 |
| 数字 | 完整精度，区分 `-0` |
| 长字符串、`Uint8Array` 等 | 写长度和内容指纹，内容不同指纹就不同 |
| 结尾的 `文件:行:列` | 是网页哪一处。`eval` 的代码没有文件名，写成 `eval#编号` |
| `[native]` | Moli 自己给出的结果 |
| `[huaibao-hook]` | 被 `webidlinstall` 或 `createFunction` 接管，结果是 hook 给的，**不能当作 Moli 的行为** |
| `[huaibao-original]` | hook 里用 `webidlcalloriginal` 调回了 Moli 原实现 |
| `← 引擎自己发起` | 不是网页代码调用的 |
| 行首编号 | 开始执行的先后。一步要等结果出来才写入，所以外层那行会排在内层后面，按编号看先后 |

### 从哪里看起

1. 先开第一档，用 `--failed` 看报错。网页用 `try/catch` 吞掉的报错也在里面。
2. 找到出问题的结果（例如某个字段的值），用 `--op` 或 `--object` 找是谁产生的。
3. 记下那一行的位置，用 `--trace_steps` 只开那个脚本，重跑一遍，顺着编号往前看每个值从哪来。

### 能不能信（2026-12-27 实测）

拿一段脚本做重度混淆（控制流平坦化、死代码、rc4 字符串），再在 Moli 里埋 10 种差异，和没埋时的日志比：

- 只开前三档：10 种全部找到，同一页面跑两遍没有任何不同。
- 加每一步：按代码位置比，10 种全部找到，跑两遍同样没有不同。能直接看到 `typeof BroadcastChannel` 从函数变成 `undefined`。
- 按先后顺序比时，有 3 种的“第一处不同”落在定时器先后上，不是埋入点。开了日志网页变慢，定时器先后会抖动，**比较两份日志要按代码位置分组，不要逐行对齐**。
- 10 个 canvas 交叉画图，其中一个少画一笔，按对象编号统计就能看出是哪个、缺哪一轮。

这是 Moli 与“埋了差异的 Moli”相比的结果，不是与 Chrome 相比。

### 日志看不到的

- V8 自带函数的内部过程：`Math.cos(x)` 能看到传入和结果，看不到中间怎么算；正则、排序同理。
- WebAssembly 内部、GPU 与图片解码的过程，只能看到接口的传入和结果。
- 对象内部的全部内容，只有编号和类型；用到哪个属性，读取那一步会记下值。
- 开日志时脚本变慢、V8 优化被关闭，**依赖耗时的判断可能走不同分支**，性能不要在开日志时测。

日志会记录字符串内容，**可能含 Cookie、令牌**，不要提交或外发，用完删除。

## 第 2 步：两边各跑一遍小测试

Chrome 正式版用时下载、用完删除，规则见 [CLAUDE.md](../../CLAUDE.md)。把怀疑的接口照 `scripts/chrome-diff/cases/trusted-types.js` 写成几条小测试，参数照抄 trace 里的：

```bash
node scripts/chrome-diff/run.cjs chrome <chrome可执行文件> c.json --case <用例名>
node scripts/chrome-diff/run.cjs moli <SDK目录> m.json --case <用例名>
node scripts/chrome-diff/diff.cjs c.json m.json
```

同一批测试会在普通页面、CSP、跨源隔离、iframe、Worker 里各跑一遍，`--env none,enforce` 可只跑几个。

现成的用例，改动相关代码后直接跑：

| 用例 | 查什么 |
| --- | --- |
| `scan` | 自动把每个接口用错误方式各调一次 |
| `own-keys` | 造几千个对象，看它们自己身上有没有 Chrome 没有的属性 |
| `engine-visible` | 引擎有没有多余地读取网页能看到的属性、事件处理函数的先后 |
| `observable-array` | `adoptedStyleSheets`，以及文档、事件、异常对象的外形 |
| `detached-nodes` | 脱离文档的文本、注释、片段、影子根的原型与全部操作 |
| `trusted-types`、`set-html` | 对应功能的完整行为 |
| `leak-text` | 函数源码、报错文字、堆栈、地址里有没有内部名字或自造文字 |
| `bad-receiver` | 用错误的 `this` 调每个访问器和方法，核对报错；Worker 三种环境要单独跑：`--env worker,shared,service` |
| `idb-errors`、`idb-keys` | IndexedDB 的报错文字与键的比较、排序 |
| `graph` | 从 `window` 出发走遍能到达的对象，找只有一边才有的成员、描述符与函数外形的差别 |
| `call-errors`、`error-text` | 用错误参数调用各接口，比较报错的类型与全文；前者自动生成，后者是手写的重点条目 |
| `popup` | `window.open` 弹窗；Chrome 一侧加 `--chrome-arg --disable-popup-blocking` |

`own-keys` 还可以配合陷阱，查引擎有没有按内部名字读写网页对象，正确结果是一次都不触发：

```bash
node scripts/chrome-diff/internal-names.cjs trap.js
node scripts/chrome-diff/run.cjs moli <SDK目录> out.json --case own-keys --hook trap.js
```

用例多时加 `--shard 0/4`、`--shard 1/4`……分成几个进程同时跑。

不启动浏览器也能先粗查一遍自造报错：`strings -n 6 <chrome可执行文件> > chrome.txt`，再运行 `python3 scripts/chrome-diff/static-text.py chrome.txt`，列出的是源码里有、Chrome 二进制里没有的文字。

报错文字的固定回归在 `script_vm/tests/browser_api/error_text_chrome156.txt`，每行是“表达式、制表符、Chrome 的报错全文”，新发现的条目直接加一行，期望值必须来自真实 Chrome。

先排除假差异：
- 同一边连跑两遍，自己都不一样的不算；
- 时间、网络先后造成的不算；窗口尺寸、字体、显卡、canvas 图片要在同一台电脑上比才算数；
- Chrome 版本比 Moli 模拟的新时，用同大版本的 Chrome for Testing 再跑一份，加 `--same-version <结果.json>`。

## 第 3 步：用 huaibao 原生 hook 顶替实现

意思是：不重新编译，直接在页面里把 Moli 的这个接口换成 Chrome 的行为，看问题是不是就好了。接口说明见 [WebIDL 分册](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md)。

### 首选 `webidlinstall`

函数引用、名字、长度、`toString` 和 receiver 检查都不变，网页基本看不出来。

```js
const w = huaibao.webidl;
const token = w.webidlinstall(Element.prototype.setAttribute, function (name, value) {
  // 只改与 Chrome 不同的那一种情况，文字照抄 Chrome 的结果。
  if (/^on/i.test(name) && !trustedTypes.isScript(value))
    throw new TypeError("Failed to execute 'setAttribute' on 'Element': This document requires 'TrustedScript' assignment.");
  return w.webidlcalloriginal(token, this, name, value);   // 其余情况仍走 Moli 原实现
});
// 撤掉：w.webidlrestore(token)
```

读写属性时，目标从 `Object.getOwnPropertyDescriptor(X.prototype, '属性名')` 取 `.get` 或 `.set`。

### 报 `Unsupported WebIDL debug target` 时，改用 `createFunction`

构造器、静态方法、多数 `window` 属性和少数手写成员不能直接接管，就造一个原生外形的函数换上去：

```js
function replace(owner, key, slot, impl) {   // slot：'value'、'get' 或 'set'
  const d = Object.getOwnPropertyDescriptor(owner, key), old = d[slot];
  d[slot] = huaibao.webidl.createFunction({name: old.name, length: old.length},
    function (...args) { return impl.call(this, (...a) => Reflect.apply(old, this, a), ...args); });
  Object.defineProperty(owner, key, d);
}
replace(self, 'innerWidth', 'get', call => 777);
replace(AbortSignal, 'timeout', 'value', (call, ms) => call(ms));
```

- 函数引用会变，换之前网页已保存的旧引用不受影响，所以要最早安装。
- 构造器用 `mode: 'construct'`，在函数体里 `return Reflect.construct(Old, args)`，再把新函数的 `prototype` 指向 `Old.prototype`，并把 `Old.prototype.constructor` 改成新函数。
- `eval` 换掉后，直接 `eval` 会变成间接 `eval`，读不到局部变量，只能用来看间接调用。

### 能顶替多少（2026-12-27 在 arm64 包上逐个实测）

| 入口 | `webidlinstall` | 其余怎么办 |
| --- | --- | --- |
| 接口的方法和属性 | 7636 / 7944 | `createFunction` |
| `window` 上的方法和属性 | 53 / 402 | `createFunction`，不可配置的 `window`、`document`、`location` 除外 |
| 静态方法 | 0 / 87 | `createFunction` |
| 构造器 | 0 / 891 | `createFunction` |
| Worker 内部 | 没有 `huaibao.webidl` | 不能顶替 |

不能顶替的差异，用小测试在真 Chrome 上确认后也可以登记，注明“未经 hook 确认”和原因。

## 第 4 步：重跑确认

把 hook 存成一个文件，早于页面脚本安装，只装到 Moli：

```bash
node scripts/chrome-diff/run.cjs moli <SDK目录> mh.json --case <用例名> --hook <hook文件.js>
node scripts/chrome-diff/diff.cjs c.json mh.json
```

三条都满足才算确认是缺陷：
1. 这处差异消失，返回值、报错文字、事件都与 Chrome 一致；
2. 没有多出原来没有的差异；
3. 去掉 hook 后差异重新出现。

完整例子：`scripts/chrome-diff/hooks/trusted-types.js`，配合 `run.cjs --case trusted-types --hook …` 使用。

hook 只证明行为，下面几点证明不了，登记时不要写成已确认：报错 `stack` 会多出 hook 的一帧；脚本派发的事件 `isTrusted` 是 `false`；引擎内部调用不经过 hook；性能。

## 第 5 步：写入待修复清单

写进 [DEBT.md](../../PLAN/DEBT.md) 的“与 Chrome 的差异：待修复清单”，一处差异一条：

```markdown
### <接口>：<一句话说清差异>

- 【复现】最短代码，以及需要的环境（CSP、iframe、Worker 等）
- 【Chrome】结果原文，完整版本号与平台
- 【Moli】结果原文，SDK 对应的提交或 Actions 编号
- 【hook 确认】已确认 / 未经 hook 确认（原因）；hook 代码或文件路径
- 【位置】推测要改的 Rust 文件，没查到就写“未查”
- 【影响】网页会因此走错分支，还是只有文字、外形不同
- 【发现时间】YYYYMMDD
- 【状态】待修复
```

先写会让网页走错分支的，再写只差文字和外形的。

## 修复的一方怎么用清单

1. 按【复现】先看到差异，再查同一检查的所有入口，在共享位置修一次，不照 hook 逐个入口抄。
2. 按 [CLAUDE.md](../../CLAUDE.md) 先只编 arm64，**不带 hook** 重跑同一对照，结果与 Chrome 一致才算修好。
3. 跑原有回归，把条目移出清单，写进更新记录。
