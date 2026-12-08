use super::*;
use crate::context_bootstrap::bulk_surface::{bulk_getter_callback, bulk_setter_callback};

fn anchor_url_string_function_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    parse_failure_value: &'static str,
    project: impl FnOnce(&url::Url) -> String,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        rv.set_empty_string();
        return;
    };
    let value = parsed_url_like_attribute(unsafe { &*runtime_ptr }, handle, "href")
        .map(|url| project(&url))
        .unwrap_or_else(|| parse_failure_value.to_owned());
    if let Some(value) = v8_string(scope, &value) {
        rv.set(value.into());
    } else {
        rv.set_empty_string();
    }
}

pub(super) fn anchor_href_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_null();
        return;
    };
    let value = resolve_url_like_attribute(unsafe { &*runtime_ptr }, handle, "href");
    match v8_string(scope, &value) {
        Some(value) => rv.set(value.into()),
        None => rv.set_null(),
    }
}

pub(super) fn anchor_href_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    hyperlink_href_setter_function(scope, args, "HTMLAnchorElement", &mut rv);
}

fn area_href_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    hyperlink_href_setter_function(scope, args, "HTMLAreaElement", &mut rv);
}

fn base_href_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    hyperlink_href_setter_function(scope, args, "HTMLBaseElement", &mut rv);
}

fn link_href_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    hyperlink_href_setter_function(scope, args, "HTMLLinkElement", &mut rv);
}

fn hyperlink_href_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    owner: &'static str,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        return;
    };
    let Some(value) = property_usv_string_value(scope, args.get(0), owner, "href") else {
        return;
    };
    set_reflected_attribute(scope, runtime_ptr, handle, "href", &value);
    rv.set_undefined();
}

pub(super) fn html_referrer_policy_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_null();
        return;
    };
    if !node_is_element(unsafe { &*runtime_ptr }, handle) {
        rv.set_undefined();
        return;
    }
    let value =
        element_attribute(unsafe { &*runtime_ptr }, handle, "referrerpolicy").unwrap_or_default();
    let Some(value) = v8_string(scope, canonical_referrer_policy_value(&value)) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

fn html_cross_origin_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_null();
        return;
    };
    if !node_is_element(unsafe { &*runtime_ptr }, handle) {
        rv.set_undefined();
        return;
    }
    match element_attribute(unsafe { &*runtime_ptr }, handle, "crossorigin") {
        Some(value) => {
            let Some(value) = v8_string(scope, canonical_cross_origin_value(&value)) else {
                rv.set_null();
                return;
            };
            rv.set(value.into());
        }
        None => rv.set_null(),
    }
}

fn set_html_cross_origin_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    value: v8::Local<'s, v8::Value>,
    owner: &'static str,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        return;
    };
    if value.is_null() || value.is_undefined() {
        remove_reflected_attribute(scope, runtime_ptr, handle, "crossorigin");
        return;
    }
    let Some(value) = property_dom_string_value(scope, value, owner, "crossOrigin") else {
        return;
    };
    set_reflected_attribute(scope, runtime_ptr, handle, "crossorigin", &value);
}

fn html_cross_origin_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(descriptor) =
        CrossOriginReflection::descriptor_from_callback_data(scope, args.data())
    {
        set_html_cross_origin_for_receiver(scope, args.this(), args.get(0), descriptor.interface);
    }
    rv.set_undefined();
}

/// 用 `scope` 读取 `args` 中 iframe 的无命名空间 loading 并规范化后写入 `rv`，沿用原节点错误出口。
fn html_loading_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_null();
        return;
    };
    if !node_is_element(unsafe { &*runtime_ptr }, handle) {
        rv.set_undefined();
        return;
    }
    let value = (unsafe { &*runtime_ptr }).dom_host().get_attribute_ns(handle, None, "loading").unwrap_or_default();
    let Some(value) = v8_string(scope, canonical_loading_value(&value)) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

/// 用 `scope` 读取 `args` 中图像的无命名空间 loading，缺失返回 eager，原节点或分配失败时给 `rv` 写入空字符串。
fn image_loading_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_empty_string();
        return;
    };
    let value = (unsafe { &*runtime_ptr }).dom_host().get_attribute_ns(handle, None, "loading")
        .unwrap_or_else(|| "eager".to_owned());
    let Some(value) = v8_string(scope, &value) else {
        rv.set_empty_string();
        return;
    };
    rv.set(value.into());
}

