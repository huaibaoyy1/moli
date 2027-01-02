use super::{
    SIMPLE_EVENT_TARGET_SLOT,
    simple_object_event_set_ordered_handler,
    structured_clone_value_for_storage,
};
use super::constructors::data_objects::{Type, convert, iterable_values};
use crate::web_api_interfaces;
use crate::{
    runtime::{
        ServiceWorkerNotificationMetadata, ServiceWorkerNotificationSnapshot,
        ServiceWorkerRegistrationId,
    },
    service_worker_runtime::ServiceWorkerNotificationAction,
    structured_clone::V8StructuredClonePayload,
    util::{
        callback_data_index_value, callback_data_item, context_host_ptr_from_global_bridge,
        get_private_value, set_private_value,
        throw_type_error, v8_string, v8str,
    },
    webidl,
};
use moli_webapi_declare::{ObjectLiteralDeclaration, WebApiFunctionTemplate, WebApiObject};
use url::Url;

const NOTIFICATION_TITLE_SLOT: &str = "__lmNotificationTitle";
const NOTIFICATION_DATA_SLOT: &str = "__lmNotificationData";
const NOTIFICATION_TAG_SLOT: &str = "__lmNotificationTag";
const NOTIFICATION_DIR_SLOT: &str = "__lmNotificationDir";
const NOTIFICATION_LANG_SLOT: &str = "__lmNotificationLang";
const NOTIFICATION_BODY_SLOT: &str = "__lmNotificationBody";
const NOTIFICATION_ICON_SLOT: &str = "__lmNotificationIcon";
const NOTIFICATION_IMAGE_SLOT: &str = "__lmNotificationImage";
const NOTIFICATION_BADGE_SLOT: &str = "__lmNotificationBadge";
const NOTIFICATION_VIBRATE_SLOT: &str = "__lmNotificationVibrate";
const NOTIFICATION_TIMESTAMP_SLOT: &str = "__lmNotificationTimestamp";
const NOTIFICATION_RENOTIFY_SLOT: &str = "__lmNotificationRenotify";
const NOTIFICATION_SILENT_SLOT: &str = "__lmNotificationSilent";
const NOTIFICATION_REQUIRE_INTERACTION_SLOT: &str = "__lmNotificationRequireInteraction";
const NOTIFICATION_ACTIONS_SLOT: &str = "__lmNotificationActions";
const NOTIFICATION_RECORD_ID_SLOT: &str = "__lmNotificationRecordId";
const NOTIFICATION_RECORD_REGISTRATION_ID_SLOT: &str = "__lmNotificationRecordRegistrationId";
const NOTIFICATION_LISTENERS_SLOT: &str = "__lmNotificationListeners";
const NOTIFICATION_ONCLICK_SLOT: &str = "__lmNotificationOnclick";
const NOTIFICATION_ONSHOW_SLOT: &str = "__lmNotificationOnshow";
const NOTIFICATION_ONERROR_SLOT: &str = "__lmNotificationOnerror";
const NOTIFICATION_ONCLOSE_SLOT: &str = "__lmNotificationOnclose";
const NOTIFICATION_MAX_ACTIONS: usize = 2;

#[derive(Clone, Copy)]
struct NotificationEventHandler {
    event_type: &'static str,
    slot_name: &'static str,
}

const NOTIFICATION_EVENT_HANDLERS: &[NotificationEventHandler] = &[
    NotificationEventHandler { event_type: "click", slot_name: NOTIFICATION_ONCLICK_SLOT },
    NotificationEventHandler { event_type: "show", slot_name: NOTIFICATION_ONSHOW_SLOT },
    NotificationEventHandler { event_type: "error", slot_name: NOTIFICATION_ONERROR_SLOT },
    NotificationEventHandler { event_type: "close", slot_name: NOTIFICATION_ONCLOSE_SLOT },
];

