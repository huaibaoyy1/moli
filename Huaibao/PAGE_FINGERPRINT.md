# Page 指纹配置与字段清单

`PageOptions.fingerprint` 配在创建 Page 的参数中。内联时 `fingerprint.profile` 是对象，语音数组放在 `fingerprint.profile.speechSynthesis.voices`。使用 `fingerprint.file` 时，文件根就是 `profile` 对象，语音数组写在文件根下的 `speechSynthesis.voices`。两种方式都在创建 Page 前由 Rust 读取。 [配置入口与其他 PageOptions](MOLI_CONFIGURATION.md#配置放在哪里)

```json
{
  "fingerprint": {
    "name": "local-voice-fixture",
    "cap": "shape",
    "mode": "full",
    "profile": {
      "speechSynthesis": {
        "voices": [
          { "voiceURI": "urn:moli:fixture:voice", "name": "Moli Fixture Voice", "lang": "zh-CN", "localService": true, "default": true }
        ]
      }
    }
  }
}
```

使用现有 JSON 文件时，创建参数改用下面的写法。`baseDir` 为 `.` 时，从仓库根运行。文件里只放分区对象，`name`、`cap` 和 `mode` 留在 PageOptions 中。 [创建参数文件](examples/page-fingerprint/options.json) · [指纹数据文件](examples/page-fingerprint/profile.json)

```json
{
  "baseDir": ".",
  "fingerprint": {
    "name": "local-voice-fixture",
    "cap": "shape",
    "mode": "full",
    "file": "Huaibao/examples/page-fingerprint/profile.json"
  }
}
```

## 读取规则

| 输入 | 解析与生效 |
| --- | --- |
| `name` | 必填、非空字符串，供资产识别和诊断。 |
| `cap` | 必填枚举，接受 `shape`、`perimeterx`、`kasada`、`datadome`。选择数据分支。 |
| `mode` | 省略为 `full`，使用已接入的分区。`emulation-only` 只保留语言、平台、CPU 核数、触点数与基础视口。语音等其他分区会被裁掉。显式 `null` 或未知模式会报错。 |
| `file` / `profile` | 两者严格二选一。`file` 是相对 `baseDir` 或绝对路径，文件内容须为 JSON 对象。`profile` 是内联 JSON 对象。文件读取失败、两者同时提供或两者都省略时，创建失败。 |

Rust 在每个分区的直接字段上选择 `cap`。例如 `navigator.languages` 可直接写 `["zh-CN"]`，也可写 `{"shape":["zh-CN"]}`。选择 `shape` 时，两种写法等价。分支对象缺少当前 `cap` 时，对应字段会被省略。选择只发生在分区的直接字段，动态表内部的任意对象不会递归按 `cap` 展开。 [分支选择实现](../moli-browser-profile/src/fingerprint.rs)

```text
PageOptions -> Rust 读取并选择 cap/mode -> 新 Page 绑定 Realm 快照 -> 原生 API 按字段读取
                  └-> 读取或校验失败 -> 创建报错，可修正输入后重试
```

指纹分区是开放数据对象，具体值由各 API 消费点检查。格式正确的 JSON 可以包含当前没有读取点的字段。主文档、派生 iframe、弹窗和 Dedicated Worker 按各自创建链路接收配置快照，具体值还取决于该 Realm 是否安装了对应 API。Shared Worker 和 Service Worker 按自己的创建链路运行，既有实例不会被后连接 Page 的指纹配置覆盖。顶层 Window 与 iframe 的视口来源也可能不同。文件资产刷新后重新创建 Page 才会用新快照。 [Realm 快照](../moli-renderer-v8/src/fingerprint_profile.rs) · [Worker 启动](../moli-renderer-v8/src/worker/thread/bootstrap.rs) · [模式与缓存](MOLI_CONFIGURATION.md#指纹模式与缓存)

`emulation-only` 同时提供 `screen.innerWidth` 和 `screen.innerHeight` 时才尝试创建基础视口。尺寸按 `0..10000000` 的整数校验，任何一个内部尺寸为 `0` 都跳过视口覆盖。硬件屏幕的 `width` 或 `height` 缺失或为 `0` 时使用整对默认值。`devicePixelRatio` 省略取 `1`、传 `0` 取原生默认，负数或类型错误会拒绝创建。 [基础视口解析](../moli-browser-profile/src/page_fingerprint.rs)

## 当前原生消费点

下表的路径均相对于 `fingerprint.profile`，也相对于独立 profile 文件的根。除注明的基础字段外，使用 `full`。示例中的值是本地 fixture 数据。

| 路径 | 读取位置与值类型 | 缺省与范围 |
| --- | --- | --- |
| `navigator.language`、`navigator.languages`、`navigator.platform` | 字符串、字符串数组、字符串。用于 Navigator，语言偏好也能参与默认请求语言。 | 非空语言数组优先用于请求语言偏好，缺失时使用语言单值或基础环境。顶层 `acceptLanguage` 可独立显式设置。 |
| `navigator.hardwareConcurrency`、`navigator.deviceMemory` | 非负有限数字，分别表示核数和设备内存。`emulation-only` 要求核数为正 `uint32`，裁掉 `deviceMemory`。 | 省略时走运行时默认。Window 和 Dedicated Worker 的 Navigator 都有读取点。 |
| `navigator.doNotTrack`、`navigator.maxTouchPoints` | `doNotTrack` 接受字符串或显式 `null`，值为 `"1"` 时请求同时带 `DNT: 1`；`maxTouchPoints` 接受非负 `uint32`。`emulation-only` 的触点数为 `0..16`。 | 缺失或非法内层值走原生回退。这两项不用于 WorkerNavigator。 |
| `screen.innerWidth`、`screen.innerHeight`、`screen.outerWidth`、`screen.outerHeight`、`screen.devicePixelRatio` | 供 Window getter 使用，输入为有限非负数字。 | iframe 的内部宽高由 frame 视口提供。`full` 模式下布局视口与 `innerWidth`、`innerHeight` 取同一组值；`emulation-only` 用一对正的内部宽高创建基础视口，并读取基础屏幕尺寸及 DPR。 |
| `screen.width`、`screen.height`、`screen.availWidth`、`screen.availHeight`、`screen.availLeft`、`screen.availTop`、`screen.colorDepth`、`screen.pixelDepth`、`screen.orientationAngle` | `Screen` 的尺寸、可用区域、颜色深度、像素深度及 `orientation.angle`，写数值。 | 省略时从视口或默认屏幕读取。`orientation.type` 由原生实现提供。 |
| `connection.type`、`connection.effectiveType`、`connection.downlinkMax`、`connection.downlink`、`connection.rtt` | `navigator.connection` 的两个字符串和三个数值字段。下行速率单位为 Mbps，往返时间单位为毫秒。当前读取点直接转换 JSON 值，应使用属性原本的类型。 | `effectiveType`、`downlink`、`rtt` 默认为 `"4g"`、`10`、`50`；`type` 与 `downlinkMax` 在 Chrome 桌面版不存在，只有配置了才会出现在 `NetworkInformation.prototype` 上，模拟移动端时再填。显式 `null` 会进入对应槽。`saveData` 由独立 Navigator 覆盖或默认值决定。 |
| `speechSynthesis.voices[]` | `speechSynthesis.getVoices()`，每项为对象。`voiceURI`、`name`、`lang` 是字符串，`localService`、`default` 是布尔值。 | 无有效数组配置时默认Huihui/Kangkang/Yaoyao三条中文voice，见下方；显式数组覆盖，空数组仍为空。成员缺失或类型不符仍用空字符串/false，非对象项跳过。 |
| `performance.serverTiming` | `PerformanceResourceTiming.serverTiming` 的一条可见记录。`name`、`description` 为字符串，`duration` 为数值。 | 无对象时返回空数组。对象成员的实现缺省为 `"timings"`、空字符串和 `0`。真实 HTTP 响应头与导航响应时序不经过这条读取点。 |
| `matchMedia` | 查询字符串到布尔值的映射，供 `MediaQueryList.matches` 和状态比较读取。 | 先查原查询，再查规范化查询。缺失或非布尔值由视口和媒体设置计算。 |
| `video.canPlay` | MIME 类型字符串到返回值字符串的映射，用于视频元素 `canPlayType()`。正常返回值使用 `""`、`"maybe"` 或 `"probably"`。 | MIME 键按传入文本查找，无配置行时走原生能力判断。 |
| `featurePolicy.features`、`featurePolicy.allowedFeatures` | 支持字符串数组或逗号分隔字符串，供 `document.featurePolicy` 的列表、允许性及来源查询读取。 | 缺省为空列表。它影响查询返回值，真实权限判定另有入口。 |
| `fonts.installed` | 字体族名字符串数组，供 `FontFace` 的 `local()` 来源判断是否已安装。 | 省略时为 Windows 11 自带字体；提供数组则整体替换，空数组表示一个都没有。 |
| `media.types` | 以完整类型文本为键的对象，值可含 `canPlayType`、`mediaSource`、`mediaRecorder`、`decoding: {supported, smooth, powerEfficient}`。 | 省略的类型或字段按 Chrome 154 默认规则回答。默认规则取自 Linux 版实测：没有 HEVC，`MediaRecorder` 不支持 `mp4a`；目标机器有硬件解码时在此覆盖。`video.canPlay` 仍可用且只影响 `canPlayType`。 |
| `permissions` | 权限名到 `granted`、`denied`、`prompt` 的映射，供 Window 与 Worker 的 `navigator.permissions.query()`。 | 省略时为 Chrome 154 新用户目录的默认状态；页面内运行期明确授权优先于本配置，Worker 内只看本配置与默认值。 |
| `storage.quota` | `navigator.storage.estimate()` 报告的字节数。 | 省略时为“已用量 + 10 GiB”；只改报告值，不改真实写入限制。 |
| `keyboard.layout` | 物理键名到字符的映射，供 `navigator.keyboard.getLayoutMap()`。 | 省略时为 48 键美式布局；提供后整体替换。 |
| `mediaDevices.supportedConstraints` | 约束名数组，供 `getSupportedConstraints()`。 | 省略时为 Chrome 154 桌面版的 36 项；提供后整体替换。 |
| `mediaDevices.devices` | 对象数组，每项含 `kind`（`audioinput`、`videoinput`、`audiooutput`）、`deviceId`、`groupId`、`label` 字符串，供 `enumerateDevices()`。 | 省略时返回空数组，与没有音视频设备的 Chrome 相同。`kind` 无效的项被忽略，缺少的字符串为空串。只影响列表，不提供真实音视频流。 |
| `document.pictureInPictureEnabled`、`navigator.cpuPerformance` | 布尔值；1 到 4 的整数。 | 默认分别为 `true`、`2`。 |
| `screen.screenX`、`screen.screenY` | 窗口坐标整数，同时作用于 `screenLeft`、`screenTop`。 | 默认均为 `10`。 |
| `canvas.webglData` | WebGL1 `readPixels` 的像素数据。 | 省略时按当前清屏颜色返回。 |
| `canvas`、`audio` | 分区内的动态映射及采样列表，见下节。 | 键未命中时走对应 API 的原生分支。 |

`userAgent`、`userAgentData`、`memory.jsHeapSizeLimit`、`resources`、`emulation` 和代理仍写在 `PageOptions` 顶层。CSS 支持、系统色、窗口 API 是否存在等由运行时实现决定。CLI 的 `--profile-dir` 表示浏览器持久化数据目录。 [顶层配置表](MOLI_CONFIGURATION.md#pageoptions-参数) · [Navigator](../moli-renderer-v8/src/context_bootstrap/navigator_runtime/navigator/install.rs) · [Screen](../moli-renderer-v8/src/context_bootstrap/navigator_runtime/screen.rs) · [语音默认值](../moli-renderer-v8/src/context_bootstrap/speech_synthesis.rs) · [资源计时](../moli-renderer-v8/src/context_bootstrap/performance_runtime/entries.rs)

普通分区示例，可按需选用其中几项放在 profile 对象中。

```json
{
  "navigator": { "language": "zh-CN", "languages": ["zh-CN"], "platform": "Win32", "hardwareConcurrency": 6, "deviceMemory": 4, "doNotTrack": null, "maxTouchPoints": 0 },
  "screen": { "innerWidth": 800, "innerHeight": 600, "width": 1600, "height": 900, "devicePixelRatio": 1 },
  "connection": { "effectiveType": "4g", "downlink": 10, "rtt": 50 },
  "performance": { "serverTiming": { "name": "fixture", "description": "local demo", "duration": 3 } },
  "matchMedia": { "(prefers-reduced-motion: reduce)": true },
  "video": { "canPlay": { "application/x-moli-fixture": "maybe" } },
  "featurePolicy": { "features": ["fullscreen"], "allowedFeatures": [] }
}
```

### Canvas、WebGL 和音频分区

统一DLL/CDP PageOptions默认`canvasBackend: "profile"`、`audioRendering: false`：Canvas不绘制、不建整画布后备，音频不进行图计算/合成；配置未命中返回相应零值/空值。必要接口对象和返回数组仍分配。显式original/tiny-skia或audioRendering:true才启用对应计算；WebGL保持已有配置/状态模拟。查表和完整例子见[配置输出模式](HUAIBAO_PROFILE_RENDERING.md)。


| 路径 | 键、值与消费点 |
| --- | --- |
| `canvas.canvasText`、`canvas.ofcanvasText` | 供 Canvas2D 与 OffscreenCanvas2D 的 `measureText()` 使用。键为去空格后的字体串拼接 `encodeURIComponent(文本)`。值为数值对象。`width` 对应宽度，`abba/abbd/abbl/abbr` 对应 `actualBoundingBoxAscent/Descent/Left/Right`，`fbba/fbbd` 对应 `fontBoundingBoxAscent/Descent`。默认profile模式分项缺失为0，显式绘制后端才沿用原计算。 |
| `canvas.dataurl` | `toDataURL()` 的字符串表。按显式 MIME 键、画布宽度字符串、默认 PNG 键的顺序尝试。值为完整 data URL 字符串。 |
| `canvas.ImageData` | `getImageData()` 的匹配行。键为当前 fillText 记录与 `x,y,width,height` 的拼接，值为逗号分隔的 RGBA8 字节字符串，长度须等于 `width × height × 4`。`5×5` 有现有 `0,0,5,5` 回退。 |
| `canvas.webglparams`、`canvas.webgl2params` | 参数编号的十进制字符串到返回值的映射。需要 TypedArray 的参数也接受从 `"0"` 开始连续编号的对象。索引缺失、成员非有限数字或固定二元参数长度不符时回退。其余参数按各自的布尔、数字或字符串类型配置。 |
| `canvas.webglExtensions`、`canvas.webgl2Extensions` | 扩展名字符串数组。空数组表示显式空列表，省略时保留原生分支。 |
| `canvas.webgl2Data` | WebGL2 `readPixels()` 的 Base64 字节串。适用路径按目的缓冲区容量和 RGBA 请求大小写入，短数据补零。 |
| `audio.analyser` | `AnalyserNode` 采样输出的前几个元素可读到配置值。接受数字、数字数组或逗号分隔数值字符串，默认audioRendering:false时未覆盖元素为0；true才走原生分支。 |
| `audio.offline`、`audio.readings`、`canvas.Audioredings` | 离线渲染启用配置读取时，按此顺序采用第一项可解析数据。多个采样从第一个元素起写入。单值仅在缓冲区足够长时覆盖索引 `4500`。 |

```json
{
  "canvas": {
    "canvasText": { "10pxsans-serifFixture": { "width": 24 } },
    "ofcanvasText": { "10pxsans-serifFixture": { "width": 24 } },
    "dataurl": { "shape": { "1": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYGD4DwABBAEAX+XDSwAAAABJRU5ErkJggg==" } },
    "ImageData": { "0,0,1,1": "0,0,0,255" },
    "webglparams": { "3379": 1024, "3386": [1024, 768] },
    "webgl2params": { "3379": 1024, "3386": { "0": 1024, "1": 768 } },
    "webglExtensions": [],
    "webgl2Extensions": [],
    "webgl2Data": "AAAA/w==",
    "Audioredings": "0,0.25"
  },
  "audio": { "analyser": 0, "offline": [0, 0.25], "readings": "0,0.25" }
}
```

[Canvas 文本](../moli-renderer-v8/src/context_bootstrap/canvas/context2d/text_gradient.rs) · [Canvas 像素](../moli-renderer-v8/src/context_bootstrap/canvas/context2d/image_data.rs) · [WebGL 参数和扩展](../moli-renderer-v8/src/context_bootstrap/canvas/webgl.rs) · [音频调用点](../moli-renderer-v8/src/context_bootstrap/web_audio_runtime/buffers.rs)

## 运行示例

<a id="speechsynthesisvoices"></a>
默认voices在未给profile、未给有效speechSynthesis.voices数组及emulation-only不消费语音覆盖时生效。三个对象的voiceURI与name相同，lang均为zh-CN，localService均为true：

| 顺序 | voiceURI / name | default |
| --- | --- | --- |
| 1 | Microsoft Huihui - Chinese (Simplified, PRC) | true |
| 2 | Microsoft Kangkang - Chinese (Simplified, PRC) | false |
| 3 | Microsoft Yaoyao - Chinese (Simplified, PRC) | false |

显式voices数组覆盖整份默认列表，`[]`表示空列表；null或非数组回到默认，数组内非对象项跳过。getVoices每次返回新数组，同Realm的voice成员复用身份；修改返回数组不修改内部列表。这些是可见语音数据，不代表已实现系统TTS音频输出。

依赖已构建的开发版 `target/quick-dev/moli.exe` 和支持全局 `WebSocket` 的 Node 22 或更新版本。两条命令都在仓库根执行。示例启动自己的本地 HTTP 页面，连接本机 Moli 开发服务。

```powershell
.\target\quick-dev\moli.exe serve --host 127.0.0.1 --port 27617 -L error
```

在第二个终端运行以下命令。端口如需调整，先将 `$env:MOLI_ENDPOINT` 设为对应本机地址。

```powershell
node Huaibao/examples/page-fingerprint/probe.mjs
```

预期打印 `PASS file`、`PASS inline`、`PASS omitted`、`PASS emulation-only`、`PASS explicit-empty`、`PASS omitted-voices`、`PASS conflicting-sources`。前两项读回相同的单条配置语音，有完整配置的场景同时核对WebGL/WebGL2类型、视口和屏幕尺寸。省略配置、基础模式或省略voices字段应读回默认三条，显式空数组读回空列表，冲突输入拒绝。脚本关闭自己的Page、连接和HTTP；用完在终端一Ctrl+C停止Moli。DLL/Node可把同一options传给newPage，再用相同页面表达式读回。[完整脚本](examples/page-fingerprint/probe.mjs) · [DLL和CDP入口](MOLI_CONFIGURATION.md#同一份配置的完整示例)

## 新增字段时怎么维护

1. 找到读取配置的 Rust 回调，确认它在哪个 Realm、什么时机消费值。只有解析器接受 JSON 时，状态写为“尚无消费点”。
2. 在本表登记完整路径、大小写、类型、单位、`null`/省略/非法值行为、优先级，以及 `full`/`emulation-only`、`cap`、iframe 和 Worker 边界。动态表补键格式和至少一个有效值。
3. 同次更新合成 JSON 和可运行示例。涉及新入口或迁移时，更新配置总手册与示例索引。用实际 API 返回值检查命中及省略回退，验证作用域时使用独立 Page 或 Realm。
4. 旧键删除或改名时直接改当前表和示例，在独立更新记录保留原因、迁移说明与实际验证范围。 [Moli 更新记录](../doc/references/MOLI_IMPROVEMENTS.md)
5. 提交前从仓库根运行 `node scripts/huaibao-docs-check.mjs`。检查会核对 Rust 中可直接识别的字面量读取与表格登记，并比对两种语音 JSON 示例。报错会列出缺项和源码路径。变量键、消费顺序及跨 Realm 行为仍按前四条做源码和示例检查。 [文档检查](../scripts/huaibao-docs-check.mjs)
