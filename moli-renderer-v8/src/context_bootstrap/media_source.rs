use crate::web_api_interfaces;
use crate::webidl;
use crate::util::throw_type_error;
use moli_web_mime::is_media_source_type_supported;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "MediaSource.isTypeSupported")]
struct MediaSourceIsTypeSupportedArgs {
    #[webidl(required, name = "type")]
    media_type: String,
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaSource)]
struct MediaSourceTemplateDeclaration {
    #[webapi(
        static_method = "isTypeSupported",
        enumerable,
        length = 1,
        callback = media_source_is_type_supported_callback
    )]
    is_type_supported: (),
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaSource, enumerable)]
struct MediaSourcePrototypeDeclaration {
    #[webapi(accessor_property, getter = media_source_empty_getter)]
    source_buffers: (),
    #[webapi(accessor_property, getter = media_source_empty_getter)]
    active_source_buffers: (),
    #[webapi(accessor_property, getter = media_source_empty_getter, setter = media_source_empty_setter)]
    duration: (),
    #[webapi(accessor_property = "onsourceopen", getter = media_source_empty_getter, setter = media_source_empty_setter)]
    onsourceopen: (),
    #[webapi(accessor_property = "onsourceended", getter = media_source_empty_getter, setter = media_source_empty_setter)]
    onsourceended: (),
    #[webapi(accessor_property = "onsourceclose", getter = media_source_empty_getter, setter = media_source_empty_setter)]
    onsourceclose: (),
    #[webapi(accessor_property = "readyState", getter = media_source_empty_getter)]
    ready_state: (),
    #[webapi(method = "addSourceBuffer", length = 1, callback = media_source_empty_method)]
    add_source_buffer: (),
    #[webapi(method = "clearLiveSeekableRange", length = 0, callback = media_source_empty_method)]
    clear_live_seekable_range: (),
    #[webapi(method = "endOfStream", length = 0, callback = media_source_empty_method)]
    end_of_stream: (),
    #[webapi(method = "removeSourceBuffer", length = 1, callback = media_source_empty_method)]
    remove_source_buffer: (),
    #[webapi(method = "setLiveSeekableRange", length = 2, callback = media_source_empty_method)]
    set_live_seekable_range: (),
}

pub(in crate::context_bootstrap) fn media_source_constructor_callback(
    _scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set_undefined();
}

pub(in crate::context_bootstrap) fn install_media_source_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    if interface_name == "MediaSource" {
        template.set_with_attr(
            crate::util::v8str(scope, "canConstructInDedicatedWorker").into(),
            v8::Boolean::new(scope, false).into(),
            v8::PropertyAttribute::NONE,
        );
        MediaSourceTemplateDeclaration::initialize_template(scope, template);
        MediaSourcePrototypeDeclaration::initialize_prototype_template(
            scope,
            template.prototype_template(scope),
        );
    }
}

fn media_source_receiver_ok<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> bool {
    if web_api_interfaces::MediaSource::is_instance(scope, args.this()) { return true; }
    throw_type_error(scope, "Illegal invocation");
    false
}

fn media_source_empty_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if media_source_receiver_ok(scope, &args) { rv.set(v8::undefined(scope).into()); }
}

fn media_source_empty_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let _ = media_source_receiver_ok(scope, &args);
}

fn media_source_empty_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if media_source_receiver_ok(scope, &args) { rv.set(v8::undefined(scope).into()); }
}

fn media_source_is_type_supported_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<MediaSourceIsTypeSupportedArgs>(scope, &args) else {
        return;
    };
    let configured = crate::fingerprint_profile::media_type_value(scope, &parsed.media_type, "mediaSource").and_then(|value| value.as_bool());
    rv.set_bool(configured.unwrap_or_else(|| is_media_source_type_supported(&parsed.media_type)));
}
