//! Chromium's small browser-vendor surface exposed to ordinary web pages.
//!
//! Chrome installs `chrome.loadTimes()` and `chrome.csi()` through a V8
//! extension, while the extensions bindings layer adds the legacy `chrome.app`
//! API to web-page contexts. Keep this separate from WebIDL APIs: these are
//! Chromium compatibility properties, not web-platform interfaces.

use super::{
    current_dom_time_millis, performance_runtime::current_window_navigation_timing_snapshot,
};
use crate::{
    host::HostTimerOwner,
    util::{
        context_host_ptr_from_global_bridge, get_private_value, set_private_value,
        throw_type_error, v8str,
    },
};
use anyhow::{Result, anyhow};
use moli_webapi_declare::WebApiObject;

const INSTALL_STATE_NOT_INSTALLED: &str = "not_installed";
const RUNNING_STATE_CANNOT_RUN: &str = "cannot_run";
/// 保存还没有 `app` 的 `chrome` 对象，等新文档提交时补上。
const DEFERRED_CHROME_APP_SLOT: &str = "__moliDeferredChromeApp";

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct ChromeInstallStateDeclaration {
    #[webapi(data_property = "DISABLED")]
    disabled: &'static str,
    #[webapi(data_property = "INSTALLED")]
    installed: &'static str,
    #[webapi(data_property = "NOT_INSTALLED")]
    not_installed: &'static str,
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct ChromeRunningStateDeclaration {
    #[webapi(data_property = "CANNOT_RUN")]
    cannot_run: &'static str,
    #[webapi(data_property = "READY_TO_RUN")]
    ready_to_run: &'static str,
    #[webapi(data_property = "RUNNING")]
    running: &'static str,
}

#[derive(WebApiObject)]
#[webapi(plain, enumerable)]
struct ChromeAppDeclaration<'scope> {
    #[webapi(
        native_data_property = "isInstalled",
        getter = chrome_value_getter,
        setter = chrome_value_empty_setter,
        data = v8::Boolean::new(scope, false)
    )]
    is_installed: (),
    #[webapi(method = "getDetails", length = 0, callback = chrome_app_get_details)]
    get_details: (),
    #[webapi(
        method = "getIsInstalled",
        length = 0,
        callback = chrome_app_get_is_installed
    )]
    get_is_installed: (),
    #[webapi(method = "installState", length = 0, callback = chrome_app_install_state)]
    install_state_method: (),
    #[webapi(method = "runningState", length = 0, callback = chrome_app_running_state)]
    running_state_method: (),
    #[webapi(data_property = "InstallState")]
    install_state: v8::Local<'scope, v8::Object>,
    #[webapi(data_property = "RunningState")]
    running_state: v8::Local<'scope, v8::Object>,
}

/// 为global所属原生Realm安装Chrome表面；scope须已绑定owner，返回安装结果，V8创建失败报错；有新文档待载入的子Realm先只安装计时接口，
/// 文档提交时由 [`install_deferred_chrome_app`] 补上 `app`。
pub(in crate::context_bootstrap) fn install_chrome_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let chrome = v8::Object::new(scope);
    let load_times = v8::Function::builder(chrome_load_times)
        .length(0)
        .build(scope)
        .ok_or_else(|| anyhow!("failed to create chrome.loadTimes"))?;
    let csi = v8::Function::builder(chrome_csi)
        .length(0)
        .build(scope)
        .ok_or_else(|| anyhow!("failed to create chrome.csi"))?;
    define_chrome_member(scope, chrome, "loadTimes", load_times.into())?;
    define_chrome_member(scope, chrome, "csi", csi.into())?;
    let app_available = super::window_accessors::window_child_context_handle(scope, global)
        .map(|handle| context_host_ptr_from_global_bridge(scope).is_some_and(|host| unsafe { &*host }.child_chrome_app_available(handle)))
        .unwrap_or(true);
    if app_available {
        install_chrome_app(scope, chrome)?;
    } else {
        set_private_value(scope, global, DEFERRED_CHROME_APP_SLOT, chrome.into());
    }
    define_window_chrome(scope, global, chrome)
}

/// 子 Window 沿用初始空白页的 Realm 提交新文档时补上 `chrome.app`；已有 `app` 或 Realm 未推迟安装时不做任何事。
///
/// 与 Chrome 一致：`chrome` 仍是原来的对象；页面已把它删掉时新建一个只含 `app` 的，换成别的值时不动新值。
pub(crate) fn install_deferred_chrome_app<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let Some(chrome) = get_private_value(scope, global, DEFERRED_CHROME_APP_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return Ok(());
    };
    let undefined = v8::undefined(scope).into();
    set_private_value(scope, global, DEFERRED_CHROME_APP_SLOT, undefined);
    if global.has_own_property(scope, v8str(scope, "chrome").into()) == Some(false) {
        let chrome = v8::Object::new(scope);
        install_chrome_app(scope, chrome)?;
        return define_window_chrome(scope, global, chrome);
    }
    install_chrome_app(scope, chrome)
}

