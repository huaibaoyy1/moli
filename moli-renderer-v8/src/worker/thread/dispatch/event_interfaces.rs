/// 网页可见的 ServiceWorker 事件接口：接口名、父接口、构造参数个数、初始化字典名。取自 Chrome 156。
const SERVICE_WORKER_EVENT_INTERFACES: &[(&str, &str, i32, &str)] = &[
    ("FetchEvent", "ExtendableEvent", 2, "FetchEventInit"),
    ("NotificationEvent", "ExtendableEvent", 2, "NotificationEventInit"),
    ("PushEvent", "ExtendableEvent", 1, "PushEventInit"),
    ("SyncEvent", "ExtendableEvent", 2, "SyncEventInit"),
    ("PeriodicSyncEvent", "ExtendableEvent", 2, "PeriodicSyncEventInit"),
    ("InstallEvent", "ExtendableEvent", 1, "ExtendableEventInit"),
    ("PushSubscriptionChangeEvent", "ExtendableEvent", 1, "PushSubscriptionChangeEventInit"),
    ("ExtendableCookieChangeEvent", "ExtendableEvent", 1, "ExtendableCookieChangeEventInit"),
    ("BackgroundFetchEvent", "ExtendableEvent", 2, "BackgroundFetchEventInit"),
    ("BackgroundFetchUpdateUIEvent", "BackgroundFetchEvent", 2, "BackgroundFetchEventInit"),
    ("PaymentRequestEvent", "ExtendableEvent", 2, "PaymentRequestEventInit"),
    ("CanMakePaymentEvent", "ExtendableEvent", 2, "CanMakePaymentEventInit"),
    ("AbortPaymentEvent", "ExtendableEvent", 2, "ExtendableEventInit"),
];

/// 初始化字典成员的转换方式。
#[derive(Clone, Copy)]
enum EventInitKind {
    /// 必填的接口对象；值是接口名。
    Object(&'static str),
    RequiredText,
    Text,
    Boolean,
    Promise,
    PushData,
    /// 可空对象，缺省为 `null`。
    Nullable,
    /// 冻结数组，缺省为空。
    FrozenArray,
    /// 字典，缺省为空对象。
    Dictionary,
}

/// 接口自有的字典成员：成员名、保存它的私有槽、转换方式；按 WebIDL 规定的字母序读取。
fn service_worker_event_init_members(interface: &str) -> &'static [(&'static str, &'static str, EventInitKind)] {
    use EventInitKind::*;
    match interface {
        "FetchEvent" => &[
            ("clientId", SERVICE_WORKER_EVENT_CLIENT_ID_SLOT, Text),
            ("handled", SERVICE_WORKER_EVENT_HANDLED_SLOT, Promise),
            ("isReload", SERVICE_WORKER_EVENT_IS_RELOAD_SLOT, Boolean),
            ("preloadResponse", SERVICE_WORKER_EVENT_PRELOAD_RESPONSE_SLOT, Promise),
            ("request", SERVICE_WORKER_EVENT_REQUEST_SLOT, Object("Request")),
            ("resultingClientId", SERVICE_WORKER_EVENT_RESULTING_CLIENT_ID_SLOT, Text),
        ],
        "NotificationEvent" => &[
            ("action", SERVICE_WORKER_EVENT_ACTION_SLOT, Text),
            ("notification", SERVICE_WORKER_EVENT_NOTIFICATION_SLOT, Object("Notification")),
            ("reply", SERVICE_WORKER_EVENT_REPLY_SLOT, Nullable),
        ],
        "PushEvent" => &[("data", SERVICE_WORKER_EVENT_PUSH_DATA_SLOT, PushData)],
        "SyncEvent" => &[
            ("lastChance", SERVICE_WORKER_EVENT_SYNC_LAST_CHANCE_SLOT, Boolean),
            ("tag", SERVICE_WORKER_EVENT_SYNC_TAG_SLOT, RequiredText),
        ],
        "PeriodicSyncEvent" => &[("tag", SERVICE_WORKER_EVENT_SYNC_TAG_SLOT, RequiredText)],
        "PushSubscriptionChangeEvent" => &[
            ("newSubscription", "__lmServiceWorkerNewSubscription", Nullable),
            ("oldSubscription", "__lmServiceWorkerOldSubscription", Nullable),
        ],
        "ExtendableCookieChangeEvent" => &[
            ("changed", "__lmServiceWorkerCookiesChanged", FrozenArray),
            ("deleted", "__lmServiceWorkerCookiesDeleted", FrozenArray),
        ],
        "BackgroundFetchEvent" | "BackgroundFetchUpdateUIEvent" => {
            &[("registration", "__lmServiceWorkerBackgroundFetchRegistration", Object("BackgroundFetchRegistration"))]
        }
        "PaymentRequestEvent" => &[
            ("instrumentKey", "__lmPaymentInstrumentKey", Text),
            ("methodData", "__lmPaymentMethodData", FrozenArray),
            ("modifiers", "__lmPaymentModifiers", FrozenArray),
            ("paymentOptions", "__lmPaymentOptions", Dictionary),
            ("paymentRequestId", "__lmPaymentRequestId", Text),
            ("paymentRequestOrigin", "__lmPaymentRequestOrigin", Text),
            ("shippingOptions", "__lmPaymentShippingOptions", Nullable),
            ("topOrigin", "__lmPaymentTopOrigin", Text),
            ("total", "__lmPaymentTotal", Dictionary),
        ],
        _ => &[],
    }
}

