pub(super) fn svg_fill_allows_paint<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    element: v8::Local<'s, v8::Object>,
) -> bool {
    svg_owner_attribute_value(scope, element, "fill")
        .is_none_or(|fill| !fill.trim().eq_ignore_ascii_case("none"))
}

pub(super) fn svg_transform_value_or_throw<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Object>> {
    let object = v8::Local::<v8::Object>::try_from(value).ok();
    if let Some(object) = object
        && web_api_interfaces::SVGTransform::is_instance(scope, object)
    {
        return Some(object);
    }
    webidl::throw_type_error(scope, "parameter 1 is not of type 'SVGTransform'.");
    None
}

pub(super) fn svg_list_item_or_throw<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    items: v8::Local<'s, v8::Array>,
    index: u32,
) -> Option<v8::Local<'s, v8::Value>> {
    if index >= items.length() {
        super::callbacks::throw_list_index_error(scope, index, items.length());
        return None;
    }
    match items.get_index(scope, index) {
        Some(value) => Some(value),
        None => {
            super::callbacks::throw_list_index_error(scope, index, items.length());
            None
        }
    }
}

pub(super) fn svg_matrix_value_or_throw<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Object>> {
    let object = v8::Local::<v8::Object>::try_from(value).ok();
    if let Some(object) = object
        && web_api_interfaces::SVGMatrix::is_instance(scope, object)
    {
        return Some(object);
    }
    webidl::throw_type_error(scope, "parameter 1 is not of type 'SVGMatrix'.");
    None
}

pub(super) fn cloned_svg_matrix_value_or_throw<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Object>> {
    let matrix = svg_matrix_value_or_throw(scope, value)?;
    let components = svg_matrix_components(scope, matrix);
    Some(build_svg_matrix(scope, components))
}

pub(super) fn svg_value_list_item_or_default<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    kind: SvgListKind,
) -> v8::Local<'s, v8::Object> {
    v8::Local::<v8::Object>::try_from(value).unwrap_or_else(|_| match kind {
        SvgListKind::Length => build_svg_length(scope, 0.0),
        SvgListKind::Number => build_svg_number(scope, 0.0),
    })
}

pub(super) fn svg_value_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    kind: SvgListKind,
) -> v8::Local<'s, v8::Array> {
    let slot = match kind {
        SvgListKind::Length => SVG_LENGTH_LIST_ITEMS_SLOT,
        SvgListKind::Number => SVG_NUMBER_LIST_ITEMS_SLOT,
    };
    get_private_value(scope, object, slot)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
        .unwrap_or_else(|| v8::Array::new(scope, 0))
}

pub(super) fn set_svg_value_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    items: v8::Local<'s, v8::Array>,
    kind: SvgListKind,
) {
    let slot = match kind {
        SvgListKind::Length => SVG_LENGTH_LIST_ITEMS_SLOT,
        SvgListKind::Number => SVG_NUMBER_LIST_ITEMS_SLOT,
    };
    if let Some(current) = get_private_value(scope, object, slot)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
    {
        detach_svg_value_list_items(scope, current);
    }
    attach_svg_value_list_items(scope, object, items);
    set_private_value(scope, object, slot, items.into());
}

pub(super) fn attach_svg_value_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
    items: v8::Local<'s, v8::Array>,
) {
    for index in 0..items.length() {
        if let Some(item) = items
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        {
            set_svg_value_list_item_owner_list(scope, item, list);
        }
    }
}

pub(super) fn detach_svg_value_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    items: v8::Local<'s, v8::Array>,
) {
    for index in 0..items.length() {
        if let Some(item) = items
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        {
            clear_svg_value_list_item_owner_list(scope, item);
        }
    }
}

pub(super) fn set_svg_value_list_item_owner_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
    list: v8::Local<'s, v8::Object>,
) {
    set_private_value(
        scope,
        item,
        SVG_VALUE_LIST_ITEM_OWNER_LIST_SLOT,
        list.into(),
    );
}

