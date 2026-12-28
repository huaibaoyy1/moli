use super::*;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;
use crate::context_bootstrap::indexed_db::slots::{
    INDEXED_DB_DATABASE_NAME_SLOT, INDEXED_DB_DATABASE_OBJECT_STORE_NAMES_SLOT,
    INDEXED_DB_DATABASE_ON_ABORT_SLOT, INDEXED_DB_DATABASE_ON_CLOSE_SLOT,
    INDEXED_DB_DATABASE_ON_ERROR_SLOT, INDEXED_DB_DATABASE_ON_VERSION_CHANGE_SLOT,
    INDEXED_DB_DATABASE_VERSION_SLOT, INDEXED_DB_TRANSACTION_DATABASE_SLOT,
    INDEXED_DB_TRANSACTION_DURABILITY_SLOT, INDEXED_DB_TRANSACTION_ERROR_SLOT, INDEXED_DB_TRANSACTION_MODE_SLOT,
    INDEXED_DB_TRANSACTION_OBJECT_STORE_NAMES_SLOT, INDEXED_DB_TRANSACTION_ON_ABORT_SLOT,
    INDEXED_DB_TRANSACTION_ON_COMPLETE_SLOT, INDEXED_DB_TRANSACTION_ON_ERROR_SLOT,
};

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBDatabase, enumerable)]
struct IdbDatabasePrototypeDeclaration {
    #[webapi(accessor_property, getter = idb_database_attribute_getter, data = crate::util::callback_data_index_value(scope, 0))]
    name: (),
    #[webapi(accessor_property, getter = idb_database_attribute_getter, data = crate::util::callback_data_index_value(scope, 1))]
    version: (),
    #[webapi(accessor_property = "objectStoreNames", getter = idb_database_attribute_getter, data = crate::util::callback_data_index_value(scope, 2))]
    object_store_names: (),
    #[webapi(accessor_property, getter = idb_database_handler_getter, setter = idb_database_handler_setter, data = crate::util::callback_data_index_value(scope, 0))]
    onabort: (),
    #[webapi(accessor_property, getter = idb_database_handler_getter, setter = idb_database_handler_setter, data = crate::util::callback_data_index_value(scope, 1))]
    onclose: (),
    #[webapi(accessor_property, getter = idb_database_handler_getter, setter = idb_database_handler_setter, data = crate::util::callback_data_index_value(scope, 2))]
    onerror: (),
    #[webapi(accessor_property = "onversionchange", getter = idb_database_handler_getter, setter = idb_database_handler_setter, data = crate::util::callback_data_index_value(scope, 3))]
    on_version_change: (),
    #[webapi(method, length = 0, callback = idb_database_close_callback)]
    close: (),
    #[webapi(method, length = 1, callback = idb_database_create_object_store_callback)]
    create_object_store: (),
    #[webapi(method, length = 1, callback = idb_database_delete_object_store_callback)]
    delete_object_store: (),
    #[webapi(method, length = 1, callback = idb_database_transaction_callback)]
    transaction: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBTransaction, enumerable)]
struct IdbTransactionPrototypeDeclaration {
    #[webapi(accessor_property = "objectStoreNames", getter = idb_transaction_attribute_getter, data = crate::util::callback_data_index_value(scope, 0))]
    object_store_names: (),
    #[webapi(accessor_property, getter = idb_transaction_attribute_getter, data = crate::util::callback_data_index_value(scope, 1))]
    mode: (),
    #[webapi(accessor_property, getter = idb_transaction_durability_getter)]
    durability: (),
    #[webapi(accessor_property, getter = idb_transaction_attribute_getter, data = crate::util::callback_data_index_value(scope, 2))]
    db: (),
    #[webapi(accessor_property, getter = idb_transaction_attribute_getter, data = crate::util::callback_data_index_value(scope, 3))]
    error: (),
    #[webapi(accessor_property, getter = idb_transaction_handler_getter, setter = idb_transaction_handler_setter, data = crate::util::callback_data_index_value(scope, 0))]
    onabort: (),
    #[webapi(accessor_property, getter = idb_transaction_handler_getter, setter = idb_transaction_handler_setter, data = crate::util::callback_data_index_value(scope, 1))]
    oncomplete: (),
    #[webapi(accessor_property, getter = idb_transaction_handler_getter, setter = idb_transaction_handler_setter, data = crate::util::callback_data_index_value(scope, 2))]
    onerror: (),
    #[webapi(method, length = 0, callback = idb_transaction_abort_callback)]
    abort: (),
    #[webapi(method, length = 0, callback = idb_transaction_commit_callback)]
    commit: (),
    #[webapi(method, length = 1, callback = idb_transaction_object_store_callback)]
    object_store: (),
}

