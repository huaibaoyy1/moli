fn all_shorthand_applies_to(property: &str) -> bool {
    !property.starts_with("--") && !matches!(property, "all" | "direction" | "unicode-bidi")
}

fn remove_overwritten_style_entries(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    entries
        .iter()
        .enumerate()
        .filter(|(index, entry)| {
            !entries
                .iter()
                .skip(index + 1)
                .any(|later| later.name == entry.name && (!entry.priority || later.priority))
        })
        .map(|(_, entry)| entry.clone())
        .collect()
}

fn serialize_all_shorthand_entries(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    let mut serialized = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        if all_shorthand_applies_to(&entry.name) {
            let overwritten_by_later = entries.iter().skip(index + 1).any(|later| {
                (later.name == "all" || later.name == entry.name)
                    && (!entry.priority || later.priority)
            });
            if overwritten_by_later {
                continue;
            }
            let redundant_after_all = entries[..index].iter().rev().any(|earlier| {
                earlier.name == "all"
                    && earlier.priority == entry.priority
                    && earlier.value == entry.value
            });
            if redundant_after_all {
                continue;
            }
        }
        if entry.name == "all"
            && entries
                .iter()
                .skip(index + 1)
                .any(|later| later.name == "all" && (!entry.priority || later.priority))
        {
            continue;
        }
        serialized.push(entry.clone());
    }
    serialized
}

fn serialize_background_shorthand_entries(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    let has_important_background = entries
        .iter()
        .any(|entry| entry.name == "background" && entry.priority);
    if !has_important_background {
        return entries.to_vec();
    }
    entries
        .iter()
        .filter(|entry| entry.priority || !entry.name.starts_with("background-"))
        .cloned()
        .collect()
}

fn serialize_overflow_shorthand_entries(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    let mut serialized = Vec::with_capacity(entries.len());
    let mut consumed = vec![false; entries.len()];
    for (index, entry) in entries.iter().enumerate() {
        if consumed[index] {
            continue;
        }
        if matches!(entry.name.as_str(), "overflow-x" | "overflow-y")
            && let Some((replacement, indexes)) = collect_overflow_shorthand_entry(entries, index)
        {
            for index in indexes {
                consumed[index] = true;
            }
            serialized.push(replacement);
            continue;
        }
        serialized.push(entry.clone());
    }
    serialized
}

fn serialize_flex_shorthand_entries(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    let mut serialized = Vec::with_capacity(entries.len());
    let mut consumed = vec![false; entries.len()];
    for (index, entry) in entries.iter().enumerate() {
        if consumed[index] {
            continue;
        }
        if entry.name == "flex"
            && let Some((replacement, indexes)) = collect_flex_shorthand_entries(entries, index)
        {
            for index in indexes {
                consumed[index] = true;
            }
            serialized.extend(replacement);
            continue;
        }
        serialized.push(entry.clone());
    }
    serialized
}

fn collect_flex_shorthand_entries(
    entries: &[CssStyleEntry],
    flex_index: usize,
) -> Option<(Vec<CssStyleEntry>, Vec<usize>)> {
    let flex = &entries[flex_index];
    let flex_longhands = flex_css_wide_longhands(flex)?;
    let later = overriding_later_flex_longhands(entries, flex_index, flex);
    if later.is_empty() {
        return None;
    }
    if later.iter().all(|(index, entry)| {
        flex_longhands
            .iter()
            .any(|longhand| longhand.name == entry.name && longhand.value == entry.value)
            && *index > flex_index
    }) {
        return Some((
            vec![flex.clone()],
            later.into_iter().map(|(index, _)| index).collect(),
        ));
    }

    let later_names = later
        .iter()
        .map(|(_, entry)| entry.name.as_str())
        .collect::<Vec<_>>();
    let replacement = flex_longhands
        .into_iter()
        .filter(|entry| !later_names.contains(&entry.name.as_str()))
        .collect::<Vec<_>>();
    Some((replacement, vec![flex_index]))
}

fn flex_css_wide_longhands(flex: &CssStyleEntry) -> Option<Vec<CssStyleEntry>> {
    let keyword = css_wide_keyword(&flex.value)?;
    Some(
        ["flex-grow", "flex-basis", "flex-shrink"]
            .into_iter()
            .map(|name| CssStyleEntry {
                name: name.to_owned(),
                value: keyword.clone(),
                priority: flex.priority,
            })
            .collect(),
    )
}

