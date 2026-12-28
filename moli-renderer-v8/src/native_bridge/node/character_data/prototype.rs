use crate::web_api_interfaces;
use crate::{
    native_bridge::{document, node::node_runtime_and_handle_from_args_or_detached},
    webidl,
};
use moli_webapi_declare::WebApiFunctionTemplate;

use super::*;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CharacterData, enumerable, receiver)]
struct CharacterDataPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = character_data_data_getter_callback,
        setter = character_data_data_setter_callback
    )]
    data: (),
    #[webapi(accessor_property, getter = character_data_length_getter_callback)]
    length: (),
    #[webapi(accessor_property, getter = super::super::non_document_type_child_node_previous_element_sibling_getter_function)]
    previous_element_sibling: (),
    #[webapi(accessor_property, getter = super::super::non_document_type_child_node_next_element_sibling_getter_function)]
    next_element_sibling: (),
    #[webapi(method, length = 0, callback = super::super::node_after_callback)]
    after: (),
    #[webapi(method, length = 1, callback = character_data_append_data_callback)]
    append_data: (),
    #[webapi(method, length = 0, callback = super::super::node_before_callback)]
    before: (),
    #[webapi(method, length = 2, callback = character_data_delete_data_callback)]
    delete_data: (),
    #[webapi(method, length = 2, callback = character_data_insert_data_callback)]
    insert_data: (),
    #[webapi(method, length = 0, callback = super::super::node_remove_callback)]
    remove: (),
    #[webapi(method, length = 3, callback = character_data_replace_data_callback)]
    replace_data: (),
    #[webapi(method, length = 0, callback = super::super::node_replace_with_callback)]
    replace_with: (),
    #[webapi(method, length = 2, callback = character_data_substring_data_callback)]
    substring_data: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Text, enumerable, receiver)]
struct TextPrototypeDeclaration {
    #[webapi(accessor_property, getter = text_whole_text_getter_callback)]
    whole_text: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Text"))]
    assigned_slot: (),
    #[webapi(method, length = 1, callback = text_split_text_callback)]
    split_text: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ProcessingInstruction, enumerable, receiver)]
struct ProcessingInstructionPrototypeDeclaration {
    #[webapi(accessor_property, getter = processing_instruction_target_getter_callback)]
    target: (),
    #[webapi(accessor_property, getter = processing_instruction_sheet_getter_callback)]
    sheet: (),
    #[webapi(method, length = 1, callback = super::pi_attributes::processing_instruction_attribute_callback, data = crate::util::v8str(scope, "getAttribute"))]
    get_attribute: (),
    #[webapi(method, length = 0, callback = super::pi_attributes::processing_instruction_attribute_callback, data = crate::util::v8str(scope, "getAttributeNames"))]
    get_attribute_names: (),
    #[webapi(method, length = 1, callback = super::pi_attributes::processing_instruction_attribute_callback, data = crate::util::v8str(scope, "hasAttribute"))]
    has_attribute: (),
    #[webapi(method, length = 0, callback = super::pi_attributes::processing_instruction_attribute_callback, data = crate::util::v8str(scope, "hasAttributes"))]
    has_attributes: (),
    #[webapi(method, length = 1, callback = super::pi_attributes::processing_instruction_attribute_callback, data = crate::util::v8str(scope, "removeAttribute"))]
    remove_attribute: (),
    #[webapi(method, length = 2, callback = super::pi_attributes::processing_instruction_attribute_callback, data = crate::util::v8str(scope, "setAttribute"))]
    set_attribute: (),
    #[webapi(method, length = 1, callback = super::pi_attributes::processing_instruction_attribute_callback, data = crate::util::v8str(scope, "toggleAttribute"))]
    toggle_attribute: (),
}

fn receiver_has_native_node<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: &v8::FunctionCallbackArguments<'a>,
) -> bool {
    node_runtime_and_handle_from_args_or_detached(scope, args).is_ok()
}

fn character_data_append_data_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    rv: v8::ReturnValue<'a, v8::Value>,
) {
    if receiver_has_native_node(scope, &args) {
        node_append_data_callback(scope, args, rv);
    } else {
        document::detached_character_data_append_data_callback(scope, args, rv);
    }
}

fn character_data_delete_data_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    rv: v8::ReturnValue<'a, v8::Value>,
) {
    if receiver_has_native_node(scope, &args) {
        node_delete_data_callback(scope, args, rv);
    } else {
        document::detached_character_data_delete_data_callback(scope, args, rv);
    }
}

fn character_data_insert_data_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    rv: v8::ReturnValue<'a, v8::Value>,
) {
    if receiver_has_native_node(scope, &args) {
        node_insert_data_callback(scope, args, rv);
    } else {
        document::detached_character_data_insert_data_callback(scope, args, rv);
    }
}

fn character_data_replace_data_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    rv: v8::ReturnValue<'a, v8::Value>,
) {
    if receiver_has_native_node(scope, &args) {
        node_replace_data_callback(scope, args, rv);
    } else {
        document::detached_character_data_replace_data_callback(scope, args, rv);
    }
}

