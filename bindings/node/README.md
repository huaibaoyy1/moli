# Node 原生接口、独立 Page 配置与共享资产

单Browser多Page调度与共享Browser关闭方式见[Page并行手册](../../Huaibao/HUAIBAO_PAGE_CONCURRENCY.md)；同Page FIFO、跨Page独立推进，需要匹配的新Core与SDK。

当前配置、默认值及CDP/DLL完整同配置示例统一维护在[Moli配置使用手册](../../Huaibao/MOLI_CONFIGURATION.md)；变更原因和迁移记[Moli更新记录](../../doc/references/MOLI_IMPROVEMENTS.md)。Huaibao当前调用见[使用手册](../../Huaibao/HUAIBAO_CONTROLS.md)，变更另见[更新记录](../../doc/references/HUAIBAO_UPDATES.md)。下文为绑定与资产管理说明，日期报告只作验收证据。

当前`canvasBackend`支持`profile | original | tiny-skia`，省略/null为`profile`配置输出模式；音频默认不计算，布局/样式/字体计算默认开启，可用`rendering`独立关闭。字段级默认、范围、错误及生命周期直接看[index.d.ts](index.d.ts)悬浮提示，完整用法仍维护在`Huaibao/`固定手册。

S173统一`starbucks/moli-page.cjs`的`createConfiguredPage(cdp, options)`与DLL的`browser.newPage(options)`配置，原样传同一个JSON对象即可，不需删`fingerprint.mode`。`full`（省略时默认）与`emulation-only`、`file/profile`二选一均由Rust共用准备器解释；`baseDir`省略时两边都取进程工作目录。示例已有`baseDir: __dirname`，因此相对资源路径复制后保持含义。新配置需要本次新Core/EXE，[统一配置报告](../../doc/reports/PAGE_OPTIONS_UNIFIED_20261019.md)记录当前构建与验收状态。

```js
const options = {
  baseDir: 'D:/moli/starbucks', proxy: 'http://127.0.0.1:7897', canvasBackend: 'tiny-skia',
  fingerprint: {mode: 'full', name: '_main155', cap: 'shape', file: 'D:/Chrome_forAI/script/Finerprints/_main155.json'},
};
const cdpPage = await createConfiguredPage(cdp, options);
const dllPage = await browser.newPage(options);
```

两次创建仍是独立Page；省略canvasBackend时均为profile；需要真实绘制或后端对照应显式选择original/tiny-skia。文件资产现在统一走Rust代际缓存，CDP helper不再自行按mtime重读；修改文件后DLL先await browser.refreshAssets()再创建，CLI可重启或改传最新内联profile，已有Page保留旧快照。

