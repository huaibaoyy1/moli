fn expand_native_data_property_configuration(
    field: &Field,
    attrs: &FieldAttrs,
) -> Result<proc_macro2::TokenStream, Error> {
    let getter = attrs.getter.as_ref().ok_or_else(|| {
        Error::new(
            field.span(),
            "`native_data_property` field requires #[webapi(getter = path)]",
        )
    })?;
    let setter = attrs.setter.as_ref().map(|setter| quote!(.setter(#setter)));
    let data = attrs
        .data
        .as_ref()
        .map(|data| quote!(.data((#data).into())));
    let attributes = property_attributes(attrs);
    Ok(quote! {
        ::moli_webapi_declare::v8::NativeDataPropertyConfiguration::new(#getter)
            #setter
            #data
            .property_attribute(#attributes)
    })
}

/// Resolve callback policies and setter-data fallback once. Each backend owns
/// function construction and its installation-time failure handling.
fn expand_accessor_callbacks(
    attrs: &FieldAttrs,
    template_debug: bool,
    mut build: impl FnMut(
        &proc_macro2::TokenStream,
        bool,
        Option<&syn::Expr>,
    ) -> proc_macro2::TokenStream,
) -> (Option<proc_macro2::TokenStream>, proc_macro2::TokenStream) {
    let mut expand = |callback: &Option<syn::Path>, is_setter| {
        callback.as_ref().map(|callback| {
            let data = if is_setter {
                attrs.setter_data.as_ref().or(attrs.data.as_ref())
            } else {
                attrs.data.as_ref()
            };
            build(
                &expand_callback(callback, attrs, is_setter, template_debug),
                is_setter,
                data,
            )
        })
    };
    let getter = expand(&attrs.getter, false);
    let setter = expand(&attrs.setter, true)
        .map(|setter| quote!(::std::option::Option::Some(#setter)))
        .unwrap_or_else(|| quote!(::std::option::Option::None));
    (getter, setter)
}

/// 用已有 receiver 元数据或共享占位回调确定是否能安全在品牌检查后分派。
fn debug_member(callback: &syn::Path, attrs: &FieldAttrs, is_setter: bool) -> Option<proc_macro2::TokenStream> {
    let interface = attrs.interface.as_ref()?;
    let name = webapi_field_name_literal(attrs.name.as_ref())?;
    let bulk = is_bulk_callback(callback);
    if attrs.receiver.is_none() && !bulk { return None; }
    let kind = if is_setter { 2u8 } else if matches!(attrs.kind, FieldKind::AccessorProperty) { 1u8 } else { 0u8 };
    let callback = callback.to_token_stream().to_string();
    let promise = attrs.returns_promise && !is_setter;
    let bulk = bulk && attrs.receiver.is_none();
    Some(quote! {
        ::moli_webapi_declare::debug::DebugMember {
            interface: <#interface>::DESCRIPTOR.name(), name: #name, callback: #callback,
            module: ::std::module_path!(), kind: #kind, bulk: #bulk, promise: #promise,
        }
    })
}

/// 没有声明接口的片段从 `接口::is_instance` 形式的 receiver 取接口路径，供 Promise 拒绝文字使用；其他谓词返回 `None`。
fn receiver_interface(receiver: &syn::Path) -> Option<syn::Path> {
    if receiver.segments.last()?.ident != "is_instance" || receiver.segments.len() < 2 {
        return None;
    }
    let segments = receiver.segments.iter().take(receiver.segments.len() - 1).cloned().collect();
    Some(syn::Path { leading_colon: receiver.leading_colon, segments })
}

/// 生成原生 callback 适配器，使非法 receiver 检查始终早于参数转换。
///
/// 参数：`callback` 为原回调；`attrs` 为接口成员元数据；`is_setter` 区分 setter。
/// 返回值：保留原生函数形状、回调数据和正常 Promise 身份的生成代码。
/// 错误：同步成员直接抛错，Promise 成员将错误转换为拒绝并保留接口上下文。
/// 注意事项：错误文本只在非法 receiver 分支构造；Promise 属性的 setter 仍同步抛错。
fn expand_callback(
    callback: &syn::Path,
    attrs: &crate::attrs::FieldAttrs,
    is_setter: bool,
    template_debug: bool,
) -> proc_macro2::TokenStream {
    let returns_promise = attrs.returns_promise && !is_setter;
    let operation = webapi_field_name_literal(attrs.name.as_ref()).map(|name| name.value()).unwrap_or_else(|| "<unknown>".to_owned());
    let interface_path = attrs.interface.clone().or_else(|| attrs.receiver.as_ref().and_then(receiver_interface));
    let interface = interface_path.as_ref().map(|interface| quote!(<#interface>::DESCRIPTOR.name())).unwrap_or_else(|| quote!(""));
    let callback_name = callback.to_token_stream().to_string();
    let receiver_error = match (returns_promise, interface_path.as_ref(), webapi_field_name_literal(attrs.name.as_ref())) {
        (true, Some(interface), Some(member)) => {
            let getter = matches!(attrs.kind, FieldKind::AccessorProperty);
            quote! {
                ::moli_webapi_declare::__private::throw_promise_illegal_invocation(scope, <#interface>::DESCRIPTOR.name(), #member, #getter);
            }
        }
        _ => quote!(::moli_webapi_declare::__private::throw_illegal_invocation(scope);),
    };
    let receiver_check = attrs.receiver.as_ref().map(|receiver| {
        let check = quote!(#receiver(scope, args.this()));
        if attrs.self_checked {
            // 非法接收者直接交给回调处理，不进入调试分派。
            return quote! {
                if !#check {
                    // 检查已退役 Window 的代理会留下 V8 访问检查异常，不清除会盖过回调自己的结果。
                    scope.reset();
                    #callback(scope, args, rv);
                    #[cfg(debug_assertions)]
                    {
                        let value = match scope.exception() { Some(error) => error, None => rv.get(scope) };
                        ::moli_webapi_declare::__private::webidl_trace_finish(scope, __webidl_trace, "illegal_receiver", value);
                    }
                    if scope.has_caught() { scope.rethrow(); }
                    return;
                }
            };
        }
        quote! {
            if !#check {
                #receiver_error
                #[cfg(debug_assertions)]
                {
                    let value = match scope.exception() { Some(error) => error, None => rv.get(scope) };
                    ::moli_webapi_declare::__private::webidl_trace_finish(scope, __webidl_trace, "illegal_receiver", value);
                }
                // Promise 适配器在外层捕获异常，内层必须交出已捕获的 receiver 错误。
                scope.rethrow();
                return;
            }
        }
    });
    // WebIDL 规定函数 length 等于必填参数个数；receiver 先于参数检查，无法确认 receiver 的成员由回调自行处理。
    let required = attrs.length.filter(|length| *length > 0 && !attrs.self_checked && (attrs.receiver.is_some() || attrs.checks_arguments || matches!(attrs.kind, FieldKind::StaticMethod)) && matches!(attrs.kind, FieldKind::Method | FieldKind::StaticMethod));
    let argument_check = required.map(|required| quote! {
        if args.length() < #required {
            ::moli_webapi_declare::__private::throw_missing_arguments(scope, #required, args.length());
            #[cfg(debug_assertions)]
            {
                let value = match scope.exception() { Some(error) => error, None => rv.get(scope) };
                ::moli_webapi_declare::__private::webidl_trace_finish(scope, __webidl_trace, "threw", value);
            }
            scope.rethrow();
            return;
        }
    });
    let call_body = if let Some(member) = template_debug.then(|| debug_member(callback, attrs, is_setter)).flatten() {
        quote! {
            let __patched = {
                let mut __return_slot = rv;
                ::moli_webapi_declare::debug::dispatch(scope, &args, &mut __return_slot, #member)
            };
            #[cfg(debug_assertions)]
            ::moli_webapi_declare::__private::webidl_trace_route(&mut __webidl_trace, __patched);
            if !__patched { #callback(scope, args, rv); }
        }
    } else {
        quote!(#callback(scope, args, rv);)
    };
    let is_getter = matches!(attrs.kind, FieldKind::AccessorProperty);
    let wraps_result = !attrs.raw_promise;
    let access = match attrs.kind {
        _ if is_setter => "set",
        FieldKind::AccessorProperty | FieldKind::NativeDataProperty => "get",
        FieldKind::StaticMethod => "static",
        _ => "call",
    };
    let adapter = if returns_promise {
        quote! {
            fn __webapi_promise_callback<'s>(
                scope: &mut ::moli_webapi_declare::v8::PinScope<'s, '_>,
                args: ::moli_webapi_declare::v8::FunctionCallbackArguments<'s>,
                rv: ::moli_webapi_declare::v8::ReturnValue<'s>,
            ) {
                ::moli_webapi_declare::__private::invoke_promise_callback(
                    scope, args, rv, __webapi_callback, #interface, #operation, #is_getter, #wraps_result,
                );
            }
            __webapi_promise_callback
        }
    } else {
        quote!(__webapi_callback)
    };
    quote! {{
        fn __webapi_callback<'s>(
            scope: &mut ::moli_webapi_declare::v8::PinScope<'s, '_>,
            args: ::moli_webapi_declare::v8::FunctionCallbackArguments<'s>,
            rv: ::moli_webapi_declare::v8::ReturnValue<'s>,
        ) {
            ::moli_webapi_declare::v8::tc_scope!(let scope, scope);
            #[cfg(debug_assertions)]
            #[allow(unused_mut)]
            let mut __webidl_trace = ::moli_webapi_declare::__private::webidl_trace_capture(scope, &args, #interface, #operation, #callback_name, #access);
            #receiver_check
            #argument_check
            #call_body
            // 日志只编译进开发版，正式版的每次原生调用不为它付出任何开销。
            #[cfg(debug_assertions)]
            {
                let status = if scope.has_caught() { "threw" } else if scope.can_continue() { "returned" } else { "terminated" };
                let value = match scope.exception() { Some(error) => error, None => rv.get(scope) };
                ::moli_webapi_declare::__private::webidl_trace_finish(scope, __webidl_trace, status, value);
            }
            if scope.has_caught() { scope.rethrow(); }
        }
        #adapter
    }}
}

/// 生成对象成员的函数构建代码。
///
/// `error_context` 为 `(接口名, V8 ExceptionContext 取值)`：给出时经函数模板创建并登记，
/// 使原生异常带上“Failed to execute …”；模板实例由 realm 缓存，因此只用于每个 realm 安装一次的声明。
fn expand_function_builder(
    callback: &proc_macro2::TokenStream,
    length: i32,
    data: Option<&syn::Expr>,
    display_name: &proc_macro2::TokenStream,
    error_context: Option<(&syn::Expr, u32)>,
) -> proc_macro2::TokenStream {
    // Evaluate callback state during installation, where both `scope` and
    // `self` exist. Merely carrying Rust state does not expose a JS property.
    let convert_data = data.map(|data| quote! {
        let __webapi_callback_data = (#data);
        let __webapi_callback_data =
            ::moli_webapi_declare::WebApiValue::to_v8_value(
                &__webapi_callback_data, scope,
            ).ok_or_else(|| {
                ::moli_webapi_declare::BindError::new(
                    ::std::format!("failed to convert declared `{}` callback data", #display_name)
                )
            })?;
    });
    if let Some((interface, context)) = error_context {
        let data = if data.is_some() { quote!(::std::option::Option::Some(__webapi_callback_data)) } else { quote!(::std::option::Option::None) };
        return quote! {{
            #convert_data
            ::moli_webapi_declare::__private::build_contextual_function(
                scope,
                ::moli_webapi_declare::v8::MapFnTo::<::moli_webapi_declare::v8::FunctionCallback>::map_fn_to(#callback),
                #length,
                #data,
                #interface,
                &#display_name,
                #context,
            )
        }};
    }
    let attach_data = data.map(|_| quote!(.data(__webapi_callback_data)));
    quote! {{
        #convert_data
        ::moli_webapi_declare::v8::Function::builder(#callback)
            .length(#length)
            #attach_data
            .constructor_behavior(::moli_webapi_declare::v8::ConstructorBehavior::Throw)
            .build(scope)
    }}
}

fn expand_template_function_member(
    callback: &proc_macro2::TokenStream,
    length: i32,
    data: Option<&syn::Expr>,
    template_name: &proc_macro2::TokenStream,
    display_name: &proc_macro2::TokenStream,
    class_name: proc_macro2::TokenStream,
    debug: Option<proc_macro2::TokenStream>,
) -> proc_macro2::TokenStream {
    let data = match data {
        Some(data) => quote! {
            {
                let __webapi_callback_data = (#data);
                let __webapi_callback_data =
                    ::moli_webapi_declare::WebApiTemplateValue::to_v8_template_value(
                        &__webapi_callback_data,
                        scope,
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "failed to convert Web API `{}` member `{}` template callback data",
                            #template_name,
                            #display_name,
                        )
                    });
                ::std::option::Option::Some(__webapi_callback_data)
            }
        },
        None => quote!(::std::option::Option::None),
    };
    let debug = debug.map(|value| quote!(::std::option::Option::Some(#value)))
        .unwrap_or_else(|| quote!(::std::option::Option::None));
    quote! {
        ::moli_webapi_declare::__private::FunctionTemplateMember {
            callback: ::moli_webapi_declare::v8::MapFnTo::<
                ::moli_webapi_declare::v8::FunctionCallback,
            >::map_fn_to(#callback),
            length: #length,
            data: #data,
            class_name: #class_name,
            interface: #template_name,
            debug: #debug,
        }
    }
}

