use super::*;
use crate::webidl;
use moli_indexeddb::validate_index_options;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IDBObjectStore.createIndex")]
struct IdbObjectStoreCreateIndexArgs {
    #[webidl(required)]
    index_name: String,
    #[webidl(name = "keyPath", with = parse_create_index_key_path_arg)]
    key_path: KeyPath,
    #[webidl(index = 2, dictionary)]
    options: IdbIndexParameters,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "IDBIndexParameters")]
struct IdbIndexParameters {
    #[webidl(default = false)]
    unique: bool,
    #[webidl(default = false)]
    multi_entry: bool,
}

pub(in crate::context_bootstrap::indexed_db) fn idb_object_store_create_index_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<IdbObjectStoreCreateIndexArgs>(scope, &args) else {
        return;
    };
    let index_name = parsed.index_name;
    let key_path = parsed.key_path;
    let unique = parsed.options.unique;
    let multi_entry = parsed.options.multi_entry;
    let store = args.this();
    let Some((_transaction, database, handle, store_name)) =
        object_store_versionchange_common(scope, store)
    else {
        return;
    };
    let problem = if index_info_from_store_metadata(scope, store, &index_name).is_some() {
        Some(("An index with the specified name already exists.", "ConstraintError"))
    } else if !key_path.is_valid() {
        Some(("The keyPath argument contains an invalid key path.", "SyntaxError"))
    } else if validate_index_options(&key_path, multi_entry).is_err() {
        Some((
            "The keyPath argument was an array and the multiEntry option is true.",
            "InvalidAccessError",
        ))
    } else {
        None
    };
    if let Some((message, error_name)) = problem {
        crate::context_bootstrap::throw_dom_exception_value(scope, message, error_name);
        return;
    }
    match with_indexed_db_manager(scope, |manager| {
        manager.create_index(
            handle,
            &store_name,
            &index_name,
            IndexOptions {
                key_path,
                unique,
                multi_entry,
            },
        )
    }) {
        Ok(info) => {
            let _ = set_database_index_metadata(scope, database, &store_name, &info);
            if let Some(metadata) = indexed_db_database_store_metadata(scope, database, &store_name)
            {
                let _ = sync_store_surface_from_metadata(scope, store, metadata);
            }
            if let Some(index) = create_index_object(scope, store, &info) {
                remember_idb_child(scope, store, &index_name, index);
                crate::context_bootstrap::indexed_db::record_indexed_db_upgrade_object(scope, database, index, None);
                rv.set(index.into());
            } else {
                rv.set_undefined();
            }
        }
        Err(error) => throw_backend_error(scope, &error),
    }
}

fn parse_create_index_key_path_arg<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
) -> Result<KeyPath, webidl::WebIdlError> {
    if args.length() <= index {
        return Err(webidl::WebIdlError::custom_message(
            "Failed to execute 'createIndex' on 'IDBObjectStore': 2 arguments required, but only 1 present.",
        ));
    }
    parse_idb_key_path(
        scope,
        args.get(index),
        webidl::Context::argument("IDBObjectStore.createIndex", (index + 1) as usize),
    )
}
