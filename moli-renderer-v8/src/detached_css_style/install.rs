pub(crate) fn build_lightweight_css_style_declaration<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    build_lightweight_css_style_declaration_with_interface(scope, "CSSStyleProperties")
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
    build_lightweight_css_style_declaration_with_interface(scope, "CSSFontFaceDescriptors")
}

pub(crate) fn build_lightweight_css_page_descriptors<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    build_lightweight_css_style_declaration_with_interface(scope, "CSSPageDescriptors")
}

/// 建立脱离元素的样式对象；`kind` 只决定内部按哪类规则解析声明。
/// Chrome 里各类规则的 `style` 都是普通 `CSSStyleDeclaration`，因此页面看到的原型与 `kind` 无关。
fn build_lightweight_css_style_declaration_with_interface<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    kind: &'static str,
) -> v8::Local<'s, v8::Object> {
    let names = v8::Array::new(scope, 0);
    let template = v8::ObjectTemplate::new(scope);
    install_style_named_properties(template);
    let object = template.new_instance(scope).expect("CSSStyleDeclaration instance should initialize");
    LightweightCssStylePropertiesDeclaration { interface: kind, names }.bind_into(scope, object).expect("CSSStyleDeclaration declaration should bind");
    object
}

/// 给 `CSSStyleDeclaration` 实例模板装上命名属性拦截；其他接口不处理。
pub(crate) fn install_css_style_declaration_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    if interface_name == "CSSStyleDeclaration" { install_style_named_properties(template.instance_template(scope)); }
}

/// 记下样式对象所属的规则，供 `parentRule` 返回；`rule` 与 `style` 须属于同一 Realm。
pub(crate) fn set_lightweight_css_style_parent_rule(scope: &mut v8::PinScope<'_, '_>, style: v8::Local<'_, v8::Object>, rule: v8::Local<'_, v8::Object>) {
    set_style_private_value(scope, style, STYLE_PARENT_RULE_SLOT, rule.into());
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

