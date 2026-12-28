pub(super) fn svg_length_list_clear_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_clear_callback(scope, args, rv, SvgListKind::Length);
}

pub(super) fn svg_number_list_clear_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_clear_callback(scope, args, rv, SvgListKind::Number);
}

pub(super) fn svg_value_list_clear_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    kind: SvgListKind,
) {
    set_svg_value_list_items(scope, args.this(), v8::Array::new(scope, 0), kind);
    reflect_svg_value_list_to_owner_attribute(scope, args.this(), kind);
    rv.set_undefined();
}

pub(super) fn svg_length_list_initialize_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_initialize_callback(scope, args, rv, SvgListKind::Length);
}

pub(super) fn svg_number_list_initialize_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_initialize_callback(scope, args, rv, SvgListKind::Number);
}

pub(super) fn svg_value_list_initialize_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    kind: SvgListKind,
) {
    let Some(parsed) = webidl::parse_args::<SvgListItemArgs>(scope, &args) else {
        return;
    };
    let item = svg_value_list_item_or_default(scope, parsed.item, kind);
    let Some(items) = serialize_v8_array(scope, [item]) else {
        return;
    };
    set_svg_value_list_items(scope, args.this(), items, kind);
    reflect_svg_value_list_to_owner_attribute(scope, args.this(), kind);
    rv.set(item.into());
}

pub(super) fn svg_length_list_get_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_get_item_callback(scope, args, rv, SvgListKind::Length);
}

pub(super) fn svg_number_list_get_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_get_item_callback(scope, args, rv, SvgListKind::Number);
}

pub(super) fn svg_value_list_get_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    kind: SvgListKind,
) {
    let Some(parsed) = webidl::parse_args::<SvgListIndexArgs>(scope, &args) else {
        return;
    };
    let items = svg_value_list_items(scope, args.this(), kind);
    let Some(item) = svg_list_item_or_throw(scope, items, parsed.index) else {
        return;
    };
    rv.set(item);
}

pub(super) fn svg_length_list_insert_item_before_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_insert_item_before_callback(scope, args, rv, SvgListKind::Length);
}

pub(super) fn svg_number_list_insert_item_before_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_insert_item_before_callback(scope, args, rv, SvgListKind::Number);
}

pub(super) fn svg_value_list_insert_item_before_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    kind: SvgListKind,
) {
    let Some(parsed) = webidl::parse_args::<SvgListItemIndexArgs>(scope, &args) else {
        return;
    };
    let item = svg_value_list_item_or_default(scope, parsed.item, kind);
    let items = svg_value_list_items(scope, args.this(), kind);
    let length = items.length();
    let index = parsed.index.min(length);
    let next = v8::Array::new(scope, (length + 1) as i32);
    for old_index in 0..length {
        let new_index = if old_index < index {
            old_index
        } else {
            old_index + 1
        };
        if let Some(value) = items.get_index(scope, old_index) {
            let _ = next.set_own_index(scope, new_index, value);
        }
    }
    let _ = next.set_own_index(scope, index, item.into());
    set_svg_value_list_items(scope, args.this(), next, kind);
    reflect_svg_value_list_to_owner_attribute(scope, args.this(), kind);
    rv.set(item.into());
}

pub(super) fn svg_length_list_replace_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_replace_item_callback(scope, args, rv, SvgListKind::Length);
}

pub(super) fn svg_number_list_replace_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_replace_item_callback(scope, args, rv, SvgListKind::Number);
}

pub(super) fn svg_value_list_replace_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    kind: SvgListKind,
) {
    let Some(parsed) = webidl::parse_args::<SvgListItemIndexArgs>(scope, &args) else {
        return;
    };
    let items = svg_value_list_items(scope, args.this(), kind);
    if parsed.index >= items.length() {
        throw_list_index_error(scope, parsed.index, items.length());
        return;
    }
    let item = svg_value_list_item_or_default(scope, parsed.item, kind);
    if let Some(replaced) = items
        .get_index(scope, parsed.index)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        clear_svg_value_list_item_owner_list(scope, replaced);
    }
    if parsed.index < items.length() {
        let _ = items.set_own_index(scope, parsed.index, item.into());
        set_svg_value_list_item_owner_list(scope, item, args.this());
    }
    reflect_svg_value_list_to_owner_attribute(scope, args.this(), kind);
    rv.set(item.into());
}

