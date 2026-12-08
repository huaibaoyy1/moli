pub(super) fn resolve_moli_computed_style_value(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    value: &str,
    context: StyleComputationContext,
    resolution: StyleResolutionContext<'_>,
) -> String {
    if property == "accent-color" && value.eq_ignore_ascii_case("auto") {
        return "auto".to_owned();
    }
    if color_property_is_resolved_color(property) {
        return normalize_computed_color(value);
    }
    if matches!(property, "box-shadow" | "text-shadow") {
        let current_color = resolution.computed_property(runtime, handle, "color");
        return normalize_computed_color_functions(value, Some(&current_color));
    }
    if property == "background-image" {
        return resolve_computed_background_image(runtime, handle, value);
    }
    if matches!(property, "transform" | "-webkit-transform")
        && let Some(transform) = computed_transform_matrix_value(value)
    {
        return transform;
    }
    if property == "animation-duration" {
        return resolve_computed_animation_duration(runtime, handle, value);
    }
    if property == "zoom"
        && let Some(zoom) =
            resolve_computed_zoom_with_resolution(runtime, handle, value, resolution)
    {
        return zoom;
    }
    if property == "font-family" {
        return normalize_cssom_font_family_value(value).unwrap_or_else(|| value.to_owned());
    }
    if matches!(property, "grid-template-columns" | "grid-template-rows")
        && let Some(tracks) = resolved_grid_template_tracks(runtime, handle, property)
    {
        return tracks;
    }
    if matches!(property, "width" | "height" | "inline-size" | "block-size")
        && let Some(size) = match resolution.observation {
            Some(observation) => observation.used_size(handle),
            None => used_size_from_layout_snapshot(runtime, handle),
        }
    {
        let value = match property {
            "width" => size.width,
            "height" => size.height,
            "inline-size" => size.inline_size,
            "block-size" => size.block_size,
            _ => unreachable!(),
        };
        return format_non_negative_used_css_px(f64::from(value));
    }
    if property == "width"
        && let Some(width) =
            resolve_computed_width_with_inline_fallback(runtime, handle, value, context, resolution)
    {
        return width;
    }
    if property == "height"
        && let Some(height) = resolve_computed_height_with_inline_fallback(
            runtime, handle, value, context, resolution,
        )
    {
        return height;
    }
    if property == "line-height"
        && let Some(line_height) =
            resolve_computed_line_height_with_resolution(runtime, handle, value, resolution)
    {
        return line_height;
    }
    // Horizontal used-value resolution recursively reads the containing block
    // and the element's own width from this exact retained observation.
    if matches!(property, "margin-left" | "margin-right")
        && let Some(margin) = resolve_computed_horizontal_auto_margin(
            runtime, handle, property, value, context, resolution,
        )
    {
        return margin;
    }
    if matches!(property, "margin-left" | "margin-right")
        && let Some(margin) = resolve_computed_horizontal_margin_with_inline_fallback(
            runtime, handle, property, value, context, resolution,
        )
    {
        return margin;
    }
    if matches!(property, "left" | "right" | "top" | "bottom")
        && let Some(inset) = resolve_computed_inset(runtime, handle, property, value, resolution)
    {
        return inset;
    }
    if matches!(property, "min-width" | "min-height") && (value.is_empty() || value == "auto") {
        return resolve_computed_auto_min_size(runtime, handle, resolution);
    }
    value.to_owned()
}

fn resolved_grid_template_tracks(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
) -> Option<String> {
    if !runtime.layout_policy().uses_real_layout() {
        return None;
    }
    let grid = observable_used_grid_tracks(runtime, handle).ok()??;
    let tracks = match property {
        "grid-template-columns" => &grid.columns,
        "grid-template-rows" => &grid.rows,
        _ => return None,
    };

    serialize_used_grid_track_list(tracks)
}

