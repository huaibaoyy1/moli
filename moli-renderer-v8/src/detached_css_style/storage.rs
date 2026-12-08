fn stored_stylo_declaration_block<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> Option<moli_css_parse::CssDeclarationBlock> {
    if !style_uses_stylo_declaration_block(scope, style)
        || !lightweight_style_interface_uses_standard_declarations(scope, style)
    {
        return None;
    }
    crate::style_engine::ensure_stylo_browser_compat_prefs();
    let id = stylo_declaration_block_id(scope, style)?;
    STYLO_DECLARATION_BLOCKS.with(|blocks| blocks.borrow().get(&id).cloned())
}

fn mutable_stylo_declaration_block<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> Option<moli_css_parse::CssDeclarationBlock> {
    if !style_uses_stylo_declaration_block(scope, style)
        || !lightweight_style_interface_uses_standard_declarations(scope, style)
    {
        return None;
    }
    ensure_stylo_declaration_block(scope, style);
    stored_stylo_declaration_block(scope, style)
}

fn store_stylo_declaration_block<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    block: &moli_css_parse::CssDeclarationBlock,
) {
    ensure_stylo_declaration_block(scope, style);
    let Some(id) = stylo_declaration_block_id(scope, style) else {
        return;
    };
    STYLO_DECLARATION_BLOCKS.with(|blocks| {
        blocks.borrow_mut().insert(id, block.clone());
    });
}

fn set_css_text_as_stylo_declaration_block<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    css_text: &str,
) -> Option<()> {
    if !style_uses_stylo_declaration_block(scope, style)
        || !lightweight_style_interface_uses_standard_declarations(scope, style)
    {
        return None;
    }
    clear_stylo_declaration_block(scope, style);
    for entry in parse_css_text(false, css_text) {
        set_style_entry(scope, style, &entry.name, &entry.value, entry.priority);
    }
    Some(())
}

fn clear_stylo_declaration_block<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) {
    if let Some(id) = stylo_declaration_block_id(scope, style) {
        STYLO_DECLARATION_BLOCKS.with(|blocks| {
            blocks
                .borrow_mut()
                .insert(id, moli_css_parse::CssDeclarationBlock::default());
        });
    }
}

fn lightweight_style_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    if is_lightweight_style_object(scope, style) {
        Some(style)
    } else {
        throw_type_error(scope, "Illegal invocation");
        None
    }
}

fn is_lightweight_style_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> bool {
    style_private_value(scope, style, STYLE_NAMES_SLOT).is_some()
}

fn is_css_style_declaration_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> bool {
    is_lightweight_style_object(scope, style)
        || crate::native_bridge::element::is_live_style_declaration_object(scope, style)
}

fn style_interface<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> String {
    style_private_value(scope, style, STYLE_INTERFACE_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default()
}

fn style_names<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> Vec<String> {
    let Some(value) = style_private_value(scope, style, STYLE_NAMES_SLOT) else {
        return Vec::new();
    };
    let Ok(array) = v8::Local::<v8::Array>::try_from(value) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for index in 0..array.length() {
        let Some(value) = array.get_index(scope, index) else {
            continue;
        };
        let Some(value) = value.to_string(scope) else {
            continue;
        };
        names.push(value.to_rust_string_lossy(scope));
    }
    names
}

fn style_property_names<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> Vec<String> {
    let names = style_names(scope, style);
    if let Some(block) = stored_stylo_declaration_block(scope, style)
        && raw_style_entries(scope, style).is_empty()
    {
        return stylo_declaration_block_property_names(&block);
    }
    names
}

fn set_style_names<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    names: &[String],
) {
    let array = serialize_v8_array(scope, names).unwrap_or_else(|| v8::Array::new(scope, 0));
    set_style_private_value(scope, style, STYLE_NAMES_SLOT, array.into());
    let indexed_names = style_property_names(scope, style);
    sync_style_indexed_properties(scope, style, &indexed_names);
}

