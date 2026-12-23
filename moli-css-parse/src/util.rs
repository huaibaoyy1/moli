use cssparser::serialize_identifier;

pub fn canonical_style_property_name(property: &str) -> String {
    let property = property.trim();
    if property.starts_with("--") {
        return property.to_owned();
    }
    if property == "cssFloat" {
        return "float".to_owned();
    }
    let lowered = property.to_ascii_lowercase();
    match legacy_property_alias(&lowered) {
        Some(standard) => standard.to_owned(),
        None => lowered,
    }
}

/// 旧属性名在 Chrome 154 中等价的标准名；`name` 须为小写，不是别名时返回 None。
///
/// 名单与 `vendor/stylo-0.20.0/properties/*.toml` 的 `aliases`、`extra_prefixes` 保持一致；
/// `page-break-*` 与 `-webkit-column-break-*` 的取值需要换算，由各自的解析路径处理，不在此列。
/// shortcut: `-webkit-mask*` 与 `-webkit-transform-origin` 仍走 `css_style` 的旧兼容路径，合并进 Stylo 声明时一并移入。
fn legacy_property_alias(name: &str) -> Option<&str> {
    Some(match name {
        "-epub-caption-side" => "caption-side",
        "-epub-text-combine" => "-webkit-text-combine",
        "-epub-text-emphasis" => "text-emphasis",
        "-epub-text-emphasis-color" => "text-emphasis-color",
        "-epub-text-emphasis-style" => "text-emphasis-style",
        "-epub-text-orientation" => "-webkit-text-orientation",
        "-epub-text-transform" => "text-transform",
        "-epub-word-break" => "word-break",
        "-epub-writing-mode" => "-webkit-writing-mode",
        "grid-column-gap" => "column-gap",
        "grid-gap" => "gap",
        "grid-row-gap" => "row-gap",
        "word-wrap" => "overflow-wrap",
        _ => {
            let rest = name.strip_prefix("-webkit-")?;
            match rest {
                "border-after" => "border-block-end",
                "border-after-color" => "border-block-end-color",
                "border-after-style" => "border-block-end-style",
                "border-after-width" => "border-block-end-width",
                "border-before" => "border-block-start",
                "border-before-color" => "border-block-start-color",
                "border-before-style" => "border-block-start-style",
                "border-before-width" => "border-block-start-width",
                "border-end" => "border-inline-end",
                "border-end-color" => "border-inline-end-color",
                "border-end-style" => "border-inline-end-style",
                "border-end-width" => "border-inline-end-width",
                "border-start" => "border-inline-start",
                "border-start-color" => "border-inline-start-color",
                "border-start-style" => "border-inline-start-style",
                "border-start-width" => "border-inline-start-width",
                "logical-height" => "block-size",
                "logical-width" => "inline-size",
                "margin-after" => "margin-block-end",
                "margin-before" => "margin-block-start",
                "margin-end" => "margin-inline-end",
                "margin-start" => "margin-inline-start",
                "max-logical-height" => "max-block-size",
                "max-logical-width" => "max-inline-size",
                "min-logical-height" => "min-block-size",
                "min-logical-width" => "min-inline-size",
                "padding-after" => "padding-block-end",
                "padding-before" => "padding-block-start",
                "padding-end" => "padding-inline-end",
                "padding-start" => "padding-inline-start",
                "align-content" | "align-items" | "align-self" | "animation" | "animation-delay" | "animation-direction" |
                "animation-duration" | "animation-fill-mode" | "animation-iteration-count" | "animation-name" |
                "animation-play-state" | "animation-timing-function" | "appearance" | "backface-visibility" |
                "background-clip" | "background-origin" | "background-size" | "border-bottom-left-radius" |
                "border-bottom-right-radius" | "border-radius" | "border-top-left-radius" | "border-top-right-radius" |
                "box-shadow" | "box-sizing" | "clip-path" | "column-count" | "column-gap" | "column-rule" |
                "column-rule-color" | "column-rule-style" | "column-rule-width" | "column-span" | "column-width" | "columns" |
                "filter" | "flex" | "flex-basis" | "flex-direction" | "flex-flow" | "flex-grow" | "flex-shrink" | "flex-wrap"
                | "font-feature-settings" | "hyphenate-character" | "justify-content" | "opacity" | "order" | "perspective" |
                "perspective-origin" | "print-color-adjust" | "shape-image-threshold" | "shape-margin" | "shape-outside" |
                "text-emphasis" | "text-emphasis-color" | "text-emphasis-position" | "text-emphasis-style" |
                "text-size-adjust" | "transform" | "transform-style" | "transition" | "transition-delay" |
                "transition-duration" | "transition-property" | "transition-timing-function" | "user-select" => rest,
                _ => return None,
            }
        }
    })
}

pub fn is_cssom_custom_property_name(property: &str) -> bool {
    property.starts_with("--") && property.len() > 2 && !property.chars().any(char::is_whitespace)
}

