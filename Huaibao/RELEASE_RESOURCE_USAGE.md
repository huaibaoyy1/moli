# release、跨语言入口与本地资源配置

本页描述当前Core/Node SDK；使用成套的Core与addon。独立顶层`userAgent/userAgentData/memory`及其他PageOptions以[配置手册](MOLI_CONFIGURATION.md)和[index.d.ts](../bindings/node/index.d.ts)为准。

## 当前能用的入口

日常 Windows 开发用 `build-windows.bat quick all`，与省略参数或使用 `quick/dev` 相同，生成 `target/quick-dev/moli.exe` 和 `target/quick-dev/huaibao.dll`。`build-node-windows.bat quick` 另生成配套 Node 插件。release 只构建 `target/release/huaibao.dll`，`release exe/all` 会拒绝。发布包只取对应平台运行文件。

可内嵌的Rust层是moli-core；共享语言库为moli-embed，Node包装为bindings/node。资源配置通过PageResourceOptions::from_json解析，由Rust统一请求层执行。直接Core示例[native_resource_options.rs](examples/page-options/native_resource_options.rs)和验收报告（内部历史记录：`doc/evidence/QUICK_RESOURCE_POLICY_20261014.md`）继续保留。

Node首发包装已经写入`bindings/node`，共享ABI库为`moli-embed`；S101已有开发集成验收，当前S114–S117继续裁剪release内部调试实现，本轮可用状态以新构建证据为准。其他语言仍是计划预留。不能把quick的`quick-page.mjs`用在去掉协议服务的release上，也不能直接`require('moli-core')`。

建议后续调用链：

```text
Node / Python / 其他宿主 [依赖语言绑定完成]
  -> 语言包装器 [只传配置、脚本、句柄；不匹配资源]
    -> Moli owner线程 [依赖固定Core生命周期；任务排队]
      -> Core Browser / Session / Page [导航前安装选项]
        -> Rust资源策略 [实际local命中/阻断/未命中]
          -> 本地响应 或 wreq
```

Node包装以Node-API加载共享Core库，当前已迁移异步ABI v2；Core与addon必须成套更新，旧ABI1包明确拒绝。其他语言后续复用同一原生完成通知合同。Node与Moli各自的V8对象不能直接互传；脚本字符串和可序列化结果经owner调度。多Page并发不能靠任意宿主线程直接操作V8。

### GitHub Actions 三平台构建

推送到 `main` 会触发 [Build Huaibao Core and Node SDK](../.github/workflows/build-core.yml)，也可在 Actions 页面手动执行。三个任务在对应 CPU 架构的 GitHub runner 上构建 release Core 和 Node-API addon，各自在编译后先上传SDK，再加载这套包、创建Page并执行一段JS；烟测失败仍可下载编译包。

这是本仓库的原生编译工作流。原官方 CI、发布及其配套工作流归档在 [`.github/disabled-workflows`](../.github/disabled-workflows)。本地开发需要 CLI 时，可运行 `build-windows.bat quick exe`。

| 目标平台 | Actions Artifacts 包名 | 包中的库 |
| --- | --- | --- |
| Windows x64 | `huaibao-node-win32-x64` | `build/huaibao.dll` 和 `build/huaibao.node` |
| Linux x64 | `huaibao-node-linux-x64` | `build/libhuaibao.so` 和 `build/huaibao.node` |
| Linux arm64 | `huaibao-node-linux-arm64` | `build/libhuaibao.so` 和 `build/huaibao.node` |

从该次运行的 **Artifacts** 下载对应包。包元数据名称为 `@huaibao/node`，解压后保留 `package.json`、`index.js`、`index.d.ts` 和 `build/` 的相对结构。在 Node.js 22 或更高版本中用 `require('./huaibao-sdk')` 加载实际解压目录，再调用 `createBrowser()`。显式设置了 `libraryPath` 或 `MOLI_EMBED_LIBRARY` 的调用方需更新库文件名。Linux 包在 Ubuntu 22.04 的 GNU/Linux runner 构建，部署时需要匹配 CPU 架构和兼容的 glibc 环境。

## 可直接复用的配置

真实文件在 [resource-options-example/options.json](resource-options-example/options.json)，配套文件已一并提供：

```text
D:/moli/Huaibao/resource-options-example/
  options.json             [配置；所有相对路径以此目录为baseDir]
  fixed.js                 [固定local规则]
  local/                   [localDir目录]
    main.js                [按URL最后文件名匹配]
    theme.css              [按URL最后文件名匹配]
```

