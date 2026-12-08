const LIGHTWEIGHT_STYLE_PROPERTIES: &[&str] = &[
    "accent-color",
    "all",
    "align-content",
    "align-items",
    "align-self",
    "alignment-baseline",
    "aspect-ratio",
    "baseline-shift",
    "animation",
    "animation-delay",
    "animation-direction",
    "animation-duration",
    "animation-fill-mode",
    "animation-iteration-count",
    "animation-name",
    "animation-play-state",
    "animation-range",
    "animation-range-end",
    "animation-range-start",
    "animation-timeline",
    "animation-timing-function",
    "appearance",
    "backface-visibility",
    "background",
    "background-attachment",
    "background-blend-mode",
    "background-clip",
    "background-color",
    "background-image",
    "background-origin",
    "background-position",
    "background-repeat",
    "background-size",
    "baseline-source",
    "block-size",
    "bookmark-level",
    "bookmark-state",
    "border",
    "border-block-end-color",
    "border-block-start-color",
    "border-bottom",
    "border-bottom-color",
    "border-bottom-left-radius",
    "border-bottom-right-radius",
    "border-bottom-style",
    "border-bottom-width",
    "border-collapse",
    "border-color",
    "border-image",
    "border-image-outset",
    "border-image-repeat",
    "border-image-slice",
    "border-image-source",
    "border-image-width",
    "border-inline-end-color",
    "border-inline-start-color",
    "border-left",
    "border-left-color",
    "border-left-style",
    "border-left-width",
    "border-radius",
    "border-right",
    "border-right-color",
    "border-right-style",
    "border-right-width",
    "border-spacing",
    "border-style",
    "border-top",
    "border-top-color",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-top-style",
    "border-top-width",
    "border-width",
    "bottom",
    "box-shadow",
    "box-sizing",
    "caption-side",
    "caret-color",
    "clear",
    "clip",
    "clip-path",
    "color",
    "color-scheme",
    "column-gap",
    "column-rule-width",
    "column-span",
    "column-width",
    "container",
    "container-name",
    "container-type",
    "content",
    "content-visibility",
    "cursor",
    "direction",
    "display",
    "empty-cells",
    "filter",
    "flex",
    "flex-basis",
    "flex-direction",
    "flex-flow",
    "flex-grow",
    "flex-shrink",
    "flex-wrap",
    "float",
    "font",
    "font-family",
    "font-kerning",
    "font-size",
    "font-style",
    "font-variant",
    "font-variant-alternates",
    "font-variant-caps",
    "font-variant-east-asian",
    "font-variant-emoji",
    "font-variant-ligatures",
    "font-variant-numeric",
    "font-variant-position",
    "font-weight",
    "forced-color-adjust",
    "gap",
    "grid-column",
    "grid-column-end",
    "grid-column-start",
    "height",
    "inset",
    "isolation",
    "justify-content",
    "justify-self",
    "left",
    "letter-spacing",
    "line-height",
    "link-parameters",
    "list-style",
    "list-style-image",
    "list-style-position",
    "list-style-type",
    "margin",
    "margin-block",
    "margin-block-end",
    "margin-block-start",
    "margin-bottom",
    "margin-inline",
    "margin-inline-end",
    "margin-inline-start",
    "margin-left",
    "margin-right",
    "margin-top",
    "mask",
    "mask-clip",
    "mask-composite",
    "mask-image",
    "mask-mode",
    "mask-origin",
    "mask-position",
    "mask-repeat",
    "mask-size",
    "max-height",
    "max-width",
    "min-height",
    "min-width",
    "mix-blend-mode",
    "object-position",
    "opacity",
    "order",
    "orphans",
    "overscroll-behavior",
    "overscroll-behavior-block",
    "overscroll-behavior-inline",
    "overscroll-behavior-x",
    "overscroll-behavior-y",
    "overflow",
    "overflow-x",
    "overflow-y",
    "outline",
    "outline-color",
    "outline-style",
    "outline-width",
    "padding",
    "padding-bottom",
    "padding-block-end",
    "padding-block-start",
    "padding-inline-end",
    "padding-inline-start",
    "padding-left",
    "padding-right",
    "padding-top",
    "page-break-after",
    "page-break-before",
    "page-break-inside",
    "perspective",
    "perspective-origin",
    "place-content",
    "pointer-events",
    "position",
    "print-color-adjust",
    "quotes",
    "reading-flow",
    "reading-order",
    "right",
    "rotate",
    "row-gap",
    "scale",
    "scroll-margin-top",
    "scroll-padding-bottom",
    "scroll-snap-align",
    "scrollbar-color",
    "scrollbar-width",
    "shape-margin",
    "table-layout",
    "text-align",
    "text-decoration",
    "text-decoration-color",
    "text-decoration-fill",
    "text-decoration-inset",
    "text-decoration-line",
    "text-decoration-skip-ink",
    "text-decoration-skip-spaces",
    "text-decoration-stroke",
    "text-decoration-style",
    "text-decoration-thickness",
    "text-emphasis",
    "text-emphasis-color",
    "text-emphasis-position",
    "text-emphasis-style",
    "text-indent",
    "text-shadow",
    "text-size-adjust",
    "text-transform",
    "text-underline-offset",
    "text-underline-position",
    "tab-size",
    "top",
    "touch-action",
    "transform",
    "transform-origin",
    "transform-style",
    "transition",
    "transition-behavior",
    "transition-delay",
    "transition-duration",
    "transition-property",
    "transition-timing-function",
    "unicode-bidi",
    "user-select",
    "visibility",
    "widows",
    "will-change",
    "zoom",
    "-webkit-text-fill-color",
    "-webkit-text-stroke",
    "-webkit-text-stroke-color",
    "-webkit-text-stroke-width",
    "white-space",
    "width",
    "z-index",
    "word-spacing",
    "writing-mode",
];
const CSS_STYLE_DECLARATION_PROPERTY_ALIASES: &[&str] = &["color-adjust"];
const CSS_STYLE_DECLARATION_WEBKIT_ALIASES: &[&str] = &[
    "webkitAlignContent",
    "webkitAlignItems",
    "webkitAlignSelf",
    "webkitAnimation",
    "webkitAnimationDelay",
    "webkitAnimationDirection",
    "webkitAnimationDuration",
    "webkitAnimationFillMode",
    "webkitAnimationIterationCount",
    "webkitAnimationName",
    "webkitAnimationPlayState",
    "webkitAnimationTimingFunction",
    "webkitAppearance",
    "webkitBackfaceVisibility",
    "WebKitBackgroundClip",
    "webkitBackgroundOrigin",
    "webkitBackgroundSize",
    "webkitBorderBottomLeftRadius",
    "webkitBorderBottomRightRadius",
    "webkitBorderRadius",
    "webkitBorderTopLeftRadius",
    "webkitBorderTopRightRadius",
    "webkitBoxShadow",
    "webkitBoxSizing",
    "webkitFilter",
    "webkitFlex",
    "webkitFlexBasis",
    "webkitFlexDirection",
    "webkitFlexFlow",
    "webkitFlexGrow",
    "webkitFlexShrink",
    "webkitFlexWrap",
    "webkitJustifyContent",
    "webkitMask",
    "webkitMaskBoxImage",
    "webkitMaskBoxImageOutset",
    "webkitMaskBoxImageRepeat",
    "webkitMaskBoxImageSlice",
    "webkitMaskBoxImageSource",
    "webkitMaskBoxImageWidth",
    "webkitMaskClip",
    "webkitMaskComposite",
    "webkitMaskImage",
    "webkitMaskOrigin",
    "webkitMaskPosition",
    "webkitMaskRepeat",
    "webkitMaskSize",
    "webkitOrder",
    "webkitPerspective",
    "webkitPerspectiveOrigin",
    "webkitTransform",
    "webkitTransformOrigin",
    "webkitTransformStyle",
    "webkitTransition",
    "webkitTransitionDelay",
    "webkitTransitionDuration",
    "webkitTransitionProperty",
    "webkitTransitionTimingFunction",
    "webkitUserSelect",
];