pub(super) fn clear_svg_value_list_item_owner_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
) {
    set_private_value(
        scope,
        item,
        SVG_VALUE_LIST_ITEM_OWNER_LIST_SLOT,
        v8::undefined(scope).into(),
    );
}

pub(super) fn set_svg_value_list_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) {
    set_private_value(scope, list, SVG_VALUE_LIST_OWNER_ELEMENT_SLOT, owner.into());
    set_private_value(
        scope,
        list,
        SVG_VALUE_LIST_OWNER_ATTRIBUTE_SLOT,
        v8_string(scope, attribute)
            .unwrap_or_else(|| v8str(scope, ""))
            .into(),
    );
}

pub(super) fn svg_animated_value_list_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    animated: v8::Local<'s, v8::Object>,
    name: &str,
    kind: SvgListKind,
) -> Option<v8::Local<'s, v8::Object>> {
    let slot = match (kind, name) {
        (SvgListKind::Length, "baseVal") => SVG_ANIMATED_LENGTH_LIST_BASE_VAL_SLOT,
        (SvgListKind::Length, "animVal") => SVG_ANIMATED_LENGTH_LIST_ANIM_VAL_SLOT,
        (SvgListKind::Number, "baseVal") => SVG_ANIMATED_NUMBER_LIST_BASE_VAL_SLOT,
        (SvgListKind::Number, "animVal") => SVG_ANIMATED_NUMBER_LIST_ANIM_VAL_SLOT,
        _ => return None,
    };
    get_private_value(scope, animated, slot)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

pub(super) fn sync_svg_animated_value_list_from_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    animated: v8::Local<'s, v8::Object>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
    kind: SvgListKind,
) {
    let raw = svg_owner_attribute_value(scope, owner, attribute);
    let raw_value = raw.clone().unwrap_or_default();
    if let Some(base_val) = svg_animated_value_list_member(scope, animated, "baseVal", kind)
        && svg_value_list_synced_attribute_value(scope, base_val)
            .as_deref()
            .is_some_and(|synced| synced == raw_value)
    {
        set_svg_value_list_owner_attribute(scope, base_val, owner, attribute);
        return;
    }
    let base_items = build_svg_value_list_items_from_attribute(scope, raw.as_deref(), kind);
    let anim_items = build_svg_value_list_items_from_attribute(scope, raw.as_deref(), kind);
    if let Some(base_val) = svg_animated_value_list_member(scope, animated, "baseVal", kind) {
        set_svg_value_list_items(scope, base_val, base_items, kind);
        set_svg_value_list_owner_attribute(scope, base_val, owner, attribute);
        set_svg_value_list_synced_attribute_value(scope, base_val, &raw_value);
    }
    if let Some(anim_val) = svg_animated_value_list_member(scope, animated, "animVal", kind) {
        set_svg_value_list_items(scope, anim_val, anim_items, kind);
        set_svg_value_list_synced_attribute_value(scope, anim_val, &raw_value);
    }
}

pub(super) fn build_svg_value_list_items_from_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    raw: Option<&str>,
    kind: SvgListKind,
) -> v8::Local<'s, v8::Array> {
    let values = build_svg_value_list_item_values_from_attribute(scope, raw, kind);
    serialize_v8_iter_array(scope, values).unwrap_or_else(|| v8::Array::new(scope, 0))
}

pub(super) fn build_svg_value_list_item_values_from_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    raw: Option<&str>,
    kind: SvgListKind,
) -> Vec<v8::Local<'s, v8::Object>> {
    let Some(raw) = raw else {
        return Vec::new();
    };
    match kind {
        SvgListKind::Length => svg_geometry::parse_length_list(raw)
            .unwrap_or_default()
            .into_iter()
            .map(|parsed| {
                build_svg_length_from_parsed(scope, svg_parsed_length_from_svg_length(parsed))
            })
            .collect(),
        SvgListKind::Number => svg_geometry::parse_number_list(raw)
            .unwrap_or_default()
            .into_iter()
            .map(|value| build_svg_number(scope, value))
            .collect(),
    }
}