```json
{
  "resources": {
    "allowUrls": [],
    "blockUrls": ["*://*/ads/*", "*://*/analytics/*"],
    "blockTypes": ["Image", "Font", "Media"],
    "localDir": "./local",
    "local": [
      {"url": "https://example.com/assets/fixed.js*", "file": "./fixed.js", "contentType": "text/javascript"},
      {"url": "https://example.com/assets/inline.js*", "body": "globalThis.inlineLoaded = true;", "contentType": "text/javascript"},
      {"url": "https://example.com/api/mock*", "body": "{\"ok\":true,\"source\":\"local\"}", "contentType": "application/json"},
      {"url": "https://example.com/data/bytes.bin*", "body": [0, 1, 2, 255], "contentType": "application/octet-stream"}
    ]
  }
}
```

`example.com`是说明用域名，换成业务实际URL。该网站不会自动请求这些示例路径，运行它不能当成本地文件被执行的证明。配套JS分别写入`fixedValue`和`dirValue`，业务页面请求对应资源时才执行。

## local.file：固定URL使用指定文件

这里的`local.file`是数组条目的`file`字段，不是一个名叫`local.file`的JSON键。

```json
{"resources":{"local":[{"url":"https://site.test/assets/sdk.js*","file":"D:/moli/local/sdk-custom.js"}]}}
```

匹配`https://site.test/assets/sdk.js`或带query的地址，返回`D:/moli/local/sdk-custom.js`内容；本地文件名无需和URL相同，不发该资源的网络请求。

- `url`匹配完整URL，`*`是通配符，不是正则。精确URL不带`*`；查询参数也属于URL，末尾`*`同时会匹配其他后缀。
- `file`配置时读入；缺失、无权限、读取失败会报错。文件MIME默认按扩展名推断，可用`contentType`指定。
- `file`和`body`必须二选一。`body`接受UTF-8文本或0–255字节数组；直接body未指定MIME时为`application/octet-stream`。
- 每条规则代表固定本地响应，不是运行JS回调生成响应；目前不提供自定义status/headers字段，不要加入未知字段。

## localDir：同名文件使用目录内容

```json
{"resources":{"localDir":"D:/moli/local-js"}}
```

目录存在如下文件：

```text
D:/moli/local-js/main.js
D:/moli/local-js/theme.css
```

| 请求URL | 实际查找 | 结果 |
| --- | --- | --- |
| `https://site.test/assets/main.js?v=2` | `D:/moli/local-js/main.js` | 命中则本地响应 |
| `https://cdn.test/vendor/main.js` | 同一个`main.js` | 同名也命中 |
| `https://site.test/css/theme.css` | `D:/moli/local-js/theme.css` | 命中则本地响应 |
| `https://site.test/assets/missing.js` | `D:/moli/local-js/missing.js` | 未命中，继续block/type/allow等规则 |

只按URL末尾文件名查目录顶层，忽略query，支持合法的百分号编码文件名；不递归查子目录，不按域名或URL路径建立目录层级。仅对HTTP/HTTPS的GET/HEAD尝试目录响应。不同站点同名资源需要不同正文时，用固定`local`规则区分URL或为Page分别配置目录。

目录必须存在；越界路径、路径穿越及越界symlink拒绝。目录索引启动时建立，正文首次命中在blocking池读入并缓存；已缓存不再读盘。单文件≤8MiB、每缓存实例正文总量≤32MiB，超过限制的正文每次需要读盘。缓存对象clone共享Arc正文，但分别重配可创建多个实例；固定local与响应分配另计，32MiB不是进程总内存上限。未实现并发首次读取合并，同一文件尚未缓存时同时请求可能重复读盘；本轮没有多Page压测数据。

文件名索引和已缓存正文是配置快照。增删改文件后重新配置或新建Page；不能期望文件修改即时热更新。已索引但尚未缓存的文件消失后视为miss，重新执行网络规则。

## 全部resources字段和优先级

| 字段 | 类型/用途 |
| --- | --- |
| `allowUrls` | 字符串数组；空数组不限制，非空限制需要联网的子资源，主文档不受该白名单限制 |
| `blockUrls` | 字符串数组；显式URL拒绝，优先于固定local和目录local |
| `blockTypes` | 字符串数组；屏蔽资源类型，真实local命中可提供正文 |
| `local` | 固定覆盖规则数组，每条`url`加`file`或`body`，可选`contentType` |
| `localDir` | 目录路径；按同名文件响应，不自动下载文件 |
| `cacheDir` | 可选自动网络缓存目录，与localDir不同 |
| `reuseUrls` | 自动缓存复用URL数组；非空时必须配置cacheDir，首次/刷新仍可能联网 |