fn character_data_substring_data_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    rv: v8::ReturnValue<'a, v8::Value>,
) {
    if receiver_has_native_node(scope, &args) {
        node_substring_data_callback(scope, args, rv);
    } else {
        document::detached_character_data_substring_data_callback(scope, args, rv);
    }
}

fn text_split_text_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    rv: v8::ReturnValue<'a, v8::Value>,
) {
    if receiver_has_native_node(scope, &args) {
        node_split_text_callback(scope, args, rv);
    } else {
        document::detached_text_split_text_callback(scope, args, rv);
    }
}

fn character_data_data_getter_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if receiver_has_native_node(scope, &args) {
        let Ok((runtime_ptr, handle)) =
            node_runtime_and_handle_from_object_or_detached(scope, args.this())
        else {
            rv.set_undefined();
            return;
        };
        let Some(units) =
            super::helpers::character_data_utf16_units(unsafe { &*runtime_ptr }, handle)
        else {
            rv.set_undefined();
            return;
        };
        super::helpers::set_utf16_return_value(scope, &mut rv, &units);
        return;
    }
    let value = document::detached_character_data_value(scope, args.this());
    let Some(value) = v8_string(scope, &value) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

fn character_data_data_setter_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if receiver_has_native_node(scope, &args) {
        let Some(value) = super::helpers::dom_string_utf16_value_or_throw(
            scope,
            args.get(0),
            webidl::Context::member("CharacterData", "data"),
            true,
        ) else {
            return;
        };
        replace_character_data(scope, args.this(), &value);
    } else {
        let value = if args.get(0).is_null() {
            String::new()
        } else {
            let Some(value) = args.get(0).to_string(scope) else {
                rv.set_undefined();
                return;
            };
            value.to_rust_string_lossy(scope)
        };
        replace_character_data(scope, args.this(), &value.encode_utf16().collect::<Vec<_>>());
    }
    rv.set_undefined();
}

/// 整体替换节点的文本：派发变动记录并重置落在其中的 Range 端点。
pub(super) fn replace_character_data<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, units: &[u16]) {
    let inserted_count = units.len() as u32;
    if let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, node) {
        let runtime = unsafe { &mut *runtime_ptr };
        let removed_count = runtime.character_data_utf16_units(handle).map_or(0, |current| current.len() as u32);
        // 写入相同内容也要产生变更记录，与 Chrome 一致。
        if runtime.set_character_data_utf16_units_for_edit(scope, runtime_ptr, handle, units) { document::detached_record_tree_mutation(scope, node); }
        crate::context_bootstrap::live_ranges_character_data_reset(scope, handle, removed_count, inserted_count);
        return;
    }
    let removed_count = document::detached_character_data_length(scope, node) as u32;
    document::set_detached_character_data_value(scope, node, &String::from_utf16_lossy(units));
    crate::context_bootstrap::live_ranges_detached_character_data_reset(scope, node, removed_count, inserted_count);
}

fn character_data_length_getter_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let length = if receiver_has_native_node(scope, &args) {
        node_character_data_length_from_object(scope, args.this())
    } else {
        document::detached_character_data_length(scope, args.this())
    };
    rv.set(v8::Integer::new(scope, length).into());
}

fn text_whole_text_getter_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if receiver_has_native_node(scope, &args) {
        let Some(units) = node_whole_text_utf16_units_from_object(scope, args.this()) else {
            rv.set_undefined();
            return;
        };
        super::helpers::set_utf16_return_value(scope, &mut rv, &units);
        return;
    }
    let Some(value) = document::detached_text_whole_text_value(scope, args.this()) else {
        rv.set_undefined();
        return;
    };
    let Some(value) = v8_string(scope, &value) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

fn processing_instruction_target_getter_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value =
        if let Some(value) = document::detached_processing_instruction_target(scope, args.this()) {
            value
        } else {
            let Ok((runtime_ptr, handle)) =
                node_runtime_and_handle_from_object_or_detached(scope, args.this())
            else {
                webidl::throw_type_error(
                    scope,
                    "Illegal invocation",
                );
                rv.set_undefined();
                return;
            };
            let Some(value) = (unsafe { &*runtime_ptr })
                .dom_host()
                .node(handle)
                .and_then(Node::target)
                .map(str::to_owned)
            else {
                webidl::throw_type_error(
                    scope,
                    "Illegal invocation",
                );
                rv.set_undefined();
                return;
            };
            value
        };
    let Some(value) = v8_string(scope, &value) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

/// 读取 ProcessingInstruction.sheet。
///
/// 参数 `scope` 为当前 V8 作用域，`args` 提供调用 receiver，`rv` 接收 getter 结果。
/// 返回 `null`；receiver 非 ProcessingInstruction 时抛出 `TypeError`。
/// 调用注意事项：sheet 尚未实现，合法 receiver 暂返回空值。
fn processing_instruction_sheet_getter_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::ProcessingInstruction::is_instance(scope, args.this()) {
        webidl::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set_null();
}

pub(crate) fn install_character_data_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    match interface_name {
        "CharacterData" => {
            CharacterDataPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Text" => {
            TextPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ProcessingInstruction" => {
            ProcessingInstructionPrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}