pub(crate) struct NotificationOptionsPayload {
    pub(crate) data: V8StructuredClonePayload,
    pub(crate) tag: String,
    pub(crate) metadata: ServiceWorkerNotificationMetadata,
    pub(crate) actions: Vec<ServiceWorkerNotificationAction>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Notification)]
struct NotificationObjectDeclaration<'scope> {
    #[webapi(slot = NOTIFICATION_TITLE_SLOT)]
    title: String,

    #[webapi(slot = NOTIFICATION_DATA_SLOT)]
    data: v8::Local<'scope, v8::Value>,

    #[webapi(slot = NOTIFICATION_TAG_SLOT)]
    tag: String,

    #[webapi(slot = NOTIFICATION_DIR_SLOT)]
    dir: String,

    #[webapi(slot = NOTIFICATION_LANG_SLOT)]
    lang: String,

    #[webapi(slot = NOTIFICATION_BODY_SLOT)]
    body: String,

    #[webapi(slot = NOTIFICATION_ICON_SLOT)]
    icon: String,

    #[webapi(slot = NOTIFICATION_IMAGE_SLOT)]
    image: String,

    #[webapi(slot = NOTIFICATION_BADGE_SLOT)]
    badge: String,

    #[webapi(slot = NOTIFICATION_VIBRATE_SLOT)]
    vibrate: v8::Local<'scope, v8::Value>,

    #[webapi(slot = NOTIFICATION_TIMESTAMP_SLOT)]
    timestamp: f64,

    #[webapi(slot = NOTIFICATION_RENOTIFY_SLOT)]
    renotify: bool,

    #[webapi(slot = NOTIFICATION_SILENT_SLOT)]
    silent: v8::Local<'scope, v8::Value>,

    #[webapi(slot = NOTIFICATION_REQUIRE_INTERACTION_SLOT)]
    require_interaction: bool,

    #[webapi(slot = NOTIFICATION_ACTIONS_SLOT)]
    actions: v8::Local<'scope, v8::Value>,

    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT, value = NOTIFICATION_LISTENERS_SLOT)]
    event_target_slot: (),


    #[webapi(slot = NOTIFICATION_ONCLICK_SLOT, init = "null")]
    onclick: (),

    #[webapi(slot = NOTIFICATION_ONSHOW_SLOT, init = "null")]
    onshow: (),

    #[webapi(slot = NOTIFICATION_ONERROR_SLOT, init = "null")]
    onerror: (),

    #[webapi(slot = NOTIFICATION_ONCLOSE_SLOT, init = "null")]
    onclose: (),

}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Notification)]
struct NotificationPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = notification_event_handler_getter_callback,
        setter = notification_event_handler_setter_callback,
        data = callback_data_index_value(scope, 0),
        enumerable
    )]
    onclick: (),

    #[webapi(
        accessor_property,
        getter = notification_event_handler_getter_callback,
        setter = notification_event_handler_setter_callback,
        data = callback_data_index_value(scope, 1),
        enumerable
    )]
    onshow: (),

    #[webapi(
        accessor_property,
        getter = notification_event_handler_getter_callback,
        setter = notification_event_handler_setter_callback,
        data = callback_data_index_value(scope, 2),
        enumerable
    )]
    onerror: (),

    #[webapi(
        accessor_property,
        getter = notification_event_handler_getter_callback,
        setter = notification_event_handler_setter_callback,
        data = callback_data_index_value(scope, 3),
        enumerable
    )]
    onclose: (),

    #[webapi(
        accessor_property,
        getter = notification_title_getter_callback,
        enumerable
    )]
    title: (),

    #[webapi(accessor_property, getter = notification_dir_getter_callback, enumerable)]
    dir: (),

    #[webapi(accessor_property, getter = notification_lang_getter_callback, enumerable)]
    lang: (),

    #[webapi(accessor_property, getter = notification_body_getter_callback, enumerable)]
    body: (),

    #[webapi(accessor_property, getter = notification_tag_getter_callback, enumerable)]
    tag: (),

    #[webapi(accessor_property, getter = notification_icon_getter_callback, enumerable)]
    icon: (),

    #[webapi(accessor_property, getter = notification_badge_getter_callback, enumerable)]
    badge: (),

    #[webapi(accessor_property, getter = notification_vibrate_getter_callback, enumerable)]
    vibrate: (),

    #[webapi(accessor_property, getter = notification_timestamp_getter_callback, enumerable)]
    timestamp: (),

    #[webapi(accessor_property, getter = notification_renotify_getter_callback, enumerable)]
    renotify: (),

    #[webapi(accessor_property, getter = notification_silent_getter_callback, enumerable)]
    silent: (),

    #[webapi(
        accessor_property,
        getter = notification_require_interaction_getter_callback,
        enumerable
    )]
    require_interaction: (),

    #[webapi(accessor_property, getter = notification_data_getter_callback, enumerable)]
    data: (),

    #[webapi(accessor_property, getter = notification_actions_getter_callback, enumerable)]
    actions: (),

    #[webapi(method, enumerable, callback = notification_close_callback)]
    close: (),

    #[webapi(accessor_property, getter = notification_image_getter_callback, enumerable)]
    image: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Notification, enumerable)]
