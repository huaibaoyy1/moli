use super::value::{attr_current_value, attr_owner_document_object, attr_owner_element_object};
use super::*;
use crate::custom_elements;
use crate::native_bridge::element::{
    check_attribute_write_on_object,
    set_live_element_attribute_appending_to_current_reaction_queue,
    set_live_element_attribute_ns_appending_to_current_reaction_queue,
};
use crate::native_bridge::node_runtime_and_handle_from_object;
use crate::webidl;

/// 从原生 Attr 状态读取标准属性；scope/attr/property 为作用域、实例及属性名，返回值或非 Attr 的 None，无新增异常；动态值必须经过现有原生属性同步路径。
/// Node getter 每次调用都会先经过这里：Attr 由普通对象构建、没有 internal field，而 Node 包装对象固定带 1 或 2 个，
/// 因此有 internal field 的 receiver 直接返回 None，省掉按名字读取私有状态的开销；脱离文档节点等无字段对象仍走原检查。
pub(crate) fn attr_property_value<'s>(scope: &mut v8::PinScope<'s, '_>, attr: v8::Local<'s, v8::Object>, property: &str) -> Option<v8::Local<'s, v8::Value>> {
    if attr.internal_field_count() != 0 { return None; }
    let state = attr_state_object(scope, attr)?;
    match property {
        "nodeType" => Some(v8::Integer::new(scope, 2).into()),
        "specified" => Some(v8::Boolean::new(scope, true).into()),
        "isConnected" => Some(v8::Boolean::new(scope, false).into()),
        "value" | "nodeValue" | "textContent" => {
            let value = attr_current_value(scope, attr);
            Some(v8_string(scope, &value)?.into())
        }
        "nodeName" => state.get(scope, v8str(scope, "name").into()),
        "ownerElement" => Some(attr_owner_element_object(scope, attr).map(Into::into).unwrap_or_else(|| v8::null(scope).into())),
        "ownerDocument" => Some(attr_owner_document_object(scope, attr).map(Into::into).unwrap_or_else(|| v8::null(scope).into())),
        "baseURI" => {
            let document = attr_owner_document_object(scope, attr)?;
            crate::util::call_native_callback(scope, crate::native_bridge::node::node_base_uri_getter_function, document, &[])
        }
        "parentNode" | "parentElement" | "firstChild" | "lastChild" | "previousSibling" | "nextSibling" => Some(v8::null(scope).into()),
        "childNodes" => {
            const CHILDREN: &str = "__moliAttrChildNodes";
            if let Some(value) = crate::util::get_private_value(scope, attr, CHILDREN) { return Some(value); }
            let children = crate::native_bridge::document::detached_objects::build_detached_node_list(scope, &[])?;
            crate::util::set_private_value(scope, attr, CHILDREN, children.into());
            Some(children.into())
        }
        _ => state.get(scope, v8_string(scope, property)?.into()),
    }
}

/// 供 Attr 原型读取其原生状态；参数为作用域/带字段名的回调/返回槽，返回字段值，非法 receiver 抛 TypeError；不会从公开实例字段推断品牌。
pub(crate) fn attr_attribute_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let property = args.data().to_rust_string_lossy(scope);
    if let Some(value) = attr_property_value(scope, args.this(), &property) { rv.set(value); }
    else { crate::util::throw_type_error(scope, "Illegal invocation"); }
}

/// 供 Attr 原型修改 value；参数为作用域/回调/返回槽，无返回值，转换失败保留 WebIDL 异常；Node 可空字符串转换由 Node 调用方负责。
pub(crate) fn attr_attribute_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if attr_state_object(scope, args.this()).is_none() { crate::util::throw_type_error(scope, "Illegal invocation"); return; }
    set_attr_value(scope, args.this(), args.get(0));
}

