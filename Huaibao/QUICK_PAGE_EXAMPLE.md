# quick版本：代理、原生指纹与Rust资源策略

日常先用 [开发版 EXE 本地示例](examples/README.md#开发版-exe-配置)。如需复验现有协议入口，使用 [quick.mjs](examples/page-options/quick.mjs) 与 [本地配置](examples/page-options/quick-local.json)。原自定义配置也已移到 [示例目录](examples/page-options/quick-page-options.example.json)，运行它前需准备其中声明的外部页面和本机资产。

release/未来跨语言入口、完整资源JSON及配套本地文件见 [RELEASE_RESOURCE_USAGE.md](RELEASE_RESOURCE_USAGE.md)。release CLI不等于Node原生模块；当前内嵌入口包括Rust Core与Node原生绑定；使用对应构建产物，不能把已有release包当成已支持本轮新字段。

## 启动 Moli

~~~powershell
cmd /c .\build-windows.bat quick exe
Start-Process -WindowStyle Hidden -FilePath .\target\quick-dev\moli.exe -ArgumentList @(
  "serve", "--host", "127.0.0.1", "--port", "9223"
)
~~~

在另一终端启动测试页面 `python -m http.server 8768 --bind 127.0.0.1 --directory Huaibao/examples/page-options/fixtures`，然后运行示例：

~~~powershell
node .\Huaibao\examples\page-options\quick.mjs
~~~

本地示例输出本地测试页的 URL 和页面结果，结束时关闭 Context。若业务调试设置 `keepOpen: true`，按 Ctrl+C 清理。完成后停止自己的测试 HTTP 和 Moli 服务。

连接断开或协议命令失败会退出保持模式并清理；`Page.navigate 超时`不代表资源仍能继续加载。若 `/json/version` 正常而 `/json/list` 也不响应，检查服务端CDP/Fetch导航调度日志。经典阻塞脚本的相关回归入口是 `node scripts/quick-page-resource-regression.mjs http://127.0.0.1:9341`（先启动独立Moli服务）；不要通过反复启动quick脚本叠加已卡住的Context。

配置中的 proxy 是 BrowserContext 级代理；也可以把 --http-proxy 放到 serve 命令，使所有 Context 共用代理。

resources在Core Rust解析并由共享请求层执行。quick的扩展命令只转配置，不在Node/CDP匹配规则；release的Rust Page/Session使用同一PageResourceOptions。

优先级：

~~~text
blockUrls -> 固定local -> localDir真实命中 -> blockTypes -> allowUrls -> cache/wreq
~~~

固定local命中后返回指定内容/文件，localDir按请求URL末尾文件名找目录顶层文件（忽略query），真实命中才返回本地正文；目录未命中按type/allow等规则决定是否联网。allowUrls只限制子资源，主文档不受它限制。显式URL屏蔽最高，Media包括Audio/Video。

~~~json
{
  "resources": {
    "blockUrls": ["*://*/ads/*"],
    "blockTypes": ["Image", "Font", "Stylesheet", "Media"],
    "allowUrls": [],
    "localDir": "D:/moli/local-js",
    "local": [
      {"url": "https://example.com/fixed.js", "file": "../local/fixed.js"},
      {"url": "https://example.com/inline.js", "contentType": "application/javascript", "body": "globalThis.localLoaded=true;"}
    ]
  }
}
~~~

localDir与local均可单独使用；这是资源字段片段，合并到现有配置。相对file/localDir以配置文件目录为基准。目录必须存在；固定文件缺失报错，不用空200替代。目录名索引及已缓存正文为配置快照，修改后重新配置或新建Page；单文件不超过8MiB才缓存，总正文缓存上限32MiB，大文件仍物化读取。

cacheDir/reuseUrls是另一个已有自动缓存功能，首次仍可能联网，不等于localDir。localDir不会自动下载写入文件。CSP/CORS校验保留，跨域Fetch本地响应缺少允许头时仍可报CORS错误，但不会先发OPTIONS或实际网络请求。

## 独立身份、堆上限与指纹

`userAgent`、`userAgentData`、`memory`、`proxy`、`resources`、`fingerprint` 是同级配置。无须提供profile也能设置身份和堆上限；profile里的旧UA、UAData、performance.memory.jsHeapSizeLimit字段不再生效，也不会作为默认值回退。`navigator.deviceMemory`仍由profile决定。

~~~json
{
  "proxy": null,
  "userAgent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/155.0.0.0 Safari/537.36",
  "userAgentData": {
    "brands": [{"brand": "Chromium", "version": "155"}],
    "mobile": false,
    "platform": "Windows",
    "uaFullVersion": "155.0.0.0",
    "fullVersionList": [{"brand": "Chromium", "version": "155.0.0.0"}],
    "architecture": "x86",
    "bitness": "64",
    "platformVersion": "19.0.0",
    "model": ""
  },
  "memory": {"jsHeapSizeLimit": 4294967296},
  "fingerprint": {"mode": "full", "name": "example", "cap": "shape", "file": "./profile.json"}
}
~~~

`userAgentData`至少提供brands、mobile和platform；提供它时必须同时提供非空userAgent。高熵字段使用JS名称，如uaFullVersion、fullVersionList；Rust将同一份身份用于Navigator与HTTP Client Hints，不单独配置原始sec-ch-ua。UA和版本之间的一致性由调用者负责；wreq默认TLS/H2套件为Chrome154，不随这些字段切换。

`memory.jsHeapSizeLimit`为正JS安全整数字节，只控制performance.memory与console.memory可见上限；usedJSHeapSize、totalJSHeapSize仍为真实V8采样，也不改变V8实际分配限制。参数类型错误、零、负数、小数或超出安全整数时返回错误。

quick在导航前调用`Emulation.setHuaibaoPageOptions`，参数形状为`{browserContextId,userAgent?,userAgentData?,memory?,fingerprint?:{name,cap,profile}}`。这是dev传输适配；release直接使用Core/Node Page options，不依赖CDP。原`Emulation.setHuaibaoFingerprintProfile`入口已删除。

该命令校验全部输入后原子替换指定BrowserContext未来文档配置，其他Context不受影响；已有Document不热更新，修改后重新导航。profile语言/平台偏好仍保留，先形成基础身份，再应用独立UA/UAData。清除配置可发送仅含browserContextId的对象，随后新导航恢复默认。

`fingerprint.mode=full`时，Canvas、WebGL、Audio、Video、matchMedia、FeaturePolicy等新文档读取profile。`emulation-only`只应用hardwareConcurrency、maxTouchPoints、viewport/DPR/screen和语言/平台偏好；UA、UAData与堆上限始终从顶层读取。脚本不注入或替换标准JS方法。Worker/iframe跨Realm以及HTTP Client Hints应以本轮实际回归证据为准，文档示例本身不算验收。

## 代理认证

密码不要写进 JSON：

~~~powershell
$env:MOLI_PROXY_USER = "proxy-user"
$env:MOLI_PROXY_PASSWORD = "proxy-password"
~~~

配置 proxyAuth.usernameEnv/passwordEnv，脚本会通过 Fetch authRequired 响应代理认证。

## CLI 单次请求

从 [本地页面与完整 EXE 示例](examples/README.md#开发版-exe-配置) 开始可运行不依赖外部网络的版本。下面的代理例需要该地址上已有代理服务。

~~~powershell
.\target\quick-dev\moli.exe fetch `
  --http-proxy "http://127.0.0.1:7897" `
  --http-no-proxy "localhost,127.0.0.1" `
  --header "Accept-Language: zh-CN" `
  --eval "({url: location.href, ua: navigator.userAgent})" `
  "https://example.com/"
~~~

CLI fetch 支持代理和资源族开关，但不支持整份 Huaibao profile 注入或 CDP Fetch 事件拦截。

## Rust 内嵌入口

Rust宿主使用Browser::fetch_with_options或Session::open_with_options传入PageResourceOptions和单Page代理，不需要CDP。共享JSON入口也在Core：

~~~rust
use moli_core::runtime::PageResourceOptions;

let config = serde_json::json!({
    "blockTypes": ["Image", "Font", "Stylesheet", "Media"],
    "localDir": "D:/moli/local-js",
    "local": [{"url": "https://example.com/fixed.js", "file": "fixed.js"}]
});
let resources = PageResourceOptions::from_json(&config, "D:/moli/config")?;
let page = session.open_with_options("https://example.com/", Some("http://127.0.0.1:7897".into()), resources).await?;
~~~

以上在已有异步Rust宿主及session中调用，Core解析文件时有同步I/O，启动准备或blocking线程调用；NavigationEngine宿主也可调用set_page_resource_options。release构建无需启用protocol-server。

完整不含CDP的宿主入口见 [native_resource_options.rs](examples/page-options/native_resource_options.rs)，读取现有配置中的resources对象；此示例只演示资源/代理，不自动迁移其余quick指纹字段。

~~~powershell
cargo run --offline --locked --profile quick-dev -p moli-core --example native_resource_options -- "https://example.com/" ".\Huaibao\examples\page-options\quick-page-options.example.json"
~~~

## 自检

~~~powershell
node .\scripts\quick-page.mjs --self-test
~~~

脚本自检验证连接关闭及独立配置透传的7条断言，资源匹配不在JS重复实现。请求计数回归入口 `node scripts/quick-page-resource-policy-regression.mjs http://127.0.0.1:9341`，被测服务建议 `moli.exe serve --port 9341 --resource`，以HTTP实收请求验证block/local未联网。当前自动redirect每跳URL block受控；自动跳转目标再次查local尚未覆盖，不能宣称全部redirect本地替换。

## 20261016 配置迁移记录

状态：新quick限定合同已验收。调用、资源/profile回归与完整JSON示例已迁到独立Page参数；旧profile身份来源和旧扩展命令已移除。真实Core/dev115项、profile82项、资源14组及导航12组通过，见报告（内部历史记录：`doc/reports/PAGE_OPTIONS_20261016.md`）；CDP字段反序列化失败按现有合同返回InvalidParams，语义校验保留具体原因。release未重编，不把本次quick作为release新合同证据。
