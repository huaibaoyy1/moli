# 受校验的外部传输套件

S140当前dev合同已限定验收：真实Core20组、dev协议7组、旧回归和外站观测通过，默认SDK已同步。旧S138 DLL只到148，不能运行本页154或文件入口；最终状态见执行计划（内部历史记录：`PLAN/S-external-emulation.md`）和报告（内部历史记录：`doc/reports/EXTERNAL_EMULATION_20261017.md`）。该配置属于Page创建参数，不是huaibao方法，不进入fingerprint，也不自动修改UA。

## 完整Node例子

文件配置源码见 [Node 外部套件示例](examples/page-options/emulation-file.mjs)，对应配置为 [transport-profile.example.json](examples/page-options/transport-profile.example.json)。从仓库根执行 `node Huaibao/examples/page-options/emulation-file.mjs`。需要匹配的 Node addon/Core 与可访问的示例服务，无代理时可直接运行。

`acceptLanguage`只覆盖网络请求的`Accept-Language`头，不改变`navigator.languages`；省略时继续使用`en-US,en;q=0.9`。

只要选内置154，则改为`emulation: 'chrome_154'`；当前内置46个版本：100、101、104～110、114、116～120、123、124、126～154，均使用完整chrome_前缀，默认154。当前没有内置155。字符串大小写、别名、未知版本或不合法文件引用都会拒绝，newPage返回Promise<Page>，准备失败不会返回半初始化Page。普通goto/reload不切换套件；TLS请求失败与newPage参数错误分别从各自Promise捕获。

## 外部文件格式与默认值

```json
{
  "schemaVersion": 1,
  "base": "chrome_154",
  "tls": {
    "alpnProtocols": ["h2", "http/1.1"],
    "greaseSigalgsEnabled": true
  },
  "http2": {
    "headerTableSize": 65536,
    "settingsOrder": [1, 2, 3, 4, 5, 6, 8, 9],
    "pseudoHeaderOrder": ["method", "authority", "scheme", "path"]
  }
}
```

schemaVersion必填整数且目前只接受1；base必填内置名字。tls/http2可省略，内部字段也可省略，省略表示保留基础套件。显式null、未知字段、重复JSON字段均拒绝。示例覆盖与当前基础值相同，不等于所有自定义值都能代表原生Chrome154；自行修改参数会改变指纹。

Page的emulation只接受内置字符串、null或严格`{file:string}`；文件内容不能直接作为Page参数对象，file引用也不接受其他键。文件相对baseDir解析（缺省Node工作目录），最多1MiB，必须是普通UTF-8 JSON文件。读取也限制MAX+1字节，防止文件检查后变大。缺文件、目录、坏JSON、超长、非法字段或模式校验错误均报错，不缓存失败的解析结果。已解析的有效快照属于资产代际，网络失败不会自动触发重新读盘。

## TLS覆盖

| 字段 | 输入及约束 | 效果与边界 |
| --- | --- | --- |
| cipherList | 批准的IANA名称，以冒号分隔，非空不重复，最多8192字节 | 不接受ALL等通配表达式/未知项，避免后端静默应用部分列表 |
| preserveTls13CipherList | boolean | 有TLS1.3且设置cipherList时必须true，并至少给一个TLS1.3 cipher；纯TLS1.3列表还必须显式minTlsVersion=1.3，否则拒绝 |
| curvesList | X25519MLKEM768、X25519Kyber768Draft00、X25519、P-256、P-384、P-521的冒号列表 | 非空、无重复；仅为当前批准能力，不自动实现新算法 |
| sigalgsList | 批准签名算法冒号列表 | 支持当前标准8项与mldsa44/65/87；不接受任意数字或未知名字 |
| alpnProtocols | h2/http/1.1的非空唯一数组，最多2项 | 不支持以h3值假装实现QUIC |
| minTlsVersion/maxTlsVersion | 字符串1.2或1.3，min<=max | 省略保留base；校验时有效缺省范围1.2..1.3 |
| greaseEnabled | boolean | 覆盖底层一般GREASE开关 |
| greaseSigalgsEnabled | boolean | 覆盖签名算法GREASE，不把固定GREASE数字硬编码为每次相同 |
| permuteExtensions | boolean | 底层扩展排列策略；不支持编写任意未知扩展实现 |
| extensionPermutation | u16数组 | 固定所列扩展前缀；当前Moli依赖实现会随机排列未列出的后缀，即使`permuteExtensions=false`。因此仅配置截图中的17项仍不保证完整顺序固定；GREASE与`pre_shared_key(41)`另有底层动态处理 |
| enableEchGrease | boolean | ECH GREASE开关，不是配置真实ECH服务端密钥 |
| alpsUseNewCodepoint | boolean | 选择当前底层ALPS代码点 |
| trustAnchors | u8数组，最多16KiB | 已编码的非空ID列表，每项u8长度+原字节；[]明确发送空扩展，省略保留base；为其他ClientHello扩展留空间，不修改证书信任根 |

