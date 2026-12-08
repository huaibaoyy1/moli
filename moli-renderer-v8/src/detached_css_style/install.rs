pub(crate) fn build_lightweight_css_style_declaration<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    build_lightweight_css_style_declaration_with_interface(scope, "CSSStyleProperties", true)
}

pub(crate) fn build_lightweight_css_rule_style_declaration<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    let style = build_lightweight_css_style_declaration(scope);
    set_style_uses_stylo_declaration_block(scope, style);
    style
}

pub(crate) fn build_lightweight_css_keyframe_style_declaration<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    let style = build_lightweight_css_style_declaration(scope);
    set_style_interface(scope, style, "CSSKeyframeProperties");
    set_style_uses_stylo_declaration_block(scope, style);
    style
}

pub(crate) fn build_lightweight_css_font_face_descriptors<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    build_lightweight_css_style_declaration_with_interface(scope, "CSSFontFaceDescriptors", true)
}

pub(crate) fn build_lightweight_css_page_descriptors<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    build_lightweight_css_style_declaration_with_interface(scope, "CSSPageDescriptors", false)
}

fn build_lightweight_css_style_declaration_with_interface<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    interface_name: &str,
    _install_standard_properties: bool,
) -> v8::Local<'s, v8::Object> {
    let names = v8::Array::new(scope, 0);
    match interface_name {
        "CSSFontFaceDescriptors" => LightweightCssFontFaceDescriptorsDeclaration {
            interface: "CSSFontFaceDescriptors",
            names,
        }
        .bind(scope)
        .expect("CSSFontFaceDescriptors declaration should bind"),
        "CSSPageDescriptors" => LightweightCssPageDescriptorsDeclaration {
            interface: "CSSPageDescriptors",
            names,
        }
        .bind(scope)
        .expect("CSSPageDescriptors declaration should bind"),
        _ => {
            let template = v8::ObjectTemplate::new(scope);
            install_style_named_properties(template);
            let object = template.new_instance(scope).expect("CSSStyleDeclaration instance should initialize");
            LightweightCssStylePropertiesDeclaration { interface: "CSSStyleProperties", names }.bind_into(scope, object).expect("CSSStyleDeclaration declaration should bind");
            object
        }
    }
}

pub(crate) fn install_css_style_declaration_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    match interface_name {
        "CSSStyleDeclaration" => {
            let instance = template.instance_template(scope);
            install_style_named_properties(instance);
        }
        "CSSStyleProperties" => {
            install_lightweight_css_style_prototype_template(scope, prototype, true);
        }
        "CSSFontFaceDescriptors" => {
            install_lightweight_css_style_prototype_template(scope, prototype, true);
            install_descriptor_prototype_template_properties(
                scope,
                prototype,
                moli_css_parse::font_face_descriptor_property_names_with_stylo(),
            );
        }
        "CSSPageDescriptors" => {
            install_lightweight_css_style_prototype_template(scope, prototype, false);
            install_descriptor_prototype_template_properties(
                scope,
                prototype,
                moli_css_parse::page_descriptor_property_names_with_stylo(),
            );
        }
        _ => {}
    }
}

pub(crate) fn set_lightweight_css_style_change_callback(
    scope: &mut v8::PinScope<'_, '_>,
    style: v8::Local<'_, v8::Object>,
    callback: v8::Local<'_, v8::Function>,
) {
    set_style_private_value(scope, style, STYLE_CHANGE_CALLBACK_SLOT, callback.into());
}

pub(crate) fn lightweight_css_style_css_text<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> Option<String> {
    if !is_lightweight_style_object(scope, style) {
        return None;
    }
    if let Some(css_text) = stylo_declaration_block_css_text_for_getter(scope, style) {
        return Some(css_text);
    }
    Some(serialize_css_style_entries(&style_entries(scope, style)))
}

pub(crate) fn set_lightweight_css_style_css_text<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    css_text: &str,
) -> bool {
    set_lightweight_css_style_css_text_internal(scope, style, css_text, true)
}

pub(crate) fn set_lightweight_css_style_css_text_without_notify<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    css_text: &str,
) -> bool {
    set_lightweight_css_style_css_text_internal(scope, style, css_text, false)
}

