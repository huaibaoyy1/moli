/// 读取原生Navigator数据；scope/args为调用Realm和合法receiver，rv返回profile字段或原始值；非法receiver抛TypeError，配置缺失时保留宿主回退。
fn navigator_runtime_data_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(backing) = navigator_runtime_data_object(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let Some(key) = callback_data_item(
        scope,
        &args,
        NAVIGATOR_RUNTIME_DATA_KEYS,
        "Navigator runtime data keys",
    ) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    if matches!(key, "doNotTrack" | "maxTouchPoints")
        && let Some(profile) = crate::fingerprint_profile::for_object(scope, args.this())
        && let Some(value) = profile.section("navigator").and_then(|section| section.get(key))
    {
        match key {
            "doNotTrack" if value.is_null() || value.is_string() => {
                if let Some(value) = crate::fingerprint_profile::value(scope, value) { rv.set(value); return; }
            }
            "maxTouchPoints" => {
                if let Some(value) = value.as_f64().filter(|value| value.is_finite() && *value >= 0.0 && *value <= u32::MAX as f64 && value.fract() == 0.0) { rv.set_uint32(value as u32); return; }
            }
            _ => {}
        }
    }
    if matches!(key, "language" | "languages" | "userAgentData")
        && let Some(identity) = worker_navigator_identity(scope, backing)
    {
        match key {
            "language" => {
                if let Some(value) = v8_string(scope, identity.language()) {
                    rv.set(value.into());
                }
                return;
            }
            "userAgentData" => {
                // Like Chromium, each access takes a metadata snapshot. An
                // already held NavigatorUAData keeps its original values.
                rv.set(build_navigator_ua_data_object(scope, &identity).into());
                return;
            }
            "languages" => {
                let previous = get_private_value(scope, backing, NAVIGATOR_ACCEPT_LANGUAGE_SLOT)
                    .and_then(|value| value.to_string(scope))
                    .map(|value| value.to_rust_string_lossy(scope));
                if previous.as_deref() != Some(identity.accept_language()) {
                    if let Some(value) = v8_string(scope, identity.accept_language()) {
                        set_private_value(
                            scope,
                            backing,
                            NAVIGATOR_ACCEPT_LANGUAGE_SLOT,
                            value.into(),
                        );
                    }
                    let _ = backing.set(
                        scope,
                        v8str(scope, "languages").into(),
                        v8::undefined(scope).into(),
                    );
                }
            }
            _ => unreachable!(),
        }
    }
    if let Some(subobject) = NavigatorSubobject::from_key(key) {
        match ensure_navigator_subobject(scope, backing, subobject) {
            Ok(value) => rv.set(value),
            Err(error) => throw_type_error(scope, &error.to_string()),
        }
        return;
    }
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let host = unsafe { &*host_ptr };
        match key {
            "onLine" => {
                rv.set_bool(host.navigator_online());
                return;
            }
            "maxTouchPoints" => {
                rv.set_uint32(host.navigator_overrides().max_touch_points);
                return;
            }
            _ => {}
        }
    }
    if key == "webdriver" && navigator_query_overrides(scope).automation {
        rv.set_bool(true);
        return;
    }
    if key == "hardwareConcurrency"
        && let Some(value) = navigator_query_overrides(scope).hardware_concurrency
    {
        rv.set_uint32(value.get());
        return;
    }
    match backing.get(scope, v8str(scope, key).into()) {
        Some(value) => rv.set(value),
        None => rv.set(v8::undefined(scope).into()),
    }
}

fn navigator_query_overrides(
    scope: &mut v8::PinScope<'_, '_>,
) -> moli_page_types::NavigatorQueryOverrides {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        return unsafe { &*host_ptr }.navigator_overrides().queries;
    }
    #[cfg(feature = "devtools-protocol")]
    {
        scope
            .get_slot::<std::rc::Rc<std::cell::RefCell<moli_page_types::NavigatorEmulationSessions>>>()
            .map(|sessions| sessions.borrow().effective())
            .unwrap_or_default()
    }
    #[cfg(not(feature = "devtools-protocol"))]
    { moli_page_types::NavigatorQueryOverrides::default() }
}

