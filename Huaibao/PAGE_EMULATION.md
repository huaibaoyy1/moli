# Page传输套件与后续更新

S140当前dev已验收受校验外部文件与46种内置套件（最高Chrome154），真实20组、dev7组及旧回归通过，默认SDK已同步。旧S138的40配置/18握手结果仅属历史，不证明新依赖通过。当前执行计划（内部历史记录：`PLAN/S-external-emulation.md`）、报告（内部历史记录：`doc/reports/EXTERNAL_EMULATION_20261017.md`）及[外部文件完整手册](EXTERNAL_EMULATION.md)记录当前状态；旧证据见S138报告（内部历史记录：`doc/reports/PAGE_EMULATION_20261017.md`）。

## Page级选择

内置套件完整代码见 [Node 内置套件示例](examples/page-options/emulation-builtin.mjs)，从仓库根运行 `node Huaibao/examples/page-options/emulation-builtin.mjs`。示例访问外部检测服务，按实际环境填写代理或删除 proxy 字段，finally 会关闭 Browser。

| 字段/行为 | 当前合同 |
| --- | --- |
| emulation | 内置字符串或严格`{file:string}`，省略/null选择chrome_154；不随UA推断 |
| 支持集合 | chrome_100、101、104～110、114、116～120、123、124、126～154，均需完整chrome_前缀，共46个 |
| 错误 | 未支持版本、别名、数字、布尔、数组及非file对象拒绝；文件严格校验，失败不返回半初始化Page；155仍拒绝 |
| 返回 | newPage仍为Promise<Page>；成功后使用goto/evaluate/close，没有新的JS标准属性或huaibao控制方法 |
| 范围 | HTTP(S)实际请求的TLS/H2套件；创建后固定，导航/资源/iframe/专用Worker沿原生身份快照继承；不宣称共享Worker或ServiceWorker全部切换 |
| WebSocket | `wss://`使用同一套件的TLS，只发HTTP/1.1，并像Chrome一样不带ALPS扩展（17613） |
| UA/UAData | 独立顶层参数决定真实头及Navigator；套件headers(false)，不能覆盖用户传入值，也不从fingerprint读取 |
| 连接 | 同一transport内按完整套件内容隔离Client与TLS会话；按需建立，常规缓存最多64组FIFO；不预建全部套件、不使用进程永久全局池 |
| 旧特例 | 显式HostResolve或HTTP1Only原本按请求构建临时Client，仍保持该行为并应用选中套件；未借本轮重构DNS池 |
| 回收 | Client组随拥有它的transport/runtime释放；pool可在该runtime生命周期内保留空闲连接，不承诺Page关闭瞬间RSS归零 |

dev quick脚本配置根同级增加`"emulation":"chrome_154"`或`"emulation":{"file":"./transport-profile.example.json"}`，通过已有Emulation.setHuaibaoPageOptions设置指定Context未来文档；文件路径相对quick配置文件，Rust异步准备。release Node/其他语言沿Core JSON入口，核心实现不依赖CDP。两个入口均需配套二进制，本轮不重编或替换用户release。

Rust宿主使用`PageEnvironmentOptions { emulation: Some(ChromeEmulation::Chrome154.into()), ..Default::default() }`交给EmbeddedPage::new的environment参数；类型从moli_browser_profile导入。外部源先在blocking准备中解析为TransportEmulation。低层Request::with_emulation接受内置枚举或冻结配置；显式请求选择优先于其身份/config。身份快照复用既有导航/Worker路径，不在Navigator或UAData增加可见字段。

## Rust升级与固定版本

本次用户已把全局stable升级为1.99.1；项目原rust-toolchain仍固定1.96.1，已按用户明确选择同步为1.99.1并安装精确工具链。以后升级可执行：

```powershell
rustup update stable
rustup run stable rustc --version
rustup toolchain install 1.99.1 --profile minimal
Set-Content -LiteralPath .\rust-toolchain -Value '1.99.1' -Encoding ascii
rustup show active-toolchain
rustc --version
```