pub(super) fn svg_length_list_remove_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_remove_item_callback(scope, args, rv, SvgListKind::Length);
}

pub(super) fn svg_number_list_remove_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_remove_item_callback(scope, args, rv, SvgListKind::Number);
}

pub(super) fn svg_value_list_remove_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    kind: SvgListKind,
) {
    let Some(parsed) = webidl::parse_args::<SvgListIndexArgs>(scope, &args) else {
        return;
    };
    let index = parsed.index;
    let items = svg_value_list_items(scope, args.this(), kind);
    let length = items.length();
    if index >= length {
        throw_list_index_error(scope, parsed.index, items.length());
        return;
    }
    let Some(removed) = svg_list_item_or_throw(scope, items, index) else {
        return;
    };
    let next = v8::Array::new(scope, length.saturating_sub(1) as i32);
    for old_index in 0..length {
        if old_index == index {
            continue;
        }
        let new_index = if old_index < index {
            old_index
        } else {
            old_index - 1
        };
        if let Some(value) = items.get_index(scope, old_index) {
            let _ = next.set_own_index(scope, new_index, value);
        }
    }
    set_svg_value_list_items(scope, args.this(), next, kind);
    reflect_svg_value_list_to_owner_attribute(scope, args.this(), kind);
    rv.set(removed);
}

pub(super) fn svg_length_list_append_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_append_item_callback(scope, args, rv, SvgListKind::Length);
}

pub(super) fn svg_number_list_append_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_append_item_callback(scope, args, rv, SvgListKind::Number);
}

pub(super) fn svg_value_list_append_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    kind: SvgListKind,
) {
    let Some(parsed) = webidl::parse_args::<SvgListItemArgs>(scope, &args) else {
        return;
    };
    let item = svg_value_list_item_or_default(scope, parsed.item, kind);
    let items = svg_value_list_items(scope, args.this(), kind);
    set_svg_value_list_item_owner_list(scope, item, args.this());
    let _ = items.set_own_index(scope, items.length(), item.into());
    reflect_svg_value_list_to_owner_attribute(scope, args.this(), kind);
    rv.set(item.into());
}

pub(super) fn svg_transform_list_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_svg_receiver(scope, args.this(), "SVGTransformList", "length getter") {
        return;
    }
    let length = svg_transform_list_items(scope, args.this()).length();
    rv.set(v8::Integer::new_from_unsigned(scope, length).into());
}

pub(super) fn svg_transform_list_clear_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    set_svg_transform_list_items(scope, args.this(), v8::Array::new(scope, 0));
    reflect_svg_transform_list_to_owner_attribute(scope, args.this());
    rv.set_undefined();
}

pub(super) fn svg_transform_list_initialize_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgListItemArgs>(scope, &args) else {
        return;
    };
    let Some(item) = svg_transform_value_or_throw(scope, parsed.item) else {
        return;
    };
    let Some(items) = serialize_v8_array(scope, [item]) else {
        return;
    };
    set_svg_transform_list_items(scope, args.this(), items);
    reflect_svg_transform_list_to_owner_attribute(scope, args.this());
    rv.set(item.into());
}

pub(super) fn svg_transform_list_get_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgListIndexArgs>(scope, &args) else {
        return;
    };
    let items = svg_transform_list_items(scope, args.this());
    let Some(item) = svg_list_item_or_throw(scope, items, parsed.index) else {
        return;
    };
    rv.set(item);
}

pub(super) fn svg_transform_list_insert_item_before_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgListItemIndexArgs>(scope, &args) else {
        return;
    };
    let Some(item) = svg_transform_value_or_throw(scope, parsed.item) else {
        return;
    };
    let items = svg_transform_list_items(scope, args.this());
    let length = items.length();
    let index = parsed.index.min(length);
    let next = v8::Array::new(scope, (length + 1) as i32);
    for old_index in 0..length {
        let new_index = if old_index < index {
            old_index
        } else {
            old_index + 1
        };
        if let Some(value) = items.get_index(scope, old_index) {
            let _ = next.set_own_index(scope, new_index, value);
        }
    }
    let _ = next.set_own_index(scope, index, item.into());
    set_svg_transform_list_items(scope, args.this(), next);
    reflect_svg_transform_list_to_owner_attribute(scope, args.this());
    rv.set(item.into());
}