pub(super) fn reflect_svg_value_list_to_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
    kind: SvgListKind,
) {
    let Some(owner) = get_private_value(scope, list, SVG_VALUE_LIST_OWNER_ELEMENT_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return;
    };
    let Some(attribute) = get_private_value(scope, list, SVG_VALUE_LIST_OWNER_ATTRIBUTE_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .filter(|value| !value.is_empty())
    else {
        return;
    };
    let value = serialize_svg_value_list_items(scope, list, kind);
    let Ok((runtime_ptr, handle)) =
        crate::native_bridge::node_runtime_and_handle_from_object(scope, owner)
    else {
        return;
    };
    let runtime = unsafe { &mut *runtime_ptr };
    let _ = runtime.set_attribute(scope, runtime_ptr, handle, &attribute, &value);
    set_svg_value_list_synced_attribute_value(scope, list, &value);
}

pub(super) fn reflect_svg_value_list_item_to_owner_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
    kind: SvgListKind,
) {
    let Some(list) = get_private_value(scope, item, SVG_VALUE_LIST_ITEM_OWNER_LIST_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return;
    };
    reflect_svg_value_list_to_owner_attribute(scope, list, kind);
}

pub(super) fn svg_value_list_synced_attribute_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
) -> Option<String> {
    get_private_value(scope, list, SVG_VALUE_LIST_SYNCED_ATTRIBUTE_VALUE_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

pub(super) fn set_svg_value_list_synced_attribute_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
    value: &str,
) {
    set_private_value(
        scope,
        list,
        SVG_VALUE_LIST_SYNCED_ATTRIBUTE_VALUE_SLOT,
        v8_string(scope, value)
            .unwrap_or_else(|| v8str(scope, ""))
            .into(),
    );
}

pub(super) fn serialize_svg_value_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
    kind: SvgListKind,
) -> String {
    let items = svg_value_list_items(scope, list, kind);
    let mut values = Vec::with_capacity(items.length() as usize);
    for index in 0..items.length() {
        if let Some(value) = items
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
            .and_then(|item| serialize_svg_value_list_item(scope, item, kind))
        {
            values.push(value);
        }
    }
    values.join(" ")
}

pub(super) fn serialize_svg_value_list_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
    kind: SvgListKind,
) -> Option<String> {
    match kind {
        SvgListKind::Length => get_private_value(scope, item, SVG_LENGTH_VALUE_AS_STRING_SLOT)
            .and_then(|value| value.to_string(scope))
            .map(|value| value.to_rust_string_lossy(scope)),
        SvgListKind::Number => {
            let value = svg_number_slot(scope, item, SVG_NUMBER_VALUE_SLOT)?;
            Some(svg_geometry::serialize_number(value))
        }
    }
}

pub(super) fn svg_transform_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Array> {
    get_private_value(scope, object, SVG_TRANSFORM_LIST_ITEMS_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
        .unwrap_or_else(|| v8::Array::new(scope, 0))
}

pub(super) fn set_svg_transform_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    items: v8::Local<'s, v8::Array>,
) {
    if let Some(current) = get_private_value(scope, object, SVG_TRANSFORM_LIST_ITEMS_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
    {
        detach_svg_transform_list_items(scope, current);
    }
    attach_svg_transform_list_items(scope, object, items);
    set_private_value(scope, object, SVG_TRANSFORM_LIST_ITEMS_SLOT, items.into());
}

pub(super) fn attach_svg_transform_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
    items: v8::Local<'s, v8::Array>,
) {
    for index in 0..items.length() {
        if let Some(item) = items
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        {
            set_svg_transform_item_owner_list(scope, item, list);
        }
    }
}