上面1.99.1是本次固定版本；以后替换成实际选定并验证的版本，不把stable浮动别名当可重复构建记录。用户机器全局升级与项目生效是两件事。不同rustc会重编相关依赖，这是正常失效；不cargo clean。只更新工具链不等于更新wreq套件；S140固定Git util5715529/wreqcd76bcd/btls609f955，完整提交以Cargo.lock及专项手册为准。[Rustup官方说明](https://rust-lang.github.io/rustup/basics.html)。

## 通过配置跟进Chrome

S140实现固定基础套件+后端支持的TLS/H2覆盖，创建Page前一次限长读取、严格校验和缓存，以预计算hash及完整Eq区分连接池；同代际路径共享只读数据，已有Page保留旧快照。Node的browser.refreshAssets仅影响之后新建Page，不在同一连接热切身份。未知字段/算法/schema明确报错。

入口为`emulation: {file: './Huaibao/examples/page-options/transport-profile.example.json'}`，文件包含schemaVersion=1、base内置套件和13TLS/9H2批准字段，最大1MiB。完整参数、返回值、错误、刷新、Node/dev例子见[外部套件手册](EXTERNAL_EMULATION.md)。文件名可自定，但不能以命名宣称目标版本已通过；不直接接受任意Peet JSON。

```text
新Chrome稳定版本发布
 -> 同平台/渠道/代理路径下采集多次握手与H2[前置:可用真实浏览器oracle]
 -> 对照已支持的算法/扩展/参数[依赖采集]
      +-> 后端已能表达 -> 更新外部配置 -> 实测 -> 发布配置[无需替换Core]
      +-> 后端缺能力 -> 更新wreq/btls或最小原生补丁 -> 构建回归 -> 新Core+配置
 -> 新Page绑定固定版本[依赖实测，失败保留旧验收版本]
```

配置适合cipher/group/signature列表、开关和H2参数等已有能力；它不能凭一个未知数字实现新密码算法、扩展编码、GREASE生成规则或新的协议状态机。不承诺每次Chrome升级都只换JSON，也不为了更新UA版本就把旧套件重命名为新版本。[上游套件源码](https://github.com/0x676e67/wreq-util/blob/main/src/emulate/profile/chrome.rs)。

## peet观测与cyCronet结论

[tls.peet.ws/api/all](https://tls.peet.ws/api/all)可以观察服务端收到的cipher、扩展、groups、sigalgs、ALPN、JA3/JA4、PeetPrint以及H2 SETTINGS/窗口/伪头顺序。应保留完整JSON与浏览器版本、渠道、平台、采集时间、代理路径；只看hash不足以复原完整配置，部分相邻版本共享参数，随机GREASE/扩展排列也不应硬编码。HTTP代理若做TLS终止，观察到的是代理对外的握手；普通CONNECT隧道需要与此区别。

读取网页的工具请求不属于Moli或浏览器oracle。ClientHello采样、成功TLS/H2帧、外站peet和真实Chrome对照分别记录，不能互相替代。

cyCronet基于Chromium Cronet，提供JSON套件和Rust/FFI包装，思路可参考。但其当前JSON已有chrome_152，README部分片段仍写144，应以代码/补丁为准；它自己的152导出明确需要Chromium的trust_anchors支持和BoringSSL的GREASE sigalg补丁，补丁未打时不是改JSON就能成功。[152补丁说明](https://github.com/2833844911/cyCronet/blob/main/cycronet-build/export_152_0_1_tls_signature/README.md)、[套件JSON](https://github.com/2833844911/cyCronet/blob/main/cycronet-build/python/cycronet/tls_profiles.json)。

本轮决定继续wreq，不引入Cronet第二套网络栈。替换还要重新处理原生库构建/分发、异步回调、Cookie/DNS/代理、取消/流式/接管以及owner释放；现有实现启用Cronet cookie store，也不能直接替代Moli唯一Cookie owner。未运行cyCronet，未测其Windows性能/内存，不采信“完全一致/无法检测”的宣传作为验收。[Rust包装](https://github.com/2833844911/cyCronet/blob/main/cycronet-build/src/cronet.rs)。