/// 原型上的只读成员，按 Chrome 的顺序；对应的私有槽从初始化成员表查。
fn service_worker_event_attributes(interface: &str) -> &'static [&'static str] {
    match interface {
        "FetchEvent" => &["request", "clientId", "resultingClientId", "isReload", "preloadResponse", "handled"],
        "NotificationEvent" => &["notification", "action", "reply"],
        "PushEvent" => &["data"],
        "SyncEvent" => &["tag", "lastChance"],
        "PeriodicSyncEvent" => &["tag"],
        "PushSubscriptionChangeEvent" => &["newSubscription", "oldSubscription"],
        "ExtendableCookieChangeEvent" => &["changed", "deleted"],
        "BackgroundFetchEvent" => &["registration"],
        "PaymentRequestEvent" => &["topOrigin", "paymentRequestOrigin", "paymentRequestId", "methodData", "total", "modifiers", "instrumentKey", "paymentOptions", "shippingOptions"],
        _ => &[],
    }
}

/// 原型上的方法与必填参数个数，按 Chrome 的顺序。
fn service_worker_event_methods(interface: &str) -> &'static [(&'static str, i32)] {
    match interface {
        "FetchEvent" | "CanMakePaymentEvent" | "AbortPaymentEvent" => &[("respondWith", 1)],
        "InstallEvent" => &[("addRoutes", 1)],
        "BackgroundFetchUpdateUIEvent" => &[("updateUI", 0)],
        "PaymentRequestEvent" => &[("changePaymentMethod", 1), ("changeShippingAddress", 1), ("changeShippingOption", 1), ("openWindow", 1), ("respondWith", 1)],
        _ => &[],
    }
}

fn service_worker_event_prototype_slot(interface: &str) -> String {
    format!("__lmServiceWorkerEventPrototype:{interface}")
}