pub(super) fn detach_svg_transform_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    items: v8::Local<'s, v8::Array>,
) {
    for index in 0..items.length() {
        if let Some(item) = items
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        {
            clear_svg_transform_item_owner_list(scope, item);
        }
    }
}

pub(super) fn set_svg_transform_item_owner_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
    list: v8::Local<'s, v8::Object>,
) {
    set_private_value(
        scope,
        item,
        SVG_TRANSFORM_LIST_ITEM_OWNER_LIST_SLOT,
        list.into(),
    );
}

pub(super) fn clear_svg_transform_item_owner_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
) {
    set_private_value(
        scope,
        item,
        SVG_TRANSFORM_LIST_ITEM_OWNER_LIST_SLOT,
        v8::undefined(scope).into(),
    );
}

pub(super) fn set_svg_transform_list_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) {
    set_private_value(
        scope,
        list,
        SVG_TRANSFORM_LIST_OWNER_ELEMENT_SLOT,
        owner.into(),
    );
    set_private_value(
        scope,
        list,
        SVG_TRANSFORM_LIST_OWNER_ATTRIBUTE_SLOT,
        v8_string(scope, attribute)
            .unwrap_or_else(|| v8str(scope, ""))
            .into(),
    );
}

pub(super) fn svg_animated_transform_list_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    animated: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let slot = match name {
        "baseVal" => SVG_ANIMATED_TRANSFORM_LIST_BASE_VAL_SLOT,
        "animVal" => SVG_ANIMATED_TRANSFORM_LIST_ANIM_VAL_SLOT,
        _ => return None,
    };
    get_private_value(scope, animated, slot)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

pub(super) fn sync_svg_animated_transform_list_from_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    animated: v8::Local<'s, v8::Object>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) {
    let raw = svg_owner_attribute_value(scope, owner, attribute);
    let raw_value = raw.as_deref().unwrap_or_default();
    for member in ["baseVal", "animVal"] {
        let Some(list) = svg_animated_transform_list_member(scope, animated, member) else {
            continue;
        };
        if member == "baseVal" {
            set_svg_transform_list_owner_attribute(scope, list, owner, attribute);
        }
        if svg_transform_list_synced_attribute_value(scope, list).as_deref() == Some(raw_value) {
            continue;
        }
        let items = build_svg_transform_list_items_from_attribute(scope, raw.as_deref());
        set_svg_transform_list_items(scope, list, items);
        set_svg_transform_list_synced_attribute_value(scope, list, raw_value);
    }
}

pub(super) fn build_svg_transform_list_items_from_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    raw: Option<&str>,
) -> v8::Local<'s, v8::Array> {
    let transforms = raw
        .and_then(svg_geometry::parse_transform_attribute)
        .map(|transforms| {
            transforms
                .into_iter()
                .map(|transform| build_svg_transform_from_parsed(scope, transform))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    serialize_v8_iter_array(scope, transforms).unwrap_or_else(|| v8::Array::new(scope, 0))
}

pub(super) fn build_svg_transform_from_parsed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transform: SvgTransform,
) -> v8::Local<'s, v8::Object> {
    build_svg_transform(scope, transform)
}

pub(super) fn svg_transform_type_for_kind(kind: SvgTransformKind) -> u32 {
    match kind {
        SvgTransformKind::Matrix => SVG_TRANSFORM_TYPE_MATRIX,
        SvgTransformKind::Translate => SVG_TRANSFORM_TYPE_TRANSLATE,
        SvgTransformKind::Scale => SVG_TRANSFORM_TYPE_SCALE,
        SvgTransformKind::Rotate => SVG_TRANSFORM_TYPE_ROTATE,
        SvgTransformKind::SkewX => SVG_TRANSFORM_TYPE_SKEWX,
        SvgTransformKind::SkewY => SVG_TRANSFORM_TYPE_SKEWY,
    }
}

