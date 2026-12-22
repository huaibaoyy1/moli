struct FunctionTemplateFieldExpansions {
    template_methods: Vec<proc_macro2::TokenStream>,
    prototype_methods: Vec<proc_macro2::TokenStream>,
    prototype_member_names: Vec<Option<LitStr>>,
}

fn expand_function_template_fields(
    fields: &[DeclaredField],
    template_name: &proc_macro2::TokenStream,
) -> Result<FunctionTemplateFieldExpansions, Error> {
    let mut template_methods = Vec::new();
    let mut prototype_methods = Vec::new();
    let mut prototype_member_names = Vec::new();
    let mut method_bindings = HashMap::new();
    for (index, DeclaredField { field, attrs }) in fields.iter().enumerate() {
        prototype_member_names.resize(prototype_methods.len(), None);
        prototype_member_names.push(webapi_field_name_literal(attrs.name.as_ref()));
        if matches!(attrs.kind, FieldKind::Constant) {
            template_methods.push(expand_function_template_constant_field(
                field,
                attrs,
                quote!(template),
            )?);
            prototype_methods.push(expand_function_template_constant_field(
                field,
                attrs,
                quote!(prototype),
            )?);
            continue;
        }
        if matches!(attrs.kind, FieldKind::StaticMethod) {
            let binding = format_ident!("__webapi_template_static_method_{index}");
            template_methods.push(expand_function_template_method_field(
                field,
                attrs,
                template_name,
                binding,
            )?);
            continue;
        }
        if matches!(attrs.kind, FieldKind::Method) {
            let binding = format_ident!("__webapi_template_method_{index}");
            if attrs.symbol.is_none()
                && let Some(name) = webapi_field_name_literal(attrs.name.as_ref())
            {
                method_bindings.insert(name.value(), binding.clone());
            }
            prototype_methods.push(expand_function_template_method_field(
                field,
                attrs,
                template_name,
                binding,
            )?);
            continue;
        }
        if matches!(attrs.kind, FieldKind::AccessorProperty) {
            prototype_methods.push(expand_function_template_accessor_property_field(
                field,
                attrs,
                template_name,
            )?);
            continue;
        }
        if matches!(attrs.kind, FieldKind::NativeDataProperty) {
            prototype_methods.push(expand_function_template_native_data_property_field(
                field, attrs,
            )?);
            continue;
        }
        if matches!(attrs.kind, FieldKind::IntrinsicDataProperty(_)) {
            prototype_methods.push(expand_function_template_intrinsic_data_property_field(
                field, attrs,
            )?);
            continue;
        }
        if matches!(attrs.kind, FieldKind::Alias(_)) {
            prototype_methods.push(expand_function_template_alias_field(
                field,
                attrs,
                &method_bindings,
            )?);
            continue;
        }
        if attrs.has_installation_kind() || attrs.has_installation_attribute() {
            return Err(Error::new(
                field.span(),
                "function template fields with #[webapi(...)] attributes must declare #[webapi(method)], #[webapi(static_method)], #[webapi(accessor_property)], #[webapi(native_data_property)], #[webapi(intrinsic_data_property = ...)], #[webapi(constant)], or #[webapi(alias = ...)]",
            ));
        }
    }
    prototype_member_names.truncate(prototype_methods.len());
    Ok(FunctionTemplateFieldExpansions {
        template_methods,
        prototype_methods,
        prototype_member_names,
    })
}