struct NotificationConstructorDeclaration {
    #[webapi(static_method, length = 0, callback = notification_request_permission_callback)]
    request_permission: (),
}

pub(in crate::context_bootstrap) fn notification_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if crate::context_bootstrap::exposed_interfaces::current_realm_kind(scope) == Some(crate::context_bootstrap::exposed_interfaces::RealmKind::ServiceWorker) {
        throw_type_error(scope, "Failed to construct 'Notification': Illegal constructor.");
        return;
    }
    if args.length() < 1 {
        throw_type_error(
            scope,
            "Failed to construct 'Notification': 1 argument required, but only 0 present.",
        );
        return;
    }

    let Some(title) = webidl::required_argument::<webidl::DomString>(
        scope,
        &args,
        0,
        webidl::Context::argument("Notification", 1),
        "Failed to construct 'Notification': 1 argument required, but only 0 present.",
    ) else {
        return;
    };
    let Some(options) = notification_options(scope, args.get(1), false) else {
        return;
    };
    let Some(data) = structured_clone_value_for_storage(scope, options.data) else { return; };

    let notification = args.this();
    initialize_notification_object(
        scope,
        notification,
        title.0,
        options.tag,
        options.metadata,
        data,
        options.actions,
        None,
    );
    rv.set(notification.into());
}

fn notification_max_actions_getter(_scope: &mut v8::PinScope<'_, '_>, _args: v8::FunctionCallbackArguments<'_>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    rv.set_uint32(NOTIFICATION_MAX_ACTIONS as u32);
}

pub(in crate::context_bootstrap) fn install_notification_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    let getter = v8::FunctionTemplate::builder(notification_permission_getter_callback).length(0).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope);
    getter.set_class_name(v8str(scope, "get permission"));
    template.set_accessor_property(v8str(scope, "permission").into(), Some(getter), None, v8::PropertyAttribute::NONE);
    let getter = v8::FunctionTemplate::builder(notification_max_actions_getter).length(0).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope);
    getter.set_class_name(v8str(scope, "get maxActions"));
    template.set_accessor_property(v8str(scope, "maxActions").into(), Some(getter), None, v8::PropertyAttribute::NONE);
    NotificationConstructorDeclaration::initialize_template(scope, template);
    NotificationPrototypeDeclaration::initialize_prototype_template(scope, prototype);
}

