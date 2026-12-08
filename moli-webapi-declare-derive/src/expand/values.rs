fn property_attributes(attrs: &crate::attrs::FieldAttrs) -> proc_macro2::TokenStream {
    let mut property_attributes = if attrs.enumerable {
        quote!(::moli_webapi_declare::v8::PropertyAttribute::NONE)
    } else {
        quote!(::moli_webapi_declare::v8::PropertyAttribute::DONT_ENUM)
    };
    if attrs.readonly {
        property_attributes = quote! {
            #property_attributes
                | ::moli_webapi_declare::v8::PropertyAttribute::READ_ONLY
        };
    }
    if attrs.dont_delete {
        property_attributes = quote! {
            #property_attributes
                | ::moli_webapi_declare::v8::PropertyAttribute::DONT_DELETE
        };
    }
    property_attributes
}

fn constant_property_attributes() -> proc_macro2::TokenStream {
    quote! {
        ::moli_webapi_declare::webidl_constant_property_attributes()
    }
}

fn to_string_tag_property_attributes(attrs: &crate::attrs::FieldAttrs) -> proc_macro2::TokenStream {
    let mut property_attributes = quote!(::moli_webapi_declare::v8::PropertyAttribute::DONT_ENUM);
    if attrs.readonly {
        property_attributes = quote! {
            #property_attributes
                | ::moli_webapi_declare::v8::PropertyAttribute::READ_ONLY
        };
    }
    if attrs.dont_delete {
        property_attributes = quote! {
            #property_attributes
                | ::moli_webapi_declare::v8::PropertyAttribute::DONT_DELETE
        };
    }
    property_attributes
}

