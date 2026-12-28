use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

fn gpu_limits_zero_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::GPUSupportedLimits::is_instance(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set_uint32(0);
}

/// 美式键盘的物理键到字符映射，顺序与 Chrome 154 一致。
const KEYBOARD_LAYOUT: &[(&str, &str)] = &[("KeyK", "k"), ("KeyG", "g"), ("Digit2", "2"), ("Digit0", "0"), ("KeyV", "v"), ("KeyA", "a"), ("Backquote", "`"), ("KeyL", "l"), ("IntlBackslash", "<"), ("Quote", "'"), ("KeyW", "w"), ("Digit8", "8"), ("KeyM", "m"), ("KeyH", "h"), ("Period", "."), ("Digit7", "7"), ("Digit1", "1"), ("KeyP", "p"), ("KeyD", "d"), ("KeyF", "f"), ("KeyO", "o"), ("KeyQ", "q"), ("KeyC", "c"), ("KeyN", "n"), ("BracketLeft", "["), ("KeyZ", "z"), ("KeyY", "y"), ("Digit3", "3"), ("Digit6", "6"), ("Digit5", "5"), ("KeyX", "x"), ("Slash", "/"), ("Backslash", "\\"), ("Comma", ","), ("Minus", "-"), ("Digit4", "4"), ("KeyB", "b"), ("KeyT", "t"), ("Digit9", "9"), ("KeyS", "s"), ("KeyI", "i"), ("KeyU", "u"), ("Equal", "="), ("KeyJ", "j"), ("Semicolon", ";"), ("KeyR", "r"), ("BracketRight", "]"), ("KeyE", "e")];
const KEYBOARD_LAYOUT_SLOT: &str = "__moliKeyboardLayoutEntries";

#[derive(moli_webapi_declare::WebApiObject)]
#[webapi(interface = web_api_interfaces::KeyboardLayoutMap)]
struct KeyboardLayoutMapObjectDeclaration<'scope> {
    #[webapi(slot = KEYBOARD_LAYOUT_SLOT)]
    entries: v8::Local<'scope, v8::Value>,
}

/// 返回布局映射；配置 `keyboard.layout` 为 `{物理键: 字符}` 对象时整体替换默认美式布局。非法 receiver 返回拒绝的 Promise。
fn keyboard_layout_map_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    rv.set(resolver.get_promise(scope).into());
    if !web_api_interfaces::Keyboard::is_instance(scope, args.this()) {
        let message = crate::util::v8str(scope, "Failed to execute 'getLayoutMap' on 'Keyboard': Illegal invocation");
        let error = moli_v8_util::type_error(scope, message);
        let _ = resolver.reject(scope, error);
        return;
    }
    let configured = crate::fingerprint_profile::for_object(scope, args.this()).and_then(|profile| {
        Some(profile.section("keyboard")?.get("layout")?.as_object()?.iter().filter_map(|(code, key)| Some((code.clone(), key.as_str()?.to_owned()))).collect::<Vec<_>>())
    });
    let layout = configured.unwrap_or_else(|| KEYBOARD_LAYOUT.iter().map(|(code, key)| ((*code).to_owned(), (*key).to_owned())).collect());
    let entries = v8::Map::new(scope);
    for (code, key) in &layout {
        if let (Some(code), Some(key)) = (crate::util::v8_string(scope, code), crate::util::v8_string(scope, key)) { entries.set(scope, code.into(), key.into()); }
    }
    let Ok(map) = KeyboardLayoutMapObjectDeclaration::new(entries.into()).bind(scope) else { return; };
    let _ = resolver.resolve(scope, map.into());
}

/// 校验 receiver 并取出内部映射；非法时抛 TypeError 并返回 None。
fn keyboard_layout_entries<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Map>> {
    let entries = crate::util::get_private_value(scope, receiver, KEYBOARD_LAYOUT_SLOT).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok());
    if entries.is_none() { crate::util::throw_type_error(scope, "Illegal invocation"); }
    entries
}

fn keyboard_layout_map_size<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(entries) = keyboard_layout_entries(scope, args.this()) { rv.set_uint32(entries.size() as u32); }
}

/// 读取一个物理键对应的字符，未知键返回 undefined。
fn keyboard_layout_map_get<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(entries) = keyboard_layout_entries(scope, args.this()) else { return; };
    let Some(key) = keyboard_layout_key(scope, &args, "get") else { return; };
    if let Some(value) = entries.get(scope, key.into()) { rv.set(value); }
}

/// 判断物理键是否在布局中。
fn keyboard_layout_map_has<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(entries) = keyboard_layout_entries(scope, args.this()) else { return; };
    let Some(key) = keyboard_layout_key(scope, &args, "has") else { return; };
    rv.set_bool(entries.has(scope, key.into()).unwrap_or(false));
}

/// 转换必需的键名参数；缺参抛 TypeError，字符串转换异常原样保留。
fn keyboard_layout_key<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::String>> {
    if args.length() == 0 { crate::util::throw_type_error(scope, &format!("Failed to execute '{method}' on 'KeyboardLayoutMap': 1 argument required, but only 0 present.")); return None; }
    args.get(0).to_string(scope)
}