/// 解析 `NotificationOptions` 并完成与宿主无关的检查；`persistent` 表示由 Service Worker 注册显示，只有它能带操作按钮。
///
/// 成员按字母序各读取一次；失败时异常已抛出并返回 `None`。
fn notification_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Value>,
    persistent: bool,
) -> Option<NotificationObjectOptions<'s>> {
    const BOOLEANS: [&str; 3] = ["renotify", "requireInteraction", "silent"];
    let mut parsed = NotificationObjectOptions {
        data: v8::null(scope).into(),
        tag: String::new(),
        metadata: ServiceWorkerNotificationMetadata { silent: Some(false), timestamp: Some(notification_now()), ..Default::default() },
        actions: Vec::new(),
    };
    if options.is_null_or_undefined() { return Some(parsed); }
    let Ok(options) = v8::Local::<v8::Object>::try_from(options) else {
        throw_type_error(scope, "The provided value is not of type 'NotificationOptions'.");
        return None;
    };
    let mut has_vibrate = false;
    for name in ["actions", "badge", "body", "data", "dir", "icon", "image", "lang", "renotify", "requireInteraction", "silent", "tag", "timestamp", "vibrate"] {
        let value = options.get(scope, v8str(scope, name).into())?;
        if value.is_undefined() { continue; }
        let prefix = format!("Failed to read the '{name}' property from 'NotificationOptions': ");
        if BOOLEANS.contains(&name) {
            let value = value.boolean_value(scope);
            match name { "renotify" => parsed.metadata.renotify = value, "silent" => parsed.metadata.silent = Some(value), _ => parsed.metadata.require_interaction = value }
            continue;
        }
        let kind = match name { "dir" => Type::Enum("NotificationDirection", &["auto", "ltr", "rtl"]), _ => Type::Text };
        match name {
            "actions" => parsed.actions = notification_actions(scope, value, &prefix)?,
            "data" => parsed.data = value,
            "timestamp" => match webidl::convert::<webidl::UnsignedLongLong>(scope, value, webidl::Context::member("NotificationOptions", "timestamp")) {
                Ok(value) => parsed.metadata.timestamp = Some(value.0),
                Err(error) => { webidl::throw_error(scope, &error); return None; }
            },
            "vibrate" => { has_vibrate = true; parsed.metadata.vibrate = notification_vibrate(scope, value, &prefix)?; }
            _ => {
                let text = convert(scope, value, kind, &prefix, None)?.to_rust_string_lossy(scope);
                let metadata = &mut parsed.metadata;
                match name {
                    "badge" => metadata.badge = notification_image_url(scope, &text),
                    "icon" => metadata.icon = notification_image_url(scope, &text),
                    "image" => metadata.image = notification_image_url(scope, &text),
                    "body" => metadata.body = text,
                    "dir" => metadata.dir = text,
                    "lang" => metadata.lang = text,
                    _ => parsed.tag = text,
                }
            }
        }
    }
    let problem = if !persistent && !parsed.actions.is_empty() { "Actions are only supported for persistent notifications shown using ServiceWorkerRegistration.showNotification()." }
        else if has_vibrate && parsed.metadata.silent == Some(true) { "Silent notifications must not specify vibration patterns." }
        else if parsed.metadata.renotify && parsed.tag.is_empty() { "Notifications which set the renotify flag must specify a non-empty tag." }
        else { return Some(parsed) };
    throw_type_error(scope, problem);
    None
}

fn notification_now() -> u64 {
    moli_v8_platform::current_clock().map_or_else(moli_time::unix_epoch_millis, |clock| clock.now_epoch_millis()) as u64
}

/// 图片地址按文档或脚本地址解析；为空或无效时是空串。
fn notification_image_url(scope: &mut v8::PinScope<'_, '_>, text: &str) -> String {
    if text.is_empty() { return String::new(); }
    match notification_base_url(scope) { Some(base) => base.join(text), None => Url::parse(text) }.map(String::from).unwrap_or_default()
}

