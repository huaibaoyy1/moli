use super::super::history_runtime::require_fully_active_history_owner;
use super::super::navigation_activation::{
    navigation_activation_value, navigation_current_entry_value, navigation_transition_value,
};
use super::super::navigation_entry::{
    history_scroll_restoration_value, history_state_value, set_history_scroll_restoration,
};
use super::*;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, Eq, PartialEq, strum::EnumString, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
enum ScrollRestoration {
    Auto,
    Manual,
}

impl ScrollRestoration {
    /// 将 JS 字符串解析为 History 支持的滚动恢复模式。
    ///
    /// 参数：`value` 为待解析的模式字符串。
    /// 返回值：合法时返回对应枚举，否则返回 `None`。
    /// 错误：不产生 Rust 错误。
    /// 注意事项：匹配区分大小写，只接受规范定义的 `auto` 和 `manual`。
    fn parse(value: &str) -> Option<Self> {
        Self::from_str(value).ok()
    }

    /// 返回滚动恢复模式在 JS 中使用的规范标签。
    ///
    /// 参数：`self` 为已解析的模式。
    /// 返回值：静态字符串 `auto` 或 `manual`。
    /// 错误：不产生 Rust 错误。
    /// 注意事项：标签用于回写 History 状态，必须与解析输入完全对应。
    fn label(self) -> &'static str {
        self.into()
    }
}

/// 返回当前 Navigation 是否可后退。
///
/// 参数：`scope` 为当前 V8 作用域，`args` 携带被读取的 Navigation receiver，`rv` 为 getter 返回槽。
/// 返回值：在 `rv` 写入布尔结果；无 Rust 返回值。
/// 错误：无 Rust 错误；非活动文档、不透明源或初始空文档返回 `false`。
/// 注意事项：查询共享 history 时必须使用所属 Window，而不是调用 getter 的 Realm。
pub(super) fn navigation_can_go_back_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let owner = runtime_window_owner(scope, args.this());
    if !navigation_document_is_active(scope, owner) {
        rv.set_bool(false);
        return;
    }
    if navigation_document_has_opaque_origin(scope, owner)
        || super::super::navigation_window::navigation_document_is_initial_empty(scope, owner)
    {
        rv.set_bool(false);
        return;
    }
    if let Some((current, _)) = pending_child_navigation_position(scope, owner) {
        rv.set_bool(current > 0);
        return;
    }
    let can_go_back = window_history_for_holder(scope, owner)
        .is_some_and(|history| pending_or_current_navigation_entry_index(scope, history) > 0);
    rv.set_bool(can_go_back);
}

/// 返回当前 Navigation 是否可前进。
///
/// 参数：`scope` 为当前 V8 作用域，`args` 携带被读取的 Navigation receiver，`rv` 为 getter 返回槽。
/// 返回值：在 `rv` 写入布尔结果；无 Rust 返回值。
/// 错误：无 Rust 错误；非活动文档、不透明源或初始空文档返回 `false`。
/// 注意事项：查询共享 history 时必须使用所属 Window，而不是调用 getter 的 Realm。
pub(super) fn navigation_can_go_forward_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let owner = runtime_window_owner(scope, args.this());
    if !navigation_document_is_active(scope, owner) {
        rv.set_bool(false);
        return;
    }
    if navigation_document_has_opaque_origin(scope, owner)
        || super::super::navigation_window::navigation_document_is_initial_empty(scope, owner)
    {
        rv.set_bool(false);
        return;
    }
    if let Some((current, len)) = pending_child_navigation_position(scope, owner) {
        rv.set_bool(current + 1 < len);
        return;
    }
    let can_go_forward = window_history_for_holder(scope, owner).is_some_and(|history| {
        let current = pending_or_current_navigation_entry_index(scope, history);
        current + 1 < navigation_entries_len(scope, history)
    });
    rv.set_bool(can_go_forward);
}

/// 查询子 browsing context 尚未提交的联合历史位置。
///
/// 参数：`scope` 为当前 V8 作用域，`owner` 为对应子 Window。
/// 返回值：有待提交导航时返回当前索引与长度，否则返回 `None`。
/// 错误：不产生 Rust 错误；缺少子浏览上下文句柄或 ContextHost 时返回 `None`。
/// 注意事项：此结果仅用于读取 Navigation 的前进/后退状态，不修改历史。
fn pending_child_navigation_position<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
) -> Option<(u32, u32)> {
    let handle = child_browsing_context_handle_for_runtime_owner(scope, owner)?;
    let host_ptr = context_host_ptr_from_global_bridge(scope)?;
    unsafe { &*host_ptr }.pending_child_browsing_context_navigation_position(handle)
}

/// 返回当前 History 长度。
///
/// 参数：`scope` 为当前 V8 作用域，`args` 携带 History receiver，`rv` 为 getter 返回槽。
/// 返回值：在 `rv` 写入长度；无 Rust 返回值。
/// 错误：接收对象不属于完全活动文档时由既有校验处理。
/// 注意事项：长度由 SessionHistory 读取，不从 JS 原型或 Window 属性推断。
pub(super) fn history_length_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(owner) = require_fully_active_history_owner(scope, args.this()) else {
        return;
    };
    rv.set_double(super::super::session_history::length(scope, owner) as f64);
}