fn serialize_used_grid_track_list(
    tracks: &moli_layout::LayoutResolvedGridTrackList,
) -> Option<String> {
    if tracks.track_count() != tracks.used_track_sizes.len() {
        return None;
    }
    if tracks.used_track_sizes.is_empty() {
        return Some("none".to_owned());
    }
    if tracks.explicit_line_names.len() != tracks.explicit_track_count.saturating_add(1) {
        return None;
    }
    let mut components = Vec::with_capacity(
        tracks.used_track_sizes.len().saturating_add(
            tracks
                .explicit_line_names
                .iter()
                .filter(|names| !names.is_empty())
                .count(),
        ),
    );
    let mut size_index = 0usize;
    for _ in 0..tracks.negative_implicit_track_count {
        components.push(format_non_negative_used_css_px(f64::from(
            *tracks.used_track_sizes.get(size_index)?,
        )));
        size_index += 1;
    }
    for (track_index, names) in tracks.explicit_line_names.iter().enumerate() {
        if !names.is_empty() {
            let mut serialized = String::from("[");
            for (index, name) in names.iter().enumerate() {
                if index > 0 {
                    serialized.push(' ');
                }
                serialize_identifier(name.as_ref(), &mut serialized)
                    .expect("serializing an identifier into String cannot fail");
            }
            serialized.push(']');
            components.push(serialized);
        }
        if track_index < tracks.explicit_track_count {
            components.push(format_non_negative_used_css_px(f64::from(
                *tracks.used_track_sizes.get(size_index)?,
            )));
            size_index += 1;
        }
    }
    for _ in 0..tracks.positive_implicit_track_count {
        components.push(format_non_negative_used_css_px(f64::from(
            *tracks.used_track_sizes.get(size_index)?,
        )));
        size_index += 1;
    }
    (size_index == tracks.used_track_sizes.len()).then(|| components.join(" "))
}

pub(super) fn computed_axis_position_shorthand_value(
    runtime: &JsContextHost,
    handle: DomHandle,
    property_prefix: &str,
    context: StyleComputationContext,
) -> Option<String> {
    let axis_value = |property| {
        normalized_stylo_computed_style_value(runtime, handle, property, context)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| computed_style_default_value(runtime, handle, property))
    };
    let horizontal_property = format!("{property_prefix}position-x");
    let vertical_property = format!("{property_prefix}position-y");
    let horizontal = axis_value(&horizontal_property);
    let vertical = axis_value(&vertical_property);
    let horizontal_layers =
        top_level_comma_separated_component_values(&horizontal).unwrap_or_else(|| vec![horizontal]);
    let vertical_layers =
        top_level_comma_separated_component_values(&vertical).unwrap_or_else(|| vec![vertical]);
    if horizontal_layers.len() != vertical_layers.len() {
        return None;
    }
    Some(
        horizontal_layers
            .iter()
            .zip(vertical_layers.iter())
            .map(|(horizontal, vertical)| format!("{} {}", horizontal.trim(), vertical.trim()))
            .collect::<Vec<_>>()
            .join(", "),
    )
}