cipherList批准集合为TLS_AES_128_GCM_SHA256、TLS_AES_256_GCM_SHA384、TLS_CHACHA20_POLY1305_SHA256，以及当前Chrome预设的ECDHE/RSA AES-GCM、AES-CBC、CHACHA20-POLY1305共15项，完整集合与格式可核[src validation.rs](../moli-browser-profile/src/transport_emulation/validation.rs)。不是BoringSSL任意cipher表达式接口。

例如要改变TLS1.3 cipher顺序：

```json
{
  "schemaVersion": 1,
  "base": "chrome_154",
  "tls": {
    "cipherList": "TLS_AES_256_GCM_SHA384:TLS_AES_128_GCM_SHA256:TLS_CHACHA20_POLY1305_SHA256:TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256",
    "preserveTls13CipherList": true
  }
}
```

sigalgsList除三种mldsa外，批准ecdsa_secp256r1_sha256、rsa_pss_rsae_sha256、rsa_pkcs1_sha256、ecdsa_secp384r1_sha384、rsa_pss_rsae_sha384、rsa_pkcs1_sha384、rsa_pss_rsae_sha512、rsa_pkcs1_sha512。批准的名称仍须由固定后端成功构建；底层初始化或网络协商错误不会被标成成功，也不会关闭证书验证。纯TLS1.3列表在内部parser需要一个占位项，但min1.3时原生握手不会编码或协商该TLS1.2项，仍按实际wire检查完整cipher向量。

## HTTP/2覆盖

| 字段 | 输入及约束 |
| --- | --- |
| headerTableSize | u32，0..16MiB |
| initialWindowSize | u32，0..2147483647 |
| initialConnectionWindowSize | u32，65535..2147483647 |
| maxConcurrentStreams | u32，0..1000000 |
| maxFrameSize | u32，16384..16777215 |
| maxHeaderListSize | u32，0..64MiB |
| enablePush | boolean |
| settingsOrder | 1/2/3/4/5/6/8/9全部各一次的8项排列；只有配置的setting值实际发送 |
| pseudoHeaderOrder | method/authority/scheme/path全部各一次的4项排列 |

`pseudoHeaderOrder`只控制HTTP/2的`:method`等伪头，不控制普通请求头。普通头顺序由请求类型决定：导航、子资源、媒体、EventSource、Worker 主脚本和 CORS 预检各用一张按 Chrome 154 实测的顺序表。页面自定义头集中放在 `sec-ch-ua` 附近，彼此保持调用顺序；真 Chrome 会按头名散列把它们穿插开，这一点未还原。

各协议的写法不同：HTTP/2 头名全小写，`Priority` 按资源类型取值（导航 `u=0, i`、样式 `u=0`、阻塞脚本 `u=1`、文档内图片 `u=2, i`、Fetch/XHR `u=1, i`，`async`/`defer` 脚本不发）；HTTP/1.1 以 `Host`、`Connection: keep-alive` 开头，头名大小写同 Chrome，不发 `Priority`。

默认不发 `DNT`。只有 `fingerprint.profile.navigator.doNotTrack` 为字符串 `"1"` 时，请求才带 `DNT: 1`。

当通过CDP执行`Network.setCacheDisabled({cacheDisabled:true})`时，导航和浏览器子资源请求会进入无缓存路径：Moli会补`Pragma: no-cache`与`Cache-Control: no-cache`；导航Priority为`u=0, i`，Fetch/XHR Priority为`u=1, i`；顶层无来源导航不生成`Referer`，有initiator的Fetch保留来源页Referer。`cdp.mjs`会在创建页面后启用Network并设置该缓存状态。

