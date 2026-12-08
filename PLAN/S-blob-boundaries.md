# S188 官方Blob边界修复迁移

- 时间：2026-10-28，Asia/Shanghai。
- 状态：已完成；覆盖进度100%；所属子代理：agent-upstream-blob。
- Scope：Blob/File API实现、Blob slice/text测试和对应fixture。
- Goal：迁移官方`0873cc83d5`、`e6cd316c27`的边界处理，保持参数转换顺序、错误传播和公开API表面；`785d6da551`构造输入转换单独延期。
- Constraints：不得改变原型顺序、receiver错误合同、Blob存储所有权或跨Realm行为；不得覆盖其他未提交改动。
- Output：根因、改动、测试命令/exit code、未验证项；完成后更新本文件。
- 边界核查：`785d6da551`还涉及`blob/parts.rs`和已有二开的`file.rs`，本批不得越界修改；待主线程重新划分文件并串行处理。
- 已完成：迁移`blob_slice_relative_index` signed extreme处理、Blob.text UTF-8/BOM解码，并接入现有Blob测试模块和fixture；未修改785d构造输入转换范围。
- 验证：`cargo test -p moli-file-api --profile quick-dev` exit0（34 passed）；`cargo check -p moli-renderer-v8 --profile quick-dev --features devtools-protocol` exit0；`git diff --check` exit0。
- 未验证：renderer完整cargo test、Codex浏览器、release；785d构造输入转换单独延期。