/// 在 ServiceWorker 全局对象上安装全部事件接口与 `PushMessageData`。
///
/// 必须在 `ExtendableEvent` 安装之后、网页脚本运行之前调用；内部派发的事件也使用这里建立的原型。
pub(in crate::worker) fn install_service_worker_event_interfaces<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) -> anyhow::Result<()> {
    for (name, parent, length, _) in SERVICE_WORKER_EVENT_INTERFACES {
        let template = v8::FunctionTemplate::builder(service_worker_event_constructor_callback).data(v8str(scope, name).into()).length(*length).build(scope);
        let prototype = install_service_worker_interface(scope, global, template, name, Some(parent))?;
        for attribute in service_worker_event_attributes(name) {
            let slot = service_worker_event_init_members(name).iter().find(|(member, ..)| member == attribute).map(|(_, slot, _)| *slot).ok_or_else(|| anyhow::anyhow!("{name}.{attribute} 没有私有槽"))?;
            let getter = v8::Function::builder(service_worker_event_value_getter).data(v8str(scope, slot).into()).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope).ok_or_else(|| anyhow::anyhow!("failed to build {name}.{attribute}"))?;
            if let Some(getter_name) = v8_string(scope, &format!("get {attribute}")) { getter.set_name(getter_name); }
            let mut descriptor = v8::PropertyDescriptor::new_from_get_set(getter.into(), v8::undefined(scope).into());
            descriptor.set_enumerable(true);
            descriptor.set_configurable(true);
            let _ = prototype.define_property(scope, v8str(scope, attribute).into(), &descriptor);
        }
        for (method, length) in service_worker_event_methods(name) {
            // FetchEvent 的 respondWith 走真实响应流程，其余方法在没有对应浏览器流程时按 Chrome 的规则报错。
            let callback: v8::FunctionCallback = if *name == "FetchEvent" { v8::MapFnTo::map_fn_to(service_worker_respond_with_callback) } else { v8::MapFnTo::map_fn_to(service_worker_event_method_callback) };
            let data = v8str(scope, method).into();
            let function = moli_webapi_declare::__private::build_contextual_function(scope, callback, *length, Some(data), name, method, 2).ok_or_else(|| anyhow::anyhow!("failed to build {name}.{method}"))?;
            let _ = prototype.define_own_property(scope, v8str(scope, method).into(), function.into(), v8::PropertyAttribute::NONE);
        }
        finish_service_worker_interface(scope, prototype);
        set_private_value(scope, global, &service_worker_event_prototype_slot(name), prototype.into());
    }
    let template = v8::FunctionTemplate::builder(service_worker_illegal_constructor_callback).data(v8str(scope, "PushMessageData").into()).build(scope);
    let prototype = install_service_worker_interface(scope, global, template, "PushMessageData", None)?;
    ServiceWorkerPushMessageDataPrototypeDeclaration::default().initialize(scope, prototype)?;
    finish_service_worker_interface(scope, prototype);
    set_private_value(scope, global, SERVICE_WORKER_PUSH_MESSAGE_DATA_PROTOTYPE_SLOT, prototype.into());
    Ok(())
}

/// 建立构造器、接好父接口并挂到全局对象，返回还没有自有成员的原型。
fn install_service_worker_interface<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &'static str,
    parent: Option<&'static str>,
) -> anyhow::Result<v8::Local<'s, v8::Object>> {
    let key = v8str(scope, name);
    template.set_class_name(key);
    template.set_interface_context(key, 1);
    template.read_only_prototype();
    let constructor = template.get_function(scope).ok_or_else(|| anyhow::anyhow!("failed to build {name} constructor"))?;
    let prototype_key = v8str(scope, "prototype").into();
    let prototype_of = |scope: &mut v8::PinScope<'s, '_>, constructor: v8::Local<'s, v8::Object>| constructor.get(scope, prototype_key).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok());
    let prototype = prototype_of(scope, constructor.into()).ok_or_else(|| anyhow::anyhow!("{name}.prototype missing"))?;
    if let Some(parent) = parent {
        let parent = global.get(scope, v8str(scope, parent).into()).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()).ok_or_else(|| anyhow::anyhow!("{parent} is not installed"))?;
        let parent_prototype = prototype_of(scope, parent).ok_or_else(|| anyhow::anyhow!("{name} parent prototype missing"))?;
        anyhow::ensure!(constructor.set_prototype(scope, parent.into()) == Some(true) && prototype.set_prototype(scope, parent_prototype.into()) == Some(true), "failed to link {name}");
    }
    moli_webapi_declare::define_to_string_tag(scope, prototype, name);
    global.define_own_property(scope, key.into(), constructor.into(), v8::PropertyAttribute::DONT_ENUM);
    Ok(prototype)
}

/// 成员装完后把模板自带的 `constructor` 移到最后。
fn finish_service_worker_interface<'s>(scope: &mut v8::PinScope<'s, '_>, prototype: v8::Local<'s, v8::Object>) {
    let key = v8str(scope, "constructor");
    crate::util::move_own_property(scope, prototype, prototype, key.into());
}

fn service_worker_illegal_constructor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let name = args.data().to_rust_string_lossy(scope);
    throw_type_error(scope, &if args.is_construct_call() { format!("Failed to construct '{name}': Illegal constructor") } else { "Illegal constructor".to_owned() });
}