fn sync_style_indexed_properties<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    names: &[String],
) {
    let old_length = style_private_value(scope, style, STYLE_INDEXED_LENGTH_SLOT)
        .and_then(|value| value.uint32_value(scope))
        .unwrap_or(0);
    for index in 0..old_length {
        let _ = style.delete_index(scope, index);
    }
    for (index, name) in names.iter().enumerate() {
        let Some(key) = v8_string(scope, &index.to_string()) else {
            continue;
        };
        let Some(value) = v8_string(scope, name) else {
            continue;
        };
        let _ = style.define_own_property(
            scope,
            key.into(),
            value.into(),
            v8::PropertyAttribute::READ_ONLY,
        );
    }
    let length = v8::Integer::new_from_unsigned(scope, names.len() as u32);
    set_style_private_value(scope, style, STYLE_INDEXED_LENGTH_SLOT, length.into());
}

fn set_style_property_value(
    scope: &mut v8::PinScope<'_, '_>,
    style: v8::Local<'_, v8::Object>,
    name: &str,
    value: &str,
) {
    let key = value_key(name);
    if value.is_empty() {
        let undefined = v8::undefined(scope);
        set_style_private_value(scope, style, &key, undefined.into());
        return;
    }
    let Some(value) = v8_string(scope, value) else {
        return;
    };
    set_style_private_value(scope, style, &key, value.into());
}

fn style_property_priority<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> bool {
    let key = priority_key(name);
    style_private_value(scope, style, &key)
        .and_then(|value| value.boolean_value(scope).then_some(true))
        .unwrap_or(false)
}

fn set_style_property_priority(
    scope: &mut v8::PinScope<'_, '_>,
    style: v8::Local<'_, v8::Object>,
    name: &str,
    priority: bool,
) {
    let key = priority_key(name);
    if priority {
        let value = v8::Boolean::new(scope, true);
        set_style_private_value(scope, style, &key, value.into());
    } else {
        let value = v8::undefined(scope);
        set_style_private_value(scope, style, &key, value.into());
    }
}

fn notify_style_changed<'s>(scope: &mut v8::PinScope<'s, '_>, style: v8::Local<'s, v8::Object>) {
    let Some(callback) = style_private_value(scope, style, STYLE_CHANGE_CALLBACK_SLOT)
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    else {
        return;
    };
    let _ = call_script_visible_function(
        scope,
        callback,
        style.into(),
        &[style.into()],
        "lightweight CSS style change callback",
    );
}

fn style_property_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> String {
    let stylo_value = stylo_style_property_value_for_query(scope, style, name);
    style_property_value_with_stylo_value(scope, style, name, stylo_value)
}

fn style_property_value_with_stylo_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
    stylo_value: Option<String>,
) -> String {
    if let Some(value) = stylo_value {
        return value;
    }
    if name == "all" {
        return all_style_property_value(scope, style);
    }
    if name == "animation" {
        let value = raw_style_property_value(scope, style, name);
        if !value.is_empty() {
            return value;
        }
        return animation_shorthand_property_value(scope, style);
    }
    if name == "animation-range" {
        let value = raw_style_property_value(scope, style, name);
        if !value.is_empty() {
            return value;
        }
        return animation_range_shorthand_property_value(scope, style);
    }
    if name == "transition" {
        return transition_shorthand_property_value(scope, style);
    }
    if name == "overscroll-behavior" {
        return two_value_shorthand_property_value(scope, style, OVERSCROLL_BEHAVIOR_LONGHANDS);
    }
    if let Some(longhands) = box_shorthand_longhands(name) {
        let value = if all_shorthand_applies_to(name) {
            declared_style_property_value_after_all(scope, style, name)
        } else {
            raw_style_property_value(scope, style, name)
        };
        if !value.is_empty() {
            return value;
        }
        return box_shorthand_property_value(scope, style, longhands);
    }
    let value = if all_shorthand_applies_to(name) {
        declared_style_property_value_after_all(scope, style, name)
    } else {
        raw_style_property_value(scope, style, name)
    };
    if !value.is_empty() {
        return value;
    }
    border_css_wide_keyword_property_value(scope, style, name).unwrap_or_default()
}