pub(super) fn svg_transform_list_replace_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgListItemIndexArgs>(scope, &args) else {
        return;
    };
    let items = svg_transform_list_items(scope, args.this());
    if parsed.index >= items.length() {
        throw_list_index_error(scope, parsed.index, items.length());
        return;
    }
    let Some(item) = svg_transform_value_or_throw(scope, parsed.item) else {
        return;
    };
    if let Some(replaced) = items
        .get_index(scope, parsed.index)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        clear_svg_transform_item_owner_list(scope, replaced);
    }
    if parsed.index < items.length() {
        let _ = items.set_own_index(scope, parsed.index, item.into());
        set_svg_transform_item_owner_list(scope, item, args.this());
    }
    reflect_svg_transform_list_to_owner_attribute(scope, args.this());
    rv.set(item.into());
}

pub(super) fn svg_transform_list_remove_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgListIndexArgs>(scope, &args) else {
        return;
    };
    let index = parsed.index;
    let items = svg_transform_list_items(scope, args.this());
    let length = items.length();
    if index >= length {
        throw_list_index_error(scope, parsed.index, items.length());
        return;
    }
    let Some(removed) = svg_list_item_or_throw(scope, items, index) else {
        return;
    };
    let next = v8::Array::new(scope, length.saturating_sub(1) as i32);
    for old_index in 0..length {
        if old_index == index {
            continue;
        }
        let new_index = if old_index < index {
            old_index
        } else {
            old_index - 1
        };
        if let Some(value) = items.get_index(scope, old_index) {
            let _ = next.set_own_index(scope, new_index, value);
        }
    }
    set_svg_transform_list_items(scope, args.this(), next);
    reflect_svg_transform_list_to_owner_attribute(scope, args.this());
    rv.set(removed);
}

pub(super) fn svg_transform_list_append_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgListItemArgs>(scope, &args) else {
        return;
    };
    let Some(item) = svg_transform_value_or_throw(scope, parsed.item) else {
        return;
    };
    let items = svg_transform_list_items(scope, args.this());
    set_svg_transform_item_owner_list(scope, item, args.this());
    let _ = items.set_own_index(scope, items.length(), item.into());
    reflect_svg_transform_list_to_owner_attribute(scope, args.this());
    rv.set(item.into());
}

pub(super) fn svg_transform_list_create_transform_from_matrix_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgListItemArgs>(scope, &args) else {
        return;
    };
    let Some(matrix) = cloned_svg_matrix_value_or_throw(scope, parsed.item) else {
        return;
    };
    let components = svg_matrix_components(scope, matrix);
    rv.set(build_svg_transform(scope, SvgTransform::matrix(components)).into());
}

pub(super) fn svg_transform_list_consolidate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let items = svg_transform_list_items(scope, args.this());
    if items.length() == 0 {
        rv.set(v8::null(scope).into());
        return;
    }
    let product =
        svg_geometry::consolidate_transform_matrices(svg_transform_list_components(scope, items))
            .unwrap_or_else(SvgMatrixComponents::identity);
    let transform = build_svg_transform(scope, SvgTransform::matrix(product));
    let Some(consolidated_items) = serialize_v8_array(scope, [transform]) else {
        return;
    };
    set_svg_transform_list_items(scope, args.this(), consolidated_items);
    reflect_svg_transform_list_to_owner_attribute(scope, args.this());
    rv.set(transform.into());
}

pub(super) fn svg_transform_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_TRANSFORM_ACCESSOR_NAMES,
        "SVGTransform attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    if !require_svg_receiver(
        scope,
        args.this(),
        "SVGTransform",
        &format!("{name} getter"),
    ) {
        return;
    }
    match name {
        "type" => {
            let value = svg_number_slot(scope, args.this(), SVG_TRANSFORM_TYPE_SLOT)
                .unwrap_or(SVG_TRANSFORM_TYPE_MATRIX as f64);
            rv.set(v8::Integer::new_from_unsigned(scope, value as u32).into());
        }
        "angle" => {
            let value =
                svg_number_slot(scope, args.this(), SVG_TRANSFORM_ANGLE_SLOT).unwrap_or(0.0);
            rv.set(v8::Number::new(scope, value).into());
        }
        "matrix" => rv.set(
            get_private_value(scope, args.this(), SVG_TRANSFORM_MATRIX_SLOT)
                .unwrap_or_else(|| build_svg_matrix(scope, SvgMatrixComponents::identity()).into()),
        ),
        _ => rv.set_undefined(),
    }
}