fn overriding_later_flex_longhands<'a>(
    entries: &'a [CssStyleEntry],
    flex_index: usize,
    flex: &CssStyleEntry,
) -> Vec<(usize, &'a CssStyleEntry)> {
    entries
        .iter()
        .enumerate()
        .skip(flex_index + 1)
        .filter(|(_, entry)| {
            matches!(
                entry.name.as_str(),
                "flex-grow" | "flex-basis" | "flex-shrink"
            ) && (!flex.priority || entry.priority)
        })
        .collect()
}

fn css_wide_keyword(value: &str) -> Option<String> {
    let lowered = value.trim().to_ascii_lowercase();
    matches!(
        lowered.as_str(),
        "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule"
    )
    .then_some(lowered)
}

fn collect_overflow_shorthand_entry(
    entries: &[CssStyleEntry],
    first_index: usize,
) -> Option<(CssStyleEntry, Vec<usize>)> {
    let (x_index, x_entry) = entries
        .iter()
        .enumerate()
        .find(|(_, entry)| entry.name == "overflow-x")?;
    let (y_index, y_entry) = entries
        .iter()
        .enumerate()
        .find(|(_, entry)| entry.name == "overflow-y")?;
    if x_index < first_index || y_index < first_index || x_entry.priority != y_entry.priority {
        return None;
    }
    let value = if x_entry.value == y_entry.value {
        x_entry.value.clone()
    } else {
        format!("{} {}", x_entry.value, y_entry.value)
    };
    Some((
        CssStyleEntry {
            name: "overflow".to_owned(),
            value,
            priority: x_entry.priority,
        },
        vec![x_index, y_index],
    ))
}

fn serialize_box_shorthand_entries(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    let entries = expand_var_box_shorthands_with_later_overrides(entries);
    let mut serialized = Vec::with_capacity(entries.len());
    let mut consumed = vec![false; entries.len()];
    for (index, entry) in entries.iter().enumerate() {
        if consumed[index] {
            continue;
        }
        if let Some((shorthand, longhands)) = box_shorthand_from_first_longhand(&entry.name)
            && let Some((replacement, indexes)) =
                collect_box_shorthand_entry(&entries, index, shorthand, longhands)
        {
            for index in indexes {
                consumed[index] = true;
            }
            serialized.push(replacement);
            continue;
        }
        serialized.push(entry.clone());
    }
    serialized
}

fn expand_var_box_shorthands_with_later_overrides(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    let mut expanded = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let Some((_, longhands)) = box_shorthand_from_first_longhand_for_shorthand(&entry.name)
        else {
            expanded.push(entry.clone());
            continue;
        };
        if !moli_css_parse::css_value_may_contain_var_function(&entry.value) {
            expanded.push(entry.clone());
            continue;
        }
        let overridden = later_overriding_box_longhands(entries, index, entry, longhands);
        if overridden.is_empty() {
            expanded.push(entry.clone());
            continue;
        }
        for longhand in longhands {
            if !overridden.contains(longhand) {
                expanded.push(CssStyleEntry {
                    name: (*longhand).to_owned(),
                    value: String::new(),
                    priority: entry.priority,
                });
            }
        }
    }
    expanded
}

fn box_shorthand_from_first_longhand_for_shorthand(
    property: &str,
) -> Option<(&'static str, &'static [&'static str])> {
    match property {
        "margin" => Some((
            "margin",
            &["margin-top", "margin-right", "margin-bottom", "margin-left"],
        )),
        "margin-inline" => Some((
            "margin-inline",
            &["margin-inline-start", "margin-inline-end"],
        )),
        "margin-block" => Some(("margin-block", &["margin-block-start", "margin-block-end"])),
        "padding" => Some((
            "padding",
            &[
                "padding-top",
                "padding-right",
                "padding-bottom",
                "padding-left",
            ],
        )),
        "border-width" => Some((
            "border-width",
            &[
                "border-top-width",
                "border-right-width",
                "border-bottom-width",
                "border-left-width",
            ],
        )),
        "border-style" => Some((
            "border-style",
            &[
                "border-top-style",
                "border-right-style",
                "border-bottom-style",
                "border-left-style",
            ],
        )),
        "border-color" => Some((
            "border-color",
            &[
                "border-top-color",
                "border-right-color",
                "border-bottom-color",
                "border-left-color",
            ],
        )),
        "overscroll-behavior" => Some((
            "overscroll-behavior",
            &["overscroll-behavior-x", "overscroll-behavior-y"],
        )),
        _ => None,
    }
}

fn later_overriding_box_longhands<'a>(
    entries: &'a [CssStyleEntry],
    shorthand_index: usize,
    _shorthand: &CssStyleEntry,
    longhands: &'static [&'static str],
) -> Vec<&'a str> {
    entries
        .iter()
        .skip(shorthand_index + 1)
        .filter(|entry| longhands.contains(&entry.name.as_str()))
        .map(|entry| entry.name.as_str())
        .collect()
}

