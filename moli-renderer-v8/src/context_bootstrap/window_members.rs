//! Window 上由浏览器创建的成员对象：调度器、Cookie 存储、启动队列、视口分段等。
//! 每个对象在首次读取时创建并缓存在所属 Window 的私有槽，同一 Window 始终返回同一对象。

use anyhow::{Result, anyhow};
use moli_webapi_declare::{WebApiObject, v8};

use super::shared::{SIMPLE_EVENT_TARGET_SLOT, throw_error};
use super::window_receiver::require_window_receiver;
use crate::util::{get_private_value, set_private_value, throw_type_error, v8_string, v8str};
use crate::web_api_interfaces;

pub(super) mod cookie_store;
pub(super) mod locks;
pub(super) mod scheduler;
pub(super) mod task_signal;

/// 需要品牌对象的成员：属性名与接口名。
const MEMBERS: &[(&str, &str)] = &[
    ("scheduler", "Scheduler"),
    ("launchQueue", "LaunchQueue"),
    ("crashReport", "CrashReportContext"),
    ("documentPictureInPicture", "DocumentPictureInPicture"),
    ("viewport", "Viewport"),
    ("cookieStore", "CookieStore"),
];

/// WebGPU 常量命名空间，值与顺序和 Chrome 154 一致。
const GPU_CONSTANTS: &[(&str, &[(&str, u32)])] = &[
    ("GPUBufferUsage", &[("MAP_READ", 1), ("MAP_WRITE", 2), ("COPY_SRC", 4), ("COPY_DST", 8), ("INDEX", 16), ("VERTEX", 32), ("UNIFORM", 64), ("STORAGE", 128), ("INDIRECT", 256), ("QUERY_RESOLVE", 512)]),
    ("GPUColorWrite", &[("RED", 1), ("GREEN", 2), ("BLUE", 4), ("ALPHA", 8), ("ALL", 15)]),
    ("GPUMapMode", &[("READ", 1), ("WRITE", 2)]),
    ("GPUShaderStage", &[("VERTEX", 1), ("FRAGMENT", 2), ("COMPUTE", 4)]),
    ("GPUTextureUsage", &[("COPY_SRC", 1), ("COPY_DST", 2), ("TEXTURE_BINDING", 4), ("STORAGE_BINDING", 8), ("RENDER_ATTACHMENT", 16), ("TRANSIENT_ATTACHMENT", 32)]),
];

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct StyleMediaPrototypeDeclaration {
    #[webapi(accessor_property, name = "type", getter = style_media_type_getter, enumerable)]
    media_type: (),
    #[webapi(method, length = 0, callback = style_media_match_medium_callback, enumerable)]
    match_medium: (),
    #[webapi(to_string_tag, readonly, init = string("StyleMedia"))]
    tag: (),
}

/// `window.originAgentCluster`：该窗口的文档是否按源隔离；窗口已失效时按默认值 `true`。
fn window_is_origin_agent_cluster_keyed<'s>(scope: &mut v8::PinScope<'s, '_>, window: v8::Local<'s, v8::Object>) -> bool {
    use crate::native_bridge::OwnerDispatchScope;
    let Some(host) = super::window_accessors::window_host_ptr(scope, window) else { return true };
    let owner = if let Some(popup) = crate::native_bridge::lightweight_popup_id_from_window(scope, window) {
        OwnerDispatchScope::LightweightPopup(popup)
    } else {
        super::window_accessors::window_child_context_handle(scope, window).map_or(OwnerDispatchScope::Top, OwnerDispatchScope::Child)
    };
    unsafe { &*host }.dispatch_scope_is_origin_agent_cluster_keyed(owner)
}

/// 读取成员；data 为属性名，非 Window receiver 抛 TypeError，对象在 Window 自己的 Realm 中创建。
pub(super) fn member_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let window = args.this();
    if !require_window_receiver(scope, window) { return; }
    let name = args.data().to_rust_string_lossy(scope);
    match name.as_str() {
        "originAgentCluster" => { rv.set_bool(window_is_origin_agent_cluster_keyed(scope, window)); return; }
        "offscreenBuffering" => { rv.set_bool(true); return; }
        "fence" => { rv.set_null(); return; }
        _ => {}
    }
    let Some(context) = window.get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, context);
    let slot = format!("__moliWindowMember:{name}");
    if let Some(value) = get_private_value(scope, window, &slot) { rv.set(value); return; }
    match build_member(scope, &name) {
        Ok(object) => { set_private_value(scope, window, &slot, object.into()); rv.set(object.into()); }
        Err(error) => throw_error(scope, &error.to_string()),
    }
}

/// 可替换成员的 setter：以普通数据属性覆盖访问器，保留原来的可枚举性。
pub(super) fn member_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_window_receiver(scope, args.this()) { return; }
    let name = args.data().to_rust_string_lossy(scope);
    let Some(key) = v8_string(scope, &name) else { return; };
    let attributes = if name == "offscreenBuffering" { v8::PropertyAttribute::DONT_ENUM } else { v8::PropertyAttribute::NONE };
    let _ = args.this().define_own_property(scope, key.into(), args.get(0), attributes);
}

