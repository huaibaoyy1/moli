//! Deprecated Chromium storage-quota compatibility callbacks.
//!
//! These methods are legacy surfaces, but their JavaScript arguments are
//! still Web IDL callback functions. Admission converts every callback in
//! argument order, captures its relevant/incumbent Realms, and publishes one
//! exact Window/Document task to the miscellaneous-platform task source.
//! Quota state is intentionally synthetic; scheduling, owner authorization,
//! task completion, and retry policy do not live in this module.

use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};
use moli_webidl_callback::WebIdlCallbackFunction;

use crate::{
    host::report_event_callback_exception,
    native_bridge::JsContextHost,
    page_task_queue::RendererPageMiscPlatformApiTaskKind,
    util::{
        context_host_ptr_from_global_bridge, get_private_value, set_private_value, throw_type_error,
        v8str,
    },
    webidl,
    window_webidl_callback::{
        WindowWebIdlCallbackFunction, WindowWebIdlCallbackFunctionOutcome,
        invoke_window_webidl_callback_function,
    },
};

use super::super::super::navigation_window::navigation_document_has_opaque_origin;

const STORAGE_QUOTA_BYTES: f64 = 1_073_741_824.0;
const STORAGE_USAGE_BYTES: f64 = 0.0;
const LEGACY_STORAGE_QUOTA_PROTOTYPE_SLOT: &str = "__moliLegacyStorageQuotaPrototype";

#[derive(Default, WebApiObject)]
#[webapi(prototype = "Object", interface = web_api_interfaces::DeprecatedStorageQuota)]
struct LegacyStorageQuotaObjectDeclaration {}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DeprecatedStorageQuota, enumerable)]
struct LegacyStorageQuotaPrototypeDeclaration {
    #[webapi(method, length = 1, callback = legacy_storage_quota_query_usage_and_quota_callback)]
    query_usage_and_quota: (),
    #[webapi(method, length = 1, callback = legacy_storage_quota_request_quota_callback)]
    request_quota: (),
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "DeprecatedStorageQuota.queryUsageAndQuota")]
struct LegacyStorageQuotaQueryArgs {
    #[webidl(required, converter = "callback_function")]
    success_callback: webidl::WebIdlCallbackFunction,
    #[webidl(nullable, converter = "callback_function")]
    error_callback: Option<webidl::WebIdlCallbackFunction>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "DeprecatedStorageQuota.requestQuota")]
struct LegacyStorageQuotaRequestArgs {
    #[webidl(required)]
    requested_quota: u64,
    #[webidl(nullable, converter = "callback_function")]
    success_callback: Option<webidl::WebIdlCallbackFunction>,
    #[webidl(nullable, converter = "callback_function")]
    error_callback: Option<webidl::WebIdlCallbackFunction>,
}

/// Immutable callback result retained until the exact miscellaneous-platform
/// task is selected.
#[derive(Clone, Copy, Debug)]
pub(crate) enum LegacyStorageQuotaCallbackOutcome {
    UsageAndQuota {
        usage: f64,
        quota: f64,
    },
    GrantedQuota {
        granted: f64,
    },
    Error {
        name: &'static str,
        message: &'static str,
    },
}

impl LegacyStorageQuotaCallbackOutcome {
    pub(crate) const fn kind(&self) -> RendererPageMiscPlatformApiTaskKind {
        match self {
            Self::UsageAndQuota { .. } => {
                RendererPageMiscPlatformApiTaskKind::LegacyStorageUsageAndQuota
            }
            Self::GrantedQuota { .. } => {
                RendererPageMiscPlatformApiTaskKind::LegacyStorageGrantedQuota
            }
            Self::Error { .. } => RendererPageMiscPlatformApiTaskKind::LegacyStorageError,
        }
    }
}

/// One-shot typed callback plus the result selected during admission.
pub(crate) struct LegacyStorageQuotaCallbackTask {
    callback: WindowWebIdlCallbackFunction,
    outcome: LegacyStorageQuotaCallbackOutcome,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LegacyStorageQuotaCallbackTaskEffect {
    CallbackInvoked,
    CallbackNotInvoked,
}

impl LegacyStorageQuotaCallbackTask {
    pub(crate) fn new(
        scope: &mut v8::PinScope<'_, '_>,
        host: &JsContextHost,
        callback: WebIdlCallbackFunction,
        outcome: LegacyStorageQuotaCallbackOutcome,
    ) -> Self {
        Self {
            callback: WindowWebIdlCallbackFunction::new(scope, host, callback),
            outcome,
        }
    }

