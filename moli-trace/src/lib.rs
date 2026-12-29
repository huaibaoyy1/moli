//! 开发诊断开关及统计；发布只暴露可折叠的常量边界，不编译环境读取、TLS统计或采样状态。

mod dom_binding;
mod flags;
mod promise_hook;
mod webidl_trace;

pub use dom_binding::{
    DomBindingOperationStats, record_dom_binding_operation, take_dom_binding_operation_stats,
};
pub use flags::*;
pub use promise_hook::{
    PromiseHookStats, record_promise_hook_init, record_promise_hook_resolve,
    record_promise_reaction_after, record_promise_reaction_before, take_promise_hook_stats,
};
pub use webidl_trace::{WebidlCall, begin as webidl_trace_begin, call as webidl_trace_call, describe_value, end as webidl_trace_end, internal_script};
#[cfg(debug_assertions)]
pub use webidl_trace::{escape as escape_json, claim as webidl_trace_claim, set_claim_hook, set_pause_hook, set_value_describer, set_webidl_sink};

#[cfg(test)]
mod tests;