/// 事件构造器；`data` 为接口名。先读 EventInit 的标志，再按字母序读本接口的成员。
fn service_worker_event_constructor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let name = args.data().to_rust_string_lossy(scope);
    let Some((interface, _, _, dictionary)) = SERVICE_WORKER_EVENT_INTERFACES.iter().find(|(interface, ..)| *interface == name) else { return };
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, interface) { return; }
    let Some(event_type) = args.get(0).to_string(scope) else { return };
    let event_type = event_type.to_rust_string_lossy(scope);
    let init = args.get(1);
    if !init.is_null_or_undefined() && !init.is_object() {
        throw_type_error(scope, &format!("Failed to construct '{interface}': The provided value is not of type '{dictionary}'."));
        return;
    }
    let init = v8::Local::<v8::Object>::try_from(init).ok();
    let mut flags = [false; 3];
    for (flag, key) in flags.iter_mut().zip(["bubbles", "cancelable", "composed"]) {
        let Some(init) = init else { break };
        let Some(value) = init.get(scope, v8str(scope, key).into()) else { return };
        *flag = value.boolean_value(scope);
    }
    let members = service_worker_event_init_members(interface);
    let mut values = Vec::with_capacity(members.len());
    for (member, slot, kind) in members {
        let value = match init {
            Some(init) => { let Some(value) = init.get(scope, v8str(scope, member).into()) else { return }; value }
            None => v8::undefined(scope).into(),
        };
        let Some(value) = convert_event_init_member(scope, interface, dictionary, member, value, *kind) else { return };
        values.push((*slot, value));
    }
    let [bubbles, cancelable, composed] = flags;
    let Some(state) = super::super::global_scope::initialize_extendable_event_object(scope, args.this(), interface, &event_type, bubbles, cancelable, composed) else { return };
    for (slot, value) in values { set_private_value(scope, state, slot, value); }
    rv.set(args.this().into());
}

/// 按成员类型转换；转换失败时已抛出异常并返回 None。
fn convert_event_init_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    interface: &str,
    dictionary: &str,
    member: &str,
    value: v8::Local<'s, v8::Value>,
    kind: EventInitKind,
) -> Option<v8::Local<'s, v8::Value>> {
    let absent = value.is_undefined();
    let fail = |scope: &mut v8::PinScope<'s, '_>, reason: &str| throw_type_error(scope, &format!("Failed to construct '{interface}': Failed to read the '{member}' property from '{dictionary}': {reason}"));
    Some(match kind {
        EventInitKind::Object(_) | EventInitKind::RequiredText if absent => { fail(scope, "Required member is undefined."); return None; }
        EventInitKind::Object(expected) => {
            let object = v8::Local::<v8::Object>::try_from(value).ok().filter(|object| match expected {
                "Request" => web_api_interfaces::Request::is_instance(scope, *object),
                "Notification" => web_api_interfaces::Notification::is_instance(scope, *object),
                _ => web_api_interfaces::BackgroundFetchRegistration::is_instance(scope, *object),
            });
            let Some(object) = object else { fail(scope, &format!("Failed to convert value to '{expected}'.")); return None };
            object.into()
        }
        EventInitKind::Text if absent => v8::String::empty(scope).into(),
        EventInitKind::Text | EventInitKind::RequiredText => value.to_string(scope)?.into(),
        EventInitKind::Boolean => v8::Boolean::new(scope, value.boolean_value(scope)).into(),
        EventInitKind::Promise => {
            if value.is_promise() { return Some(value); }
            let resolver = v8::PromiseResolver::new(scope)?;
            if !absent { resolver.resolve(scope, value); }
            resolver.get_promise(scope).into()
        }
        EventInitKind::PushData if absent || value.is_null() => v8::null(scope).into(),
        EventInitKind::PushData => {
            let bytes = if let Ok(view) = v8::Local::<v8::ArrayBufferView>::try_from(value) {
                let mut bytes = vec![0; view.byte_length()];
                let written = view.copy_contents(&mut bytes);
                bytes.truncate(written);
                bytes
            } else if let Ok(buffer) = v8::Local::<v8::ArrayBuffer>::try_from(value) {
                let view = v8::Uint8Array::new(scope, buffer, 0, buffer.byte_length())?;
                let mut bytes = vec![0; view.byte_length()];
                view.copy_contents(&mut bytes);
                bytes
            } else {
                value.to_string(scope)?.to_rust_string_lossy(scope).into_bytes()
            };
            new_service_worker_push_message_data(scope, &bytes)?.into()
        }
        EventInitKind::Nullable if absent => v8::null(scope).into(),
        EventInitKind::Nullable => value,
        EventInitKind::Dictionary if absent => v8::Object::new(scope).into(),
        EventInitKind::Dictionary => value,
        EventInitKind::FrozenArray => {
            let source = v8::Local::<v8::Array>::try_from(value).ok();
            if source.is_none() && !absent { fail(scope, "The object must have a callable @@iterator property."); return None; }
            let length = source.map_or(0, |source| source.length());
            let mut items = Vec::with_capacity(length as usize);
            for index in 0..length { items.push(source?.get_index(scope, index)?); }
            let array = v8::Array::new_with_elements(scope, &items);
            array.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
            array.into()
        }
    })
}