pub(super) fn reflect_svg_transform_list_to_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
) {
    let Some(owner) = get_private_value(scope, list, SVG_TRANSFORM_LIST_OWNER_ELEMENT_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return;
    };
    let Some(attribute) = get_private_value(scope, list, SVG_TRANSFORM_LIST_OWNER_ATTRIBUTE_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .filter(|value| !value.is_empty())
    else {
        return;
    };
    let value = serialize_svg_transform_list_items(scope, list);
    let Ok((runtime_ptr, handle)) =
        crate::native_bridge::node_runtime_and_handle_from_object_or_detached(scope, owner)
    else {
        return;
    };
    let runtime = unsafe { &mut *runtime_ptr };
    let _ = runtime.set_attribute(scope, runtime_ptr, handle, &attribute, &value);
    set_svg_transform_list_synced_attribute_value(scope, list, &value);
}

pub(super) fn reflect_svg_transform_item_to_owner_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
) {
    let Some(list) = get_private_value(scope, item, SVG_TRANSFORM_LIST_ITEM_OWNER_LIST_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return;
    };
    reflect_svg_transform_list_to_owner_attribute(scope, list);
}

pub(super) fn svg_transform_list_synced_attribute_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
) -> Option<String> {
    get_private_value(scope, list, SVG_TRANSFORM_LIST_SYNCED_ATTRIBUTE_VALUE_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

pub(super) fn set_svg_transform_list_synced_attribute_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
    value: &str,
) {
    set_private_value(
        scope,
        list,
        SVG_TRANSFORM_LIST_SYNCED_ATTRIBUTE_VALUE_SLOT,
        v8_string(scope, value)
            .unwrap_or_else(|| v8str(scope, ""))
            .into(),
    );
}

pub(super) fn serialize_svg_transform_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
) -> String {
    let items = svg_transform_list_items(scope, list);
    let components = svg_transform_list_components(scope, items);
    svg_geometry::serialize_transform_list(&components)
}

pub(super) fn svg_transform_list_components<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    items: v8::Local<'s, v8::Array>,
) -> Vec<SvgMatrixComponents> {
    let mut components = Vec::with_capacity(items.length() as usize);
    for index in 0..items.length() {
        if let Some(value) = items
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        {
            components.push(svg_transform_matrix_components(scope, value));
        }
    }
    components
}

pub(super) fn set_svg_transform_state(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    transform: SvgTransform,
) {
    let matrix = build_svg_matrix(scope, transform.matrix);
    set_private_value(
        scope,
        object,
        SVG_TRANSFORM_TYPE_SLOT,
        v8::Integer::new_from_unsigned(scope, svg_transform_type_for_kind(transform.kind)).into(),
    );
    set_private_value(
        scope,
        object,
        SVG_TRANSFORM_ANGLE_SLOT,
        v8::Number::new(scope, transform.angle).into(),
    );
    set_private_value(scope, object, SVG_TRANSFORM_MATRIX_SLOT, matrix.into());
}

pub(super) fn svg_number_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<f64> {
    get_private_value(scope, object, slot).and_then(|value| value.number_value(scope))
}

pub(super) fn svg_matrix_components<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> SvgMatrixComponents {
    SvgMatrixComponents {
        a: svg_number_slot(scope, object, SVG_MATRIX_A_SLOT).unwrap_or(1.0),
        b: svg_number_slot(scope, object, SVG_MATRIX_B_SLOT).unwrap_or(0.0),
        c: svg_number_slot(scope, object, SVG_MATRIX_C_SLOT).unwrap_or(0.0),
        d: svg_number_slot(scope, object, SVG_MATRIX_D_SLOT).unwrap_or(1.0),
        e: svg_number_slot(scope, object, SVG_MATRIX_E_SLOT).unwrap_or(0.0),
        f: svg_number_slot(scope, object, SVG_MATRIX_F_SLOT).unwrap_or(0.0),
    }
}

