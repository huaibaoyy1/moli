use super::*;
use moli_webapi_declare::WebApiObject;

#[derive(WebApiObject)]
#[webapi(dictionary, data_properties)]
struct FileReaderProgressInitDeclaration {
    bubbles: bool,
    cancelable: bool,
    loaded: f64,
    total: f64,
    length_computable: bool,
}

pub(in crate::context_bootstrap) fn file_reader_add_event_listener_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    simple_object_event_target_add_listener(scope, &args, FILE_READER_LISTENERS_SLOT);
    rv.set_undefined();
}

pub(in crate::context_bootstrap) fn file_reader_remove_event_listener_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    simple_object_event_target_remove_listener(scope, &args, FILE_READER_LISTENERS_SLOT);
    rv.set_undefined();
}

/// 在 reader 的 Realm 创建原生可信 ProgressEvent；参数为作用域、reader、类型和字节进度，无返回值，内部工厂失败保持原有内部错误；派发继续走原 owner/listener 路径。
pub(in crate::context_bootstrap::file_api::file_reader) fn dispatch_file_reader_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    reader: v8::Local<'s, v8::Object>,
    event_type: &str,
    loaded: f64,
    total: f64,
) {
    let Some(context) = reader.get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, context);
    let constructor = crate::context_bootstrap::ensure_intrinsic_interface_constructor(scope, "ProgressEvent")
        .expect("FileReader ProgressEvent intrinsic constructor should initialize");
    let init = FileReaderProgressInitDeclaration::new(false, false, loaded, total, true)
        .bind(scope).expect("FileReader progress init should bind");
    let event_type_value = v8_string(scope, event_type).expect("FileReader event type should allocate");
    let event = constructor.new_instance(scope, &[event_type_value.into(), init.into()])
        .expect("FileReader ProgressEvent should initialize native backing");
    crate::context_bootstrap::mark_event_trusted(scope, event);
    let _ = dispatch_simple_event_target_event(
        scope,
        reader,
        FILE_READER_LISTENERS_SLOT,
        event_type,
        event,
    );
}
