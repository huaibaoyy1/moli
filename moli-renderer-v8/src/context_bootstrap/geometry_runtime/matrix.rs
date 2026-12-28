pub(super) fn dom_matrix_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    // DOMMatrix 与 DOMMatrixReadOnly 共用本回调，函数 data 为实际接口名。
    let interface = args.data().to_rust_string_lossy(scope);
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, &interface) { return; }
    initialize_dom_matrix_identity_object(scope, args.this());
    let mut init = args.get(0);
    // `(DOMString or sequence<double>)`：不可迭代的对象按字符串解析。
    if let Ok(object) = v8::Local::<v8::Object>::try_from(init) {
        let symbol = v8::Symbol::get_iterator(scope);
        let Some(iterator) = object.get(scope, symbol.into()) else { return };
        if iterator.is_null_or_undefined() {
            let Some(text) = init.to_string(scope) else { return };
            init = text.into();
        }
    } else if !init.is_undefined() {
        let Some(text) = init.to_string(scope) else { return };
        init = text.into();
    }
    let in_window = matches!(crate::context_bootstrap::exposed_interfaces::current_realm_kind(scope), None | Some(crate::context_bootstrap::exposed_interfaces::RealmKind::Window));
    if init.is_string() && !in_window {
        throw_type_error(scope, "DOMMatrix can't be constructed with strings on workers.");
        return;
    }
    if args.length() > 0
        && !init.is_undefined()
        && !apply_dom_matrix_init(scope, args.this(), init)
    {
        return;
    }
    rv.set(args.this().into());
}

/// 将完整几何成员按源码顺序安装到首次创建的模板，不在页面初始化后重新排序。
/// 参数为作用域、接口模板和接口名；无返回值，未知接口不安装；无新增异常，保留原回调的错误处理。
pub(in crate::context_bootstrap) fn install_geometry_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    match interface_name {
        "DOMPointReadOnly" => {
            DomPointReadOnlyConstructorDeclaration::initialize_template(scope, template);
            DomPointReadOnlyPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "DOMPoint" => {
            DomPointConstructorDeclaration::initialize_template(scope, template);
            DomPointPrototypeAccessorsDeclaration::initialize_prototype_template(scope, prototype);
        }
        "DOMMatrixReadOnly" => {
            DomMatrixReadOnlyConstructorDeclaration::initialize_template(scope, template);
            DomMatrixReadOnlyPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "DOMMatrix" => {
            DomMatrixConstructorDeclaration::initialize_template(scope, template);
            DomMatrixPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}

fn dom_matrix_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(attribute) =
        callback_data_item(scope, &args, DOM_MATRIX_ATTRIBUTES, "DOMMatrix attributes")
    else {
        rv.set_undefined();
        return;
    };
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    match attribute.kind {
        DomMatrixAttributeKind::Number(slot) => {
            let value = dom_matrix_slot(scope, args.this(), slot, attribute.default);
            rv.set(v8::Number::new(scope, value).into());
        }
        DomMatrixAttributeKind::Is2D => rv.set_bool(dom_matrix_is_2d(scope, args.this())),
        DomMatrixAttributeKind::IsIdentity => {
            rv.set_bool(dom_matrix_is_identity(scope, args.this()))
        }
    }
}

fn dom_matrix_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(attribute) = callback_data_item(
        scope,
        &args,
        DOM_MATRIX_MUTABLE_ATTRIBUTES,
        "DOMMatrix mutable attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    let DomMatrixAttributeKind::Number(slot) = attribute.kind else {
        rv.set_undefined();
        return;
    };
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(value) = geometry_number_value(
        scope,
        args.get(0),
        webidl::Context::member("DOMMatrix", attribute.name),
    ) else {
        return;
    };
    set_dom_matrix_slot(scope, args.this(), slot, value);
    rv.set_undefined();
}

fn dom_matrix_from_matrix_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(components) = dom_matrix_argument_components(scope, &args, 0) else { return };
    let matrix = build_dom_matrix_identity_object(scope);
    set_dom_matrix_components(scope, matrix, components);
    rv.set(matrix.into());
}

fn dom_matrix_readonly_from_matrix_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(components) = dom_matrix_argument_components(scope, &args, 0) else { return };
    let matrix = build_dom_matrix_readonly_identity_object(scope);
    set_dom_matrix_components(scope, matrix, components);
    rv.set(matrix.into());
}

fn dom_matrix_from_float32_array_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(components) = dom_matrix_components_from_typed_array(
        scope,
        args.get(0),
        DomMatrixTypedArrayKind::Float32,
    ) else {
        return;
    };
    let matrix = build_dom_matrix_identity_object(scope);
    set_dom_matrix_components(scope, matrix, components);
    rv.set(matrix.into());
}

