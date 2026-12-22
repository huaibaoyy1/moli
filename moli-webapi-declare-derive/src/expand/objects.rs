fn single_lifetime_param(generics: &syn::Generics) -> Option<syn::Lifetime> {
    // Most object declarations carry exactly one lifetime, and that lifetime is
    // the V8 scope lifetime used by `v8::Local<'scope, T>` fields. In that common
    // case the derive can infer the generated `WebApiObjectDeclaration<'scope>`
    // impl. Declarations with multiple lifetimes stay explicit so data lifetimes
    // such as `&'tag str` are not accidentally treated as the V8 scope.
    let mut lifetimes = generics.params.iter().filter_map(|param| match param {
        GenericParam::Lifetime(param) => Some(param.lifetime.clone()),
        _ => None,
    });
    let lifetime = lifetimes.next()?;
    lifetimes.next().is_none().then_some(lifetime)
}

fn expand_object_field(
    declaration: &DeclaredField,
) -> Option<Result<proc_macro2::TokenStream, Error>> {
    let DeclaredField { field, attrs } = declaration;
    if !attrs.has_installation_kind() {
        if attrs.has_installation_attribute() {
            return Some(Err(Error::new(
                field.span(),
                "declaration-only fields cannot use #[webapi(...)] installation attributes; add an installation kind or remove the attributes",
            )));
        }
        return None;
    }
    if matches!(attrs.kind, FieldKind::StaticMethod) {
        return Some(Err(Error::new(
            field.span(),
            "object fields with #[webapi(...)] attributes cannot declare #[webapi(static_method)]",
        )));
    }
    if matches!(attrs.kind, FieldKind::IntrinsicDataProperty(_)) {
        return Some(Err(Error::new(
            field.span(),
            "`intrinsic_data_property` is only supported by WebApiFunctionTemplate",
        )));
    }
    if matches!(attrs.kind, FieldKind::Constant) {
        let name = match webapi_field_name(field, attrs.name.as_ref()) {
            Ok(name) => name,
            Err(error) => return Some(Err(error)),
        };
        let value = match expand_object_field_value(field, attrs, false) {
            Ok(value) => value,
            Err(error) => return Some(Err(error)),
        };
        return Some(Ok(quote! {
            #value
            ::moli_webapi_declare::define_declared_constant_property(
                scope,
                object,
                #name,
                __webapi_value_ref,
            )?;
        }));
    }
    if matches!(attrs.kind, FieldKind::Method) {
        return Some(expand_object_method_field(field, attrs));
    }
    if matches!(attrs.kind, FieldKind::AccessorProperty) {
        return Some(expand_accessor_property_field(field, attrs, quote!(object)));
    }
    if matches!(attrs.kind, FieldKind::NativeDataProperty) {
        return Some(expand_native_data_property_field(field, attrs));
    }
    if matches!(attrs.kind, FieldKind::Alias(_)) {
        return Some(expand_alias_field(field, attrs));
    }
    if matches!(attrs.kind, FieldKind::Prototype | FieldKind::ToStringTag) {
        let field_is_option = type_is_option(&field.ty);
        let optional = field_is_option && attrs.value.is_none() && attrs.init.is_none();
        let value = match expand_object_field_value(field, attrs, optional) {
            Ok(value) => value,
            Err(error) => return Some(Err(error)),
        };
        let bind_value = if matches!(attrs.kind, FieldKind::Prototype) {
            quote! {
                ::moli_webapi_declare::set_declared_prototype(
                    scope,
                    object,
                    __webapi_value_ref,
                )?;
            }
        } else {
            let attributes = to_string_tag_property_attributes(attrs);
            quote! {
                ::moli_webapi_declare::define_declared_to_string_tag_with_attributes(
                    scope,
                    object,
                    __webapi_value_ref,
                    #attributes,
                )?;
            }
        };
        if optional {
            return Some(Ok(quote! {
                if let ::std::option::Option::Some(__webapi_value_ref) = #value {
                    #bind_value
                }
            }));
        }
        return Some(Ok(quote! {
            #value
            #bind_value
        }));
    }
    // No installation kind means the field is intentionally not written to the
    // object. This allows declarations to carry Rust/V8 values used only while
    // generating methods or metadata. Keeping the skip here prevents accidental
    // own-data-property exposure on web-facing wrappers.
    if !matches!(
        attrs.kind,
        FieldKind::DataProperty | FieldKind::Hidden | FieldKind::Slot
    ) {
        return None;
    }
    let name = match webapi_field_name(field, attrs.name.as_ref()) {
        Ok(name) => name,
        Err(error) => return Some(Err(error)),
    };
    let field_is_option = type_is_option(&field.ty);
    let optional = field_is_option && attrs.value.is_none() && attrs.init.is_none();
    let value = match expand_object_field_value(field, attrs, optional) {
        Ok(value) => value,
        Err(error) => return Some(Err(error)),
    };
    let define_value = if matches!(attrs.kind, FieldKind::Slot) {
        quote! {
            ::moli_webapi_declare::define_declared_private_slot(
                scope,
                object,
                #name,
                __webapi_value_ref,
            )?;
        }
    } else if matches!(attrs.kind, FieldKind::Hidden) {
        let writable = syn::LitBool::new(!attrs.readonly, proc_macro2::Span::call_site());
        let configurable = syn::LitBool::new(!attrs.dont_delete, proc_macro2::Span::call_site());
        quote! {
            ::moli_webapi_declare::define_declared_hidden_property_with_descriptor(
                scope,
                object,
                #name,
                __webapi_value_ref,
                #writable,
                #configurable,
            )?;
        }
    } else {
        let (install, attributes) = if attrs.readonly || attrs.dont_delete {
            let attributes = property_attributes(attrs);
            (
                quote!(::moli_webapi_declare::define_declared_data_property_with_attributes),
                quote!(, #attributes),
            )
        } else if attrs.enumerable {
            (
                quote!(::moli_webapi_declare::define_declared_enumerable_data_property),
                quote!(),
            )
        } else {
            (
                quote!(::moli_webapi_declare::define_declared_data_property),
                quote!(),
            )
        };
        quote! {
            #install(scope, object, #name, __webapi_value_ref #attributes)?;
        }
    };
    if optional {
        return Some(Ok(quote! {
            if let ::std::option::Option::Some(__webapi_value_ref) = #value {
                #define_value
            }
        }));
    }
    Some(Ok(quote! {
        #value
        #define_value
    }))
}