static CSS_STYLE_DECLARATION_EXPOSED_PROPERTY_NAMES: LazyLock<HashSet<String>> =
    LazyLock::new(|| {
        let mut names = HashSet::new();
        for name in CHROMIUM_STYLE_NAMES {
            names.insert((*name).to_owned());
            let property = canonical_style_property_identifier(name);
            names.insert(property.clone());
            if let Some(prefixed) = webkit_css_property_name_for_alias(name) {
                names.insert(prefixed);
                if let Some(suffix) = name.strip_prefix("webkit") { names.insert(format!("Webkit{suffix}")); }
            }
        }
        names
    });

static CSS_STYLE_DECLARATION_STANDARD_PROPERTY_NAMES: LazyLock<Vec<&'static str>> =
    LazyLock::new(|| {
        crate::style_engine::ensure_stylo_browser_compat_prefs();
        let mut names = Vec::from(LIGHTWEIGHT_STYLE_PROPERTIES);
        let mut seen = names.iter().copied().collect::<HashSet<_>>();
        for name in moli_css_parse::stylo_enabled_style_rule_property_names() {
            if crate::css_style::stylo_property_is_chromium_exposed(name) && seen.insert(name) {
                names.push(name);
            }
        }
        names
    });

/// 检查Chromium声明中的CSS字段及规范别名；property为原始字段或CSS名称，返回是否支持，无异常；哈希表保证热路径O(1)。
pub(crate) fn css_style_declaration_exposes_property_name(property: &str) -> bool {
    CSS_STYLE_DECLARATION_EXPOSED_PROPERTY_NAMES.contains(property)
}