pub fn serialize_style_property_name(property: &str) -> String {
    if !property.starts_with("--") {
        return property.to_owned();
    }
    let mut output = String::new();
    serialize_identifier(property, &mut output).unwrap_or(());
    output
}

pub fn canonical_style_property_identifier(property: &str) -> String {
    let property = property.trim();
    if property.starts_with("--") {
        return property.to_owned();
    }
    if property == "cssFloat" {
        return "float".to_owned();
    }
    for prefix in ["WebKit", "Webkit", "webkit"] {
        if let Some(rest) = property.strip_prefix(prefix)
            && rest
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_uppercase())
        {
            let property = format!("-webkit-{}", camel_to_kebab(&decapitalize_ascii_head(rest)));
            return canonical_style_property_name(&property);
        }
    }
    let lowered = if property.contains('-') {
        property.to_ascii_lowercase()
    } else {
        camel_to_kebab(property).to_ascii_lowercase()
    };
    canonical_style_property_name(&lowered)
}

pub fn camel_case_style_property_name(name: &str) -> Option<String> {
    if name.starts_with("--") {
        return None;
    }
    if name == "float" {
        return Some("cssFloat".to_owned());
    }
    let mut output = String::with_capacity(name.len());
    let mut uppercase_next = false;
    for ch in name.chars() {
        if ch == '-' {
            uppercase_next = true;
            continue;
        }
        if uppercase_next {
            output.push(ch.to_ascii_uppercase());
            uppercase_next = false;
        } else {
            output.push(ch);
        }
    }
    (!output.is_empty()).then_some(output)
}

pub fn decapitalize_ascii_head(input: &str) -> String {
    let mut chars = input.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = String::new();
    out.push(first.to_ascii_lowercase());
    out.extend(chars);
    out
}

