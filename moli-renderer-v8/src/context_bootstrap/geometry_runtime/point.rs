pub(super) fn dom_point_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(x) = geometry_number_arg(scope, &args, 0, 0.0, "DOMPoint") else {
        return;
    };
    let Some(y) = geometry_number_arg(scope, &args, 1, 0.0, "DOMPoint") else {
        return;
    };
    let Some(z) = geometry_number_arg(scope, &args, 2, 0.0, "DOMPoint") else {
        return;
    };
    let Some(w) = geometry_number_arg(scope, &args, 3, 1.0, "DOMPoint") else {
        return;
    };
    initialize_dom_point_object(scope, args.this(), x, y, z, w);
    rv.set(args.this().into());
}

pub(in crate::context_bootstrap) fn initialize_dom_point_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    x: f64,
    y: f64,
    z: f64,
    w: f64,
) {
    DomPointObjectDeclaration::new(x, y, z, w)
        .initialize(scope, object)
        .expect("DOMPoint declaration should initialize object");
}

pub(in crate::context_bootstrap) fn build_dom_point_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    x: f64,
    y: f64,
    z: f64,
    w: f64,
) -> v8::Local<'s, v8::Object> {
    DomPointObjectDeclaration::new(x, y, z, w)
        .bind(scope)
        .expect("DOMPoint declaration should bind")
}

/// 写入 `DOMPointReadOnly` 实例的坐标，品牌由调用方先行写入。
pub(in crate::context_bootstrap) fn initialize_dom_point_read_only<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, x: f64, y: f64, z: f64, w: f64) {
    for (slot, value) in [(DOM_POINT_X_SLOT, x), (DOM_POINT_Y_SLOT, y), (DOM_POINT_Z_SLOT, z), (DOM_POINT_W_SLOT, w)] {
        let value = v8::Number::new(scope, value);
        set_private_value(scope, object, slot, value.into());
    }
}

/// 读取点对象的 `[x, y, z, w]`，不触发页面可见的 getter。
pub(in crate::context_bootstrap) fn dom_point_components<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> [f64; 4] {
    [(DOM_POINT_X_SLOT, 0.0), (DOM_POINT_Y_SLOT, 0.0), (DOM_POINT_Z_SLOT, 0.0), (DOM_POINT_W_SLOT, 1.0)].map(|(slot, default)| dom_point_slot(scope, object, slot, default))
}

fn dom_point_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(slot) = callback_data_item(scope, &args, DOM_POINT_ATTRIBUTE_SLOTS, "DOMPoint slots")
    else {
        rv.set_undefined();
        return;
    };
    if !dom_point_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

fn dom_point_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(slot) = callback_data_item(scope, &args, DOM_POINT_ATTRIBUTE_SLOTS, "DOMPoint slots")
    else {
        rv.set_undefined();
        return;
    };
    if !dom_point_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(value) = geometry_number_value(
        scope,
        args.get(0),
        webidl::Context::member("DOMPoint", slot),
    ) else {
        return;
    };
    set_private_value(
        scope,
        args.this(),
        slot,
        v8::Number::new(scope, value).into(),
    );
    rv.set_undefined();
}

fn dom_point_from_point_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(init) = optional_dom_point_init_arg(scope, &args, 0, "DOMPoint.fromPoint") else {
        return;
    };
    rv.set(build_dom_point_object(scope, init.x, init.y, init.z, init.w).into());
}

fn dom_point_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let this = args.this();
    if !dom_point_receiver_branded(scope, this) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let declaration = DomPointJsonDeclaration {
        x: dom_point_slot(scope, this, DOM_POINT_X_SLOT, 0.0),
        y: dom_point_slot(scope, this, DOM_POINT_Y_SLOT, 0.0),
        z: dom_point_slot(scope, this, DOM_POINT_Z_SLOT, 0.0),
        w: dom_point_slot(scope, this, DOM_POINT_W_SLOT, 1.0),
    };
    let Ok(object) = declaration.bind(scope) else {
        return;
    };
    rv.set(object.into());
}

fn dom_point_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
    default: f64,
) -> f64 {
    get_private_value(scope, object, slot)
        .and_then(|value| value.number_value(scope))
        .unwrap_or(default)
}

/// 检查只读父接口品牌，让迁入父原型的 getter/toJSON 同时接受原有 DOMPoint 子实例。
/// 参数为当前作用域和接收对象；返回品牌是否匹配，不抛异常；可写成员仍由 DOMPoint 模板先行校验。
fn dom_point_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::DOMPointReadOnly::is_instance(scope, receiver)
}

pub(super) fn optional_dom_point_init_arg<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    prefix: &'static str,
) -> Option<DomPointInit> {
    if args.length() <= index || args.get(index).is_undefined() {
        return Some(DomPointInit::default());
    }
    dom_point_init_value(
        scope,
        args.get(index),
        webidl::Context::argument(prefix, (index + 1) as usize),
    )
}

pub(super) fn dom_point_init_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    context: webidl::Context,
) -> Option<DomPointInit> {
    match webidl::parse_dictionary::<DomPointInit>(scope, value, context) {
        Ok(Some(init)) => Some(init),
        Ok(None) => Some(DomPointInit::default()),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}
