#[derive(Clone, Copy)]
enum DomMatrixTypedArrayKind {
    Float32,
    Float64,
}

pub(in crate::context_bootstrap) fn build_dom_matrix_identity_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    DomMatrixObjectDeclaration::identity()
        .bind(scope)
        .expect("DOMMatrix declaration should bind")
}

fn build_dom_matrix_readonly_identity_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    DomMatrixReadOnlyObjectDeclaration::identity()
        .bind(scope)
        .expect("DOMMatrixReadOnly declaration should bind")
}

fn dom_matrix_require_readonly_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    if web_api_interfaces::DOMMatrixReadOnly::is_instance(scope, receiver) {
        return true;
    }
    throw_type_error(scope, "Illegal invocation");
    false
}

fn dom_matrix_require_mutable_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    if web_api_interfaces::DOMMatrix::is_instance(scope, receiver) {
        return true;
    }
    throw_type_error(scope, "Illegal invocation");
    false
}

fn dom_matrix_json_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
    default: f64,
) -> f64 {
    dom_matrix_slot(scope, object, slot, default)
}

fn copied_dom_matrix<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Object> {
    let matrix = build_dom_matrix_identity_object(scope);
    let components = dom_matrix_components(scope, source);
    set_dom_matrix_components(scope, matrix, components);
    matrix
}

pub(in crate::context_bootstrap) fn dom_matrix_argument_components<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
) -> Option<DomMatrixComponents> {
    if index >= args.length() || args.get(index).is_null_or_undefined() {
        return Some(DomMatrixComponents::identity());
    }
    let Ok(init) = v8::Local::<v8::Object>::try_from(args.get(index)) else {
        crate::util::throw_type_error(scope, "The provided value is not of type 'DOMMatrixInit'.");
        return None;
    };
    let matrix = build_dom_matrix_identity_object(scope);
    if !apply_dom_matrix_dictionary(scope, matrix, init) {
        return None;
    }
    Some(dom_matrix_components(scope, matrix))
}

fn dom_matrix_translate_args<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<(f64, f64, f64)> {
    Some((
        geometry_number_arg(scope, args, 0, 0.0, "DOMMatrix")?,
        geometry_number_arg(scope, args, 1, 0.0, "DOMMatrix")?,
        geometry_number_arg(scope, args, 2, 0.0, "DOMMatrix")?,
    ))
}

fn dom_matrix_scale_args<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<(f64, f64, f64, f64, f64, f64)> {
    let scale_x = geometry_number_arg(scope, args, 0, 1.0, "DOMMatrix")?;
    let scale_y = geometry_number_arg(scope, args, 1, scale_x, "DOMMatrix")?;
    let scale_z = geometry_number_arg(scope, args, 2, 1.0, "DOMMatrix")?;
    let origin_x = geometry_number_arg(scope, args, 3, 0.0, "DOMMatrix")?;
    let origin_y = geometry_number_arg(scope, args, 4, 0.0, "DOMMatrix")?;
    let origin_z = geometry_number_arg(scope, args, 5, 0.0, "DOMMatrix")?;
    Some((scale_x, scale_y, scale_z, origin_x, origin_y, origin_z))
}

fn dom_matrix_scale_3d_args<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<(f64, f64, f64, f64)> {
    Some((
        geometry_number_arg(scope, args, 0, 1.0, "DOMMatrix")?,
        geometry_number_arg(scope, args, 1, 0.0, "DOMMatrix")?,
        geometry_number_arg(scope, args, 2, 0.0, "DOMMatrix")?,
        geometry_number_arg(scope, args, 3, 0.0, "DOMMatrix")?,
    ))
}

fn dom_matrix_rotation_args<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<(f64, f64, f64)> {
    if args.length() == 1 || args.get(1).is_undefined() {
        return Some((
            0.0,
            0.0,
            geometry_number_arg(scope, args, 0, 0.0, "DOMMatrix")?,
        ));
    }
    Some((
        geometry_number_arg(scope, args, 0, 0.0, "DOMMatrix")?,
        geometry_number_arg(scope, args, 1, 0.0, "DOMMatrix")?,
        geometry_number_arg(scope, args, 2, 0.0, "DOMMatrix")?,
    ))
}