fn expand_function_template_constant_field(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
    template: proc_macro2::TokenStream,
) -> Result<proc_macro2::TokenStream, Error> {
    let key = webapi_field_key(field, attrs)?;
    let name = key.display_name;
    let property_key = key.property_key;
    let Some(value) = attrs.value.as_ref() else {
        return Err(Error::new(
            field.span(),
            "constant field requires #[webapi(value = expr)]",
        ));
    };
    let attributes = constant_property_attributes();
    let attributes = if attrs.dont_delete { quote!(#attributes | ::moli_webapi_declare::v8::PropertyAttribute::DONT_DELETE) } else { attributes };
    let field_read = field
        .ident
        .as_ref()
        .map(|ident| quote!(let _ = ::std::stringify!(#ident);));
    Ok(quote! {
        #field_read
        let __webapi_constant_value = (#value);
        let __webapi_constant_v8_value =
            ::moli_webapi_declare::WebApiTemplateValue::to_v8_template_value(
                &__webapi_constant_value,
                scope,
            )
            .expect("failed to convert Web API constant value");
        #template.set_with_attr(
            #property_key,
            __webapi_constant_v8_value.into(),
            #attributes,
        );
        let _ = #name;
    })
}

fn expand_function_template_method_field(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
    template_name: &proc_macro2::TokenStream,
    binding: syn::Ident,
) -> Result<proc_macro2::TokenStream, Error> {
    let key = webapi_field_key(field, attrs)?;
    let name = key.display_name;
    let (property_key, function_name) = expand_template_method_key(
        key.property_key,
        key.function_name,
        key.shared_template_method_name,
    );
    let (target, install, missing_callback) = if matches!(attrs.kind, FieldKind::StaticMethod) {
        (
            quote!(template),
            quote!(::moli_webapi_declare::__private::install_function_template_static_method),
            "static method field requires #[webapi(callback = path)]",
        )
    } else {
        (
            quote!(prototype),
            quote!(::moli_webapi_declare::__private::install_function_template_method),
            "method field requires #[webapi(callback = path)]",
        )
    };
    let Some(callback) = attrs.callback.as_ref() else {
        return Err(Error::new(field.span(), missing_callback));
    };
    let length = attrs.length.unwrap_or(0);
    let attributes = property_attributes(attrs);
    let template_debug = !matches!(attrs.kind, FieldKind::StaticMethod);
    let debug = template_debug.then(|| debug_member(callback, attrs, false)).flatten();
    let callback = expand_callback(callback, attrs, false, template_debug);
    let member = expand_template_function_member(
        &callback,
        length,
        attrs.data.as_ref(),
        template_name,
        &name,
        function_name,
        debug,
    );
    let field_read = field
        .ident
        .as_ref()
        .map(|ident| quote!(let _ = ::std::stringify!(#ident);));
    Ok(quote! {
        #field_read
        #property_key
        let __webapi_member = #member;
        let #binding = #install(
            scope,
            #target,
            __webapi_property_key,
            __webapi_member,
            #attributes,
        );
        let _ = #name;
    })
}

fn expand_template_method_key(
    property_key: proc_macro2::TokenStream,
    function_name: Option<proc_macro2::TokenStream>,
    shared_name: Option<proc_macro2::TokenStream>,
) -> (proc_macro2::TokenStream, proc_macro2::TokenStream) {
    if let Some(shared_name) = shared_name {
        return (
            quote! {
                let __webapi_property_name =
                    ::moli_webapi_declare::__private::v8str(scope, #shared_name);
                let __webapi_property_key: ::moli_webapi_declare::v8::Local<
                    's,
                    ::moli_webapi_declare::v8::Name,
                > = __webapi_property_name.into();
            },
            quote!(::std::option::Option::Some(__webapi_property_name)),
        );
    }

    let function_name = function_name
        .map(|function_name| quote!(::std::option::Option::Some(#function_name)))
        .unwrap_or_else(|| quote!(::std::option::Option::None));
    (
        quote! {
            let __webapi_property_key: ::moli_webapi_declare::v8::Local<
                's,
                ::moli_webapi_declare::v8::Name,
            > = #property_key;
        },
        function_name,
    )
}

fn expand_function_template_accessor_property_field(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
    template_name: &proc_macro2::TokenStream,
) -> Result<proc_macro2::TokenStream, Error> {
    let key = webapi_field_key(field, attrs)?;
    let getter_class_name = expand_template_accessor_class_name(
        "get",
        &key.display_name,
        key.display_name_literal.as_ref(),
    );
    let setter_class_name = expand_template_accessor_class_name(
        "set",
        &key.display_name,
        key.display_name_literal.as_ref(),
    );
    let name = key.display_name;
    let property_key = key.property_key;
    let (getter_member, setter) = expand_accessor_callbacks(attrs, true, |callback, is_setter, data| {
        let class_name = if is_setter {
            &setter_class_name
        } else {
            &getter_class_name
        };
        let path = if is_setter { &attrs.setter } else { &attrs.getter };
        let debug = path.as_ref().and_then(|path| debug_member(path, attrs, is_setter));
        expand_template_function_member(
            callback,
            i32::from(is_setter),
            data,
            template_name,
            &name,
            quote!(#class_name),
            debug,
        )
    });
    let Some(getter_member) = getter_member else {
        return Err(Error::new(
            field.span(),
            "`accessor_property` field requires #[webapi(getter = path)]",
        ));
    };
    let attributes = property_attributes(attrs);
    let field_read = field
        .ident
        .as_ref()
        .map(|ident| quote!(let _ = ::std::stringify!(#ident);));
    Ok(quote! {
        #field_read
        let __webapi_property_key: ::moli_webapi_declare::v8::Local<
            's,
            ::moli_webapi_declare::v8::Name,
        > = #property_key;
        let __webapi_getter = #getter_member;
        let __webapi_setter: ::std::option::Option<
            ::moli_webapi_declare::__private::FunctionTemplateMember<'s>,
        > = #setter;
        ::moli_webapi_declare::__private::install_function_template_accessor(
            scope,
            prototype,
            __webapi_property_key,
            __webapi_getter,
            __webapi_setter,
            #attributes,
        );
        let _ = #name;
    })
}

fn expand_template_accessor_class_name(
    prefix: &str,
    display_name: &proc_macro2::TokenStream,
    display_name_literal: Option<&LitStr>,
) -> proc_macro2::TokenStream {
    if let Some(display_name_literal) = display_name_literal {
        let class_name = LitStr::new(
            &format!("{prefix} {}", display_name_literal.value()),
            display_name_literal.span(),
        );
        return quote!(::moli_webapi_declare::v8::String::new(scope, #class_name));
    }

    let format_string = LitStr::new(&format!("{prefix} {{}}"), proc_macro2::Span::call_site());
    quote! {
        {
            let __webapi_accessor_name = ::std::format!(#format_string, #display_name);
            ::moli_webapi_declare::v8::String::new(scope, &__webapi_accessor_name)
        }
    }
}

fn expand_function_template_native_data_property_field(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
) -> Result<proc_macro2::TokenStream, Error> {
    let key = webapi_field_key(field, attrs)?;
    let name = key.display_name;
    let property_key = key.property_key;
    let configuration = expand_native_data_property_configuration(field, attrs)?;
    let field_read = field
        .ident
        .as_ref()
        .map(|ident| quote!(let _ = ::std::stringify!(#ident);));
    Ok(quote! {
        #field_read
        let __webapi_native_data_property_configuration = #configuration;
        prototype.set_native_data_property_with_configuration(
            #property_key,
            __webapi_native_data_property_configuration,
        );
        let _ = #name;
    })
}

fn expand_function_template_intrinsic_data_property_field(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
) -> Result<proc_macro2::TokenStream, Error> {
    let key = webapi_field_key(field, attrs)?;
    let name = key.display_name;
    let property_key = key.property_key;
    let FieldKind::IntrinsicDataProperty(intrinsic) = &attrs.kind else {
        return Err(Error::new(
            field.span(),
            "function template intrinsic data property requires an intrinsic value",
        ));
    };
    let attributes = property_attributes(attrs);
    let field_read = field
        .ident
        .as_ref()
        .map(|ident| quote!(let _ = ::std::stringify!(#ident);));
    Ok(quote! {
        #field_read
        prototype.set_intrinsic_data_property(
            #property_key,
            #intrinsic,
            #attributes,
        );
        let _ = #name;
    })
}

fn expand_function_template_alias_field(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
    method_bindings: &HashMap<String, syn::Ident>,
) -> Result<proc_macro2::TokenStream, Error> {
    if attrs.callback.is_some()
        || attrs.getter.is_some()
        || attrs.setter.is_some()
        || attrs.function_name.is_some()
        || attrs.length.is_some()
        || attrs.data.is_some()
        || attrs.value.is_some()
        || attrs.init.is_some()
    {
        return Err(Error::new(
            field.span(),
            "function template alias fields cannot define callbacks, function metadata, data, or values",
        ));
    }
    let FieldKind::Alias(source_name) = &attrs.kind else {
        return Err(Error::new(
            field.span(),
            "function template alias field requires a source name",
        ));
    };
    let Some(source_binding) = method_bindings.get(&source_name.value()) else {
        return Err(Error::new(
            source_name.span(),
            "function template alias source must refer to an earlier string-named method",
        ));
    };
    let key = webapi_field_key(field, attrs)?;
    let name = key.display_name;
    let property_key = key.property_key;
    let attributes = property_attributes(attrs);
    let field_read = field
        .ident
        .as_ref()
        .map(|ident| quote!(let _ = ::std::stringify!(#ident);));
    Ok(quote! {
        #field_read
        prototype.set_with_attr(
            #property_key,
            #source_binding.into(),
            #attributes,
        );
        let _ = #name;
    })
}

