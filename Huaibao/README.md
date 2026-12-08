# Moli 与 Huaibao 使用手册

[GitHub三平台构建与源码提交](GITHUB_BUILD.md)

[独立布局、样式、字体开关](HUAIBAO_RENDERING_OPTIONS.md)：默认全开，可按Page分别关闭。

[Canvas与音频配置输出模式](HUAIBAO_PROFILE_RENDERING.md)：默认不绘制/计算，保留接口和配置结果。

[单Browser多Page并行与关闭](HUAIBAO_PAGE_CONCURRENCY.md)

交给其他 AI 使用时，从 [AI 使用入口](AI_QUICKSTART.md) 开始：确认仓库与产物依赖、运行一个完整例子，再按需求查对应分册。GitHub提供同一套手册；SDK包也附带手册、必要示例与独立的本地HTML上手脚本。开发EXE/CDP专项例仍需完整仓库及匹配开发产物。

首次使用先读 [Huaibao 快速上手](HUAIBAO_QUICKSTART.md)。查接口参数、返回值或完整示例，从 [Huaibao 接口总手册](HUAIBAO_CONTROLS.md) 进入。

[配置与可运行示例总索引](examples/README.md) 给出开发版 EXE 的打开网址命令、配套测试页、配置文件和迁移到 DLL 的对应入口。

## Huaibao 接口

| 需求 | 手册 |
| --- | --- |
| 开发DLL CPU采样与导出 | [开发版性能诊断](HUAIBAO_DIAGNOSTICS.md) |
| 查询closed ShadowRoot、跨shadow/iframe查元素 | [原生深层DOM查询](HUAIBAO_DOM.md) |
| 在 dev/release 页面或 DLL 宿主接管 WebIDL | [WebIDL 调试与宿主控制](HUAIBAO_WEBIDL_DEBUG.md) |
| 推进时间、暂停和恢复任务 | [虚拟时钟](HUAIBAO_CLOCK.md) · [定时器](HUAIBAO_TIMERS.md) · [Worker](HUAIBAO_WORKERS.md) |
| 创建事件、控制输入 | [事件](HUAIBAO_EVENTS.md) · [输入与鼠标轨迹](HUAIBAO_INPUT.md) |
| 接管、继续或回填请求 | [网络控制](HUAIBAO_NETWORK.md) |

## Moli 配置与运行

| 需求 | 手册 |
| --- | --- |
| 查询 PageOptions、资源规则、初始化脚本或 WebIDL trace | [Moli 配置手册](MOLI_CONFIGURATION.md) |
| 查询指纹字段、API 读取位置与配置示例 | [Page 指纹配置与字段清单](PAGE_FINGERPRINT.md) |
| 用开发版创建 Page | [快速 Page 示例](QUICK_PAGE_EXAMPLE.md) · [Page 启动配置](PAGE_START_OPTIONS.md) |
| 通过 Node 或原生库调用 | [Node 嵌入](NODE_EMBED_USAGE.md) · [发布与资源配置](RELEASE_RESOURCE_USAGE.md) |
| 配置 Page 传输套件 | [传输套件](PAGE_EMULATION.md) · [外部套件配置](EXTERNAL_EMULATION.md) |

- 配置示例 [PageOptions](examples/MOLI_PAGE_OPTIONS.json) · [嵌套选项](examples/MOLI_NESTED_OPTIONS.json) · [资源规则](examples/MOLI_RESOURCE_OPTIONS.json) · [本地资源配套文件](resource-options-example/options.json)
- 版本记录 [Huaibao 更新记录](../doc/references/HUAIBAO_UPDATES.md) · [Moli 更新记录](../doc/references/MOLI_IMPROVEMENTS.md)
