use super::*;
use crate::webidl;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Image")]
struct ImageConstructorArgs {
    width: Option<u32>,
    height: Option<u32>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Audio")]
struct AudioConstructorArgs {
    src: Option<String>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Option")]
struct OptionConstructorArgs {
    #[webidl(default = "")]
    text: String,
    value: Option<String>,
    #[webidl(default = false)]
    default_selected: bool,
    #[webidl(default = false)]
    selected: bool,
}

pub(in crate::context_bootstrap) fn image_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<ImageConstructorArgs>(scope, &args) else {
        rv.set_undefined();
        return;
    };
    let width = parsed.width.map(|width| width.to_string());
    let height = parsed.height.map(|height| height.to_string());
    let attributes: Vec<_> = [("width", &width), ("height", &height)].into_iter().filter_map(|(name, value)| Some((name, value.as_deref()?))).collect();
    if let Some((image, ..)) = crate::native_bridge::document::new_html_element(scope, "img", &attributes, "") { rv.set(image.into()); }
}

pub(in crate::context_bootstrap) fn audio_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<AudioConstructorArgs>(scope, &args) else {
        rv.set_undefined();
        return;
    };
    let mut attributes = vec![("preload", "auto")];
    if let Some(src) = parsed.src.as_deref() { attributes.push(("src", src)); }
    if let Some((audio, ..)) = crate::native_bridge::document::new_html_element(scope, "audio", &attributes, "") { rv.set(audio.into()); }
}

pub(in crate::context_bootstrap) fn option_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<OptionConstructorArgs>(scope, &args) else {
        rv.set_undefined();
        return;
    };
    let mut attributes = Vec::new();
    if let Some(value) = parsed.value.as_deref() { attributes.push(("value", value)); }
    if parsed.default_selected { attributes.push(("selected", "")); }
    let Some((option, runtime_ptr, handle)) = crate::native_bridge::document::new_html_element(scope, "option", &attributes, &parsed.text) else { return };
    // 规范要求按第四个参数覆盖选中状态，即使 `defaultSelected` 已写入 selected 属性。
    // SAFETY: 句柄刚由同一宿主创建，本次回调期间有效。
    let _ = unsafe { &mut *runtime_ptr }.set_selected_state_with_dirty(scope, runtime_ptr, handle, parsed.selected, false);
    rv.set(option.into());
}

/// 处理 HTML 元素构造器调用，并在进入自定义元素流程前校验 `new.target`。
///
/// 参数：`scope` 是当前 V8 作用域，`args` 包含构造参数和 `new.target`，
/// `rv` 用于写入构造结果。
/// 返回值：通过 `rv` 返回构造结果；函数本身无返回值。
/// 异常：宿主桥缺失、构造目标非法或自定义元素构造不合法时抛出 `TypeError`。
/// 注意事项：校验保留在原生回调入口，使公开 HTML 构造器可以保持普通函数而不依赖 Proxy。
pub(crate) fn html_element_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let active_constructor_name = args
        .data()
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_else(|| "HTMLElement".to_owned());
    if !args.is_construct_call() {
        // 这些接口在 IDL 中没有 HTMLConstructor，直接调用也只报不可构造。
        if matches!(active_constructor_name.as_str(), "HTMLUnknownElement" | "HTMLMediaElement" | "HTMLCameraElement" | "HTMLMicrophoneElement" | "HTMLUserMediaElement") {
            super::core::illegal_constructor_callback(scope, args, rv);
            return;
        }
        throw_type_error(
            scope,
            &format!(
                "Failed to construct '{active_constructor_name}': Please use the 'new' operator, \
                 this DOM object constructor cannot be called as a function."
            ),
        );
        return;
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        throw_type_error(
            scope,
            "Missing native bridge host for HTML element construction",
        );
        return;
    };
    let Ok(new_target) = v8::Local::<v8::Function>::try_from(args.new_target()) else {
        throw_type_error(scope, "Illegal constructor");
        return;
    };
    if custom_elements::is_direct_builtin_html_constructor(
        scope,
        &active_constructor_name,
        new_target,
    ) {
        throw_type_error(
            scope,
            &format!("Failed to construct '{active_constructor_name}': Illegal constructor"),
        );
        return;
    }
    if !custom_elements::html_constructor_new_target_passes_early_sanity(
        scope,
        host_ptr,
        new_target,
        &active_constructor_name,
    ) {
        let definition = unsafe { &*host_ptr }.custom_element_definition_for_constructor(scope, new_target);
        let reason = match definition {
            Some((registry, _, None)) if !registry.is_scoped() => "Illegal constructor: autonomous custom elements must extend HTMLElement",
            Some((registry, _, Some(_))) if !registry.is_scoped() => "Illegal constructor: localName does not match the HTML element interface",
            _ => "Illegal constructor",
        };
        // `Illegal ` 开头的正文不会自动补前缀，这里写全。
        throw_type_error(scope, &format!("Failed to construct '{active_constructor_name}': {reason}"));
        return;
    }
    match unsafe { &mut *host_ptr }.take_pending_custom_element_wrapper_for(scope, new_target) {
        Some(custom_elements::PendingCustomElementConstruction::Wrapper(wrapper, _handle)) => {
            custom_elements::set_wrapper_custom_element_constructor_prototype(
                scope, wrapper, new_target,
            );
            rv.set(wrapper.into());
        }
        Some(custom_elements::PendingCustomElementConstruction::AlreadyConstructed(handle)) => {
            custom_elements::throw_already_constructed_custom_element_error(scope, handle);
        }
        None => {
            match custom_elements::create_element_from_registered_constructor(
                scope,
                host_ptr,
                new_target,
                &active_constructor_name,
                args.this(),
            ) {
                Some(wrapper) => {
                    rv.set(wrapper.into());
                }
                None => {
                    throw_type_error(
                        scope,
                        "Illegal constructor",
                    );
                }
            }
        }
    }
}
