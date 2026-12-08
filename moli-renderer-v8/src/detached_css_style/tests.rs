#[cfg(test)]
mod tests {
    use super::*;

    /// 校验生产元数据及别名边界；无参数/返回值，失败即回归错误，避免用Stylo全部字段推导Chromium公开名称。
    #[test]
    fn css_style_declaration_exposed_name_registry_matches_chromium_metadata() {
        assert!(CHROMIUM_STYLE_NAMES.windows(2).all(|pair| pair[0] < pair[1]));
        for name in CHROMIUM_STYLE_NAMES { assert!(css_style_declaration_exposes_property_name(name)); }
        for name in ["accentColor", "accent-color", "webkitTransform", "WebkitTransform", "-webkit-transform", "additiveSymbols"] { assert!(css_style_declaration_exposes_property_name(name)); }
        for name in ["notAProperty", "FontSize", "font_size", "-moz-window-opacity"] { assert!(!css_style_declaration_exposes_property_name(name)); }
    }

    #[test]
    fn css_style_declaration_exposes_standard_mask_longhands() {
        for property in [
            "mask-clip",
            "mask-composite",
            "mask-image",
            "mask-mode",
            "mask-origin",
            "mask-position",
            "mask-repeat",
            "mask-size",
        ] {
            assert!(css_style_declaration_exposes_property_name(property));
            let camel = camel_case_style_property_name(property).unwrap();
            assert!(css_style_declaration_exposes_property_name(&camel));
        }

        for property in ["mask-position-x", "mask-position-y"] {
            assert!(!css_style_declaration_exposes_property_name(property));
            let prefixed = format!("-webkit-{property}");
            assert!(css_style_declaration_exposes_property_name(&prefixed));
            let camel = webkit_cased_style_property_name(&prefixed).unwrap();
            assert!(css_style_declaration_exposes_property_name(&camel));
        }
    }

    #[test]
    fn stylo_property_exposure_matches_chromium_for_former_gecko_gates() {
        for property in crate::chromium_property_surface::FORMER_GECKO_GATED_SUPPORTED_PROPERTIES {
            assert!(
                css_style_declaration_exposes_property_name(property),
                "Chromium-supported Stylo property should be exposed: {property}"
            );
        }

        for property in crate::chromium_property_surface::GECKO_ONLY_UNSUPPORTED_PROPERTIES {
            assert!(
                !css_style_declaration_exposes_property_name(property),
                "Gecko-only property must stay hidden: {property}"
            );
        }
    }
}