/// 转换振动序列：最多 99 段，每段不超过 10 秒，末尾的停顿去掉。
fn notification_vibrate<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, prefix: &str) -> Option<Vec<u32>> {
    let iterable = match v8::Local::<v8::Object>::try_from(value) {
        Ok(object) => { let symbol = v8::Symbol::get_iterator(scope); object.get(scope, symbol.into())?.is_function() }
        Err(_) => false,
    };
    let items = if iterable { iterable_values(scope, value, "")? } else { vec![value] };
    let mut pattern = Vec::with_capacity(items.len());
    for item in items { pattern.push(convert(scope, item, Type::UnsignedLong, prefix, None)?.uint32_value(scope)?.min(10_000)); }
    pattern.truncate(99);
    if pattern.len() % 2 == 0 { pattern.pop(); }
    Some(pattern)
}

struct NotificationObjectOptions<'scope> {
    data: v8::Local<'scope, v8::Value>,
    tag: String,
    metadata: ServiceWorkerNotificationMetadata,
    actions: Vec<ServiceWorkerNotificationAction>,
}

pub(crate) fn notification_options_payload<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Value>,
) -> Option<NotificationOptionsPayload> {
    let options = notification_options(scope, options, true)?;
    let data = crate::context_bootstrap::structured_serialize_value_for_storage(scope, options.data)?;
    Some(NotificationOptionsPayload { data, tag: options.tag, metadata: options.metadata, actions: options.actions })
}

pub(crate) fn notification_get_options_tag<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Value>,
) -> Option<Option<String>> {
    let options = match webidl::dictionary_value(
        options,
        "GetNotificationOptions",
        webidl::Context::argument("ServiceWorkerRegistration.getNotifications", 1),
    ) {
        Ok(Some(options)) => options,
        Ok(None) => return Some(None),
        Err(error) => {
            webidl::throw_error(scope, &error);
            return None;
        }
    };
    let tag = notification_options_tag(scope, options, "GetNotificationOptions")?;
    if tag.is_empty() {
        Some(None)
    } else {
        Some(Some(tag))
    }
}

fn notification_options_tag<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Object>,
    context_name: &'static str,
) -> Option<String> {
    let tag = match webidl::property_result(
        scope,
        options,
        "tag",
        webidl::Context::member(context_name, "tag"),
    ) {
        Ok(Some(tag)) if !tag.is_undefined() => tag,
        Ok(_) => return Some(String::new()),
        Err(error) => {
            webidl::throw_error(scope, &error);
            return None;
        }
    };
    match webidl::convert::<webidl::DomString>(
        scope,
        tag,
        webidl::Context::member(context_name, "tag"),
    ) {
        Ok(tag) => Some(tag.0),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}

fn notification_actions<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, prefix: &str) -> Option<Vec<ServiceWorkerNotificationAction>> {
    let missing = format!("{prefix}{}", if value.is_object() { "The object must have a callable @@iterator property." } else { "The provided value cannot be converted to a sequence." });
    let mut actions = Vec::new();
    for item in iterable_values(scope, value, &missing)? {
        let Ok(item) = v8::Local::<v8::Object>::try_from(item) else {
            throw_type_error(scope, &format!("{prefix}The provided value is not of type 'NotificationAction'."));
            return None;
        };
        let mut action = ServiceWorkerNotificationAction::default();
        for name in ["action", "icon", "placeholder", "title", "type"] {
            let value = item.get(scope, v8str(scope, name).into())?;
            let prefix = format!("{prefix}Failed to read the '{name}' property from 'NotificationAction': ");
            if value.is_undefined() {
                if !matches!(name, "action" | "title") { continue; }
                throw_type_error(scope, &format!("{prefix}Required member is undefined."));
                return None;
            }
            if name == "placeholder" && value.is_null() { continue; }
            let kind = if name == "type" { Type::Enum("NotificationActionType", &["button", "text"]) } else { Type::Text };
            let text = convert(scope, value, kind, &prefix, None)?.to_rust_string_lossy(scope);
            match name {
                "action" => action.action = text,
                "title" => action.title = text,
                "icon" => action.icon = notification_image_url(scope, &text),
                // 输入框类型的按钮只校验，显示时按普通按钮处理。
                _ => {}
            }
        }
        actions.push(action);
    }
    actions.truncate(NOTIFICATION_MAX_ACTIONS);
    Some(actions)
}

