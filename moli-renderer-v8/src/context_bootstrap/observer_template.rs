use super::media_queries::{
    media_query_list_add_listener_callback, media_query_list_remove_listener_callback,
};
use super::performance_runtime::{
    performance_entry_list_get_entries_by_name_callback,
    performance_entry_list_get_entries_by_type_callback,
    performance_entry_list_get_entries_callback, performance_observer_disconnect_callback,
    performance_observer_observe_callback, performance_observer_take_records_callback,
};
use super::resize_observer_runtime::{
    self, resize_observer_disconnect_callback, resize_observer_observe_callback,
    resize_observer_unobserve_callback,
};
use crate::observer_runtime;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MutationObserver, receiver)]
struct MutationObserverTemplateMethodsDeclaration {
    #[webapi(enumerable, 
        method,
        length = 0,
        callback = observer_runtime::mutation_observer_disconnect_callback
    )]
    disconnect: (),
    #[webapi(enumerable, method, length = 1, callback = observer_runtime::mutation_observer_observe_callback)]
    observe: (),
    #[webapi(enumerable, 
        method,
        length = 0,
        callback = observer_runtime::mutation_observer_take_records_callback
    )]
    take_records: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IntersectionObserver, receiver)]
struct IntersectionObserverTemplateMethodsDeclaration {
    #[webapi(enumerable, method, length = 0, callback = observer_runtime::intersection_observer_disconnect_callback)]
    disconnect: (),
    #[webapi(enumerable, method, length = 1, callback = observer_runtime::intersection_observer_observe_callback)]
    observe: (),
    #[webapi(enumerable, method, length = 0, callback = observer_runtime::intersection_observer_take_records_callback)]
    take_records: (),
    #[webapi(enumerable, method, length = 1, callback = observer_runtime::intersection_observer_unobserve_callback)]
    unobserve: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaQueryList, enumerable, receiver)]
struct MediaQueryListTemplateMethodsDeclaration {
    #[webapi(method, length = 1, callback = media_query_list_add_listener_callback)]
    add_listener: (),

    #[webapi(method, length = 1, callback = media_query_list_remove_listener_callback)]
    remove_listener: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ResizeObserver, enumerable, receiver)]
struct ResizeObserverTemplateMethodsDeclaration {
    #[webapi(method, length = 0, callback = resize_observer_disconnect_callback)]
    disconnect: (),

    #[webapi(method, length = 1, callback = resize_observer_observe_callback)]
    observe: (),

    #[webapi(method, length = 1, callback = resize_observer_unobserve_callback)]
    unobserve: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceObserver, receiver)]
struct PerformanceObserverTemplateMethodsDeclaration {
    #[webapi(enumerable, method, length = 0, callback = performance_observer_disconnect_callback)]
    disconnect: (),
    #[webapi(enumerable, method, length = 0, callback = performance_observer_observe_callback)]
    observe: (),
    #[webapi(enumerable, method, length = 0, callback = performance_observer_take_records_callback)]
    take_records: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceObserverEntryList, receiver)]
struct PerformanceObserverEntryListTemplateMethodsDeclaration {
    #[webapi(enumerable, method, length = 0, callback = performance_entry_list_get_entries_callback)]
    get_entries: (),
    #[webapi(enumerable, 
        method,
        length = 1,
        callback = performance_entry_list_get_entries_by_name_callback
    )]
    get_entries_by_name: (),
    #[webapi(enumerable, 
        method,
        length = 1,
        callback = performance_entry_list_get_entries_by_type_callback
    )]
    get_entries_by_type: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MutationRecord, enumerable)]