Page现在支持`await page.addInitScript(source)`：创建Page后、goto前await登记，当前主世界立即执行同步部分，未来文档/各层iframe在业务脚本前执行；与CDP helper同名同源码。源码是字符串，不是文件路径或Node闭包；Worker不继承。完整错误、时机、跨Realm边界、直接DLL JSON命令及Math/数量归组示例见[固定手册](../../Huaibao/MOLI_CONFIGURATION.md#page初始化脚本-addinitscript)。默认quick SDK已同步S178新Core，旧release DLL需另行编译，不因包装器新增方法而自动支持。

定时器、虚拟时钟、快速鼠标轨迹、请求接管与回填示例见[Huaibao 原生运行控制](../../Huaibao/HUAIBAO_CONTROLS.md)。该手册同步说明 console/memory 的统计口径；实现验收状态以 PLAN 中 S126 为准。

S131 把 `userAgent`、`userAgentData`、`acceptLanguage`、`memory` 移为 `newPage` 顶层独立输入；当前迁移及新 Core 运行验收状态见 [S131 计划](../../PLAN/S-page-options.md)。旧 DLL 不因更新 JS/类型声明就自动支持新字段；本轮不重编 release，不把下例视作现有 release DLL 已验证。新包装沿原 JSON ABI 透传，无需因这些字段重新编译 NAPI。

S140实现顶层`emulation`内置46种最高Chrome154或受校验`{file:string}`，默认chrome_154；2026-10-17起dev默认CDP/HTTP身份和wreq TLS/H2套件均为154，显式用户UA/UAData/emulation仍优先。新Core与默认dev SDK已同步且限定验收；完整文件、刷新与错误示例见[外部套件手册](../../Huaibao/EXTERNAL_EMULATION.md)。155仍未内置；本轮不替换用户release。

以下CommonJS示例放在`bindings/node`（quick）或`bindings/node/release`（release）目录运行。

```js
const { createBrowser } = require('./index.js');

(async () => {
const browser = await createBrowser();
const options = {
  baseDir: process.cwd(),
  proxy: 'http://127.0.0.1:7897',
  canvasBackend: 'tiny-skia',
  emulation: 'chrome_148',
  userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/155.0.0.0 Safari/537.36',
  userAgentData: {
    brands: [{brand: 'Chromium', version: '155'}, {brand: 'Google Chrome', version: '155'}],
    mobile: false, platform: 'Windows', uaFullVersion: '155.0.0.0',
    fullVersionList: [{brand: 'Chromium', version: '155.0.0.0'}, {brand: 'Google Chrome', version: '155.0.0.0'}],
    platformVersion: '15.0.0', architecture: 'x86', model: '', bitness: '64', wow64: false, formFactors: ['Desktop'],
  },
  memory: {jsHeapSizeLimit: 4395630592},
  fingerprint: {name: 'desktop', cap: 'shape', file: './profile.json'},
  resources: {
    local: [{url: 'https://example.com/app.js', file: './app.js', contentType: 'application/javascript'}],
    localDir: './assets',
  },
};
try {
  const page = await browser.newPage(options);
  await page.goto('https://example.com/');
  console.log(await page.evaluate('navigator.userAgent'));

  /** 修改磁盘文件后显式刷新，下一次创建Page才重新按需加载。 */
  await browser.refreshAssets();
  const next = await browser.newPage(options);
  await next.goto('https://example.com/');
} finally {
  await browser.close();
}
})().catch(error => { console.error(error); process.exitCode = 1; });
```

先准备例子中的代理、`profile.json`、`app.js` 和 `assets` 目录；不使用的对应选项可以直接省略。`newPage(options): Promise<Page>` 在导航前校验并绑定配置，返回独立 Page；配置/文件错误令 Promise 拒绝，不返回半初始化 Page。不同 Page 各自传值，不继承前一个 Page 的身份；普通 `goto()` 保留已绑定输入。

| 独立字段 | 参数与作用 | 错误与边界 |
| --- | --- | --- |
| `emulation` | `chrome_100`等内置字符串或`{file:string}`；省略/null默认chrome_154，不从UA/profile推断 | 当前最高154，或`{file:string}`由Rust严格校验；未知版本/别名/非法源拒绝；只改变TLS/H2，UA/UAData独立；[完整集合与示例](../../Huaibao/PAGE_EMULATION.md) |
| `userAgent` | 可选 UA 字符串，同时用于网络 User-Agent 与原生 Navigator | 提供时须为非空合法字符串；不读取 profile.navigator.userAgent |
| `acceptLanguage` | 可选 Accept-Language 字符串，同时用于请求头和 `navigator.languages` | 例如 `zh-CN,zh;q=0.9`；禁止 NUL、CR、LF；省略时使用 `en-US,en;q=0.9` |
| `userAgentData` | `brands: {brand,version}[]`、`mobile: boolean`、`platform: string` 必填；`uaFullVersion/fullVersionList/platformVersion/architecture/model/bitness/wow64/formFactors` 可选 | 必须同时配非空 userAgent；字段类型和 HTTP 头注入边界由 Rust 校验，不从 profile 补齐缺字段 |
| `memory` | `{jsHeapSizeLimit: number}`，单位字节，正 JS 安全整数 | 只改变 performance.memory/console.memory 的可见上限；0、负数、小数、字符串、null 和越过安全整数均拒绝，不调整真实 V8 堆预算 |
| `fingerprint` | 原 file/profile 二选一，name/cap 保留；Canvas/WebGL、语言、硬件等仍由它配置 | profile 中旧 UA/UAData/performance.memory 字段不再生效；navigator.deviceMemory 仍是 profile 字段，与堆上限不同 |

UAData 同一输入生成原生 `navigator.userAgentData`、`getHighEntropyValues()` 结果及相应整组 Client Hints；不是单个 raw `sec-ch-ua` 字符串，不另增第二来源。高熵字段缺省不从 profile 读取；实际头是否发送仍受请求策略约束。调用方须自行保持 UA 与 UAData 版本一致；TLS/H2由独立emulation选择，缺省154，不随显式`Chrome/155` UA自动切换。Page 配置在其 Window、iframe、专用 Worker 原生创建路径传递；共享 Worker/Service Worker不据此宣称全部继承已验收。

`usedJSHeapSize/totalJSHeapSize` 继续真实采样，配置4.09GiB可见上限不等于实际扩大V8可分配内存，也不等于 RSS。修改这三个顶层值需用新参数创建新 Page，不能靠刷新指纹文件改变；`refreshAssets()` 只切换下述文件/profile资产代际。

`Browser.refreshAssets(): Promise<void>` 是运行接口，dev/release 均提供。Node只发送 `{op:'refreshAssets'}` 给Rust，不自行读文件或缓存。返回成功表示当前Core库的共享资产代际已切换；文件仍在后续`newPage`或资源命中时按需加载，因此磁盘上的坏profile会在`newPage`报错。修复文件后可重试，读取或解析失败不会作为成功资产缓存。

同一个Core DLL里的多个Browser、Node环境及Worker共用当前资产代际。刷新成功后再提交的`newPage`使用新代际；已经创建的Page保留绑定的指纹、固定本地响应和目录里已载入的正文。刷新不修改旧Page，不重新导航；普通`goto`或页面reload也不会主动切换资产代际。跨Browser并发提交刷新和创建时，应先`await refreshAssets()`再创建，避免不确定的提交先后顺序。

资源规则、代理和Page状态仍各自独立；相同文件的不可变内容可以复用，不意味着两个Page共用配置对象、JS对象、cookie或本地存储。不同profile文件、名称、cap和内联配置仍按各自输入选择，不能因资产共享串到其他Page。

`local.file`将明确URL规则绑定到指定文件；`localDir`在请求命中目录里的对应文件时才使用本地正文，找不到则按原请求策略处理。目录缓存仍有单文件8MiB、总额32MiB限制，超限旁路，因此不能承诺所有文件永远只读一次。旧Page里尚未命中的目录文件也不属于“已载入正文”的保证范围。

`Page.close()`或`Browser.close()`释放该页面/owner，不清空当前Core库的共享资产。当前代际会保留一份可复用资产直到显式刷新或进程结束；旧代际仅在仍被旧Page使用时继续存活。此缓存不持有Page。修改文件后需要新内容，应显式刷新，再创建新Page。

真实Core回归命令（先由主线程构建对应Core和Node包）：

```powershell
node .\scripts\node-assets-regression.mjs .\target\quick-dev\huaibao.dll
node .\scripts\node-assets-regression.mjs .\target\release\huaibao.dll --release
```

脚本只创建独占临时fixture，并在结束时清理；不修改用户测试HTML或指纹文件。结果区分真实Core和fake wrapper自检，不以静态接口存在代替资产共享证明。

## ghost-cursor式轨迹（S135原生与独立JS合同已验收）

原生`page.huaibao.input.generatePath(from,to,options?)`返回点列Promise，`mouseMoveTo(from,to,options?)`在Rust中生成并直接执行，返回既有虚拟推进结果；Node包装不生成轨迹。默认devCore已同步实测；本轮不重编release，不能使用旧release包验证这两个新入口。[实际报告及边界](../../doc/reports/GHOST_PATH_20261017.md)。

```js
const from = {x:20,y:30};
const to = {x:280,y:180};
const points = await page.huaibao.input.generatePath(from, to, {seed:17,durationMs:1200});
console.log(points);
await page.huaibao.input.mouseMoveTo(from, to, {seed:17,durationMs:1200});
await page.huaibao.clock.resume();
```

只测试独立JS生成器时，在项目根目录的`.mjs`中使用：

```js
import {generatePath} from './scripts/ghost-cursor.mjs';
const points = generatePath({x:20,y:30}, {x:280,y:180}, {seed:17,durationMs:1200});
console.log(points);
await page.huaibao.input.mouseMove(points);
await page.huaibao.clock.resume();
```

两条路径的参数相同：from/to仅x/y有限CSS坐标；options可选seed(uint32)、spreadOverride(非负)、moveSpeed(正)、durationMs(0..86400000000)，未知字段/null/非有限及点数超过10000拒绝。输出`{x,y,timeOffsetMs}[]`，固定seed可复现；生成本身不推进时钟。执行会快速推进虚拟时间、按序执行到期任务并保持冻结；不自动点击。完整错误/预算/屏幕坐标/浏览器预览边界见[扩展手册](../../Huaibao/HUAIBAO_CONTROLS.md)。

`scripts/ghost-cursor.mjs`是无依赖单文件ESM，浏览器也可导入，仅生成数据，不安装全局方法或派发事件。默认随机需要crypto.getRandomValues，无此能力时提供seed。独立自检`node scripts/ghost-cursor.test.mjs`，预览`/Huaibao/examples/input/ghost-cursor-demo.html`需通过HTTP提供。后两种轨迹方案待定；未因此引入Python/Puppeteer/模型运行时。

本机PATH Node22的VM contextObject注入能力不符合该接口常规行为，纯生成自检9PASS，3项VM组明确SKIP；标准bundled Node24完整12/12，两者不代表浏览器oracle。生成器本身不依赖vm，不要求特定Node路径。消费链仍沿既有LayoutPoint(f32)投影，生成数据为f64，差异不等于两生成器不一致；跨语言容差为1e-8，不保证位相等。独立生成器只控制曲线，不能自动避障或保证途中每点命中某个指定元素。


### Dedicated Worker可选启动计数

创建时传`const page = await browser.newPage({workerGlobalCount:403});`。只在用户Worker原代码前，将globalThis及后四层原型的自有字符串键总数补到目标；范围1到100000的整数，省略/null不处理。添加普通JS函数vvvN，保留已有成员；目标低于原生基数时Worker启动报错。Page间独立，iframe/嵌套Dedicated继承创建者快照，Shared/Service不继承。用户源码新增全局会继续增加总数，当前Starbucks采样403对应初始化399。此模式不实现缺失API；参数传递不依赖CDP，最新release仍需重新构建。


## GitHub源码与构建输入

`bindings/node`源码必须提交，尤其`src/addon.cc`、`file-checksum.js`、`index.js`、`index.d.ts`和构建脚本；build/release及二进制由CI生成，不上传本地产物。运行`node .github/scripts/check-core-inputs.mjs --tracked`检查关键输入是否存在、被忽略或未跟踪；它不替你提交/推送，也不是完整Rust依赖检查器。

三个目标为Windows x64、Linux x64、Linux arm64的Core动态库和huaibao.node；提交旧workflow删除与新build-core.yml，防止原官方EXE任务继续运行。步骤及提交边界见[GitHub构建指南](../../Huaibao/GITHUB_BUILD.md)。