fn notification_base_url(scope: &mut v8::PinScope<'_, '_>) -> Option<Url> {
    crate::worker::worker_current_script_url(scope).or_else(|| {
        context_host_ptr_from_global_bridge(scope)
            .map(|host_ptr| unsafe { (&*host_ptr).document_url().clone() })
    })
}

pub(crate) fn build_notification_object_from_snapshot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    snapshot: &ServiceWorkerNotificationSnapshot,
) -> Option<v8::Local<'s, v8::Object>> {
    // ServiceWorker 里页面不能构造 `Notification`，因此直接建对象，不经构造函数。
    let notification = super::constructors::data_objects::new_interface_object(scope, "Notification")?;
    let data = crate::context_bootstrap::structured_deserialize_value(scope, &snapshot.data)
        .unwrap_or_else(|| v8::null(scope).into());
    initialize_notification_object(
        scope,
        notification,
        snapshot.title.clone(),
        snapshot.tag.clone(),
        snapshot.metadata.clone(),
        data,
        snapshot.actions.clone(),
        Some((snapshot.registration_id, snapshot.id)),
    );
    Some(notification)
}

fn initialize_notification_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    notification: v8::Local<'s, v8::Object>,
    title: String,
    tag: String,
    metadata: ServiceWorkerNotificationMetadata,
    data: v8::Local<'s, v8::Value>,
    actions: Vec<ServiceWorkerNotificationAction>,
    record: Option<(ServiceWorkerRegistrationId, u64)>,
) {
    let action_array: v8::Local<'_, v8::Value> = notification_actions_array(scope, &actions).into();
    let vibrate_array: v8::Local<'_, v8::Value> =
        notification_vibrate_array(scope, &metadata.vibrate).into();
    let silent = metadata
        .silent
        .map(|silent| v8::Boolean::new(scope, silent).into())
        .unwrap_or_else(|| v8::null(scope).into());
    NotificationObjectDeclaration {
        title,
        data,
        tag,
        dir: metadata.dir,
        lang: metadata.lang,
        body: metadata.body,
        icon: metadata.icon,
        image: metadata.image,
        badge: metadata.badge,
        vibrate: vibrate_array,
        timestamp: metadata.timestamp.unwrap_or(0) as f64,
        renotify: metadata.renotify,
        silent,
        require_interaction: metadata.require_interaction,
        actions: action_array,
        event_target_slot: (),
        onclick: (),
        onerror: (),
        onshow: (),
        onclose: (),
    }
    .initialize(scope, notification)
    .expect("Notification declaration should initialize");
    if let Some((registration_id, record_id)) = record {
        set_notification_record_slots(scope, notification, registration_id, record_id);
    }
}

fn notification_vibrate_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    vibrate: &[u32],
) -> v8::Local<'s, v8::Array> {
    let array = v8::Array::new(scope, vibrate.len() as i32);
    for (index, value) in vibrate.iter().copied().enumerate() {
        let _ = array.set_own_index(
            scope,
            index as u32,
            v8::Integer::new_from_unsigned(scope, value).into(),
        );
    }
    let _ = array.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
    array
}

fn notification_actions_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    actions: &[ServiceWorkerNotificationAction],
) -> v8::Local<'s, v8::Array> {
    let array = v8::Array::new(scope, actions.len() as i32);
    for (index, action) in actions.iter().enumerate() {
        let object = ObjectLiteralDeclaration::bind(scope);
        if let Some(value) = v8_string(scope, &action.action) {
            object.set_string_property(scope, "action", value.into());
        }
        if let Some(value) = v8_string(scope, &action.title) {
            object.set_string_property(scope, "title", value.into());
        }
        if let Some(value) = v8_string(scope, &action.icon) {
            object.set_string_property(scope, "icon", value.into());
        }
        if let Some(navigate) = &action.navigate
            && let Some(value) = v8_string(scope, navigate.as_str())
        {
            object.set_string_property(scope, "navigate", value.into());
        }
        let _ = array.set_own_index(scope, index as u32, object.into_value());
    }
    let _ = array.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
    array
}