/// 依次以（字符、物理键、映射对象）调用回调；回调抛错时立即停止。
fn keyboard_layout_map_for_each<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(entries) = keyboard_layout_entries(scope, args.this()) else { return; };
    let Ok(callback) = v8::Local::<v8::Function>::try_from(args.get(0)) else {
        crate::util::throw_type_error(scope, "Failed to execute 'forEach' on 'KeyboardLayoutMap': parameter 1 is not of type 'Function'.");
        return;
    };
    let pairs = entries.as_array(scope);
    for index in (0..pairs.length()).step_by(2) {
        let (Some(key), Some(value)) = (pairs.get_index(scope, index), pairs.get_index(scope, index + 1)) else { return; };
        if callback.call(scope, args.get(1), &[value, key, args.this().into()]).is_none() { return; }
    }
}

/// 返回原生迭代器；回调 data 为 `KeyboardLayoutMap::entries|keys|values`，与内部映射的同名方法一致。
fn keyboard_layout_map_iterator<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(entries) = keyboard_layout_entries(scope, args.this()) else { return; };
    let data = args.data().to_rust_string_lossy(scope);
    let kind = data.rsplit("::").next().unwrap_or("entries");
    let pairs = entries.as_array(scope);
    let mut items = Vec::with_capacity(entries.size());
    for index in (0..pairs.length()).step_by(2) {
        let (Some(key), Some(value)) = (pairs.get_index(scope, index), pairs.get_index(scope, index + 1)) else { return; };
        items.push(match kind { "keys" => key, "values" => value, _ => v8::Array::new_with_elements(scope, &[key, value]).into() });
    }
    let items = v8::Array::new_with_elements(scope, &items);
    if let Some(iterator) = crate::webidl_iterator::new_snapshot_webidl_iterator(scope, items, crate::webidl_iterator::SnapshotWebIdlIteratorKind::KeyboardLayoutMap) { rv.set(iterator.into()); }
}

fn gpu_supported_features_size<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::GPUSupportedFeatures::is_instance(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set_uint32(0);
}

fn gpu_queue_write_buffer<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::GPUQueue::is_instance(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(v8::undefined(scope).into());
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUError)]
struct GPUErrorSurfaceDeclaration {
    #[webapi(accessor_property, name = "message", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUError"), enumerable)]
    message: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUExternalTexture)]
struct GPUExternalTextureSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUExternalTexture"), enumerable)]
    label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUPipelineError)]
struct GPUPipelineErrorSurfaceDeclaration {
    #[webapi(accessor_property, name = "reason", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUPipelineError"), enumerable)]
    reason: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUPipelineLayout)]
struct GPUPipelineLayoutSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUPipelineLayout::label"), enumerable)]
    label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUQuerySet)]
struct GPUQuerySetSurfaceDeclaration {
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUQuerySet"), enumerable)]
    type_: (),
    #[webapi(accessor_property, name = "count", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUQuerySet"), enumerable)]
    count: (),
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUQuerySet"), enumerable)]
    label: (),
    #[webapi(method, name = "destroy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUQuerySet"), enumerable)]
    destroy: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUQueue)]
struct GPUQueueSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUQueue"), enumerable)]
    label: (),
    #[webapi(method, name = "copyExternalImageToTexture", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUQueue"), enumerable)]
    copy_external_image_to_texture: (),
    #[webapi(method, name = "onSubmittedWorkDone", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUQueue"), enumerable, returns_promise)]
    on_submitted_work_done: (),
    #[webapi(method, name = "submit", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUQueue"), enumerable)]
    submit: (),
    #[webapi(method, name = "writeBuffer", length = 3, callback = gpu_queue_write_buffer, data = crate::util::v8str(scope, "GPUQueue"), enumerable)]
    write_buffer: (),
    #[webapi(method, name = "writeTexture", length = 4, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUQueue"), enumerable)]
    write_texture: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPURenderBundle)]
struct GPURenderBundleSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPURenderBundle"), enumerable)]
    label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPURenderBundleEncoder)]
struct GPURenderBundleEncoderSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    label: (),
    #[webapi(method, name = "finish", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    finish: (),
    #[webapi(method, name = "insertDebugMarker", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    insert_debug_marker: (),
    #[webapi(method, name = "pushDebugGroup", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    push_debug_group: (),
    #[webapi(method, name = "setImmediates", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    set_immediates: (),
    #[webapi(method, name = "setIndexBuffer", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    set_index_buffer: (),
    #[webapi(method, name = "draw", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    draw: (),
    #[webapi(method, name = "drawIndexed", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    draw_indexed: (),
    #[webapi(method, name = "drawIndexedIndirect", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    draw_indexed_indirect: (),
    #[webapi(method, name = "drawIndirect", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    draw_indirect: (),
    #[webapi(method, name = "popDebugGroup", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    pop_debug_group: (),
    #[webapi(method, name = "setBindGroup", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    set_bind_group: (),
    #[webapi(method, name = "setPipeline", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    set_pipeline: (),
    #[webapi(method, name = "setVertexBuffer", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderBundleEncoder"), enumerable)]
    set_vertex_buffer: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPURenderPassEncoder)]
