use super::*;
use crate::web_api_interfaces;
use crate::webidl;
use crate::context_bootstrap::indexed_db::slots::{
    INDEXED_DB_REQUEST_ERROR_SLOT, INDEXED_DB_REQUEST_ON_BLOCKED_SLOT,
    INDEXED_DB_REQUEST_ON_ERROR_SLOT, INDEXED_DB_REQUEST_ON_SUCCESS_SLOT,
    INDEXED_DB_REQUEST_ON_UPGRADE_NEEDED_SLOT, INDEXED_DB_REQUEST_READY_STATE_SLOT,
    INDEXED_DB_REQUEST_RESULT_SLOT, INDEXED_DB_REQUEST_SOURCE_SLOT,
    INDEXED_DB_REQUEST_TRANSACTION_SLOT,
};
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBFactory, receiver)]
struct IdbFactoryPrototypeDeclaration {
    #[webapi(enumerable, method, length = 2, callback = idb_factory_cmp_callback)]
    cmp: (),
    #[webapi(enumerable, method, length = 0, callback = idb_factory_databases_callback, returns_promise)]
    databases: (),
    #[webapi(enumerable, method, length = 1, callback = idb_factory_delete_database_callback)]
    delete_database: (),
    #[webapi(enumerable, method, length = 1, callback = idb_factory_open_callback)]
    open: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBRequest, enumerable, receiver)]
struct IdbRequestPrototypeDeclaration {
    #[webapi(accessor_property, getter = idb_request_attribute_getter, data = crate::util::callback_data_index_value(scope, 0))]
    result: (),
    #[webapi(accessor_property, getter = idb_request_attribute_getter, data = crate::util::callback_data_index_value(scope, 1))]
    error: (),
    #[webapi(accessor_property, getter = idb_request_attribute_getter, data = crate::util::callback_data_index_value(scope, 2))]
    source: (),
    #[webapi(accessor_property, getter = idb_request_attribute_getter, data = crate::util::callback_data_index_value(scope, 3))]
    transaction: (),
    #[webapi(accessor_property = "readyState", getter = idb_request_attribute_getter, data = crate::util::callback_data_index_value(scope, 4))]
    ready_state: (),
    #[webapi(accessor_property, getter = idb_request_handler_getter, setter = idb_request_handler_setter, data = crate::util::callback_data_index_value(scope, 0))]
    onsuccess: (),
    #[webapi(accessor_property, getter = idb_request_handler_getter, setter = idb_request_handler_setter, data = crate::util::callback_data_index_value(scope, 1))]
    onerror: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBOpenDBRequest, enumerable, receiver)]
struct IdbOpenRequestPrototypeDeclaration {
    #[webapi(accessor_property, getter = idb_open_request_handler_getter, setter = idb_open_request_handler_setter, data = crate::util::callback_data_index_value(scope, 0))]
    onblocked: (),
    #[webapi(accessor_property, getter = idb_open_request_handler_getter, setter = idb_open_request_handler_setter, data = crate::util::callback_data_index_value(scope, 1))]
    onupgradeneeded: (),
}

const IDB_REQUEST_ATTRIBUTE_SLOTS: &[&str] = &[INDEXED_DB_REQUEST_RESULT_SLOT, INDEXED_DB_REQUEST_ERROR_SLOT, INDEXED_DB_REQUEST_SOURCE_SLOT, INDEXED_DB_REQUEST_TRANSACTION_SLOT, INDEXED_DB_REQUEST_READY_STATE_SLOT];
const IDB_REQUEST_EVENT_HANDLERS: &[(&str, &str)] = &[(INDEXED_DB_REQUEST_ON_SUCCESS_SLOT, "success"), (INDEXED_DB_REQUEST_ON_ERROR_SLOT, "error")];
const IDB_OPEN_REQUEST_EVENT_HANDLERS: &[(&str, &str)] = &[(INDEXED_DB_REQUEST_ON_BLOCKED_SLOT, "blocked"), (INDEXED_DB_REQUEST_ON_UPGRADE_NEEDED_SLOT, "upgradeneeded")];

fn idb_request_attribute_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBRequest::is_instance(scope, args.this()) { webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_REQUEST_ATTRIBUTE_SLOTS, "IDBRequest attribute") else { rv.set_undefined(); return; };
    if matches!(slot, INDEXED_DB_REQUEST_RESULT_SLOT | INDEXED_DB_REQUEST_ERROR_SLOT)
        && crate::context_bootstrap::indexed_db::object_string_property(scope, args.this(), INDEXED_DB_REQUEST_READY_STATE_SLOT).as_deref() == Some("pending")
    {
        crate::context_bootstrap::throw_dom_exception_value(scope, "The request has not finished.", "InvalidStateError");
        return;
    }
    rv.set(crate::context_bootstrap::indexed_db::object_hidden_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()));
}

fn idb_request_handler_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBRequest::is_instance(scope, args.this()) { webidl::throw_type_error(scope, "Illegal invocation"); return; }
    idb_event_handler_getter(scope, args, rv, IDB_REQUEST_EVENT_HANDLERS, "IDBRequest event handler");
}

fn idb_request_handler_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBRequest::is_instance(scope, args.this()) { webidl::throw_type_error(scope, "Illegal invocation"); return; }
    idb_event_handler_setter(scope, args, rv, IDB_REQUEST_EVENT_HANDLERS, "IDBRequest event handler");
}

fn idb_open_request_handler_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBOpenDBRequest::is_instance(scope, args.this()) { webidl::throw_type_error(scope, "Illegal invocation"); return; }
    idb_event_handler_getter(scope, args, rv, IDB_OPEN_REQUEST_EVENT_HANDLERS, "IDBOpenDBRequest event handler");
}

fn idb_open_request_handler_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBOpenDBRequest::is_instance(scope, args.this()) { webidl::throw_type_error(scope, "Illegal invocation"); return; }
    idb_event_handler_setter(scope, args, rv, IDB_OPEN_REQUEST_EVENT_HANDLERS, "IDBOpenDBRequest event handler");
}

/// 读取事件处理属性；`handlers` 按回调序号列出私有槽与事件类型。调用方已校验 receiver。
pub(super) fn idb_event_handler_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>, handlers: &[(&'static str, &'static str)], context: &'static str) {
    let Some((slot, _)) = crate::util::callback_data_item(scope, &args, handlers, context) else { rv.set_null(); return; };
    rv.set(crate::util::get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::null(scope).into()));
}

/// 写入事件处理属性并在监听列表里占位；`handlers` 含义同 [`idb_event_handler_getter`]。
pub(super) fn idb_event_handler_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>, handlers: &[(&'static str, &'static str)], context: &'static str) {
    let Some((slot, event_type)) = crate::util::callback_data_item(scope, &args, handlers, context) else { return; };
    crate::context_bootstrap::set_event_handler_attribute(scope, args.this(), slot, event_type, args.get(0));
}

pub(super) fn install_factory_and_request_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    interface_name: &str,
) {
    match interface_name {
        "IDBFactory" => {
            IdbFactoryPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "IDBRequest" => {
            IdbRequestPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "IDBOpenDBRequest" => IdbOpenRequestPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        _ => {}
    }
}