const IDB_DATABASE_ATTRIBUTE_SLOTS: &[&str] = &[
    INDEXED_DB_DATABASE_NAME_SLOT, INDEXED_DB_DATABASE_VERSION_SLOT,
    INDEXED_DB_DATABASE_OBJECT_STORE_NAMES_SLOT,
];
const IDB_DATABASE_EVENT_HANDLER_SLOTS: &[&str] = &[
    INDEXED_DB_DATABASE_ON_ABORT_SLOT, INDEXED_DB_DATABASE_ON_CLOSE_SLOT,
    INDEXED_DB_DATABASE_ON_ERROR_SLOT, INDEXED_DB_DATABASE_ON_VERSION_CHANGE_SLOT,
];
const IDB_TRANSACTION_ATTRIBUTE_SLOTS: &[&str] = &[
    INDEXED_DB_TRANSACTION_OBJECT_STORE_NAMES_SLOT, INDEXED_DB_TRANSACTION_MODE_SLOT,
    INDEXED_DB_TRANSACTION_DATABASE_SLOT, INDEXED_DB_TRANSACTION_ERROR_SLOT,
];
const IDB_TRANSACTION_EVENT_HANDLER_SLOTS: &[&str] = &[
    INDEXED_DB_TRANSACTION_ON_ABORT_SLOT, INDEXED_DB_TRANSACTION_ON_COMPLETE_SLOT,
    INDEXED_DB_TRANSACTION_ON_ERROR_SLOT,
];

fn idb_database_attribute_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBDatabase::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_DATABASE_ATTRIBUTE_SLOTS, "IDBDatabase attribute") else { rv.set_undefined(); return; };
    rv.set(crate::context_bootstrap::indexed_db::object_hidden_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()));
}

fn idb_transaction_attribute_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBTransaction::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_TRANSACTION_ATTRIBUTE_SLOTS, "IDBTransaction attribute") else { rv.set_undefined(); return; };
    rv.set(crate::context_bootstrap::indexed_db::object_hidden_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()));
}

fn idb_transaction_durability_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBTransaction::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(crate::context_bootstrap::indexed_db::object_hidden_value(scope, args.this(), INDEXED_DB_TRANSACTION_DURABILITY_SLOT).unwrap_or_else(|| crate::util::v8str(scope, "default").into()));
}

fn idb_database_handler_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBDatabase::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_DATABASE_EVENT_HANDLER_SLOTS, "IDBDatabase event handler") else { rv.set_null(); return; };
    rv.set(crate::context_bootstrap::indexed_db::object_hidden_value(scope, args.this(), slot).unwrap_or_else(|| v8::null(scope).into()));
}

fn idb_database_handler_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBDatabase::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_DATABASE_EVENT_HANDLER_SLOTS, "IDBDatabase event handler") else { return; };
    let value = args.get(0);
    let value = if value.is_function() { value } else { v8::null(scope).into() };
    crate::context_bootstrap::indexed_db::set_indexed_db_slot_value(scope, args.this(), slot, value);
}

fn idb_transaction_handler_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBTransaction::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_TRANSACTION_EVENT_HANDLER_SLOTS, "IDBTransaction event handler") else { rv.set_null(); return; };
    rv.set(crate::context_bootstrap::indexed_db::object_hidden_value(scope, args.this(), slot).unwrap_or_else(|| v8::null(scope).into()));
}

fn idb_transaction_handler_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBTransaction::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_TRANSACTION_EVENT_HANDLER_SLOTS, "IDBTransaction event handler") else { return; };
    let value = args.get(0);
    let value = if value.is_function() { value } else { v8::null(scope).into() };
    crate::context_bootstrap::indexed_db::set_indexed_db_slot_value(scope, args.this(), slot, value);
}

pub(super) fn install_database_and_transaction_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    interface_name: &str,
) {
    match interface_name {
        "IDBDatabase" => {
            IdbDatabasePrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "IDBTransaction" => {
            IdbTransactionPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}