pub(super) fn resolve_computed_animation_duration(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
) -> String {
    if !value
        .split(',')
        .any(|component| component.trim().eq_ignore_ascii_case("auto"))
    {
        return value.to_owned();
    }
    let initial_timeline = animation_timeline_is_initial_auto(runtime, handle);
    value
        .split(',')
        .map(|component| {
            let component = component.trim();
            if initial_timeline && component.eq_ignore_ascii_case("auto") {
                "0s"
            } else {
                component
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn resolve_computed_zoom_with_resolution(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("normal") {
        return Some("1".to_owned());
    }
    let zoom = resolve_css_zoom_numeric(
        value,
        css_numeric_context_with_viewport_and_resolution(
            runtime,
            handle,
            resolution.computation.viewport(),
            resolution,
        ),
    )?;
    if zoom < 0.0 {
        return None;
    }
    if zoom == 0.0 {
        return Some("1".to_owned());
    }
    Some(format_css_number(zoom))
}

fn resolve_css_zoom_numeric(
    value: &str,
    context: moli_css_parse::CssNumericContext,
) -> Option<f64> {
    moli_css_parse::resolve_css_numeric(
        value,
        moli_css_parse::CssNumericKind::LengthPercentage {
            basis: 1.0,
            unitless: moli_css_parse::UnitlessLength::Any,
        },
        context,
    )
    .and_then(moli_css_parse::CssNumericValue::px_length)
    .or_else(|| {
        moli_css_parse::resolve_css_numeric(value, moli_css_parse::CssNumericKind::Number, context)
            .and_then(moli_css_parse::CssNumericValue::number)
    })
}

fn animation_timeline_is_initial_auto(runtime: &JsContextHost, handle: DomHandle) -> bool {
    let Some(entry) = inline_style_entry_for_inline_style(runtime, handle, "animation-timeline")
    else {
        return true;
    };
    let timelines = top_level_comma_separated_component_values(&entry.value)
        .unwrap_or_else(|| vec![entry.value]);
    matches!(
        timelines.as_slice(),
        [timeline] if timeline.trim().eq_ignore_ascii_case("auto")
    )
}

pub(in crate::native_bridge::element::styles) fn style_property_value_for_pseudo_with_context(
    runtime: &JsContextHost,
    handle: DomHandle,
    pseudo_element: &str,
    property: &str,
    context: StyleComputationContext,
) -> String {
    if !runtime.rendering().styles { return StyloComputedStyleSnapshot::initial_property(&canonical_style_property_name(property)); }
    if !computed_style_applies(runtime, handle) {
        return String::new();
    }
    let property = canonical_style_property_name(property);
    let value = normalized_stylo_computed_pseudo_style_value(
        runtime,
        handle,
        pseudo_element,
        &property,
        context,
    );
    match property.as_str() {
        "left" | "right" | "top" | "bottom" => value.unwrap_or_default(),
        "background-color" => value
            .map(|value| normalize_computed_color(&value))
            .unwrap_or_else(|| computed_style_default_value(runtime, handle, &property)),
        "accent-color" => value
            .map(|value| {
                if value.eq_ignore_ascii_case("auto") {
                    "auto".to_owned()
                } else {
                    normalize_computed_color(&value)
                }
            })
            .unwrap_or_else(|| computed_style_default_value(runtime, handle, &property)),
        "color" | "caret-color" | "outline-color" => value
            .map(|value| normalize_computed_color(&value))
            .unwrap_or_else(|| {
                inherited_computed_style_value(runtime, handle, &property, "rgb(0, 0, 0)")
            }),
        "width" => value
            .filter(|value| !value.is_empty())
            .map(|value| resolve_computed_pseudo_width(runtime, handle, &value))
            .unwrap_or_else(|| "auto".to_owned()),
        "height" | "min-width" | "min-height" => value
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "auto".to_owned()),
        "text-decoration-thickness" | "text-underline-offset" => value
            .filter(|value| !value.is_empty())
            .and_then(|value| {
                resolve_computed_text_decoration_length(runtime, handle, &property, &value)
            })
            .unwrap_or_else(|| computed_style_default_value(runtime, handle, &property)),
        "position" => value
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "static".to_owned()),
        "display" => value
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| default_pseudo_display(runtime, handle, pseudo_element)),
        "content" => match value.as_deref() {
            Some("normal") | None => "none".to_owned(),
            Some(value) => value.to_owned(),
        },
        _ if color_property_is_resolved_color(&property) => value
            .map(|value| normalize_computed_color(&value))
            .unwrap_or_else(|| normalize_computed_color("currentcolor")),
        _ => value.unwrap_or_default(),
    }
}

fn resolve_computed_text_decoration_length(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    value: &str,
) -> Option<String> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("auto")
        || (property == "text-decoration-thickness" && value.eq_ignore_ascii_case("from-font"))
    {
        return Some(value.to_ascii_lowercase());
    }
    resolve_computed_font_relative_length(runtime, handle, value)
        .or_else(|| parse_css_px(value).map(format_css_px))
}

fn resolve_computed_pseudo_width(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
) -> String {
    if !value.contains('%') {
        return value.to_owned();
    }
    let Some(basis) = computed_pseudo_width_basis(runtime, handle) else {
        return value.to_owned();
    };
    moli_css_parse::resolve_length_percentage(
        value,
        basis,
        moli_css_parse::UnitlessLength::ZeroOnly,
    )
    .map(format_css_px)
    .unwrap_or_else(|| value.to_owned())
}

fn computed_pseudo_width_basis(runtime: &JsContextHost, handle: DomHandle) -> Option<f64> {
    let width = style_property_value(runtime, handle, StyleMode::Computed, "width");
    if let Some(px) = width.strip_suffix("px")
        && let Some(width) = moli_css_parse::parse_number(px)
    {
        return Some(width);
    }
    let parent = runtime
        .dom_host()
        .node(handle)
        .and_then(Node::parent_node)?;
    runtime.dom_host().node(parent).and_then(Node::as_element)?;
    computed_pseudo_width_basis(runtime, parent)
}