/// 保留原生属性写入及自定义元素反应；scope/attr/value 为作用域、实例和待转换值，无返回值，转换错误抛 WebIDL 异常；只接受已有 Attr 状态。
pub(crate) fn set_attr_value<'a>(scope: &mut v8::PinScope<'a, '_>, attr: v8::Local<'a, v8::Object>, value: v8::Local<'a, v8::Value>) {
    let string_value = match webidl::convert::<webidl::DomString>(
        scope,
        value,
        webidl::Context::member("Attr", "value"),
    ) {
        Ok(value) => value.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let Some(state) = attr_state_object(scope, attr) else {
        return;
    };
    let string_value = match object_property_as_object(scope, state, "ownerElement").zip(object_string_property(scope, state, "localName").or_else(|| object_string_property(scope, state, "name"))) {
        Some((owner, local_name)) => {
            let namespace = attr_state_nullable_string(scope, state, "namespaceURI");
            let Some(value) = check_attribute_write_on_object(scope, owner, namespace.as_deref(), &local_name, value, string_value, "Failed to set the 'value' property on 'Attr'") else {
                return;
            };
            value
        }
        None => string_value,
    };
    let _ = state.set(
        scope,
        v8str(scope, "value").into(),
        v8_string(scope, &string_value)
            .map(Into::<v8::Local<'_, v8::Value>>::into)
            .unwrap_or_else(|| v8::String::empty(scope).into()),
    );
    let Some(name) = object_string_property(scope, state, "name") else {
        return;
    };
    if let Some(owner) = object_property_as_object(scope, state, "ownerElement") {
        if attr_value_setter_wrote_live_native(scope, owner, state, &name, &string_value) {
            return;
        }
        if attr_value_setter_wrote_native(scope, owner, state, &name, &string_value) {
            return;
        }
        let namespace = state
            .get(scope, v8str(scope, "namespaceURI").into())
            .unwrap_or_else(|| v8::null(scope).into());
        if namespace.is_null_or_undefined() && name == name.to_ascii_lowercase() {
            let _ = call_object_method(
                scope,
                owner,
                "setAttribute",
                &[
                    v8_string(scope, &name)
                        .map(Into::<v8::Local<'_, v8::Value>>::into)
                        .unwrap_or_else(|| v8::String::empty(scope).into()),
                    v8_string(scope, &string_value)
                        .map(Into::<v8::Local<'_, v8::Value>>::into)
                        .unwrap_or_else(|| v8::String::empty(scope).into()),
                ],
            );
        } else {
            let set_attribute_ns_result = call_object_method(
                scope,
                owner,
                "setAttributeNS",
                &[
                    namespace,
                    v8_string(scope, &name)
                        .map(Into::<v8::Local<'_, v8::Value>>::into)
                        .unwrap_or_else(|| v8::String::empty(scope).into()),
                    v8_string(scope, &string_value)
                        .map(Into::<v8::Local<'_, v8::Value>>::into)
                        .unwrap_or_else(|| v8::String::empty(scope).into()),
                ],
            );
            if set_attribute_ns_result.is_none() {
                let _ = call_object_method(
                    scope,
                    owner,
                    "setAttribute",
                    &[
                        v8_string(scope, &name)
                            .map(Into::<v8::Local<'_, v8::Value>>::into)
                            .unwrap_or_else(|| v8::String::empty(scope).into()),
                        v8_string(scope, &string_value)
                            .map(Into::<v8::Local<'_, v8::Value>>::into)
                            .unwrap_or_else(|| v8::String::empty(scope).into()),
                    ],
                );
            }
        }
    }
}

fn attr_value_setter_wrote_live_native<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
    state: v8::Local<'s, v8::Object>,
    name: &str,
    value: &str,
) -> bool {
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object(scope, owner) else {
        return false;
    };
    let namespace = attr_state_nullable_string(scope, state, "namespaceURI");
    let local_name = object_string_property(scope, state, "localName")
        .filter(|local_name| !local_name.is_empty())
        .or_else(|| name.rsplit_once(':').map(|(_, local)| local.to_owned()))
        .unwrap_or_else(|| name.to_owned());
    let prefix = attr_state_nullable_string(scope, state, "prefix");
    let normalized_name = unsafe { &*runtime_ptr }
        .dom_host()
        .dom()
        .normalized_attribute_name(handle, name);
    if namespace.is_none() && normalized_name.as_deref() == Some(name) {
        custom_elements::with_custom_element_reaction_scope(scope, runtime_ptr, |scope| {
            let _ = set_live_element_attribute_appending_to_current_reaction_queue(
                scope,
                runtime_ptr,
                handle,
                name,
                value,
            );
        });
    } else {
        custom_elements::with_custom_element_reaction_scope(scope, runtime_ptr, |scope| {
            let _ = set_live_element_attribute_ns_appending_to_current_reaction_queue(
                scope,
                runtime_ptr,
                handle,
                namespace.as_deref(),
                prefix.as_deref(),
                &local_name,
                name,
                value,
            );
        });
    }
    true
}

fn attr_value_setter_wrote_native<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
    state: v8::Local<'s, v8::Object>,
    name: &str,
    value: &str,
) -> bool {
    let Some((runtime_ptr, _)) = detached_native_element_runtime_and_handle(scope, owner) else {
        return false;
    };
    let namespace = attr_state_nullable_string(scope, state, "namespaceURI");
    if namespace.is_none() {
        let name = detached_attribute_name(scope, owner, name);
        custom_elements::with_custom_element_reaction_scope(scope, runtime_ptr, |scope| {
            let _ = write_detached_native_attribute_appending_to_current_reaction_queue(
                scope, owner, &name, value,
            );
        });
        return true;
    }
    let local_name = object_string_property(scope, state, "localName")
        .filter(|local_name| !local_name.is_empty())
        .or_else(|| name.rsplit_once(':').map(|(_, local)| local.to_owned()))
        .unwrap_or_else(|| name.to_owned());
    let prefix = attr_state_nullable_string(scope, state, "prefix");
    custom_elements::with_custom_element_reaction_scope(scope, runtime_ptr, |scope| {
        let _ = write_detached_native_attribute_ns_appending_to_current_reaction_queue(
            scope,
            owner,
            namespace.as_deref(),
            prefix.as_deref(),
            name,
            &local_name,
            value,
        );
    });
    true
}

fn attr_state_nullable_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    state: v8::Local<'s, v8::Object>,
    property: &str,
) -> Option<String> {
    let key = v8_string(scope, property)?;
    let value = state.get(scope, key.into())?;
    if value.is_null_or_undefined() {
        return None;
    }
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .filter(|value| !value.is_empty())
}
