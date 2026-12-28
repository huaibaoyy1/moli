use super::*;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;
use crate::context_bootstrap::indexed_db::slots::{
    INDEXED_DB_INDEX_KEY_PATH_SLOT, INDEXED_DB_INDEX_MULTI_ENTRY_SLOT,
    INDEXED_DB_INDEX_NAME_SLOT, INDEXED_DB_INDEX_OBJECT_STORE_SLOT,
    INDEXED_DB_INDEX_UNIQUE_SLOT,
};

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBIndex, enumerable)]
struct IdbIndexPrototypeDeclaration {
    #[webapi(accessor_property, getter = idb_index_attribute_getter, setter = idb_index_name_setter, data = crate::util::callback_data_index_value(scope, 0))]
    name: (),
    #[webapi(accessor_property, getter = idb_index_attribute_getter, data = crate::util::callback_data_index_value(scope, 1))]
    object_store: (),
    #[webapi(accessor_property = "keyPath", getter = idb_index_attribute_getter, data = crate::util::callback_data_index_value(scope, 2))]
    key_path: (),
    #[webapi(accessor_property = "multiEntry", getter = idb_index_attribute_getter, data = crate::util::callback_data_index_value(scope, 3))]
    multi_entry: (),
    #[webapi(accessor_property, getter = idb_index_attribute_getter, data = crate::util::callback_data_index_value(scope, 4))]
    unique: (),
    #[webapi(method, length = 0, callback = idb_index_count_callback)]
    count: (),
    #[webapi(method, length = 1, callback = idb_index_get_callback)]
    get: (),
    #[webapi(method, length = 0, callback = idb_index_get_all_callback)]
    get_all: (),
    #[webapi(method, length = 0, callback = idb_index_get_all_keys_callback)]
    get_all_keys: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "IDBIndex"))]
    get_all_records: (),
    #[webapi(method, length = 1, callback = idb_index_get_key_callback)]
    get_key: (),
    #[webapi(method, length = 0, callback = idb_index_open_cursor_callback)]
    open_cursor: (),
    #[webapi(method, length = 0, callback = idb_index_open_key_cursor_callback)]
    open_key_cursor: (),
}

const IDB_INDEX_ATTRIBUTE_SLOTS: &[&str] = &[
    INDEXED_DB_INDEX_NAME_SLOT, INDEXED_DB_INDEX_OBJECT_STORE_SLOT,
    INDEXED_DB_INDEX_KEY_PATH_SLOT, INDEXED_DB_INDEX_MULTI_ENTRY_SLOT,
    INDEXED_DB_INDEX_UNIQUE_SLOT,
];

fn idb_index_attribute_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBIndex::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_INDEX_ATTRIBUTE_SLOTS, "IDBIndex attribute") else { rv.set_undefined(); return; };
    rv.set(crate::context_bootstrap::indexed_db::object_hidden_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()));
}

pub(super) fn install_index_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
) {
    IdbIndexPrototypeDeclaration::initialize_prototype_template(scope, prototype);
}