fn stylo_style_property_value_for_query<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<String> {
    if !detached_style_property_query_uses_pdb(scope, style, name) {
        return None;
    }
    let block = stored_stylo_declaration_block(scope, style);
    let raw_entries = raw_style_entries(scope, style);
    stylo_style_property_value_for_query_from_snapshot(name, block.as_ref(), &raw_entries)
}

fn stylo_style_property_value_for_query_from_snapshot(
    name: &str,
    block: Option<&moli_css_parse::CssDeclarationBlock>,
    raw_entries: &[StyleEntry],
) -> Option<String> {
    if let Some(block) = block {
        if raw_legacy_entries_block_pdb_property_query(block, raw_entries, name) {
            return None;
        }
        if let Some(supplemental) = raw_exact_pdb_supplemental_side_entry(raw_entries, name) {
            return Some(supplemental.value);
        }
        if detached_pdb_supplemental_query_can_return_directly(name)
            && let Some(supplemental) =
                raw_pdb_supplemental_side_entry_for_property(raw_entries, name, None)
        {
            return Some(supplemental.value);
        }
        if let Some(value) =
            crate::native_bridge::element::pdb_property_value_for_cssom_query_with_side_entries(
                block,
                name,
                raw_entries,
            )
        {
            return Some(value);
        }
        return None;
    }
    let value =
        crate::native_bridge::element::style_entries_property_value_with_pdb(raw_entries, name)?;
    (!value.is_empty()).then_some(value)
}

fn stylo_style_property_priority_for_query<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<bool> {
    if !detached_style_property_query_uses_pdb(scope, style, name) {
        return None;
    }
    let block = stored_stylo_declaration_block(scope, style);
    let raw_entries = raw_style_entries(scope, style);
    stylo_style_property_priority_for_query_from_snapshot(name, block.as_ref(), &raw_entries)
}

fn stylo_style_property_priority_for_query_from_snapshot(
    name: &str,
    block: Option<&moli_css_parse::CssDeclarationBlock>,
    raw_entries: &[StyleEntry],
) -> Option<bool> {
    if let Some(block) = block {
        if raw_legacy_entries_block_pdb_property_query(block, raw_entries, name) {
            return None;
        }
        if let Some(supplemental) = raw_exact_pdb_supplemental_side_entry(raw_entries, name) {
            return Some(supplemental.priority);
        }
        if detached_pdb_supplemental_query_can_return_directly(name)
            && let Some(supplemental) =
                raw_pdb_supplemental_side_entry_for_property(raw_entries, name, None)
        {
            return Some(supplemental.priority);
        }
        if let Some(priority) =
            crate::native_bridge::element::pdb_property_priority_for_cssom_query_with_side_entries(
                block,
                name,
                raw_entries,
            )
        {
            return Some(priority);
        }
        return None;
    }
    crate::native_bridge::element::style_entries_property_priority_with_pdb(raw_entries, name)
}

fn stylo_style_property_affected_names_for_removal<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<Vec<String>> {
    if !detached_style_property_query_uses_pdb(scope, style, name) {
        return None;
    }
    crate::native_bridge::element::cssom_style_property_mutation_affected_names_with_pdb(name)
}

fn raw_legacy_entries_block_pdb_property_query(
    block: &moli_css_parse::CssDeclarationBlock,
    raw_entries: &[StyleEntry],
    name: &str,
) -> bool {
    let affected_names =
        crate::native_bridge::element::cssom_style_property_affected_names_with_pdb(name)
            .unwrap_or_default();
    let block_entries = block
        .entries()
        .into_iter()
        .map(StyleEntry::from)
        .collect::<Vec<_>>();
    raw_entries.iter().any(|entry| {
        legacy_style_entry_affects_property_query(entry, name, &affected_names)
            && !block_entries.iter().any(|block_entry| {
                block_entry.name == entry.name
                    && block_entry.value == entry.value
                    && block_entry.priority == entry.priority
            })
            && !crate::native_bridge::element::cssom_style_entry_is_pdb_supplemental_side_entry(
                entry,
            )
    })
}