pub(super) fn svg_transform_set_matrix_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgMatrixArg>(scope, &args) else {
        return;
    };
    let Some(matrix) = cloned_svg_matrix_value_or_throw(scope, parsed.matrix) else {
        return;
    };
    let components = svg_matrix_components(scope, matrix);
    set_svg_transform_state(scope, args.this(), SvgTransform::matrix(components));
    reflect_svg_transform_item_to_owner_list(scope, args.this());
    rv.set_undefined();
}

pub(super) fn svg_svg_element_create_matrix_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(build_svg_matrix(scope, SvgMatrixComponents::identity()).into());
}

pub(super) fn svg_svg_element_deselect_all_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        crate::native_bridge::node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        webidl::throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    };
    let (is_svg_root, owner_document) = {
        let runtime = unsafe { &*runtime_ptr };
        let is_svg_root = runtime
            .dom_host()
            .node(handle)
            .and_then(|node| node.as_element())
            .is_some_and(|element| element.is_svg_element("svg"));
        let owner_document = runtime.dom_host().owner_document_handle(handle);
        (is_svg_root, owner_document)
    };
    if !is_svg_root {
        webidl::throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    }
    let Some(owner_document) = owner_document else {
        return;
    };
    let Some(window) = crate::native_bridge::document::document_associated_window_for_handle(
        scope,
        runtime_ptr,
        owner_document,
    ) else {
        return;
    };
    let Some(context) = window.get_creation_context(scope) else {
        return;
    };
    let scope = &mut v8::ContextScope::new(scope, context);
    let Some(selection) = selection_value_for_window(scope, window) else {
        return;
    };
    if selection_has_range(scope, selection) {
        selection_clear(scope, selection);
        selection_dispatch_change(scope);
    }
}

/// `createSVGLength()`：返回未挂到元素上的 0 长度。
pub(super) fn svg_svg_element_create_length_callback<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    rv.set(build_svg_length(scope, 0.0).into());
}

/// `createSVGNumber()`：返回未挂到列表上的 0。
pub(super) fn svg_svg_element_create_number_callback<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    rv.set(build_svg_number(scope, 0.0).into());
}

pub(super) fn svg_svg_element_create_transform_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(
        build_svg_transform(scope, SvgTransform::matrix(SvgMatrixComponents::identity())).into(),
    );
}

pub(super) fn svg_svg_element_create_transform_from_matrix_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgMatrixArg>(scope, &args) else {
        return;
    };
    let Some(matrix) = cloned_svg_matrix_value_or_throw(scope, parsed.matrix) else {
        return;
    };
    let components = svg_matrix_components(scope, matrix);
    rv.set(build_svg_transform(scope, SvgTransform::matrix(components)).into());
}

pub(super) fn svg_transform_set_translate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgTransformTranslateArgs>(scope, &args) else {
        return;
    };
    set_svg_transform_state(
        scope,
        args.this(),
        SvgTransform::translate(parsed.tx, parsed.ty),
    );
    reflect_svg_transform_item_to_owner_list(scope, args.this());
    rv.set_undefined();
}

pub(super) fn svg_transform_set_scale_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgTransformScaleArgs>(scope, &args) else {
        return;
    };
    set_svg_transform_state(
        scope,
        args.this(),
        SvgTransform::scale(parsed.sx, parsed.sy),
    );
    reflect_svg_transform_item_to_owner_list(scope, args.this());
    rv.set_undefined();
}

pub(super) fn svg_transform_set_rotate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgTransformRotateArgs>(scope, &args) else {
        return;
    };
    set_svg_transform_state(
        scope,
        args.this(),
        SvgTransform::rotate(parsed.angle, parsed.cx, parsed.cy),
    );
    reflect_svg_transform_item_to_owner_list(scope, args.this());
    rv.set_undefined();
}

pub(super) fn svg_transform_set_skew_x_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgAngleArg>(scope, &args) else {
        return;
    };
    set_svg_transform_state(scope, args.this(), SvgTransform::skew_x(parsed.angle));
    reflect_svg_transform_item_to_owner_list(scope, args.this());
    rv.set_undefined();
}

pub(super) fn svg_transform_set_skew_y_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgAngleArg>(scope, &args) else {
        return;
    };
    set_svg_transform_state(scope, args.this(), SvgTransform::skew_y(parsed.angle));
    reflect_svg_transform_item_to_owner_list(scope, args.this());
    rv.set_undefined();
}