    pub(crate) fn invoke(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
    ) -> LegacyStorageQuotaCallbackTaskEffect {
        let prepared = self.callback.prepare(scope);
        let relevant_identity = prepared.relevant_identity();
        let host = unsafe { &*host_ptr };
        if !prepared.is_current(host) {
            return LegacyStorageQuotaCallbackTaskEffect::CallbackNotInvoked;
        }
        let Some(relevant_context) = self.callback.relevant_context(scope) else {
            return LegacyStorageQuotaCallbackTaskEffect::CallbackNotInvoked;
        };
        let scope = &mut v8::ContextScope::new(scope, relevant_context);
        let arguments: Vec<v8::Local<'_, v8::Value>> = match self.outcome {
            LegacyStorageQuotaCallbackOutcome::UsageAndQuota { usage, quota } => vec![
                v8::Number::new(scope, usage).into(),
                v8::Number::new(scope, quota).into(),
            ],
            LegacyStorageQuotaCallbackOutcome::GrantedQuota { granted } => {
                vec![v8::Number::new(scope, granted).into()]
            }
            LegacyStorageQuotaCallbackOutcome::Error { name, message } => {
                vec![crate::context_bootstrap::new_dom_error_value(
                    scope, name, message,
                )]
            }
        };
        let receiver = v8::undefined(scope);
        match invoke_window_webidl_callback_function(
            scope,
            host_ptr,
            match self.outcome {
                LegacyStorageQuotaCallbackOutcome::UsageAndQuota { .. } => "StorageUsageCallback",
                LegacyStorageQuotaCallbackOutcome::GrantedQuota { .. } => "StorageQuotaCallback",
                LegacyStorageQuotaCallbackOutcome::Error { .. } => "StorageErrorCallback",
            },
            "deprecated storage quota callback threw",
            "deprecated storage quota callback",
            &prepared,
            receiver.into(),
            &arguments,
        ) {
            WindowWebIdlCallbackFunctionOutcome::Returned => {
                LegacyStorageQuotaCallbackTaskEffect::CallbackInvoked
            }
            WindowWebIdlCallbackFunctionOutcome::Threw(report) => {
                report_event_callback_exception(
                    scope,
                    host_ptr,
                    "deprecatedstoragequota",
                    relevant_identity,
                    None,
                    &report,
                );
                LegacyStorageQuotaCallbackTaskEffect::CallbackInvoked
            }
            WindowWebIdlCallbackFunctionOutcome::Retired => {
                LegacyStorageQuotaCallbackTaskEffect::CallbackNotInvoked
            }
        }
    }
}

/// 创建带 DeprecatedStorageQuota 品牌的实例并附加 Realm 隐藏原型；参数为当前V8作用域；返回实例或绑定错误；调用方勿发布构造器到global。
pub(in crate::context_bootstrap) fn build_legacy_storage_quota_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> anyhow::Result<v8::Local<'s, v8::Object>> {
    let object = LegacyStorageQuotaObjectDeclaration::default()
        .bind(scope)
        .map_err(|error| anyhow::anyhow!("failed to bind legacy StorageQuota object: {error}"))?;
    let prototype = legacy_storage_prototype(scope)?;
    if object.set_prototype(scope, prototype.into()) != Some(true) {
        anyhow::bail!("failed to install legacy StorageQuota prototype");
    }
    Ok(object)
}

/// 返回当前 Realm 缓存的隐藏 quota 原型；参数为V8作用域；返回私有原型或初始化错误；不安装全局构造器；全局private slot隔离Realm。
fn legacy_storage_prototype<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> anyhow::Result<v8::Local<'s, v8::Object>> {
    const INTERFACE: &str = "DeprecatedStorageQuota";
    let global = scope.get_current_context().global(scope);
    if let Some(prototype) = get_private_value(scope, global, LEGACY_STORAGE_QUOTA_PROTOTYPE_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        return Ok(prototype);
    }
    let function_template = v8::FunctionTemplate::builder(legacy_storage_interface_constructor_callback)
        .length(0)
        .build(scope);
    function_template.set_class_name(v8str(scope, INTERFACE));
    let prototype_template = function_template.prototype_template(scope);
    LegacyStorageQuotaPrototypeDeclaration::initialize_prototype_template(scope, prototype_template);
    let constructor = function_template
        .get_function(scope)
        .ok_or_else(|| anyhow::anyhow!("failed to create hidden `{INTERFACE}` constructor"))?;
    constructor.set_name(v8str(scope, INTERFACE));
    let prototype = constructor
        .get(scope, v8str(scope, "prototype").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .ok_or_else(|| anyhow::anyhow!("hidden `{INTERFACE}` has no prototype"))?;
    let tag = crate::util::v8_string(scope, INTERFACE)
        .ok_or_else(|| anyhow::anyhow!("failed to create `{INTERFACE}` tag"))?;
    let tag_installed = prototype
        .define_own_property(
            scope,
            v8::Symbol::get_to_string_tag(scope).into(),
            tag.into(),
            v8::PropertyAttribute::READ_ONLY | v8::PropertyAttribute::DONT_ENUM,
        )
        .unwrap_or(false);
    anyhow::ensure!(tag_installed, "failed to set `{INTERFACE}` toStringTag");
    // Chrome 不公开这个接口，原型上也没有 `constructor`。
    let _ = prototype.delete(scope, v8str(scope, "constructor").into());
    set_private_value(scope, global, LEGACY_STORAGE_QUOTA_PROTOTYPE_SLOT, prototype.into());
    Ok(prototype)
}