`blockTypes`支持：`Script`、`Stylesheet`、`Image`、`Font`、`Audio`、`Video`、`Media`、`TextTrack`、`Fetch`、`EventSource`、`XHR`、`Ping`、`CSPViolationReport`、`Dictionary`、`Manifest`、`WebSocket`。`Media`包含Audio和Video。不要添加`Document`等未支持类型。

自动缓存按需追加到同一个`resources`对象：

```json
{"cacheDir":"./http-cache","reuseUrls":["https://cdn.test/vendor/*"]}
```

```text
请求 [前置：配置成功且已安装]
  -> origin/mode/CSP等浏览器安全检查
  -> blockUrls命中：失败出口
  -> 固定local命中：本地响应出口
  -> localDir实际命中：本地响应出口
  -> blockTypes命中：失败出口
  -> allowUrls不允许：失败出口
  -> 自动缓存 / wreq：响应或网络错误出口
```

例如屏蔽`Script`但目录存在`main.js`：`main.js`可本地返回，缺失的JS不联网。若`blockUrls`已经拒绝`main.js`，本地也不返回。该顺序不允许绕过CORS/CSP；跨域Fetch本地响应没有允许头仍可能报CORS错误。自动redirect的URL拒绝已逐跳执行；自动redirect目标重新命中固定/目录local仍是已知限制。

## Rust：当前可运行的无CDP入口

完整现有示例的核心代码如下，URL/配置路径/代理使用命令行参数，代理为空时继承Browser的FetchConfig；默认Browser未配置代理时直连。

```rust
use std::path::Path;
use anyhow::{Context, Result, ensure};
use moli_core::runtime::{Browser, BrowserConfig, PageResourceOptions};

/// 参数为URL、配置路径和可选代理；返回运行结果，文件/配置/导航/求值失败上报；启动时解析文件，Core任务须由LocalSet调度。
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    ensure!(args.len() >= 3, "usage: native_resource_options <url> <options.json> [proxy]");
    let path = Path::new(&args[2]);
    let config: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let resources = PageResourceOptions::from_json(config.get("resources").context("resources object required")?, path.parent().unwrap_or(Path::new(".")))?;
    tokio::task::LocalSet::new().run_until(async {
        let browser = Browser::new(BrowserConfig::default())?;
        let session = browser.session();
        let mut page = session.open_with_options(&args[1], args.get(3).cloned(), resources).await?;
        println!("{}", page.evaluate_runtime_expression_async("JSON.stringify({url:location.href,title:document.title,ready:document.readyState,fixed:globalThis.fixedValue??null,dir:globalThis.dirValue??null})").await?);
        Ok(())
    }).await
}
```

在D:/moli下、已经配置项目Windows x64构建工具链的终端中运行：

```powershell
# 日常已有验证所用profile，无CDP连接。
cargo run --offline --locked --profile quick-dev -p moli-core --example native_resource_options -- "https://example.com/" "D:/moli/Huaibao/resource-options-example/options.json"

# 独立Rust宿主示例仅用于开发验证，不进入release包。
cargo build --offline --locked --profile quick-dev -p moli-core --example native_resource_options
.\target\quick-dev\examples\native_resource_options.exe "https://example.com/" "D:/moli/Huaibao/resource-options-example/options.json" "http://127.0.0.1:7897"
```

项目release入口仅构建共享Core DLL，CLI仅dev可用。上面`cargo build ... --example`是开发用Rust宿主示例，不是release交付物；不将工具链/build-script/test等构建缓存中的可执行文件当作产品EXE。

`baseDir`由Rust调用方传入，不是resources字段。当前示例用配置文件父目录；语言绑定也需要显式传配置基准目录。代理由`open_with_options`独立传入，不是resources字段。Core解析文件包含同步I/O，启动时解析；在长期运行宿主里应把准备工作放blocking池，避免阻塞宿主事件循环。

## quick：复用同一资源配置

quick读取包含endpoint/url/proxy/userAgent/userAgentData/memory/fingerprint/resources的外层配置，[完整quick说明](QUICK_PAGE_EXAMPLE.md)。只替换原配置的`resources`对象即可；如果把上述示例复制到`scripts`目录，必须把`localDir`与`file`改为绝对路径，或相应调整相对路径。