pub(super) fn svg_transform_matrix_components<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transform: v8::Local<'s, v8::Object>,
) -> SvgMatrixComponents {
    get_private_value(scope, transform, SVG_TRANSFORM_MATRIX_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .map(|matrix| svg_matrix_components(scope, matrix))
        .unwrap_or_else(SvgMatrixComponents::identity)
}

pub(super) fn svg_matrix_slot(name: &str) -> Option<&'static str> {
    match name {
        "a" => Some(SVG_MATRIX_A_SLOT),
        "b" => Some(SVG_MATRIX_B_SLOT),
        "c" => Some(SVG_MATRIX_C_SLOT),
        "d" => Some(SVG_MATRIX_D_SLOT),
        "e" => Some(SVG_MATRIX_E_SLOT),
        "f" => Some(SVG_MATRIX_F_SLOT),
        _ => None,
    }
}

pub(super) fn svg_matrix_default(slot: &str) -> f64 {
    match slot {
        SVG_MATRIX_A_SLOT | SVG_MATRIX_D_SLOT => 1.0,
        _ => 0.0,
    }
}

pub(super) fn svg_animated_length_attribute_slot(name: &str) -> &'static str {
    match name {
        "x" => "__moliSvgAnimatedX",
        "y" => "__moliSvgAnimatedY",
        "width" => "__moliSvgAnimatedWidth",
        "height" => "__moliSvgAnimatedHeight",
        "cx" => "__moliSvgAnimatedCx",
        "cy" => "__moliSvgAnimatedCy",
        "r" => "__moliSvgAnimatedR",
        "rx" => "__moliSvgAnimatedRx",
        "ry" => "__moliSvgAnimatedRy",
        "x1" => "__moliSvgAnimatedX1",
        "y1" => "__moliSvgAnimatedY1",
        "x2" => "__moliSvgAnimatedX2",
        "y2" => "__moliSvgAnimatedY2",
        _ => "__moliSvgAnimatedUnknown",
    }
}

#[derive(Clone, Copy)]
pub(super) struct SvgParsedLength {
    value: f64,
    unit_type: u32,
    raw: Option<&'static str>,
}

impl Default for SvgParsedLength {
    fn default() -> Self {
        Self {
            value: 0.0,
            unit_type: SVG_LENGTH_TYPE_NUMBER,
            raw: Some("0"),
        }
    }
}

pub(super) fn svg_length_number_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<f64> {
    let value = get_private_value(scope, object, slot)?;
    value.number_value(scope)
}

pub(super) fn set_svg_length_numeric_value(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    value: f64,
    unit_type: u32,
) {
    let value_as_string = serialize_svg_length_value(super::angle::format_svg_number(value as f32).parse().unwrap_or(value), unit_type);
    set_svg_length_parsed_value(
        scope,
        object,
        SvgParsedLength {
            value,
            unit_type,
            raw: None,
        },
    );
    set_svg_length_value_string(scope, object, &value_as_string);
}

pub(super) fn set_svg_length_parsed_value(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    parsed: SvgParsedLength,
) {
    set_private_value(
        scope,
        object,
        SVG_LENGTH_UNIT_TYPE_SLOT,
        v8::Number::new(scope, parsed.unit_type as f64).into(),
    );
    let raw = parsed
        .raw
        .map(str::to_owned)
        .or_else(|| Some(serialize_svg_length_value(parsed.value, parsed.unit_type)))
        .unwrap_or_else(|| "0".to_owned());
    set_svg_length_value(scope, object, parsed.value, &raw);
}

pub(super) fn set_svg_length_value(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    value: f64,
    value_as_string: &str,
) {
    set_private_value(
        scope,
        object,
        SVG_LENGTH_VALUE_SLOT,
        v8::Number::new(scope, value).into(),
    );
    set_svg_length_value_string(scope, object, value_as_string);
}

