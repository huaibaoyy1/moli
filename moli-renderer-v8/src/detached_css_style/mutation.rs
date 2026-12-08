fn set_style_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
    value: &str,
    priority: bool,
) {
    let name = canonical_style_property_name(name);
    if name.is_empty() {
        return;
    }
    if style_interface(scope, style) == "CSSFontFaceDescriptors" {
        set_font_face_descriptor_style_entry(scope, style, &name, value, priority);
        return;
    }
    if style_interface(scope, style) == "CSSPageDescriptors" {
        set_page_descriptor_style_entry(scope, style, &name, value, priority);
        return;
    }
    if keyframe_style_property_write_is_ignored(scope, style, &name) {
        if value.is_empty() {
            let mut names = style_names(scope, style);
            clear_style_property_names(
                scope,
                style,
                &mut names,
                &name,
                std::slice::from_ref(&name),
            );
            remove_stylo_style_entry(scope, style, &name);
            set_style_names(scope, style, &names);
        }
        return;
    }
    if lightweight_style_property_uses_standard_declarations(scope, style, &name)
        && value.is_empty()
        && let Some(affected_names) =
            stylo_style_property_affected_names_for_removal(scope, style, &name)
    {
        let mut names = style_names(scope, style);
        clear_style_property_names(scope, style, &mut names, &name, &affected_names);
        remove_stylo_style_entry(scope, style, &name);
        set_style_names(scope, style, &names);
        return;
    }
    if lightweight_style_interface_uses_standard_declarations(scope, style)
        && value.is_empty()
        && let Some(longhands) = box_shorthand_longhands(&name)
    {
        let mut names = style_names(scope, style);
        let affected_names = longhands
            .iter()
            .map(|longhand| (*longhand).to_owned())
            .collect::<Vec<_>>();
        clear_style_property_names(scope, style, &mut names, &name, &affected_names);
        remove_stylo_style_entry(scope, style, &name);
        set_style_names(scope, style, &names);
        return;
    }
    let write_uses_pdb =
        lightweight_style_property_write_uses_pdb(scope, style, &name, value) && !value.is_empty();
    if write_uses_pdb {
        if set_stylo_style_entry(scope, style, &name, value, priority) {
            return;
        }
        if lightweight_style_property_uses_standard_declarations(scope, style, &name) {
            return;
        }
    }
    if lightweight_style_interface_uses_standard_declarations(scope, style)
        && !value.is_empty()
        && mask_compat_property_name(&name)
        && !stylo_mask_property_name(&name)
        && !mask_compat_value_is_supported(&name, value)
    {
        return;
    }
    if lightweight_style_interface_uses_standard_declarations(scope, style)
        && !value.is_empty()
        && webkit_transform_origin_compat_property_name(&name)
        && !webkit_transform_origin_compat_value_is_supported(&name, value)
    {
        return;
    }
    if lightweight_style_interface_uses_standard_declarations(scope, style)
        && !value.is_empty()
        && cssom_style_entry_requires_structured_parser(&name)
    {
        if let Some(parsed) =
            crate::native_bridge::element::parse_cssom_style_property_entries_with_base(
                &name, value, priority, None,
            )
        {
            let mut names = style_names(scope, style);
            clear_style_property_names(scope, style, &mut names, &name, &parsed.affected_names);
            for entry in parsed.entries {
                set_style_property_value(scope, style, &entry.name, &entry.value);
                set_style_property_priority(scope, style, &entry.name, entry.priority);
                names.push(entry.name);
            }
            set_style_names(scope, style, &names);
        }
        return;
    }
    let value = normalize_style_entry_value(scope, style, &name, value);
    let Some(value) = value.as_deref() else {
        return;
    };
    let mut names = style_names(scope, style);
    if value.is_empty() {
        set_style_property_value(scope, style, &name, "");
        set_style_property_priority(scope, style, &name, false);
        names.retain(|existing| existing != &name);
        set_style_names(scope, style, &names);
        return;
    }
    set_style_property_value(scope, style, &name, value);
    set_style_property_priority(scope, style, &name, priority);
    names.retain(|existing| existing != &name);
    names.push(name);
    set_style_names(scope, style, &names);
}