fn raw_pdb_supplemental_side_entry_for_property(
    raw_entries: &[StyleEntry],
    name: &str,
    priority: Option<bool>,
) -> Option<StyleEntry> {
    let affected_names =
        crate::native_bridge::element::cssom_style_property_affected_names_with_pdb(name)
            .unwrap_or_default();
    raw_entries.iter().cloned().rev().find(|entry| {
        legacy_style_entry_affects_property_query(entry, name, &affected_names)
            && crate::native_bridge::element::cssom_style_entry_is_pdb_supplemental_side_entry(
                entry,
            )
            && priority.is_none_or(|priority| entry.priority == priority)
    })
}

fn raw_exact_pdb_supplemental_side_entry(
    raw_entries: &[StyleEntry],
    name: &str,
) -> Option<StyleEntry> {
    raw_entries.iter().cloned().rev().find(|entry| {
        entry.name == name
            && crate::native_bridge::element::cssom_style_entry_is_pdb_supplemental_side_entry(
                entry,
            )
    })
}

fn detached_pdb_supplemental_query_can_return_directly(name: &str) -> bool {
    crate::native_bridge::element::cssom_style_property_affected_names_with_pdb(name)
        .is_some_and(|affected_names| affected_names.len() == 1 && affected_names[0] == name)
}

fn legacy_style_entry_affects_property_query(
    entry: &StyleEntry,
    property: &str,
    affected_names: &[String],
) -> bool {
    if prefixed_style_entry_is_independent_of_unprefixed_property(&entry.name, property) {
        return false;
    }
    if entry.name == property || affected_names.iter().any(|name| name == &entry.name) {
        return true;
    }
    if entry.name == "all" && all_shorthand_applies_to(property) {
        return true;
    }
    if let Some(longhands) = box_shorthand_longhands(&entry.name)
        && longhands.iter().any(|longhand| {
            longhand == &property || affected_names.iter().any(|name| name == longhand)
        })
    {
        return true;
    }
    if entry.name == "overscroll-behavior"
        && OVERSCROLL_BEHAVIOR_LONGHANDS.iter().any(|longhand| {
            longhand == &property || affected_names.iter().any(|name| name == longhand)
        })
    {
        return true;
    }
    if let Some(entry_affected_names) =
        crate::native_bridge::element::cssom_style_property_affected_names_with_pdb(&entry.name)
    {
        return entry_affected_names.iter().any(|name| {
            name == property || affected_names.iter().any(|affected| affected == name)
        });
    }
    false
}

fn prefixed_style_entry_is_independent_of_unprefixed_property(
    entry_name: &str,
    property: &str,
) -> bool {
    entry_name.starts_with("-webkit-") && !property.starts_with("-webkit-")
}

fn animation_shorthand_property_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> String {
    let Some((values, shared_css_wide_keyword)) = shorthand_property_values(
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
    ) else {
        return String::new();
    };
    if let Some(keyword) = shared_css_wide_keyword {
        return keyword;
    }

    let mut longhands: [Vec<String>; 8] = Default::default();
    for (index, value) in values.into_iter().take(longhands.len()).enumerate() {
        longhands[index] =
            top_level_comma_separated_component_values(&value).unwrap_or_else(|| vec![value]);
    }
    serialize_animation_shorthand_from_longhands(longhands)
}

fn animation_range_shorthand_property_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> String {
    let Some((values, shared_css_wide_keyword)) = shorthand_property_values(
        scope,
        style,
        &["animation-range-start", "animation-range-end"],
        &[],
    ) else {
        return String::new();
    };
    if let Some(keyword) = shared_css_wide_keyword {
        return keyword;
    }
    serialize_animation_range_shorthand(&values[0], &values[1])
}

