#[cfg(test)]
pub(crate) fn parse_field_attrs(field: &Field) -> Result<FieldAttrs, Error> {
    parse_field_attrs_with_defaults(field, FieldDefaults::default())
}

/// 解析成员策略并继承原生接口元数据，避免运行时从可变的 JS 原型推断错误上下文。
///
/// 参数：`field` 是成员字段；`defaults` 是声明所属接口及描述符默认值。
/// 返回值：经校验的成员属性。
/// 错误：不支持或互相冲突的属性返回 `syn::Error`。
/// 注意事项：接口元数据只供生成 receiver 拒绝文本，不改变回调数据与静态方法策略。
pub(crate) fn parse_field_attrs_with_defaults(
    field: &Field,
    defaults: FieldDefaults<'_>,
) -> Result<FieldAttrs, Error> {
    let mut parsed = FieldAttrs { interface: defaults.interface.cloned(), error_context: defaults.error_context.cloned(), checks_arguments: defaults.checks_arguments, ..FieldAttrs::default() };
    for attr in field
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("webapi"))
    {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("receiver") {
                if parsed.receiver.replace(meta.value()?.parse()?).is_some() {
                    return Err(meta.error("field receiver can only be specified once"));
                }
                return Ok(());
            }
            if meta.path.is_ident("returns_promise") {
                parsed.returns_promise = true;
                if meta.input.peek(Token![=]) {
                    let mode: syn::Ident = meta.value()?.parse()?;
                    if mode != "raw" { return Err(meta.error("returns_promise only accepts `raw`")); }
                    parsed.raw_promise = true;
                }
                return Ok(());
            }
            if meta.path.is_ident("self_checked") {
                parsed.self_checked = true;
                return Ok(());
            }
            if meta.path.is_ident("method") {
                parsed.set_kind(FieldKind::Method, meta.path.span())?;
                if meta.input.peek(Token![=]) {
                    set_field_name(&mut parsed.name, meta.value()?.parse()?, meta.path.span())?;
                }
                return Ok(());
            }
            if meta.path.is_ident("static_method") {
                parsed.set_kind(FieldKind::StaticMethod, meta.path.span())?;
                if meta.input.peek(Token![=]) {
                    set_field_name(&mut parsed.name, meta.value()?.parse()?, meta.path.span())?;
                }
                return Ok(());
            }
            if meta.path.is_ident("constant") {
                parsed.set_kind(FieldKind::Constant, meta.path.span())?;
                if meta.input.peek(Token![=]) {
                    set_field_name(&mut parsed.name, meta.value()?.parse()?, meta.path.span())?;
                }
                return Ok(());
            }
            if meta.path.is_ident("accessor_property") {
                parsed.set_kind(FieldKind::AccessorProperty, meta.path.span())?;
                if meta.input.peek(Token![=]) {
                    set_field_name(&mut parsed.name, meta.value()?.parse()?, meta.path.span())?;
                }
                return Ok(());
            }
            if meta.path.is_ident("native_data_property") {
                parsed.set_kind(FieldKind::NativeDataProperty, meta.path.span())?;
                if meta.input.peek(Token![=]) {
                    set_field_name(&mut parsed.name, meta.value()?.parse()?, meta.path.span())?;
                }
                return Ok(());
            }
            if meta.path.is_ident("intrinsic_data_property") {
                parsed.set_kind(
                    FieldKind::IntrinsicDataProperty(meta.value()?.parse()?),
                    meta.path.span(),
                )?;
                return Ok(());
            }
            if meta.path.is_ident("data_property") {
                parsed.set_kind(FieldKind::DataProperty, meta.path.span())?;
                if meta.input.peek(Token![=]) {
                    set_field_name(&mut parsed.name, meta.value()?.parse()?, meta.path.span())?;
                }
                return Ok(());
            }
            if meta.path.is_ident("alias") {
                parsed.set_kind(FieldKind::Alias(meta.value()?.parse()?), meta.path.span())?;
                return Ok(());
            }
            if meta.path.is_ident("enumerable") {
                parsed.enumerable = true;
                return Ok(());
            }
            if meta.path.is_ident("hidden") {
                parsed.set_kind(FieldKind::Hidden, meta.path.span())?;
                if meta.input.peek(Token![=]) {
                    set_field_name(&mut parsed.name, meta.value()?.parse()?, meta.path.span())?;
                }
                return Ok(());
            }
            if meta.path.is_ident("slot") {
                parsed.set_kind(FieldKind::Slot, meta.path.span())?;
                if meta.input.peek(Token![=]) {
                    set_field_name(&mut parsed.name, meta.value()?.parse()?, meta.path.span())?;
                }
                return Ok(());
            }
            if meta.path.is_ident("prototype") {
                if meta.input.peek(Token![=]) {
                    return Err(meta.error("field prototype uses #[webapi(prototype)]"));
                }
                parsed.set_kind(FieldKind::Prototype, meta.path.span())?;
                return Ok(());
            }
            if meta.path.is_ident("to_string_tag") {
                if meta.input.peek(Token![=]) {
                    return Err(meta.error("field to_string_tag uses #[webapi(to_string_tag)]"));
                }
                parsed.set_kind(FieldKind::ToStringTag, meta.path.span())?;
                return Ok(());
            }
            if meta.path.is_ident("readonly") {
                parsed.readonly = true;
                return Ok(());
            }
            if meta.path.is_ident("dont_delete") {
                parsed.dont_delete = true;
                return Ok(());
            }
            if meta.path.is_ident("name") {
                set_field_name(&mut parsed.name, meta.value()?.parse()?, meta.path.span())?;
                return Ok(());
            }
            if meta.path.is_ident("symbol") {
                if parsed.symbol.replace(meta.value()?.parse()?).is_some() {
                    return Err(meta.error("field symbol can only be specified once"));
                }
                return Ok(());
            }
            if meta.path.is_ident("function_name") {
                if parsed
                    .function_name
                    .replace(meta.value()?.parse()?)
                    .is_some()
                {
                    return Err(meta.error("field function_name can only be specified once"));
                }
                return Ok(());
            }
            if meta.path.is_ident("length") {
                let length: LitInt = meta.value()?.parse()?;
                parsed.length = Some(length.base10_parse()?);
                return Ok(());
            }
            if meta.path.is_ident("callback") {
                parsed.callback = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("getter") {
                if parsed.getter.replace(meta.value()?.parse()?).is_some() {
                    return Err(meta.error("field getter can only be specified once"));
                }
                return Ok(());
            }
            if meta.path.is_ident("getter_value") {
                if parsed
                    .getter_value
                    .replace(meta.value()?.parse()?)
                    .is_some()
                {
                    return Err(meta.error("field getter_value can only be specified once"));
                }
                return Ok(());
            }
            if meta.path.is_ident("setter") {
                if parsed.setter.replace(meta.value()?.parse()?).is_some() {
                    return Err(meta.error("field setter can only be specified once"));
                }
                return Ok(());
            }
            if meta.path.is_ident("data") {
                if parsed.data.replace(meta.value()?.parse()?).is_some() {
                    return Err(meta.error("field data can only be specified once"));
                }
                return Ok(());
            }
            if meta.path.is_ident("setter_data") {
                if parsed.setter_data.replace(meta.value()?.parse()?).is_some() {
                    return Err(meta.error("field setter_data can only be specified once"));
                }
                return Ok(());
            }
            if meta.path.is_ident("value") {
                parsed.value = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("init") {
                let value: Expr = meta.value()?.parse()?;
                parsed.init = Some(parse_value_init(value)?);
                return Ok(());
            }
            if meta.path.is_ident("constructor_default") {
                let default = if meta.input.peek(Token![=]) {
                    ConstructorDefaultAttr::Expr(Box::new(meta.value()?.parse()?))
                } else {
                    ConstructorDefaultAttr::Default
                };
                if parsed.constructor_default.replace(default).is_some() {
                    return Err(meta.error("field constructor_default can only be specified once"));
                }
                return Ok(());
            }
            Err(meta.error("unsupported #[webapi(...)] field attribute"))
        })?;
    }

    if defaults.data_properties && !parsed.has_installation_kind() {
        parsed.kind = FieldKind::DataProperty;
    }
    if defaults.enumerable
        && parsed.symbol.is_none()
        && matches!(
            parsed.kind,
            FieldKind::DataProperty
                | FieldKind::Method
                | FieldKind::StaticMethod
                | FieldKind::AccessorProperty
                | FieldKind::NativeDataProperty
                | FieldKind::IntrinsicDataProperty(_)
                | FieldKind::Alias(_)
        )
    {
        parsed.enumerable = true;
    }
    if parsed.receiver.is_some()
        && !matches!(parsed.kind, FieldKind::Method | FieldKind::AccessorProperty)
    {
        return Err(Error::new(
            field.span(),
            "receiver is only supported on instance methods and accessor_property fields",
        ));
    }
    if parsed.returns_promise
        && !matches!(
            parsed.kind,
            FieldKind::Method | FieldKind::StaticMethod | FieldKind::AccessorProperty
        )
    {
        return Err(Error::new(
            field.span(),
            "returns_promise is only supported on methods and accessor_property getters",
        ));
    }
    parsed.inherit_receiver(defaults.receiver)?;

    if parsed.value.is_some() && parsed.init.is_some() {
        return Err(Error::new(
            field.span(),
            "field can only define one of #[webapi(value = expr)] or #[webapi(init = \"...\")]",
        ));
    }
    if parsed.data.is_some()
        && !matches!(parsed.kind, FieldKind::Method | FieldKind::StaticMethod)
        && !matches!(
            parsed.kind,
            FieldKind::AccessorProperty | FieldKind::NativeDataProperty
        )
    {
        return Err(Error::new(
            field.span(),
            "field data can only be specified for #[webapi(method)], #[webapi(static_method)], #[webapi(accessor_property)], or #[webapi(native_data_property)] fields",
        ));
    }
    if parsed.setter_data.is_some() && !matches!(parsed.kind, FieldKind::AccessorProperty) {
        return Err(Error::new(
            field.span(),
            "field setter_data can only be specified for #[webapi(accessor_property)] fields",
        ));
    }
    if parsed.setter_data.is_some() && parsed.setter.is_none() {
        return Err(Error::new(
            field.span(),
            "field setter_data requires #[webapi(setter = path)]",
        ));
    }
    if let Some(function_name) = parsed.function_name.as_ref() {
        if !matches!(parsed.kind, FieldKind::Method | FieldKind::StaticMethod) {
            return Err(Error::new(
                field.span(),
                "field function_name can only be specified for #[webapi(method)] or #[webapi(static_method)] fields",
            ));
        }
        if function_name.value().is_empty() {
            return Err(Error::new(
                function_name.span(),
                "field function_name cannot be empty",
            ));
        }
    }
    if parsed.symbol.is_some() {
        if parsed.name.is_some() {
            return Err(Error::new(
                field.span(),
                "field can only specify one of #[webapi(name = ...)] or #[webapi(symbol = ...)]",
            ));
        }
        if !matches!(parsed.kind, FieldKind::Method | FieldKind::StaticMethod)
            && !matches!(
                parsed.kind,
                FieldKind::AccessorProperty | FieldKind::NativeDataProperty
            )
            && !matches!(
                parsed.kind,
                FieldKind::IntrinsicDataProperty(_) | FieldKind::Alias(_)
            )
        {
            return Err(Error::new(
                field.span(),
                "field symbol can only be specified for #[webapi(method)], #[webapi(static_method)], #[webapi(accessor_property)], #[webapi(native_data_property)], #[webapi(intrinsic_data_property = ...)], or #[webapi(alias = ...)] fields",
            ));
        }
    }
    if parsed.getter.is_some()
        && !matches!(
            parsed.kind,
            FieldKind::AccessorProperty | FieldKind::NativeDataProperty
        )
    {
        return Err(Error::new(
            field.span(),
            "field getter can only be specified for #[webapi(accessor_property)] or #[webapi(native_data_property)] fields",
        ));
    }
    if parsed.setter.is_some()
        && !matches!(
            parsed.kind,
            FieldKind::AccessorProperty | FieldKind::NativeDataProperty
        )
    {
        return Err(Error::new(
            field.span(),
            "field setter can only be specified for #[webapi(accessor_property)] or #[webapi(native_data_property)] fields",
        ));
    }
    let accessor_kind = match parsed.kind {
        FieldKind::AccessorProperty => Some("accessor_property"),
        FieldKind::NativeDataProperty => Some("native_data_property"),
        _ => None,
    };
    if let Some(kind) = accessor_kind {
        if parsed.readonly {
            return Err(Error::new(
                field.span(),
                format!(
                    "`{kind}` fields have no writable attribute; omit #[webapi(setter)] instead of using readonly"
                ),
            ));
        }
        if parsed.callback.is_some() {
            return Err(Error::new(
                field.span(),
                format!(
                    "`{kind}` fields use #[webapi(getter = path)] and optional #[webapi(setter = path)] instead of callback"
                ),
            ));
        }
        if parsed.length.is_some() || parsed.value.is_some() || parsed.init.is_some() {
            return Err(Error::new(
                field.span(),
                format!("`{kind}` fields cannot use length, value, or init attributes"),
            ));
        }
    }
    if matches!(parsed.kind, FieldKind::IntrinsicDataProperty(_))
        && (parsed.function_name.is_some()
            || parsed.length.is_some()
            || parsed.callback.is_some()
            || parsed.getter.is_some()
            || parsed.getter_value.is_some()
            || parsed.setter.is_some()
            || parsed.data.is_some()
            || parsed.setter_data.is_some()
            || parsed.value.is_some()
            || parsed.init.is_some())
    {
        return Err(Error::new(
            field.span(),
            "`intrinsic_data_property` fields can only use name, symbol, enumerable, readonly, or dont_delete attributes",
        ));
    }
    if (matches!(parsed.kind, FieldKind::Method | FieldKind::StaticMethod))
        && (parsed.getter.is_some()
            || parsed.setter.is_some()
            || parsed.value.is_some()
            || parsed.init.is_some())
    {
        return Err(Error::new(
            field.span(),
            "method fields cannot use getter, setter, value, or init attributes",
        ));
    }
    if matches!(parsed.kind, FieldKind::Constant)
        && (parsed.symbol.is_some()
            || parsed.function_name.is_some()
            || parsed.length.is_some()
            || parsed.callback.is_some()
            || parsed.getter.is_some()
            || parsed.setter.is_some()
            || parsed.data.is_some()
            || parsed.setter_data.is_some()
            || parsed.init.is_some()
            || parsed.readonly)
    {
        return Err(Error::new(
            field.span(),
            "constant fields can only use name, value, and optional enumerable or dont_delete attributes",
        ));
    }
    if matches!(parsed.kind, FieldKind::Constant) && parsed.value.is_none() {
        return Err(Error::new(
            field.span(),
            "constant field requires #[webapi(value = expr)]",
        ));
    }
    if matches!(parsed.kind, FieldKind::Alias(_))
        && (parsed.callback.is_some()
            || parsed.function_name.is_some()
            || parsed.length.is_some()
            || parsed.getter.is_some()
            || parsed.setter.is_some()
            || parsed.data.is_some()
            || parsed.setter_data.is_some()
            || parsed.value.is_some()
            || parsed.init.is_some())
    {
        return Err(Error::new(
            field.span(),
            "alias fields cannot use callback, length, getter, setter, data, value, or init attributes",
        ));
    }
    if matches!(parsed.kind, FieldKind::DataProperty)
        && (parsed.callback.is_some()
            || parsed.length.is_some()
            || parsed.getter.is_some()
            || parsed.setter.is_some())
    {
        return Err(Error::new(
            field.span(),
            "`data_property` fields cannot use callback, length, getter, or setter attributes",
        ));
    }
    if matches!(parsed.kind, FieldKind::Hidden)
        && (parsed.callback.is_some()
            || parsed.length.is_some()
            || parsed.getter.is_some()
            || parsed.setter.is_some()
            || parsed.setter_data.is_some()
            || parsed.enumerable)
    {
        return Err(Error::new(
            field.span(),
            "hidden fields cannot use callback, length, getter, setter, or enumerable attributes",
        ));
    }
    if matches!(parsed.kind, FieldKind::Slot)
        && (parsed.callback.is_some()
            || parsed.length.is_some()
            || parsed.getter.is_some()
            || parsed.setter.is_some()
            || parsed.setter_data.is_some()
            || parsed.enumerable
            || parsed.readonly
            || parsed.dont_delete)
    {
        return Err(Error::new(
            field.span(),
            "slot fields cannot use callback, length, getter, setter, enumerable, readonly, or dont_delete attributes",
        ));
    }
    if matches!(parsed.kind, FieldKind::Prototype)
        && (parsed.name.is_some()
            || parsed.symbol.is_some()
            || parsed.function_name.is_some()
            || parsed.length.is_some()
            || parsed.callback.is_some()
            || parsed.getter.is_some()
            || parsed.setter.is_some()
            || parsed.data.is_some()
            || parsed.setter_data.is_some()
            || parsed.enumerable
            || parsed.readonly
            || parsed.dont_delete)
    {
        return Err(Error::new(
            field.span(),
            "prototype fields can only use value, init, or optional field state",
        ));
    }
    if matches!(parsed.kind, FieldKind::ToStringTag)
        && (parsed.name.is_some()
            || parsed.symbol.is_some()
            || parsed.function_name.is_some()
            || parsed.length.is_some()
            || parsed.callback.is_some()
            || parsed.getter.is_some()
            || parsed.setter.is_some()
            || parsed.data.is_some()
            || parsed.setter_data.is_some()
            || parsed.enumerable)
    {
        return Err(Error::new(
            field.span(),
            "to_string_tag fields can only use value, init, readonly, dont_delete, or optional field state",
        ));
    }

    Ok(parsed)
}

