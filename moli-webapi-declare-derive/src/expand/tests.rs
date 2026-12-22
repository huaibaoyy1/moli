#[cfg(test)]
mod tests {
    use super::{expand_webapi_function_template, expand_webapi_object};

    /// 无参数；验证常量 dont_delete 同时作用于构造器和原型，失败由断言报告。
    #[test]
    fn function_template_constant_honors_dont_delete() {
        let input = syn::parse_quote! {
            #[webapi(name = "Sample")]
            struct Constants {
                #[webapi(constant = "READY", value = 1u32, dont_delete)]
                ready: (),
            }
        };
        let output = expand_webapi_function_template(input).expect("constant declaration").to_string();
        assert_eq!(output.matches("DONT_DELETE").count(), 2);
        assert_eq!(output.matches("webidl_constant_property_attributes").count(), 2);
        let input = syn::parse_quote! {
            #[webapi(name = "Sample")]
            struct Constants {
                #[webapi(constant = "READY", value = 1u32)]
                ready: (),
            }
        };
        assert!(!expand_webapi_function_template(input).expect("constant declaration").to_string().contains("DONT_DELETE"));
    }

    #[test]
    fn bulk_callback_data_gains_the_member_name() {
        let input = syn::parse_quote! {
            #[webapi(name = "Sample")]
            struct Members {
                #[webapi(accessor_property, name = "frameCount", getter = crate::bulk_surface::bulk_getter_callback, data = v8str(scope, "Sample"))]
                frame_count: (),
                #[webapi(method, callback = bulk_method_callback, length = 0, data = v8str(scope, "Sample::other"))]
                close: (),
                #[webapi(method, callback = own_callback, length = 0, data = v8str(scope, "Untouched"))]
                own: (),
            }
        };
        let output = expand_webapi_function_template(input).expect("bulk declaration").to_string();
        assert!(output.contains("\"Sample::frameCount\"") && output.contains("\"Sample::other\""));
        assert!(output.contains("\"Untouched\"") && !output.contains("Untouched::"));
    }

