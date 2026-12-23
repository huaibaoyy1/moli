#[cfg(test)]
mod tests {
    use super::*;

    fn style_entry(name: &str, value: &str) -> CssStyleEntry {
        CssStyleEntry {
            name: name.to_owned(),
            value: value.to_owned(),
            priority: false,
        }
    }

    #[test]
    fn css_declaration_list_parser_preserves_nested_semicolons() {
        let entries = parse_css_declaration_list(
            r#"color: red; content: "a;b"; background-image: url("data:image/svg+xml;a=b");"#,
        );
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[1].name, "content");
        assert_eq!(entries[1].value, r#""a;b""#);
        assert_eq!(entries[2].value, r#"url("data:image/svg+xml;a=b")"#);
    }

    #[test]
    fn css_style_serializer_escapes_set_property_semicolons_for_reparse() {
        let serialized = serialize_css_style_entries(&[CssStyleEntry {
            name: "cont".to_owned(),
            value: "Hello; world!".to_owned(),
            priority: false,
        }]);
        let entries = parse_css_declaration_list(&serialized);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "cont");
        assert_eq!(entries[0].value, "Hello; world!");
    }

    #[test]
    fn css_declaration_list_parser_handles_priority_and_invalid_blocks() {
        let entries = parse_css_declaration_list(
            "display: block !important; broken { color: red; } width: 10px;",
        );
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "display");
        assert_eq!(entries[0].value, "block");
        assert!(entries[0].priority);
    }

    #[test]
    fn canonical_longhand_fast_path_preserves_css_priority_and_identifier_matching() {
        let raw = r#"
            CONTENT-VISIBILITY: auto !important;
            content\2d visibility: visible;
            content-visibility: hidden;
        "#;
        assert_eq!(
            css_declaration_list_canonical_longhand_value(raw, "content-visibility").as_deref(),
            Some("auto")
        );

        let state = CssInlineStyleDeclarationState {
            entries: vec![
                CssStyleEntry {
                    name: "content-visibility".to_owned(),
                    value: "hidden".to_owned(),
                    priority: true,
                },
                CssStyleEntry {
                    name: "content-visibility".to_owned(),
                    value: "visible".to_owned(),
                    priority: false,
                },
            ],
            ..Default::default()
        };
        assert_eq!(
            state.canonical_longhand_value("content-visibility"),
            Some("hidden")
        );
    }

    #[test]
    fn css_declaration_list_parser_normalizes_zero_lengths_for_cssom() {
        let entries = parse_css_declaration_list("width:0; height: 0; top: 0; left: 0;");
        assert_eq!(
            serialize_css_style_entries(&entries),
            "width: 0px; height: 0px; top: 0px; left: 0px;"
        );
    }

    #[test]
    fn css_declaration_value_normalization_stays_renderer_local() {
        assert_eq!(
            normalize_cssom_declaration_value("width", "0").as_deref(),
            Some("0px")
        );
        assert_eq!(
            normalize_cssom_declaration_value("top", " -0 ").as_deref(),
            Some("0px")
        );
        assert_eq!(
            normalize_cssom_declaration_value("flex", "0").as_deref(),
            Some("0px")
        );
        assert_eq!(normalize_cssom_declaration_value("color", "0"), None);
    }

    #[test]
    fn flex_cssom_value_normalization_stays_renderer_local() {
        assert_eq!(
            normalize_cssom_flex_shorthand_value("0").as_deref(),
            Some("0px")
        );
        assert_eq!(
            normalize_cssom_flex_shorthand_value("initial").as_deref(),
            Some("initial")
        );
        assert_eq!(
            normalize_cssom_flex_basis_value("0").as_deref(),
            Some("0px")
        );
    }

    #[test]
    fn box_shorthand_component_split_stays_renderer_local() {
        assert_eq!(
            box_shorthand_value_components("calc(10px + 5px) var(--gap, 1px 2px)"),
            Some(vec![
                "calc(10px + 5px)".to_owned(),
                "var(--gap, 1px 2px)".to_owned(),
            ])
        );
        assert_eq!(
            box_shorthand_value_components("1px 2px 3px 4px"),
            Some(vec![
                "1px".to_owned(),
                "2px".to_owned(),
                "3px".to_owned(),
                "4px".to_owned(),
            ])
        );
        assert_eq!(
            box_shorthand_value_components("url(http://localhost/) -0px"),
            Some(vec![
                r#"url("http://localhost/")"#.to_owned(),
                "0px".to_owned(),
            ])
        );
        assert_eq!(
            box_shorthand_value_components("env( test 0 1 , green) 1px"),
            Some(vec!["env(test 0 1, green)".to_owned(), "1px".to_owned()])
        );
        assert_eq!(box_shorthand_value_components("env(test -1, green)"), None);
    }

    #[test]
    fn css_style_serializer_preserves_unresolved_box_shorthand_projection() {
        let entries = [
            style_entry("margin", "var(--prop)"),
            style_entry("margin-top", "10px"),
        ];
        assert_eq!(
            serialize_css_style_entries(&entries),
            "margin-right: ; margin-bottom: ; margin-left: ; margin-top: 10px;"
        );

        let entries = [
            style_entry("border-width", "var(--width)"),
            style_entry("border-left-width", "3px"),
        ];
        assert_eq!(
            serialize_css_style_entries(&entries),
            "border-top-width: ; border-right-width: ; border-bottom-width: ; border-left-width: 3px;"
        );
    }

    #[test]
    fn comma_separated_component_split_stays_renderer_local() {
        assert_eq!(
            top_level_comma_separated_component_values(
                "1px 1px menutext, 2px 2px linktext, inset var(--shadow, 1px, 2px)"
            ),
            Some(vec![
                "1px 1px menutext".to_owned(),
                "2px 2px linktext".to_owned(),
                "inset var(--shadow, 1px, 2px)".to_owned(),
            ])
        );
        assert_eq!(
            top_level_comma_separated_component_values(
                " url(http://localhost/) , env( test 0 1 , green) "
            ),
            Some(vec![
                r#"url("http://localhost/")"#.to_owned(),
                "env(test 0 1, green)".to_owned(),
            ])
        );
        assert_eq!(top_level_comma_separated_component_values("1px,"), None);
        assert_eq!(
            top_level_comma_separated_component_values("env(test -1, green)"),
            None
        );
    }

    #[test]
    fn slash_spaced_component_serialization_stays_renderer_local() {
        assert_eq!(
            normalize_cssom_component_value_serialization_with_spaced_slash("10px/1 Ahem")
                .as_deref(),
            Some("10px / 1 Ahem")
        );
        assert_eq!(
            normalize_cssom_component_value_serialization_with_spaced_slash(
                "italic  small-caps  bold  16px /2 \"A B\", serif",
            )
            .as_deref(),
            Some("italic small-caps bold 16px / 2 \"A B\", serif")
        );
        assert_eq!(
            normalize_cssom_component_value_serialization_with_spaced_slash(
                "var(--font/size) / var(--line/height) Ahem",
            )
            .as_deref(),
            Some("var(--font/size) / var(--line/height) Ahem")
        );
        assert_eq!(
            normalize_cssom_component_value_serialization_with_spaced_slash(
                "env( test 0 1 , green)/url(http://localhost/)",
            )
            .as_deref(),
            Some(r#"env(test 0 1, green) / url("http://localhost/")"#)
        );
        assert_eq!(
            normalize_cssom_component_value_serialization_with_spaced_slash("env(test -1, green)"),
            None
        );
    }

    #[test]
    fn background_shorthand_color_projection_stays_renderer_local() {
        assert_eq!(
            background_shorthand_color("url(bg.png) no-repeat green").as_deref(),
            Some("green")
        );
        assert_eq!(
            background_shorthand_color("linear-gradient(red, blue) #0f0").as_deref(),
            Some("#0f0")
        );
        assert_eq!(
            background_shorthand_color("left / cover rgb(1, 2, 3)").as_deref(),
            Some("rgb(1, 2, 3)")
        );
        assert_eq!(background_shorthand_color("url(bg.png) no-repeat"), None);
    }

    #[test]
    fn border_shorthand_component_projection_stays_renderer_local() {
        assert_eq!(
            border_shorthand_width("5px solid red").as_deref(),
            Some("5px")
        );
        assert_eq!(
            border_shorthand_width("solid thick red").as_deref(),
            Some("thick")
        );
        assert_eq!(border_shorthand_width("solid red").as_deref(), None);

        assert_eq!(
            border_shorthand_color("1px solid Menu").as_deref(),
            Some("Menu")
        );
        assert_eq!(
            border_shorthand_color("solid rgb(1, 2, 3)").as_deref(),
            Some("rgb(1, 2, 3)")
        );

        assert_eq!(
            border_shorthand_style("1px solid red").as_deref(),
            Some("solid")
        );
        assert_eq!(border_shorthand_style("DOTTED").as_deref(), Some("dotted"));
        assert_eq!(border_shorthand_style("1px red").as_deref(), None);
    }

    #[test]
    fn system_color_approximation_uses_shared_headless_palette() {
        assert!(ident_is_system_color("MenuText"));
        assert!(ident_is_system_color("visitedtext"));
        assert!(!ident_is_system_color("NotMenuText"));
        assert_eq!(system_color_css_text("MenuText").as_deref(), Some("rgb(0, 0, 0)"));
        assert_eq!(system_color_css_text("Highlight").as_deref(), Some("rgba(0, 65, 198, 0.8)"));
        assert_eq!(system_color_css_text("NotMenuText"), None);
    }

    #[test]
    fn mixed_pdb_block_serialization_handles_interleaved_side_entries() {
        let entries = vec![
            style_entry("width", "0"),
            style_entry("-webkit-transform-origin", "20px 30px"),
            style_entry("height", "0"),
        ];
        let side_entries = vec![style_entry("-webkit-transform-origin", "20px 30px")];
        let block = moli_css_parse::parse_declaration_block("width: 0; height: 0;");

        assert_eq!(
            serialize_css_style_entries_with_pdb_block(&entries, &side_entries, &block).as_deref(),
            Some("width: 0px; -webkit-transform-origin: 20px 30px; height: 0px;")
        );
    }

    #[test]
    fn mixed_pdb_block_serialization_uses_stylo_active_entries_across_side_entries() {
        let entries = vec![
            style_entry("color", "red"),
            style_entry("-webkit-transform-origin", "20px 30px"),
            style_entry("color", "blue"),
        ];
        let side_entries = vec![style_entry("-webkit-transform-origin", "20px 30px")];
        let block = moli_css_parse::parse_declaration_block("color: red; color: blue;");

        assert_eq!(
            serialize_css_style_entries_with_pdb_block(&entries, &side_entries, &block).as_deref(),
            Some("-webkit-transform-origin: 20px 30px; color: blue;")
        );
    }

    #[test]
    fn mixed_pdb_block_serialization_uses_cssom_mutation_projection() {
        crate::style_engine::ensure_stylo_browser_compat_prefs();
        let mut block = moli_css_parse::CssDeclarationBlock::default();
        block.set_property_with_projection("link-parameters", "param(--a", false);
        block.set_property_with_projection("display", "block", false);
        let entries = vec![
            style_entry("link-parameters", "param(--a"),
            style_entry("-webkit-transform-origin", "20px 30px"),
            style_entry("display", "block"),
        ];
        let side_entries = vec![style_entry("-webkit-transform-origin", "20px 30px")];

        assert_eq!(
            serialize_css_style_entries_with_pdb_block(&entries, &side_entries, &block).as_deref(),
            Some(
                "link-parameters: param(--a); -webkit-transform-origin: 20px 30px; display: block;"
            )
        );
    }

    #[test]
    fn mixed_pdb_block_serialization_replays_pdb_runs_through_cssom_mutation() {
        let mut opacity = style_entry("opacity", "0.5");
        opacity.priority = true;
        let entries = vec![
            style_entry("width", "0"),
            style_entry("-webkit-transform-origin", "20px 30px"),
            opacity,
        ];
        let side_entries = vec![style_entry("-webkit-transform-origin", "20px 30px")];
        let block = moli_css_parse::parse_declaration_block("width: 0; opacity: 0.5 !important;");

        assert_eq!(
            serialize_css_style_entries_with_pdb_block(&entries, &side_entries, &block).as_deref(),
            Some("width: 0px; -webkit-transform-origin: 20px 30px; opacity: 0.5 !important;")
        );
    }

    #[test]
    fn mixed_pdb_block_serialization_projects_border_side_longhands() {
        let mut border_top_width = style_entry("border-top-width", "4px");
        border_top_width.priority = true;
        let mut border_top_style = style_entry("border-top-style", "dashed");
        border_top_style.priority = true;
        let mut border_top_color = style_entry("border-top-color", "green");
        border_top_color.priority = true;
        let entries = vec![
            style_entry("--token", "value"),
            style_entry("-webkit-transform-origin", "20px 30px"),
            border_top_width,
            border_top_style,
            border_top_color,
        ];
        let side_entries = vec![style_entry("-webkit-transform-origin", "20px 30px")];
        let mut block = moli_css_parse::CssDeclarationBlock::default();
        block.set_property_with_projection("--token", "value", false);
        block.set_property_with_projection("border-top", "4px dashed green", true);

        let css_text = serialize_css_style_entries_with_pdb_block(&entries, &side_entries, &block)
            .expect("mixed PDB state should serialize");
        assert!(css_text.contains("--token: value;"), "{css_text}");
        assert!(
            css_text.contains("-webkit-transform-origin: 20px 30px;"),
            "{css_text}"
        );
        assert!(
            css_text.contains("border-top: 4px dashed green !important;"),
            "{css_text}"
        );
    }

    #[test]
    fn mixed_inline_state_property_names_use_stored_pdb_active_entries() {
        let state = CssInlineStyleDeclarationState {
            block: moli_css_parse::parse_declaration_block("display: block; display: flex;"),
            entries: vec![
                style_entry("display", "block"),
                style_entry("-webkit-transform-origin", "20px 30px"),
                style_entry("display", "flex"),
            ],
            side_entries: vec![style_entry("-webkit-transform-origin", "20px 30px")],
        };

        assert_eq!(
            state
                .entries()
                .into_iter()
                .map(|entry| (entry.name, entry.value))
                .collect::<Vec<_>>(),
            [
                (
                    "-webkit-transform-origin".to_owned(),
                    "20px 30px".to_owned()
                ),
                ("display".to_owned(), "flex".to_owned())
            ]
        );
        assert_eq!(
            state.property_names(),
            ["-webkit-transform-origin", "display"]
        );
        assert_eq!(
            state.css_text(),
            "-webkit-transform-origin: 20px 30px; display: flex;"
        );
    }

    #[test]
    fn mixed_inline_state_property_names_preserve_side_entry_positions() {
        let state = CssInlineStyleDeclarationState {
            block: moli_css_parse::parse_declaration_block("width: 0; height: 0;"),
            entries: vec![
                style_entry("width", "0"),
                style_entry("-webkit-transform-origin", "20px 30px"),
                style_entry("height", "0"),
            ],
            side_entries: vec![style_entry("-webkit-transform-origin", "20px 30px")],
        };

        assert_eq!(
            state
                .entries()
                .into_iter()
                .map(|entry| (entry.name, entry.value))
                .collect::<Vec<_>>(),
            [
                ("width".to_owned(), "0px".to_owned()),
                (
                    "-webkit-transform-origin".to_owned(),
                    "20px 30px".to_owned()
                ),
                ("height".to_owned(), "0px".to_owned())
            ]
        );
        assert_eq!(
            state.property_names(),
            ["width", "-webkit-transform-origin", "height"]
        );
        assert_eq!(
            state.css_text(),
            "width: 0px; -webkit-transform-origin: 20px 30px; height: 0px;"
        );
    }

    #[test]
    fn mixed_inline_state_entries_include_pdb_block_after_custom_property_projection() {
        let state = CssInlineStyleDeclarationState {
            block: moli_css_parse::parse_declaration_block(
                "transition: display 3s ease-in-out 1s allow-discrete, opacity !important; --token: value;",
            ),
            entries: vec![
                style_entry("--token", "value"),
                style_entry("-webkit-transform-origin", "20px 30px"),
            ],
            side_entries: vec![style_entry("-webkit-transform-origin", "20px 30px")],
        };

        let entries = state
            .entries()
            .into_iter()
            .map(|entry| (entry.name, entry.value, entry.priority))
            .collect::<Vec<_>>();
        assert!(
            entries
                .iter()
                .any(|(name, value, priority)| name == "transition-property"
                    && value == "display, opacity"
                    && *priority),
            "{entries:?}"
        );
        assert!(
            entries
                .iter()
                .any(|(name, value, priority)| name == "transition-duration"
                    && value == "3s, 0s"
                    && *priority),
            "{entries:?}"
        );
        assert!(
            entries
                .iter()
                .any(|(name, value, priority)| name == "--token" && value == "value" && !*priority),
            "{entries:?}"
        );
        assert!(
            entries
                .iter()
                .any(|(name, value, priority)| name == "-webkit-transform-origin"
                    && value == "20px 30px"
                    && !*priority),
            "{entries:?}"
        );
        assert_eq!(
            state.css_text(),
            "transition: display 3s ease-in-out 1s allow-discrete, opacity !important; --token: value; -webkit-transform-origin: 20px 30px;"
        );
    }

    #[test]
    fn inline_state_no_side_entries_are_pdb_views_not_cached_truth() {
        let mut state = CssInlineStyleDeclarationState {
            block: moli_css_parse::parse_declaration_block("display: block; opacity: 0.5;"),
            entries: vec![style_entry("display", "inline")],
            side_entries: Vec::new(),
        };

        state.refresh_pdb_entries();

        assert!(state.entries.is_empty());
        assert_eq!(state.property_names(), ["display", "opacity"]);
        assert_eq!(
            state
                .entries()
                .into_iter()
                .map(|entry| (entry.name, entry.value))
                .collect::<Vec<_>>(),
            [
                ("display".to_owned(), "block".to_owned()),
                ("opacity".to_owned(), "0.5".to_owned())
            ]
        );
        assert_eq!(state.css_text(), "display: block; opacity: 0.5;");
    }

    #[test]
    fn inline_state_all_keeps_single_cssom_adapter_entry() {
        let mut state = CssInlineStyleDeclarationState {
            block: moli_css_parse::parse_declaration_block("all: inherit;"),
            entries: vec![style_entry("all", "inherit")],
            side_entries: Vec::new(),
        };

        state.refresh_pdb_entries();

        assert_eq!(state.property_names(), ["all"]);
        assert_eq!(
            state
                .entries()
                .into_iter()
                .map(|entry| (entry.name, entry.value))
                .collect::<Vec<_>>(),
            [("all".to_owned(), "inherit".to_owned())]
        );
        assert_eq!(state.css_text(), "all: inherit;");
    }

    #[test]
    fn css_font_face_parser_uses_cssparser_rule_boundaries() {
        let entries = parse_css_font_faces(
            r#"
            .ignored { content: "@font-face { font-family: Bad; src: url(bad.woff2); }"; }
            @font-face {
                font-family: "A; B";
                src: url("data:font/woff2;base64;a;b");
            }
            @FONT-FACE {
                font-family: CaseFace;
                src: local("Case Face");
            }
            "#,
        );

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].family, "A; B");
        assert_eq!(entries[0].source, r#"url("data:font/woff2;base64;a;b")"#);
        assert_eq!(entries[1].family, "CaseFace");
        assert_eq!(entries[1].source, r#"local("Case Face")"#);
    }

    #[test]
    fn css_font_face_parser_filters_invalid_and_incomplete_faces() {
        let entries = parse_css_font_faces(
            r#"
            @font-face { font-family: serif; src: url(generic.woff2); }
            @font-face { font-family: MissingSource; }
            @font-face { src: url(missing-family.woff2); }
            @font-face { font-family: Valid; src: url(valid.woff2); }
            "#,
        );

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].family, "Valid");
        assert_eq!(entries[0].source, r#"url("valid.woff2")"#);
    }

    #[test]
    fn css_style_serializer_respects_logical_margin_group_boundaries() {
        let entries = [
            "margin-top",
            "margin-right",
            "margin-bottom",
            "margin-left",
            "margin-inline-start",
            "margin-inline-end",
            "margin-block-start",
            "margin-block-end",
            "margin-inline-end",
            "margin-bottom",
        ]
        .into_iter()
        .map(|name| CssStyleEntry {
            name: name.to_owned(),
            value: "10px".to_owned(),
            priority: false,
        })
        .collect::<Vec<_>>();
        assert_eq!(
            serialize_css_style_entries(&entries),
            "margin-top: 10px; margin-right: 10px; margin-left: 10px; margin-inline-start: 10px; margin-block: 10px; margin-inline-end: 10px; margin-bottom: 10px;"
        );

        let entries = [
            "margin-top",
            "margin-left",
            "margin-right",
            "margin-bottom",
            "margin-inline-start",
            "margin-inline-end",
            "margin-block-start",
            "margin-block-end",
        ]
        .into_iter()
        .map(|name| CssStyleEntry {
            name: name.to_owned(),
            value: "10px".to_owned(),
            priority: false,
        })
        .collect::<Vec<_>>();
        assert_eq!(
            serialize_css_style_entries(&entries),
            "margin: 10px; margin-inline: 10px; margin-block: 10px;"
        );
    }

    #[test]
    fn css_style_serializer_combines_fixed_shorthand_longhands() {
        let entries = vec![
            CssStyleEntry {
                name: "outline-width".to_owned(),
                value: "2px".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "outline-style".to_owned(),
                value: "dotted".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "outline-color".to_owned(),
                value: "blue".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "list-style-type".to_owned(),
                value: "circle".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "list-style-position".to_owned(),
                value: "inside".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "list-style-image".to_owned(),
                value: "none".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "overscroll-behavior-x".to_owned(),
                value: "contain".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "overscroll-behavior-y".to_owned(),
                value: "contain".to_owned(),
                priority: false,
            },
        ];

        assert_eq!(
            serialize_css_style_entries(&entries),
            "outline: blue dotted 2px; list-style: inside circle; overscroll-behavior: contain;"
        );
    }

    #[test]
    fn css_style_serializer_combines_padding_longhands() {
        let entries = vec![
            CssStyleEntry {
                name: "padding-top".to_owned(),
                value: "1px".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "padding-right".to_owned(),
                value: "2px".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "padding-bottom".to_owned(),
                value: "3px".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "padding-left".to_owned(),
                value: "4px".to_owned(),
                priority: false,
            },
        ];

        assert_eq!(
            serialize_css_style_entries(&entries),
            "padding: 1px 2px 3px 4px;"
        );
    }

    #[test]
    fn css_style_serializer_canonicalizes_border_shorthand_cases() {
        let cases = [
            ("border: 1px; border-top: 1px;", "border: 1px;"),
            (
                "border-top: 1px; border-right: 1px; border-bottom: 1px; border-left: 1px; border-image: none;",
                "border: 1px;",
            ),
            (
                "border-top: 1px; border-right: 2px; border-bottom: 3px; border-left: 4px;",
                "border-width: 1px 2px 3px 4px; border-style: none; border-color: currentcolor;",
            ),
            (
                "border-top-width: 1px; border-top-style: none; border-top-color: currentcolor; border-right-width: 1px; border-right-style: none; border-right-color: currentcolor; border-bottom-width: 1px; border-bottom-style: none; border-bottom-color: currentcolor; border-left-width: 1px; border-left-style: none; border-left-color: currentcolor; border-image: none;",
                "border: 1px;",
            ),
            (
                "border-top-width: 1px; border-right-width: 1px; border-bottom-width: 1px; border-left-width: 1px; border-top-style: none; border-right-style: none; border-bottom-style: none; border-left-style: none; border-top-color: currentcolor; border-right-color: currentcolor; border-bottom-color: currentcolor; border-left-color: currentcolor; border-image: none;",
                "border: 1px;",
            ),
            (
                "border-width: 1px; border-top-style: none; border-right-style: none; border-bottom-style: none; border-left-style: none; border-top-color: currentcolor; border-right-color: currentcolor; border-bottom-color: currentcolor; border-left-color: currentcolor; border-image: none;",
                "border: 1px;",
            ),
            (
                "border-width: 1px; border-top-style: none; border-right-style: none; border-bottom-style: none; border-left-style: none; border-top-color: currentcolor; border-right-color: currentcolor; border-bottom-color: currentcolor; border-left-color: currentcolor;",
                "border-width: 1px; border-style: none; border-color: currentcolor;",
            ),
            (
                "border: 1px; border-top: 2px;",
                "border-width: 2px 1px 1px; border-style: none; border-color: currentcolor; border-image: none;",
            ),
            (
                "border-top-width: 1px; border-top-style: none; border-top-color: red; border-right-width: 1px; border-right-style: none; border-right-color: currentcolor; border-bottom-width: 1px; border-bottom-style: none; border-bottom-color: currentcolor; border-left-width: 1px; border-left-style: none; border-left-color: currentcolor;",
                "border-width: 1px; border-style: none; border-color: red currentcolor currentcolor;",
            ),
            (
                "border-width: 1px; border-top-style: none; border-right-style: none; border-bottom-style: none; border-left-style: none; border-top-color: red; border-right-color: currentcolor; border-bottom-color: currentcolor; border-left-color: currentcolor;",
                "border-width: 1px; border-style: none; border-color: red currentcolor currentcolor;",
            ),
            (
                "border: 1px; border-top: 1px !important;",
                "border-right: 1px; border-bottom: 1px; border-left: 1px; border-image: none; border-top: 1px !important;",
            ),
            (
                "border: 1px; border-top-color: red;",
                "border-width: 1px; border-style: none; border-color: red currentcolor currentcolor; border-image: none;",
            ),
            ("border: solid; border-style: dotted;", "border: dotted;"),
        ];

        for (input, expected) in cases {
            assert_eq!(
                serialize_css_style_entries(&parse_css_declaration_list(input)),
                expected
            );
        }
    }

    #[test]
    fn css_style_serializer_keeps_important_longhand_over_later_normal_longhand() {
        let entries = vec![
            CssStyleEntry {
                name: "padding-left".to_owned(),
                value: "10px".to_owned(),
                priority: true,
            },
            CssStyleEntry {
                name: "padding-left".to_owned(),
                value: "20px".to_owned(),
                priority: false,
            },
        ];

        assert_eq!(
            serialize_css_style_entries(&entries),
            "padding-left: 10px !important; padding-left: 20px;"
        );
    }

    #[test]
    fn css_style_serializer_expands_flex_css_wide_shorthand_when_longhands_override() {
        let entries = vec![
            CssStyleEntry {
                name: "flex".to_owned(),
                value: "initial".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "flex-basis".to_owned(),
                value: "0px".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "flex-shrink".to_owned(),
                value: "2".to_owned(),
                priority: false,
            },
        ];

        assert_eq!(
            serialize_css_style_entries(&entries),
            "flex-grow: initial; flex-basis: 0px; flex-shrink: 2;"
        );
    }

    #[test]
    fn css_style_serializer_drops_redundant_flex_css_wide_longhands() {
        let entries = vec![
            CssStyleEntry {
                name: "flex".to_owned(),
                value: "initial".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "flex-basis".to_owned(),
                value: "initial".to_owned(),
                priority: false,
            },
            CssStyleEntry {
                name: "flex-shrink".to_owned(),
                value: "initial".to_owned(),
                priority: false,
            },
        ];

        assert_eq!(serialize_css_style_entries(&entries), "flex: initial;");
    }
}
