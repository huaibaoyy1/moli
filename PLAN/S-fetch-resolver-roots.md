# S187 官方Fetch resolver/abort root生命周期迁移

- 时间：2026-10-28，Asia/Shanghai。
- 状态：阻塞；覆盖进度5%；所属子代理：agent-upstream-lifecycle。
- Scope：`moli-renderer-v8/src/network_host/body_source.rs`、`moli-renderer-v8/src/util.rs`及对应body/Realm teardown测试。
- Goal：按官方`be8f3f41e5`、`74b0a83e`迁移临时Promise resolver和abort root生命周期，成功/拒绝/取消后释放不需要的Realm边，保留跨Realm和Worker语义。
- Constraints：保留本地body clone、wreq、owner和错误处理；不得修改公开Fetch API、原型或错误文本；不得覆盖其他未提交改动。
- Output：根因、改动、测试命令/exit code、未验证项；完成后更新本文件。
- 阻塞原因：`body_source.rs`、`util.rs`已有未提交二开；官方`74b0a83e`还涉及`native_bridge/abort.rs`和`worker/abort.rs`，而Worker目录存在大量并行改动。文件共享边界不满足安全并行条件。
- 已完成：官方`be8f3f41e5`/`74b0a83e`补丁和本地调用链只读核对；未修改源码。
- 恢复条件：主线程先固化或明确当前body/Worker二开边界，再改为串行迁移并重跑生命周期回归。
