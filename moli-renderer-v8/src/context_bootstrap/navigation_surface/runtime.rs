use super::super::history_runtime::{
    native,
    state::{history_window_owner, window_has_shared_history},
};
use super::super::navigation_entry::{
    cache_current_history_state, history_entries, history_index, set_history_scroll_restoration,
};
use super::*;
use crate::context_bootstrap::navigation_entry::wrappers as entry_wrappers;
use crate::native_bridge::NavigationHistoryEntrySeed;
use crate::util::get_private_value;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiObject;

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::History)]
struct HistoryRuntimeObjectDeclaration {}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Navigation)]
struct NavigationRuntimeObjectDeclaration<'scope> {
    #[webapi(slot = NAVIGATION_CURRENT_ENTRY_SLOT)]
    current_entry: v8::Local<'scope, v8::Object>,
}

/// 创建当前 Window 的 History 实例并绑定对应的原生历史记录。
///
/// 参数：`scope` 为当前 V8 作用域，`window` 为所属 Window，`initial_seed` 为初始历史快照。
/// 返回值：成功返回 History 对象。
/// 错误：共享历史缺少原生 Window 记录或对象绑定失败时返回错误。
/// 注意事项：此函数只绑定 Realm 状态，History 原型成员由构造器模板预先安装。
pub(in crate::context_bootstrap) fn build_history_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    initial_seed: &NavigationHistoryEntrySeed,
) -> Result<v8::Local<'s, v8::Object>> {
    let record = if window_has_shared_history(scope, window) {
        let owner = history_window_owner(scope, window);
        super::super::navigation_window::window_history_for_holder(scope, owner)
            .and_then(|history| native::history(scope, history))
            .ok_or_else(|| {
                anyhow::anyhow!("isolated History is missing its native Window history")
            })?
    } else {
        let records = build_history_entries_from_seed(initial_seed);
        std::rc::Rc::new(std::cell::RefCell::new(moli_history::WindowHistory::new(
            records,
            initial_seed.current_index,
        )))
    };
    let history = HistoryRuntimeObjectDeclaration::new()
        .bind(scope)
        .map_err(anyhow::Error::from)?;
    native::bind_history(scope, history, record);
    Ok(history)
}

/// 创建当前 Window 的 Navigation 实例并绑定事件目标及导航状态。
///
/// 参数：`scope` 为当前 V8 作用域，`window` 为所属 Window，`initial_seed` 为初始导航快照。
/// 返回值：成功返回 Navigation 对象。
/// 错误：对象绑定失败时返回错误。
/// 注意事项：保留实例级 EventTarget 监听器与共享 Realm 绑定，原型 API 由构造器模板提供。
pub(in crate::context_bootstrap) fn build_navigation_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    initial_seed: &NavigationHistoryEntrySeed,
) -> Result<v8::Local<'s, v8::Object>> {
    let current_entry = window_runtime_object(scope, window, WINDOW_HISTORY_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .and_then(|history| {
            let entries = history_entries(scope, history)?;
            let index = history_index(scope, history);
            let owner = history_window_owner(scope, window);
            entries
                .get(index as usize)
                .map(|entry| entry_wrappers::for_window(scope, owner, entry.clone()))
        })
        .unwrap_or_else(|| {
            build_current_navigation_entry_from_seed(
                scope,
                window,
                initial_seed,
                v8::null(scope).into(),
            )
        });
    let navigation = NavigationRuntimeObjectDeclaration::new(current_entry)
        .bind(scope)
        .map_err(anyhow::Error::from)?;
    super::media_queries::install_simple_event_target_methods(
        scope,
        navigation,
        NAVIGATION_EVENT_LISTENERS_SLOT,
        false,
    );
    super::media_queries::install_simple_event_target_ordered_handlers(scope, navigation);
    super::super::shared_event_targets::bind_shared_target(scope, navigation, navigation);
    let owner = history_window_owner(scope, window);
    if window_has_shared_history(scope, window)
        && let Some(canonical) =
            super::super::navigation_window::window_navigation_for_holder(scope, owner)
    {
        super::super::shared_event_targets::bind_shared_target(scope, navigation, canonical);
    }
    install_navigation_activation_runtime_state(
        scope,
        navigation,
        current_entry,
        initial_seed.activation.as_ref(),
    );
    Ok(navigation)
}

/// 从 Window 私有槽读取非 undefined 的运行时对象。
///
/// 参数：`scope` 为当前 V8 作用域，`window` 为目标 Window，`slot` 为私有槽名称。
/// 返回值：槽中存在有效值时返回该值，否则返回 `None`。
/// 错误：不产生 Rust 错误。
/// 注意事项：只用于内部运行时状态，不从可变 JS 属性推断对象身份。
fn window_runtime_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<v8::Local<'s, v8::Value>> {
    get_private_value(scope, window, slot).filter(|value| !value.is_undefined())
}

/// 更新 History 实例的滚动恢复运行时状态。
///
/// 参数：`scope` 为当前 V8 作用域，`history` 为 History 实例，`value` 为恢复模式。
/// 返回值：无。
/// 错误：不产生 Rust 错误。
/// 注意事项：该函数仅在 Page/Document 状态重置时调用，不安装原型属性。
pub(in crate::context_bootstrap) fn install_history_scroll_restoration_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    history: v8::Local<'s, v8::Object>,
    value: &str,
) {
    set_history_scroll_restoration(scope, history, value);
}

/// 缓存当前 History 实例的状态值。
///
/// 参数：`scope` 为当前 V8 作用域，`history` 为 History 实例，`state` 为结构化状态值。
/// 返回值：无。
/// 错误：不产生 Rust 错误。
/// 注意事项：状态缓存供 History.state getter 使用，不能改写原型声明。
pub(in crate::context_bootstrap) fn install_history_state_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    history: v8::Local<'s, v8::Object>,
    state: v8::Local<'s, v8::Value>,
) {
    cache_current_history_state(scope, history, state);
}