fn dom_matrix_from_float64_array_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(components) = dom_matrix_components_from_typed_array(
        scope,
        args.get(0),
        DomMatrixTypedArrayKind::Float64,
    ) else {
        return;
    };
    let matrix = build_dom_matrix_identity_object(scope);
    set_dom_matrix_components(scope, matrix, components);
    rv.set(matrix.into());
}

fn dom_matrix_readonly_from_float32_array_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(components) = dom_matrix_components_from_typed_array(
        scope,
        args.get(0),
        DomMatrixTypedArrayKind::Float32,
    ) else {
        return;
    };
    let matrix = build_dom_matrix_readonly_identity_object(scope);
    set_dom_matrix_components(scope, matrix, components);
    rv.set(matrix.into());
}

fn dom_matrix_readonly_from_float64_array_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(components) = dom_matrix_components_from_typed_array(
        scope,
        args.get(0),
        DomMatrixTypedArrayKind::Float64,
    ) else {
        return;
    };
    let matrix = build_dom_matrix_readonly_identity_object(scope);
    set_dom_matrix_components(scope, matrix, components);
    rv.set(matrix.into());
}

fn dom_matrix_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let this = args.this();
    if !dom_matrix_require_readonly_receiver(scope, this) {
        return;
    }
    let declaration = DomMatrixJsonDeclaration {
        a: dom_matrix_json_number(scope, this, DOM_MATRIX_M11_SLOT, 1.0),
        b: dom_matrix_json_number(scope, this, DOM_MATRIX_M12_SLOT, 0.0),
        c: dom_matrix_json_number(scope, this, DOM_MATRIX_M21_SLOT, 0.0),
        d: dom_matrix_json_number(scope, this, DOM_MATRIX_M22_SLOT, 1.0),
        e: dom_matrix_json_number(scope, this, DOM_MATRIX_M41_SLOT, 0.0),
        f: dom_matrix_json_number(scope, this, DOM_MATRIX_M42_SLOT, 0.0),
        m11: dom_matrix_json_number(scope, this, DOM_MATRIX_M11_SLOT, 1.0),
        m12: dom_matrix_json_number(scope, this, DOM_MATRIX_M12_SLOT, 0.0),
        m13: dom_matrix_json_number(scope, this, DOM_MATRIX_M13_SLOT, 0.0),
        m14: dom_matrix_json_number(scope, this, DOM_MATRIX_M14_SLOT, 0.0),
        m21: dom_matrix_json_number(scope, this, DOM_MATRIX_M21_SLOT, 0.0),
        m22: dom_matrix_json_number(scope, this, DOM_MATRIX_M22_SLOT, 1.0),
        m23: dom_matrix_json_number(scope, this, DOM_MATRIX_M23_SLOT, 0.0),
        m24: dom_matrix_json_number(scope, this, DOM_MATRIX_M24_SLOT, 0.0),
        m31: dom_matrix_json_number(scope, this, DOM_MATRIX_M31_SLOT, 0.0),
        m32: dom_matrix_json_number(scope, this, DOM_MATRIX_M32_SLOT, 0.0),
        m33: dom_matrix_json_number(scope, this, DOM_MATRIX_M33_SLOT, 1.0),
        m34: dom_matrix_json_number(scope, this, DOM_MATRIX_M34_SLOT, 0.0),
        m41: dom_matrix_json_number(scope, this, DOM_MATRIX_M41_SLOT, 0.0),
        m42: dom_matrix_json_number(scope, this, DOM_MATRIX_M42_SLOT, 0.0),
        m43: dom_matrix_json_number(scope, this, DOM_MATRIX_M43_SLOT, 0.0),
        m44: dom_matrix_json_number(scope, this, DOM_MATRIX_M44_SLOT, 1.0),
        is_2d: dom_matrix_is_2d(scope, this),
        is_identity: dom_matrix_is_identity(scope, this),
    };
    let Ok(object) = declaration.bind(scope) else {
        return;
    };
    rv.set(object.into());
}

fn dom_matrix_to_string_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let Some(text) = dom_matrix_css_text(scope, args.this()) else {
        return;
    };
    let Some(text) = v8_string(scope, &text) else {
        return;
    };
    rv.set(text.into());
}

fn dom_matrix_to_float32_array_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let components = dom_matrix_components(scope, args.this());
    let array = build_dom_matrix_float32_array(scope, components);
    rv.set(array);
}

fn dom_matrix_to_float64_array_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let components = dom_matrix_components(scope, args.this());
    let array = build_dom_matrix_float64_array(scope, components);
    rv.set(array);
}