fn set_html_loading_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    value: v8::Local<'s, v8::Value>,
    owner: &'static str,
) -> Option<(*mut JsContextHost, DomHandle, String)> {
    let value = property_dom_string_value(scope, value, owner, "loading")?;
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        return None;
    };
    set_reflected_attribute(scope, runtime_ptr, handle, "loading", &value);
    Some((runtime_ptr, handle, value))
}

fn image_loading_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some((runtime_ptr, handle, value)) =
        set_html_loading_for_receiver(scope, args.this(), args.get(0), "HTMLImageElement")
        && !value.trim().eq_ignore_ascii_case("lazy")
    {
        queue_image_load_event_for_loading_change(scope, runtime_ptr, handle);
    }
    rv.set_undefined();
}

pub(super) fn anchor_type_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    attribute_property_getter_from_object_or_detached(scope, args.this(), "type", rv);
}

pub(super) fn anchor_type_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    set_dom_string_attribute_property_on_object(
        scope,
        args.this(),
        "type",
        args.get(0),
        "HTMLAnchorElement",
        "type",
    );
    rv.set_undefined();
}

pub(super) fn anchor_host_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    anchor_url_string_function_getter(
        scope,
        args.this(),
        "",
        |url| {
            url.host_str()
                .map(|host| {
                    url.port()
                        .map(|port| format!("{host}:{port}"))
                        .unwrap_or_else(|| host.to_owned())
                })
                .unwrap_or_default()
        },
        rv,
    );
}

fn hyperlink_url_setter_input<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    property: &'static str,
) -> Option<(*mut JsContextHost, DomHandle, url::Url, String)> {
    node_runtime_and_handle_from_object_or_detached(scope, args.this()).ok()?;
    let value =
        property_usv_string_value(scope, args.get(0), "HTMLHyperlinkElementUtils", property)?;
    // Conversion can change href, the document's base, or the node's owner.
    // Resolve the current node and URL only after those script side effects.
    let (runtime_ptr, handle) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this()).ok()?;
    let url = parsed_url_like_attribute(unsafe { &*runtime_ptr }, handle, "href")?;
    Some((runtime_ptr, handle, url, value))
}

pub(super) fn anchor_host_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle, mut url, value)) =
        hyperlink_url_setter_input(scope, &args, "host")
    else {
        return;
    };
    if url.cannot_be_a_base() {
        return;
    }
    moli_url::components::set_host(&mut url, &value);
    // HTML updates href even when component parsing leaves the URL unchanged.
    set_resolved_url_attribute(scope, runtime_ptr, handle, "href", &url);
    rv.set_undefined();
}

pub(super) fn anchor_hostname_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    anchor_url_string_function_getter(
        scope,
        args.this(),
        "",
        |url| url.host_str().unwrap_or_default().to_owned(),
        rv,
    );
}

pub(super) fn anchor_hostname_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle, mut url, value)) =
        hyperlink_url_setter_input(scope, &args, "hostname")
    else {
        return;
    };
    if url.cannot_be_a_base() {
        return;
    }
    moli_url::components::set_hostname(&mut url, &value);
    // HTML updates href even when component parsing leaves the URL unchanged.
    set_resolved_url_attribute(scope, runtime_ptr, handle, "href", &url);
    rv.set_undefined();
}

pub(super) fn anchor_port_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    anchor_url_string_function_getter(
        scope,
        args.this(),
        "",
        |url| url.port().map(|port| port.to_string()).unwrap_or_default(),
        rv,
    );
}

pub(super) fn anchor_port_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle, mut url, value)) =
        hyperlink_url_setter_input(scope, &args, "port")
    else {
        return;
    };
    if !anchor_url_can_have_userinfo(&url) {
        return;
    }
    moli_url::components::set_port(&mut url, &value);
    // HTML updates href even when component parsing leaves the URL unchanged.
    set_resolved_url_attribute(scope, runtime_ptr, handle, "href", &url);
    rv.set_undefined();
}