fn expand_accessor_property_field(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
    object: proc_macro2::TokenStream,
) -> Result<proc_macro2::TokenStream, Error> {
    let key = webapi_field_key(field, attrs)?;
    let name = key.display_name;
    let property_key = key.property_key;
    if attrs.getter.is_some() && attrs.getter_value.is_some() {
        return Err(Error::new(
            field.span(),
            "`accessor_property` field cannot declare both #[webapi(getter = ...)] and #[webapi(getter_value = ...)]",
        ));
    }
    let (getter, setter) = expand_accessor_callbacks(attrs, false, |callback, is_setter, data| {
        let accessor_name = if is_setter { "setter" } else { "getter" };
        let function = expand_function_builder(callback, i32::from(is_setter), data, &name, attrs.error_context.as_ref().map(|context| (context, 3 + u32::from(is_setter))));
        quote! {
            #function.ok_or_else(|| {
                ::moli_webapi_declare::BindError::new(
                    ::std::format!("failed to build declared `{}` {}", #name, #accessor_name)
                )
            })?
        }
    });
    let getter = getter.or_else(|| attrs.getter_value.as_ref().map(|value| quote!(#value)))
        .ok_or_else(|| Error::new(
            field.span(),
            "`accessor_property` field requires #[webapi(getter = path)] or #[webapi(getter_value = expr)]",
        ))?;
    let attributes = property_attributes(attrs);
    let field_read = field
        .ident
        .as_ref()
        .map(|ident| quote!(let _ = &self.#ident;));
    Ok(quote! {
        #field_read
        let __webapi_getter = #getter;
        let __webapi_setter = #setter;
        ::moli_webapi_declare::define_declared_accessor_property_by_key(
            scope,
            #object,
            #property_key,
            #name,
            __webapi_getter,
            __webapi_setter,
            #attributes,
        )?;
    })
}

fn expand_native_data_property_field(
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
        .map(|ident| quote!(let _ = &self.#ident;));
    Ok(quote! {
        #field_read
        let __webapi_native_data_property_configuration = #configuration;
        object
            .set_native_data_property_with_configuration(
                scope,
                #property_key,
                __webapi_native_data_property_configuration,
            )
            .unwrap_or(false)
            .then_some(())
            .ok_or_else(|| {
                ::moli_webapi_declare::BindError::new(
                    ::std::format!("failed to define declared `{}` native data property", #name)
                )
            })?;
        let _ = #name;
    })
}

fn expand_object_method_field(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
) -> Result<proc_macro2::TokenStream, Error> {
    let key = webapi_field_key(field, attrs)?;
    let name = key.display_name;
    let property_key = key.property_key;
    let set_function_name = key.function_name.map(|function_name| {
        quote! {
            function.set_name(#function_name);
        }
    });
    let Some(callback) = attrs.callback.as_ref() else {
        return Err(Error::new(
            field.span(),
            "method field requires #[webapi(callback = path)]",
        ));
    };
    let length = attrs.length.unwrap_or(0);
    let enumerable = attrs.enumerable;
    let writable = !attrs.readonly;
    let configurable = !attrs.dont_delete;
    let callback = expand_callback(callback, attrs, false, false);
    let build_function = expand_function_builder(&callback, length, attrs.data.as_ref(), &name, attrs.error_context.as_ref().map(|context| (context, 2)));
    let install_method = quote! {
        let function = #build_function.ok_or_else(|| {
            ::moli_webapi_declare::BindError::new(
                ::std::format!("failed to build declared `{}` method", #name)
            )
        })?;
        #set_function_name
        let mut descriptor =
            ::moli_webapi_declare::v8::PropertyDescriptor::new_from_value_writable(
                function.into(),
                #writable,
            );
        descriptor.set_configurable(#configurable);
        descriptor.set_enumerable(#enumerable);
        object
            .define_property(
                scope,
                #property_key,
                &descriptor,
            )
            .unwrap_or(false)
            .then_some(())
            .ok_or_else(|| {
                ::moli_webapi_declare::BindError::new(
                    ::std::format!("failed to define declared `{}` method", #name)
                )
            })?;
    };
    let Some(ident) = field.ident.as_ref() else {
        return Ok(quote! {
            #install_method
        });
    };
    if type_is_option(&field.ty) {
        return Ok(quote! {
            if self.#ident.is_some() {
                #install_method
            }
        });
    }
    Ok(quote! {
        let _ = &self.#ident;
        #install_method
    })
}

fn expand_alias_field(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
) -> Result<proc_macro2::TokenStream, Error> {
    let key = webapi_field_key(field, attrs)?;
    let name = key.display_name;
    let property_key = key.property_key;
    let FieldKind::Alias(source_name) = &attrs.kind else {
        return Err(Error::new(
            field.span(),
            "alias field requires a source name",
        ));
    };
    let enumerable = syn::LitBool::new(attrs.enumerable, proc_macro2::Span::call_site());
    let writable = syn::LitBool::new(!attrs.readonly, proc_macro2::Span::call_site());
    let configurable = syn::LitBool::new(!attrs.dont_delete, proc_macro2::Span::call_site());
    let field_read = field
        .ident
        .as_ref()
        .map(|ident| quote!(let _ = &self.#ident;));
    let optional = type_is_option(&field.ty);
    let install_alias = quote! {
        let __webapi_alias_source_key =
            ::moli_webapi_declare::__private::v8str(scope, #source_name);
        object
            .has_own_property(scope, __webapi_alias_source_key.into())
            .unwrap_or(false)
            .then_some(())
            .ok_or_else(|| {
                ::moli_webapi_declare::BindError::new(
                    ::std::format!(
                        "failed to find declared alias source `{}` for `{}`",
                        #source_name,
                        #name
                    )
                )
            })?;
        let __webapi_alias_value = object
            .get(scope, __webapi_alias_source_key.into())
            .ok_or_else(|| {
                ::moli_webapi_declare::BindError::new(
                    ::std::format!(
                        "failed to read declared alias source `{}` for `{}`",
                        #source_name,
                        #name
                    )
                )
            })?;
        let mut descriptor =
            ::moli_webapi_declare::v8::PropertyDescriptor::new_from_value_writable(
                __webapi_alias_value,
                #writable,
            );
        descriptor.set_configurable(#configurable);
        descriptor.set_enumerable(#enumerable);
        object
            .define_property(scope, #property_key, &descriptor)
            .unwrap_or(false)
            .then_some(())
            .ok_or_else(|| {
                ::moli_webapi_declare::BindError::new(
                    ::std::format!("failed to define declared `{}` alias", #name)
                )
            })?;
    };
    if optional {
        let Some(ident) = field.ident.as_ref() else {
            return Err(Error::new(
                field.span(),
                "optional alias field requires a field name",
            ));
        };
        return Ok(quote! {
            if self.#ident.is_some() {
                #install_alias
            }
        });
    }
    Ok(quote! {
        #field_read
        #install_alias
    })
}

