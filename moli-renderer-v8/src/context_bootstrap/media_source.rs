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
    #[webapi(accessor_property = "sourceBuffers", getter = media_source_object_getter, data = crate::util::v8str(scope, "sourceBuffers"))]
    source_buffers: (),
    #[webapi(accessor_property = "activeSourceBuffers", getter = media_source_object_getter, data = crate::util::v8str(scope, "activeSourceBuffers"))]
    active_source_buffers: (),
    #[webapi(accessor_property, getter = media_source_duration_getter, setter = media_source_duration_setter)]
    duration: (),
    #[webapi(accessor_property = "onsourceopen", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaSource"))]
    onsourceopen: (),
    #[webapi(accessor_property = "onsourceended", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaSource"))]
    onsourceended: (),
    #[webapi(accessor_property = "onsourceclose", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaSource"))]
    onsourceclose: (),
    #[webapi(accessor_property = "readyState", getter = media_source_ready_state_getter)]
    ready_state: (),
    #[webapi(method = "addSourceBuffer", length = 1, callback = media_source_method, data = crate::util::v8str(scope, "addSourceBuffer"))]
    add_source_buffer: (),
    #[webapi(method = "clearLiveSeekableRange", length = 0, callback = media_source_method, data = crate::util::v8str(scope, "clearLiveSeekableRange"))]
    clear_live_seekable_range: (),
    #[webapi(method = "endOfStream", length = 0, callback = media_source_method, data = crate::util::v8str(scope, "endOfStream"))]
    end_of_stream: (),
    #[webapi(method = "removeSourceBuffer", length = 1, callback = media_source_method, data = crate::util::v8str(scope, "removeSourceBuffer"))]
    remove_source_buffer: (),
    #[webapi(method = "setLiveSeekableRange", length = 2, callback = media_source_method, data = crate::util::v8str(scope, "setLiveSeekableRange"))]
    set_live_seekable_range: (),
    #[webapi(accessor_property, getter = media_source_object_getter, data = crate::util::v8str(scope, "handle"))]
    handle: (),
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
        let getter = v8::FunctionTemplate::builder(can_construct_in_dedicated_worker_getter).length(0).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope);
        getter.set_class_name(crate::util::v8str(scope, "get canConstructInDedicatedWorker"));
        template.set_accessor_property(crate::util::v8str(scope, "canConstructInDedicatedWorker").into(), Some(getter), None, v8::PropertyAttribute::NONE);
        MediaSourceTemplateDeclaration::initialize_template(scope, template);
        MediaSourcePrototypeDeclaration::initialize_prototype_template(
            scope,
            template.prototype_template(scope),
        );
    }
}

/// Chrome 恒为 true；Worker 里的实际支持程度与页面相同。
fn can_construct_in_dedicated_worker_getter(_scope: &mut v8::PinScope<'_, '_>, _args: v8::FunctionCallbackArguments<'_>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    rv.set_bool(true);
}

fn media_source_receiver_ok<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> bool {
    if web_api_interfaces::MediaSource::is_instance(scope, args.this()) { return true; }
    throw_type_error(scope, "Illegal invocation");
    false
}

/// `sourceBuffers`、`activeSourceBuffers` 与 Worker 里的 `handle`：每个 MediaSource 各一个，首次读取时创建；`data` 为属性名。
fn media_source_object_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !media_source_receiver_ok(scope, &args) { return; }
    let name = args.data().to_rust_string_lossy(scope);
    let slot = format!("__moliMediaSource:{name}");
    if let Some(value) = crate::util::get_private_value(scope, args.this(), &slot) { rv.set(value); return; }
    let interface = if name == "handle" { "MediaSourceHandle" } else { "SourceBufferList" };
    let Some(object) = super::constructors::data_objects::new_interface_object(scope, interface) else { return };
    if interface == "SourceBufferList" {
        super::media_queries::mark_simple_event_target_slot(scope, object, "__moliEventTargetListeners");
        let length = v8::Integer::new(scope, 0).into();
        super::bulk_surface::set_bulk_value(scope, object, "SourceBufferList::length", length);
    }
    crate::util::set_private_value(scope, args.this(), &slot, object.into());
    rv.set(object.into());
}

fn media_source_duration_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if media_source_receiver_ok(scope, &args) { rv.set_double(f64::NAN); }
}

fn media_source_duration_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !media_source_receiver_ok(scope, &args) { return; }
    let Some(duration) = args.get(0).number_value(scope) else { return };
    if duration.is_nan() { throw_type_error(scope, "The provided double value is non-finite."); return; }
    if duration < 0.0 { throw_type_error(scope, &format!("The duration provided ({duration}) is less than the minimum bound (0).")); return; }
    super::throw_dom_exception_value(scope, "Failed to set the 'duration' property on 'MediaSource': The MediaSource's readyState is not 'open'.", "InvalidStateError");
}

fn media_source_ready_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if media_source_receiver_ok(scope, &args) { rv.set(crate::util::v8str(scope, "closed").into()); }
}

/// 需要 `open` 状态的方法；`data` 为方法名。
///
/// shortcut: 没有媒体管线，`readyState` 始终是 `closed`，参数合法时按 Chrome 的规则抛 InvalidStateError; 需要真正播放时接入媒体管线。
fn media_source_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !media_source_receiver_ok(scope, &args) { return; }
    let method = args.data().to_rust_string_lossy(scope);
    let required = match method.as_str() { "addSourceBuffer" | "removeSourceBuffer" => 1, "setLiveSeekableRange" => 2, _ => 0 };
    if args.length() < required { moli_webapi_declare::__private::throw_missing_arguments(scope, required, args.length()); return; }
    match method.as_str() {
        "addSourceBuffer" => {
            let Some(kind) = args.get(0).to_string(scope).map(|kind| kind.to_rust_string_lossy(scope)) else { return };
            if kind.is_empty() { throw_type_error(scope, "The type provided is empty."); return; }
            if !is_media_source_type_supported(&kind) {
                super::throw_dom_exception_value(scope, &format!("Failed to execute 'addSourceBuffer' on 'MediaSource': The type provided ('{kind}') is unsupported."), "NotSupportedError");
                return;
            }
        }
        "removeSourceBuffer" => {
            let valid = v8::Local::<v8::Object>::try_from(args.get(0)).is_ok_and(|buffer| web_api_interfaces::SourceBuffer::is_instance(scope, buffer));
            if !valid { throw_type_error(scope, "parameter 1 is not of type 'SourceBuffer'."); return; }
        }
        "endOfStream" if !args.get(0).is_undefined() => {
            let Some(reason) = args.get(0).to_string(scope).map(|reason| reason.to_rust_string_lossy(scope)) else { return };
            if !matches!(reason.as_str(), "network" | "decode") { throw_type_error(scope, &format!("The provided value '{reason}' is not a valid enum value of type EndOfStreamError.")); return; }
        }
        _ => {}
    }
    super::throw_dom_exception_value(scope, &format!("Failed to execute '{method}' on 'MediaSource': The MediaSource's readyState is not 'open'."), "InvalidStateError");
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
