pub(crate) fn parse_object_attrs(attrs: &[syn::Attribute]) -> Result<ObjectAttrs, Error> {
    let mut parsed = ObjectAttrs::default();
    let mut interface_receiver = None;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("webapi")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("receiver") {
                if meta.input.peek(Token![=]) {
                    parsed.receiver = Some(meta.value()?.parse()?);
                } else {
                    interface_receiver = Some(meta.path.span());
                }
                return Ok(());
            }
            if meta.path.is_ident("interface")
                || meta.path.is_ident("plain")
                || meta.path.is_ident("dictionary")
                || meta.path.is_ident("fragment")
            {
                if parsed.role.is_some() {
                    return Err(meta.error("choose one object role: interface, plain, or fragment"));
                }
                parsed.role = Some(if meta.path.is_ident("interface") {
                    ObjectRole::Instance(meta.value()?.parse()?)
                } else if meta.path.is_ident("plain") {
                    ObjectRole::Plain
                } else if meta.path.is_ident("dictionary") {
                    ObjectRole::Dictionary
                } else {
                    ObjectRole::Fragment
                });
                return Ok(());
            }
            if meta.path.is_ident("prototype") {
                parsed.prototype = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("error_context") {
                parsed.error_context = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("own_to_string_tag") {
                parsed.own_to_string_tag = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("fallback_to_string_tag") {
                parsed.fallback_to_string_tag = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("readonly_to_string_tag") {
                parsed.readonly_to_string_tag = true;
                return Ok(());
            }
            if meta.path.is_ident("scope_lifetime") {
                parsed.scope_lifetime = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("require_prototype") {
                parsed.require_prototype = true;
                return Ok(());
            }
            if meta.path.is_ident("rename_all") {
                let value: LitStr = meta.value()?.parse()?;
                parsed.rename_all = parse_rename_rule(&value)?;
                return Ok(());
            }
            if meta.path.is_ident("data_properties") {
                parsed.default_data_properties = true;
                return Ok(());
            }
            if meta.path.is_ident("enumerable") {
                parsed.default_enumerable = true;
                return Ok(());
            }
            if meta.path.is_ident("no_dynamic_constructor") {
                parsed.no_dynamic_constructor = true;
                return Ok(());
            }
            Err(meta.error("unsupported #[webapi(...)] object attribute"))
        })?;
    }
    resolve_interface_receiver(
        &mut parsed.receiver,
        parsed.role.as_ref().and_then(ObjectRole::interface),
        interface_receiver,
    )?;
    Ok(parsed)
}

pub(crate) fn parse_function_template_attrs(
    attrs: &[syn::Attribute],
) -> Result<FunctionTemplateAttrs, Error> {
    let mut parsed = FunctionTemplateAttrs::default();
    let mut interface_receiver = None;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("webapi")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("receiver") {
                if meta.input.peek(Token![=]) {
                    parsed.receiver = Some(meta.value()?.parse()?);
                } else {
                    interface_receiver = Some(meta.path.span());
                }
                return Ok(());
            }
            if meta.path.is_ident("interface") {
                parsed.interface = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("name") {
                parsed.name = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("constructor") {
                let value: LitStr = meta.value()?.parse()?;
                parsed.constructor = Some(match value.value().as_str() {
                    "illegal" => ConstructorAttr::Illegal,
                    _ => return Err(Error::new(value.span(), "unsupported constructor kind")),
                });
                return Ok(());
            }
            if meta.path.is_ident("constructor_callback") {
                parsed.constructor = Some(ConstructorAttr::Callback(meta.value()?.parse()?));
                return Ok(());
            }
            if meta.path.is_ident("constructor_length") {
                let length: LitInt = meta.value()?.parse()?;
                parsed.constructor_length = Some(length.base10_parse()?);
                return Ok(());
            }
            if meta.path.is_ident("intrinsic_prototype_parent") {
                parsed
                    .intrinsic_prototype_parent
                    .replace(meta.value()?.parse()?)
                    .is_none()
                    .then_some(())
                    .ok_or_else(|| {
                        meta.error(
                            "function template intrinsic_prototype_parent can only be specified once",
                        )
                    })?;
                return Ok(());
            }
            if meta.path.is_ident("prototype_to_string_tag") {
                parsed
                    .prototype_to_string_tag
                    .replace(meta.value()?.parse()?)
                    .is_none()
                    .then_some(())
                    .ok_or_else(|| {
                        meta.error(
                            "function template prototype_to_string_tag can only be specified once",
                        )
                    })?;
                return Ok(());
            }
            if meta.path.is_ident("readonly_prototype") {
                parsed.readonly_prototype = true;
                return Ok(());
            }
            if meta.path.is_ident("rename_all") {
                let value: LitStr = meta.value()?.parse()?;
                parsed.rename_all = parse_rename_rule(&value)?;
                return Ok(());
            }
            if meta.path.is_ident("enumerable") {
                parsed.default_enumerable = true;
                return Ok(());
            }
            Err(meta.error("unsupported #[webapi(...)] function template attribute"))
        })?;
    }
    resolve_interface_receiver(
        &mut parsed.receiver,
        parsed.interface.as_ref(),
        interface_receiver,
    )?;
    if parsed.receiver.is_none()
        && let Some(interface) = parsed.interface.as_ref()
    {
        parsed.receiver = Some(syn::parse_quote!(#interface::is_instance));
    }
    Ok(parsed)
}

fn parse_rename_rule(value: &LitStr) -> Result<RenameRule, Error> {
    match value.value().as_str() {
        "none" => Ok(RenameRule::None),
        _ => Err(Error::new(
            value.span(),
            "unsupported rename_all rule; field names are camelCase by default, use rename_all = \"none\" only for explicit Rust spelling",
        )),
    }
}