pub fn camel_to_kebab(property: &str) -> String {
    let mut out = String::new();
    for ch in property.chars() {
        if ch.is_ascii_uppercase() {
            if !out.is_empty() {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn split_important_priority(value: &str) -> (String, bool) {
    let trimmed = value.trim();
    let lower = trimmed.to_ascii_lowercase();
    let Some(important_start) = lower.rfind("important") else {
        return (trimmed.to_owned(), false);
    };
    if important_start + "important".len() != lower.len() {
        return (trimmed.to_owned(), false);
    }
    let before_important = &trimmed[..important_start];
    let before_important_trimmed = before_important.trim_end();
    if let Some(without_bang) = before_important_trimmed.strip_suffix('!') {
        return (without_bang.trim_end().to_owned(), true);
    }
    (trimmed.to_owned(), false)
}

pub fn unquote_css_string(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.len() >= 2 {
        let bytes = trimmed.as_bytes();
        if (bytes[0] == b'"' && bytes[trimmed.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[trimmed.len() - 1] == b'\'')
        {
            return trimmed[1..trimmed.len() - 1].to_owned();
        }
    }
    trimmed.to_owned()
}

pub fn escape_top_level_semicolons(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut depth = 0usize;
    let mut quote = None;
    let mut escaped = false;
    for ch in value.chars() {
        if escaped {
            output.push(ch);
            escaped = false;
            continue;
        }
        match ch {
            '\\' => {
                output.push(ch);
                escaped = true;
            }
            '"' | '\'' => {
                if quote == Some(ch) {
                    quote = None;
                } else if quote.is_none() {
                    quote = Some(ch);
                }
                output.push(ch);
            }
            '(' if quote.is_none() => {
                depth += 1;
                output.push(ch);
            }
            ')' if quote.is_none() => {
                depth = depth.saturating_sub(1);
                output.push(ch);
            }
            ';' if quote.is_none() && depth == 0 => {
                output.push('\\');
                output.push(ch);
            }
            _ => output.push(ch),
        }
    }
    output
}

pub fn unescape_top_level_semicolons(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    let mut depth = 0usize;
    let mut quote = None;
    let mut escaped = false;
    while let Some(ch) = chars.next() {
        if escaped {
            output.push(ch);
            escaped = false;
            continue;
        }
        match ch {
            '\\' if quote.is_none() && depth == 0 && chars.peek() == Some(&';') => {
                let _ = chars.next();
                output.push(';');
            }
            '\\' => {
                output.push(ch);
                escaped = true;
            }
            '"' | '\'' => {
                if quote == Some(ch) {
                    quote = None;
                } else if quote.is_none() {
                    quote = Some(ch);
                }
                output.push(ch);
            }
            '(' if quote.is_none() => {
                depth += 1;
                output.push(ch);
            }
            ')' if quote.is_none() => {
                depth = depth.saturating_sub(1);
                output.push(ch);
            }
            _ => output.push(ch),
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{
        camel_case_style_property_name, camel_to_kebab, canonical_style_property_identifier,
        decapitalize_ascii_head, escape_top_level_semicolons, is_cssom_custom_property_name,
        serialize_style_property_name, unescape_top_level_semicolons,
    };

    #[test]
    fn semicolon_round_trip() {
        let escaped = escape_top_level_semicolons("Hello; world!");
        assert_eq!(escaped, "Hello\\; world!");
        let back = unescape_top_level_semicolons(&escaped);
        assert_eq!(back, "Hello; world!");
    }

    #[test]
    fn style_property_identifier_matches_renderer_surface() {
        assert_eq!(canonical_style_property_identifier(" cssFloat "), "float");
        assert_eq!(
            canonical_style_property_identifier("backgroundColor"),
            "background-color"
        );
        for (legacy, standard) in [
            ("webkitPrintColorAdjust", "print-color-adjust"),
            ("webkitMarginStart", "margin-inline-start"),
            ("webkitLogicalWidth", "inline-size"),
            ("gridGap", "gap"),
            ("colorAdjust", "color-adjust"),
        ] {
            assert_eq!(canonical_style_property_identifier(legacy), standard);
        }
        assert_eq!(
            canonical_style_property_identifier("WebkitTransition"),
            "transition"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitAlignContent"),
            "align-content"
        );
        assert_eq!(
            canonical_style_property_identifier("-webkit-align-items"),
            "align-items"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitBackgroundSize"),
            "background-size"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitBackfaceVisibility"),
            "backface-visibility"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitBackgroundOrigin"),
            "background-origin"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitBoxShadow"),
            "box-shadow"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitBorderRadius"),
            "border-radius"
        );
        assert_eq!(
            canonical_style_property_identifier("-webkit-border-radius"),
            "border-radius"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitBorderTopLeftRadius"),
            "border-top-left-radius"
        );
        assert_eq!(
            canonical_style_property_identifier("-webkit-border-top-right-radius"),
            "border-top-right-radius"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitBorderBottomRightRadius"),
            "border-bottom-right-radius"
        );
        assert_eq!(
            canonical_style_property_identifier("-webkit-border-bottom-left-radius"),
            "border-bottom-left-radius"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitTransform"),
            "transform"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitFilter"),
            "filter"
        );
        assert_eq!(
            canonical_style_property_identifier("-webkit-filter"),
            "filter"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitPerspective"),
            "perspective"
        );
        assert_eq!(
            canonical_style_property_identifier("-webkit-perspective"),
            "perspective"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitPerspectiveOrigin"),
            "perspective-origin"
        );
        assert_eq!(
            canonical_style_property_identifier("-webkit-perspective-origin"),
            "perspective-origin"
        );
        assert_eq!(
            canonical_style_property_identifier("-Webkit-Box-Sizing"),
            "box-sizing"
        );
        assert_eq!(canonical_style_property_identifier("webkitFlex"), "flex");
        assert_eq!(
            canonical_style_property_identifier("webkitFlexFlow"),
            "flex-flow"
        );
        assert_eq!(
            canonical_style_property_identifier("-webkit-flex-basis"),
            "flex-basis"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitFlexDirection"),
            "flex-direction"
        );
        assert_eq!(
            canonical_style_property_identifier("-webkit-justify-content"),
            "justify-content"
        );
        assert_eq!(canonical_style_property_identifier("webkitOrder"), "order");
        assert_eq!(
            canonical_style_property_identifier("webkitTransitionDuration"),
            "transition-duration"
        );
        assert_eq!(
            canonical_style_property_identifier("-webkit-animation"),
            "animation"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitAnimationTimingFunction"),
            "animation-timing-function"
        );
        assert_eq!(
            canonical_style_property_identifier("webkitTransformStyle"),
            "transform-style"
        );
        assert_eq!(canonical_style_property_identifier("--xY"), "--xY");
    }

    #[test]
    fn style_property_identifier_helpers_convert_names() {
        assert_eq!(
            camel_case_style_property_name("float").as_deref(),
            Some("cssFloat")
        );
        assert_eq!(
            camel_case_style_property_name("-webkit-transition").as_deref(),
            Some("WebkitTransition")
        );
        assert_eq!(camel_case_style_property_name("--custom"), None);
        assert_eq!(camel_to_kebab("WebkitTransition"), "webkit-transition");
        assert_eq!(decapitalize_ascii_head("Transition"), "transition");
        assert_eq!(decapitalize_ascii_head(""), "");
    }

    #[test]
    fn custom_property_names_serialize_as_css_identifiers() {
        assert_eq!(serialize_style_property_name("color"), "color");
        assert_eq!(serialize_style_property_name("--a;b"), r#"--a\;b"#);
        assert_eq!(serialize_style_property_name(r#"--\"#), r#"--\\"#);
        assert_eq!(serialize_style_property_name("--ab"), "--ab");
    }

    #[test]
    fn cssom_custom_property_name_requires_nonempty_suffix_without_whitespace() {
        assert!(is_cssom_custom_property_name("--x"));
        assert!(is_cssom_custom_property_name("---"));
        assert!(is_cssom_custom_property_name("--a;b"));
        assert!(is_cssom_custom_property_name("--\\"));

        assert!(!is_cssom_custom_property_name("--"));
        assert!(!is_cssom_custom_property_name("--x "));
        assert!(!is_cssom_custom_property_name("--x y"));
        assert!(!is_cssom_custom_property_name(" --x"));
    }
}
