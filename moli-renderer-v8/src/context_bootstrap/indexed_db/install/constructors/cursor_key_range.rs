use super::*;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;
use crate::context_bootstrap::indexed_db::slots::{
    INDEXED_DB_CURSOR_DIRECTION_SLOT, INDEXED_DB_CURSOR_KEY_SLOT,
    INDEXED_DB_CURSOR_PRIMARY_KEY_SLOT, INDEXED_DB_CURSOR_REQUEST_SLOT,
    INDEXED_DB_CURSOR_SOURCE_SLOT, INDEXED_DB_KEY_RANGE_LOWER_OPEN_SLOT,
    INDEXED_DB_KEY_RANGE_LOWER_SLOT, INDEXED_DB_KEY_RANGE_UPPER_OPEN_SLOT,
    INDEXED_DB_KEY_RANGE_UPPER_SLOT,
};

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBCursor, enumerable)]
struct IdbCursorPrototypeDeclaration {
    #[webapi(accessor_property, getter = idb_cursor_attribute_getter, data = crate::util::callback_data_index_value(scope, 0))]
    source: (),
    #[webapi(accessor_property, getter = idb_cursor_attribute_getter, data = crate::util::callback_data_index_value(scope, 1))]
    direction: (),
    #[webapi(accessor_property, getter = idb_cursor_attribute_getter, data = crate::util::callback_data_index_value(scope, 2))]
    key: (),
    #[webapi(accessor_property = "primaryKey", getter = idb_cursor_attribute_getter, data = crate::util::callback_data_index_value(scope, 3))]
    primary_key: (),
    #[webapi(accessor_property, getter = idb_cursor_attribute_getter, data = crate::util::callback_data_index_value(scope, 4))]
    request: (),
    #[webapi(method, length = 1, callback = idb_cursor_advance_callback)]
    advance: (),
    #[webapi(method = "continue", length = 1, callback = idb_cursor_continue_callback)]
    _continue: (),
    #[webapi(
        method,
        length = 2,
        callback = idb_cursor_continue_primary_key_callback
    )]
    continue_primary_key: (),
    #[webapi(method = "delete", length = 0, callback = idb_cursor_delete_callback)]
    _delete: (),
    #[webapi(method, length = 1, callback = idb_cursor_update_callback)]
    update: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBKeyRange, enumerable)]
struct IdbKeyRangePrototypeDeclaration {
    #[webapi(accessor_property, getter = idb_key_range_attribute_getter, data = crate::util::callback_data_index_value(scope, 0))]
    lower: (),
    #[webapi(accessor_property, getter = idb_key_range_attribute_getter, data = crate::util::callback_data_index_value(scope, 1))]
    upper: (),
    #[webapi(accessor_property = "lowerOpen", getter = idb_key_range_attribute_getter, data = crate::util::callback_data_index_value(scope, 2))]
    lower_open: (),
    #[webapi(accessor_property = "upperOpen", getter = idb_key_range_attribute_getter, data = crate::util::callback_data_index_value(scope, 3))]
    upper_open: (),
    #[webapi(method, length = 1, callback = idb_key_range_includes_callback)]
    includes: (),
}

const IDB_CURSOR_ATTRIBUTE_SLOTS: &[&str] = &[
    INDEXED_DB_CURSOR_SOURCE_SLOT, INDEXED_DB_CURSOR_DIRECTION_SLOT,
    INDEXED_DB_CURSOR_KEY_SLOT, INDEXED_DB_CURSOR_PRIMARY_KEY_SLOT,
    INDEXED_DB_CURSOR_REQUEST_SLOT,
];
const IDB_KEY_RANGE_ATTRIBUTE_SLOTS: &[&str] = &[
    INDEXED_DB_KEY_RANGE_LOWER_SLOT, INDEXED_DB_KEY_RANGE_UPPER_SLOT,
    INDEXED_DB_KEY_RANGE_LOWER_OPEN_SLOT, INDEXED_DB_KEY_RANGE_UPPER_OPEN_SLOT,
];

fn idb_cursor_attribute_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBCursor::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_CURSOR_ATTRIBUTE_SLOTS, "IDBCursor attribute") else { rv.set_undefined(); return; };
    rv.set(crate::context_bootstrap::indexed_db::object_hidden_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()));
}

fn idb_key_range_attribute_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::IDBKeyRange::is_instance(scope, args.this()) { crate::webidl::throw_type_error(scope, "Illegal invocation"); return; }
    let Some(slot) = crate::util::callback_data_item(scope, &args, IDB_KEY_RANGE_ATTRIBUTE_SLOTS, "IDBKeyRange attribute") else { rv.set_undefined(); return; };
    rv.set(crate::context_bootstrap::indexed_db::object_hidden_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()));
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBKeyRange)]
struct IdbKeyRangeConstructorDeclaration {
    #[webapi(enumerable, static_method, length = 4, callback = idb_key_range_bound_callback)]
    bound: (),
    #[webapi(enumerable, 
        static_method,
        length = 2,
        callback = idb_key_range_lower_bound_callback
    )]
    lower_bound: (),
    #[webapi(enumerable, static_method, length = 1, callback = idb_key_range_only_callback)]
    only: (),
    #[webapi(enumerable, 
        static_method,
        length = 2,
        callback = idb_key_range_upper_bound_callback
    )]
    upper_bound: (),
}

pub(super) fn install_cursor_and_key_range_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    match interface_name {
        "IDBCursor" => {
            IdbCursorPrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "IDBKeyRange" => {
            IdbKeyRangeConstructorDeclaration::initialize_template(scope, template);
            IdbKeyRangePrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        _ => {}
    }
}