struct GPURenderPassEncoderSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    label: (),
    #[webapi(method, name = "executeBundles", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    execute_bundles: (),
    #[webapi(method, name = "insertDebugMarker", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    insert_debug_marker: (),
    #[webapi(method, name = "pushDebugGroup", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    push_debug_group: (),
    #[webapi(method, name = "setBlendConstant", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    set_blend_constant: (),
    #[webapi(method, name = "setImmediates", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    set_immediates: (),
    #[webapi(method, name = "setIndexBuffer", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    set_index_buffer: (),
    #[webapi(method, name = "beginOcclusionQuery", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    begin_occlusion_query: (),
    #[webapi(method, name = "draw", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    draw: (),
    #[webapi(method, name = "drawIndexed", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    draw_indexed: (),
    #[webapi(method, name = "drawIndexedIndirect", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    draw_indexed_indirect: (),
    #[webapi(method, name = "drawIndirect", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    draw_indirect: (),
    #[webapi(method, name = "end", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    end: (),
    #[webapi(method, name = "endOcclusionQuery", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    end_occlusion_query: (),
    #[webapi(method, name = "popDebugGroup", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    pop_debug_group: (),
    #[webapi(method, name = "setBindGroup", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    set_bind_group: (),
    #[webapi(method, name = "setPipeline", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    set_pipeline: (),
    #[webapi(method, name = "setScissorRect", length = 4, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    set_scissor_rect: (),
    #[webapi(method, name = "setStencilReference", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    set_stencil_reference: (),
    #[webapi(method, name = "setVertexBuffer", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    set_vertex_buffer: (),
    #[webapi(method, name = "setViewport", length = 6, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    set_viewport: (),
    #[webapi(method, name = "writeTimestamp", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPassEncoder"), enumerable)]
    write_timestamp: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPURenderPipeline)]
struct GPURenderPipelineSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPURenderPipeline"), enumerable)]
    label: (),
    #[webapi(method, name = "getBindGroupLayout", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPURenderPipeline"), enumerable)]
    get_bind_group_layout: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUSampler)]
struct GPUSamplerSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUSampler"), enumerable)]
    label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUShaderModule)]
struct GPUShaderModuleSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUShaderModule::label"), enumerable)]
    label: (),
    #[webapi(method, name = "getCompilationInfo", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUShaderModule"), enumerable, returns_promise)]
    get_compilation_info: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUSupportedFeatures)]
struct GPUSupportedFeaturesSurfaceDeclaration {
    #[webapi(accessor_property, name = "size", getter = gpu_supported_features_size, data = crate::util::v8str(scope, "GPUSupportedFeatures"), enumerable)]
    size: (),
    #[webapi(method, name = "entries", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUSupportedFeatures"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUSupportedFeatures"), enumerable)]
    for_each: (),
    #[webapi(method, name = "has", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUSupportedFeatures"), enumerable)]
    has: (),
    #[webapi(method, name = "keys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUSupportedFeatures"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUSupportedFeatures"), enumerable)]
    values: (),
    #[webapi(alias = "values", symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUSupportedLimits)]
struct GPUSupportedLimitsSurfaceDeclaration {
    #[webapi(accessor_property, name = "maxTextureDimension1D", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_texture_dimension1_d: (),
    #[webapi(accessor_property, name = "maxTextureDimension2D", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_texture_dimension2_d: (),
    #[webapi(accessor_property, name = "maxTextureDimension3D", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_texture_dimension3_d: (),
    #[webapi(accessor_property, name = "maxTextureArrayLayers", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_texture_array_layers: (),
    #[webapi(accessor_property, name = "maxBindGroups", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_bind_groups: (),
    #[webapi(accessor_property, name = "maxBindGroupsPlusVertexBuffers", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_bind_groups_plus_vertex_buffers: (),
    #[webapi(accessor_property, name = "maxBindingsPerBindGroup", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_bindings_per_bind_group: (),
    #[webapi(accessor_property, name = "maxDynamicUniformBuffersPerPipelineLayout", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_dynamic_uniform_buffers_per_pipeline_layout: (),
    #[webapi(accessor_property, name = "maxDynamicStorageBuffersPerPipelineLayout", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_dynamic_storage_buffers_per_pipeline_layout: (),
    #[webapi(accessor_property, name = "maxSampledTexturesPerShaderStage", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_sampled_textures_per_shader_stage: (),
    #[webapi(accessor_property, name = "maxSamplersPerShaderStage", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_samplers_per_shader_stage: (),
    #[webapi(accessor_property, name = "maxStorageBuffersPerShaderStage", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_storage_buffers_per_shader_stage: (),
    #[webapi(accessor_property, name = "maxStorageTexturesPerShaderStage", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_storage_textures_per_shader_stage: (),
    #[webapi(accessor_property, name = "maxUniformBuffersPerShaderStage", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_uniform_buffers_per_shader_stage: (),
    #[webapi(accessor_property, name = "maxUniformBufferBindingSize", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_uniform_buffer_binding_size: (),
    #[webapi(accessor_property, name = "maxStorageBufferBindingSize", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_storage_buffer_binding_size: (),
    #[webapi(accessor_property, name = "minUniformBufferOffsetAlignment", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    min_uniform_buffer_offset_alignment: (),
    #[webapi(accessor_property, name = "minStorageBufferOffsetAlignment", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    min_storage_buffer_offset_alignment: (),
    #[webapi(accessor_property, name = "maxVertexBuffers", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_vertex_buffers: (),
    #[webapi(accessor_property, name = "maxBufferSize", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_buffer_size: (),
    #[webapi(accessor_property, name = "maxVertexAttributes", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_vertex_attributes: (),
    #[webapi(accessor_property, name = "maxVertexBufferArrayStride", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_vertex_buffer_array_stride: (),
    #[webapi(accessor_property, name = "maxInterStageShaderVariables", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_inter_stage_shader_variables: (),
    #[webapi(accessor_property, name = "maxColorAttachments", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_color_attachments: (),
    #[webapi(accessor_property, name = "maxColorAttachmentBytesPerSample", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_color_attachment_bytes_per_sample: (),
    #[webapi(accessor_property, name = "maxComputeWorkgroupStorageSize", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_compute_workgroup_storage_size: (),
    #[webapi(accessor_property, name = "maxComputeInvocationsPerWorkgroup", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_compute_invocations_per_workgroup: (),
    #[webapi(accessor_property, name = "maxComputeWorkgroupSizeX", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_compute_workgroup_size_x: (),
    #[webapi(accessor_property, name = "maxComputeWorkgroupSizeY", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_compute_workgroup_size_y: (),
    #[webapi(accessor_property, name = "maxComputeWorkgroupSizeZ", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_compute_workgroup_size_z: (),
    #[webapi(accessor_property, name = "maxComputeWorkgroupsPerDimension", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_compute_workgroups_per_dimension: (),
    #[webapi(accessor_property, name = "maxImmediateSize", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_immediate_size: (),
    #[webapi(accessor_property, name = "maxStorageBuffersInFragmentStage", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_storage_buffers_in_fragment_stage: (),
    #[webapi(accessor_property, name = "maxStorageTexturesInFragmentStage", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_storage_textures_in_fragment_stage: (),
    #[webapi(accessor_property, name = "maxStorageBuffersInVertexStage", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_storage_buffers_in_vertex_stage: (),
    #[webapi(accessor_property, name = "maxStorageTexturesInVertexStage", getter = gpu_limits_zero_getter, data = crate::util::v8str(scope, "GPUSupportedLimits"), enumerable)]
    max_storage_textures_in_vertex_stage: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUTexture)]