fn transition_shorthand_property_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> String {
    let Some((values, shared_css_wide_keyword)) = shorthand_property_values(
        scope,
        style,
        &[
            "transition-property",
            "transition-duration",
            "transition-timing-function",
            "transition-delay",
            "transition-behavior",
        ],
        &[],
    ) else {
        return String::new();
    };
    if let Some(keyword) = shared_css_wide_keyword {
        return keyword;
    }

    let mut longhands: [Vec<String>; 5] = Default::default();
    for (index, value) in values.into_iter().enumerate() {
        longhands[index] =
            top_level_comma_separated_component_values(&value).unwrap_or_else(|| vec![value]);
    }
    serialize_transition_shorthand_from_longhands(longhands)
}

fn shorthand_property_values<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    longhands: &[&str],
    reset_only_longhands: &[&str],
) -> Option<(Vec<String>, Option<String>)> {
    let mut values = Vec::with_capacity(longhands.len() + reset_only_longhands.len());
    let mut priority = None;
    for name in longhands.iter().chain(reset_only_longhands.iter()) {
        let value = style_longhand_property_value_for_shorthand(scope, style, name);
        if value.is_empty() {
            return None;
        }
        let entry_priority = style_longhand_property_priority_for_shorthand(scope, style, name);
        if priority.is_some_and(|current| current != entry_priority) {
            return None;
        }
        priority = Some(entry_priority);
        values.push(value);
    }

    let css_wide_keywords = values
        .iter()
        .map(|value| css_wide_keyword(value))
        .collect::<Option<Vec<_>>>();
    if values.iter().any(|value| css_wide_keyword(value).is_some()) {
        let keywords = css_wide_keywords?;
        let first = keywords.first()?.clone();
        if keywords.iter().all(|keyword| keyword == &first) {
            return Some((values, Some(first)));
        }
        return None;
    }

    Some((values, None))
}

fn style_longhand_property_value_for_shorthand<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> String {
    stylo_style_property_value_for_query(scope, style, name)
        .unwrap_or_else(|| raw_style_property_value(scope, style, name))
}

fn style_longhand_property_priority_for_shorthand<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> bool {
    stylo_style_property_priority_for_query(scope, style, name)
        .unwrap_or_else(|| style_property_priority(scope, style, name))
}

fn two_value_shorthand_property_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    longhands: [&str; 2],
) -> String {
    let mut values = Vec::with_capacity(longhands.len());
    let mut priority = None;
    for name in longhands {
        let value = raw_style_property_value(scope, style, name);
        if value.is_empty() {
            return String::new();
        }
        let entry_priority = style_property_priority(scope, style, name);
        if priority.is_some_and(|current| current != entry_priority) {
            return String::new();
        }
        priority = Some(entry_priority);
        values.push(value);
    }
    if values.iter().any(|value| css_wide_keyword(value).is_some())
        && values.first() != values.get(1)
    {
        return String::new();
    }
    if values.first() == values.get(1) {
        values.remove(0)
    } else {
        values.join(" ")
    }
}

fn box_shorthand_longhands(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "margin" => Some(&["margin-top", "margin-right", "margin-bottom", "margin-left"]),
        "margin-inline" => Some(&["margin-inline-start", "margin-inline-end"]),
        "margin-block" => Some(&["margin-block-start", "margin-block-end"]),
        "padding" => Some(&[
            "padding-top",
            "padding-right",
            "padding-bottom",
            "padding-left",
        ]),
        _ => None,
    }
}

fn box_shorthand_property_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    longhands: &[&str],
) -> String {
    let Some((values, shared_css_wide_keyword)) =
        shorthand_property_values(scope, style, longhands, &[])
    else {
        return String::new();
    };
    if let Some(keyword) = shared_css_wide_keyword {
        return keyword;
    }
    compress_box_components(&values).unwrap_or_default()
}