/// 返回当前 History 状态值。
///
/// 参数：`scope` 为当前 V8 作用域，`args` 携带 History receiver，`rv` 为 getter 返回槽。
/// 返回值：在 `rv` 写入缓存的结构化克隆状态；无 Rust 返回值。
/// 错误：接收对象不属于完全活动文档时由既有校验处理。
/// 注意事项：状态保持在当前 History 实例私有数据中。
pub(super) fn history_state_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if require_fully_active_history_owner(scope, args.this()).is_none() {
        return;
    }
    let value = history_state_value(scope, args.this());
    rv.set(value);
}

/// 返回 Navigation 当前历史条目。
///
/// 参数：`scope` 为当前 V8 作用域，`args` 携带 Navigation receiver，`rv` 为 getter 返回槽。
/// 返回值：在 `rv` 写入当前条目或规范要求的 null/undefined；无 Rust 返回值。
/// 错误：无 Rust 错误；非活动文档、不透明源和初始空文档按既有规范分支返回。
/// 注意事项：跨 Realm 访问仍通过对应 Window 的 entry wrapper。
pub(super) fn navigation_current_entry_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let owner = runtime_window_owner(scope, args.this());
    if !navigation_document_is_active(scope, owner)
        && !navigation_error_event_active(scope, args.this())
    {
        rv.set(v8::null(scope).into());
        return;
    }
    if navigation_document_has_opaque_origin(scope, owner)
        || super::super::navigation_window::navigation_document_is_initial_empty(scope, owner)
    {
        rv.set(v8::null(scope).into());
        return;
    }
    rv.set(
        navigation_current_entry_value(scope, args.this())
            .unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

/// 返回 Navigation activation。
///
/// 参数：`scope` 为当前 V8 作用域，`args` 携带 Navigation receiver，`rv` 为 getter 返回槽。
/// 返回值：在 `rv` 写入 activation 或 null；无 Rust 返回值。
/// 错误：无 Rust 错误。
/// 注意事项：activation 状态由 Navigation 实例绑定的私有槽提供。
pub(super) fn navigation_activation_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(
        navigation_activation_value(scope, args.this()).unwrap_or_else(|| v8::null(scope).into()),
    );
}

/// 返回 Navigation transition。
///
/// 参数：`scope` 为当前 V8 作用域，`args` 携带 Navigation receiver，`rv` 为 getter 返回槽。
/// 返回值：在 `rv` 写入 transition 或 null；无 Rust 返回值。
/// 错误：无 Rust 错误。
/// 注意事项：transition 状态由 Navigation 实例绑定的私有槽提供。
pub(super) fn navigation_transition_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(
        navigation_transition_value(scope, args.this()).unwrap_or_else(|| v8::null(scope).into()),
    );
}

/// 返回 History 的 scrollRestoration 模式。
///
/// 参数：`scope` 为当前 V8 作用域，`args` 携带 History receiver，`rv` 为 getter 返回槽。
/// 返回值：在 `rv` 写入 auto/manual 字符串；无 Rust 返回值。
/// 错误：接收对象不属于完全活动文档时由既有校验处理。
/// 注意事项：未知或缺省的内部值仍按既有逻辑回退到 auto。
pub(super) fn history_scroll_restoration_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if require_fully_active_history_owner(scope, args.this()).is_none() {
        return;
    }
    let value = history_scroll_restoration_value(scope, args.this())
        .unwrap_or_else(|| v8str(scope, "auto").into());
    rv.set(value);
}

/// 设置 History 的 scrollRestoration 模式。
///
/// 参数：`scope` 为当前 V8 作用域，`args` 携带 History receiver 与待设置值，`_rv` 为忽略的返回槽。
/// 返回值：无；有效 auto/manual 值写入当前 History 状态。
/// 错误：非法值不修改状态；接收对象所属文档不活动时由既有校验处理。
/// 注意事项：字符串转换和大小写保持既有 WebIDL 行为。
pub(super) fn history_scroll_restoration_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(next_value) = args
        .get(0)
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
    else {
        return;
    };
    let Some(next_value) = ScrollRestoration::parse(&next_value) else {
        return;
    };
    if require_fully_active_history_owner(scope, args.this()).is_none() {
        return;
    }
    set_history_scroll_restoration(scope, args.this(), next_value.label());
}

#[cfg(test)]
mod tests {
    use super::ScrollRestoration;

    #[test]
    fn scroll_restoration_parses_standard_history_tokens() {
        assert_eq!(
            ScrollRestoration::parse("auto"),
            Some(ScrollRestoration::Auto)
        );
        assert_eq!(
            ScrollRestoration::parse("manual"),
            Some(ScrollRestoration::Manual)
        );
        assert_eq!(ScrollRestoration::parse("Auto"), None);
        assert_eq!(ScrollRestoration::parse("invalid"), None);
    }

    #[test]
    fn scroll_restoration_labels_use_web_exposed_tokens() {
        assert_eq!(ScrollRestoration::Auto.label(), "auto");
        assert_eq!(ScrollRestoration::Manual.label(), "manual");
    }
}