fn install_chrome_app<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    chrome: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let install_state =
        ChromeInstallStateDeclaration::new("disabled", "installed", INSTALL_STATE_NOT_INSTALLED)
            .bind(scope)
            .map_err(|error| anyhow!("failed to create chrome.app.InstallState: {error}"))?;
    let running_state =
        ChromeRunningStateDeclaration::new(RUNNING_STATE_CANNOT_RUN, "ready_to_run", "running")
            .bind(scope)
            .map_err(|error| anyhow!("failed to create chrome.app.RunningState: {error}"))?;
    let app = ChromeAppDeclaration::new(install_state, running_state)
        .bind(scope)
        .map_err(|error| anyhow!("failed to create chrome.app: {error}"))?;
    define_chrome_member(scope, chrome, "app", app.into())
}

fn define_window_chrome<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    chrome: v8::Local<'s, v8::Object>,
) -> Result<()> {
    global
        .define_own_property(
            scope,
            v8str(scope, "chrome").into(),
            chrome.into(),
            v8::PropertyAttribute::NONE,
        )
        .unwrap_or(false)
        .then_some(())
        .ok_or_else(|| anyhow!("failed to define window.chrome"))
}

fn define_chrome_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    chrome: v8::Local<'s, v8::Object>,
    name: &'static str,
    value: v8::Local<'s, v8::Value>,
) -> Result<()> {
    chrome
        .create_data_property(scope, v8str(scope, name).into(), value)
        .unwrap_or(false)
        .then_some(())
        .ok_or_else(|| anyhow!("failed to define chrome.{name}"))
}

fn define_chrome_snapshot_property<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &'static str,
    value: v8::Local<'s, v8::Value>,
) -> Result<()> {
    object
        .set_native_data_property_with_configuration(
            scope,
            v8str(scope, name).into(),
            v8::NativeDataPropertyConfiguration::new(chrome_value_getter)
                .setter(chrome_value_empty_setter)
                .data(value),
        )
        .unwrap_or(false)
        .then_some(())
        .ok_or_else(|| anyhow!("failed to define chrome timing property {name}"))
}

fn chrome_value_getter<'s>(
    _scope: &mut v8::PinScope<'s, '_>,
    _name: v8::Local<'s, v8::Name>,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(args.data());
}

fn chrome_value_empty_setter<'s>(
    _scope: &mut v8::PinScope<'s, '_>,
    _name: v8::Local<'s, v8::Name>,
    _value: v8::Local<'s, v8::Value>,
    _args: v8::PropertyCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, ()>,
) {
}

fn chrome_load_times<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set_null();
    let Some(timing) = current_window_navigation_timing_snapshot(scope) else {
        return;
    };
    let result = v8::Object::new(scope);
    let start_seconds = completed_epoch_seconds(timing.time_origin_millis, Some(0.0));
    let finish_document_seconds = completed_epoch_seconds(
        timing.time_origin_millis,
        timing.dom_content_loaded_end_millis,
    );
    let finish_load_seconds =
        completed_epoch_seconds(timing.time_origin_millis, timing.load_event_end_millis);
    let navigation_type = chrome_navigation_type(&timing.navigation_type);

    // 非网络文档没有响应信息，两个协议字段都是 unknown；明文连接没有协商，只有连接协议已知。
    let connection = scope.get_current_context().get_slot::<moli_time::NavigationResponse>().map(|response| response.protocol).filter(|protocol| !protocol.is_empty()).unwrap_or("unknown");
    let multiplexed = matches!(connection, "h2" | "h3");
    let secure = connection != "unknown" && crate::native_bridge::WindowEnvironmentSettings::for_current_realm(scope).is_some_and(|settings| settings.origin().ascii_serialization().starts_with("https:"));
    let negotiated = if multiplexed || secure { connection } else { "unknown" };

    let properties = [
        ("requestTime", v8::Number::new(scope, start_seconds).into()),
        (
            "startLoadTime",
            v8::Number::new(scope, start_seconds).into(),
        ),
        (
            "commitLoadTime",
            v8::Number::new(scope, start_seconds).into(),
        ),
        (
            "finishDocumentLoadTime",
            v8::Number::new(scope, finish_document_seconds).into(),
        ),
        (
            "finishLoadTime",
            v8::Number::new(scope, finish_load_seconds).into(),
        ),
        ("firstPaintTime", v8::Number::new(scope, 0.0).into()),
        (
            "firstPaintAfterLoadTime",
            v8::Number::new(scope, 0.0).into(),
        ),
        ("navigationType", v8str(scope, navigation_type).into()),
        ("wasFetchedViaSpdy", v8::Boolean::new(scope, multiplexed).into()),
        ("wasNpnNegotiated", v8::Boolean::new(scope, negotiated != "unknown").into()),
        ("npnNegotiatedProtocol", v8str(scope, negotiated).into()),
        (
            "wasAlternateProtocolAvailable",
            v8::Boolean::new(scope, false).into(),
        ),
        ("connectionInfo", v8str(scope, connection).into()),
    ];
    for (name, value) in properties {
        if define_chrome_snapshot_property(scope, result, name, value).is_err() {
            return;
        }
    }
    rv.set(result.into());
}

