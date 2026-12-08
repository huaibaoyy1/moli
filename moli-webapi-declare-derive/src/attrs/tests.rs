#[cfg(test)]
mod tests {
    use super::{
        FieldDefaults, FieldKind, RenameRule, ValueInitAttr, parse_field_attrs,
        parse_field_attrs_with_defaults, parse_function_template_attrs, parse_object_attrs,
    };
    use syn::Field;
    use syn::parse::Parser;

    #[test]
    fn object_roles_are_exclusive() {
        let cases: [Vec<syn::Attribute>; 3] = [
            syn::parse_quote!(#[webapi(plain, fragment)]),
            syn::parse_quote!(#[webapi(interface = Event, plain)]),
            syn::parse_quote!(#[webapi(fragment, interface = Event)]),
        ];
        for attrs in cases {
            let error = parse_object_attrs(&attrs).err().expect("conflicting roles");
            assert_eq!(
                error.to_string(),
                "choose one object role: interface, plain, or fragment"
            );
        }
    }

    #[test]
    fn receiver_shorthand_requires_and_uses_the_declared_interface() {
        let attrs: Vec<syn::Attribute> =
            syn::parse_quote!(#[webapi(interface = interfaces::Event, receiver)]);
        let parsed = parse_object_attrs(&attrs).expect("native instance receiver");
        let receiver = parsed.receiver.expect("resolved receiver");
        assert_eq!(
            quote::quote!(#receiver).to_string(),
            "interfaces :: Event :: is_instance"
        );
        let attrs: Vec<syn::Attribute> = syn::parse_quote!(#[webapi(plain, receiver)]);
        assert!(parse_object_attrs(&attrs).is_err());
    }

    #[test]
    fn function_template_interfaces_default_to_native_receivers() {
        let attrs: Vec<syn::Attribute> =
            syn::parse_quote!(#[webapi(interface = interfaces::Event)]);
        let parsed = parse_function_template_attrs(&attrs).expect("interface receiver default");
        let receiver = parsed.receiver.expect("interface receiver");
        assert_eq!(
            quote::quote!(#receiver).to_string(),
            "interfaces :: Event :: is_instance"
        );
    }

    #[test]
    fn installation_kinds_conflict_even_across_separate_attributes() {
        let fields: [Field; 3] = [
            syn::parse_quote!(#[webapi(method)] #[webapi(slot)] value: ()),
            syn::parse_quote!(#[webapi(alias = "values", method)] value: ()),
            syn::parse_quote!(#[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, data_property)] value: ()),
        ];
        for field in fields {
            let error = parse_field_attrs(&field).err().expect("conflicting kinds");
            assert_eq!(
                error.to_string(),
                "field can only declare one installation kind"
            );
        }
    }

    #[test]
    fn inherited_defaults_respect_member_roles() {
        let receiver = syn::parse_quote!(is_example);
        let defaults = FieldDefaults {
            receiver: Some(&receiver),
            data_properties: true,
            enumerable: true,
            ..FieldDefaults::default()
        };
        let fields: [Field; 5] = [
            syn::parse_quote!(value: u32),
            syn::parse_quote!(#[webapi(method, callback = call)] call: ()),
            syn::parse_quote!(#[webapi(method, symbol = "iterator", callback = call)] iterator: ()),
            syn::parse_quote!(#[webapi(slot)] state: u32),
            syn::parse_quote!(#[webapi(native_data_property, getter = get)] native: ()),
        ];
        let attrs: Vec<_> = fields
            .iter()
            .map(|field| parse_field_attrs_with_defaults(field, defaults).expect("defaults"))
            .collect();
        assert!(matches!(attrs[0].kind, FieldKind::DataProperty));
        assert!(attrs[0].enumerable && attrs[0].receiver.is_none());
        assert!(attrs[1].enumerable && attrs[1].receiver.is_some());
        assert!(!attrs[2].enumerable && attrs[2].receiver.is_some());
        assert!(!attrs[3].enumerable && attrs[3].receiver.is_none());
        assert!(attrs[4].enumerable && attrs[4].receiver.is_none());
    }

    #[test]
    fn implicit_data_properties_are_validated_like_explicit_ones() {
        let field = syn::parse_quote!(#[webapi(length = 1)] value: u32);
        let error = parse_field_attrs_with_defaults(
            &field,
            FieldDefaults {
                data_properties: true,
                ..FieldDefaults::default()
            },
        )
        .err()
        .expect("length is not data");
        assert_eq!(
            error.to_string(),
            "`data_property` fields cannot use callback, length, getter, or setter attributes"
        );
    }

    #[test]
    fn object_enumerable_default_can_be_used_without_default_data_properties() {
        let attrs: Vec<syn::Attribute> = syn::parse_quote! {
            #[webapi(plain, enumerable)]
        };
        let attrs = parse_object_attrs(&attrs)
            .expect("enumerable default should parse without data properties");
        assert!(attrs.default_enumerable);
        assert!(!attrs.default_data_properties);
    }

    #[test]
    fn object_data_properties_default_is_parsed() {
        let attrs: Vec<syn::Attribute> = syn::parse_quote! {
            #[webapi(plain, data_properties)]
        };
        let attrs = parse_object_attrs(&attrs).expect("data-properties default should parse");
        assert!(attrs.default_data_properties);
    }

    #[test]
    fn rename_all_none_is_the_only_explicit_rename_rule() {
        let attrs: Vec<syn::Attribute> = syn::parse_quote! {
            #[webapi(plain, rename_all = "none")]
        };
        let attrs = parse_object_attrs(&attrs).expect("rename_all none should parse");
        assert!(matches!(attrs.rename_all, RenameRule::None));

        let attrs: Vec<syn::Attribute> = syn::parse_quote! {
            #[webapi(plain, rename_all = "camelCase")]
        };
        let error = match parse_object_attrs(&attrs) {
            Ok(_) => panic!("explicit camelCase rename_all should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "unsupported rename_all rule; field names are camelCase by default, use rename_all = \"none\" only for explicit Rust spelling"
        );
    }

    #[test]
    fn readonly_accessor_properties_are_rejected() {
        for kind in ["accessor_property", "native_data_property"] {
            let field: Field = syn::Field::parse_named
                .parse_str(&format!(
                    "#[webapi({kind}, readonly, getter = sample_getter)] value: ()"
                ))
                .expect("parse field");
            let error = parse_field_attrs(&field)
                .err()
                .expect("invalid writable attribute");
            assert_eq!(
                error.to_string(),
                format!(
                    "`{kind}` fields have no writable attribute; omit #[webapi(setter)] instead of using readonly"
                )
            );
        }
    }

    #[test]
    fn accessor_property_setter_data_attribute_is_parsed() {
        let field = syn::parse_quote! {
            #[webapi(accessor_property, getter = sample_getter, setter = sample_setter, data = getter_data, setter_data = setter_data)]
            value: ()
        };
        let attrs = parse_field_attrs(&field).expect("setter_data accessor property should parse");
        assert!(matches!(attrs.kind, FieldKind::AccessorProperty));
        assert!(attrs.data.is_some());
        assert!(attrs.setter_data.is_some());
    }

    #[test]
    fn literal_init_attributes_are_parsed() {
        let field = syn::parse_quote! {
            #[webapi(data_property, init = true)]
            value: ()
        };
        let attrs = parse_field_attrs(&field).expect("literal true init should parse");
        assert!(matches!(attrs.init, Some(ValueInitAttr::True)));

        let field = syn::parse_quote! {
            #[webapi(data_property, init = false)]
            value: ()
        };
        let attrs = parse_field_attrs(&field).expect("literal false init should parse");
        assert!(matches!(attrs.init, Some(ValueInitAttr::False)));

        let field = syn::parse_quote! {
            #[webapi(data_property, init = 0)]
            value: ()
        };
        let attrs = parse_field_attrs(&field).expect("literal zero init should parse");
        assert!(matches!(attrs.init, Some(ValueInitAttr::Zero)));

        let field = syn::parse_quote! {
            #[webapi(data_property, init = "")]
            value: ()
        };
        let attrs = parse_field_attrs(&field).expect("empty string init should parse");
        assert!(matches!(attrs.init, Some(ValueInitAttr::EmptyString)));

        let field = syn::parse_quote! {
            #[webapi(data_property, init = string("none"))]
            value: ()
        };
        let attrs = parse_field_attrs(&field).expect("literal string init should parse");
        assert!(
            matches!(attrs.init, Some(ValueInitAttr::String(value)) if value.value() == "none")
        );
    }

    #[test]
    fn setter_data_without_setter_is_rejected() {
        let field = syn::parse_quote! {
            #[webapi(accessor_property, getter = sample_getter, setter_data = setter_data)]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("setter_data without setter should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "field setter_data requires #[webapi(setter = path)]"
        );
    }

    #[test]
    fn symbol_name_conflict_is_rejected() {
        let field = syn::parse_quote! {
            #[webapi(method, name = "named", symbol = "iterator", callback = sample_callback)]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("name + symbol should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "field can only specify one of #[webapi(name = ...)] or #[webapi(symbol = ...)]"
        );
    }

    #[test]
    fn symbol_on_non_callback_field_is_rejected() {
        let field = syn::parse_quote! {
            #[webapi(data_property, symbol = "iterator")]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("symbol on a data_property field should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "field symbol can only be specified for #[webapi(method)], #[webapi(static_method)], #[webapi(accessor_property)], #[webapi(native_data_property)], #[webapi(intrinsic_data_property = ...)], or #[webapi(alias = ...)] fields"
        );
    }

    #[test]
    fn removed_function_accessor_attribute_is_rejected() {
        let field = syn::parse_quote! {
            #[webapi(function_accessor, getter = sample_getter)]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("removed function_accessor spelling should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "unsupported #[webapi(...)] field attribute"
        );
    }

    #[test]
    fn removed_property_attribute_spellings_are_rejected() {
        let fields: [Field; 3] = [
            syn::parse_quote! {
                #[webapi(property)]
                value: ()
            },
            syn::parse_quote! {
                #[webapi(accessor, getter = sample_getter)]
                value: ()
            },
            syn::parse_quote! {
                #[webapi(native_accessor, getter = sample_getter)]
                value: ()
            },
        ];

        for field in fields {
            let error = match parse_field_attrs(&field) {
                Ok(_) => panic!("removed property spelling should be rejected"),
                Err(error) => error,
            };
            assert_eq!(
                error.to_string(),
                "unsupported #[webapi(...)] field attribute"
            );
        }
    }

    #[test]
    fn removed_object_properties_spelling_is_rejected() {
        let attrs: Vec<syn::Attribute> = syn::parse_quote! {
            #[webapi(plain, properties)]
        };
        let error = match parse_object_attrs(&attrs) {
            Ok(_) => panic!("removed object properties spelling should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "unsupported #[webapi(...)] object attribute"
        );
    }

    #[test]
    fn native_data_property_attribute_is_parsed() {
        let field = syn::parse_quote! {
            #[webapi(native_data_property = "value", enumerable, getter = sample_getter, setter = sample_setter)]
            value: ()
        };
        let attrs = parse_field_attrs(&field).expect("native data property should parse");
        assert!(matches!(attrs.kind, FieldKind::NativeDataProperty));
        assert!(attrs.enumerable);
        assert!(attrs.getter.is_some());
        assert!(attrs.setter.is_some());
    }

    #[test]
    fn intrinsic_data_property_attribute_is_parsed() {
        let field = syn::parse_quote! {
            #[webapi(
                intrinsic_data_property = v8::Intrinsic::ArrayProtoValues,
                symbol = "iterator",
                readonly,
                dont_delete
            )]
            iterator: ()
        };
        let attrs = parse_field_attrs(&field).expect("intrinsic data property should parse");
        assert!(matches!(attrs.kind, FieldKind::IntrinsicDataProperty(_)));
        assert_eq!(
            attrs
                .symbol
                .as_ref()
                .map(|symbol| symbol.value())
                .as_deref(),
            Some("iterator")
        );
        assert!(attrs.readonly);
        assert!(attrs.dont_delete);
    }

    #[test]
    fn intrinsic_data_property_callback_attributes_are_rejected() {
        let field = syn::parse_quote! {
            #[webapi(
                intrinsic_data_property = v8::Intrinsic::ArrayProtoValues,
                callback = sample_callback
            )]
            values: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("callback on intrinsic data property should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "`intrinsic_data_property` fields can only use name, symbol, enumerable, readonly, or dont_delete attributes"
        );
    }

    #[test]
    fn intrinsic_prototype_parent_attribute_is_parsed() {
        let attrs: Vec<syn::Attribute> = syn::parse_quote! {
            #[webapi(
                name = "ErrorLike",
                intrinsic_prototype_parent = v8::Intrinsic::ErrorPrototype
            )]
        };
        let attrs =
            parse_function_template_attrs(&attrs).expect("intrinsic prototype parent should parse");
        assert!(attrs.intrinsic_prototype_parent.is_some());
    }

    #[test]
    fn iterator_prototype_shape_attributes_are_parsed() {
        let attrs: Vec<syn::Attribute> = syn::parse_quote! {
            #[webapi(
                name = "Example Iterator",
                intrinsic_prototype_parent = v8::Intrinsic::IteratorPrototype,
                prototype_to_string_tag = "Example Iterator",
                readonly_prototype
            )]
        };
        let attrs =
            parse_function_template_attrs(&attrs).expect("iterator prototype shape should parse");
        assert_eq!(
            attrs
                .prototype_to_string_tag
                .as_ref()
                .map(|tag| tag.value())
                .as_deref(),
            Some("Example Iterator")
        );
        assert!(attrs.readonly_prototype);
    }

    #[test]
    fn method_descriptor_attributes_are_allowed() {
        let field = syn::parse_quote! {
            #[webapi(method, callback = sample_callback, readonly, dont_delete)]
            value: ()
        };
        let attrs = parse_field_attrs(&field).expect("method descriptor attrs should parse");
        assert!(matches!(attrs.kind, FieldKind::Method));
        assert!(attrs.readonly);
        assert!(attrs.dont_delete);
    }

    #[test]
    fn method_function_name_attribute_is_allowed() {
        let field = syn::parse_quote! {
            #[webapi(method, symbol = "iterator", function_name = "values", callback = sample_callback)]
            value: ()
        };
        let attrs = parse_field_attrs(&field).expect("method function_name attr should parse");
        assert_eq!(
            attrs.function_name.as_ref().map(|name| name.value()),
            Some("values".to_string())
        );
    }

    #[test]
    fn function_name_on_non_method_field_is_rejected() {
        let field = syn::parse_quote! {
            #[webapi(accessor_property, function_name = "value", getter = sample_getter)]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("function_name on accessor_property should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "field function_name can only be specified for #[webapi(method)] or #[webapi(static_method)] fields"
        );
    }

    #[test]
    fn native_data_property_callback_attribute_is_rejected() {
        let field = syn::parse_quote! {
            #[webapi(native_data_property, callback = sample_callback)]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("callback on native_data_property should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "`native_data_property` fields use #[webapi(getter = path)] and optional #[webapi(setter = path)] instead of callback"
        );
    }

    #[test]
    fn constant_without_value_is_rejected() {
        let field = syn::parse_quote! {
            #[webapi(constant = "READY")]
            ready: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("constant without a value should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "constant field requires #[webapi(value = expr)]"
        );
    }

    #[test]
    fn constant_callback_attributes_are_rejected() {
        let field = syn::parse_quote! {
            #[webapi(constant = "READY", value = 4u32, callback = sample_callback)]
            ready: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("constant callback should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "constant fields can only use name, value, and optional enumerable or dont_delete attributes"
        );
    }

    #[test]
    fn data_property_callback_attributes_are_rejected() {
        let field = syn::parse_quote! {
            #[webapi(data_property, callback = sample_callback)]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("callback on data_property should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "`data_property` fields cannot use callback, length, getter, or setter attributes"
        );
    }

    #[test]
    fn hidden_enumerable_attribute_is_rejected() {
        let field = syn::parse_quote! {
            #[webapi(hidden, enumerable)]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("enumerable hidden field should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "hidden fields cannot use callback, length, getter, setter, or enumerable attributes"
        );
    }

    #[test]
    fn slot_descriptor_attributes_are_rejected() {
        let field = syn::parse_quote! {
            #[webapi(slot, readonly)]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("readonly slot should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "slot fields cannot use callback, length, getter, setter, enumerable, readonly, or dont_delete attributes"
        );
    }

    #[test]
    fn prototype_installation_attributes_are_rejected() {
        let field = syn::parse_quote! {
            #[webapi(prototype, name = "ignored")]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("name on prototype field should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "prototype fields can only use value, init, or optional field state"
        );
    }

    #[test]
    fn to_string_tag_descriptor_attributes_are_allowed() {
        let field = syn::parse_quote! {
            #[webapi(to_string_tag, readonly, dont_delete, value = "Sample")]
            value: ()
        };
        let attrs = parse_field_attrs(&field).expect("toStringTag attrs should parse");
        assert!(matches!(attrs.kind, FieldKind::ToStringTag));
        assert!(attrs.readonly);
        assert!(attrs.dont_delete);
    }

    #[test]
    fn to_string_tag_enumerable_attribute_is_rejected() {
        let field = syn::parse_quote! {
            #[webapi(to_string_tag, enumerable, value = "Sample")]
            value: ()
        };
        let error = match parse_field_attrs(&field) {
            Ok(_) => panic!("enumerable toStringTag should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "to_string_tag fields can only use value, init, readonly, dont_delete, or optional field state"
        );
    }
}
