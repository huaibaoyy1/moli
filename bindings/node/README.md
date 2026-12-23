# Huaibao Node SDK

完整手册从[Huaibao索引](../../Huaibao/README.md)和[AI使用入口](../../Huaibao/AI_QUICKSTART.md)开始。字段级类型、默认值、作用域和错误见唯一声明源[index.d.ts](index.d.ts)；手册提供配置分支、完整例子及生命周期说明。

## 先运行一个完整例子

使用Node.js 22或更高版本，下载匹配Windows x64、Linux x64或Linux ARM64的SDK，解压并保留`build/`与JS入口的相对位置。Core与huaibao.node必须成套，不能混用旧ABI1或其他CPU架构。

从SDK解压目录运行：

```sh
node Huaibao/examples/sdk-basic.cjs .
```

从源码仓库运行，显式传已解压SDK目录：

```sh
node Huaibao/examples/sdk-basic.cjs /path/to/huaibao-sdk
```

预期输出`Huaibao ready`且退出码0。例子在创建Page时配置本地HTML正文，不访问外站；以`try/finally`先关闭Page，再关闭Browser。缺少Core/addon、架构不符、ABI不符或调用失败时保留原错误，不删除断言。

## 入口与范围

| 需求 | 当前手册 |
| --- | --- |
| 创建Browser/Page、代理、指纹、资源与嵌套PageOptions | [配置手册](../../Huaibao/MOLI_CONFIGURATION.md) |
| DLL、C ABI2、发布资源与初始化/关闭 | [发布资源手册](../../Huaibao/RELEASE_RESOURCE_USAGE.md) |
| 时钟、timer、网络、输入、事件、Worker | [Huaibao控制总索引](../../Huaibao/HUAIBAO_CONTROLS.md) |
| WebIDL创建/接管/原调用/重排 | [WebIDL分册](../../Huaibao/HUAIBAO_WEBIDL_DEBUG.md) |
| 单Browser多Page并发、同Page顺序与关闭 | [Page并发分册](../../Huaibao/HUAIBAO_PAGE_CONCURRENCY.md) |
| Canvas/音频、布局/CSS/字体计算开关 | [绘制与音频](../../Huaibao/HUAIBAO_PROFILE_RENDERING.md) · [渲染开关](../../Huaibao/HUAIBAO_RENDERING_OPTIONS.md) |
| 构建产物、三平台下载与源码依赖 | [GitHub构建指南](../../Huaibao/GITHUB_BUILD.md) |

Node宿主调用`page.huaibao.*`提供的宿主接口；页面内的完整原生扩展由`page.evaluate()`中的`huaibao.*`使用。两者参数和可用对象不同：真实DOM节点、页面事件和WebIDL函数引用留在所属Realm，不能把V8对象跨Node/Core直接传递。各分册标明宿主/页面、Window/iframe/Worker及dev/release边界。

配置和初始化顺序为Browser→newPage(options)→await addInitScript→goto→evaluate。`addInitScript(source, {target})`默认只在主页面和iframe执行（弹窗共用打开者的原型，hook直接有效）；要注入Worker时传`'worker'`或`'all'`，见[初始化脚本](../../Huaibao/MOLI_CONFIGURATION.md)。不同Page的DOM、JS、cookie、配置和请求策略独立；同Page操作保序，跨Page使用独立通道。`reset`、暂停、时钟和订阅会改变运行状态，按对应章节处理旧对象、取消和关闭顺序。

`refreshAssets()`用于切换后续会话使用的共享文件资产代际；已有Page不因此重新绑定。是否读取文件、缓存上限和规则优先级看资源手册，不能把配置输出等同于完全没有内存开销。

正式release不提供开发CPU采样和runtimeStats；使用开发诊断需要匹配的dev Core与SDK，不能仅复制声明使release具备该能力。SDK不包含开发EXE/CDP服务；需要它们的专项示例须使用完整源码和对应开发产物。SDK最小运行通过不代表所有Web API、WPT或真实站点行为都已验证。