fn chrome_csi<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set_null();
    let Some(timing) = current_window_navigation_timing_snapshot(scope) else {
        return;
    };
    let result = v8::Object::new(scope);
    let onload_millis = completed_epoch_millis(
        timing.time_origin_millis,
        timing.dom_content_loaded_end_millis,
    );
    let transition = chrome_csi_transition(&timing.navigation_type);
    let page_time = current_dom_time_millis(scope).max(0.0);
    let properties = [
        (
            "startE",
            v8::Number::new(scope, completed_epoch_millis(timing.time_origin_millis, Some(0.0))).into(),
        ),
        ("onloadT", v8::Number::new(scope, onload_millis).into()),
        (
            "pageT",
            v8::Number::new(
                scope,
                page_time,
            )
            .into(),
        ),
        ("tran", v8::Integer::new(scope, transition).into()),
    ];
    for (name, value) in properties {
        if define_chrome_snapshot_property(scope, result, name, value).is_err() {
            return;
        }
    }
    rv.set(result.into());
}

fn completed_epoch_seconds(time_origin_millis: f64, relative_millis: Option<f64>) -> f64 {
    completed_epoch_millis(time_origin_millis, relative_millis) / 1_000.0
}

/// 换算里程碑的epoch毫秒；参数为已收敛的原点及相对毫秒，未发生时返回0。Chrome这两个接口取自整毫秒的PerformanceTiming，故截去小数。
fn completed_epoch_millis(time_origin_millis: f64, relative_millis: Option<f64>) -> f64 {
    relative_millis
        .map(|relative| (time_origin_millis + relative).trunc())
        .unwrap_or(0.0)
}

fn chrome_navigation_type(navigation_type: &str) -> &'static str {
    match navigation_type {
        "reload" => "Reload",
        "traverse" => "BackForward",
        _ => "Other",
    }
}

fn chrome_csi_transition(navigation_type: &str) -> i32 {
    match navigation_type {
        "reload" => 16,
        "traverse" => 6,
        _ => 15,
    }
}

fn reject_chrome_app_arguments(
    scope: &mut v8::PinScope<'_, '_>,
    args: &v8::FunctionCallbackArguments<'_>,
    method: &'static str,
) -> bool {
    if args.length() == 0 {
        return false;
    }
    throw_type_error(scope, &format!("Error in invocation of app.{method}(): "));
    true
}

fn chrome_app_get_details<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if reject_chrome_app_arguments(scope, &args, "getDetails") {
        return;
    }
    rv.set_null();
}

fn chrome_app_get_is_installed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if reject_chrome_app_arguments(scope, &args, "getIsInstalled") {
        return;
    }
    rv.set(v8::Boolean::new(scope, false).into());
}

fn chrome_app_running_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if reject_chrome_app_arguments(scope, &args, "runningState") {
        return;
    }
    rv.set(v8str(scope, RUNNING_STATE_CANNOT_RUN).into());
}

fn chrome_app_install_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if args.length() == 0 {
        rv.set_undefined();
        return;
    }
    let callback = if args.length() == 1 {
        v8::Local::<v8::Function>::try_from(args.get(0)).ok()
    } else {
        None
    };
    let Some(callback) = callback else {
        throw_type_error(
            scope,
            "Error in invocation of app.installState(function callback): ",
        );
        return;
    };
    let trampoline = v8::Function::builder(run_chrome_app_install_state_callback)
        .data(callback.into())
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .build(scope)
        .expect("chrome.app.installState callback trampoline should allocate");
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        unsafe { &mut *host_ptr }.queue_timeout(
            scope,
            trampoline,
            0,
            HostTimerOwner::Window,
            Vec::new(),
        );
    }
    rv.set_undefined();
}

fn run_chrome_app_install_state_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let callback = v8::Local::<v8::Function>::try_from(args.data())
        .expect("chrome.app.installState trampoline must retain its callback");
    let receiver = v8::undefined(scope);
    let state: v8::Local<'s, v8::Value> = v8str(scope, INSTALL_STATE_NOT_INSTALLED).into();
    let _ = crate::util::call_script_visible_function(
        scope,
        callback,
        receiver.into(),
        &[state],
        "chrome.app.installState callback",
    );
    rv.set_undefined();
}