pub(super) fn anchor_pathname_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    anchor_url_string_function_getter(scope, args.this(), "", |url| url.path().to_owned(), rv);
}

pub(super) fn anchor_pathname_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle, mut url, value)) =
        hyperlink_url_setter_input(scope, &args, "pathname")
    else {
        return;
    };
    if url.cannot_be_a_base() {
        return;
    }
    moli_url::components::set_pathname(&mut url, &value);
    set_resolved_url_attribute(scope, runtime_ptr, handle, "href", &url);
    rv.set_undefined();
}

pub(super) fn anchor_search_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    anchor_url_string_function_getter(
        scope,
        args.this(),
        "",
        |url| url::quirks::search(url).to_owned(),
        rv,
    );
}

pub(super) fn anchor_search_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle, mut url, value)) =
        hyperlink_url_setter_input(scope, &args, "search")
    else {
        return;
    };
    url::quirks::set_search(&mut url, &value);
    set_resolved_url_attribute(scope, runtime_ptr, handle, "href", &url);
    rv.set_undefined();
}

pub(super) fn anchor_hash_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    anchor_url_string_function_getter(
        scope,
        args.this(),
        "",
        |url| url::quirks::hash(url).to_owned(),
        rv,
    );
}

pub(super) fn anchor_hash_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle, mut url, value)) =
        hyperlink_url_setter_input(scope, &args, "hash")
    else {
        return;
    };
    url::quirks::set_hash(&mut url, &value);
    set_resolved_url_attribute(scope, runtime_ptr, handle, "href", &url);
    rv.set_undefined();
}

pub(super) fn anchor_origin_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    anchor_url_string_function_getter(
        scope,
        args.this(),
        "",
        moli_url::origin_ascii_serialization,
        rv,
    );
}

pub(super) fn anchor_protocol_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    anchor_url_string_function_getter(
        scope,
        args.this(),
        ":",
        |url| format!("{}:", url.scheme()),
        rv,
    );
}

pub(super) fn anchor_protocol_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle, mut url, value)) =
        hyperlink_url_setter_input(scope, &args, "protocol")
    else {
        return;
    };
    let _ = url::quirks::set_protocol(&mut url, &value);
    // HTML updates href even when component parsing leaves the URL unchanged.
    set_resolved_url_attribute(scope, runtime_ptr, handle, "href", &url);
    rv.set_undefined();
}

pub(super) fn anchor_username_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    anchor_url_string_function_getter(scope, args.this(), "", |url| url.username().to_owned(), rv);
}

pub(super) fn anchor_username_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle, mut url, value)) =
        hyperlink_url_setter_input(scope, &args, "username")
    else {
        return;
    };
    if !anchor_url_can_have_userinfo(&url) {
        return;
    }
    let _ = url::quirks::set_username(&mut url, &value);
    set_resolved_url_attribute(scope, runtime_ptr, handle, "href", &url);
    rv.set_undefined();
}

pub(super) fn anchor_password_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    anchor_url_string_function_getter(
        scope,
        args.this(),
        "",
        |url| url.password().unwrap_or("").to_owned(),
        rv,
    );
}

pub(super) fn anchor_password_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle, mut url, value)) =
        hyperlink_url_setter_input(scope, &args, "password")
    else {
        return;
    };
    if !anchor_url_can_have_userinfo(&url) {
        return;
    }
    let _ = url::quirks::set_password(&mut url, &value);
    set_resolved_url_attribute(scope, runtime_ptr, handle, "href", &url);
    rv.set_undefined();
}

fn anchor_url_can_have_userinfo(url: &url::Url) -> bool {
    url.scheme() != "file" && url.host_str().is_some_and(|host| !host.is_empty())
}

fn reflected_url_attribute_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    name: &str,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        if let Some(value) = v8_string(scope, "") {
            rv.set(value.into());
        } else {
            rv.set_null();
        }
        return;
    };
    let value = resolve_url_like_attribute(unsafe { &*runtime_ptr }, handle, name);
    match v8_string(scope, &value) {
        Some(value) => rv.set(value.into()),
        None => rv.set_null(),
    }
}