fn set_font_face_descriptor_style_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
    value: &str,
    priority: bool,
) {
    if value.is_empty() {
        let mut names = style_names(scope, style);
        clear_style_property_names(scope, style, &mut names, name, &[name.to_owned()]);
        set_style_names(scope, style, &names);
        return;
    }
    let Some(entry) = moli_css_parse::parse_font_face_descriptor_entry_with_stylo(name, value)
    else {
        return;
    };
    let affected_names = [entry.name.clone()];
    let mut names = style_names(scope, style);
    clear_style_property_names(scope, style, &mut names, name, &affected_names);
    set_style_property_value(scope, style, &entry.name, &entry.value);
    set_style_property_priority(scope, style, &entry.name, priority);
    names.push(entry.name);
    set_style_names(scope, style, &names);
}

fn lightweight_style_interface_uses_standard_declarations<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> bool {
    matches!(
        style_interface(scope, style).as_str(),
        "CSSStyleProperties" | "CSSKeyframeProperties"
    )
}

fn lightweight_style_property_uses_standard_declarations<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> bool {
    lightweight_style_interface_uses_standard_declarations(scope, style)
        || style_interface(scope, style) == "CSSStyleDeclaration"
            && text_decoration_property_uses_standard_declarations(name)
}

fn text_decoration_property_uses_standard_declarations(name: &str) -> bool {
    name == "text-decoration" || name.starts_with("text-decoration-")
}

fn lightweight_style_property_write_uses_pdb<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
    value: &str,
) -> bool {
    style_uses_stylo_declaration_block(scope, style)
        && lightweight_style_property_uses_standard_declarations(scope, style, name)
        && keyframe_style_property_uses_pdb(scope, style, name)
        && detached_style_property_write_uses_pdb(name, value)
}

fn keyframe_style_property_uses_pdb<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> bool {
    style_interface(scope, style) != "CSSKeyframeProperties"
        || keyframe_style_property_name_uses_pdb(name)
}

fn keyframe_style_property_name_uses_pdb(name: &str) -> bool {
    !keyframe_style_property_name_is_ignored(name)
}

fn keyframe_style_property_write_is_ignored<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> bool {
    style_interface(scope, style) == "CSSKeyframeProperties"
        && keyframe_style_property_name_is_ignored(name)
}

fn keyframe_style_property_name_is_ignored(name: &str) -> bool {
    name == "animation" || (name.starts_with("animation-") && name != "animation-timing-function")
}

fn detached_style_property_write_uses_pdb(name: &str, value: &str) -> bool {
    let name = canonical_style_property_name(name);
    name != "all"
        && crate::native_bridge::element::cssom_style_property_write_can_use_pdb_storage(
            &name, value,
        )
}

fn detached_style_property_query_uses_pdb<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> bool {
    style_uses_stylo_declaration_block(scope, style)
        && lightweight_style_property_uses_standard_declarations(scope, style, name)
        && keyframe_style_property_uses_pdb(scope, style, name)
        && name != "all"
        // A CSS-wide value is valid for every native Stylo property. Asking
        // the shared write gate keeps detached/rule query ownership aligned
        // with the PDB instead of maintaining a second WebKit allowlist here.
        && detached_style_property_write_uses_pdb(name, "initial")
}

fn cssom_style_entry_requires_structured_parser(name: &str) -> bool {
    crate::native_bridge::element::cssom_style_entry_requires_structured_parser(name)
}

fn clear_style_property_names<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    names: &mut Vec<String>,
    property: &str,
    affected_names: &[String],
) {
    let existing = std::mem::take(names);
    for name in existing {
        if name == property || affected_names.iter().any(|affected| affected == &name) {
            set_style_property_value(scope, style, &name, "");
            set_style_property_priority(scope, style, &name, false);
        } else {
            names.push(name);
        }
    }
}

fn normalize_style_entry_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
    value: &str,
) -> Option<String> {
    if style_interface(scope, style) != "CSSPageDescriptors" || value.is_empty() {
        if keyframe_style_property_write_is_ignored(scope, style, name) {
            return None;
        }
        // Empty text removes the declaration; it is not a keyword to parse.
        if name == "all" && !value.is_empty() {
            return css_wide_keyword(value);
        }
        if !name.starts_with("--") && moli_css_parse::css_value_may_contain_env_function(value) {
            return moli_css_parse::normalize_cssom_component_value_serialization(value);
        }
        return Some(value.to_owned());
    }
    None
}

