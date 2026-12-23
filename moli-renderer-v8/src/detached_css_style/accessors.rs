/// 处理CSS原生调用；scope/args指定Realm和合法receiver，rv交付实际状态；非法receiver或WebIDL转换失败抛错，live与脱离DOM对象复用各自状态。
pub(crate) fn style_length_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_lightweight_style_object(scope, args.this()) {
        crate::native_bridge::element::style_length_getter_callback(scope, args, rv);
        return;
    }
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    let length = style_property_names(scope, style).len() as i32;
    rv.set(v8::Integer::new(scope, length).into());
}

/// 从原样式状态读取所属rule；scope/args/rv为作用域、调用和返回槽，返回parentRule或null，非法receiver沿用原TypeError，仅由CSSStyleDeclaration原型getter调用。
pub(crate) fn style_parent_rule_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if crate::native_bridge::element::is_live_style_declaration_object(scope, args.this()) {
        rv.set_null();
        return;
    }
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    match style_private_value(scope, style, STYLE_PARENT_RULE_SLOT) { Some(rule) => rv.set(rule), None => rv.set_null() }
}

/// 处理CSS原生调用；scope/args指定Realm和合法receiver，rv交付实际状态；非法receiver或WebIDL转换失败抛错，live与脱离DOM对象复用各自状态。
pub(crate) fn style_css_text_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_lightweight_style_object(scope, args.this()) {
        crate::native_bridge::element::style_css_text_getter_callback(scope, args, rv);
        return;
    }
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    let css_text = lightweight_css_style_css_text(scope, style).unwrap_or_default();
    if let Some(value) = v8_string(scope, &css_text) {
        rv.set(value.into());
    } else {
        rv.set_empty_string();
    }
}

fn stylo_declaration_block_css_text_for_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> Option<String> {
    if !style_uses_stylo_declaration_block(scope, style)
        || !lightweight_style_interface_uses_standard_declarations(scope, style)
    {
        return None;
    }
    if let Some(block) = stored_stylo_declaration_block(scope, style) {
        let side_entries = raw_style_entries(scope, style);
        if side_entries.is_empty() {
            return Some(block.css_text());
        }
        let entries = style_entries_from_stylo_snapshot(scope, style, &block, &side_entries);
        return serialize_css_style_entries_with_pdb_block(&entries, &side_entries, &block);
    }
    let entries = raw_style_entries(scope, style);
    if !entries
        .iter()
        .all(|entry| detached_style_entry_css_text_uses_pdb(scope, style, &entry.name))
    {
        return None;
    }
    crate::native_bridge::element::style_entries_css_text_with_pdb(&entries)
}

fn detached_style_entry_css_text_uses_pdb<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> bool {
    detached_style_property_query_uses_pdb(scope, style, name)
}

/// 处理CSS原生调用；scope/args指定Realm和合法receiver，rv交付实际状态；非法receiver或WebIDL转换失败抛错，live与脱离DOM对象复用各自状态。
pub(crate) fn style_css_text_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_lightweight_style_object(scope, args.this()) {
        crate::native_bridge::element::style_css_text_setter_callback(scope, args, _rv);
        return;
    }
    let value = args.get(0);
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    let css_text = if value.is_null_or_undefined() {
        String::new()
    } else {
        value
            .to_string(scope)
            .map(|value| value.to_rust_string_lossy(scope))
            .unwrap_or_default()
    };
    let _ = set_lightweight_css_style_css_text(scope, style, &css_text);
}

/// 处理CSS原生调用；scope/args指定Realm和合法receiver，rv交付实际状态；非法receiver或WebIDL转换失败抛错，live与脱离DOM对象复用各自状态。
pub(crate) fn style_named_property_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = args.data().to_string(scope) else {
        rv.set_empty_string();
        return;
    };
    let name = canonical_style_property_identifier(&name.to_rust_string_lossy(scope));
    if !is_lightweight_style_object(scope, args.this()) {
        if !crate::native_bridge::element::is_live_style_declaration_object(scope, args.this()) {
            throw_type_error(scope, "Illegal invocation");
            return;
        }
        let value = crate::native_bridge::element::live_style_named_property_value(
            scope,
            args.this(),
            &name,
        )
        .unwrap_or_default();
        if let Some(value) = v8_string(scope, &value) {
            rv.set(value.into());
        } else {
            rv.set_empty_string();
        }
        return;
    }
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    let value = style_property_value(scope, style, &name);
    if let Some(value) = v8_string(scope, &value) {
        rv.set(value.into());
    } else {
        rv.set_empty_string();
    }
}