fn webapi_field_key(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
) -> Result<WebApiFieldKey, Error> {
    let mut key = if let Some(symbol) = attrs.symbol.as_ref() {
        webapi_symbol_field_key(symbol)?
    } else {
        let name = webapi_field_name(field, attrs.name.as_ref())?;
        let name_literal = webapi_field_name_literal(attrs.name.as_ref());
        WebApiFieldKey {
            display_name: name.clone(),
            display_name_literal: name_literal,
            property_key: quote!(::moli_webapi_declare::__private::v8str(scope, #name).into()),
            function_name: Some(quote!(
                ::moli_webapi_declare::__private::v8str(scope, #name)
            )),
            shared_template_method_name: Some(name),
        }
    };
    if let Some(function_name) = attrs.function_name.as_ref() {
        key.function_name = Some(quote!(
            ::moli_webapi_declare::__private::v8str(scope, #function_name)
        ));
        key.shared_template_method_name = None;
    }
    Ok(key)
}

fn webapi_symbol_field_key(symbol: &LitStr) -> Result<WebApiFieldKey, Error> {
    match symbol.value().as_str() {
        "iterator" => {
            let display_name = LitStr::new("[Symbol.iterator]", symbol.span());
            Ok(WebApiFieldKey {
                display_name: quote!(#display_name),
                display_name_literal: Some(display_name),
                property_key: quote!(::moli_webapi_declare::v8::Symbol::get_iterator(scope).into()),
                function_name: None,
                shared_template_method_name: None,
            })
        }
        "asyncIterator" => {
            let display_name = LitStr::new("[Symbol.asyncIterator]", symbol.span());
            Ok(WebApiFieldKey {
                display_name: quote!(#display_name),
                display_name_literal: Some(display_name),
                property_key: quote!(
                    ::moli_webapi_declare::v8::Symbol::get_async_iterator(scope).into()
                ),
                function_name: None,
                shared_template_method_name: None,
            })
        }
        "toStringTag" => {
            let display_name = LitStr::new("[Symbol.toStringTag]", symbol.span());
            Ok(WebApiFieldKey {
                display_name: quote!(#display_name),
                display_name_literal: Some(display_name),
                property_key: quote!(
                    ::moli_webapi_declare::v8::Symbol::get_to_string_tag(scope).into()
                ),
                function_name: None,
                shared_template_method_name: None,
            })
        }
        _ => Err(Error::new(symbol.span(), "unsupported Web API symbol key")),
    }
}

fn webapi_field_name(
    field: &Field,
    explicit: Option<&syn::Expr>,
) -> Result<proc_macro2::TokenStream, Error> {
    let name = explicit.ok_or_else(|| Error::new(field.span(), "webapi field requires a name"))?;
    Ok(quote!(#name))
}

fn webapi_field_name_literal(explicit: Option<&syn::Expr>) -> Option<LitStr> {
    match explicit {
        Some(syn::Expr::Lit(syn::ExprLit {
            lit: Lit::Str(name),
            ..
        })) => Some(name.clone()),
        _ => None,
    }
}

fn implicit_field_name(field: &Field, rename_all: RenameRule) -> Result<LitStr, Error> {
    let ident = field
        .ident
        .as_ref()
        .ok_or_else(|| Error::new(field.span(), "object field requires a name"))?;
    let name = ident.to_string();
    let name = name.strip_prefix("r#").unwrap_or(&name);
    let name = name.strip_prefix('_').unwrap_or(name);
    if name.is_empty() {
        return Err(Error::new(field.span(), "webapi field requires a name"));
    }
    Ok(LitStr::new(
        &apply_rename_rule(name, rename_all),
        ident.span(),
    ))
}

fn apply_rename_rule(name: &str, rename_all: RenameRule) -> String {
    match rename_all {
        RenameRule::None => name.to_owned(),
        RenameRule::CamelCase => snake_to_camel_case(name),
    }
}

fn snake_to_camel_case(name: &str) -> String {
    let mut output = String::with_capacity(name.len());
    let mut uppercase_next = false;
    for character in name.chars() {
        if character == '_' {
            uppercase_next = !output.is_empty();
            continue;
        }
        if uppercase_next {
            if character.is_alphabetic() {
                output.extend(character.to_uppercase());
                uppercase_next = false;
            } else {
                output.push(character);
            }
        } else {
            output.push(character);
        }
    }
    output
}

fn expand_object_field_value(
    field: &Field,
    attrs: &crate::attrs::FieldAttrs,
    optional: bool,
) -> Result<proc_macro2::TokenStream, Error> {
    if let Some(value) = attrs.value.as_ref() {
        let field_read = field
            .ident
            .as_ref()
            .map(|ident| quote!(let _ = &self.#ident;));
        return Ok(quote! {
            #field_read
            let __webapi_value = (#value);
            let __webapi_value_ref = &__webapi_value;
        });
    }
    if let Some(init) = attrs.init.as_ref() {
        let field_read = field
            .ident
            .as_ref()
            .map(|ident| quote!(let _ = &self.#ident;));
        let value = match init {
            ValueInitAttr::Null => quote!(::moli_webapi_declare::v8::null(scope)),
            ValueInitAttr::Object => quote!(::moli_webapi_declare::v8::Object::new(scope)),
            ValueInitAttr::NullObject => quote!({
                let object = ::moli_webapi_declare::v8::Object::new(scope);
                let null = ::moli_webapi_declare::v8::null(scope);
                let _ = object.set_prototype(scope, null.into());
                object
            }),
            ValueInitAttr::Array => quote!(::moli_webapi_declare::v8::Array::new(scope, 0)),
            ValueInitAttr::Undefined => quote!(::moli_webapi_declare::v8::undefined(scope)),
            ValueInitAttr::True => quote!(::moli_webapi_declare::v8::Boolean::new(scope, true)),
            ValueInitAttr::False => quote!(::moli_webapi_declare::v8::Boolean::new(scope, false)),
            ValueInitAttr::Zero => quote!(::moli_webapi_declare::v8::Number::new(scope, 0.0)),
            ValueInitAttr::EmptyString => quote!(::moli_webapi_declare::v8::String::empty(scope)),
            ValueInitAttr::String(value) => {
                let field_name = field
                    .ident
                    .as_ref()
                    .map(|ident| ident.to_string())
                    .unwrap_or_else(|| "<unnamed>".to_string());
                let field_name = LitStr::new(&field_name, field.span());
                quote! {
                    ::moli_webapi_declare::WebApiValue::to_v8_value(&#value, scope)
                        .ok_or_else(|| ::moli_webapi_declare::BindError::new(
                            ::std::format!("failed to convert declared `{}` initializer", #field_name)
                        ))?
                }
            }
        };
        return Ok(quote! {
            #field_read
            let __webapi_value = #value;
            let __webapi_value_ref = &__webapi_value;
        });
    }

    if matches!(attrs.kind, FieldKind::DataProperty | FieldKind::Hidden)
        || matches!(
            attrs.kind,
            FieldKind::Slot | FieldKind::Prototype | FieldKind::ToStringTag
        )
    {
        let Some(ident) = field.ident.as_ref() else {
            return Err(Error::new(field.span(), "object field requires a name"));
        };
        if optional {
            return Ok(quote! {
                self.#ident.as_ref()
            });
        }
        return Ok(quote! {
            let __webapi_value_ref = &self.#ident;
        });
    }
    Err(Error::new(
        field.span(),
        "object field requires #[webapi(value = expr)]",
    ))
}

fn type_is_option(ty: &Type) -> bool {
    let Type::Path(path) = ty else {
        return false;
    };
    path.qself.is_none()
        && path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Option")
}

fn type_is_unit(ty: &Type) -> bool {
    matches!(ty, Type::Tuple(tuple) if tuple.elems.is_empty())
}

fn named_fields(data: &Data) -> Result<Vec<Field>, Error> {
    match data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => Ok(fields.named.iter().cloned().collect()),
            _ => Err(Error::new(
                data.struct_token.span(),
                "expected a struct with named fields",
            )),
        },
        _ => Err(Error::new(
            proc_macro2::Span::call_site(),
            "expected a struct",
        )),
    }
}