pub(super) fn svg_matrix_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_MATRIX_ACCESSOR_NAMES,
        "SVGMatrix attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    if !require_svg_receiver(scope, args.this(), "SVGMatrix", &format!("{name} getter")) {
        return;
    }
    let slot = svg_matrix_slot(name).expect("SVGMatrix callback data must name a component");
    let value = svg_number_slot(scope, args.this(), slot).unwrap_or(svg_matrix_default(slot));
    rv.set(v8::Number::new(scope, value).into());
}

pub(super) fn svg_matrix_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_MATRIX_ACCESSOR_NAMES,
        "SVGMatrix attributes",
    ) else {
        return;
    };
    if !require_svg_receiver(scope, args.this(), "SVGMatrix", &format!("{name} setter")) {
        return;
    }
    let slot = svg_matrix_slot(name).expect("SVGMatrix callback data must name a component");
    let value = match webidl::convert::<webidl::Double>(
        scope,
        args.get(0),
        webidl::Context::member("SVGMatrix", "component"),
    ) {
        Ok(value) => value.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    set_private_value(
        scope,
        args.this(),
        slot,
        v8::Number::new(scope, value).into(),
    );
}

pub(super) fn svg_matrix_multiply_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgMatrixArg>(scope, &args) else {
        return;
    };
    let current = svg_matrix_components(scope, args.this());
    let Some(other) = svg_matrix_value_or_throw(scope, parsed.matrix) else {
        return;
    };
    let other = svg_matrix_components(scope, other);
    rv.set(build_svg_matrix(scope, current.multiply(other)).into());
}

pub(super) fn svg_matrix_inverse_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let current = svg_matrix_components(scope, args.this());
    if !current.is_invertible() {
        throw_dom_exception(
            scope,
            "InvalidStateError",
            11,
            "The matrix is not invertible.",
        );
        return;
    }
    let components = current.inverse();
    rv.set(build_svg_matrix(scope, components).into());
}

pub(super) fn svg_matrix_translate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgMatrixTranslateArgs>(scope, &args) else {
        return;
    };
    let matrix = svg_matrix_components(scope, args.this()).then_translate(parsed.x, parsed.y);
    rv.set(build_svg_matrix(scope, matrix).into());
}

pub(super) fn svg_matrix_scale_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgMatrixScaleArg>(scope, &args) else {
        return;
    };
    let matrix = svg_matrix_components(scope, args.this()).then_scale(parsed.scale_factor);
    rv.set(build_svg_matrix(scope, matrix).into());
}

pub(super) fn svg_matrix_scale_non_uniform_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgMatrixScaleNonUniformArgs>(scope, &args) else {
        return;
    };
    let matrix = svg_matrix_components(scope, args.this())
        .then_scale_non_uniform(parsed.scale_factor_x, parsed.scale_factor_y);
    rv.set(build_svg_matrix(scope, matrix).into());
}

pub(super) fn svg_matrix_rotate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgAngleArg>(scope, &args) else {
        return;
    };
    let matrix = svg_matrix_components(scope, args.this()).then_rotate(parsed.angle);
    rv.set(build_svg_matrix(scope, matrix).into());
}

pub(super) fn svg_matrix_rotate_from_vector_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgMatrixRotateFromVectorArgs>(scope, &args) else {
        return;
    };
    let Some(matrix) =
        svg_matrix_components(scope, args.this()).then_rotate_from_vector(parsed.x, parsed.y)
    else {
        throw_dom_exception(scope, "InvalidAccessError", 15, "Arguments cannot be zero.");
        return;
    };
    rv.set(build_svg_matrix(scope, matrix).into());
}

pub(super) fn svg_matrix_flip_x_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let matrix = svg_matrix_components(scope, args.this()).then_flip_x();
    rv.set(build_svg_matrix(scope, matrix).into());
}

pub(super) fn svg_matrix_flip_y_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let matrix = svg_matrix_components(scope, args.this()).then_flip_y();
    rv.set(build_svg_matrix(scope, matrix).into());
}

pub(super) fn svg_matrix_skew_x_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgAngleArg>(scope, &args) else {
        return;
    };
    let matrix = svg_matrix_components(scope, args.this()).then_skew_x(parsed.angle);
    rv.set(build_svg_matrix(scope, matrix).into());
}

