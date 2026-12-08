//! Process-wide V8 initialization shared by Moli V8 users.
//!
//! V8 platform initialization is process-global. Keep the `Once` boundary
//! here so production and tests do not each grow their own init guards.

use std::sync::Once;

static V8_INIT: Once = Once::new();

/// 参数为共享平台构造函数；返回空，首次调用初始化V8；V8初始化失败遵循原生错误行为，同进程重复调用不重建平台。
pub fn ensure_v8_initialized(create_platform: impl FnOnce() -> v8::SharedRef<v8::Platform>) {
    ensure_v8_initialized_with_flags(None, create_platform);
}

/// 参数flags为可选启动标志，create_platform创建共享平台；返回空，V8原生失败不转换为成功。
/// 仅首次调用生效；关闭isolate必须释放其本地页，因此统一禁止teardown转入共享池，其他启动标志仍按原有合同安装。
pub fn ensure_v8_initialized_with_flags(
    flags: Option<&'static str>,
    create_platform: impl FnOnce() -> v8::SharedRef<v8::Platform>,
) {
    V8_INIT.call_once(|| {
        if let Some(flags) = flags {
            v8::V8::set_flags_from_string(flags);
        }
        // Browser关闭应释放本地页，不能将它们转入进程级共享池继续驻留。
        v8::V8::set_flags_from_string("--no-memory-pool-share-memory-on-teardown");
        let platform = create_platform();
        v8::V8::initialize_platform(platform);
        v8::V8::initialize();
    });
}