/// 创建带品牌和原型的成员对象；接口未登记或 V8 分配失败时返回错误。
fn build_member<'s>(scope: &mut v8::PinScope<'s, '_>, name: &str) -> Result<v8::Local<'s, v8::Object>> {
    let object = v8::Object::new(scope);
    if name == "styleMedia" {
        let prototype = StyleMediaPrototypeDeclaration::default().bind(scope).map_err(|error| anyhow!(error.to_string()))?;
        object.set_prototype(scope, prototype.into());
        return Ok(object);
    }
    let interface = MEMBERS.iter().find(|(member, _)| *member == name).map(|(_, interface)| *interface).ok_or_else(|| anyhow!("unknown Window member `{name}`"))?;
    let prototype = super::ensure_intrinsic_interface_prototype(scope, interface)?;
    object.set_prototype(scope, prototype.into());
    web_api_interfaces::initialize(scope, object, interface).map_err(|error| anyhow!(error.to_string()))?;
    if matches!(interface, "CookieStore" | "DocumentPictureInPicture") {
        let listeners = v8str(scope, if interface == "CookieStore" { "__moliCookieStoreListeners" } else { "__moliDocumentPictureInPictureListeners" });
        set_private_value(scope, object, SIMPLE_EVENT_TARGET_SLOT, listeners.into());
    }
    Ok(object)
}

/// 惰性创建 WebGPU 常量对象；属性名即常量组名，未知名称不返回值。
pub(super) fn gpu_constants_getter<'s>(scope: &mut v8::PinScope<'s, '_>, name: v8::Local<'s, v8::Name>, _args: v8::PropertyCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let name = name.to_rust_string_lossy(scope);
    let Some((group, constants)) = GPU_CONSTANTS.iter().find(|(group, _)| *group == name) else { return; };
    let object = v8::Object::new(scope);
    for (key, value) in *constants {
        let value = v8::Integer::new_from_unsigned(scope, *value);
        let _ = object.define_own_property(scope, v8str(scope, key).into(), value.into(), v8::PropertyAttribute::READ_ONLY | v8::PropertyAttribute::DONT_DELETE);
    }
    let tag = v8::Symbol::get_to_string_tag(scope);
    let _ = object.define_own_property(scope, tag.into(), v8str(scope, group).into(), v8::PropertyAttribute::READ_ONLY | v8::PropertyAttribute::DONT_ENUM);
    rv.set(object.into());
}

/// 在 Worker 全局对象上安装 WebGPU 常量组；只应在安全上下文调用。
pub(crate) fn install_worker_gpu_constants<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) {
    for (group, _) in GPU_CONSTANTS {
        let _ = global.set_lazy_data_property_with_configuration(scope, v8str(scope, group).into(), v8::LazyDataPropertyConfiguration::new(gpu_constants_getter).property_attribute(v8::PropertyAttribute::DONT_ENUM));
    }
}

/// 为 ServiceWorker 全局创建 `cookieStore`；缓存由调用方负责。
pub(crate) fn build_worker_cookie_store<'s>(scope: &mut v8::PinScope<'s, '_>) -> Result<v8::Local<'s, v8::Object>> { build_member(scope, "cookieStore") }

/// 为 Worker 全局创建 `scheduler`；缓存由调用方负责，接口原型创建失败时返回错误。
pub(crate) fn build_worker_scheduler<'s>(scope: &mut v8::PinScope<'s, '_>) -> Result<v8::Local<'s, v8::Object>> { build_member(scope, "scheduler") }

fn style_media_type_getter<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    rv.set(v8str(scope, "screen").into());
}

/// 判断媒体类型是否匹配屏幕。shortcut: 只识别媒体类型名；页面传入带条件的媒体查询时再接入完整求值。
fn style_media_match_medium_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let medium = if args.length() == 0 { "undefined".to_owned() } else { args.get(0).to_rust_string_lossy(scope) };
    rv.set_bool(matches!(medium.trim().to_ascii_lowercase().as_str(), "" | "all" | "screen"));
}

/// `Viewport.segments`：单屏设备只有一段，每次返回新的冻结数组，矩形与布局视口一致。
pub(super) fn viewport_segments_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::Viewport::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let window = scope.get_current_context().global(scope);
    let width = super::window_accessors::window_inner_surface_width(scope, window);
    let height = super::window_accessors::window_inner_surface_height(scope, window);
    let rect = super::build_dom_rect_object(scope, 0.0, 0.0, width, height);
    let segments = v8::Array::new_with_elements(scope, &[rect.into()]);
    let _ = segments.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
    rv.set(segments.into());
}

/// `DocumentPictureInPicture.requestWindow`。
///
/// shortcut: 不创建画中画窗口，始终按缺少用户激活拒绝；有页面在真实点击后使用它时再接入弹窗。
pub(super) fn request_picture_in_picture_window_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let error = if web_api_interfaces::DocumentPictureInPicture::is_instance(scope, args.this()) {
        super::new_dom_exception_value(scope, "Failed to execute 'requestWindow' on 'DocumentPictureInPicture': Document PiP requires user activation", "NotAllowedError")
    } else { type_error(scope, "Failed to execute 'requestWindow' on 'DocumentPictureInPicture': Illegal invocation") };
    settle(scope, &mut rv, Some(error));
}

/// 构造 TypeError 值但不抛出。
fn type_error<'s>(scope: &mut v8::PinScope<'s, '_>, message: &str) -> v8::Local<'s, v8::Value> {
    let message = v8_string(scope, message).unwrap_or_else(|| v8::String::empty(scope));
    moli_v8_util::type_error(scope, message)
}

/// 返回已完成（undefined）或已拒绝的 Promise。
fn settle<'s>(scope: &mut v8::PinScope<'s, '_>, rv: &mut v8::ReturnValue<'s, v8::Value>, error: Option<v8::Local<'s, v8::Value>>) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return; };
    rv.set(resolver.get_promise(scope).into());
    let _ = match error { Some(error) => resolver.reject(scope, error), None => { let value = v8::undefined(scope); resolver.resolve(scope, value.into()) } };
}