    #[test]
    fn callback_policies_reject_fields_that_cannot_apply_them() {
        let fields: Vec<syn::Field> = vec![
            syn::parse_quote!(#[webapi(data_property, receiver = check)] value: ()),
            syn::parse_quote!(#[webapi(static_method, callback = call, receiver = check)] value: ()),
            syn::parse_quote!(#[webapi(native_data_property, getter = get, receiver = check)] value: ()),
            syn::parse_quote!(#[webapi(alias = "other", receiver = check)] value: ()),
            syn::parse_quote!(#[webapi(data_property, returns_promise)] value: ()),
            syn::parse_quote!(#[webapi(native_data_property, getter = get, returns_promise)] value: ()),
            syn::parse_quote!(#[webapi(accessor_property, getter_value = self.getter, receiver = check)] value: ()),
            syn::parse_quote!(#[webapi(accessor_property, getter_value = self.getter, returns_promise)] value: ()),
            syn::parse_quote!(#[webapi(method, callback = call, receiver = check, receiver = other)] value: ()),
        ];
        for field in fields {
            assert!(crate::attrs::parse_field_attrs(&field).is_err());
        }
    }

    #[test]
    fn inherited_receiver_cannot_silently_skip_an_already_built_getter() {
        let input = syn::parse_quote! {
            #[webapi(plain, receiver = check)]
            struct Invalid {
                #[webapi(accessor_property, getter_value = self.getter)]
                getter: (),
            }
        };
        let error = expand_webapi_object(input).unwrap_err();
        assert!(error.to_string().contains("require a Rust callback"));
    }

    #[test]
    fn declaration_only_field_attributes_are_rejected() {
        let input = syn::parse_quote! {
            #[webapi(plain)]
            struct BadObject {
                #[webapi(init = "null")]
                ignored: (),
            }
        };
        let error = match expand_webapi_object(input) {
            Ok(_) => panic!("declaration-only field attributes should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "declaration-only fields cannot use #[webapi(...)] installation attributes; add an installation kind or remove the attributes"
        );
    }

    #[test]
    fn default_data_property_fields_can_use_data_property_initializers() {
        let input = syn::parse_quote! {
            #[webapi(plain, data_properties)]
            struct DefaultObject {
                #[webapi(init = "null")]
                value: (),
            }
        };
        expand_webapi_object(input).expect("default data-property initializer should expand");
    }

    #[test]
    fn object_generated_constructor_defaults_to_new_for_dynamic_fields() {
        let input = syn::parse_quote! {
            #[webapi(plain)]
            struct DynamicObject {
                #[webapi(data_property, init = true)]
                brand: (),
                #[webapi(data_property)]
                value: u32,
            }
        };
        let tokens = expand_webapi_object(input)
            .expect("dynamic object should expand")
            .to_string();
        assert!(tokens.contains("pub fn new (value : u32) -> Self"));
        assert!(tokens.contains("brand : ()"));
        assert!(tokens.contains("value"));
    }

    #[test]
    fn object_generated_constructor_defaults_to_new_for_unit_fields() {
        let input = syn::parse_quote! {
            #[webapi(plain)]
            struct StaticObject {
                #[webapi(data_property, init = true)]
                brand: (),
                #[webapi(method, callback = static_callback)]
                action: (),
            }
        };
        let tokens = expand_webapi_object(input)
            .expect("static object should expand")
            .to_string();
        assert!(tokens.contains("pub fn new () -> Self"));
        assert!(tokens.contains("brand : ()"));
        assert!(tokens.contains("action : ()"));
    }

    #[test]
    fn object_generated_constructor_uses_constructor_defaults() {
        let input = syn::parse_quote! {
            #[webapi(plain)]
            struct DefaultedObject {
                #[webapi(data_property)]
                value: u32,
                #[webapi(data_property, constructor_default = "ready")]
                state: &'static str,
                #[webapi(data_property, constructor_default = Vec::new())]
                items: Vec<u32>,
                #[webapi(data_property, constructor_default)]
                count: usize,
            }
        };
        let tokens = expand_webapi_object(input)
            .expect("defaulted object should expand")
            .to_string();
        assert!(tokens.contains("pub fn new (value : u32) -> Self"));
        assert!(tokens.contains("state : \"ready\""));
        assert!(tokens.contains("items : Vec :: new ()"));
        assert!(tokens.contains("count : :: std :: default :: Default :: default ()"));
    }

    #[test]
    fn object_generated_constructor_defaults_can_reference_previous_fields() {
        let input = syn::parse_quote! {
            #[webapi(plain)]
            struct DerivedDefaultObject {
                #[webapi(data_property)]
                client_x: i32,
                #[webapi(data_property, constructor_default = client_x)]
                x: i32,
            }
        };
        let tokens = expand_webapi_object(input)
            .expect("derived default object should expand")
            .to_string();
        assert!(tokens.contains("pub fn new (client_x : i32) -> Self"));
        assert!(tokens.contains("client_x"));
        assert!(tokens.contains("x : client_x"));
    }

    #[test]
    fn object_generated_constructor_can_be_suppressed() {
        let input = syn::parse_quote! {
            #[webapi(plain, no_dynamic_constructor)]
            struct ManualObject {
                #[webapi(data_property)]
                value: u32,
            }
        };
        let tokens = expand_webapi_object(input)
            .expect("manual object should expand")
            .to_string();
        assert!(!tokens.contains("pub fn new"));
    }

    #[test]
    fn function_template_fields_with_unsupported_installation_kinds_are_rejected() {
        for kind in [
            "data_property",
            "slot",
            "hidden",
            "prototype",
            "to_string_tag",
        ] {
            let input = syn::parse_str(&format!(
                r#"
                #[webapi(name = "Sample")]
                struct BadTemplate {{
                    #[webapi({kind})]
                    ignored: (),
                }}
                "#
            ))
            .expect("parse function template");
            let error = match expand_webapi_function_template(input) {
                Ok(_) => panic!("unsupported function template field kind should be rejected"),
                Err(error) => error,
            };
            assert_eq!(
                error.to_string(),
                "function template fields with #[webapi(...)] attributes must declare #[webapi(method)], #[webapi(static_method)], #[webapi(accessor_property)], #[webapi(native_data_property)], #[webapi(intrinsic_data_property = ...)], #[webapi(constant)], or #[webapi(alias = ...)]"
            );
        }
    }

    #[test]
    fn function_template_intrinsic_data_properties_are_supported() {
        let input = syn::parse_quote! {
            #[webapi(name = "Sample", enumerable)]
            struct SampleTemplate {
                #[webapi(
                    intrinsic_data_property = v8::Intrinsic::ArrayProtoValues
                )]
                values: (),
                #[webapi(
                    intrinsic_data_property = v8::Intrinsic::ArrayProtoValues,
                    symbol = "iterator",
                    readonly,
                    dont_delete
                )]
                iterator: (),
            }
        };
        expand_webapi_function_template(input)
            .expect("intrinsic data properties should expand on function templates");
    }

    #[test]
    fn function_template_intrinsic_prototype_parent_is_supported() {
        let input = syn::parse_quote! {
            #[webapi(
                name = "Example Iterator",
                intrinsic_prototype_parent = v8::Intrinsic::IteratorPrototype,
                prototype_to_string_tag = "Example Iterator",
                readonly_prototype
            )]
            struct IteratorTemplate {
                #[webapi(method, callback = sample_callback)]
                value: (),
            }
        };
        expand_webapi_function_template(input)
            .expect("intrinsic prototype parents should expand on function templates");
    }

    #[test]
    fn selectable_function_template_installs_members_by_name() {
        let expand = |selectable: bool| {
            let flag = selectable.then(|| quote::quote!(, selectable));
            let input = syn::parse_quote! {
                #[webapi(name = "Example" #flag)]
                struct Template {
                    #[webapi(static_method, callback = sample_callback)]
                    skipped: (),
                    #[webapi(accessor_property, getter = sample_getter)]
                    first_member: (),
                    #[webapi(method, callback = sample_callback)]
                    second: (),
                }
            };
            expand_webapi_function_template(input).expect("function template should expand").to_string()
        };
        let output = expand(true);
        assert!(output.contains("initialize_prototype_template_member"));
        assert!(output.contains("\"firstMember\" => {") && output.contains("\"second\" => {"));
        assert!(!output.contains("\"skipped\" => {"));
        assert!(!expand(false).contains("initialize_prototype_template_member"));
    }

    #[test]
    fn object_intrinsic_data_properties_are_rejected() {
        let input = syn::parse_quote! {
            #[webapi(plain)]
            struct BadObject {
                #[webapi(
                    intrinsic_data_property = v8::Intrinsic::ArrayProtoValues
                )]
                values: (),
            }
        };
        let error = match expand_webapi_object(input) {
            Ok(_) => panic!("runtime object intrinsic property should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "`intrinsic_data_property` is only supported by WebApiFunctionTemplate"
        );
    }

    #[test]
    fn function_template_native_data_properties_are_supported() {
        let input = syn::parse_quote! {
            #[webapi(name = "Sample", enumerable)]
            struct SampleTemplate {
                #[webapi(native_data_property, getter = sample_getter)]
                value: (),
                #[webapi(native_data_property = "named", getter = sample_getter, setter = sample_setter, dont_delete)]
                named: (),
            }
        };
        expand_webapi_function_template(input)
            .expect("native accessors should expand on function templates");
    }

    #[test]
    fn function_template_accessor_property_fields_are_supported() {
        let input = syn::parse_quote! {
            #[webapi(name = "Sample", enumerable)]
            struct SampleTemplate {
                #[webapi(accessor_property, getter = sample_getter)]
                value: (),
                #[webapi(accessor_property = "named", getter = sample_getter, setter = sample_setter, data = getter_data, setter_data = setter_data, dont_delete)]
                named: (),
            }
        };
        let tokens = expand_webapi_function_template(input)
            .expect("template accessors should expand")
            .to_string();
        assert!(tokens.contains("String :: new (scope , \"get value\")"));
        assert!(tokens.contains("String :: new (scope , \"get named\")"));
        assert!(tokens.contains("String :: new (scope , \"set named\")"));
        assert!(tokens.contains("install_function_template_accessor"));
        assert_eq!(tokens.matches("FunctionTemplate :: builder").count(), 1);
        assert!(!tokens.contains("format ! (\"get {}\""));
        assert!(!tokens.contains("format ! (\"set {}\""));
    }

    #[test]
    fn function_template_dynamic_accessor_names_are_formatted_at_runtime() {
        let input = syn::parse_quote! {
            #[webapi(name = "Sample")]
            struct SampleTemplate {
                #[webapi(accessor_property = DYNAMIC_NAME, getter = sample_getter, setter = sample_setter)]
                value: (),
            }
        };
        let tokens = expand_webapi_function_template(input)
            .expect("dynamic template accessor should expand")
            .to_string();
        assert!(tokens.contains("format ! (\"get {}\" , DYNAMIC_NAME)"));
        assert!(tokens.contains("format ! (\"set {}\" , DYNAMIC_NAME)"));
    }

    #[test]
    fn function_template_readonly_accessor_property_fields_are_rejected() {
        let input = syn::parse_quote! {
            #[webapi(name = "Sample")]
            struct BadTemplate {
                #[webapi(accessor_property, getter = sample_getter, readonly)]
                value: (),
            }
        };
        let error = match expand_webapi_function_template(input) {
            Ok(_) => panic!("readonly function-template accessor property should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "`accessor_property` fields have no writable attribute; omit #[webapi(setter)] instead of using readonly"
        );
    }

    #[test]
    fn object_readonly_accessor_property_fields_are_rejected() {
        let input = syn::parse_quote! {
            #[webapi(interface = interfaces::Sample)]
            struct BadObject {
                #[webapi(accessor_property, getter = sample_getter, readonly)]
                value: (),
            }
        };
        let error = match expand_webapi_object(input) {
            Ok(_) => panic!("readonly runtime-object accessor property should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "`accessor_property` fields have no writable attribute; omit #[webapi(setter)] instead of using readonly"
        );
    }

    #[test]
    fn object_accessor_property_rejects_callback_and_getter_value_together() {
        let input = syn::parse_quote! {
            #[webapi(interface = interfaces::Sample)]
            struct BadObject<'scope> {
                getter: ::moli_webapi_declare::v8::Local<'scope, ::moli_webapi_declare::v8::Function>,
                #[webapi(accessor_property, getter = sample_getter, getter_value = self.getter)]
                value: (),
            }
        };
        let error = match expand_webapi_object(input) {
            Ok(_) => panic!("getter and getter_value should be rejected together"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "`accessor_property` field cannot declare both #[webapi(getter = ...)] and #[webapi(getter_value = ...)]"
        );
    }

    #[test]
    fn object_native_data_property_fields_are_supported() {
        let input = syn::parse_quote! {
            #[webapi(interface = interfaces::Sample, enumerable)]
            struct SampleObject {
                #[webapi(native_data_property, getter = sample_getter)]
                value: (),
                #[webapi(native_data_property = "named", getter = sample_getter, setter = sample_setter, dont_delete)]
                named: (),
            }
        };
        expand_webapi_object(input).expect("native accessors should expand on objects");
    }

    #[test]
    fn object_readonly_native_data_property_fields_are_rejected() {
        let input = syn::parse_quote! {
            #[webapi(interface = interfaces::Sample)]
            struct BadObject {
                #[webapi(native_data_property, getter = sample_getter, readonly)]
                value: (),
            }
        };
        let error = match expand_webapi_object(input) {
            Ok(_) => panic!("readonly native data property should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "`native_data_property` fields have no writable attribute; omit #[webapi(setter)] instead of using readonly"
        );
    }

    #[test]
    fn object_static_method_fields_are_rejected() {
        let input = syn::parse_quote! {
            #[webapi(plain, data_properties)]
            struct BadObject {
                #[webapi(static_method, callback = sample_callback)]
                create: (),
            }
        };
        let error = match expand_webapi_object(input) {
            Ok(_) => panic!("object static_method should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "object fields with #[webapi(...)] attributes cannot declare #[webapi(static_method)]"
        );
    }

    #[test]
    fn object_constant_fields_are_supported() {
        let input = syn::parse_quote! {
            #[webapi(plain, data_properties)]
            struct BadObject {
                #[webapi(constant = "READY", value = 4u32)]
                ready: (),
            }
        };
        expand_webapi_object(input).expect("object constant should expand");
    }

    #[test]
    fn function_template_alias_source_must_be_earlier_string_method() {
        let input = syn::parse_quote! {
            #[webapi(name = "Sample")]
            struct BadTemplate {
                #[webapi(alias = "entries", symbol = "iterator")]
                iterator: (),
                #[webapi(method, callback = sample_callback)]
                entries: (),
            }
        };
        let error = match expand_webapi_function_template(input) {
            Ok(_) => panic!("out-of-order template alias should be rejected"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "function template alias source must refer to an earlier string-named method"
        );

        let input = syn::parse_quote! {
            #[webapi(name = "Sample")]
            struct BadTemplate {
                #[webapi(method, symbol = "iterator", callback = sample_callback)]
                entries: (),
                #[webapi(alias = "entries", symbol = "asyncIterator")]
                async_iterator: (),
            }
        };
        let error = match expand_webapi_function_template(input) {
            Ok(_) => panic!("symbol method source should not be a template alias source"),
            Err(error) => error,
        };
        assert_eq!(
            error.to_string(),
            "function template alias source must refer to an earlier string-named method"
        );
    }
}