/// 拒绝直接构造旧 Storage 接口；参数为当前 Realm、构造 receiver 和返回槽；无返回值；调用时抛 TypeError；隐藏构造器不安装到全局。
fn legacy_storage_interface_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    throw_type_error(scope, "Illegal constructor");
}

/// 校验 StorageQuota receiver 后转交既有异步查询；参数为 Realm、receiver 和查询回调；无同步返回值；非法receiver抛TypeError；合法调用保留原 task queue。
/// 执行旧Quota用量查询；参数为Realm、品牌receiver及success/error callback；无同步返回；非法receiver或WebIDL参数错误抛TypeError；合法回调仍排入原task source。
fn legacy_storage_quota_query_usage_and_quota_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::DeprecatedStorageQuota::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<LegacyStorageQuotaQueryArgs>(scope, &args) else {
        return;
    };
    queue_legacy_storage_query(scope, Some(parsed.success_callback), parsed.error_callback);
}

/// 校验 StorageQuota receiver 后转交既有配额请求；参数为 Realm、receiver 和请求/回调；无同步返回值；非法receiver抛TypeError；不改变额度计算或排队。
/// 执行旧Quota额度请求；参数为Realm、品牌receiver及quota/callback参数；无同步返回；非法receiver或参数错误抛TypeError；保留既有额度合算和异步派发。
fn legacy_storage_quota_request_quota_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::DeprecatedStorageQuota::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<LegacyStorageQuotaRequestArgs>(scope, &args) else {
        return;
    };
    queue_legacy_storage_request(
        scope,
        parsed.requested_quota,
        parsed.success_callback,
        parsed.error_callback,
    );
}

fn queue_legacy_storage_query(
    scope: &mut v8::PinScope<'_, '_>,
    success_callback: Option<WebIdlCallbackFunction>,
    error_callback: Option<WebIdlCallbackFunction>,
) {
    let global = scope.get_current_context().global(scope);
    let opaque_origin = navigation_document_has_opaque_origin(scope, global);
    let selected = if opaque_origin {
        error_callback.map(|callback| {
            (
                callback,
                LegacyStorageQuotaCallbackOutcome::Error {
                    name: "NotSupportedError",
                    message:
                        "The implementation did not support the requested type of object or operation.",
                },
            )
        })
    } else {
        success_callback.map(|callback| {
            (
                callback,
                LegacyStorageQuotaCallbackOutcome::UsageAndQuota {
                    usage: STORAGE_USAGE_BYTES,
                    quota: STORAGE_QUOTA_BYTES,
                },
            )
        })
    };
    queue_legacy_storage_callback(scope, selected);
}

fn queue_legacy_storage_request(
    scope: &mut v8::PinScope<'_, '_>,
    requested_quota: u64,
    success_callback: Option<WebIdlCallbackFunction>,
    error_callback: Option<WebIdlCallbackFunction>,
) {
    let global = scope.get_current_context().global(scope);
    let opaque_origin = navigation_document_has_opaque_origin(scope, global);
    let selected = if opaque_origin {
        error_callback.map(|callback| {
            (
                callback,
                LegacyStorageQuotaCallbackOutcome::Error {
                    name: "AbortError",
                    message: "The user aborted a request.",
                },
            )
        })
    } else {
        success_callback.map(|callback| {
            (
                callback,
                LegacyStorageQuotaCallbackOutcome::GrantedQuota {
                    granted: (requested_quota as f64).min(STORAGE_QUOTA_BYTES),
                },
            )
        })
    };
    queue_legacy_storage_callback(scope, selected);
}

fn queue_legacy_storage_callback(
    scope: &mut v8::PinScope<'_, '_>,
    selected: Option<(WebIdlCallbackFunction, LegacyStorageQuotaCallbackOutcome)>,
) {
    let Some((callback, outcome)) = selected else {
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let _ = unsafe { &mut *host_ptr }
        .queue_legacy_storage_quota_callback_task(scope, callback, outcome);
}