pub(super) fn set_svg_length_value_string(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    value_as_string: &str,
) {
    set_private_value(
        scope,
        object,
        SVG_LENGTH_VALUE_AS_STRING_SLOT,
        v8_string(scope, value_as_string)
            .unwrap_or_else(|| v8str(scope, "0"))
            .into(),
    );
}

pub(super) fn sync_svg_animated_length_from_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    animated: v8::Local<'s, v8::Object>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) {
    let parsed = svg_owner_attribute_value(scope, owner, attribute)
        .as_deref()
        .and_then(parse_svg_length_value)
        .unwrap_or_default();
    if let Some(base_val) = get_private_value(scope, animated, SVG_ANIMATED_LENGTH_BASE_VAL_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        set_svg_length_parsed_value(scope, base_val, parsed);
        set_svg_length_owner_attribute(scope, base_val, owner, attribute);
    }
    if let Some(anim_val) = get_private_value(scope, animated, SVG_ANIMATED_LENGTH_ANIM_VAL_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        set_svg_length_parsed_value(scope, anim_val, parsed);
    }
}

pub(super) fn set_svg_animated_number_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    animated: v8::Local<'s, v8::Object>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) {
    set_private_value(
        scope,
        animated,
        SVG_ANIMATED_NUMBER_OWNER_ELEMENT_SLOT,
        owner.into(),
    );
    set_private_value(
        scope,
        animated,
        SVG_ANIMATED_NUMBER_OWNER_ATTRIBUTE_SLOT,
        v8_string(scope, attribute)
            .unwrap_or_else(|| v8str(scope, ""))
            .into(),
    );
}

pub(super) fn sync_svg_animated_number_from_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    animated: v8::Local<'s, v8::Object>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) {
    set_svg_animated_number_owner_attribute(scope, animated, owner, attribute);
    let value = svg_owner_attribute_value(scope, owner, attribute)
        .as_deref()
        .and_then(parse_svg_number_value)
        .unwrap_or(0.0);
    let value = v8::Number::new(scope, value);
    set_private_value(
        scope,
        animated,
        SVG_ANIMATED_NUMBER_BASE_VAL_SLOT,
        value.into(),
    );
    set_private_value(
        scope,
        animated,
        SVG_ANIMATED_NUMBER_ANIM_VAL_SLOT,
        value.into(),
    );
}

pub(super) fn reflect_svg_animated_number_to_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    animated: v8::Local<'s, v8::Object>,
) {
    let Some(owner) = get_private_value(scope, animated, SVG_ANIMATED_NUMBER_OWNER_ELEMENT_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return;
    };
    let Some(attribute) =
        get_private_value(scope, animated, SVG_ANIMATED_NUMBER_OWNER_ATTRIBUTE_SLOT)
            .and_then(|value| value.to_string(scope))
            .map(|value| value.to_rust_string_lossy(scope))
            .filter(|value| !value.is_empty())
    else {
        return;
    };
    let value = svg_number_slot(scope, animated, SVG_ANIMATED_NUMBER_BASE_VAL_SLOT).unwrap_or(0.0);
    let value = svg_geometry::serialize_number(value);
    let Ok((runtime_ptr, handle)) =
        crate::native_bridge::node_runtime_and_handle_from_object(scope, owner)
    else {
        return;
    };
    let runtime = unsafe { &mut *runtime_ptr };
    let _ = runtime.set_attribute(scope, runtime_ptr, handle, &attribute, &value);
}

pub(super) fn set_svg_length_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    length: v8::Local<'s, v8::Object>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) {
    set_private_value(scope, length, SVG_LENGTH_OWNER_ELEMENT_SLOT, owner.into());
    set_private_value(
        scope,
        length,
        SVG_LENGTH_OWNER_ATTRIBUTE_SLOT,
        v8_string(scope, attribute)
            .unwrap_or_else(|| v8str(scope, ""))
            .into(),
    );
}