fn apply_dom_matrix_translate<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    (tx, ty, tz): (f64, f64, f64),
) {
    let components = dom_matrix_components(scope, matrix).translated(tx, ty, tz);
    set_dom_matrix_components(scope, matrix, components);
}

fn apply_dom_matrix_scale<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    (scale_x, scale_y, scale_z, origin_x, origin_y, origin_z): (f64, f64, f64, f64, f64, f64),
) {
    let components = dom_matrix_components(scope, matrix)
        .scaled_with_origin(scale_x, scale_y, scale_z, origin_x, origin_y, origin_z);
    set_dom_matrix_components(scope, matrix, components);
}

fn apply_dom_matrix_scale_2d<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    scale_x: f64,
    scale_y: f64,
) {
    let components = dom_matrix_components(scope, matrix).scaled_2d(scale_x, scale_y);
    set_dom_matrix_components(scope, matrix, components);
}

fn apply_dom_matrix_rotate<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    (rot_x, rot_y, rot_z): (f64, f64, f64),
) {
    let components = dom_matrix_components(scope, matrix).rotated(rot_x, rot_y, rot_z);
    set_dom_matrix_components(scope, matrix, components);
}

fn apply_dom_matrix_rotate_z<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    degrees: f64,
) {
    let components = dom_matrix_components(scope, matrix).rotated_z(degrees);
    set_dom_matrix_components(scope, matrix, components);
}

fn apply_dom_matrix_rotate_axis_angle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    x: f64,
    y: f64,
    z: f64,
    degrees: f64,
) {
    let components = dom_matrix_components(scope, matrix).rotated_axis_angle(x, y, z, degrees);
    set_dom_matrix_components(scope, matrix, components);
}

fn apply_dom_matrix_skew_x<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    degrees: f64,
) {
    let components = dom_matrix_components(scope, matrix).skewed_x(degrees);
    set_dom_matrix_components(scope, matrix, components);
}

fn apply_dom_matrix_skew_y<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    degrees: f64,
) {
    let components = dom_matrix_components(scope, matrix).skewed_y(degrees);
    set_dom_matrix_components(scope, matrix, components);
}

fn apply_dom_matrix_multiply<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    other: DomMatrixComponents,
) {
    let current = dom_matrix_components(scope, matrix);
    set_dom_matrix_components(scope, matrix, current.multiply(other));
}

fn dom_matrix_components_from_typed_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    kind: DomMatrixTypedArrayKind,
) -> Option<DomMatrixComponents> {
    let expected = match kind {
        DomMatrixTypedArrayKind::Float32 => v8::Local::<v8::Float32Array>::try_from(value).is_ok(),
        DomMatrixTypedArrayKind::Float64 => v8::Local::<v8::Float64Array>::try_from(value).is_ok(),
    };
    if !expected {
        throw_type_error(
            scope,
            match kind { DomMatrixTypedArrayKind::Float32 => "parameter 1 is not of type 'Float32Array'.", DomMatrixTypedArrayKind::Float64 => "parameter 1 is not of type 'Float64Array'." },
        );
        return None;
    }
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    let Some(length) = object
        .get(scope, v8str(scope, "length").into())
        .and_then(|value| value.number_value(scope))
        .map(|value| value as usize)
    else {
        throw_type_error(scope, "DOMMatrix typed array input is missing length.");
        return None;
    };
    if length != 6 && length != DOM_MATRIX_TYPED_ARRAY_LENGTH {
        throw_type_error(scope, "The sequence must contain 6 elements for a 2D matrix or 16 elements for a 3D matrix.");
        return None;
    }

    let mut values = Vec::with_capacity(length);
    for index in 0..length {
        let Some(value) = object
            .get_index(scope, index as u32)
            .and_then(|value| value.number_value(scope))
        else {
            throw_type_error(
                scope,
                "DOMMatrix typed array input contains a non-number value.",
            );
            return None;
        };
        values.push(value);
    }
    dom_matrix_components_from_values(&values)
}