从base现有Options覆盖单字段，不重建一套默认Options。若宿主低层另有显式全局http2_max_concurrent_streams，该全局值保持既有优先级，仅覆盖同名项；普通Node Page缺省没有此全局覆盖。Client不在Page owner启动时预建；首次真实请求由client_for构建并正常返回TLS/CA初始化错误，不经过旧expect中止进程。旧identity/host-resolve配置构造边界未借本轮扩改。HTTP1/显式HostResolve特例沿既有临时Client路径，不把它们称为缓存复用命中。

## 文件缓存、刷新与关闭

```text
newPage[依赖Browser]
 -> Rust blocking准备: 固定AssetStore代际 -> 路径查已解析缓存
      +-> 命中: 共享只读快照，不stat/重读正文
      +-> 未命中: 限长读取 -> 严格解析/校验 -> 冻结快照[失败不缓存解析]
 -> Page/iframe/专用Worker请求使用同一套件数据
 -> 常规Client缓存按完整配置内容隔离[预计算hash+完整Eq防碰撞]
 -> close释放owner持有的运行状态[不承诺RSS瞬间归零]

修改套件文件 -> await browser.refreshAssets()[依赖宿主写文件完成]
 -> 新newPage读取新代际；已有Page保持旧快照
```

刷新示例（先手动修改文件，再运行对应两行）：

```js
await browser.refreshAssets();
const next = await browser.newPage({emulation: {file: './Huaibao/examples/page-options/transport-profile.example.json'}});
// 既有page保持原配置；next使用刷新后的文件。使用后await next.close()。
```

同一DLL的Browser共用当前资产代际；并发刷新和创建须先await刷新再创建。配置数据不包含Page/V8句柄；请求路径不读文件，hash不逐次遍历大配置。单transport常规缓存最多64组FIFO，淘汰只移除缓存引用，不中止正在使用Client的请求；活跃请求仍自行持资源，不能把缓存上限当瞬时活跃连接总上限。没有进程永久强引用Client，也不合并Cookie owner。

dev quick配置也可以用`"emulation":{"file":"./transport-profile.example.json"}`，路径相对该quick配置文件，由quick仅转为绝对路径后传Rust。原始CDP相对路径则基于Moli服务cwd；文件准备在actor外blocking任务，完成后重查Context存在再原子应用。非法参数/文件不会覆盖既有默认，Context销毁后迟到结果不应用。当前dev没有新增资产刷新CDP方法，重新使用已缓存同路径会保持旧代际；可重启服务或使用新文件路径，Node用已有refreshAssets。

## 升级与能力边界

已发布util0.2.0只有到149；本轮固定util5715529、wreqcd76bcd、btls三包609f955的完整Git提交，开启prefix-symbols以隔离Windows上的BoringSSL与现有AWS-LC，依赖图以Cargo.lock为准，不浮动追main。开启emulation-chromium-pki以发送154排序的真实trust IDs，默认根证书来源改为匹配Chromium Root Store；显式ca_cert及SSL_CERT_FILE/DIR优先，证书校验保持。Root store改变与仅请求头改UA是不同事情。原生构建需要当前已有Go工具来生成隔离符号表，运行已编译DLL不需要Go；不要关闭prefix-symbols来省略构建步骤。

将来Chrome更新、且差异均能由本后端和schema表达时，更新文件并刷新新Page即可，不需要因这份数据更新替换DLL。如果新算法/扩展/协议状态机尚不支持，需要先升级原生后端；未知字段或schemaVersion=2不会被悄悄忽略。文件名写155不代表已经取得155能力，base仍必须是当前内置名字，目标特征必须有真实采样/验证。[wreq-util上游固定源码](https://github.com/0x676e67/wreq-util/tree/5715529002738f46eea86a7271f918f9374d3582)。

本轮不实现任意扩展二进制、QUIC、verify=false、自动下载/热替换运行中的TLS身份，不切Cronet。实际新Core、HTTP/2及CDP证据与未验证项以报告为准；工具自检、服务端peet观测和实时浏览器oracle分列。
