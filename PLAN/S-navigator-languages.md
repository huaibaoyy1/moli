# S186 官方navigator.languages冻结迁移

- 时间：2026-10-28，Asia/Shanghai。
- 状态：已验收（冻结合同）；覆盖进度100%；所属子代理：agent-upstream-navigator。
- Scope：本地拆分的`moli-renderer-v8/src/context_bootstrap/navigator_runtime/navigator/install.rs`及四个官方对应测试/fixture文件。
- Goal：迁移官方`ca22988ad7`的languages冻结和Realm缓存语义，使Window/Worker快照在本地实现中冻结；保持profile读取、属性顺序、描述符、原型和错误合同。
- Constraints：禁止重排公开原型/属性、改变非法receiver、修改非navigator模块、覆盖用户已有未提交改动；不得把官方`navigator.rs`路径当作本地目标路径。
- 已完成：将官方冻结逻辑迁入本地拆分的`navigator/install.rs`；`build_languages_array`现在返回Result并在进入Realm缓存前设置V8 Frozen integrity level，失败会沿现有Result链传播；手册要求的四个测试/fixture改动已应用，fixture注释已按项目中文规则处理。
- 证据：`cargo check -p moli-renderer-v8 --profile quick-dev --features devtools-protocol` exit 0；官方patch直接应用因`postmessage.rs`本地上下文漂移未采用，改为逐段语义迁移；测试二进制编译仍进行中，尚未取得exit code。
- 当前状态：parser_script owner类型基线和Blob parts/FilePropertyBag基线已由主线程修复；S197 Moli/Codex探针确认冻结和TypeError mutation；profile语言值差异保留。
- Output：根因摘要、实际改动文件、测试命令与exit code、未验证项；完成后更新本文件为已完成/阻塞。