struct GPUTextureSurfaceDeclaration {
    #[webapi(accessor_property, name = "width", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    width: (),
    #[webapi(accessor_property, name = "height", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    height: (),
    #[webapi(accessor_property, name = "depthOrArrayLayers", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    depth_or_array_layers: (),
    #[webapi(accessor_property, name = "mipLevelCount", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    mip_level_count: (),
    #[webapi(accessor_property, name = "sampleCount", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    sample_count: (),
    #[webapi(accessor_property, name = "dimension", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    dimension: (),
    #[webapi(accessor_property, name = "format", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    format: (),
    #[webapi(accessor_property, name = "usage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    usage: (),
    #[webapi(accessor_property, name = "textureBindingViewDimension", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    texture_binding_view_dimension: (),
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    label: (),
    #[webapi(method, name = "createView", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    create_view: (),
    #[webapi(method, name = "destroy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUTexture"), enumerable)]
    destroy: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUTextureView)]
struct GPUTextureViewSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUTextureView"), enumerable)]
    label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUUncapturedErrorEvent)]
struct GPUUncapturedErrorEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "error", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUUncapturedErrorEvent"), enumerable)]
    error: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GainNode)]
struct GainNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "gain", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GainNode"), enumerable)]
    gain: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Gamepad)]
struct GamepadSurfaceDeclaration {
    #[webapi(accessor_property, name = "id", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gamepad"), enumerable)]
    id: (),
    #[webapi(accessor_property, name = "index", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gamepad"), enumerable)]
    index: (),
    #[webapi(accessor_property, name = "connected", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gamepad"), enumerable)]
    connected: (),
    #[webapi(accessor_property, name = "timestamp", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gamepad"), enumerable)]
    timestamp: (),
    #[webapi(accessor_property, name = "mapping", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gamepad"), enumerable)]
    mapping: (),
    #[webapi(accessor_property, name = "axes", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gamepad"), enumerable)]
    axes: (),
    #[webapi(accessor_property, name = "buttons", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gamepad"), enumerable)]
    buttons: (),
    #[webapi(accessor_property, name = "vibrationActuator", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gamepad"), enumerable)]
    vibration_actuator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GamepadButton)]
struct GamepadButtonSurfaceDeclaration {
    #[webapi(accessor_property, name = "pressed", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GamepadButton"), enumerable)]
    pressed: (),
    #[webapi(accessor_property, name = "touched", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GamepadButton"), enumerable)]
    touched: (),
    #[webapi(accessor_property, name = "value", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GamepadButton"), enumerable)]
    value: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GamepadEvent)]
struct GamepadEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "gamepad", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GamepadEvent"), enumerable)]
    gamepad: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GamepadHapticActuator)]
struct GamepadHapticActuatorSurfaceDeclaration {
    #[webapi(accessor_property, name = "effects", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GamepadHapticActuator"), enumerable)]
    effects: (),
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GamepadHapticActuator"), enumerable)]
    type_: (),
    #[webapi(method, name = "playEffect", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GamepadHapticActuator"), enumerable, returns_promise)]
    play_effect: (),
    #[webapi(method, name = "reset", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GamepadHapticActuator"), enumerable, returns_promise)]
    reset: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Gyroscope)]