pub(super) fn svg_matrix_skew_y_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgAngleArg>(scope, &args) else {
        return;
    };
    let matrix = svg_matrix_components(scope, args.this()).then_skew_y(parsed.angle);
    rv.set(build_svg_matrix(scope, matrix).into());
}

pub(super) fn svg_length_new_value_specified_units_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgLengthNewValueSpecifiedUnitsArgs>(scope, &args)
    else {
        return;
    };
    if !(parsed.value as f32).is_finite() { return webidl::throw_type_error(scope, "The provided float value is non-finite."); }
    let unit = u32::from(parsed.unit_type);
    if !(SVG_LENGTH_TYPE_NUMBER..=SVG_LENGTH_TYPE_PC).contains(&unit) { return super::angle::throw_unknown_unit(scope, "set value with", unit); }
    set_svg_length_numeric_value(scope, args.this(), parsed.value, unit);
    reflect_svg_length_to_owner_attribute(scope, args.this());
    rv.set_undefined();
}

pub(super) fn svg_length_convert_to_specified_units_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgLengthConvertToSpecifiedUnitsArgs>(scope, &args)
    else {
        return;
    };
    let unit = u32::from(parsed.unit_type);
    if !(SVG_LENGTH_TYPE_NUMBER..=SVG_LENGTH_TYPE_PC).contains(&unit) { return super::angle::throw_unknown_unit(scope, "convert to", unit); }
    let Some(value) = svg_length_user_value(scope, args.this()) else { return };
    // 相对单位没有可用系数时保留原数值，只替换单位。
    set_svg_length_numeric_value(scope, args.this(), f64::from((value / svg_length_unit_factor(unit).unwrap_or(1.0)) as f32), unit);
    reflect_svg_length_to_owner_attribute(scope, args.this());
    rv.set_undefined();
}

pub(super) fn svg_graphics_get_bbox_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let bbox = svg_graphics_bounding_box(scope, args.this()).unwrap_or(SvgGeometryBox {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    });
    rv.set(build_dom_rect_like(scope, bbox.x, bbox.y, bbox.width, bbox.height).into());
}

pub(super) fn svg_graphics_get_ctm_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(v8::null(scope).into());
}

pub(super) fn svg_graphics_get_screen_ctm_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(v8::null(scope).into());
}

pub(super) fn svg_geometry_is_point_in_fill_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(point) =
        optional_dom_point_init_arg(scope, &args, 0, "SVGGeometryElement.isPointInFill")
    else {
        return;
    };
    let contains = svg_fill_allows_paint(scope, args.this())
        && svg_geometry_element(scope, args.this()).is_some_and(|element| {
            svg_geometry::is_point_in_fill(&element, SvgGeometryPoint::new(point.x, point.y))
        });
    rv.set(v8::Boolean::new(scope, contains).into());
}

pub(super) fn svg_geometry_is_point_in_stroke_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(_point) =
        optional_dom_point_init_arg(scope, &args, 0, "SVGGeometryElement.isPointInStroke")
    else {
        return;
    };
    rv.set(v8::Boolean::new(scope, false).into());
}

pub(super) fn svg_geometry_get_total_length_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let length = svg_geometry_segments(scope, args.this())
        .iter()
        .fold(0.0, |total, segment| total + segment.length());
    rv.set(v8::Number::new(scope, length).into());
}

pub(super) fn svg_geometry_get_point_at_length_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgGeometryPointAtLengthArgs>(scope, &args) else {
        return;
    };
    let segments = svg_geometry_segments(scope, args.this());
    if segments.is_empty() { throw_dom_exception(scope, "InvalidStateError", 11, "The element's path is empty."); return; }
    let point = svg_geometry::point_at_length(&segments, f64::from(parsed.distance));
    rv.set(build_dom_point_like(scope, point.x, point.y).into());
}

/// 取得 receiver 的文字布局；不是已知节点或未连接文档时为空布局。
fn text_layout<'s>(scope: &mut v8::PinScope<'s, '_>, element: v8::Local<'s, v8::Object>) -> SvgTextLayout {
    match crate::native_bridge::node_runtime_and_handle_from_object(scope, element) {
        Ok((runtime, handle)) if unsafe { &*runtime }.dom_host().is_connected(handle) => svg_text_layout(unsafe { &*runtime }, handle),
        _ => SvgTextLayout { chars: Vec::new(), ascent: 0.0, descent: 0.0 },
    }
}