struct MutationRecordPrototypeDeclaration {
    #[webapi(accessor_property = "type", getter = mutation_record_attribute_getter_callback, data = crate::util::callback_data_index_value(scope, 0))]
    r#type: (),
    #[webapi(accessor_property = "target", getter = mutation_record_attribute_getter_callback, data = crate::util::callback_data_index_value(scope, 1))]
    r#target: (),
    #[webapi(accessor_property = "addedNodes", getter = mutation_record_attribute_getter_callback, data = crate::util::callback_data_index_value(scope, 2))]
    r#added_nodes: (),
    #[webapi(accessor_property = "removedNodes", getter = mutation_record_attribute_getter_callback, data = crate::util::callback_data_index_value(scope, 3))]
    r#removed_nodes: (),
    #[webapi(accessor_property = "previousSibling", getter = mutation_record_attribute_getter_callback, data = crate::util::callback_data_index_value(scope, 4))]
    r#previous_sibling: (),
    #[webapi(accessor_property = "nextSibling", getter = mutation_record_attribute_getter_callback, data = crate::util::callback_data_index_value(scope, 5))]
    r#next_sibling: (),
    #[webapi(accessor_property = "attributeName", getter = mutation_record_attribute_getter_callback, data = crate::util::callback_data_index_value(scope, 6))]
    r#attribute_name: (),
    #[webapi(accessor_property = "attributeNamespace", getter = mutation_record_attribute_getter_callback, data = crate::util::callback_data_index_value(scope, 7))]
    r#attribute_namespace: (),
    #[webapi(accessor_property = "oldValue", getter = mutation_record_attribute_getter_callback, data = crate::util::callback_data_index_value(scope, 8))]
    r#old_value: (),
}

const MUTATION_RECORD_ATTRIBUTE_SLOTS: &[&str] = &[
    "__moliMutationRecordType", "__moliMutationRecordTarget", "__moliMutationRecordAddedNodes",
    "__moliMutationRecordRemovedNodes", "__moliMutationRecordPreviousSibling",
    "__moliMutationRecordNextSibling", "__moliMutationRecordAttributeName",
    "__moliMutationRecordAttributeNamespace", "__moliMutationRecordOldValue",
];

/// 从MutationRecord的V8私有槽读取原型属性。
///
/// # 参数
/// - `scope`：当前Realm的V8作用域。
/// - `args`：带有MutationRecord receiver和槽索引的访问器参数。
/// - `rv`：V8返回值槽。
/// # 返回
/// 返回对应的MutationRecord字段值；未初始化槽返回`undefined`。
/// # 错误
/// receiver不是MutationRecord时抛出`TypeError`。
/// # 调用注意事项
/// 字段索引按MutationRecord原型声明顺序映射到隐藏槽。
fn mutation_record_attribute_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::MutationRecord::is_instance(scope, args.this()) { crate::util::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, MUTATION_RECORD_ATTRIBUTE_SLOTS, "MutationRecord attribute") else { rv.set_undefined(); return; };
    rv.set(crate::util::get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()));
}

pub(super) fn install_observer_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    spec_name: &str,
) {
    match spec_name {
        "MutationRecord" => MutationRecordPrototypeDeclaration::initialize_prototype_template(scope, template.prototype_template(scope)),
        "MutationObserver" => {
            let proto = template.prototype_template(scope);
            MutationObserverTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
        }
        "IntersectionObserver" => {
            let proto = template.prototype_template(scope);
            IntersectionObserverTemplateMethodsDeclaration::initialize_prototype_template(
                scope, proto,
            );
        }
        "MediaQueryList" => {
            let proto = template.prototype_template(scope);
            MediaQueryListTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
        }
        "ResizeObserver" => {
            let proto = template.prototype_template(scope);
            ResizeObserverTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
        }
        "ResizeObserverSize" => resize_observer_runtime::ResizeObserverSizePrototypeDeclaration::initialize_prototype_template(scope, template.prototype_template(scope)),
        "ResizeObserverEntry" => resize_observer_runtime::ResizeObserverEntryPrototypeDeclaration::initialize_prototype_template(scope, template.prototype_template(scope)),
        "PerformanceObserver" => {
            let proto = template.prototype_template(scope);
            PerformanceObserverTemplateMethodsDeclaration::initialize_prototype_template(
                scope, proto,
            );
        }
        "PerformanceObserverEntryList" => {
            let proto = template.prototype_template(scope);
            PerformanceObserverEntryListTemplateMethodsDeclaration::initialize_prototype_template(
                scope, proto,
            );
        }
        _ => {}
    }
}
