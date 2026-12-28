use super::super::*;
use moli_webapi_declare::WebApiObject;

#[derive(WebApiObject)]
#[webapi(dictionary, data_properties, enumerable)]
struct ProgressEventInitDeclaration {
    length_computable: bool,
    loaded: f64,
    total: f64,
}

/// 创建浏览器派发的 `ProgressEvent`（`isTrusted` 为真）；构造器不可用时返回 `None`。
pub(super) fn new_progress_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    length_computable: bool,
    loaded: f64,
    total: f64,
) -> Option<v8::Local<'s, v8::Object>> {
    let ctor = crate::context_bootstrap::native_interface_constructor(scope, "ProgressEvent")?;
    let init = ProgressEventInitDeclaration::new(length_computable, loaded, total).bind(scope).ok()?;
    let event_type = v8_string(scope, event_type)?;
    let event = ctor.new_instance(scope, &[event_type.into(), init.into()])?;
    crate::context_bootstrap::mark_event_trusted(scope, event);
    Some(event)
}
