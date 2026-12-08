fn resolve_computed_inset(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    value: &str,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    if let Some(length) = resolve_computed_font_relative_length(runtime, handle, value) {
        return Some(length);
    }
    if let Some(length) =
        resolve_computed_inset_length_percentage(runtime, handle, property, value, resolution)
    {
        return Some(length);
    }
    resolve_computed_auto_inset(runtime, handle, property, value, resolution)
}

fn resolve_computed_auto_min_size(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> String {
    if display_none_ancestor(runtime, handle, resolution) {
        return "0px".to_owned();
    }
    let aspect_ratio = resolution.raw_property(runtime, handle, "aspect-ratio");
    if !aspect_ratio.is_empty() && aspect_ratio != "auto" {
        return "auto".to_owned();
    }
    if let Some(parent) = flat_tree_element_parent(runtime, handle) {
        let parent_display = resolution.computed_property(runtime, parent, "display");
        if matches!(
            parent_display.as_str(),
            "flex" | "inline-flex" | "grid" | "inline-grid"
        ) {
            return "auto".to_owned();
        }
    }
    "0px".to_owned()
}

fn display_none_ancestor(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> bool {
    let mut current = Some(handle);
    while let Some(candidate) = current {
        if resolution.computed_property(runtime, candidate, "display") == "none" {
            return true;
        }
        current = flat_tree_element_parent(runtime, candidate);
    }
    false
}

fn resolve_computed_font_relative_length(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    let (raw_number, font_size) = if let Some(number) = value.strip_suffix("rem") {
        (
            number,
            runtime
                .dom_host()
                .document_element_handle()
                .and_then(|document_element| computed_font_size_px(runtime, document_element))
                .unwrap_or(16.0),
        )
    } else if let Some(number) = value.strip_suffix("em") {
        (
            number,
            computed_font_size_px(runtime, handle).unwrap_or(16.0),
        )
    } else {
        return None;
    };
    let multiplier = moli_css_parse::parse_number(raw_number)?;
    Some(format_css_px(multiplier * font_size))
}

fn resolve_computed_inset_length_percentage(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    value: &str,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    let value = value.trim();
    if !value.contains('%') && !value.to_ascii_lowercase().starts_with("calc(") {
        return None;
    }
    let position = computed_position_with_resolution(runtime, handle, resolution);
    let basis = match position.as_str() {
        "relative" | "sticky" | "absolute" | "fixed" => {
            computed_inset_containing_block_size(runtime, handle, &position, property)?
        }
        _ => return None,
    };
    let resolved = moli_css_parse::resolve_length_percentage(
        value,
        basis,
        moli_css_parse::UnitlessLength::ZeroOnly,
    )?;
    Some(format_css_px(resolved))
}

fn computed_position(runtime: &JsContextHost, handle: DomHandle) -> String {
    let read = ComputedStyleRead::new(runtime, handle);
    computed_position_with_resolution(runtime, handle, read.resolution_context())
}

fn computed_position_with_resolution(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> String {
    let position = resolution.computed_property(runtime, handle, "position");
    if position.is_empty() {
        "static".to_owned()
    } else {
        position
    }
}

pub(super) fn logical_inset_style_entry(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
) -> Option<StyleEntry> {
    let logical = physical_inset_logical_source(runtime, handle, property)?;
    inline_style_entry_for_inline_style(runtime, handle, logical)
}

pub(super) fn inset_shorthand_style_entry(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
) -> Option<StyleEntry> {
    let shorthand_index = match property {
        "top" => 0,
        "right" => 1,
        "bottom" => 2,
        "left" => 3,
        _ => return None,
    };
    let mut entry = inline_style_entry_for_inline_style(runtime, handle, "inset")?;
    entry.name = property.to_owned();
    entry.value = box_shorthand_component(&entry.value, shorthand_index)?;
    Some(entry)
}

fn physical_inset_logical_source(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
) -> Option<&'static str> {
    if !matches!(property, "left" | "right") {
        return None;
    }
    let writing_mode = raw_stylo_computed_style_value(runtime, handle, "writing-mode");
    if !writing_mode.is_empty() && writing_mode != "horizontal-tb" {
        return None;
    }
    let direction = computed_direction(runtime, handle);
    match (property, direction.as_str()) {
        ("left", "rtl") | ("right", "ltr") => Some("inset-inline-end"),
        ("left", _) | ("right", _) => Some("inset-inline-start"),
        _ => None,
    }
}

fn computed_direction(runtime: &JsContextHost, handle: DomHandle) -> String {
    let read = ComputedStyleRead::new(runtime, handle);
    computed_direction_with_resolution(runtime, handle, read.resolution_context())
}

pub(super) fn computed_direction_with_resolution(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> String {
    if let Some(entry) = inline_style_entry_for_inline_style(runtime, handle, "direction") {
        let value = entry.value.to_ascii_lowercase();
        if matches!(value.as_str(), "ltr" | "rtl") {
            return value;
        }
    }
    let direction = resolution.raw_property(runtime, handle, "direction");
    if direction.eq_ignore_ascii_case("rtl") {
        return "rtl".to_owned();
    }
    html_directionality(runtime.dom_host(), handle)
        .as_str()
        .to_owned()
}

pub(super) fn raw_stylo_computed_style_value(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
) -> String {
    ComputedStyleRead::new(runtime, handle)
        .raw_primary_property(property)
        .unwrap_or_default()
}

pub(super) fn raw_stylo_computed_style_value_with_inputs(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    inputs: &FullStyleWorldSnapshot,
    context: StyleComputationContext,
) -> String {
    let read_document = context.resolved_read_document(runtime, handle);
    runtime
        .computed_style_snapshot_from_stylo_after_style_update(
            handle,
            inputs,
            read_document,
            context.viewport,
        )
        .and_then(|style| style.property_value(property))
        .unwrap_or_default()
}

pub(super) fn raw_stylo_computed_style_value_with_context(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    context: StyleComputationContext,
) -> Option<String> {
    ComputedStyleRead::new_with_context(runtime, handle, context).raw_primary_property(property)
}

fn computed_inset_containing_block_size(
    runtime: &JsContextHost,
    handle: DomHandle,
    position: &str,
    property: &str,
) -> Option<f64> {
    let containing_block = computed_inset_containing_block(runtime, handle, position)?;
    let rect = computed_style_geometry_rect(runtime, containing_block)?;
    let vertical = matches!(property, "top" | "bottom");
    let mut size = if vertical { rect.height } else { rect.width };
    if position == "absolute"
        && !vertical
        && let Some(inline_width) = inline_text_containing_block_width(runtime, containing_block)
        && inline_width > size
    {
        size = inline_width;
    }
    if matches!(position, "relative" | "sticky") {
        size -= computed_box_component_px(
            runtime,
            containing_block,
            if vertical {
                "padding-top"
            } else {
                "padding-left"
            },
            "padding",
            if vertical { 0 } else { 3 },
        );
        size -= computed_box_component_px(
            runtime,
            containing_block,
            if vertical {
                "padding-bottom"
            } else {
                "padding-right"
            },
            "padding",
            if vertical { 2 } else { 1 },
        );
    }
    Some(size)
}

fn inline_text_containing_block_width(
    runtime: &JsContextHost,
    containing_block: DomHandle,
) -> Option<f64> {
    let display = style_property_value(runtime, containing_block, StyleMode::Computed, "display");
    if display != "inline" {
        return None;
    }
    let text = runtime.dom_host().text_content(containing_block)?;
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return None;
    }
    let font_size = computed_font_size_px(runtime, containing_block).unwrap_or(16.0);
    Some((collapsed.chars().count() as f64 + 1.0) * font_size)
}

fn computed_inset_containing_block(
    runtime: &JsContextHost,
    handle: DomHandle,
    position: &str,
) -> Option<DomHandle> {
    match position {
        "absolute" => flat_ancestor_chain(runtime, handle)
            .into_iter()
            .find(|ancestor| {
                !matches!(
                    computed_position(runtime, *ancestor).as_str(),
                    "static" | ""
                )
            }),
        "fixed" => flat_ancestor_chain(runtime, handle)
            .into_iter()
            .find(|ancestor| {
                let transform =
                    style_property_value(runtime, *ancestor, StyleMode::Computed, "transform");
                !transform.is_empty() && transform != "none"
            }),
        "sticky" => flat_ancestor_chain(runtime, handle)
            .into_iter()
            .find(|ancestor| {
                let overflow =
                    style_property_value(runtime, *ancestor, StyleMode::Computed, "overflow");
                !matches!(overflow.as_str(), "" | "visible" | "clip")
            })
            .or_else(|| runtime.dom_host().node(handle).and_then(Node::parent_node)),
        _ => runtime.dom_host().node(handle).and_then(Node::parent_node),
    }
}

fn flat_ancestor_chain(runtime: &JsContextHost, handle: DomHandle) -> Vec<DomHandle> {
    let mut ancestors = Vec::new();
    let mut current = runtime.dom_host().node(handle).and_then(Node::parent_node);
    while let Some(handle) = current {
        ancestors.push(handle);
        current = runtime.dom_host().node(handle).and_then(Node::parent_node);
    }
    ancestors
}

fn computed_box_component_px(
    runtime: &JsContextHost,
    handle: DomHandle,
    longhand: &str,
    shorthand: &str,
    shorthand_index: usize,
) -> f64 {
    parse_css_px(&style_property_value(
        runtime,
        handle,
        StyleMode::Computed,
        longhand,
    ))
    .or_else(|| {
        let shorthand = style_property_value(runtime, handle, StyleMode::Computed, shorthand);
        box_shorthand_component(&shorthand, shorthand_index).and_then(|value| parse_css_px(&value))
    })
    .unwrap_or(0.0)
}

fn resolve_computed_auto_inset(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    value: &str,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    if !value.is_empty() && !value.eq_ignore_ascii_case("auto") {
        return None;
    }
    let position = computed_position_with_resolution(runtime, handle, resolution);
    if !matches!(position.as_str(), "relative" | "absolute" | "fixed") {
        return None;
    }
    if (value.is_empty() || value.eq_ignore_ascii_case("auto"))
        && position == "absolute"
        && property == "left"
        && (computed_inset_containing_block(runtime, handle, &position).is_some_and(|container| {
            style_property_value(runtime, container, StyleMode::Computed, "display") == "grid"
        }) || grid_column_is_positioned(runtime, handle))
    {
        return Some("0px".to_owned());
    }
    let opposite = opposite_inset_property(property)?;
    let opposite_value = resolution.raw_property(runtime, handle, opposite);
    if value.is_empty()
        && position != "relative"
        && (opposite_value.is_empty() || opposite_value.eq_ignore_ascii_case("auto"))
    {
        return None;
    }
    if opposite_value.is_empty() || opposite_value.eq_ignore_ascii_case("auto") {
        return Some(resolve_computed_both_auto_inset(
            runtime, handle, property, &position,
        ));
    }
    let opposite = parse_css_px(&opposite_value)
        .or_else(|| {
            resolve_computed_font_relative_length(runtime, handle, &opposite_value)
                .and_then(|value| parse_css_px(&value))
        })
        .or_else(|| {
            resolve_computed_inset_length_percentage(
                runtime,
                handle,
                opposite,
                &opposite_value,
                resolution,
            )
            .and_then(|value| parse_css_px(&value))
        })?;
    if position == "relative" {
        return Some(format_css_px(-opposite));
    }
    let containing_block_size =
        computed_inset_containing_block_size(runtime, handle, &position, property)?;
    let own_size = computed_auto_inset_own_size(runtime, handle, property).unwrap_or(0.0);
    Some(format_css_px(containing_block_size - opposite - own_size))
}

fn grid_column_is_positioned(runtime: &JsContextHost, handle: DomHandle) -> bool {
    ["grid-column-start", "grid-column-end"]
        .into_iter()
        .map(|property| raw_stylo_computed_style_value(runtime, handle, property))
        .any(|value| !value.is_empty() && value != "auto")
}

fn opposite_inset_property(property: &str) -> Option<&'static str> {
    match property {
        "top" => Some("bottom"),
        "right" => Some("left"),
        "bottom" => Some("top"),
        "left" => Some("right"),
        _ => None,
    }
}

fn resolve_computed_both_auto_inset(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    position: &str,
) -> String {
    if position == "relative" {
        return "0px".to_owned();
    }
    let Some(containing_block) = computed_inset_containing_block(runtime, handle, position) else {
        return "0px".to_owned();
    };
    let Some(rect) = computed_style_geometry_rect(runtime, containing_block) else {
        return "0px".to_owned();
    };
    let containing_block_size = if matches!(property, "top" | "bottom") {
        rect.height
    } else {
        rect.width
    };
    let static_offset = static_position_offset(runtime, containing_block, property, position);
    if inset_uses_start_static_position(runtime, containing_block, property) {
        format_css_px(static_offset)
    } else {
        format_css_px(containing_block_size - static_offset)
    }
}

fn static_position_offset(
    runtime: &JsContextHost,
    containing_block: DomHandle,
    property: &str,
    position: &str,
) -> f64 {
    if let Some(offset) = runtime_static_position_offset(runtime, containing_block, property) {
        return offset;
    }
    match (position, matches!(property, "top" | "bottom")) {
        ("fixed", _) => 0.0,
        (_, true) => 15.0,
        (_, false) => 30.0,
    }
}

fn runtime_static_position_offset(
    runtime: &JsContextHost,
    containing_block: DomHandle,
    property: &str,
) -> Option<f64> {
    let parent = runtime
        .dom_host()
        .node(containing_block)
        .and_then(Node::parent_node)?;
    let rects = observable_bounding_client_rects(runtime, &[parent, containing_block]).ok()?;
    let [parent_rect, containing_rect] = rects.as_slice() else {
        return None;
    };
    Some(if matches!(property, "top" | "bottom") {
        (containing_rect.top - parent_rect.top).abs()
    } else {
        (containing_rect.left - parent_rect.left).abs()
    })
    .filter(|offset| *offset > 0.0)
}

fn computed_style_geometry_rect(runtime: &JsContextHost, handle: DomHandle) -> Option<ClientRect> {
    read_bounding_client_rect(runtime, handle).ok()
}

fn inset_uses_start_static_position(
    runtime: &JsContextHost,
    containing_block: DomHandle,
    property: &str,
) -> bool {
    let writing_mode = style_property_value(
        runtime,
        containing_block,
        StyleMode::Computed,
        "writing-mode",
    );
    let direction = computed_direction(runtime, containing_block);
    let writing_mode = if writing_mode.is_empty() {
        "horizontal-tb"
    } else {
        writing_mode.as_str()
    };
    let direction = if direction == "rtl" { "rtl" } else { "ltr" };
    match (writing_mode, direction, property) {
        ("horizontal-tb", _, "top") => true,
        ("horizontal-tb", _, "bottom") => false,
        ("horizontal-tb", "ltr", "left") => true,
        ("horizontal-tb", "ltr", "right") => false,
        ("horizontal-tb", "rtl", "left") => false,
        ("horizontal-tb", "rtl", "right") => true,
        ("vertical-lr", _, "left") => true,
        ("vertical-lr", _, "right") => false,
        ("vertical-rl", _, "left") => false,
        ("vertical-rl", _, "right") => true,
        ("vertical-lr" | "vertical-rl", "ltr", "top") => true,
        ("vertical-lr" | "vertical-rl", "ltr", "bottom") => false,
        ("vertical-lr" | "vertical-rl", "rtl", "top") => false,
        ("vertical-lr" | "vertical-rl", "rtl", "bottom") => true,
        (_, _, "top" | "left") => true,
        _ => false,
    }
}

fn computed_auto_inset_own_size(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
) -> Option<f64> {
    let size_property = if matches!(property, "top" | "bottom") {
        "height"
    } else {
        "width"
    };
    let value = style_property_value(runtime, handle, StyleMode::Computed, size_property);
    parse_css_px(&value).or_else(|| {
        resolve_computed_font_relative_length(runtime, handle, &value)
            .and_then(|value| parse_css_px(&value))
    })
}

fn resolve_computed_horizontal_auto_margin(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    value: &str,
    context: StyleComputationContext,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    if !value.eq_ignore_ascii_case("auto") {
        return None;
    }
    let parent_width =
        containing_block_width_with_resolution(runtime, handle, context, resolution, 0)?;
    let own_width = parse_css_px(&resolution.computed_property(runtime, handle, "width"))?;
    let other_property = if property == "margin-left" {
        "margin-right"
    } else {
        "margin-left"
    };
    let other = resolution.raw_property(runtime, handle, other_property);
    let other_margin = if other.eq_ignore_ascii_case("auto") {
        None
    } else {
        parse_css_px(&other).or(Some(0.0))
    };
    let available = parent_width - own_width - other_margin.unwrap_or(0.0);
    let resolved = if other_margin.is_none() {
        available / 2.0
    } else {
        available
    };
    Some(format_css_px(resolved))
}

fn resolve_computed_horizontal_margin(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
    context: StyleComputationContext,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    if value.eq_ignore_ascii_case("auto") {
        return None;
    }
    let parent_width =
        containing_block_width_with_resolution(runtime, handle, context, resolution, 0)?;
    let resolved = resolve_length_percentage_with_context(
        value,
        parent_width,
        css_numeric_context_with_viewport_and_resolution(
            runtime,
            handle,
            context.viewport(),
            resolution,
        ),
    )?;
    Some(format_css_px(resolved))
}

fn resolve_computed_horizontal_margin_with_inline_fallback(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    value: &str,
    context: StyleComputationContext,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    if computed_length_percentage_value_needs_moli_context(value) {
        inline_style_entry_for_inline_style(runtime, handle, property)
            .and_then(|entry| {
                resolve_computed_horizontal_margin(
                    runtime,
                    handle,
                    &entry.value,
                    context,
                    resolution,
                )
            })
            .or_else(|| {
                resolve_computed_horizontal_margin(runtime, handle, value, context, resolution)
            })
    } else {
        resolve_computed_horizontal_margin(runtime, handle, value, context, resolution).or_else(
            || {
                inline_style_entry_for_inline_style(runtime, handle, property).and_then(|entry| {
                    resolve_computed_horizontal_margin(
                        runtime,
                        handle,
                        &entry.value,
                        context,
                        resolution,
                    )
                })
            },
        )
    }
}

