# Node进程内调用

完整配置、构建、API、Browser/Page调度、串行及并行示例统一维护在[RELEASE_RESOURCE_USAGE.md](RELEASE_RESOURCE_USAGE.md)。本文件仅作Node专用入口，避免两份手册合同漂移。

其他语言预留见PLAN/S-language-bindings.md（内部历史记录：`PLAN/S-language-bindings.md`）。

共享指纹/本地文件及`await browser.refreshAssets()`的语义见[Node共享资产用法](../bindings/node/README.md)；普通导航不刷新，刷新影响之后创建的Page，旧Page保留已绑定内容。

页面原生扩展的trusted事件创建与派发见[Huaibao事件接口](HUAIBAO_EVENTS.md)；标准`dispatchEvent()`保持原实现及行为，构建/实测状态以S125验收记录为准。
