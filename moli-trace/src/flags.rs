#[cfg(debug_assertions)]
use std::sync::OnceLock;

#[cfg(debug_assertions)]
static WEBIDL_TRACE_OVERRIDE: OnceLock<bool> = OnceLock::new();
#[cfg(debug_assertions)]
static WEBIDL_TRACE_STACK_OVERRIDE: OnceLock<&'static str> = OnceLock::new();

#[cfg(debug_assertions)]
pub const ENV_CDP_NAV_TIMING: &str = "MOLI_CDP_NAV_TIMING";
#[cfg(debug_assertions)]
pub const ENV_CDP_RUNTIME_TRACE: &str = "MOLI_CDP_RUNTIME_TRACE";
#[cfg(debug_assertions)]
pub const ENV_CMD_PROBE: &str = "MOLI_CMD_PROBE";
#[cfg(debug_assertions)]
pub const ENV_V8_EXCEPTION_PROBE: &str = "MOLI_V8_EXCEPTION_PROBE";
#[cfg(debug_assertions)]
pub const ENV_DOM_BINDING_TIMING: &str = "MOLI_DOM_BINDING_TIMING";
#[cfg(debug_assertions)]
pub const ENV_DEFER_WAIT_PROBE: &str = "MOLI_DEFER_WAIT_PROBE";
#[cfg(debug_assertions)]
pub const ENV_DCL_WAIT_PROBE: &str = "MOLI_DCL_WAIT_PROBE";
#[cfg(debug_assertions)]
pub const ENV_MODULE_LOAD_TRACE: &str = "MOLI_MODULE_LOAD_TRACE";
#[cfg(debug_assertions)]
pub const ENV_WINDOW_MESSAGE_TRACE: &str = "MOLI_WINDOW_MESSAGE_TRACE";
#[cfg(debug_assertions)]
pub const ENV_STYLE_INVALIDATION_TRACE: &str = "MOLI_STYLE_INVALIDATION_TRACE";
#[cfg(debug_assertions)]
pub const ENV_CPU_PROFILE: &str = "MOLI_CPU_PROFILE";
#[cfg(debug_assertions)]
pub const ENV_WEBIDL_TRACE: &str = "MOLI_WEBIDL_TRACE";
#[cfg(debug_assertions)]
pub const ENV_WEBIDL_TRACE_STACK: &str = "MOLI_WEBIDL_TRACE_STACK";
#[cfg(debug_assertions)]
pub const ENV_DISABLE_PARSER_MODULE_DEPENDENCY_PREWARM: &str =
    "MOLI_DISABLE_PARSER_MODULE_DEPENDENCY_PREWARM";

// release只保留可折叠的编译常量，使跨crate调用方连同诊断分支一起消失。
macro_rules! diagnostic_flag {
    ($name:ident, $env:ident, $one:literal) => {
        /// 无参数；开发模式读取并缓存诊断开关，返回是否启用；无错误，release恒为false且不读取环境。
        #[cfg(debug_assertions)]
        pub fn $name() -> bool {
            static FLAG: OnceLock<bool> = OnceLock::new();
            *FLAG.get_or_init(|| if $one { std::env::var($env).ok().as_deref() == Some("1") } else { std::env::var_os($env).is_some() })
        }
        /// 无参数；返回release编译常量false；无错误，不保留环境查询或运行时开关。
        #[cfg(not(debug_assertions))]
        #[inline(always)]
        pub const fn $name() -> bool { false }
    };
}