fn set_notification_record_slots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    notification: v8::Local<'s, v8::Object>,
    registration_id: ServiceWorkerRegistrationId,
    record_id: u64,
) {
    set_private_value(
        scope,
        notification,
        NOTIFICATION_RECORD_ID_SLOT,
        v8::BigInt::new_from_u64(scope, record_id).into(),
    );
    set_private_value(
        scope,
        notification,
        NOTIFICATION_RECORD_REGISTRATION_ID_SLOT,
        v8::BigInt::new_from_u64(scope, registration_id.as_u64()).into(),
    );
}

fn notification_title_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !notification_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(
        get_private_value(scope, args.this(), NOTIFICATION_TITLE_SLOT)
            .unwrap_or_else(|| v8str(scope, "").into()),
    );
}

fn notification_data_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !notification_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(
        get_private_value(scope, args.this(), NOTIFICATION_DATA_SLOT)
            .unwrap_or_else(|| v8::null(scope).into()),
    );
}

fn notification_tag_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    notification_string_slot_getter(scope, args, &mut rv, NOTIFICATION_TAG_SLOT, "");
}

fn notification_dir_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    notification_string_slot_getter(scope, args, &mut rv, NOTIFICATION_DIR_SLOT, "auto");
}

fn notification_lang_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    notification_string_slot_getter(scope, args, &mut rv, NOTIFICATION_LANG_SLOT, "");
}

fn notification_body_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    notification_string_slot_getter(scope, args, &mut rv, NOTIFICATION_BODY_SLOT, "");
}

fn notification_icon_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    notification_string_slot_getter(scope, args, &mut rv, NOTIFICATION_ICON_SLOT, "");
}

fn notification_image_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    notification_string_slot_getter(scope, args, &mut rv, NOTIFICATION_IMAGE_SLOT, "");
}

fn notification_badge_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    notification_string_slot_getter(scope, args, &mut rv, NOTIFICATION_BADGE_SLOT, "");
}

fn notification_vibrate_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !notification_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(
        get_private_value(scope, args.this(), NOTIFICATION_VIBRATE_SLOT)
            .unwrap_or_else(|| v8::Array::new(scope, 0).into()),
    );
}

fn notification_timestamp_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !notification_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(
        get_private_value(scope, args.this(), NOTIFICATION_TIMESTAMP_SLOT)
            .unwrap_or_else(|| v8::Number::new(scope, 0.0).into()),
    );
}

fn notification_renotify_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    notification_bool_slot_getter(scope, args, &mut rv, NOTIFICATION_RENOTIFY_SLOT);
}

fn notification_silent_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !notification_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(
        get_private_value(scope, args.this(), NOTIFICATION_SILENT_SLOT)
            .unwrap_or_else(|| v8::null(scope).into()),
    );
}

fn notification_require_interaction_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    notification_bool_slot_getter(scope, args, &mut rv, NOTIFICATION_REQUIRE_INTERACTION_SLOT);
}

fn notification_string_slot_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'s, v8::Value>,
    slot: &'static str,
    default_value: &'static str,
) {
    if !notification_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(
        get_private_value(scope, args.this(), slot)
            .unwrap_or_else(|| v8str(scope, default_value).into()),
    );
}

fn notification_bool_slot_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'s, v8::Value>,
    slot: &'static str,
) {
    if !notification_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(
        get_private_value(scope, args.this(), slot)
            .unwrap_or_else(|| v8::Boolean::new(scope, false).into()),
    );
}

