# trace 对照手册：找出 Moli 与 Chrome 的差异

给接手排查的 AI 或开发者使用。目的只有一个：**找到 Moli 与真 Chrome 不一样的地方，确认是缺陷，写进待修复清单。** 改 Rust 由负责修复的会话照清单做，排查时不改。

只记录通用浏览器差异，不为某个站点的检测写特判。

## 流程

```text
1 把网页存到本地 -> 2 跑全量记号，拿到差异报告 -> 3 用 trace 看 Moli 内部，用 huaibao 原生 hook 顶替成 Chrome 的行为
   -> 4 重跑：差异消失 = 确认是缺陷 -> 5 写入待修复清单 -> 带着 hook 继续找下一处
```

分工：**全量记号负责找出“哪一行、哪个值和 Chrome 不同”，trace 负责解释“Moli 内部为什么给出这个值”。** Chrome 没有 trace，所以只看 trace 判断不了有没有差异。

顶替后差异还在，说明找错了原因，撤掉 hook 重新找，不登记。

## 第 1 步：准备

- 网页和它用到的脚本、样式、数据存到一个目录，引用改成本地相对路径。工具不联网，外部地址一律失败；报告会列出“本地缺少的资源”。
- Chrome 正式版用时下载、用完删除，规则见 [CLAUDE.md](../../CLAUDE.md)。Moli 用 SDK 目录。Node 需要 22。

## 第 2 步：全量记号

```bash
node scripts/chrome-diff/marks.cjs --page <本地网页.html> --chrome <chrome可执行文件> --moli <SDK目录> --out <输出目录>
```

工具自动在网页 JS 的每个表达式外包一层记录，两边跑同一份，再逐条比较。`typeof`、属性读取、函数返回值、`Math`、判断走向、异常、进入了哪个函数都会记下来。看 `<输出目录>/report.md`：

```text
### 2. app.js:38:70 `e.detail`
- 第 3246 步，共 1 次
- Chrome：0
- Moli：7
- 前几步：…
```

工具已处理好的事：
- **误报**：Chrome 自己跑两遍，两遍都不一样的位置不算差异。时间和随机数两边固定成同一序列。
- **跑错之后**：Moli 的数字、文字、真假值与 Chrome 不同时，记下来，再换成 Chrome 的值接着跑，所以一次能列出多处。不想这样用 `--no-replay`。
- **对象**：每个对象有编号，例如 10 个 canvas 会显示为 `@3:HTMLCanvasElement` 到 `@12:…`；图片、二进制和长文字比完整内容的指纹。
- **动态代码**：`eval`、`Function`、插入的内联脚本、模块、同源 iframe、普通和 `blob:` Worker 都会插记号。
- **函数文字**：`toString()` 返回网页原文，不会露出记号。

怎么读报告：
- 先看最前面的一条，后面的可能是它引起的。
- 同一个值会从里到外出现几条，例如 `c.toDataURL()` 和 `c.toDataURL().length`，只算一处。
- “从这里开始走不同的代码”表示后面没有再比。常见原因是回调没触发或先后顺序不同，这两种不能自动纠正，用第 3 步的 hook 处理后重跑。
- 某一行本来就不同时，再出现的新问题会被盖住，要先处理原有的那处。

看不到或不准的：
- 浏览器内部过程、请求头和 TLS；网页没有读取的差异；
- HTML 属性里的代码（如 `onclick="…"`）、`srcdoc` 与 `about:blank` 子框架里的脚本；
- 慢约 50 倍，依赖真实快慢的逻辑不准；`--real-time` 可改用真实时间；
- canvas、WebGL、字体、布局与电脑有关，要在同一台电脑上比才算数。

自检：`--page scripts/chrome-diff/pages/marks/index.html`，加上 `--hook scripts/chrome-diff/hooks/marks-selftest.js` 后应多出 4 处差异。

### 只想查一个接口

照 `scripts/chrome-diff/cases/trusted-types.js` 写几条小测试，会在普通页面、CSP、跨源隔离、iframe、Worker 里各跑一遍：

```bash
node scripts/chrome-diff/run.cjs chrome <chrome可执行文件> c.json --case trusted-types
node scripts/chrome-diff/run.cjs moli <SDK目录> m.json --case trusted-types
node scripts/chrome-diff/diff.cjs c.json m.json
```

Chrome 版本比 Moli 模拟的新时，用同大版本的 Chrome for Testing 再跑一份，加 `--same-version <结果.json>` 排除版本差异。

### 想看引擎自己发起的、却被网页看到的调用

全量记号只看网页代码。Moli 内部误用网页可见接口时，用接口录制：把上面的 `--case …` 换成 `--page <本地网页.html>`，看报告里的“引擎自身的可见调用”。装了 hook 时会混入 hook 自己的调用，要看没装时的结果。

### 用 trace 看 Moli 内部

只有开发版有（Windows 的 `win32-x64-dev-exe` 产物，全平台构建时才编译）。它不改变页面。

```powershell
.\moli.exe serve --host 127.0.0.1 --port 8767 --http-no-proxy '*' --trace 1 --trace_stack full
```

日志是启动目录里的 `moli-webidl-<时间戳>-001.log`，打开网页的方法见 [WebIDL 分册](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md#同时查看原生-trace)。拿报告里的“文件:行号”去 `source` 字段里搜，看那一行前后的 `operation`、`args`、`status`、`result`。trace 跑的是没插记号的原网页，行号相同、列号可能不同。

日志会记录字符串的前 256 个字符，**可能含 Cookie、令牌**，不要提交或外发，用完删除。记号日志同理。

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
node scripts/chrome-diff/marks.cjs --page <本地网页.html> --chrome <chrome可执行文件> --moli <SDK目录> --out <另一个目录> --hook <hook文件.js>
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

## 准不准（2026-12-27，Chrome 159.0.8154.112 与 arm64 SDK 实测）

| 检查 | 结果 |
| --- | --- |
| 插记号前后语义 | 33 种语法一致（`node --expose-internals scripts/chrome-diff/instrument.test.cjs`） |
| 故意埋 9 组差异，每组单独跑 | 8 组指到准确位置；改 canvas 像素那组所在行本来就不同，没有单独列出 |
| 其中一组同时埋 4 处 | 一次全部列出 |
| 811 万步、117 MB 日志 | 两边逐条一致，没有误报；Chrome 两遍加 Moli 一遍共约 41 秒 |

差异都是人为埋的，还没有用真实网站的页面验证过。Windows 与 `moli.exe` 还没有实测，目前 Moli 一侧只支持 SDK 目录。

trace 目前的不足（按源码核对，2026-12-27），遇到时改看录制结果：
- 没有 Realm、iframe、Worker 字段，多个框架的调用混在一起，只能靠 `source` 区分；
- 抛错只记 `threw`，没有错误类型和文字；
- 对象只记类型，看不出是不是同一个；
- 不标明结果来自 hook 还是原实现；
- 每行是文本而不是 JSON，参数里有空格或引号时不好解析。