fn set_lightweight_css_style_css_text_internal<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    css_text: &str,
    notify: bool,
) -> bool {
    if !is_lightweight_style_object(scope, style) {
        return false;
    }
    let Some(style) = lightweight_style_receiver(scope, style) else {
        return false;
    };
    clear_style_entries(scope, style);
    let use_stylo_declaration_block = style_uses_stylo_declaration_block(scope, style);
    if use_stylo_declaration_block
        && set_css_text_as_stylo_declaration_block(scope, style, css_text).is_some()
    {
        if notify {
            notify_style_changed(scope, style);
        }
        return true;
    }
    for entry in parse_css_text(use_stylo_declaration_block, css_text) {
        set_style_entry(scope, style, &entry.name, &entry.value, entry.priority);
    }
    if notify {
        notify_style_changed(scope, style);
    }
    true
}

pub(crate) fn lightweight_css_style_uses_only_stylo_declaration_block<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> bool {
    is_lightweight_style_object(scope, style)
        && style_uses_stylo_declaration_block(scope, style)
        && lightweight_style_interface_uses_standard_declarations(scope, style)
        && raw_style_entries(scope, style).is_empty()
        && stored_stylo_declaration_block(scope, style).is_some()
}

pub(crate) fn lightweight_css_style_has_pdb_side_entries<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> bool {
    is_lightweight_style_object(scope, style)
        && style_uses_stylo_declaration_block(scope, style)
        && lightweight_style_interface_uses_standard_declarations(scope, style)
        && raw_style_entries(scope, style).iter().any(|entry| {
            crate::native_bridge::element::cssom_style_entry_is_pdb_supplemental_side_entry(entry)
        })
}

pub(crate) fn lightweight_css_rule_declaration_write_uses_pdb(name: &str, value: &str) -> bool {
    detached_style_property_write_uses_pdb(name, value)
}

pub(crate) fn lightweight_css_keyframe_declaration_write_uses_pdb(name: &str, value: &str) -> bool {
    keyframe_style_property_name_uses_pdb(name)
        && lightweight_css_rule_declaration_write_uses_pdb(name, value)
}

fn priority_key(name: &str) -> String {
    format!("{STYLE_PRIORITY_PREFIX}{name}")
}

fn value_key(name: &str) -> String {
    format!("{STYLE_VALUE_PREFIX}{name}")
}

fn style_private_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    get_private_value(scope, style, slot)
}

fn set_style_private_value(
    scope: &mut v8::PinScope<'_, '_>,
    style: v8::Local<'_, v8::Object>,
    slot: &str,
    value: v8::Local<'_, v8::Value>,
) {
    set_private_value(scope, style, slot, value);
}

fn install_lightweight_css_style_prototype_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    install_standard_properties: bool,
) {
    LightweightCssStylePrototypeDeclaration::initialize_prototype_template(scope, prototype);
    if install_standard_properties {
        install_lightweight_style_property_template_accessors(scope, prototype);
    }
}

fn install_lightweight_style_template_accessor<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    name: &str,
    data: Option<v8::Local<'s, v8::Value>>,
    getter: impl v8::MapFnTo<v8::FunctionCallback>,
    setter: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let getter = build_lightweight_style_accessor_template(scope, getter, data, 0);
    set_lightweight_style_accessor_template_name(scope, getter, &format!("get {name}"));
    let setter = build_lightweight_style_accessor_template(scope, setter, data, 1);
    set_lightweight_style_accessor_template_name(scope, setter, &format!("set {name}"));
    define_lightweight_style_template_accessor(scope, prototype, name, getter, Some(setter));
}

fn define_lightweight_style_template_accessor<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    name: &str,
    getter: v8::Local<'s, v8::FunctionTemplate>,
    setter: Option<v8::Local<'s, v8::FunctionTemplate>>,
) {
    let Some(key) = v8_string(scope, name) else {
        return;
    };
    prototype.set_accessor_property(
        key.into(),
        Some(getter),
        setter,
        v8::PropertyAttribute::NONE,
    );
}

fn build_lightweight_style_accessor_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
    data: Option<v8::Local<'s, v8::Value>>,
    length: i32,
) -> v8::Local<'s, v8::FunctionTemplate> {
    let builder = v8::FunctionTemplate::builder(callback).length(length);
    match data {
        Some(data) => builder.data(data).build(scope),
        None => builder.build(scope),
    }
}

fn set_lightweight_style_accessor_template_name(
    scope: &mut v8::PinScope<'_, '_, ()>,
    function: v8::Local<'_, v8::FunctionTemplate>,
    name: &str,
) {
    if let Some(name) = v8_string(scope, name) {
        function.set_class_name(name);
    }
}

