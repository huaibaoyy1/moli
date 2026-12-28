use crate::context_bootstrap::css_stylesheet_runtime::{css_style_sheet_disabled, set_css_style_sheet_disabled};

pub(in crate::native_bridge) fn style_disabled_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(sheet) = crate::native_bridge::element::style_sheet_for_element(scope, args.this()) {
        let disabled = css_style_sheet_disabled(scope, sheet);
        rv.set(v8::Boolean::new(scope, disabled).into());
        return;
    }
    rv.set(v8::Boolean::new(scope, false).into());
}

pub(in crate::native_bridge) fn style_disabled_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(sheet) = crate::native_bridge::element::style_sheet_for_element(scope, args.this()) {
        let disabled = args.get(0).boolean_value(scope);
        set_css_style_sheet_disabled(scope, sheet, disabled);
    }
    rv.set_undefined();
}