/// 处理CSS原生调用；scope/args指定Realm和合法receiver，rv交付实际状态；非法receiver或WebIDL转换失败抛错，live与脱离DOM对象复用各自状态。
pub(crate) fn style_named_property_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = args.data().to_string(scope) else {
        return;
    };
    let value = args.get(0);
    let name = name.to_rust_string_lossy(scope);
    let name = canonical_style_property_identifier(&name);
    if !is_lightweight_style_object(scope, args.this()) {
        if !crate::native_bridge::element::is_live_style_declaration_object(scope, args.this()) {
            throw_type_error(scope, "Illegal invocation");
            return;
        }
        let _ = crate::native_bridge::element::set_live_style_named_property_value(
            scope,
            args.this(),
            &name,
            value,
        );
        return;
    }
    let value = if value.is_null_or_undefined() {
        String::new()
    } else {
        value
            .to_string(scope)
            .map(|value| value.to_rust_string_lossy(scope))
            .unwrap_or_default()
    };
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    set_style_entry(scope, style, &name, &value, false);
    notify_style_changed(scope, style);
}

/// 处理CSS原生调用；scope/args指定Realm和合法receiver，rv交付实际状态；非法receiver或WebIDL转换失败抛错，live与脱离DOM对象复用各自状态。
pub(crate) fn style_set_property_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_css_style_declaration_receiver(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if crate::native_bridge::element::is_live_style_declaration_object(scope, args.this()) {
        crate::native_bridge::element::style_set_property_callback(scope, args, _rv);
        return;
    }
    if args.length() > 1 && args.get(1).is_undefined() {
        return;
    }
    let Some(parsed) = webidl::parse_args::<CssStyleDeclarationSetPropertyArgs>(scope, &args)
    else {
        return;
    };
    if !parsed.priority.is_empty() && !parsed.priority.eq_ignore_ascii_case("important") {
        return;
    }
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    set_style_entry(
        scope,
        style,
        &parsed.property,
        &parsed.value,
        parsed.priority.eq_ignore_ascii_case("important"),
    );
    notify_style_changed(scope, style);
}

/// 处理CSS原生调用；scope/args指定Realm和合法receiver，rv交付实际状态；非法receiver或WebIDL转换失败抛错，live与脱离DOM对象复用各自状态。
pub(crate) fn style_get_property_value_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_css_style_declaration_receiver(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if crate::native_bridge::element::is_live_style_declaration_object(scope, args.this()) {
        crate::native_bridge::element::style_get_property_value_callback(scope, args, rv);
        return;
    }
    let Some(parsed) = webidl::parse_args::<CssStyleDeclarationPropertyArgs>(scope, &args) else {
        rv.set_empty_string();
        return;
    };
    let name = canonical_style_property_name(&parsed.property);
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    let value = style_property_value(scope, style, &name);
    if let Some(value) = v8_string(scope, &value) {
        rv.set(value.into());
    } else {
        rv.set_empty_string();
    }
}

/// 处理CSS原生调用；scope/args指定Realm和合法receiver，rv交付实际状态；非法receiver或WebIDL转换失败抛错，live与脱离DOM对象复用各自状态。
pub(crate) fn style_remove_property_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_css_style_declaration_receiver(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if crate::native_bridge::element::is_live_style_declaration_object(scope, args.this()) {
        crate::native_bridge::element::style_remove_property_callback(scope, args, rv);
        return;
    }
    let Some(parsed) = webidl::parse_args::<CssStyleDeclarationPropertyArgs>(scope, &args) else {
        rv.set_empty_string();
        return;
    };
    let name = canonical_style_property_name(&parsed.property);
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    let previous = style_property_value(scope, style, &name);
    let previous = if name == "text-decoration"
        && cssom_text_decoration_line_value_is_compat(&style_property_value(
            scope,
            style,
            "text-decoration-line",
        )) {
        String::new()
    } else {
        previous
    };
    if name == "all" {
        let names = style_names(scope, style);
        for name in names {
            if name == "all" || all_shorthand_applies_to(&name) {
                set_style_entry(scope, style, &name, "", false);
            }
        }
    } else {
        set_style_entry(scope, style, &name, "", false);
    }
    notify_style_changed(scope, style);
    if let Some(previous) = v8_string(scope, &previous) {
        rv.set(previous.into());
    } else {
        rv.set_empty_string();
    }
}