fn dom_matrix_components_from_sequence_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    array: v8::Local<'s, v8::Array>,
) -> Option<DomMatrixComponents> {
    let length = array.length();
    if length != 6 && length != DOM_MATRIX_TYPED_ARRAY_LENGTH as u32 {
        throw_type_error(scope, "The sequence must contain 6 elements for a 2D matrix or 16 elements for a 3D matrix.");
        return None;
    }

    let mut values = Vec::with_capacity(length as usize);
    for index in 0..length {
        let value = array
            .get_index(scope, index)
            .unwrap_or_else(|| v8::undefined(scope).into());
        let value =
            geometry_number_value(scope, value, webidl::Context::member("DOMMatrix", "init"))?;
        values.push(value);
    }

    dom_matrix_components_from_values(&values)
}

fn dom_matrix_components<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> DomMatrixComponents {
    DomMatrixComponents {
        m11: dom_matrix_slot(scope, object, DOM_MATRIX_M11_SLOT, 1.0),
        m12: dom_matrix_slot(scope, object, DOM_MATRIX_M12_SLOT, 0.0),
        m13: dom_matrix_slot(scope, object, DOM_MATRIX_M13_SLOT, 0.0),
        m14: dom_matrix_slot(scope, object, DOM_MATRIX_M14_SLOT, 0.0),
        m21: dom_matrix_slot(scope, object, DOM_MATRIX_M21_SLOT, 0.0),
        m22: dom_matrix_slot(scope, object, DOM_MATRIX_M22_SLOT, 1.0),
        m23: dom_matrix_slot(scope, object, DOM_MATRIX_M23_SLOT, 0.0),
        m24: dom_matrix_slot(scope, object, DOM_MATRIX_M24_SLOT, 0.0),
        m31: dom_matrix_slot(scope, object, DOM_MATRIX_M31_SLOT, 0.0),
        m32: dom_matrix_slot(scope, object, DOM_MATRIX_M32_SLOT, 0.0),
        m33: dom_matrix_slot(scope, object, DOM_MATRIX_M33_SLOT, 1.0),
        m34: dom_matrix_slot(scope, object, DOM_MATRIX_M34_SLOT, 0.0),
        m41: dom_matrix_slot(scope, object, DOM_MATRIX_M41_SLOT, 0.0),
        m42: dom_matrix_slot(scope, object, DOM_MATRIX_M42_SLOT, 0.0),
        m43: dom_matrix_slot(scope, object, DOM_MATRIX_M43_SLOT, 0.0),
        m44: dom_matrix_slot(scope, object, DOM_MATRIX_M44_SLOT, 1.0),
    }
}

fn dom_matrix_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
    default: f64,
) -> f64 {
    get_private_value(scope, object, slot)
        .and_then(|value| value.number_value(scope))
        .unwrap_or(default)
}

fn set_dom_matrix_components<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    components: DomMatrixComponents,
) {
    for (slot, value) in [
        (DOM_MATRIX_M11_SLOT, components.m11),
        (DOM_MATRIX_M12_SLOT, components.m12),
        (DOM_MATRIX_M13_SLOT, components.m13),
        (DOM_MATRIX_M14_SLOT, components.m14),
        (DOM_MATRIX_M21_SLOT, components.m21),
        (DOM_MATRIX_M22_SLOT, components.m22),
        (DOM_MATRIX_M23_SLOT, components.m23),
        (DOM_MATRIX_M24_SLOT, components.m24),
        (DOM_MATRIX_M31_SLOT, components.m31),
        (DOM_MATRIX_M32_SLOT, components.m32),
        (DOM_MATRIX_M33_SLOT, components.m33),
        (DOM_MATRIX_M34_SLOT, components.m34),
        (DOM_MATRIX_M41_SLOT, components.m41),
        (DOM_MATRIX_M42_SLOT, components.m42),
        (DOM_MATRIX_M43_SLOT, components.m43),
        (DOM_MATRIX_M44_SLOT, components.m44),
    ] {
        set_dom_matrix_slot(scope, object, slot, value);
    }
}