/// 列表下标越界；`length` 为当前项数。
pub(super) fn throw_list_index_error(scope: &mut v8::PinScope<'_, '_>, index: u32, length: u32) {
    throw_dom_exception(scope, "IndexSizeError", 1, format!("The index provided ({index}) is greater than or equal to the maximum bound ({length})."));
}

/// 校验字符下标；越界抛 IndexSizeError 并返回 None。
fn text_glyph<'a>(scope: &mut v8::PinScope<'_, '_>, layout: &'a SvgTextLayout, index: u32) -> Option<&'a SvgTextGlyph> {
    let glyph = layout.chars.get(index as usize);
    if glyph.is_none() {
        let count = layout.chars.len();
        let relation = if index as usize > count { "greater than" } else { "greater than or equal to" };
        throw_dom_exception(scope, "IndexSizeError", 1, format!("The charnum provided ({index}) is {relation} the maximum bound ({count})."));
    }
    glyph
}

pub(super) fn svg_text_content_get_number_of_chars_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let count = text_layout(scope, args.this()).chars.len();
    rv.set_int32(count as i32);
}

pub(super) fn svg_text_content_get_computed_text_length_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let length = text_layout(scope, args.this()).chars.iter().map(|glyph| glyph.width).sum::<f64>();
    rv.set(v8::Number::new(scope, f64::from(length as f32)).into());
}

pub(super) fn svg_text_content_get_substring_length_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(parsed) = webidl::parse_args::<SvgTextSubstringArgs>(scope, &args) else { return; };
    let layout = text_layout(scope, args.this());
    if text_glyph(scope, &layout, parsed.charnum).is_none() { return; }
    let length = layout.chars.iter().skip(parsed.charnum as usize).take(parsed.nchars as usize).map(|glyph| glyph.width).sum::<f64>();
    rv.set(v8::Number::new(scope, f64::from(length as f32)).into());
}

pub(super) fn svg_text_content_get_start_position_of_char_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(parsed) = webidl::parse_args::<SvgTextCharacterIndexArgs>(scope, &args) else { return; };
    let layout = text_layout(scope, args.this());
    let Some(glyph) = text_glyph(scope, &layout, parsed.charnum) else { return; };
    rv.set(build_dom_point_like(scope, glyph.x, glyph.y).into());
}

pub(super) fn svg_text_content_get_end_position_of_char_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(parsed) = webidl::parse_args::<SvgTextCharacterIndexArgs>(scope, &args) else { return; };
    let layout = text_layout(scope, args.this());
    let Some(glyph) = text_glyph(scope, &layout, parsed.charnum) else { return; };
    rv.set(build_dom_point_like(scope, glyph.x + glyph.width, glyph.y).into());
}

pub(super) fn svg_text_content_get_extent_of_char_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(parsed) = webidl::parse_args::<SvgTextCharacterIndexArgs>(scope, &args) else { return; };
    let layout = text_layout(scope, args.this());
    let Some(glyph) = text_glyph(scope, &layout, parsed.charnum) else { return; };
    rv.set(build_dom_rect_like(scope, glyph.x, glyph.y - layout.ascent, glyph.width, layout.ascent + layout.descent).into());
}

pub(super) fn svg_text_content_get_rotation_of_char_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(parsed) = webidl::parse_args::<SvgTextCharacterIndexArgs>(scope, &args) else { return; };
    let layout = text_layout(scope, args.this());
    if text_glyph(scope, &layout, parsed.charnum).is_some() { rv.set(v8::Number::new(scope, 0.0).into()); }
}

pub(super) fn svg_text_content_get_char_num_at_position_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(point) = optional_dom_point_init_arg(scope, &args, 0, "SVGTextContentElement.getCharNumAtPosition") else { return; };
    let layout = text_layout(scope, args.this());
    let index = layout.chars.iter().position(|glyph| (glyph.x..glyph.x + glyph.width).contains(&point.x) && (glyph.y - layout.ascent..=glyph.y + layout.descent).contains(&point.y));
    rv.set_int32(index.map_or(-1, |index| index as i32));
}

pub(super) fn svg_text_content_select_substring_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<SvgTextSubstringArgs>(scope, &args) else {
        return;
    };
    // shortcut: 只校验下标, 不改变页面选区; 页面读取 SVG 文字选区时再写入 Selection。
    let layout = text_layout(scope, args.this());
    if text_glyph(scope, &layout, parsed.charnum).is_some() { rv.set_undefined(); }
}