fn install_lightweight_style_property_template_accessors<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    target: v8::Local<'s, v8::ObjectTemplate>,
) {
    for_each_css_style_declaration_exposed_property_name(&mut |name| {
        install_lightweight_style_named_property_template_accessor(scope, target, name);
    });
}

fn install_lightweight_style_named_property_template_accessor<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    target: v8::Local<'s, v8::ObjectTemplate>,
    name: &str,
) {
    if let Some(name_value) = v8_string(scope, name) {
        let data = name_value.into();
        install_lightweight_style_template_accessor(
            scope,
            target,
            name,
            Some(data),
            style_named_property_getter_callback,
            style_named_property_setter_callback,
        );
    }
}

/// 在原声明保留兼容别名的真实读写回调并直接设为非枚举；scope/target/name为模板作用域、原型和静态别名，无返回值，字符串分配失败时跳过，仅用于CSSStyleDeclaration扩展。
fn install_css_style_compat_alias_template_accessor<'s>(scope: &mut v8::PinScope<'s, '_, ()>, target: v8::Local<'s, v8::ObjectTemplate>, name: &str) {
    let Some(key) = v8_string(scope, name) else { return; };
    let getter = build_lightweight_style_accessor_template(scope, style_named_property_getter_callback, Some(key.into()), 0);
    let setter = build_lightweight_style_accessor_template(scope, style_named_property_setter_callback, Some(key.into()), 1);
    set_lightweight_style_accessor_template_name(scope, getter, &format!("get {name}"));
    set_lightweight_style_accessor_template_name(scope, setter, &format!("set {name}"));
    target.set_accessor_property(key.into(), Some(getter), Some(setter), v8::PropertyAttribute::DONT_ENUM);
}

fn install_descriptor_prototype_template_properties<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    properties: &[&str],
) {
    for name in properties {
        install_lightweight_style_named_property_template_accessor(scope, prototype, name);
        if let Some(camel_name) = camel_case_style_property_name(name)
            && camel_name != *name
        {
            install_lightweight_style_named_property_template_accessor(
                scope,
                prototype,
                &camel_name,
            );
        }
    }
}

fn set_style_interface(
    scope: &mut v8::PinScope<'_, '_>,
    style: v8::Local<'_, v8::Object>,
    interface_name: &str,
) {
    let Some(interface_name) = v8_string(scope, interface_name) else {
        return;
    };
    set_style_private_value(scope, style, STYLE_INTERFACE_SLOT, interface_name.into());
}

fn set_style_uses_stylo_declaration_block<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) {
    let value = v8::Boolean::new(scope, true);
    set_style_private_value(
        scope,
        style,
        STYLE_STYLO_DECLARATION_BLOCK_SLOT,
        value.into(),
    );
    ensure_stylo_declaration_block(scope, style);
}

fn style_uses_stylo_declaration_block<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> bool {
    style_private_value(scope, style, STYLE_STYLO_DECLARATION_BLOCK_SLOT)
        .is_some_and(|value| value.boolean_value(scope))
}

fn stylo_declaration_block_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> Option<u64> {
    style_private_value(scope, style, STYLE_STYLO_DECLARATION_BLOCK_ID_SLOT)
        .and_then(|value| v8::Local::<v8::BigInt>::try_from(value).ok())
        .and_then(|value| {
            let (id, lossless) = value.u64_value();
            (lossless && id != 0).then_some(id)
        })
}

fn set_stylo_declaration_block_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    id: u64,
) {
    let value = v8::BigInt::new_from_u64(scope, id);
    set_style_private_value(
        scope,
        style,
        STYLE_STYLO_DECLARATION_BLOCK_ID_SLOT,
        value.into(),
    );
}

fn ensure_stylo_declaration_block<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) {
    if stylo_declaration_block_id(scope, style).is_some() {
        return;
    }
    let id = next_stylo_declaration_block_id();
    STYLO_DECLARATION_BLOCKS.with(|blocks| {
        blocks
            .borrow_mut()
            .insert(id, moli_css_parse::CssDeclarationBlock::default());
    });
    set_stylo_declaration_block_id(scope, style, id);
    crate::v8_finalizer::track_context_owned_v8_finalizer(scope, style, move || {
        remove_stylo_declaration_block(id)
    });
}