fn set_dom_matrix_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
    value: f64,
) {
    set_private_value(scope, object, slot, v8::Number::new(scope, value).into());
}

fn dom_matrix_array_values(
    components: DomMatrixComponents,
) -> [f64; DOM_MATRIX_TYPED_ARRAY_LENGTH] {
    [
        components.m11,
        components.m12,
        components.m13,
        components.m14,
        components.m21,
        components.m22,
        components.m23,
        components.m24,
        components.m31,
        components.m32,
        components.m33,
        components.m34,
        components.m41,
        components.m42,
        components.m43,
        components.m44,
    ]
}

fn build_dom_matrix_float32_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    components: DomMatrixComponents,
) -> v8::Local<'s, v8::Value> {
    let mut bytes = Vec::with_capacity(DOM_MATRIX_TYPED_ARRAY_LENGTH * std::mem::size_of::<f32>());
    for value in dom_matrix_array_values(components) {
        bytes.extend_from_slice(&(value as f32).to_ne_bytes());
    }
    let backing_store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &backing_store);
    v8::Float32Array::new(scope, buffer, 0, DOM_MATRIX_TYPED_ARRAY_LENGTH)
        .expect("Float32Array construction should succeed")
        .into()
}

fn build_dom_matrix_float64_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    components: DomMatrixComponents,
) -> v8::Local<'s, v8::Value> {
    let mut bytes = Vec::with_capacity(DOM_MATRIX_TYPED_ARRAY_LENGTH * std::mem::size_of::<f64>());
    for value in dom_matrix_array_values(components) {
        bytes.extend_from_slice(&value.to_ne_bytes());
    }
    let backing_store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &backing_store);
    v8::Float64Array::new(scope, buffer, 0, DOM_MATRIX_TYPED_ARRAY_LENGTH)
        .expect("Float64Array construction should succeed")
        .into()
}

fn apply_dom_matrix_init<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    init: v8::Local<'s, v8::Value>,
) -> bool {
    if init.is_string() {
        let Some(text) = init.to_string(scope) else {
            return false;
        };
        return apply_dom_matrix_transform_list_string(
            scope,
            matrix,
            &text.to_rust_string_lossy(scope),
        );
    }
    if v8::Local::<v8::Float32Array>::try_from(init).is_ok() {
        if let Some(components) =
            dom_matrix_components_from_typed_array(scope, init, DomMatrixTypedArrayKind::Float32)
        {
            set_dom_matrix_components(scope, matrix, components);
        }
        return true;
    }
    if v8::Local::<v8::Float64Array>::try_from(init).is_ok() {
        if let Some(components) =
            dom_matrix_components_from_typed_array(scope, init, DomMatrixTypedArrayKind::Float64)
        {
            set_dom_matrix_components(scope, matrix, components);
        }
        return true;
    }
    if let Ok(array) = v8::Local::<v8::Array>::try_from(init) {
        let Some(components) = dom_matrix_components_from_sequence_array(scope, array) else {
            return false;
        };
        set_dom_matrix_components(scope, matrix, components);
        return true;
    }
    if let Ok(object) = v8::Local::<v8::Object>::try_from(init) { return apply_dom_matrix_dictionary(scope, matrix, object); }
    match webidl::convert::<webidl::DomString>(
        scope,
        init,
        webidl::Context::argument("DOMMatrix", 1),
    ) {
        Ok(text) => {
            let text = String::from(text);
            apply_dom_matrix_transform_list_string(scope, matrix, &text)
        }
        Err(error) => {
            webidl::throw_error(scope, &error);
            false
        }
    }
}

