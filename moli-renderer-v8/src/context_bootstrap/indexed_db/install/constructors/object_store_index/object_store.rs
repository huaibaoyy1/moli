use super::*;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;
use crate::context_bootstrap::indexed_db::slots::{
    INDEXED_DB_OBJECT_STORE_AUTO_INCREMENT_SLOT, INDEXED_DB_OBJECT_STORE_INDEX_NAMES_SLOT,
    INDEXED_DB_OBJECT_STORE_KEY_PATH_SLOT, INDEXED_DB_OBJECT_STORE_NAME_SLOT,
    INDEXED_DB_OBJECT_STORE_TRANSACTION_SLOT,
};

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBObjectStore, enumerable)]
struct IdbObjectStorePrototypeDeclaration {
    #[webapi(accessor_property, getter = idb_object_store_attribute_getter, setter = idb_object_store_name_setter, data = crate::util::callback_data_index_value(scope, 0))]
    name: (),
    #[webapi(accessor_property = "keyPath", getter = idb_object_store_attribute_getter, data = crate::util::callback_data_index_value(scope, 1))]
    key_path: (),
    #[webapi(accessor_property = "indexNames", getter = idb_object_store_attribute_getter, data = crate::util::callback_data_index_value(scope, 2))]
    index_names: (),
    #[webapi(accessor_property, getter = idb_object_store_attribute_getter, data = crate::util::callback_data_index_value(scope, 3))]
    transaction: (),
    #[webapi(accessor_property = "autoIncrement", getter = idb_object_store_attribute_getter, data = crate::util::callback_data_index_value(scope, 4))]
    auto_increment: (),
    #[webapi(method, length = 1, callback = idb_object_store_add_callback)]
    add: (),
    #[webapi(method, length = 0, callback = idb_object_store_clear_callback)]
    clear: (),
    #[webapi(method, length = 0, callback = idb_object_store_count_callback)]
    count: (),
    #[webapi(method, length = 2, callback = idb_object_store_create_index_callback)]
    create_index: (),
    #[webapi(method = "delete", length = 1, callback = idb_object_store_delete_callback)]
    _delete: (),
    #[webapi(method, length = 1, callback = idb_object_store_delete_index_callback)]
    delete_index: (),
    #[webapi(method, length = 1, callback = idb_object_store_get_callback)]
    get: (),
    #[webapi(method, length = 0, callback = idb_object_store_get_all_callback)]
    get_all: (),
    #[webapi(method, length = 0, callback = idb_object_store_get_all_keys_callback)]
    get_all_keys: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "IDBObjectStore"))]
    get_all_records: (),
    #[webapi(method, length = 1, callback = idb_object_store_get_key_callback)]
    get_key: (),
    #[webapi(method, length = 1, callback = idb_object_store_index_callback)]
    index: (),
    #[webapi(method, length = 0, callback = idb_object_store_open_cursor_callback)]
    open_cursor: (),
    #[webapi(method, length = 0, callback = idb_object_store_open_key_cursor_callback)]
    open_key_cursor: (),
    #[webapi(method, length = 1, callback = idb_object_store_put_callback)]
    put: (),
}

const IDB_OBJECT_STORE_ATTRIBUTE_SLOTS: &[&str] = &[
    INDEXED_DB_OBJECT_STORE_NAME_SLOT, INDEXED_DB_OBJECT_STORE_KEY_PATH_SLOT,
    INDEXED_DB_OBJECT_STORE_INDEX_NAMES_SLOT, INDEXED_DB_OBJECT_STORE_TRANSACTION_SLOT,
    INDEXED_DB_OBJECT_STORE_AUTO_INCREMENT_SLOT,
];

fn idb_object_store_attribute_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBObjectStore::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_OBJECT_STORE_ATTRIBUTE_SLOTS, "IDBObjectStore attribute") else { rv.set_undefined(); return; };
    rv.set(crate::context_bootstrap::indexed_db::object_hidden_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()));
}

pub(super) fn install_object_store_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
) {
    IdbObjectStorePrototypeDeclaration::initialize_prototype_template(scope, prototype);
}