```json
{
  "endpoint": "http://127.0.0.1:9223",
  "url": "https://example.com/",
  "proxy": "http://127.0.0.1:7897",
  "userAgent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/155.0.0.0 Safari/537.36",
  "userAgentData": {"brands":[{"brand":"Chromium","version":"155"}],"mobile":false,"platform":"Windows","uaFullVersion":"155.0.0.0","fullVersionList":[{"brand":"Chromium","version":"155.0.0.0"}]},
  "memory": {"jsHeapSizeLimit":4395630592},
  "fingerprint": {"mode":"full","name":"_main155","cap":"shape","file":"Huaibao/examples/page-fingerprint/profile.json"},
  "timeoutMs": 30000,
  "waitMs": 0,
  "keepOpen": true,
  "traceNetwork": true,
  "resources": {
    "allowUrls": [],
    "blockUrls": ["*://*/ads/*"],
    "blockTypes": ["Image", "Font", "Media"],
    "localDir": "D:/moli/Huaibao/resource-options-example/local",
    "local": [{"url":"https://example.com/assets/fixed.js*","file":"D:/moli/Huaibao/resource-options-example/fixed.js"}]
  }
}
```

把业务 quick 配置传给 `node Huaibao/examples/page-options/quick.mjs <配置文件>`。这里的 profile 文件须在目标机器上存在。Rust 资源宿主示例只读取资源配置。给 Node `newPage()` 传 PageOptions 时，请选择配置手册列出的字段。

## Node构建与文件

Windows x64开发构建：

```powershell
cd D:/moli
cmd /c build-node-windows.bat quick D:/node-22.20.0
```

发布优化构建：

```powershell
cmd /c build-node-windows.bat release D:/node-22.20.0
```

开发Node一键命令构建EXE、Core DLL和huaibao.node，release一键命令默认只构建Core DLL和huaibao.node；任何构建命令都不自动启动服务。第二参数D:/node-22.20.0是构建SDK/源码目录，不是锁定运行时的node.exe；构建需要src/node_api.h和Windows node.lib，可换实际SDK路径或设置NODE_LIB。运行时仍用用户平常的node，已实测Node22.20.0，声明支持22+但未将单版本测试当全部版本保证；发布包不需要Node源码目录。

| 命令 | 本次构建主产物 |
| --- | --- |
| `build-windows.bat` / `quick` / `dev` | quick-dev/moli.exe + huaibao.dll |
| `build-windows.bat quick dll` | quick-dev/huaibao.dll |
| `build-windows.bat quick exe` | quick-dev/moli.exe |
| `build-windows.bat release` / `release dll` | release/huaibao.dll |
| `build-node-windows.bat quick` | 开发EXE + Core DLL + Node插件 |
| `build-node-windows.bat release` | 发布Core DLL + Node插件 |

release不接受exe/all；直接`cargo build --release -p moli`同样由CLI build-script拒绝。发布使用`-p moli-embed`或上述统一入口，避免`--workspace`把开发CLI/工具一起纳入。dev的all/dll/exe选择保留。

Linux对应libhuaibao.so、macOS对应libhuaibao.dylib，Node入口仍为huaibao.node；本轮只有Windows实际证据。Rust会额外生成构建缓存、rlib/import library等辅助文件，发布不要复制整个target目录。旧Windows全debug profile因巨大archive不可链接，dev使用已验证quick-dev优化档。

开发all在一次Cargo调用中构建两个package，统一依赖features减少重复编译；这时DLL可带开发调试adapter依赖，但没有自行启动协议服务。发布dll独立构建不启用这些features。各feature组合有各自缓存，首次构建或切换组合会重编；重复同模式未修改时可复用。多个主产物会增加最终链接，release优化比开发耗时；不保证具体耗时，不会因为调用次数越来越多而必然一直变慢。缓存可占大量磁盘，本轮已实际遇到磁盘不足。

预览目标和Cargo flags，不执行编译：

```powershell
cmd /c build-windows.bat quick all --dry-run
cmd /c build-windows.bat release dll --dry-run
```