/// 没有真实浏览器流程支撑的事件方法；`data` 为方法名。
///
/// shortcut: `addRoutes` 只检查参数、不真正注册静态路由（请求照常派发 fetch 事件，结果相同）；需要路由生效时接入注册表。
fn service_worker_event_method_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let method = args.data().to_rust_string_lossy(scope);
    let this = args.this();
    let interface = if web_api_interfaces::InstallEvent::is_instance(scope, this) { "InstallEvent" }
        else if web_api_interfaces::PaymentRequestEvent::is_instance(scope, this) { "PaymentRequestEvent" }
        else if web_api_interfaces::CanMakePaymentEvent::is_instance(scope, this) { "CanMakePaymentEvent" }
        else if web_api_interfaces::AbortPaymentEvent::is_instance(scope, this) { "AbortPaymentEvent" }
        else if web_api_interfaces::BackgroundFetchUpdateUIEvent::is_instance(scope, this) { "BackgroundFetchUpdateUIEvent" }
        else { "" };
    let expected = SERVICE_WORKER_EVENT_INTERFACES.iter().any(|(name, ..)| *name == interface && service_worker_event_methods(name).iter().any(|(name, _)| *name == method));
    // 除 respondWith 外都返回 Promise，参数错误也以拒绝的形式给出。
    let promise = method != "respondWith";
    let owner = if interface.is_empty() { SERVICE_WORKER_EVENT_INTERFACES.iter().find(|(name, ..)| service_worker_event_methods(name).iter().any(|(name, _)| *name == method)).map_or("", |(name, ..)| *name) } else { interface };
    let error: Option<(&str, String)> = if !expected {
        Some(("", if promise { format!("Failed to execute '{method}' on '{owner}': Illegal invocation") } else { "Illegal invocation".to_owned() }))
    } else if args.length() == 0 && method != "updateUI" {
        Some(("", format!("Failed to execute '{method}' on '{interface}': 1 argument required, but only 0 present.")))
    } else {
        match (interface, method.as_str()) {
            ("PaymentRequestEvent", "openWindow") => Some(("InvalidStateError", "Cannot open a window when the event is not trusted".to_owned())),
            ("PaymentRequestEvent", "changePaymentMethod" | "changeShippingAddress" | "changeShippingOption") => Some(("InvalidStateError", format!("Failed to execute '{method}' on '{interface}': No corresponding PaymentRequest object found"))),
            ("PaymentRequestEvent" | "CanMakePaymentEvent", "respondWith") => Some(("InvalidStateError", format!("Failed to execute 'respondWith' on '{interface}': Cannot respond with data when the event is not trusted"))),
            ("BackgroundFetchUpdateUIEvent", _) => Some(("InvalidStateError", format!("Failed to execute 'updateUI' on '{interface}': ExtendableEvent is no longer active."))),
            ("InstallEvent", _) => {
                let rules = args.get(0);
                let first = v8::Local::<v8::Array>::try_from(rules).ok().map_or(Some(rules), |rules| (rules.length() > 0).then(|| rules.get_index(scope, 0)).flatten());
                let condition = first.and_then(|rule| v8::Local::<v8::Object>::try_from(rule).ok()).and_then(|rule| rule.get(scope, v8str(scope, "condition").into()));
                (first.is_some() && condition.is_none_or(|value| value.is_null_or_undefined())).then(|| ("", format!("Failed to execute 'addRoutes' on '{interface}': No input condition has been set.")))
            }
            _ => None,
        }
    };
    let reason = error.map(|(name, message)| {
        if name.is_empty() { let message = v8_string(scope, &message).unwrap_or_else(|| v8::String::empty(scope)); v8::Exception::type_error(scope, message) }
        else { crate::context_bootstrap::new_dom_exception_value(scope, &message, name) }
    });
    if !promise {
        if let Some(reason) = reason { scope.throw_exception(reason); }
        return;
    }
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return };
    rv.set(resolver.get_promise(scope).into());
    match reason { Some(reason) => { resolver.reject(scope, reason); } None => { let value = v8::undefined(scope).into(); resolver.resolve(scope, value); } }
}