struct GyroscopeSurfaceDeclaration {
    #[webapi(accessor_property, name = "x", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gyroscope"), enumerable)]
    x: (),
    #[webapi(accessor_property, name = "y", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gyroscope"), enumerable)]
    y: (),
    #[webapi(accessor_property, name = "z", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Gyroscope"), enumerable)]
    z: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HID)]
struct HIDSurfaceDeclaration {
    #[webapi(accessor_property, name = "onconnect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HID::onconnect"), enumerable)]
    onconnect: (),
    #[webapi(accessor_property, name = "ondisconnect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HID::ondisconnect"), enumerable)]
    ondisconnect: (),
    #[webapi(method, name = "getDevices", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "HID::getDevices"), enumerable, returns_promise)]
    get_devices: (),
    #[webapi(method, name = "requestDevice", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "HID::requestDevice"), enumerable, returns_promise)]
    request_device: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HIDConnectionEvent)]
struct HIDConnectionEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "device", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HIDConnectionEvent"), enumerable)]
    device: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HIDDevice)]
struct HIDDeviceSurfaceDeclaration {
    #[webapi(accessor_property, name = "oninputreport", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable)]
    oninputreport: (),
    #[webapi(accessor_property, name = "opened", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable)]
    opened: (),
    #[webapi(accessor_property, name = "vendorId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable)]
    vendor_id: (),
    #[webapi(accessor_property, name = "productId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable)]
    product_id: (),
    #[webapi(accessor_property, name = "productName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable)]
    product_name: (),
    #[webapi(accessor_property, name = "collections", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable)]
    collections: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable, returns_promise)]
    close: (),
    #[webapi(method, name = "forget", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable, returns_promise)]
    forget: (),
    #[webapi(method, name = "open", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable, returns_promise)]
    open: (),
    #[webapi(method, name = "receiveFeatureReport", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable, returns_promise)]
    receive_feature_report: (),
    #[webapi(method, name = "sendFeatureReport", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable, returns_promise)]
    send_feature_report: (),
    #[webapi(method, name = "sendReport", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "HIDDevice"), enumerable, returns_promise)]
    send_report: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HIDInputReportEvent)]
struct HIDInputReportEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "device", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HIDInputReportEvent"), enumerable)]
    device: (),
    #[webapi(accessor_property, name = "reportId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HIDInputReportEvent"), enumerable)]
    report_id: (),
    #[webapi(accessor_property, name = "data", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HIDInputReportEvent"), enumerable)]
    data: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBRecord)]
struct IDBRecordSurfaceDeclaration {
    #[webapi(accessor_property, name = "key", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IDBRecord"), enumerable)]
    key: (),
    #[webapi(accessor_property, name = "primaryKey", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IDBRecord"), enumerable)]
    primary_key: (),
    #[webapi(accessor_property, name = "value", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IDBRecord"), enumerable)]
    value: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IIRFilterNode)]
struct IIRFilterNodeSurfaceDeclaration {
    #[webapi(method, name = "getFrequencyResponse", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "IIRFilterNode"), enumerable)]
    get_frequency_response: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IdentityCredential)]
struct IdentityCredentialSurfaceDeclaration {
    #[webapi(accessor_property, name = "token", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IdentityCredential"), enumerable)]
    token: (),
    #[webapi(accessor_property, name = "isAutoSelected", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IdentityCredential"), enumerable)]
    is_auto_selected: (),
    #[webapi(accessor_property, name = "configURL", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IdentityCredential"), enumerable)]
    config_url: (),
    #[webapi(static_method, name = "disconnect", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "IdentityCredential::disconnect"), enumerable, returns_promise)]
    disconnect: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IdentityCredentialError)]
struct IdentityCredentialErrorSurfaceDeclaration {
    #[webapi(accessor_property, name = "code", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IdentityCredentialError"), enumerable)]
    code: (),
    #[webapi(accessor_property, name = "error", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IdentityCredentialError"), enumerable)]
    error: (),
    #[webapi(accessor_property, name = "url", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IdentityCredentialError"), enumerable)]
    url: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IdentityProvider)]
struct IdentityProviderSurfaceDeclaration {
    #[webapi(static_method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "IdentityProvider::close"), enumerable)]
    close: (),
    #[webapi(static_method, name = "getUserInfo", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "IdentityProvider::getUserInfo"), enumerable, returns_promise)]
    get_user_info: (),
    #[webapi(static_method, name = "resolve", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "IdentityProvider::resolve"), enumerable, returns_promise)]
    resolve: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ImageBitmapRenderingContext)]
struct ImageBitmapRenderingContextSurfaceDeclaration {
    #[webapi(accessor_property, name = "canvas", getter = crate::context_bootstrap::canvas::bitmap_renderer_canvas_getter_callback, enumerable)]
    canvas: (),
    #[webapi(method, name = "transferFromImageBitmap", length = 1, callback = crate::context_bootstrap::canvas::bitmap_renderer_transfer_callback, enumerable)]
    transfer_from_image_bitmap: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ImageCapture)]