fn navigator_cookie_enabled_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !navigator_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let enabled = context_host_ptr_from_global_bridge(scope)
        .is_some_and(|host_ptr| unsafe { (&*host_ptr).browser_cookie_enabled() });
    rv.set(v8::Boolean::new(scope, enabled).into());
}

pub(in crate::context_bootstrap) fn navigator_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    navigator: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::Navigator::is_instance(scope, navigator)
}

pub(crate) fn current_protocol_user_gesture_activation(scope: &mut v8::PinScope<'_, '_>) -> bool {
    context_host_ptr_from_global_bridge(scope)
        .is_some_and(|host_ptr| unsafe { (&*host_ptr).protocol_user_gesture_activation() })
}

/// `UserActivation.prototype.hasBeenActive` getter：返回页面是否收到过可信激活输入。
///
/// 非 UserActivation receiver 抛 `TypeError: Illegal invocation`（声明未启用 receiver 元数据，由本 callback 负责品牌检查）。
fn navigator_user_activation_has_been_active_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    user_activation_getter(scope, args, rv, |host| host.has_sticky_user_activation());
}

/// `UserActivation.prototype.isActive` getter：返回当前是否处于瞬时激活（可信输入后 5 秒内）。receiver 错误同上。
fn navigator_user_activation_is_active_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    user_activation_getter(scope, args, rv, |host| host.has_transient_user_activation());
}

/// 两个 UserActivation getter 的共用流程：品牌检查后读取所属 host 的激活状态；没有 host（已脱离）时返回 false。
fn user_activation_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    read: impl FnOnce(&crate::native_bridge::JsContextHost) -> bool,
) {
    if !web_api_interfaces::UserActivation::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let active = context_host_ptr_from_global_bridge(scope).is_some_and(|host_ptr| read(unsafe { &*host_ptr }));
    rv.set(v8::Boolean::new(scope, active).into());
}

fn navigator_connection_save_data_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !navigator_connection_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set_bool(
        navigator_query_overrides(scope)
            .data_saver
            .unwrap_or(DEFAULT_CONNECTION_SAVE_DATA),
    );
}

fn navigator_connection_event_target_noop_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !navigator_connection_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
    }
}

fn navigator_get_autoplay_policy_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !navigator_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if args.length() == 0 {
        throw_type_error(
            scope,
            "Failed to execute 'getAutoplayPolicy': 1 argument required",
        );
        return;
    }

    let argument = args.get(0);
    let supported = if let Ok(object) = v8::Local::<v8::Object>::try_from(argument) {
        let is_media_element =
            crate::native_bridge::node_runtime_and_handle_from_object_or_detached(scope, object)
                .ok()
                .is_some_and(|(runtime_ptr, handle)| {
                    unsafe { &*runtime_ptr }
                        .dom_host()
                        .node(handle)
                        .and_then(crate::dom::native::Node::as_element)
                        .is_some_and(|element| {
                            element.is_html_element("audio") || element.is_html_element("video")
                        })
                });
        is_media_element || super::super::web_audio_runtime::is_audio_context_object(scope, object)
    } else {
        argument.to_string(scope).is_some_and(|value| {
            matches!(
                value.to_rust_string_lossy(scope).as_str(),
                "mediaelement" | "audiocontext"
            )
        })
    };

    if !supported {
        throw_type_error(
            scope,
            "Failed to execute 'getAutoplayPolicy': unsupported argument",
        );
        return;
    }
    if let Some(policy) = v8_string(scope, "allowed") {
        rv.set(policy.into());
    }
}

fn navigator_connection_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::NetworkInformation::is_instance(scope, receiver)
}