/// 按 `DOMMatrixInit` 字典写入矩阵；数组等其他对象也只当字典读取。转换失败或别名冲突时已抛出异常并返回 false。
fn apply_dom_matrix_dictionary<'s>(scope: &mut v8::PinScope<'s, '_>, matrix: v8::Local<'s, v8::Object>, object: v8::Local<'s, v8::Object>) -> bool {
    // 字典按继承次序读取：先 `DOMMatrix2DInit`，再 `DOMMatrixInit`，各自按字母序。
    const TWO_D: [&str; 12] = ["a", "b", "c", "d", "e", "f", "m11", "m12", "m21", "m22", "m41", "m42"];
    let mut given: Vec<(&str, f64)> = Vec::new();
    let mut is_2d = false;
    for (dictionary, two_d) in [("DOMMatrix2DInit", true), ("DOMMatrixInit", false)] {
        if !two_d {
            let Some(value) = object.get(scope, v8str(scope, "is2D").into()) else { return false };
            is_2d = value.boolean_value(scope);
        }
        for attribute in DOM_MATRIX_MUTABLE_ATTRIBUTES {
            let DomMatrixAttributeKind::Number(slot) = attribute.kind else { continue };
            if TWO_D.contains(&attribute.name) != two_d { continue; }
            match property_number(scope, object, attribute.name, dictionary) {
                Some(Some(value)) => {
                    given.push((attribute.name, value));
                    set_dom_matrix_slot(scope, matrix, slot, value);
                }
                Some(None) => {}
                None => return false,
            }
        }
    }
    let member = |name: &str| given.iter().find(|(given, _)| *given == name).map(|(_, value)| *value);
    // 同一元素的两种写法必须同值（SameValueZero）。
    let mismatched = [("a", "m11"), ("b", "m12"), ("c", "m21"), ("d", "m22"), ("e", "m41"), ("f", "m42")].iter().any(|(short, long)| {
        matches!((member(short), member(long)), (Some(short), Some(long)) if short != long && !(short.is_nan() && long.is_nan()))
    });
    if mismatched {
        throw_type_error(scope, "Property mismatch on matrix initialization.");
        return false;
    }
    let is_3d = given.iter().any(|(name, value)| match *name {
        "m13" | "m14" | "m23" | "m24" | "m31" | "m32" | "m34" | "m43" => *value != 0.0,
        "m33" | "m44" => *value != 1.0,
        _ => false,
    });
    if is_2d && is_3d {
        throw_type_error(scope, "The is2D member is set to true but the input matrix is a 3d matrix.");
        return false;
    }
    true
}

/// 文本里是否有百分比或相对长度单位（数字后面紧跟非绝对单位）。
fn has_relative_length(text: &str) -> bool {
    const FIXED: [&str; 12] = ["px", "cm", "mm", "q", "in", "pt", "pc", "deg", "grad", "rad", "turn", "e"];
    let text = text.to_ascii_lowercase();
    text.split(|ch: char| !ch.is_ascii_alphanumeric() && !matches!(ch, '.' | '%'))
        .filter(|token| token.starts_with(|ch: char| ch.is_ascii_digit() || ch == '.'))
        .map(|token| token.trim_start_matches(|ch: char| ch.is_ascii_digit() || ch == '.'))
        .any(|unit| !unit.is_empty() && !FIXED.contains(&unit) && !unit.starts_with(|ch: char| ch == 'e' && unit[1..].starts_with(|next: char| next.is_ascii_digit())))
}

fn apply_dom_matrix_transform_list_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    matrix: v8::Local<'s, v8::Object>,
    text: &str,
) -> bool {
    let blank = !text.is_empty() && text.trim().is_empty();
    let Some(components) = parse_dom_matrix_value(text).filter(|_| !blank) else {
        // 语法正确但含相对单位的长度，解析期算不出来。
        let relative = moli_css_parse::parse_transform_function_list(text.trim()).is_some() && has_relative_length(text);
        let message = if relative { "Values must be resolvable at parse time".to_owned() } else { format!("Failed to parse '{text}'.") };
        throw_dom_exception(scope, "SyntaxError", 12, message);
        return false;
    };
    set_dom_matrix_components(scope, matrix, components);
    true
}

fn initialize_dom_matrix_identity_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) {
    DomMatrixObjectDeclaration::identity()
        .initialize(scope, object)
        .expect("DOMMatrix declaration should initialize object");
}

fn dom_matrix_is_2d<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    dom_matrix_components(scope, object).is_2d()
}