struct ImageCaptureSurfaceDeclaration {
    #[webapi(accessor_property, name = "track", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageCapture"), enumerable)]
    track: (),
    #[webapi(method, name = "getPhotoCapabilities", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ImageCapture"), enumerable, returns_promise)]
    get_photo_capabilities: (),
    #[webapi(method, name = "getPhotoSettings", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ImageCapture"), enumerable, returns_promise)]
    get_photo_settings: (),
    #[webapi(method, name = "grabFrame", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ImageCapture"), enumerable, returns_promise)]
    grab_frame: (),
    #[webapi(method, name = "takePhoto", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ImageCapture"), enumerable, returns_promise)]
    take_photo: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ImageDecoder)]
struct ImageDecoderSurfaceDeclaration {
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageDecoder::type"), enumerable)]
    type_: (),
    #[webapi(accessor_property, name = "complete", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageDecoder::complete"), enumerable)]
    complete: (),
    #[webapi(accessor_property, name = "completed", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageDecoder::completed"), enumerable, returns_promise)]
    completed: (),
    #[webapi(accessor_property, name = "tracks", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageDecoder::tracks"), enumerable)]
    tracks: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ImageDecoder::close"), enumerable)]
    close: (),
    #[webapi(method, name = "decode", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ImageDecoder::decode"), enumerable, returns_promise)]
    decode: (),
    #[webapi(method, name = "reset", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ImageDecoder::reset"), enumerable)]
    reset: (),
    #[webapi(static_method, name = "isTypeSupported", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "ImageDecoder::isTypeSupported"), enumerable, returns_promise)]
    is_type_supported: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ImageTrack)]
struct ImageTrackSurfaceDeclaration {
    #[webapi(accessor_property, name = "frameCount", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageTrack"), enumerable)]
    frame_count: (),
    #[webapi(accessor_property, name = "animated", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageTrack"), enumerable)]
    animated: (),
    #[webapi(accessor_property, name = "repetitionCount", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageTrack"), enumerable)]
    repetition_count: (),
    #[webapi(accessor_property, name = "selected", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "ImageTrack"), enumerable)]
    selected: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ImageTrackList)]
struct ImageTrackListSurfaceDeclaration {
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageTrackList"), enumerable)]
    length: (),
    #[webapi(accessor_property, name = "selectedIndex", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageTrackList"), enumerable)]
    selected_index: (),
    #[webapi(accessor_property, name = "selectedTrack", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageTrackList"), enumerable)]
    selected_track: (),
    #[webapi(accessor_property, name = "ready", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ImageTrackList"), enumerable, returns_promise)]
    ready: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Ink)]
struct InkSurfaceDeclaration {
    #[webapi(method, name = "requestPresenter", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Ink::requestPresenter"), enumerable, returns_promise)]
    request_presenter: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::InputDeviceCapabilities)]
struct InputDeviceCapabilitiesSurfaceDeclaration {
    #[webapi(accessor_property, name = "firesTouchEvents", getter = crate::context_bootstrap::constructors::input_device_fires_touch_getter, enumerable)]
    fires_touch_events: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IntegrityViolationReportBody)]
struct IntegrityViolationReportBodySurfaceDeclaration {
    #[webapi(accessor_property, name = "documentURL", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IntegrityViolationReportBody"), enumerable)]
    document_url: (),
    #[webapi(accessor_property, name = "blockedURL", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IntegrityViolationReportBody"), enumerable)]
    blocked_url: (),
    #[webapi(accessor_property, name = "destination", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IntegrityViolationReportBody"), enumerable)]
    destination: (),
    #[webapi(accessor_property, name = "reportOnly", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "IntegrityViolationReportBody"), enumerable)]
    report_only: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "IntegrityViolationReportBody"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::InteractionContentfulPaint)]
struct InteractionContentfulPaintSurfaceDeclaration {
    #[webapi(accessor_property, name = "largestContentfulPaint", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "InteractionContentfulPaint"), enumerable)]
    largest_contentful_paint: (),
    #[webapi(accessor_property, name = "interactionId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "InteractionContentfulPaint"), enumerable)]
    interaction_id: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "InteractionContentfulPaint"), enumerable)]
    to_json: (),
    #[webapi(accessor_property, name = "paintTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "InteractionContentfulPaint"), enumerable)]
    paint_time: (),
    #[webapi(accessor_property, name = "presentationTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "InteractionContentfulPaint"), enumerable)]
    presentation_time: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Keyboard)]
struct KeyboardSurfaceDeclaration {
    #[webapi(method, name = "getLayoutMap", length = 0, callback = keyboard_layout_map_promise, data = crate::util::v8str(scope, "Keyboard"), enumerable, returns_promise)]
    get_layout_map: (),
    #[webapi(method, name = "lock", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Keyboard::lock"), enumerable, returns_promise)]
    lock: (),
    #[webapi(method, name = "unlock", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Keyboard::unlock"), enumerable)]
    unlock: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::KeyboardLayoutMap)]