fn compress_box_components(values: &[String]) -> Option<String> {
    match values {
        [start, end] if start == end => Some(start.clone()),
        [start, end] => Some(format!("{start} {end}")),
        [top, right, bottom, left] if top == right && top == bottom && top == left => {
            Some(top.clone())
        }
        [top, right, bottom, left] if top == bottom && right == left => {
            Some(format!("{top} {right}"))
        }
        [top, right, bottom, left] if right == left => Some(format!("{top} {right} {bottom}")),
        [top, right, bottom, left] => Some(format!("{top} {right} {bottom} {left}")),
        _ => None,
    }
}

fn raw_style_property_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> String {
    let key = value_key(name);
    style_private_value(scope, style, &key)
        .filter(|value| !value.is_null_or_undefined())
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default()
}

fn declared_style_property_value_after_all<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> String {
    style_names(scope, style)
        .into_iter()
        .filter(|candidate| candidate == name || candidate == "all")
        .filter_map(|candidate| {
            let value = if candidate == name {
                stylo_declaration_block_property_value_for_query(scope, style, name)
                    .unwrap_or_else(|| raw_style_property_value(scope, style, &candidate))
            } else {
                raw_style_property_value(scope, style, &candidate)
            };
            (!value.is_empty()).then_some(value)
        })
        .last()
        .unwrap_or_default()
}

fn declared_style_property_priority_after_all<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<bool> {
    style_names(scope, style)
        .into_iter()
        .filter(|candidate| candidate == name || candidate == "all")
        .filter_map(|candidate| {
            let value = if candidate == name {
                stylo_declaration_block_property_value(scope, style, name)
                    .unwrap_or_else(|| raw_style_property_value(scope, style, &candidate))
            } else {
                raw_style_property_value(scope, style, &candidate)
            };
            if value.is_empty() {
                return None;
            }
            let priority = if candidate == name {
                stylo_declaration_block_property_priority_for_query(scope, style, name)
                    .unwrap_or_else(|| style_property_priority(scope, style, &candidate))
            } else {
                style_property_priority(scope, style, &candidate)
            };
            Some(priority)
        })
        .last()
}

fn stylo_declaration_block_property_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<String> {
    let value = stored_stylo_declaration_block(scope, style)?.property_value(name)?;
    (!value.is_empty()).then_some(value)
}

fn stylo_declaration_block_property_value_for_query<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<String> {
    detached_style_property_query_uses_pdb(scope, style, name)
        .then(|| stylo_declaration_block_property_value(scope, style, name))
        .flatten()
}

fn stylo_declaration_block_property_priority<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<bool> {
    Some(stored_stylo_declaration_block(scope, style)?.property_priority(name))
}

fn stylo_declaration_block_property_priority_for_query<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<bool> {
    detached_style_property_query_uses_pdb(scope, style, name)
        .then(|| stylo_declaration_block_property_priority(scope, style, name))
        .flatten()
}

fn all_style_property_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
) -> String {
    let names = style_names(scope, style);
    let Some(all_index) = names.iter().rposition(|name| name == "all") else {
        return String::new();
    };
    let all_value = raw_style_property_value(scope, style, "all");
    let all_priority = style_property_priority(scope, style, "all");
    let overridden = names.iter().skip(all_index + 1).any(|name| {
        all_shorthand_applies_to(name)
            && (style_property_priority(scope, style, name) != all_priority
                || raw_style_property_value(scope, style, name) != all_value)
    });
    if overridden { String::new() } else { all_value }
}

fn border_css_wide_keyword_property_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<String> {
    if !border_shorthand_applies_to(name) {
        return None;
    }
    css_wide_keyword(&raw_style_property_value(scope, style, "border"))
}

fn border_shorthand_applies_to(name: &str) -> bool {
    matches!(
        name,
        "border"
            | "border-top"
            | "border-right"
            | "border-bottom"
            | "border-left"
            | "border-width"
            | "border-top-width"
            | "border-right-width"
            | "border-bottom-width"
            | "border-left-width"
            | "border-style"
            | "border-top-style"
            | "border-right-style"
            | "border-bottom-style"
            | "border-left-style"
            | "border-color"
            | "border-top-color"
            | "border-right-color"
            | "border-bottom-color"
            | "border-left-color"
    )
}