fn dom_matrix_translate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    let Some(translation) = dom_matrix_translate_args(scope, &args) else {
        return;
    };
    apply_dom_matrix_translate(scope, matrix, translation);
    rv.set(matrix.into());
}

fn dom_matrix_translate_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(translation) = dom_matrix_translate_args(scope, &args) else {
        return;
    };
    apply_dom_matrix_translate(scope, args.this(), translation);
    rv.set(args.this().into());
}

fn dom_matrix_scale_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    let Some(scale) = dom_matrix_scale_args(scope, &args) else {
        return;
    };
    apply_dom_matrix_scale(scope, matrix, scale);
    rv.set(matrix.into());
}

fn dom_matrix_scale_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(scale) = dom_matrix_scale_args(scope, &args) else {
        return;
    };
    apply_dom_matrix_scale(scope, args.this(), scale);
    rv.set(args.this().into());
}

fn dom_matrix_scale_non_uniform_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    let Some(scale_x) = geometry_number_arg(scope, &args, 0, 1.0, "DOMMatrix") else {
        return;
    };
    let Some(scale_y) = geometry_number_arg(scope, &args, 1, 1.0, "DOMMatrix") else {
        return;
    };
    apply_dom_matrix_scale_2d(scope, matrix, scale_x, scale_y);
    rv.set(matrix.into());
}

fn dom_matrix_scale_3d_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    let Some((scale, origin_x, origin_y, origin_z)) = dom_matrix_scale_3d_args(scope, &args) else {
        return;
    };
    apply_dom_matrix_scale(
        scope,
        matrix,
        (scale, scale, scale, origin_x, origin_y, origin_z),
    );
    rv.set(matrix.into());
}

fn dom_matrix_scale_3d_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some((scale, origin_x, origin_y, origin_z)) = dom_matrix_scale_3d_args(scope, &args) else {
        return;
    };
    apply_dom_matrix_scale(
        scope,
        args.this(),
        (scale, scale, scale, origin_x, origin_y, origin_z),
    );
    rv.set(args.this().into());
}

fn dom_matrix_rotate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    let Some(rotation) = dom_matrix_rotation_args(scope, &args) else {
        return;
    };
    apply_dom_matrix_rotate(scope, matrix, rotation);
    rv.set(matrix.into());
}

fn dom_matrix_rotate_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(rotation) = dom_matrix_rotation_args(scope, &args) else {
        return;
    };
    apply_dom_matrix_rotate(scope, args.this(), rotation);
    rv.set(args.this().into());
}

fn dom_matrix_rotate_from_vector_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let Some(x) = geometry_number_arg(scope, &args, 0, 0.0, "DOMMatrix") else {
        return;
    };
    let Some(y) = geometry_number_arg(scope, &args, 1, 0.0, "DOMMatrix") else {
        return;
    };
    let degrees = if x == 0.0 && y == 0.0 {
        0.0
    } else {
        y.atan2(x).to_degrees()
    };
    let matrix = copied_dom_matrix(scope, args.this());
    apply_dom_matrix_rotate_z(scope, matrix, degrees);
    rv.set(matrix.into());
}

fn dom_matrix_rotate_from_vector_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(x) = geometry_number_arg(scope, &args, 0, 0.0, "DOMMatrix") else {
        return;
    };
    let Some(y) = geometry_number_arg(scope, &args, 1, 0.0, "DOMMatrix") else {
        return;
    };
    let degrees = if x == 0.0 && y == 0.0 {
        0.0
    } else {
        y.atan2(x).to_degrees()
    };
    apply_dom_matrix_rotate_z(scope, args.this(), degrees);
    rv.set(args.this().into());
}

fn dom_matrix_rotate_axis_angle_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    let Some(x) = geometry_number_arg(scope, &args, 0, 0.0, "DOMMatrix") else {
        return;
    };
    let Some(y) = geometry_number_arg(scope, &args, 1, 0.0, "DOMMatrix") else {
        return;
    };
    let Some(z) = geometry_number_arg(scope, &args, 2, 0.0, "DOMMatrix") else {
        return;
    };
    let Some(degrees) = geometry_number_arg(scope, &args, 3, 0.0, "DOMMatrix") else {
        return;
    };
    apply_dom_matrix_rotate_axis_angle(scope, matrix, x, y, z, degrees);
    rv.set(matrix.into());
}

