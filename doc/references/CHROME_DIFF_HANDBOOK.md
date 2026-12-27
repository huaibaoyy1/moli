# trace 对照手册：找出 Moli 与 Chrome 的差异

给接手排查的 AI 或开发者使用。目的只有一个：**找到 Moli 与真 Chrome 不一样的地方，确认是缺陷，写进待修复清单。** 改 Rust 由负责修复的会话照清单做，排查时不改。

只记录通用浏览器差异，不为某个站点的检测写特判。

## 流程

```text
1 拿两边的日志 -> 2 找第一处不同 -> 3 用 huaibao 原生 hook 顶替实现，改成 Chrome 的行为
   -> 4 重跑：差异消失 = 确认是缺陷 -> 5 写入待修复清单 -> 带着 hook 回到第 1 步，找下一处
```

- 后面的差异常由前一处引起，所以每次只看**第一处**。
- 顶替后差异还在，说明找错了原因，撤掉 hook 回到第 2 步，不登记。
- 顶替上的 hook 先留着，才能走到下一处差异。

## 第 1 步：拿两边的日志

### Moli：原生 trace

只有开发版有（Windows 的 `win32-x64-dev-exe` 产物，全平台构建时才编译）。它不改变页面，能看到真实调用来源。

```powershell
.\moli.exe serve --host 127.0.0.1 --port 8767 --http-no-proxy '*' --trace 1 --trace_stack full
```

日志是启动目录里的 `moli-webidl-<时间戳>-001.log`，打开网页的方法见 [WebIDL 分册](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md#同时查看原生-trace)。主要字段：

| 字段 | 含义 |
| --- | --- |
| `seq` | 本次运行内的先后编号，两次运行之间不能直接比 |
| `operation` | 接口和成员，如 `Element.setAttribute` |
| `args`、`result` | 参数和返回值摘要 |
| `source` | 是哪个脚本的哪行哪列调用的 |
| `status` | `returned`、`threw`、`illegal_receiver` 等 |

日志会记录字符串的前 256 个字符，**可能含 Cookie、令牌**，不要提交或外发，用完删除。

### 两边同格式的录制

Chrome 没有这种 trace，**所以只看 Moli 的 trace 不能判断有没有差异**。要比较，两边都用同一份录制脚本。先把网页和资源存成本地文件，再各跑一遍：

```bash
node scripts/chrome-diff/run.cjs chrome <chrome可执行文件> c.json --page <本地网页.html>
node scripts/chrome-diff/run.cjs moli <SDK目录> m.json --page <本地网页.html>
```

Chrome 正式版用时下载、用完删除，规则见 [CLAUDE.md](../../CLAUDE.md)。已经知道是哪个接口时，不用录网页，照 `scripts/chrome-diff/cases/trusted-types.js` 写几条小测试，把 `--page …` 换成 `--case <用例名>`；它会在普通页面、CSP、跨源隔离、iframe、Worker 里各跑一遍。

## 第 2 步：找第一处不同

```bash
node scripts/chrome-diff/diff.cjs c.json m.json
```

```text
第一处不同在第 5 步
   Chrome Element.setAttribute("onclick", "go()") !! TypeError: … requires 'TrustedScript' assignment. @ /demo.js:5:11
   Moli   Element.setAttribute("onclick", "go()") -> undefined @ /demo.js:5:11
```

`@` 后面是网页源码位置。要细看 Moli 这一步前后做了什么，拿这个位置去 trace 的 `source` 里搜。

先排除假差异：
- 同一边连跑两遍，自己都不一样的不算；
- 时间、网络先后、窗口尺寸、字体、显卡造成的不算，后两类要用 Windows 上的 Chrome 看；
- Chrome 版本比 Moli 模拟的新时，用同大版本的 Chrome for Testing 再跑一次。它与 Moli 相同，就是版本差异。

“引擎自身的可见调用”和“仅源码列号不同”会单独列出，也是差异，但不影响后面的步骤。前者在装了 hook 后会混入 hook 自己的调用，要看没装时的结果。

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

把 hook 存成一个文件，早于页面脚本安装：

```bash
node scripts/chrome-diff/run.cjs moli <SDK目录> mh.json --page <本地网页.html> --hook <hook文件.js>
node scripts/chrome-diff/diff.cjs c.json mh.json
```

三条都满足才算确认是缺陷：
1. 这处差异消失，返回值、报错文字、事件都与 Chrome 一致；
2. 没有多出原来没有的差异；
3. 去掉 hook 后差异重新出现。

完整例子：`scripts/chrome-diff/hooks/trusted-types.js` 配 `scripts/chrome-diff/pages/demo.html`。装上前在第 5 步分叉，装上后这一处消失，分叉点移到后面另一个问题。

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

## 日志准不准、全不全

| 工具 | 能看到 | 看不到或不准 |
| --- | --- | --- |
| 录制脚本 | 自检：接口方法、属性、构造器、静态方法全部能记；`window` 成员 391 / 415，漏的是 `parseInt` 等 JS 内建函数；同源 iframe 和 Worker 也能记 | `eval`、`Function`、多数 JS 内建对象、`about:blank` 与 `srcdoc` 子框架；会替换函数对象，网页可能察觉，不能用来判断函数外形和性能 |
| 原生 trace | 由声明生成的接口，不改变页面 | 手写且未接入的入口、纯 JS 调用、`typeof`、网络 |

录制自检：把 `--page` 换成 `scripts/chrome-diff/pages/coverage.html`，在输出 JSON 里搜 `Document.title=`。

trace 目前的不足（按源码核对，2026-12-27），遇到时改看录制结果：
- 没有 Realm、iframe、Worker 字段，多个框架的调用混在一起，只能靠 `source` 区分；
- 抛错只记 `threw`，没有错误类型和文字；
- 对象只记类型，看不出是不是同一个；
- 不标明结果来自 hook 还是原实现；
- 每行是文本而不是 JSON，参数里有空格或引号时不好解析。