fn set_stylo_style_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
    value: &str,
    priority: bool,
) -> bool {
    if moli_css_parse::escape_top_level_semicolons(value) != value
        || moli_css_parse::split_important_priority(value).1
    {
        return false;
    }
    let Some(mut block) = mutable_stylo_declaration_block(scope, style) else {
        return false;
    };
    let Some(affected_names) =
        crate::native_bridge::element::cssom_style_property_mutation_affected_names_with_pdb(name)
    else {
        return false;
    };
    let Some(parsed) = crate::native_bridge::element::parse_cssom_style_property_entries_for_write(
        name, value, priority, None,
    ) else {
        return false;
    };
    let supplemental_entries = parsed
        .entries
        .iter()
        .filter(|entry| {
            crate::native_bridge::element::cssom_style_entry_is_pdb_supplemental_side_entry(entry)
        })
        .cloned()
        .collect::<Vec<_>>();

    let mut names = style_names(scope, style);
    clear_style_property_names(scope, style, &mut names, name, &affected_names);
    if parsed.entries.iter().all(|entry| {
        crate::native_bridge::element::cssom_style_entry_is_pdb_supplemental_side_entry(entry)
    }) {
        for affected in &affected_names {
            let _ = block.remove_property(affected);
        }
        for entry in parsed.entries {
            set_style_property_value(scope, style, &entry.name, &entry.value);
            set_style_property_priority(scope, style, &entry.name, entry.priority);
            names.push(entry.name);
        }
    } else {
        let uses_preferred_supplemental_entries =
            crate::native_bridge::element::cssom_style_property_uses_preferred_pdb_supplemental_entries(
                name, value, priority,
            );
        let projection_entries: Vec<StyleEntry> =
            match crate::native_bridge::element::set_pdb_block_property_collecting_entries(
                &mut block,
                name,
                value,
                priority,
                &parsed,
                uses_preferred_supplemental_entries,
            ) {
                Some(entries) => entries,
                None => return false,
            };
        for affected in
            crate::native_bridge::element::cssom_style_property_mutation_cleanup_names_with_pdb(
                name,
            )
        {
            let _ = block.remove_property(&affected);
        }
        let entries = if uses_preferred_supplemental_entries {
            parsed.entries.clone()
        } else if (projection_entries.is_empty()
            || projection_entries
                .iter()
                .any(|entry| entry.value.is_empty()))
            && (moli_css_parse::css_value_may_contain_var_function(value)
                || moli_css_parse::css_value_may_contain_env_function(value))
        {
            parsed
                .entries
                .iter()
                .filter(|entry| {
                    !crate::native_bridge::element::cssom_style_entry_is_pdb_supplemental_side_entry(
                        entry,
                    )
                })
                .cloned()
                .collect::<Vec<_>>()
        } else {
            projection_entries
        };
        for entry in entries {
            let is_supplemental =
                crate::native_bridge::element::cssom_style_entry_is_pdb_supplemental_side_entry(
                    &entry,
                );
            if is_supplemental {
                set_style_property_value(scope, style, &entry.name, &entry.value);
                set_style_property_priority(scope, style, &entry.name, entry.priority);
            }
            if is_supplemental && !uses_preferred_supplemental_entries {
                continue;
            }
            names.push(canonical_style_property_name(&entry.name));
        }
        if !uses_preferred_supplemental_entries {
            for entry in supplemental_entries {
                set_style_property_value(scope, style, &entry.name, &entry.value);
                set_style_property_priority(scope, style, &entry.name, entry.priority);
                names.push(entry.name);
            }
        }
    }
    store_stylo_declaration_block(scope, style, &block);
    set_style_names(scope, style, &names);
    true
}

fn remove_stylo_style_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    name: &str,
) {
    let Some(mut block) = mutable_stylo_declaration_block(scope, style) else {
        return;
    };
    let _ = block.remove_property(name);
    store_stylo_declaration_block(scope, style, &block);
}