diagnostic_flag!(cdp_nav_timing_enabled, ENV_CDP_NAV_TIMING, false);
diagnostic_flag!(cdp_runtime_trace_enabled, ENV_CDP_RUNTIME_TRACE, false);
diagnostic_flag!(command_probe_enabled, ENV_CMD_PROBE, true);
diagnostic_flag!(v8_exception_probe_enabled, ENV_V8_EXCEPTION_PROBE, false);
diagnostic_flag!(dom_binding_timing_enabled, ENV_DOM_BINDING_TIMING, false);
diagnostic_flag!(defer_wait_probe_enabled, ENV_DEFER_WAIT_PROBE, false);
diagnostic_flag!(dcl_wait_probe_enabled, ENV_DCL_WAIT_PROBE, false);
diagnostic_flag!(module_load_trace_enabled, ENV_MODULE_LOAD_TRACE, false);
diagnostic_flag!(window_message_trace_enabled, ENV_WINDOW_MESSAGE_TRACE, false);
diagnostic_flag!(style_invalidation_trace_enabled, ENV_STYLE_INVALIDATION_TRACE, false);
diagnostic_flag!(cpu_profile_enabled, ENV_CPU_PROFILE, false);
/// 无参数；返回开发WebIDL诊断开关，优先使用CLI覆盖否则读取环境变量；release恒为false，不抛出错误。
#[cfg(debug_assertions)]
pub fn webidl_trace_enabled() -> bool {
    *WEBIDL_TRACE_OVERRIDE.get_or_init(|| std::env::var_os(ENV_WEBIDL_TRACE).is_some())
}

/// release构建的WebIDL诊断开关；无参数返回false，不保留环境查询。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub const fn webidl_trace_enabled() -> bool { false }

#[cfg(debug_assertions)]
static SLOW_TRACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 声明本进程在记录函数或逐步日志；此时脚本慢几十倍，执行时限随之放宽。
#[cfg(debug_assertions)]
pub fn enable_slow_trace() { SLOW_TRACE.store(true, std::sync::atomic::Ordering::Relaxed); }

/// 是否在记录函数或逐步日志。
#[cfg(debug_assertions)]
pub fn slow_trace_enabled() -> bool { SLOW_TRACE.load(std::sync::atomic::Ordering::Relaxed) }

/// 在日志初始化前设置WebIDL诊断开关；enabled/mode为CLI解析结果，返回空；重复设置保留第一次，不允许运行中改变诊断语义。
#[cfg(debug_assertions)]
pub fn configure_webidl_trace(enabled: bool, mode: &str) {
    let _ = WEBIDL_TRACE_OVERRIDE.set(enabled);
    let _ = WEBIDL_TRACE_STACK_OVERRIDE.set(match mode { "full" => "full", "off" => "off", _ => "top" });
}

/// release构建的空配置入口；参数为诊断配置，无返回值，不读取环境变量。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub const fn configure_webidl_trace(_: bool, _: &str) {}

/// 无参数；返回WebIDL日志调用栈模式，开发环境使用top/full/off，release恒为off；配置错误回退top，不抛出错误。
#[cfg(debug_assertions)]
pub fn webidl_trace_stack_mode() -> &'static str {
    *WEBIDL_TRACE_STACK_OVERRIDE.get_or_init(|| match std::env::var(ENV_WEBIDL_TRACE_STACK).ok().as_deref() {
        Some("full") => "full",
        Some("off") => "off",
        _ => "top",
    })
}

/// 无参数；返回release编译常量off，不读取环境变量。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub const fn webidl_trace_stack_mode() -> &'static str { "off" }

/// 无参数；返回开发Promise统计是否启用；无错误，release编译折叠为false。
#[inline]
pub fn promise_hook_trace_enabled() -> bool { dom_binding_timing_enabled() || cdp_runtime_trace_enabled() }

/// 无参数；开发模式读取预热消融开关，返回是否保留预热；无错误，第一次调用后缓存。
#[cfg(debug_assertions)]
pub fn parser_module_dependency_prewarm_enabled() -> bool {
    static FLAG: OnceLock<bool> = OnceLock::new();
    *FLAG.get_or_init(|| std::env::var_os(ENV_DISABLE_PARSER_MODULE_DEPENDENCY_PREWARM).is_none())
}

/// 无参数；返回发布模式的正常预热策略true；无错误，不开放诊断消融开关。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub const fn parser_module_dependency_prewarm_enabled() -> bool { true }