fn box_shorthand_from_first_longhand(
    property: &str,
) -> Option<(&'static str, &'static [&'static str])> {
    match property {
        "margin-top" | "margin-right" | "margin-bottom" | "margin-left" => Some((
            "margin",
            &["margin-top", "margin-right", "margin-bottom", "margin-left"],
        )),
        "margin-inline-start" | "margin-inline-end" => Some((
            "margin-inline",
            &["margin-inline-start", "margin-inline-end"],
        )),
        "margin-block-start" | "margin-block-end" => {
            Some(("margin-block", &["margin-block-start", "margin-block-end"]))
        }
        "padding-top" | "padding-right" | "padding-bottom" | "padding-left" => Some((
            "padding",
            &[
                "padding-top",
                "padding-right",
                "padding-bottom",
                "padding-left",
            ],
        )),
        "border-top-width" | "border-right-width" | "border-bottom-width" | "border-left-width" => {
            Some((
                "border-width",
                &[
                    "border-top-width",
                    "border-right-width",
                    "border-bottom-width",
                    "border-left-width",
                ],
            ))
        }
        "border-top-style" | "border-right-style" | "border-bottom-style" | "border-left-style" => {
            Some((
                "border-style",
                &[
                    "border-top-style",
                    "border-right-style",
                    "border-bottom-style",
                    "border-left-style",
                ],
            ))
        }
        "border-top-color" | "border-right-color" | "border-bottom-color" | "border-left-color" => {
            Some((
                "border-color",
                &[
                    "border-top-color",
                    "border-right-color",
                    "border-bottom-color",
                    "border-left-color",
                ],
            ))
        }
        "overscroll-behavior-x" | "overscroll-behavior-y" => Some((
            "overscroll-behavior",
            &["overscroll-behavior-x", "overscroll-behavior-y"],
        )),
        _ => None,
    }
}

fn collect_box_shorthand_entry(
    entries: &[CssStyleEntry],
    first_index: usize,
    shorthand: &str,
    longhands: &[&str],
) -> Option<(CssStyleEntry, Vec<usize>)> {
    let mut indexes = Vec::with_capacity(longhands.len());
    let mut values = Vec::with_capacity(longhands.len());
    let mut priority = None;
    for longhand in longhands {
        let (index, entry) = entries
            .iter()
            .enumerate()
            .find(|(_, entry)| entry.name == *longhand)?;
        if index < first_index {
            return None;
        }
        if priority.is_some_and(|current| current != entry.priority) {
            return None;
        }
        priority = Some(entry.priority);
        indexes.push(index);
        values.push(entry.value.clone());
    }
    if values.iter().any(|value| value.is_empty()) {
        return None;
    }
    let min_index = indexes.iter().copied().min()?;
    let max_index = indexes.iter().copied().max()?;
    if entries[min_index..=max_index]
        .iter()
        .any(|entry| !longhands.contains(&entry.name.as_str()))
    {
        return None;
    }
    Some((
        CssStyleEntry {
            name: shorthand.to_owned(),
            value: compress_box_components(&values)?,
            priority: priority.unwrap_or(false),
        },
        indexes,
    ))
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

#[derive(Clone, PartialEq)]
struct BorderComponents {
    width: String,
    style: String,
    color: String,
}

fn serialize_border_shorthand_entries(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    if let Some(serialized) = serialize_border_with_later_override(entries) {
        return serialized;
    }
    if let Some(serialized) = serialize_border_mixed_component_entries(entries) {
        return serialized;
    }
    if let Some(serialized) = serialize_border_component_entries(entries) {
        return serialized;
    }
    if let Some(serialized) = serialize_border_single_side_component_entries(entries) {
        return serialized;
    }
    if let Some(serialized) = serialize_border_side_entries(entries) {
        return serialized;
    }
    if let Some(serialized) = serialize_border_edge_component_entries(entries) {
        return serialized;
    }
    entries.to_vec()
}

fn serialize_border_with_later_override(entries: &[CssStyleEntry]) -> Option<Vec<CssStyleEntry>> {
    let (border_index, border) = entries
        .iter()
        .enumerate()
        .find(|(_, entry)| entry.name == "border")?;
    let base = border_components(&border.value);
    if let Some((style_index, style)) = entries
        .iter()
        .enumerate()
        .skip(border_index + 1)
        .find(|(_, entry)| entry.name == "border-style" && entry.priority == border.priority)
    {
        return Some(replace_indexes(
            entries,
            &[(
                border_index,
                CssStyleEntry {
                    name: "border".to_owned(),
                    value: serialize_border_side_value(&BorderComponents {
                        width: base.width,
                        style: style.value.clone(),
                        color: base.color,
                    }),
                    priority: border.priority,
                },
            )],
            &[border_index, style_index],
        ));
    }
    let style_longhands = [
        "border-top-style",
        "border-right-style",
        "border-bottom-style",
        "border-left-style",
    ];
    let mut style_indexes = Vec::with_capacity(4);
    let mut style_values = Vec::with_capacity(4);
    for longhand in style_longhands {
        let Some((index, entry)) = entries
            .iter()
            .enumerate()
            .skip(border_index + 1)
            .find(|(_, entry)| entry.name == longhand && entry.priority == border.priority)
        else {
            style_indexes.clear();
            break;
        };
        style_indexes.push(index);
        style_values.push(entry.value.clone());
    }
    if style_indexes.len() == 4 && style_values.iter().all(|value| value == &style_values[0]) {
        return Some(replace_indexes(
            entries,
            &[(
                border_index,
                CssStyleEntry {
                    name: "border".to_owned(),
                    value: serialize_border_side_value(&BorderComponents {
                        width: base.width,
                        style: style_values[0].clone(),
                        color: base.color,
                    }),
                    priority: border.priority,
                },
            )],
            &std::iter::once(border_index)
                .chain(style_indexes)
                .collect::<Vec<_>>(),
        ));
    }
    if let Some((side_index, side)) = entries
        .iter()
        .enumerate()
        .skip(border_index + 1)
        .find(|(_, entry)| entry.name == "border-top")
    {
        let side_components = border_components(&side.value);
        if side.priority == border.priority && side_components == base {
            return Some(replace_indexes(entries, &[], &[side_index]));
        }
        if side.priority && !border.priority {
            return Some(border_with_important_top_override(
                entries,
                border_index,
                side_index,
                border,
                side,
            ));
        }
        if side.priority == border.priority {
            return Some(border_with_side_components(
                entries,
                border_index,
                side_index,
                border,
                [side_components, base.clone(), base.clone(), base],
                &[],
            ));
        }
    }
    if let Some((color_index, color)) = entries
        .iter()
        .enumerate()
        .skip(border_index + 1)
        .find(|(_, entry)| entry.name == "border-top-color" && entry.priority == border.priority)
    {
        let mut top = base.clone();
        top.color = color.value.clone();
        return Some(border_with_side_components(
            entries,
            border_index,
            color_index,
            border,
            [top, base.clone(), base.clone(), base],
            &[],
        ));
    }
    None
}

fn border_with_important_top_override(
    entries: &[CssStyleEntry],
    border_index: usize,
    side_index: usize,
    border: &CssStyleEntry,
    side: &CssStyleEntry,
) -> Vec<CssStyleEntry> {
    let side_value = serialize_border_side_value(&border_components(&border.value));
    let replacements = [
        (
            border_index,
            CssStyleEntry {
                name: "border-right".to_owned(),
                value: side_value.clone(),
                priority: border.priority,
            },
        ),
        (
            border_index,
            CssStyleEntry {
                name: "border-bottom".to_owned(),
                value: side_value.clone(),
                priority: border.priority,
            },
        ),
        (
            border_index,
            CssStyleEntry {
                name: "border-left".to_owned(),
                value: side_value,
                priority: border.priority,
            },
        ),
        (
            border_index,
            CssStyleEntry {
                name: "border-image".to_owned(),
                value: "none".to_owned(),
                priority: border.priority,
            },
        ),
    ];
    replace_indexes(entries, &replacements, &[border_index, side_index])
        .into_iter()
        .chain(std::iter::once(side.clone()))
        .collect()
}

fn border_with_side_components(
    entries: &[CssStyleEntry],
    border_index: usize,
    override_index: usize,
    border: &CssStyleEntry,
    sides: [BorderComponents; 4],
    extra_consumed: &[usize],
) -> Vec<CssStyleEntry> {
    let replacements = border_component_entries(&sides, border.priority)
        .into_iter()
        .chain(std::iter::once(CssStyleEntry {
            name: "border-image".to_owned(),
            value: "none".to_owned(),
            priority: border.priority,
        }))
        .map(|entry| (border_index, entry))
        .collect::<Vec<_>>();
    let consumed = std::iter::once(border_index)
        .chain(std::iter::once(override_index))
        .chain(extra_consumed.iter().copied())
        .collect::<Vec<_>>();
    replace_indexes(entries, &replacements, &consumed)
}

fn serialize_border_mixed_component_entries(
    entries: &[CssStyleEntry],
) -> Option<Vec<CssStyleEntry>> {
    let (width_index, width) = indexed_entry(entries, "border-width")?;
    let widths = box_components(&width.value)?;
    let side_names = ["border-top", "border-right", "border-bottom", "border-left"];
    let mut indexes = vec![width_index];
    let mut sides = Vec::with_capacity(4);
    let mut priority = Some(width.priority);
    for (side_name, width) in side_names.into_iter().zip(widths) {
        let (style_index, style) = indexed_entry(entries, &format!("{side_name}-style"))?;
        let (color_index, color) = indexed_entry(entries, &format!("{side_name}-color"))?;
        for entry in [style, color] {
            if priority.is_some_and(|current| current != entry.priority) {
                return None;
            }
            priority = Some(entry.priority);
        }
        indexes.extend([style_index, color_index]);
        sides.push(BorderComponents {
            width,
            style: style.value.clone(),
            color: color.value.clone(),
        });
    }
    serialize_border_components_from_indexes(entries, indexes, sides, priority)
}

fn serialize_border_component_entries(entries: &[CssStyleEntry]) -> Option<Vec<CssStyleEntry>> {
    let side_names = ["border-top", "border-right", "border-bottom", "border-left"];
    let mut indexes = Vec::with_capacity(12);
    let mut sides = Vec::with_capacity(4);
    let mut priority = None;
    for side_name in side_names {
        let (width_index, width) = indexed_entry(entries, &format!("{side_name}-width"))?;
        let (style_index, style) = indexed_entry(entries, &format!("{side_name}-style"))?;
        let (color_index, color) = indexed_entry(entries, &format!("{side_name}-color"))?;
        for entry in [width, style, color] {
            if priority.is_some_and(|current| current != entry.priority) {
                return None;
            }
            priority = Some(entry.priority);
        }
        indexes.extend([width_index, style_index, color_index]);
        sides.push(BorderComponents {
            width: width.value.clone(),
            style: style.value.clone(),
            color: color.value.clone(),
        });
    }
    serialize_border_components_from_indexes(entries, indexes, sides, priority)
}

fn serialize_border_single_side_component_entries(
    entries: &[CssStyleEntry],
) -> Option<Vec<CssStyleEntry>> {
    for side_name in ["border-top", "border-right", "border-bottom", "border-left"] {
        let width_name = format!("{side_name}-width");
        let style_name = format!("{side_name}-style");
        let color_name = format!("{side_name}-color");
        let Some((width_index, width)) = indexed_entry(entries, &width_name) else {
            continue;
        };
        let Some((style_index, style)) = indexed_entry(entries, &style_name) else {
            continue;
        };
        let Some((color_index, color)) = indexed_entry(entries, &color_name) else {
            continue;
        };
        if width.priority != style.priority || width.priority != color.priority {
            continue;
        }
        let indexes = [width_index, style_index, color_index];
        let min_index = indexes.iter().copied().min()?;
        let max_index = indexes.iter().copied().max()?;
        let longhands = [width_name, style_name, color_name];
        if entries[min_index..=max_index]
            .iter()
            .any(|entry| !longhands.iter().any(|longhand| longhand == &entry.name))
        {
            continue;
        }
        let replacement = CssStyleEntry {
            name: side_name.to_owned(),
            value: serialize_border_side_value(&BorderComponents {
                width: width.value.clone(),
                style: style.value.clone(),
                color: color.value.clone(),
            }),
            priority: width.priority,
        };
        return Some(replace_indexes(
            entries,
            &[(min_index, replacement)],
            &indexes,
        ));
    }
    None
}

fn serialize_border_components_from_indexes(
    entries: &[CssStyleEntry],
    indexes: Vec<usize>,
    sides: Vec<BorderComponents>,
    priority: Option<bool>,
) -> Option<Vec<CssStyleEntry>> {
    let min_index = indexes.iter().copied().min()?;
    let max_index = indexes.iter().copied().max()?;
    let border_image_index = entries
        .iter()
        .enumerate()
        .find(|(_, entry)| {
            entry.name == "border-image"
                && entry.value.eq_ignore_ascii_case("none")
                && Some(entry.priority) == priority
        })
        .map(|(index, _)| index);
    if entries[min_index..=max_index]
        .iter()
        .any(|entry| !border_component_name(&entry.name))
    {
        return None;
    }
    let priority = priority.unwrap_or(false);
    let sides: [BorderComponents; 4] = sides.try_into().ok()?;
    if sides.iter().all(|side| side == &sides[0])
        && border_image_index.is_some()
        && is_standalone_uniform_border_components(entries, &indexes, border_image_index)
    {
        return Some(replace_indexes(
            entries,
            &[(
                min_index,
                CssStyleEntry {
                    name: "border".to_owned(),
                    value: serialize_border_side_value(&sides[0]),
                    priority,
                },
            )],
            &indexes
                .into_iter()
                .chain(border_image_index)
                .collect::<Vec<_>>(),
        ));
    }
    let replacements = border_component_entries(&sides, priority)
        .into_iter()
        .chain(border_image_index.map(|_| CssStyleEntry {
            name: "border-image".to_owned(),
            value: "none".to_owned(),
            priority,
        }))
        .map(|entry| (min_index, entry))
        .collect::<Vec<_>>();
    Some(replace_indexes(
        entries,
        &replacements,
        &indexes
            .into_iter()
            .chain(border_image_index)
            .collect::<Vec<_>>(),
    ))
}

fn is_standalone_uniform_border_components(
    entries: &[CssStyleEntry],
    indexes: &[usize],
    border_image_index: Option<usize>,
) -> bool {
    let Some(border_image_index) = border_image_index else {
        return true;
    };
    let Some(min_index) = indexes.iter().copied().min() else {
        return false;
    };
    let max_index = indexes
        .iter()
        .copied()
        .chain(Some(border_image_index))
        .max()
        .unwrap_or(min_index);
    entries[min_index..=max_index]
        .iter()
        .all(|entry| border_component_name(&entry.name) || entry.name == "border-image")
}

fn box_components(value: &str) -> Option<[String; 4]> {
    let components = box_shorthand_value_components(value)?;
    match components.as_slice() {
        [single] => Some(std::array::from_fn(|_| single.clone())),
        [vertical, horizontal] => Some([
            vertical.clone(),
            horizontal.clone(),
            vertical.clone(),
            horizontal.clone(),
        ]),
        [top, horizontal, bottom] => Some([
            top.clone(),
            horizontal.clone(),
            bottom.clone(),
            horizontal.clone(),
        ]),
        [top, right, bottom, left] => {
            Some([top.clone(), right.clone(), bottom.clone(), left.clone()])
        }
        _ => None,
    }
}

fn indexed_entry<'a>(
    entries: &'a [CssStyleEntry],
    name: &str,
) -> Option<(usize, &'a CssStyleEntry)> {
    entries
        .iter()
        .enumerate()
        .find(|(_, entry)| entry.name == name)
}

fn border_component_name(name: &str) -> bool {
    matches!(
        name,
        "border-width"
            | "border-style"
            | "border-color"
            | "border-top-width"
            | "border-right-width"
            | "border-bottom-width"
            | "border-left-width"
            | "border-top-style"
            | "border-right-style"
            | "border-bottom-style"
            | "border-left-style"
            | "border-top-color"
            | "border-right-color"
            | "border-bottom-color"
            | "border-left-color"
    )
}

fn serialize_border_side_entries(entries: &[CssStyleEntry]) -> Option<Vec<CssStyleEntry>> {
    let side_names = ["border-top", "border-right", "border-bottom", "border-left"];
    let mut indexes = Vec::with_capacity(4);
    let mut sides = Vec::with_capacity(4);
    let mut priority = None;
    for side_name in side_names {
        let (index, entry) = entries
            .iter()
            .enumerate()
            .find(|(_, entry)| entry.name == side_name)?;
        if priority.is_some_and(|current| current != entry.priority) {
            return None;
        }
        priority = Some(entry.priority);
        indexes.push(index);
        sides.push(border_components(&entry.value));
    }
    let min_index = indexes.iter().copied().min()?;
    let max_index = indexes.iter().copied().max()?;
    let border_image_index = entries
        .iter()
        .enumerate()
        .find(|(_, entry)| {
            entry.name == "border-image"
                && entry.value.eq_ignore_ascii_case("none")
                && Some(entry.priority) == priority
        })
        .map(|(index, _)| index);
    if entries[min_index..=max_index]
        .iter()
        .any(|entry| !side_names.contains(&entry.name.as_str()))
    {
        return None;
    }
    let priority = priority.unwrap_or(false);
    let sides: [BorderComponents; 4] = sides.try_into().ok()?;
    if border_image_index.is_some() && sides.iter().all(|side| side == &sides[0]) {
        return Some(replace_indexes(
            entries,
            &[(
                min_index,
                CssStyleEntry {
                    name: "border".to_owned(),
                    value: serialize_border_side_value(&sides[0]),
                    priority,
                },
            )],
            &indexes
                .into_iter()
                .chain(border_image_index)
                .collect::<Vec<_>>(),
        ));
    }
    let replacements = border_component_entries(&sides, priority)
        .into_iter()
        .map(|entry| (min_index, entry))
        .collect::<Vec<_>>();
    Some(replace_indexes(entries, &replacements, &indexes))
}

fn border_component_entries(sides: &[BorderComponents; 4], priority: bool) -> Vec<CssStyleEntry> {
    let widths = sides
        .iter()
        .map(|side| side.width.clone())
        .collect::<Vec<_>>();
    let styles = sides
        .iter()
        .map(|side| side.style.clone())
        .collect::<Vec<_>>();
    let colors = sides
        .iter()
        .map(|side| side.color.clone())
        .collect::<Vec<_>>();
    [
        ("border-width", compress_box_components(&widths)),
        ("border-style", compress_box_components(&styles)),
        ("border-color", compress_box_components(&colors)),
    ]
    .into_iter()
    .filter_map(|(name, value)| {
        value.map(|value| CssStyleEntry {
            name: name.to_owned(),
            value,
            priority,
        })
    })
    .collect()
}

fn border_components(value: &str) -> BorderComponents {
    BorderComponents {
        width: border_shorthand_width(value).unwrap_or_else(|| "medium".to_owned()),
        style: border_shorthand_style(value).unwrap_or_else(|| "none".to_owned()),
        color: border_shorthand_color(value).unwrap_or_else(|| "currentcolor".to_owned()),
    }
}

fn serialize_border_edge_component_entries(
    entries: &[CssStyleEntry],
) -> Option<Vec<CssStyleEntry>> {
    for (shorthand, longhands) in [
        (
            "border-width",
            [
                "border-top-width",
                "border-right-width",
                "border-bottom-width",
                "border-left-width",
            ],
        ),
        (
            "border-style",
            [
                "border-top-style",
                "border-right-style",
                "border-bottom-style",
                "border-left-style",
            ],
        ),
        (
            "border-color",
            [
                "border-top-color",
                "border-right-color",
                "border-bottom-color",
                "border-left-color",
            ],
        ),
    ] {
        if let Some(serialized) =
            serialize_border_edge_component_entry(entries, shorthand, longhands)
        {
            return Some(serialized);
        }
    }
    None
}

fn serialize_border_edge_component_entry(
    entries: &[CssStyleEntry],
    shorthand: &str,
    longhands: [&str; 4],
) -> Option<Vec<CssStyleEntry>> {
    let mut indexes = Vec::with_capacity(4);
    let mut values = Vec::with_capacity(4);
    let mut priority = None;
    for longhand in longhands {
        let (index, entry) = indexed_entry(entries, longhand)?;
        if priority.is_some_and(|current| current != entry.priority) {
            return None;
        }
        priority = Some(entry.priority);
        indexes.push(index);
        values.push(entry.value.clone());
    }
    let min_index = indexes.iter().copied().min()?;
    let max_index = indexes.iter().copied().max()?;
    if entries[min_index..=max_index]
        .iter()
        .any(|entry| !longhands.contains(&entry.name.as_str()))
    {
        return None;
    }
    let priority = priority.unwrap_or(false);
    let replacement = CssStyleEntry {
        name: shorthand.to_owned(),
        value: compress_box_components(&values)?,
        priority,
    };
    Some(replace_indexes(
        entries,
        &[(min_index, replacement)],
        &indexes,
    ))
}

fn serialize_border_side_value(side: &BorderComponents) -> String {
    let mut parts = Vec::new();
    if side.width != "medium" {
        parts.push(side.width.as_str());
    }
    if side.style != "none" {
        parts.push(side.style.as_str());
    }
    if side.color != "currentcolor" {
        parts.push(side.color.as_str());
    }
    parts.join(" ")
}

fn replace_indexes(
    entries: &[CssStyleEntry],
    replacements: &[(usize, CssStyleEntry)],
    consumed: &[usize],
) -> Vec<CssStyleEntry> {
    let mut serialized = Vec::with_capacity(entries.len() + replacements.len());
    for (index, entry) in entries.iter().enumerate() {
        for (_, replacement) in replacements
            .iter()
            .filter(|(replacement_index, _)| *replacement_index == index)
        {
            serialized.push(replacement.clone());
        }
        if !consumed.contains(&index) {
            serialized.push(entry.clone());
        }
    }
    serialized
}

fn serialize_outline_shorthand_entries(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    serialize_fixed_shorthand_entries(
        entries,
        "outline",
        &["outline-color", "outline-style", "outline-width"],
        |values| format!("{} {} {}", values[0], values[1], values[2]),
    )
}

fn serialize_text_decoration_shorthand_entries(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    serialize_fixed_shorthand_entries(
        entries,
        "text-decoration",
        &[
            "text-decoration-line",
            "text-decoration-thickness",
            "text-decoration-style",
            "text-decoration-color",
        ],
        |values| {
            serialize_text_decoration_shorthand_value(
                &values[0], &values[1], &values[2], &values[3],
            )
        },
    )
}

fn serialize_text_decoration_shorthand_value(
    line: &str,
    thickness: &str,
    style: &str,
    color: &str,
) -> String {
    let line = text_decoration_component_or_initial(line, "none");
    let thickness = text_decoration_component_or_initial(thickness, "auto");
    let style = text_decoration_component_or_initial(style, "solid");
    let color = text_decoration_component_or_initial(color, "currentcolor");
    let defaults =
        line == "none" && thickness == "auto" && style == "solid" && color == "currentcolor";

    let mut values = Vec::new();
    if defaults || line != "none" {
        values.push(line);
    }
    if thickness != "auto" {
        values.push(thickness);
    }
    if style != "solid" {
        values.push(style);
    }
    if !color.eq_ignore_ascii_case("currentcolor") {
        values.push(color);
    }
    values.join(" ")
}

fn text_decoration_component_or_initial<'a>(value: &'a str, initial: &'static str) -> &'a str {
    if value.is_empty() { initial } else { value }
}

fn serialize_list_style_shorthand_entries(entries: &[CssStyleEntry]) -> Vec<CssStyleEntry> {
    serialize_fixed_shorthand_entries(
        entries,
        "list-style",
        &["list-style-position", "list-style-type", "list-style-image"],
        |values| {
            let mut parts = Vec::new();
            if !values[0].eq_ignore_ascii_case("outside") {
                parts.push(values[0].as_str());
            }
            if !values[1].eq_ignore_ascii_case("disc") {
                parts.push(values[1].as_str());
            }
            if !values[2].eq_ignore_ascii_case("none") {
                parts.push(values[2].as_str());
            }
            if parts.is_empty() {
                "outside disc".to_owned()
            } else {
                parts.join(" ")
            }
        },
    )
}

fn serialize_fixed_shorthand_entries(
    entries: &[CssStyleEntry],
    shorthand: &str,
    longhands: &[&str],
    value: impl Fn(&[String]) -> String,
) -> Vec<CssStyleEntry> {
    let mut serialized = Vec::with_capacity(entries.len());
    let mut consumed = vec![false; entries.len()];
    for (index, entry) in entries.iter().enumerate() {
        if consumed[index] {
            continue;
        }
        if longhands.contains(&entry.name.as_str())
            && let Some((replacement, indexes)) =
                collect_fixed_shorthand_entry(entries, index, shorthand, longhands, &value)
        {
            for index in indexes {
                consumed[index] = true;
            }
            serialized.push(replacement);
            continue;
        }
        serialized.push(entry.clone());
    }
    serialized
}

fn collect_fixed_shorthand_entry(
    entries: &[CssStyleEntry],
    first_index: usize,
    shorthand: &str,
    longhands: &[&str],
    value: &impl Fn(&[String]) -> String,
) -> Option<(CssStyleEntry, Vec<usize>)> {
    let mut indexes = Vec::with_capacity(longhands.len());
    let mut values = Vec::with_capacity(longhands.len());
    let mut priority = None;
    for longhand in longhands {
        let (index, longhand_entry) = entries
            .iter()
            .enumerate()
            .find(|(_, entry)| entry.name == *longhand)?;
        if index < first_index || priority.is_some_and(|current| current != longhand_entry.priority)
        {
            return None;
        }
        priority = Some(longhand_entry.priority);
        indexes.push(index);
        values.push(longhand_entry.value.clone());
    }
    let min_index = indexes.iter().copied().min()?;
    let max_index = indexes.iter().copied().max()?;
    if entries[min_index..=max_index]
        .iter()
        .any(|entry| !longhands.contains(&entry.name.as_str()))
    {
        return None;
    }
    let shorthand_value = if values.iter().any(|value| css_wide_keyword(value).is_some()) {
        let first = values.first()?;
        if !values.iter().all(|value| value == first) {
            return None;
        }
        first.clone()
    } else {
        value(&values)
    };
    Some((
        CssStyleEntry {
            name: shorthand.to_owned(),
            value: shorthand_value,
            priority: priority.unwrap_or(false),
        },
        indexes,
    ))
}