struct KeyboardLayoutMapSurfaceDeclaration {
    #[webapi(accessor_property, name = "size", getter = keyboard_layout_map_size, data = crate::util::v8str(scope, "KeyboardLayoutMap"), enumerable)]
    size: (),
    #[webapi(method, name = "entries", length = 0, callback = keyboard_layout_map_iterator, data = crate::util::v8str(scope, "KeyboardLayoutMap::entries"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = keyboard_layout_map_for_each, data = crate::util::v8str(scope, "KeyboardLayoutMap::forEach"), enumerable)]
    for_each: (),
    #[webapi(method, name = "get", length = 1, callback = keyboard_layout_map_get, data = crate::util::v8str(scope, "KeyboardLayoutMap::get"), enumerable)]
    get: (),
    #[webapi(method, name = "has", length = 1, callback = keyboard_layout_map_has, data = crate::util::v8str(scope, "KeyboardLayoutMap::has"), enumerable)]
    has: (),
    #[webapi(method, name = "keys", length = 0, callback = keyboard_layout_map_iterator, data = crate::util::v8str(scope, "KeyboardLayoutMap::keys"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = keyboard_layout_map_iterator, data = crate::util::v8str(scope, "KeyboardLayoutMap::values"), enumerable)]
    values: (),
    #[webapi(alias = "entries", symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::LanguageDetector)]
struct LanguageDetectorSurfaceDeclaration {
    #[webapi(accessor_property, name = "expectedInputLanguages", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LanguageDetector"), enumerable)]
    expected_input_languages: (),
    #[webapi(accessor_property, name = "inputQuota", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LanguageDetector"), enumerable)]
    input_quota: (),
    #[webapi(method, name = "destroy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LanguageDetector"), enumerable)]
    destroy: (),
    #[webapi(method, name = "detect", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LanguageDetector"), enumerable, returns_promise)]
    detect: (),
    #[webapi(method, name = "measureInputUsage", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LanguageDetector"), enumerable, returns_promise)]
    measure_input_usage: (),
    #[webapi(static_method, name = "availability", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "LanguageDetector::availability"), enumerable, returns_promise)]
    availability: (),
    #[webapi(static_method, name = "create", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "LanguageDetector::create"), enumerable, returns_promise)]
    create: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::LanguageModel)]
struct LanguageModelSurfaceDeclaration {
    #[webapi(accessor_property, name = "contextUsage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LanguageModel"), enumerable)]
    context_usage: (),
    #[webapi(accessor_property, name = "contextWindow", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LanguageModel"), enumerable)]
    context_window: (),
    #[webapi(accessor_property, name = "oncontextoverflow", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "LanguageModel"), enumerable)]
    oncontextoverflow: (),
    #[webapi(method, name = "append", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LanguageModel"), enumerable, returns_promise)]
    append: (),
    #[webapi(method, name = "clone", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LanguageModel"), enumerable, returns_promise)]
    clone: (),
    #[webapi(method, name = "destroy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LanguageModel"), enumerable)]
    destroy: (),
    #[webapi(method, name = "measureContextUsage", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LanguageModel"), enumerable, returns_promise)]
    measure_context_usage: (),
    #[webapi(method, name = "prompt", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LanguageModel"), enumerable, returns_promise)]
    prompt: (),
    #[webapi(method, name = "promptStreaming", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LanguageModel"), enumerable)]
    prompt_streaming: (),
    #[webapi(static_method, name = "availability", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "LanguageModel::availability"), enumerable, returns_promise)]
    availability: (),
    #[webapi(static_method, name = "create", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "LanguageModel::create"), enumerable, returns_promise)]
    create: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::LargestContentfulPaint)]
struct LargestContentfulPaintSurfaceDeclaration {
    #[webapi(accessor_property, name = "renderTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LargestContentfulPaint"), enumerable)]
    render_time: (),
    #[webapi(accessor_property, name = "loadTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LargestContentfulPaint"), enumerable)]
    load_time: (),
    #[webapi(accessor_property, name = "size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LargestContentfulPaint"), enumerable)]
    size: (),
    #[webapi(accessor_property, name = "id", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LargestContentfulPaint"), enumerable)]
    id: (),
    #[webapi(accessor_property, name = "url", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LargestContentfulPaint"), enumerable)]
    url: (),
    #[webapi(accessor_property, name = "element", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LargestContentfulPaint"), enumerable)]
    element: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LargestContentfulPaint"), enumerable)]
    to_json: (),
    #[webapi(accessor_property, name = "paintTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LargestContentfulPaint"), enumerable)]
    paint_time: (),
    #[webapi(accessor_property, name = "presentationTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LargestContentfulPaint"), enumerable)]
    presentation_time: (),
}

