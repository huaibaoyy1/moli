/// 记录所属Realm的预加载警告；参数为当前作用域、有效宿主指针和消息，无返回值，上下文未注册时沿原流程跳过，不依赖调试实例。
fn record_document_write_modulepreload_warning(
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    message: String,
) {
    tracing::warn!(warning = %message, "document.write modulepreload warning");
    let Some(context_token) = crate::native_bridge::current_runtime_observable_context_token(scope)
    else {
        return;
    };
    let execution_context_id = crate::execution::current_execution_context_id(scope);
    if execution_context_id == 0 {
        return;
    }
    unsafe {
        (*host_ptr).record_runtime_observable_console_source_event(
            context_token,
            execution_context_id,
            message.clone(),
            vec![serde_json::Value::String(message)],
            None,
        );
    }
}