fn default_pseudo_display(
    runtime: &JsContextHost,
    handle: DomHandle,
    pseudo_element: &str,
) -> String {
    if matches!(pseudo_element, "before" | "after") {
        let parent_display = style_property_value(runtime, handle, StyleMode::Computed, "display");
        if matches!(
            parent_display.as_str(),
            "flex" | "inline-flex" | "grid" | "inline-grid"
        ) {
            return "block".to_owned();
        }
    }
    "inline".to_owned()
}

pub(super) fn border_width_property_index(property: &str) -> Option<usize> {
    Some(match property {
        "border-width" => 4,
        "border-top-width" => 0,
        "border-right-width" => 1,
        "border-bottom-width" => 2,
        "border-left-width" => 3,
        _ => return None,
    })
}

pub(super) fn border_width_longhands() -> &'static [&'static str] {
    &[
        "border-top-width",
        "border-right-width",
        "border-bottom-width",
        "border-left-width",
    ]
}

pub(super) fn border_width_from_shorthand(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
) -> Option<String> {
    border_width_property_index(property)?;
    inline_style_entry_for_inline_style(runtime, handle, "border")
        .and_then(|entry| border_shorthand_width(&entry.value))
}

pub(super) fn border_component_from_component_shorthand(
    runtime: &JsContextHost,
    handle: DomHandle,
    shorthand: &str,
    index: usize,
) -> Option<String> {
    inline_style_entry_for_inline_style(runtime, handle, shorthand)
        .and_then(|entry| box_shorthand_component(&entry.value, index))
}

pub(super) fn border_component_style_entry_from_component_shorthand(
    runtime: &JsContextHost,
    handle: DomHandle,
    shorthand: &str,
    longhand: &str,
    index: usize,
) -> Option<StyleEntry> {
    let entry = inline_style_entry_for_inline_style(runtime, handle, shorthand)?;
    let value = box_shorthand_component(&entry.value, index)?;
    Some(StyleEntry {
        name: longhand.to_owned(),
        value,
        priority: entry.priority,
    })
}

pub(super) fn border_color_property(property: &str) -> bool {
    matches!(
        property,
        "border-color"
            | "border-top-color"
            | "border-right-color"
            | "border-bottom-color"
            | "border-left-color"
            | "border-block-start-color"
            | "border-block-end-color"
            | "border-inline-start-color"
            | "border-inline-end-color"
    )
}

pub(super) fn border_color_property_index(property: &str) -> Option<usize> {
    Some(match property {
        "border-top-color" => 0,
        "border-right-color" => 1,
        "border-bottom-color" => 2,
        "border-left-color" => 3,
        _ => return None,
    })
}

pub(super) fn border_color_longhands() -> &'static [&'static str] {
    &[
        "border-top-color",
        "border-right-color",
        "border-bottom-color",
        "border-left-color",
    ]
}

pub(super) fn border_color_from_shorthand(
    runtime: &JsContextHost,
    handle: DomHandle,
) -> Option<String> {
    inline_style_entry_for_inline_style(runtime, handle, "border")
        .and_then(|entry| border_shorthand_color(&entry.value))
}

pub(super) fn border_style_property(property: &str) -> bool {
    matches!(
        property,
        "border-style"
            | "border-top-style"
            | "border-right-style"
            | "border-bottom-style"
            | "border-left-style"
    )
}

pub(super) fn border_style_property_index(property: &str) -> Option<usize> {
    Some(match property {
        "border-top-style" => 0,
        "border-right-style" => 1,
        "border-bottom-style" => 2,
        "border-left-style" => 3,
        _ => return None,
    })
}

pub(super) fn border_style_longhands() -> &'static [&'static str] {
    &[
        "border-top-style",
        "border-right-style",
        "border-bottom-style",
        "border-left-style",
    ]
}

pub(super) fn border_style_from_shorthand(
    runtime: &JsContextHost,
    handle: DomHandle,
) -> Option<String> {
    inline_style_entry_for_inline_style(runtime, handle, "border")
        .and_then(|entry| border_shorthand_style(&entry.value))
}

pub(super) fn color_property_is_resolved_color(property: &str) -> bool {
    property == "color"
        || property == "accent-color"
        || property == "background-color"
        || property == "caret-color"
        || property == "outline-color"
        || property == "text-decoration-color"
        || property == "text-emphasis-color"
        || property == "-webkit-text-fill-color"
        || property == "-webkit-text-stroke-color"
        || border_color_property(property)
}