fn dom_matrix_rotate_axis_angle_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(x) = geometry_number_arg(scope, &args, 0, 0.0, "DOMMatrix") else {
        return;
    };
    let Some(y) = geometry_number_arg(scope, &args, 1, 0.0, "DOMMatrix") else {
        return;
    };
    let Some(z) = geometry_number_arg(scope, &args, 2, 0.0, "DOMMatrix") else {
        return;
    };
    let Some(degrees) = geometry_number_arg(scope, &args, 3, 0.0, "DOMMatrix") else {
        return;
    };
    apply_dom_matrix_rotate_axis_angle(scope, args.this(), x, y, z, degrees);
    rv.set(args.this().into());
}

fn dom_matrix_skew_x_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    let Some(degrees) = geometry_number_arg(scope, &args, 0, 0.0, "DOMMatrix") else {
        return;
    };
    apply_dom_matrix_skew_x(scope, matrix, degrees);
    rv.set(matrix.into());
}

fn dom_matrix_skew_x_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(degrees) = geometry_number_arg(scope, &args, 0, 0.0, "DOMMatrix") else {
        return;
    };
    apply_dom_matrix_skew_x(scope, args.this(), degrees);
    rv.set(args.this().into());
}

fn dom_matrix_skew_y_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    let Some(degrees) = geometry_number_arg(scope, &args, 0, 0.0, "DOMMatrix") else {
        return;
    };
    apply_dom_matrix_skew_y(scope, matrix, degrees);
    rv.set(matrix.into());
}

fn dom_matrix_skew_y_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(degrees) = geometry_number_arg(scope, &args, 0, 0.0, "DOMMatrix") else {
        return;
    };
    apply_dom_matrix_skew_y(scope, args.this(), degrees);
    rv.set(args.this().into());
}

fn dom_matrix_multiply_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    let Some(other) = dom_matrix_argument_components(scope, &args, 0) else {
        return;
    };
    apply_dom_matrix_multiply(scope, matrix, other);
    rv.set(matrix.into());
}

fn dom_matrix_multiply_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(other) = dom_matrix_argument_components(scope, &args, 0) else {
        return;
    };
    apply_dom_matrix_multiply(scope, args.this(), other);
    rv.set(args.this().into());
}

fn dom_matrix_pre_multiply_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(other) = dom_matrix_argument_components(scope, &args, 0) else {
        return;
    };
    let current = dom_matrix_components(scope, args.this());
    set_dom_matrix_components(scope, args.this(), other.multiply(current));
    rv.set(args.this().into());
}

fn dom_matrix_flip_x_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    apply_dom_matrix_scale_2d(scope, matrix, -1.0, 1.0);
    rv.set(matrix.into());
}

fn dom_matrix_flip_y_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    apply_dom_matrix_scale_2d(scope, matrix, 1.0, -1.0);
    rv.set(matrix.into());
}

fn dom_matrix_inverse_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let matrix = copied_dom_matrix(scope, args.this());
    let inverted = dom_matrix_components(scope, matrix).inverse();
    set_dom_matrix_components(scope, matrix, inverted);
    rv.set(matrix.into());
}

fn dom_matrix_invert_self_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let inverted = dom_matrix_components(scope, args.this()).inverse();
    set_dom_matrix_components(scope, args.this(), inverted);
    rv.set(args.this().into());
}

fn dom_matrix_set_matrix_value_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_mutable_receiver(scope, args.this()) {
        return;
    }
    let Some(text) = webidl::required_argument::<webidl::DomString>(
        scope,
        &args,
        0,
        webidl::Context::argument("DOMMatrix.setMatrixValue", 1),
        "Failed to execute 'setMatrixValue' on 'DOMMatrix': 1 argument required, but only 0 present.",
    ) else {
        return;
    };
    let text = String::from(text);
    if !apply_dom_matrix_transform_list_string(scope, args.this(), &text) {
        return;
    }
    rv.set(args.this().into());
}

fn dom_matrix_transform_point_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !dom_matrix_require_readonly_receiver(scope, args.this()) {
        return;
    }
    let Some(init) = optional_dom_point_init_arg(scope, &args, 0, "DOMMatrix.transformPoint")
    else {
        return;
    };
    let components = dom_matrix_components(scope, args.this());
    let point = build_dom_point_object(
        scope,
        components.m11 * init.x
            + components.m21 * init.y
            + components.m31 * init.z
            + components.m41 * init.w,
        components.m12 * init.x
            + components.m22 * init.y
            + components.m32 * init.z
            + components.m42 * init.w,
        components.m13 * init.x
            + components.m23 * init.y
            + components.m33 * init.z
            + components.m43 * init.w,
        components.m14 * init.x
            + components.m24 * init.y
            + components.m34 * init.z
            + components.m44 * init.w,
    );
    rv.set(point.into());
}