/// 处理CSS原生调用；scope/args指定Realm和合法receiver，rv交付实际状态；非法receiver或WebIDL转换失败抛错，live与脱离DOM对象复用各自状态。
pub(crate) fn style_get_property_priority_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_css_style_declaration_receiver(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if crate::native_bridge::element::is_live_style_declaration_object(scope, args.this()) {
        crate::native_bridge::element::style_get_property_priority_callback(scope, args, rv);
        return;
    }
    let Some(parsed) = webidl::parse_args::<CssStyleDeclarationPropertyArgs>(scope, &args) else {
        rv.set(v8::String::empty(scope).into());
        return;
    };
    let name = canonical_style_property_name(&parsed.property);
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    let priority = if style_property_priority_for_query(scope, style, &name) {
        "important"
    } else {
        ""
    };
    if let Some(priority) = v8_string(scope, priority) {
        rv.set(priority.into());
    } else {
        rv.set(v8::String::empty(scope).into());
    }
}

fn style_property_priority_for_query<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> bool {
    let stylo_priority = stylo_style_property_priority_for_query(scope, style, name);
    style_property_priority_for_query_with_stylo_priority(scope, style, name, stylo_priority)
}

fn style_property_priority_for_query_with_stylo_priority<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
    stylo_priority: Option<bool>,
) -> bool {
    if let Some(priority) = stylo_priority {
        return priority;
    }
    if name == "animation" {
        return shorthand_property_priority(
            scope,
            style,
            &[
                "animation-duration",
                "animation-timing-function",
                "animation-delay",
                "animation-iteration-count",
                "animation-direction",
                "animation-fill-mode",
                "animation-play-state",
                "animation-name",
            ],
            &[
                "animation-timeline",
                "animation-range-start",
                "animation-range-end",
            ],
        )
        .unwrap_or(false);
    }
    if name == "animation-range" {
        return shorthand_property_priority(
            scope,
            style,
            &["animation-range-start", "animation-range-end"],
            &[],
        )
        .unwrap_or(false);
    }
    if all_shorthand_applies_to(name)
        && let Some(priority) = declared_style_property_priority_after_all(scope, style, name)
    {
        return priority;
    }
    if let Some(longhands) = box_shorthand_longhands(name) {
        let mut priority = None;
        for longhand in longhands {
            if style_longhand_property_value_for_shorthand(scope, style, longhand).is_empty() {
                return false;
            }
            let longhand_priority =
                style_longhand_property_priority_for_shorthand(scope, style, longhand);
            if priority.is_some_and(|current| current != longhand_priority) {
                return false;
            }
            priority = Some(longhand_priority);
        }
        return priority.unwrap_or(false);
    }
    style_property_priority(scope, style, name)
}

fn shorthand_property_priority<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    longhands: &[&str],
    reset_only_longhands: &[&str],
) -> Option<bool> {
    let mut priority = None;
    for name in longhands.iter().chain(reset_only_longhands.iter()) {
        if style_longhand_property_value_for_shorthand(scope, style, name).is_empty() {
            return None;
        }
        let entry_priority = style_longhand_property_priority_for_shorthand(scope, style, name);
        if priority.is_some_and(|current| current != entry_priority) {
            return None;
        }
        priority = Some(entry_priority);
    }
    priority
}

/// 处理CSS原生调用；scope/args指定Realm和合法receiver，rv交付实际状态；非法receiver或WebIDL转换失败抛错，live与脱离DOM对象复用各自状态。
pub(crate) fn style_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_css_style_declaration_receiver(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if crate::native_bridge::element::is_live_style_declaration_object(scope, args.this()) {
        crate::native_bridge::element::style_item_callback(scope, args, rv);
        return;
    }
    let Some(parsed) = webidl::parse_args::<CssStyleDeclarationItemArgs>(scope, &args) else {
        return;
    };
    let Some(style) = lightweight_style_receiver(scope, args.this()) else {
        return;
    };
    let Some(name) = style_property_names(scope, style)
        .get(parsed.index as usize)
        .cloned()
    else {
        rv.set(v8::String::empty(scope).into());
        return;
    };
    if let Some(name) = v8_string(scope, &name) {
        rv.set(name.into());
    } else {
        rv.set(v8::String::empty(scope).into());
    }
}