fn notification_actions_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !notification_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(
        get_private_value(scope, args.this(), NOTIFICATION_ACTIONS_SLOT)
            .unwrap_or_else(|| v8::Array::new(scope, 0).into()),
    );
}

fn notification_close_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let this = args.this();
    if !notification_receiver_branded(scope, this) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(record_id) = notification_private_u64(scope, this, NOTIFICATION_RECORD_ID_SLOT) else {
        return;
    };
    let Some(registration_id) =
        notification_private_u64(scope, this, NOTIFICATION_RECORD_REGISTRATION_ID_SLOT)
    else {
        return;
    };
    let registration_id = ServiceWorkerRegistrationId::from_u64_for_binding(registration_id);
    if let Some((current_registration_id, version_id, parent_tx)) =
        crate::worker::service_worker_runtime_identity(scope)
    {
        if current_registration_id == registration_id {
            let _ = parent_tx.send(
                crate::worker::WorkerToParentMessage::ServiceWorkerCloseNotification(
                    crate::runtime::ServiceWorkerCloseNotification {
                        registration_id,
                        version_id,
                        notification_id: record_id,
                    },
                ),
            );
        }
        return;
    }
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        unsafe { &*host_ptr }.close_service_worker_notification(registration_id, record_id);
    }
}

fn notification_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::Notification::is_instance(scope, receiver)
}

fn notification_event_handler_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !notification_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(handler) = callback_data_item(
        scope,
        &args,
        NOTIFICATION_EVENT_HANDLERS,
        "Notification event handlers",
    ) else {
        rv.set_null();
        return;
    };
    let value = get_private_value(scope, args.this(), handler.slot_name)
        .unwrap_or_else(|| v8::null(scope).into());
    if value.is_null_or_undefined() {
        rv.set_null();
    } else {
        rv.set(value);
    }
}

fn notification_event_handler_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !notification_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(handler) = callback_data_item(
        scope,
        &args,
        NOTIFICATION_EVENT_HANDLERS,
        "Notification event handlers",
    ) else {
        return;
    };
    let value = args.get(0);
    let stored = if value.is_object() { value } else { v8::null(scope).into() };
    set_private_value(scope, args.this(), handler.slot_name, stored);
    simple_object_event_set_ordered_handler(
        scope,
        args.this(),
        NOTIFICATION_LISTENERS_SLOT,
        handler.event_type,
        handler.slot_name,
        stored.is_object(),
    );
}

fn notification_private_u64<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    notification: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<u64> {
    let value = get_private_value(scope, notification, slot)?;
    let value = v8::Local::<v8::BigInt>::try_from(value).ok()?;
    let (id, lossless) = value.u64_value();
    lossless.then_some(id)
}

fn notification_permission_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set(notification_permission_value(scope));
}

fn notification_request_permission_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set_undefined();
        return;
    };
    let value = notification_permission_value(scope);
    let _ = resolver.resolve(scope, value);
    rv.set(resolver.get_promise(scope).into());
}

fn notification_permission_value<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Value> {
    let state = notification_permission_state(scope);
    if let Some(value) = v8_string(scope, &state) {
        return value.into();
    }
    v8str(scope, "default").into()
}

fn notification_permission_state(scope: &mut v8::PinScope<'_, '_>) -> String {
    if let Some(state) = crate::worker::worker_notification_permission_state(scope) {
        return state;
    }

    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return "default".to_owned();
    };
    let host = unsafe { &*host_ptr };
    if !moli_url::is_potentially_trustworthy_url(host.document_url())
        || host.current_document_is_cross_origin_child(scope)
    {
        return "denied".to_owned();
    }
    normalize_notification_permission_state(host.permission_state("notifications")).to_owned()
}

fn normalize_notification_permission_state(state: &str) -> &'static str {
    match state {
        "granted" => "granted",
        "denied" => "denied",
        _ => "default",
    }
}
