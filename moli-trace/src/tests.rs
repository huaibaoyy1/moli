use std::time::Duration;

use super::*;

#[test]
fn dom_binding_stats_are_empty_when_flag_disabled() {
    record_dom_binding_operation("appendChild", Duration::from_micros(7));
    assert!(take_dom_binding_operation_stats().is_empty());
}

#[test]
fn promise_hook_stats_are_empty_when_flag_disabled() {
    record_promise_hook_init();
    record_promise_hook_resolve();
    record_promise_reaction_before();
    record_promise_reaction_after();
    assert_eq!(take_promise_hook_stats(), PromiseHookStats::default());
}

/// 在独立进程设置全部开发开关；无参数或返回值；断言错误时失败，避免OnceLock与其他测试共享环境。
#[test]
fn diagnostic_build_boundary() {
    if std::env::var_os("MOLI_TRACE_BOUNDARY_CHILD").is_none() {
        let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
        cmd.args(["--exact", "tests::diagnostic_build_boundary"]).env("MOLI_TRACE_BOUNDARY_CHILD", "1");
        for key in ["MOLI_CDP_NAV_TIMING", "MOLI_CDP_RUNTIME_TRACE", "MOLI_CMD_PROBE", "MOLI_V8_EXCEPTION_PROBE", "MOLI_DOM_BINDING_TIMING", "MOLI_DEFER_WAIT_PROBE", "MOLI_DCL_WAIT_PROBE", "MOLI_MODULE_LOAD_TRACE", "MOLI_WINDOW_MESSAGE_TRACE", "MOLI_STYLE_INVALIDATION_TRACE", "MOLI_CPU_PROFILE", "MOLI_DISABLE_PARSER_MODULE_DEPENDENCY_PREWARM"] { cmd.env(key, "1"); }
        let result = cmd.output().unwrap();
        assert!(result.status.success(), "child failed: {}{}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr));
        return;
    }
    let enabled = cfg!(debug_assertions);
    for flag in [cdp_nav_timing_enabled(), cdp_runtime_trace_enabled(), command_probe_enabled(), v8_exception_probe_enabled(), dom_binding_timing_enabled(), promise_hook_trace_enabled(), defer_wait_probe_enabled(), dcl_wait_probe_enabled(), module_load_trace_enabled(), window_message_trace_enabled(), style_invalidation_trace_enabled(), cpu_profile_enabled()] { assert_eq!(flag, enabled); }
    assert_eq!(parser_module_dependency_prewarm_enabled(), !enabled);
    record_dom_binding_operation("appendChild", Duration::from_micros(7));
    let stats = take_dom_binding_operation_stats();
    assert_eq!(stats.len(), usize::from(enabled));
    if enabled { assert_eq!((stats[0].op, stats[0].count, stats[0].total_us), ("appendChild", 1, 7)); }
    record_promise_hook_init(); record_promise_hook_resolve(); record_promise_reaction_before(); record_promise_reaction_after();
    let count = u64::from(enabled);
    assert_eq!(take_promise_hook_stats(), PromiseHookStats { init_count: count, resolve_count: count, reaction_before_count: count, reaction_after_count: count });
}