/// 参数为作用域、模板和接口名；按固定源码序列安装纯占位成员，无返回值或 Rust 错误；只在模板创建时调用，不排序 Realm 对象。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "GPUError" => {
            GPUErrorSurfaceDeclaration::initialize_template(scope, template);
            GPUErrorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUExternalTexture" => {
            GPUExternalTextureSurfaceDeclaration::initialize_template(scope, template);
            GPUExternalTextureSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUPipelineError" => {
            GPUPipelineErrorSurfaceDeclaration::initialize_template(scope, template);
            GPUPipelineErrorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUPipelineLayout" => {
            GPUPipelineLayoutSurfaceDeclaration::initialize_template(scope, template);
            GPUPipelineLayoutSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUQuerySet" => {
            GPUQuerySetSurfaceDeclaration::initialize_template(scope, template);
            GPUQuerySetSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUQueue" => {
            GPUQueueSurfaceDeclaration::initialize_template(scope, template);
            GPUQueueSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPURenderBundle" => {
            GPURenderBundleSurfaceDeclaration::initialize_template(scope, template);
            GPURenderBundleSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPURenderBundleEncoder" => {
            GPURenderBundleEncoderSurfaceDeclaration::initialize_template(scope, template);
            GPURenderBundleEncoderSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "GPURenderPassEncoder" => {
            GPURenderPassEncoderSurfaceDeclaration::initialize_template(scope, template);
            GPURenderPassEncoderSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPURenderPipeline" => {
            GPURenderPipelineSurfaceDeclaration::initialize_template(scope, template);
            GPURenderPipelineSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUSampler" => {
            GPUSamplerSurfaceDeclaration::initialize_template(scope, template);
            GPUSamplerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUShaderModule" => {
            GPUShaderModuleSurfaceDeclaration::initialize_template(scope, template);
            GPUShaderModuleSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUSupportedFeatures" => {
            GPUSupportedFeaturesSurfaceDeclaration::initialize_template(scope, template);
            GPUSupportedFeaturesSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUSupportedLimits" => {
            GPUSupportedLimitsSurfaceDeclaration::initialize_template(scope, template);
            GPUSupportedLimitsSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUTexture" => {
            GPUTextureSurfaceDeclaration::initialize_template(scope, template);
            GPUTextureSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUTextureView" => {
            GPUTextureViewSurfaceDeclaration::initialize_template(scope, template);
            GPUTextureViewSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUUncapturedErrorEvent" => {
            GPUUncapturedErrorEventSurfaceDeclaration::initialize_template(scope, template);
            GPUUncapturedErrorEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "GainNode" => {
            GainNodeSurfaceDeclaration::initialize_template(scope, template);
            GainNodeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Gamepad" => {
            GamepadSurfaceDeclaration::initialize_template(scope, template);
            GamepadSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GamepadButton" => {
            GamepadButtonSurfaceDeclaration::initialize_template(scope, template);
            GamepadButtonSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GamepadEvent" => {
            GamepadEventSurfaceDeclaration::initialize_template(scope, template);
            GamepadEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GamepadHapticActuator" => {
            GamepadHapticActuatorSurfaceDeclaration::initialize_template(scope, template);
            GamepadHapticActuatorSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "Gyroscope" => {
            GyroscopeSurfaceDeclaration::initialize_template(scope, template);
            GyroscopeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "HID" => {
            HIDSurfaceDeclaration::initialize_template(scope, template);
            HIDSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "HIDConnectionEvent" => {
            HIDConnectionEventSurfaceDeclaration::initialize_template(scope, template);
            HIDConnectionEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "HIDDevice" => {
            HIDDeviceSurfaceDeclaration::initialize_template(scope, template);
            HIDDeviceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "HIDInputReportEvent" => {
            HIDInputReportEventSurfaceDeclaration::initialize_template(scope, template);
            HIDInputReportEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "IDBRecord" => {
            IDBRecordSurfaceDeclaration::initialize_template(scope, template);
            IDBRecordSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "IIRFilterNode" => {
            IIRFilterNodeSurfaceDeclaration::initialize_template(scope, template);
            IIRFilterNodeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "IdentityCredential" => {
            IdentityCredentialSurfaceDeclaration::initialize_template(scope, template);
            IdentityCredentialSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "IdentityCredentialError" => {
            IdentityCredentialErrorSurfaceDeclaration::initialize_template(scope, template);
            IdentityCredentialErrorSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "IdentityProvider" => {
            IdentityProviderSurfaceDeclaration::initialize_template(scope, template);
            IdentityProviderSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ImageBitmapRenderingContext" => {
            ImageBitmapRenderingContextSurfaceDeclaration::initialize_template(scope, template);
            ImageBitmapRenderingContextSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "ImageCapture" => {
            ImageCaptureSurfaceDeclaration::initialize_template(scope, template);
            ImageCaptureSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ImageDecoder" => {
            ImageDecoderSurfaceDeclaration::initialize_template(scope, template);
            ImageDecoderSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ImageTrack" => {
            ImageTrackSurfaceDeclaration::initialize_template(scope, template);
            ImageTrackSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ImageTrackList" => {
            ImageTrackListSurfaceDeclaration::initialize_template(scope, template);
            ImageTrackListSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Ink" => {
            InkSurfaceDeclaration::initialize_template(scope, template);
            InkSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "InputDeviceCapabilities" => {
            InputDeviceCapabilitiesSurfaceDeclaration::initialize_template(scope, template);
            InputDeviceCapabilitiesSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "IntegrityViolationReportBody" => {
            IntegrityViolationReportBodySurfaceDeclaration::initialize_template(scope, template);
            IntegrityViolationReportBodySurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "InteractionContentfulPaint" => {
            InteractionContentfulPaintSurfaceDeclaration::initialize_template(scope, template);
            InteractionContentfulPaintSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "Keyboard" => {
            KeyboardSurfaceDeclaration::initialize_template(scope, template);
            KeyboardSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "KeyboardLayoutMap" => {
            KeyboardLayoutMapSurfaceDeclaration::initialize_template(scope, template);
            KeyboardLayoutMapSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "LanguageDetector" => {
            LanguageDetectorSurfaceDeclaration::initialize_template(scope, template);
            LanguageDetectorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "LanguageModel" => {
            LanguageModelSurfaceDeclaration::initialize_template(scope, template);
            LanguageModelSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "LargestContentfulPaint" => {
            LargestContentfulPaintSurfaceDeclaration::initialize_template(scope, template);
            LargestContentfulPaintSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}