开发明确传libraryPath，避免误用旧库。Windows Node开发包使用bindings/node/build；release运行包独立放bindings/node/release，包含构建时生成的index.js、index.d.ts、package.json及build内的huaibao.node/Core DLL。生成器从同一份正常API源码移除dev诊断区域，release包没有runtimeStats方法或RuntimeStats类型。原Rust目录target/quick-dev与target/release继续分开；开发与发布不再覆盖同一份addon/Core。release默认只加载独立包自身build目录的Core，缺库直接传播load错误，不再搜索target/release或quick-dev工作区；显式libraryPath优先于环境变量MOLI_EMBED_LIBRARY，两者均可覆盖默认包内路径。dev入口在未显式覆盖且包内Core不存在时仍按target/release→target/quick-dev回退。不要在同一环境混合使用包内和target两条库路径：有效共享库加载后常驻Node进程，不能切换另一份库，替换DLL前退出Node。生成时优先使用传入SDK目录的node.exe，缺失才使用PATH中的node，这不限制业务运行时的Node路径。Linux/macOS独立addon脚本现支持quick/release目录及相同wrapper生成器，只有Git sh的8项伪编译合同证据，尚未经过对应平台原生编译/运行验收。

Linux发布包的分步构建（需要本机Rust/C++和Node头文件；本轮未做Linux原生运行验收）：

```sh
cargo build --locked --release -p moli-embed
sh bindings/node/build-posix.sh release
cp target/release/libhuaibao.so bindings/node/release/build/
```

macOS同样调用`build-posix.sh release`，最后复制`target/release/libhuaibao.dylib`到同一包内build目录。头文件不在`/usr/include/node`时，通过`NODE_INCLUDE`传入实际目录。独立运行包不保留指向开发源码的npm构建命令；要重新编译时回到源代码目录运行构建脚本。

| Windows构建 | Node入口 | Node包内Core |
|---|---|---|
| quick/dev | bindings/node/index.js | bindings/node/build/huaibao.dll |
| release | bindings/node/release/index.js | bindings/node/release/build/huaibao.dll |

release包可独立使用，无需改运行时API：

```js
import { createBrowser } from './bindings/node/release/index.js';
const browser = await createBrowser();
try {
  const page = await browser.newPage();
  console.log(await page.evaluate('navigator.userAgent'));
} finally {
  await browser.close();
}
```

并发脚本通过已有环境变量明确选择release Core，复用同一份业务配置，不修改用户JSON。以下为包选择方法；S131 新顶层参数需要后续配套 release Core，当前旧 release DLL 不在本轮新合同验收范围内，不能直接把新配置运行失败当性能数据：

```powershell
$env:MOLI_EMBED_LIBRARY = 'D:/moli/bindings/node/release/build/huaibao.dll'
node .\bindings\node\test\concurrent.mjs --concurrency=50
```

若配置显式写了libraryPath，它优先于环境变量；当前示例未写。测dev前清除此变量：`Remove-Item Env:MOLI_EMBED_LIBRARY -ErrorAction SilentlyContinue`，并用新的Node进程。保持并发、UV_THREADPOOL_SIZE、holdMs与profile/resources相同；dev默认all和release默认DLL的feature也有差异，因此这是两种默认产物形态的比较，不只是优化等级的严格A/B。

## Node API与最初完整例子

| 方法 | 含义 |
| --- | --- |
| `createBrowser({libraryPath?})` | 创建独立engine/owner，返回Promise<Browser> |
| `browser.newPage({baseDir?,proxy?,userAgent?,userAgentData?,memory?,resources?,fingerprint?})` | 返回 Promise<Page>，创建独立Page/context，导航前校验并绑定配置 |
| `page.goto(url)` | 等待导航完成，返回`{url:最终URL}`，不接受第二代理参数 |
| `page.evaluate(script)` | 执行同Page realm脚本，等待最终Promise，按值返回 |
| `page.close()` | 幂等关闭，取消本Page等待并排空同Page操作后释放 |
| `browser.close()` | 禁止新提交，等待队列和正常owner退出，幂等关闭 |

保存业务脚本至D:/moli目录（其他位置需调整import路径）：

