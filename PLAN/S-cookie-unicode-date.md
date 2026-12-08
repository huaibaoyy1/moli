# S184 官方Cookie Unicode日期修复迁移

- 时间：2026-10-28，Asia/Shanghai。
- 状态：已完成；覆盖进度100%；子代理agent-upstream-cookie完成，无worktree。
- 目标：迁移官方`9616d01ab1`的Unicode Cookie过期日期处理，保留现有Cookie读写和持久化格式。
- 约束：不改页面API、原型、错误合同、Cookie字段语义；只迁移日期解析与必要测试。
- 已完成：迁移官方`9616d01ab1`的`cookie_date.rs`令牌解析；Cookie核心调用`Cookie::parse`和response写入均统一使用新解析；移除jar层重复时区正则化；补官方Unicode、日期格式、年份/时间边界、重复Expires和expires同名字段回归。
- 验证：`cargo test -p moli-cookie-store --profile quick-dev` exit 0，158 passed；`cargo test -p moli-cookie-jar --profile quick-dev` exit 0，170 passed；`git diff --check` exit 0。
- 未验证项：完整workspace构建、真实浏览器oracle和release产物；本批是Cookie核心单元证据。