fn dom_matrix_is_identity<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    dom_matrix_components(scope, object).is_identity()
}

fn dom_matrix_css_text<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<String> {
    let Some(css_text) = dom_matrix_components(scope, object).dom_matrix_text() else {
        throw_dom_exception(
            scope,
            "InvalidStateError",
            11,
            "DOMMatrix cannot be serialized with NaN or Infinity values.",
        );
        return None;
    };
    Some(css_text)
}

fn geometry_number_arg<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    default: f64,
    prefix: &'static str,
) -> Option<f64> {
    if index >= args.length() || args.get(index).is_undefined() {
        return Some(default);
    }
    geometry_number_value(
        scope,
        args.get(index),
        webidl::Context::argument(prefix, (index + 1) as usize),
    )
}

fn property_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &'static str,
    prefix: &'static str,
) -> Option<Option<f64>> {
    let key = v8_string(scope, name)?;
    let value = object.get(scope, key.into())?;
    if value.is_undefined() {
        return Some(None);
    }
    geometry_number_value(scope, value, webidl::Context::member(prefix, name)).map(Some)
}

fn geometry_number_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    context: webidl::Context,
) -> Option<f64> {
    match webidl::convert::<webidl::UnrestrictedDouble>(scope, value, context) {
        Ok(value) => Some(value.0),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}

#[derive(Clone, Copy)]
enum DomMatrixAttributeKind {
    Number(&'static str),
    Is2D,
    IsIdentity,
}

#[derive(Clone, Copy)]
struct DomMatrixAttribute {
    name: &'static str,
    kind: DomMatrixAttributeKind,
    default: f64,
}

const DOM_POINT_ATTRIBUTE_SLOTS: &[&str] = &[
    DOM_POINT_X_SLOT,
    DOM_POINT_Y_SLOT,
    DOM_POINT_Z_SLOT,
    DOM_POINT_W_SLOT,
];

const DOM_MATRIX_MUTABLE_ATTRIBUTES: &[DomMatrixAttribute] = &[
    DomMatrixAttribute {
        name: "a",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M11_SLOT),
        default: 1.0,
    },
    DomMatrixAttribute {
        name: "b",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M12_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "c",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M21_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "d",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M22_SLOT),
        default: 1.0,
    },
    DomMatrixAttribute {
        name: "e",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M41_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "f",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M42_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m11",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M11_SLOT),
        default: 1.0,
    },
    DomMatrixAttribute {
        name: "m12",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M12_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m13",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M13_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m14",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M14_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m21",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M21_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m22",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M22_SLOT),
        default: 1.0,
    },
    DomMatrixAttribute {
        name: "m23",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M23_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m24",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M24_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m31",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M31_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m32",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M32_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m33",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M33_SLOT),
        default: 1.0,
    },
    DomMatrixAttribute {
        name: "m34",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M34_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m41",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M41_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m42",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M42_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m43",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M43_SLOT),
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "m44",
        kind: DomMatrixAttributeKind::Number(DOM_MATRIX_M44_SLOT),
        default: 1.0,
    },
];

const DOM_MATRIX_READONLY_ATTRIBUTES: &[DomMatrixAttribute] = &[
    DomMatrixAttribute {
        name: "is2D",
        kind: DomMatrixAttributeKind::Is2D,
        default: 0.0,
    },
    DomMatrixAttribute {
        name: "isIdentity",
        kind: DomMatrixAttributeKind::IsIdentity,
        default: 0.0,
    },
];

const DOM_MATRIX_ATTRIBUTES: &[DomMatrixAttribute] = &[
    DOM_MATRIX_MUTABLE_ATTRIBUTES[0],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[1],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[2],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[3],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[4],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[5],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[6],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[7],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[8],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[9],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[10],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[11],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[12],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[13],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[14],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[15],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[16],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[17],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[18],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[19],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[20],
    DOM_MATRIX_MUTABLE_ATTRIBUTES[21],
    DOM_MATRIX_READONLY_ATTRIBUTES[0],
    DOM_MATRIX_READONLY_ATTRIBUTES[1],
];