pub(crate) fn css_style_declaration_standard_property_names() -> &'static [&'static str] {
    &CSS_STYLE_DECLARATION_STANDARD_PROPERTY_NAMES
}

fn for_each_css_style_declaration_exposed_property_name(visit: &mut impl FnMut(&str)) {
    let mut seen = HashSet::new();
    for name in css_style_declaration_standard_property_names() {
        for_each_css_property_accessor_name(name, &mut |name| {
            if seen.insert(name.to_owned()) {
                visit(name);
            }
        });
    }
    for_each_css_style_declaration_compat_alias_name_with_seen(&mut seen, visit);
}

fn for_each_css_style_declaration_compat_alias_name(visit: &mut impl FnMut(&str)) {
    let mut seen = HashSet::new();
    for_each_css_style_declaration_compat_alias_name_with_seen(&mut seen, visit);
}

fn for_each_css_style_declaration_compat_alias_name_with_seen(
    seen: &mut HashSet<String>,
    visit: &mut impl FnMut(&str),
) {
    for name in CSS_STYLE_DECLARATION_PROPERTY_ALIASES {
        for_each_css_property_accessor_name(name, &mut |name| {
            if seen.insert(name.to_owned()) {
                visit(name);
            }
        });
    }
    for alias in CSS_STYLE_DECLARATION_WEBKIT_ALIASES {
        if seen.insert((*alias).to_owned()) {
            visit(alias);
        }
        if let Some(property_name) = webkit_css_property_name_for_alias(alias) {
            for_each_css_property_accessor_name(&property_name, &mut |name| {
                if seen.insert(name.to_owned()) {
                    visit(name);
                }
            });
        }
    }
}

fn for_each_css_property_accessor_name(css_property_name: &str, visit: &mut impl FnMut(&str)) {
    visit(css_property_name);
    if let Some(camel_name) = camel_case_style_property_name(css_property_name)
        && camel_name != css_property_name
    {
        visit(&camel_name);
    }
    if let Some(webkit_name) = webkit_cased_style_property_name(css_property_name) {
        visit(&webkit_name);
    }
}

fn webkit_cased_style_property_name(property: &str) -> Option<String> {
    let suffix = property.strip_prefix("-webkit-")?;
    let camel = camel_case_style_property_name(suffix)?;
    Some(format!("webkit{}", uppercase_ascii_head(&camel)))
}

fn webkit_css_property_name_for_alias(alias: &str) -> Option<String> {
    for prefix in ["WebKit", "Webkit", "webkit"] {
        let Some(rest) = alias.strip_prefix(prefix) else {
            continue;
        };
        if rest
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_uppercase())
        {
            return Some(format!(
                "-webkit-{}",
                moli_css_parse::camel_to_kebab(&lowercase_ascii_head(rest))
            ));
        }
    }
    None
}

fn uppercase_ascii_head(input: &str) -> String {
    let mut chars = input.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = String::new();
    out.push(first.to_ascii_uppercase());
    out.extend(chars);
    out
}

fn lowercase_ascii_head(input: &str) -> String {
    let mut chars = input.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = String::new();
    out.push(first.to_ascii_lowercase());
    out.extend(chars);
    out
}

fn all_shorthand_applies_to(property: &str) -> bool {
    !property.starts_with("--")
        && !matches!(property, "all" | "direction" | "unicode-bidi")
        && css_style_declaration_standard_property_names().contains(&property)
}

fn css_wide_keyword(value: &str) -> Option<String> {
    let lowered = value.trim().to_ascii_lowercase();
    matches!(
        lowered.as_str(),
        "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule"
    )
    .then_some(lowered)
}