```js
import { createBrowser } from './bindings/node/index.js';

const browser = await createBrowser({ libraryPath: 'D:/moli/target/quick-dev/huaibao.dll' });
try {
  const page = await browser.newPage({
    baseDir: 'D:/moli/Huaibao/resource-options-example',
    proxy: 'http://127.0.0.1:7897',
    userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/155.0.0.0 Safari/537.36',
    userAgentData: {
      brands: [{brand: 'Chromium', version: '155'}], mobile: false, platform: 'Windows',
      uaFullVersion: '155.0.0.0', fullVersionList: [{brand: 'Chromium', version: '155.0.0.0'}],
      platformVersion: '15.0.0', architecture: 'x86', model: '', bitness: '64', wow64: false, formFactors: ['Desktop'],
    },
    memory: {jsHeapSizeLimit: 4395630592},
    fingerprint: { name: '_main155', cap: 'shape', file: 'Huaibao/examples/page-fingerprint/profile.json' },
    resources: {
      allowUrls: [],
      blockUrls: ['*://*/ads/*'],
      blockTypes: ['Image', 'Font', 'Media'],
      localDir: './local',
      local: [{ url: 'https://example.com/assets/fixed.js*', file: './fixed.js' }]
    }
  });
  await page.goto('https://example.com/');
  const result = await page.evaluate('({title:document.title,ua:navigator.userAgent,languages:navigator.languages})');
  console.log(result);
  await page.close();
} finally {
  await browser.close();
}
```

指纹可用`file`或`profile`对象二选一；必须提供name/cap，不写quick的`mode:'full'`。cap接受shape/perimeterx/kasada/datadome。文件相对baseDir，resources沿用上文合同。proxy为创建时Page专用代理；不填/null继承默认，可能受传输层环境代理影响，不能将null当作强制直连。goto不支持动态切换代理，需要另一代理时创建另一Page。

独立 UA/UAData/堆上限只从 newPage 顶层输入，不从指纹文件读取或兜底。`userAgentData` 至少提供 `brands/mobile/platform`，其余所列高熵字段可省略；给 UAData 必须同时给非空 userAgent，字段类型/非法头字节会令创建 Promise 拒绝。同一 UAData 生成 JS NavigatorUAData 与整组 Client Hints，不另配 raw sec-ch-ua。调用方负责 UA/UAData 版本一致，当前默认wreq TLS/H2 套件为Chrome154，不自动跟 UA 变化。

`memory.jsHeapSizeLimit` 是正 JS 安全整数字节，0、负数、小数、字符串、null 或越界值拒绝；可见 limit 固定而 used/total 真实采样，不调整真实 V8 分配限制。`navigator.deviceMemory` 仍留在 profile，不能把16GiB设备内存当作此处堆上限。未提供这三个顶层字段时采用运行时默认，不让 profile 中旧值隐式恢复。不同 Page 独立，同 Page goto 保留；刷新 profile 不修改独立输入。完整类型与错误边界见 [Node 手册](../bindings/node/README.md)。

`evaluate`参数必须是脚本字符串，不接受Node函数或闭包；可写多语句，连续调用保留同Page词法状态。支持JSON值、undefined、NaN、Infinity、-Infinity、-0、BigInt；特殊值通过独立封套恢复，不会误识别用户对象的kind字段。函数/Symbol、循环或不可按值序列化对象明确失败。JS异常和Promise拒绝转为Node Promise拒绝。

从已有配置文件加载资源时，不要丢掉路径基准：

```js
import { readFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
const file = resolve('Huaibao/resource-options-example/options.json');
const config = JSON.parse(await readFile(file, 'utf8'));
const page = await browser.newPage({ baseDir: dirname(file), resources: config.resources });
```

该片段在已有browser中运行。完整命令行例子见[Node 示例](examples/page-options/node.mjs)。

## Browser、Page与共享资产

一个Browser可创建多个独立Page；同Page操作保序，跨Page使用独立控制通道，可并发推进。各Page的cookie、DOM、JS、配置与资源策略独立。完整调用与关闭顺序见[并行分册](HUAIBAO_PAGE_CONCURRENCY.md)，不要把不同Page共享一个等待队列当作运行合同。

资产缓存复用不可变文件内容，不能据此推断Page共享cookie或JS对象。修改磁盘配置后需要新会话使用新内容时，先`await browser.refreshAssets()`，再创建Page；已有Page保持自己的绑定。字段与边界见[Node绑定手册](../bindings/node/README.md)和[配置手册](MOLI_CONFIGURATION.md)。

结束时先停止订阅/输入操作并处理未决请求，再关闭Page和Browser。单个Page失败不表示其他Page应被关闭；关闭后的旧对象不能继续调用。SDK release不提供开发CPU采样；需要诊断时使用匹配的dev Core和SDK，见[诊断分册](HUAIBAO_DIAGNOSTICS.md)。

## 已验证范围

当前三平台构建与最小SDK烟测以[GitHub构建指南](GITHUB_BUILD.md)及对应Actions结果为准。最小烟测验证加载、创建、计算与关闭；不代替全部Web API、复杂站点或长期并发内存验证。平台/配置没有实测时保留未验证标记。
