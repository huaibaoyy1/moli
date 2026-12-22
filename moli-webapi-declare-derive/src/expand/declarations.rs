use std::collections::HashMap;

use quote::{format_ident, quote, ToTokens};
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Field, Fields, GenericParam, Ident, Lit, LitStr, Type};

use crate::attrs::{
    ConstructorAttr, ConstructorDefaultAttr, FieldAttrs, FieldDefaults, FieldKind, ObjectAttrs,
    ObjectRole, RenameRule, ValueInitAttr, parse_field_attrs_with_defaults,
    parse_function_template_attrs, parse_object_attrs,
};

struct DeclaredField {
    field: Field,
    attrs: FieldAttrs,
}

fn declared_fields(
    data: &Data,
    rename_all: RenameRule,
    defaults: FieldDefaults<'_>,
) -> Result<Vec<DeclaredField>, Error> {
    named_fields(data)?
        .into_iter()
        .map(|field| {
            let mut attrs = parse_field_attrs_with_defaults(&field, defaults)?;
            if attrs.name.is_none()
                && attrs.symbol.is_none()
                && !matches!(
                    attrs.kind,
                    FieldKind::Input | FieldKind::Prototype | FieldKind::ToStringTag
                )
            {
                let rename = if matches!(attrs.kind, FieldKind::Slot | FieldKind::Hidden) {
                    RenameRule::None
                } else {
                    rename_all
                };
                let name = implicit_field_name(&field, rename)?;
                attrs.name = Some(syn::parse_quote!(#name));
            }
            qualify_bulk_data(&mut attrs);
            Ok(DeclaredField { field, attrs })
        })
        .collect()
}

/// 给共用占位回调的数据补上成员名，把 `"接口"` 变成 `"接口::成员"`。
///
/// 占位值按该数据存取；只写接口名时，同一接口的可写占位属性会互相覆盖，按成员提供的默认值也取不到。
/// 参数 `attrs` 须已确定成员名；非占位回调、已写成员名或成员名不是字面量时不改动。
fn qualify_bulk_data(attrs: &mut FieldAttrs) {
    if ![&attrs.callback, &attrs.getter, &attrs.setter].into_iter().flatten().any(is_bulk_callback) { return; }
    let Some(member) = webapi_field_name_literal(attrs.name.as_ref()) else { return };
    for data in [&mut attrs.data, &mut attrs.setter_data].into_iter().flatten() {
        let syn::Expr::Call(call) = data else { continue };
        if let Some(syn::Expr::Lit(syn::ExprLit { lit: Lit::Str(key), .. })) = call.args.last_mut() && !key.value().contains("::") {
            *key = LitStr::new(&format!("{}::{}", key.value(), member.value()), key.span());
        }
    }
}

/// 判断回调是否为 `bulk_surface` 的共用占位回调；调用处直接导入函数名时也能识别。
fn is_bulk_callback(callback: &syn::Path) -> bool {
    callback.segments.last().is_some_and(|segment| matches!(segment.ident.to_string().as_str(), "bulk_getter_callback" | "bulk_setter_callback" | "bulk_method_callback"))
}

struct WebApiFieldKey {
    display_name: proc_macro2::TokenStream,
    display_name_literal: Option<LitStr>,
    property_key: proc_macro2::TokenStream,
    function_name: Option<proc_macro2::TokenStream>,
    shared_template_method_name: Option<proc_macro2::TokenStream>,
}

pub(crate) fn expand_webapi_function_template(
    input: DeriveInput,
) -> Result<proc_macro2::TokenStream, Error> {
    let struct_name = input.ident;
    let generics = input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let attrs = parse_function_template_attrs(&input.attrs)?;
    let template_name = if let Some(name) = &attrs.name {
        quote!(#name)
    } else if let Some(interface) = &attrs.interface {
        quote!(<#interface>::DESCRIPTOR.name())
    } else {
        let name = LitStr::new(&struct_name.to_string(), struct_name.span());
        quote!(#name)
    };
    let constructor_callback = match attrs
        .constructor
        .clone()
        .unwrap_or(ConstructorAttr::Illegal)
    {
        ConstructorAttr::Illegal => {
            quote!(::moli_webapi_declare::illegal_constructor_callback)
        }
        ConstructorAttr::Callback(callback) => {
            let Some(interface) = &attrs.interface else {
                return Err(Error::new(
                    struct_name.span(),
                    "constructor_callback requires an interface descriptor",
                ));
            };
            quote!(::moli_webapi_declare::web_api_constructor!(#interface, #callback))
        }
    };
    let constructor_length = attrs.constructor_length.unwrap_or(0);
    let initialize_intrinsic_prototype_parent =
        attrs.intrinsic_prototype_parent.as_ref().map(|intrinsic| {
            quote! {
                let intrinsic_parent =
                        ::moli_webapi_declare::v8::FunctionTemplate::builder(
                            ::moli_webapi_declare::illegal_constructor_callback,
                        )
                        .constructor_behavior(
                            ::moli_webapi_declare::v8::ConstructorBehavior::Throw,
                        )
                        .build(scope);
                intrinsic_parent.remove_prototype();
                intrinsic_parent.set_intrinsic_data_property(
                    ::moli_webapi_declare::__private::v8str(scope, "prototype").into(),
                    #intrinsic,
                    ::moli_webapi_declare::v8::PropertyAttribute::NONE,
                );
                template.inherit(intrinsic_parent);
            }
        });
    let initialize_readonly_prototype = attrs.readonly_prototype.then(|| {
        quote! {
            template.read_only_prototype();
        }
    });
    let initialize_prototype_to_string_tag = attrs.prototype_to_string_tag.as_ref().map(|tag| {
        quote! {
            prototype.set_with_attr(
                ::moli_webapi_declare::v8::Symbol::get_to_string_tag(scope).into(),
                ::moli_webapi_declare::__private::v8str(scope, #tag).into(),
                ::moli_webapi_declare::v8::PropertyAttribute::READ_ONLY
                    | ::moli_webapi_declare::v8::PropertyAttribute::DONT_ENUM,
            );
        }
    });
    let fields = declared_fields(
        &input.data,
        attrs.rename_all,
        FieldDefaults {
            interface: attrs.interface.as_ref(),
            receiver: attrs.receiver.as_ref(),
            enumerable: attrs.default_enumerable,
            ..FieldDefaults::default()
        },
    )?;
    let declaration_field_reads = fields.iter().filter_map(|DeclaredField { field, .. }| {
        field.ident.as_ref().map(|ident| {
            quote! {
                let _ = &self.#ident;
            }
        })
    });
    let prototype_attribute_names = fields.iter().filter_map(|DeclaredField { attrs, .. }| {
        if attrs.symbol.is_none()
            && matches!(
                attrs.kind,
                FieldKind::AccessorProperty | FieldKind::NativeDataProperty
            )
        {
            webapi_field_name_literal(attrs.name.as_ref())
        } else {
            None
        }
    });
    let template_fields = expand_function_template_fields(&fields, &template_name)?;
    let FunctionTemplateFieldExpansions {
        template_methods,
        prototype_methods,
        prototype_member_names,
    } = template_fields;
    // 只为声明了 `selectable` 的类型生成，避免几百个接口各多一份安装代码。
    let initialize_member = attrs.selectable.then(|| {
        let members = prototype_member_names.iter().zip(&prototype_methods).filter_map(|(name, install)| name.as_ref().map(|name| quote!(#name => { #install })));
        quote! {
            /// 只安装名为 `member` 的成员并返回 `true`；没有这个成员时返回 `false`。
            pub fn initialize_prototype_template_member<'s>(
                scope: &mut ::moli_webapi_declare::v8::PinScope<'s, '_, ()>,
                prototype: ::moli_webapi_declare::v8::Local<'s, ::moli_webapi_declare::v8::ObjectTemplate>,
                member: &str,
            ) -> bool {
                match member {
                    #(#members)*
                    _ => return false,
                }
                true
            }
        }
    });

    Ok(quote! {
        impl #impl_generics #struct_name #ty_generics #where_clause {
            fn __webapi_mark_declaration_fields_used(&self) {
                #(#declaration_field_reads)*
            }

            pub fn build<'s>(
                scope: &mut ::moli_webapi_declare::v8::PinScope<'s, '_, ()>,
            ) -> ::moli_webapi_declare::v8::Local<'s, ::moli_webapi_declare::v8::FunctionTemplate> {
                let _ = Self::__webapi_mark_declaration_fields_used;
                let template = ::moli_webapi_declare::v8::FunctionTemplate::builder(#constructor_callback)
                    .length(#constructor_length)
                    .build(scope);
                template.set_class_name(::moli_webapi_declare::__private::v8str(scope, #template_name));
                Self::initialize_template(scope, template);
                let prototype = template.prototype_template(scope);
                Self::initialize_prototype_template(scope, prototype);
                template
            }

            pub fn initialize_template<'s>(
                scope: &mut ::moli_webapi_declare::v8::PinScope<'s, '_, ()>,
                template: ::moli_webapi_declare::v8::Local<'s, ::moli_webapi_declare::v8::FunctionTemplate>,
            ) {
                #initialize_intrinsic_prototype_parent
                #initialize_readonly_prototype
                #(#template_methods)*
            }

            pub fn initialize_prototype_template<'s>(
                scope: &mut ::moli_webapi_declare::v8::PinScope<'s, '_, ()>,
                prototype: ::moli_webapi_declare::v8::Local<'s, ::moli_webapi_declare::v8::ObjectTemplate>,
            ) {
                #initialize_prototype_to_string_tag
                #(#prototype_methods)*
            }

            #initialize_member
        }

        impl #impl_generics ::moli_webapi_declare::WebApiFunctionTemplateDeclaration for #struct_name #ty_generics #where_clause {
            const NAME: &'static str = #template_name;
            const PROTOTYPE_ATTRIBUTE_NAMES: &'static [&'static str] = &[#(#prototype_attribute_names),*];

            fn build<'s>(
                scope: &mut ::moli_webapi_declare::v8::PinScope<'s, '_, ()>,
            ) -> ::moli_webapi_declare::v8::Local<'s, ::moli_webapi_declare::v8::FunctionTemplate> {
                <#struct_name #ty_generics>::build(scope)
            }

            fn initialize_template<'s>(
                scope: &mut ::moli_webapi_declare::v8::PinScope<'s, '_, ()>,
                template: ::moli_webapi_declare::v8::Local<'s, ::moli_webapi_declare::v8::FunctionTemplate>,
            ) {
                <#struct_name #ty_generics>::initialize_template(scope, template)
            }

            fn initialize_prototype_template<'s>(
                scope: &mut ::moli_webapi_declare::v8::PinScope<'s, '_, ()>,
                prototype: ::moli_webapi_declare::v8::Local<'s, ::moli_webapi_declare::v8::ObjectTemplate>,
            ) {
                <#struct_name #ty_generics>::initialize_prototype_template(scope, prototype)
            }
        }
    })
}

pub(crate) fn expand_webapi_object(input: DeriveInput) -> Result<proc_macro2::TokenStream, Error> {
    let struct_name = input.ident;
    let generics = input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let attrs = parse_object_attrs(&input.attrs)?;
    let role = attrs.role.as_ref().ok_or_else(|| Error::new(
        struct_name.span(), "choose an object role with #[webapi(interface = Type)], #[webapi(plain)], or #[webapi(fragment)]",
    ))?;
    let prototype = attrs
        .prototype
        .as_ref()
        .map(|prototype| quote!(#prototype))
        .or_else(|| match role {
            ObjectRole::Instance(interface) => Some(quote!(<#interface>::DESCRIPTOR.name())),
            ObjectRole::Plain => Some(quote!("Object")),
            ObjectRole::Fragment => None,
        });
    let own_to_string_tag = match attrs.own_to_string_tag.as_ref() {
        Some(tag) => quote!(::std::option::Option::Some(#tag)),
        None => quote!(::std::option::Option::None),
    };
    let fallback_to_string_tag = match attrs.fallback_to_string_tag.as_ref() {
        Some(tag) => quote!(::std::option::Option::Some(#tag)),
        None => quote!(::std::option::Option::None),
    };
    let define_own_to_string_tag = if attrs.readonly_to_string_tag {
        quote! {
            if let ::std::option::Option::Some(tag) = #own_to_string_tag {
                ::moli_webapi_declare::define_to_string_tag_with_attributes(
                    scope,
                    object,
                    tag,
                    ::moli_webapi_declare::v8::PropertyAttribute::DONT_ENUM
                        | ::moli_webapi_declare::v8::PropertyAttribute::READ_ONLY,
                );
            }
        }
    } else {
        quote! {
            if let ::std::option::Option::Some(tag) = #own_to_string_tag {
                ::moli_webapi_declare::define_to_string_tag(scope, object, tag);
            }
        }
    };
    let set_prototype = match (prototype, attrs.require_prototype) {
        (Some(prototype), true) => quote! {
            ::moli_webapi_declare::set_required_interface_prototype(scope, object, #prototype)?;
            true
        },
        (Some(prototype), false) => quote!(
            ::moli_webapi_declare::set_interface_prototype(scope, object, #prototype)
        ),
        (None, true) => {
            return Err(Error::new(
                struct_name.span(),
                "require_prototype on a fragment requires an explicit prototype",
            ));
        }
        (None, false) => quote!(false),
    };
    let define_fallback_to_string_tag = quote! {
        if !prototype_bound {
            if let ::std::option::Option::Some(tag) = #fallback_to_string_tag {
                ::moli_webapi_declare::define_to_string_tag(scope, object, tag);
            }
        }
    };
    let fields = declared_fields(
        &input.data,
        attrs.rename_all,
        FieldDefaults {
            interface: role.interface(),
            receiver: attrs.receiver.as_ref(),
            checks_arguments: attrs.error_context.is_some(),
            error_context: attrs.error_context.as_ref().or_else(|| attrs.prototype.as_ref().filter(|_| matches!(role, crate::attrs::ObjectRole::Fragment))),
            data_properties: attrs.default_data_properties,
            enumerable: attrs.default_enumerable,
        },
    )?;
    let generated_constructor = expand_object_generated_constructor(&fields, &attrs, &struct_name)?;
    let inferred_scope_lifetime = attrs
        .scope_lifetime
        .clone()
        .or_else(|| single_lifetime_param(&generics));
    let scope_lifetime = inferred_scope_lifetime.as_ref();
    if let Some(lifetime) = scope_lifetime
        && !generics.params.iter().any(
            |param| matches!(param, GenericParam::Lifetime(param) if param.lifetime == *lifetime),
        )
    {
        return Err(Error::new(
            lifetime.span(),
            "#[webapi(scope_lifetime = ...)] must name a lifetime parameter on the struct",
        ));
    }
    let method_scope_lifetime = scope_lifetime
        .map(|lifetime| quote!(#lifetime))
        .unwrap_or_else(|| quote!('__webapi_scope));
    let method_scope_generic = scope_lifetime.is_none().then(|| quote!(<'__webapi_scope>));
    let fields = fields
        .iter()
        .filter_map(expand_object_field)
        .collect::<Result<Vec<_>, _>>()?;
    let initialize_brand = role.interface().map(|interface| {
        quote! {
            <#interface>::DESCRIPTOR.initialize(scope, object)?;
        }
    });
    let initialize_body = quote! {
        #(#fields)*
        #initialize_brand
        ::std::result::Result::Ok(())
    };
    let mut trait_generics = generics.clone();
    if scope_lifetime.is_none() {
        trait_generics
            .params
            .insert(0, syn::parse_quote!('__webapi_scope));
    }
    let (trait_impl_generics, _, trait_where_clause) = trait_generics.split_for_impl();
    let trait_impl = quote! {
        impl #trait_impl_generics ::moli_webapi_declare::WebApiObjectDeclaration<#method_scope_lifetime> for #struct_name #ty_generics #trait_where_clause {
            fn initialize(
                &self,
                scope: &mut ::moli_webapi_declare::v8::PinScope<#method_scope_lifetime, '_>,
                object: ::moli_webapi_declare::v8::Local<#method_scope_lifetime, ::moli_webapi_declare::v8::Object>,
            ) -> ::std::result::Result<(), ::moli_webapi_declare::BindError> {
                self.initialize(scope, object)
            }

            fn bind_into(
                &self,
                scope: &mut ::moli_webapi_declare::v8::PinScope<#method_scope_lifetime, '_>,
                object: ::moli_webapi_declare::v8::Local<#method_scope_lifetime, ::moli_webapi_declare::v8::Object>,
            ) -> ::std::result::Result<(), ::moli_webapi_declare::BindError> {
                self.bind_into(scope, object)
            }

            fn bind(
                &self,
                scope: &mut ::moli_webapi_declare::v8::PinScope<#method_scope_lifetime, '_>,
            ) -> ::std::result::Result<
                ::moli_webapi_declare::v8::Local<#method_scope_lifetime, ::moli_webapi_declare::v8::Object>,
                ::moli_webapi_declare::BindError,
            > {
                self.bind(scope)
            }
        }

        impl #trait_impl_generics ::moli_webapi_declare::WebApiValue<#method_scope_lifetime> for #struct_name #ty_generics #trait_where_clause {
            fn to_v8_value(
                &self,
                scope: &mut ::moli_webapi_declare::v8::PinScope<#method_scope_lifetime, '_>,
            ) -> ::std::option::Option<::moli_webapi_declare::v8::Local<#method_scope_lifetime, ::moli_webapi_declare::v8::Value>> {
                self.bind(scope).ok().map(::std::convert::Into::into)
            }
        }
    };

    Ok(quote! {
        impl #impl_generics #struct_name #ty_generics #where_clause {
            #generated_constructor

            pub fn initialize #method_scope_generic(
                &self,
                scope: &mut ::moli_webapi_declare::v8::PinScope<#method_scope_lifetime, '_>,
                object: ::moli_webapi_declare::v8::Local<#method_scope_lifetime, ::moli_webapi_declare::v8::Object>,
            ) -> ::std::result::Result<(), ::moli_webapi_declare::BindError> {
                #initialize_body
            }

            pub fn bind_into #method_scope_generic(
                &self,
                scope: &mut ::moli_webapi_declare::v8::PinScope<#method_scope_lifetime, '_>,
                object: ::moli_webapi_declare::v8::Local<#method_scope_lifetime, ::moli_webapi_declare::v8::Object>,
            ) -> ::std::result::Result<(), ::moli_webapi_declare::BindError> {
                let prototype_bound = { #set_prototype };
                #define_own_to_string_tag
                #define_fallback_to_string_tag
                self.initialize(scope, object)
            }

            pub fn bind #method_scope_generic(
                &self,
                scope: &mut ::moli_webapi_declare::v8::PinScope<#method_scope_lifetime, '_>,
            ) -> ::std::result::Result<
                ::moli_webapi_declare::v8::Local<#method_scope_lifetime, ::moli_webapi_declare::v8::Object>,
                ::moli_webapi_declare::BindError,
            > {
                let object = ::moli_webapi_declare::v8::Object::new(scope);
                self.bind_into(scope, object)?;
                ::std::result::Result::Ok(object)
            }
        }

        #trait_impl
    })
}

fn expand_object_generated_constructor(
    fields: &[DeclaredField],
    attrs: &ObjectAttrs,
    struct_name: &Ident,
) -> Result<proc_macro2::TokenStream, Error> {
    if attrs.no_dynamic_constructor {
        return Ok(quote!());
    }
    let mut parameters = Vec::new();
    let mut initializers = Vec::new();
    for DeclaredField {
        field,
        attrs: field_attrs,
    } in fields
    {
        let ident = field
            .ident
            .as_ref()
            .ok_or_else(|| Error::new(field.span(), "WebApiObject field requires a name"))?;
        if type_is_unit(&field.ty) {
            initializers.push(quote!(#ident: ()));
        } else if let Some(default) = &field_attrs.constructor_default {
            let default = match default {
                ConstructorDefaultAttr::Default => quote!(::std::default::Default::default()),
                ConstructorDefaultAttr::Expr(expr) => quote!(#expr),
            };
            initializers.push(quote!(#ident: #default));
        } else {
            let ty = &field.ty;
            parameters.push(quote!(#ident: #ty));
            initializers.push(quote!(#ident));
        }
    }
    let constructor = Ident::new("new", struct_name.span());
    Ok(quote! {
        pub fn #constructor(#(#parameters),*) -> Self {
            Self {
                #(#initializers),*
            }
        }
    })
}