pub(super) fn reflect_svg_length_to_owner_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    length: v8::Local<'s, v8::Object>,
) {
    let Some(owner) = get_private_value(scope, length, SVG_LENGTH_OWNER_ELEMENT_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return;
    };
    let Some(attribute) = get_private_value(scope, length, SVG_LENGTH_OWNER_ATTRIBUTE_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .filter(|value| !value.is_empty())
    else {
        return;
    };
    let Some(value) = get_private_value(scope, length, SVG_LENGTH_VALUE_AS_STRING_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
    else {
        return;
    };
    let Ok((runtime_ptr, handle)) =
        crate::native_bridge::node_runtime_and_handle_from_object_or_detached(scope, owner)
    else {
        return;
    };
    let runtime = unsafe { &mut *runtime_ptr };
    let _ = runtime.set_attribute(scope, runtime_ptr, handle, &attribute, &value);
}

pub(super) fn svg_owner_attribute_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) -> Option<String> {
    let (runtime_ptr, handle) =
        crate::native_bridge::node_runtime_and_handle_from_object_or_detached(scope, owner).ok()?;
    let runtime = unsafe { &mut *runtime_ptr };
    runtime.dom_host().get_attribute(handle, attribute)
}

pub(super) fn parse_svg_length_value(raw: &str) -> Option<SvgParsedLength> {
    svg_geometry::parse_length(raw).map(svg_parsed_length_from_svg_length)
}

pub(super) fn svg_parsed_length_from_svg_length(length: SvgLength) -> SvgParsedLength {
    SvgParsedLength {
        value: length.value,
        unit_type: svg_length_unit_type(length.unit),
        raw: None,
    }
}

pub(super) fn svg_length_unit_type(unit: SvgLengthUnit) -> u32 {
    match unit {
        SvgLengthUnit::Number => SVG_LENGTH_TYPE_NUMBER,
        SvgLengthUnit::Percentage => SVG_LENGTH_TYPE_PERCENTAGE,
        SvgLengthUnit::Ems => SVG_LENGTH_TYPE_EMS,
        SvgLengthUnit::Exs => SVG_LENGTH_TYPE_EXS,
        SvgLengthUnit::Px => SVG_LENGTH_TYPE_PX,
        SvgLengthUnit::Cm => SVG_LENGTH_TYPE_CM,
        SvgLengthUnit::Mm => SVG_LENGTH_TYPE_MM,
        SvgLengthUnit::In => SVG_LENGTH_TYPE_IN,
        SvgLengthUnit::Pt => SVG_LENGTH_TYPE_PT,
        SvgLengthUnit::Pc => SVG_LENGTH_TYPE_PC,
    }
}

pub(super) fn parse_svg_number_value(raw: &str) -> Option<f64> {
    svg_geometry::parse_number(raw)
}

pub(super) fn serialize_svg_length_value(value: f64, unit_type: u32) -> String {
    SvgLength::new(value, svg_length_unit_from_type(unit_type)).serialize()
}

pub(super) fn svg_length_unit_from_type(unit_type: u32) -> SvgLengthUnit {
    match unit_type {
        SVG_LENGTH_TYPE_PERCENTAGE => SvgLengthUnit::Percentage,
        SVG_LENGTH_TYPE_EMS => SvgLengthUnit::Ems,
        SVG_LENGTH_TYPE_EXS => SvgLengthUnit::Exs,
        SVG_LENGTH_TYPE_PX => SvgLengthUnit::Px,
        SVG_LENGTH_TYPE_CM => SvgLengthUnit::Cm,
        SVG_LENGTH_TYPE_MM => SvgLengthUnit::Mm,
        SVG_LENGTH_TYPE_IN => SvgLengthUnit::In,
        SVG_LENGTH_TYPE_PT => SvgLengthUnit::Pt,
        SVG_LENGTH_TYPE_PC => SvgLengthUnit::Pc,
        _ => SvgLengthUnit::Number,
    }
}