fn parse_value_init(value: Expr) -> Result<ValueInitAttr, Error> {
    match value {
        Expr::Call(call) if expr_path_is_ident(call.func.as_ref(), "string") => {
            let span = call.span();
            let mut args = call.args.into_iter();
            let Some(arg) = args.next() else {
                return Err(Error::new(span, "string initializer requires one literal"));
            };
            if args.next().is_some() {
                return Err(Error::new(span, "string initializer requires one literal"));
            }
            match arg {
                Expr::Lit(ExprLit {
                    lit: Lit::Str(value),
                    ..
                }) => Ok(ValueInitAttr::String(value)),
                other => Err(Error::new(
                    other.span(),
                    "string initializer requires a string literal",
                )),
            }
        }
        Expr::Lit(ExprLit {
            lit: Lit::Str(value),
            ..
        }) => match value.value().as_str() {
            "null" => Ok(ValueInitAttr::Null),
            "object" => Ok(ValueInitAttr::Object),
            "null_object" => Ok(ValueInitAttr::NullObject),
            "array" => Ok(ValueInitAttr::Array),
            "undefined" => Ok(ValueInitAttr::Undefined),
            "true" => Ok(ValueInitAttr::True),
            "false" => Ok(ValueInitAttr::False),
            "zero" => Ok(ValueInitAttr::Zero),
            "empty_string" | "" => Ok(ValueInitAttr::EmptyString),
            _ => Err(Error::new(value.span(), "unsupported value initializer")),
        },
        Expr::Lit(ExprLit {
            lit: Lit::Bool(value),
            ..
        }) => Ok(if value.value {
            ValueInitAttr::True
        } else {
            ValueInitAttr::False
        }),
        Expr::Lit(ExprLit {
            lit: Lit::Int(value),
            ..
        }) if value.base10_digits() == "0" => Ok(ValueInitAttr::Zero),
        Expr::Lit(ExprLit {
            lit: Lit::Float(value),
            ..
        }) if value.base10_parse::<f64>().ok() == Some(0.0) => Ok(ValueInitAttr::Zero),
        _ => Err(Error::new(value.span(), "unsupported value initializer")),
    }
}

fn expr_path_is_ident(expr: &Expr, ident: &str) -> bool {
    matches!(expr, Expr::Path(path) if path.path.is_ident(ident))
}

fn set_field_name(
    target: &mut Option<Expr>,
    name: Expr,
    span: proc_macro2::Span,
) -> Result<(), Error> {
    if target.replace(name).is_some() {
        return Err(Error::new(span, "field name can only be specified once"));
    }
    Ok(())
}
