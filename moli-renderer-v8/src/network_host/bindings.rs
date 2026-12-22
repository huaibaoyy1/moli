use super::fetch::window_fetch_callback;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Window, enumerable)]
struct WindowNetworkTemplateMethodsDeclaration {
    // 回调自行返回被拒绝的 Promise；跨源接收者由访问检查同步抛错，不能被 Promise 适配层转成拒绝。
    #[webapi(method = "fetch", length = 1, callback = window_fetch_callback, self_checked)]
    fetch: (),
}

pub(crate) fn install_window_network_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
) {
    WindowNetworkTemplateMethodsDeclaration::initialize_prototype_template(scope, prototype);
}