fn set_page_descriptor_style_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
    value: &str,
    priority: bool,
) {
    if value.is_empty() {
        let affected_names = if name == "margin" {
            ["margin-top", "margin-right", "margin-bottom", "margin-left"]
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        } else {
            vec![name.to_owned()]
        };
        let mut names = style_names(scope, style);
        clear_style_property_names(scope, style, &mut names, name, &affected_names);
        set_style_names(scope, style, &names);
        return;
    }
    let Some(entries) = moli_css_parse::parse_page_descriptor_entries_with_stylo(name, value)
    else {
        return;
    };
    set_page_descriptor_entries(scope, style, entries, priority);
}

fn set_page_descriptor_entries<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    entries: Vec<moli_css_parse::CssPageDescriptorEntryView>,
    priority: bool,
) {
    let affected_names = entries
        .iter()
        .map(|entry| entry.name.clone())
        .collect::<Vec<_>>();
    let mut names = style_names(scope, style);
    for name in &affected_names {
        set_style_property_value(scope, style, name, "");
        set_style_property_priority(scope, style, name, false);
    }
    names.retain(|name| !affected_names.contains(name));
    for entry in entries {
        set_style_property_value(scope, style, &entry.name, &entry.value);
        set_style_property_priority(scope, style, &entry.name, priority);
        names.push(entry.name);
    }
    set_style_names(scope, style, &names);
}

fn style_entries<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> Vec<StyleEntry> {
    style_property_names(scope, style)
        .into_iter()
        .filter_map(|name| {
            let value = style_property_value(scope, style, &name);
            (!value.is_empty()).then(|| StyleEntry {
                priority: style_property_priority_for_query(scope, style, &name),
                name,
                value,
            })
        })
        .collect()
}

fn style_entries_from_stylo_snapshot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    block: &moli_css_parse::CssDeclarationBlock,
    raw_entries: &[StyleEntry],
) -> Vec<StyleEntry> {
    style_names(scope, style)
        .into_iter()
        .filter_map(|name| {
            let query_uses_pdb = detached_style_property_query_uses_pdb(scope, style, &name);
            let stylo_value = query_uses_pdb
                .then(|| {
                    stylo_style_property_value_for_query_from_snapshot(
                        &name,
                        Some(block),
                        raw_entries,
                    )
                })
                .flatten();
            let value = style_property_value_with_stylo_value(scope, style, &name, stylo_value);
            (!value.is_empty()).then(|| {
                let stylo_priority = query_uses_pdb
                    .then(|| {
                        stylo_style_property_priority_for_query_from_snapshot(
                            &name,
                            Some(block),
                            raw_entries,
                        )
                    })
                    .flatten();
                StyleEntry {
                    priority: style_property_priority_for_query_with_stylo_priority(
                        scope,
                        style,
                        &name,
                        stylo_priority,
                    ),
                    name,
                    value,
                }
            })
        })
        .collect()
}

fn raw_style_entries<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> Vec<StyleEntry> {
    note_raw_style_entries_snapshot();
    style_names(scope, style)
        .into_iter()
        .filter_map(|name| {
            let value = raw_style_property_value(scope, style, &name);
            (!value.is_empty()).then(|| StyleEntry {
                priority: style_property_priority(scope, style, &name),
                name,
                value,
            })
        })
        .collect()
}

fn clear_style_entries<'s>(scope: &mut v8::PinScope<'s, '_>, style: v8::Local<'s, v8::Object>) {
    let names = style_names(scope, style);
    for name in names {
        set_style_property_value(scope, style, &name, "");
        set_style_property_priority(scope, style, &name, false);
    }
    clear_stylo_declaration_block(scope, style);
    set_style_names(scope, style, &[]);
}

fn parse_css_text(use_stylo_declaration_block: bool, css_text: &str) -> Vec<StyleEntry> {
    if use_stylo_declaration_block {
        return crate::native_bridge::element::parse_inline_css_text_with_base(css_text, None);
    }

    let mut entries = Vec::new();
    for declaration in parse_css_declaration_list(css_text) {
        let name = canonical_style_property_name(&declaration.name);
        if !name.is_empty() && !declaration.value.is_empty() {
            let value = if name == "src" {
                moli_css_parse::normalize_font_face_src(&declaration.value)
                    .unwrap_or(declaration.value)
            } else {
                declaration.value
            };
            entries.push(StyleEntry {
                name,
                value,
                priority: declaration.priority,
            });
        }
    }
    entries
}

