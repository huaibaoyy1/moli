use std::{cell::RefCell, rc::Rc};
use crate::{document_runtime::DomHandle, native_bridge::JsContextHost, util::{context_host_ptr_from_global_bridge, get_private_value, set_private_value, v8str}};

#[derive(Clone, Copy)]
struct Position { root_x: f64, root_y: f64, screen_x: f64, screen_y: f64, dx: f64, dy: f64, pointer_id: i32, pointer_type: u8 }
#[derive(Default)]
struct State { previous: Option<(f64, f64)>, active: Option<Position> }
#[derive(Clone, Default)]
struct MouseState(Rc<RefCell<State>>);

/// 当前原生输入的owner本地作用域，drop恢复嵌套调用前状态；不持有V8引用或ScriptVm借用。
pub(crate) struct NativeMouseInputScope { state: MouseState, previous: Option<Position> }
impl Drop for NativeMouseInputScope {
    fn drop(&mut self) { self.state.0.borrow_mut().active = self.previous; }
}

/// 安装一次原生鼠标位置；scope为当前Page、x/y为根视口坐标、screen为可选已记录屏幕坐标，返回自动恢复scope；无错误，不读取页面可替换的JS属性。
pub(crate) fn begin_native_mouse_input(scope: &mut v8::PinScope<'_, '_>, x: f64, y: f64, screen: Option<(f64, f64)>, pointer: &crate::runtime::RendererPointerEventProperties) -> NativeMouseInputScope {
    let state = scope.get_slot::<MouseState>().cloned().unwrap_or_default();
    scope.set_slot(state.clone());
    let origin = context_host_ptr_from_global_bridge(scope).and_then(|host| unsafe { &*host }.viewport_surface()).map(|surface| (f64::from(surface.window_x), f64::from(surface.window_y))).unwrap_or((0.0, 0.0));
    let (screen_x, screen_y) = screen.unwrap_or((origin.0 + x, origin.1 + y));
    let mut inner = state.0.borrow_mut();
    if screen.is_none() && inner.active.is_some_and(|position| position.root_x == x && position.root_y == y) {
        let previous = inner.active;
        drop(inner);
        return NativeMouseInputScope { state, previous };
    }
    let (dx, dy) = inner.previous.map(|(px, py)| (screen_x - px, screen_y - py)).unwrap_or((0.0, 0.0));
    inner.previous = Some((screen_x, screen_y));
    let pointer_type = match pointer.pointer_type.as_str() { "touch" => 2, "pen" => 3, _ => 1 };
    let previous = inner.active.replace(Position { root_x: x, root_y: y, screen_x, screen_y, dx, dy, pointer_id: pointer.pointer_id, pointer_type });
    drop(inner);
    NativeMouseInputScope { state, previous }
}

/// 返回当前设备激活是否来自指针；scope为owner作用域，返回布尔，无错误，不把键盘/脚本激活伪装成鼠标。
pub(super) fn has_native_mouse_input(scope: &mut v8::PinScope<'_, '_>) -> bool { scope.get_slot::<MouseState>().is_some_and(|state| state.0.borrow().active.is_some()) }

/// 读取本输入scope的指针身份；参数为owner作用域，返回值仅含设备数值/类型，缺失返回None，无JS属性读取或错误。
pub(super) fn native_pointer_for_click(scope: &mut v8::PinScope<'_, '_>) -> Option<crate::runtime::RendererPointerEventProperties> {
    let position = scope.get_slot::<MouseState>()?.0.borrow().active?;
    Some(crate::runtime::RendererPointerEventProperties { pointer_id: position.pointer_id, pointer_type: match position.pointer_type { 2 => "touch", 3 => "pen", _ => "mouse" }.to_owned(), ..Default::default() })
}

/// 解析输入目标的真实Window Realm；参数为owner作用域、host与DOM目标，返回当前Context或失活None，预引导失败传播；不回退到其他Document或读取可替换的公开构造器。
pub(crate) fn native_input_context<'s>(scope: &mut v8::PinScope<'s, '_>, runtime: &mut JsContextHost, target: DomHandle) -> anyhow::Result<Option<v8::Local<'s, v8::Context>>> {
    let Some(document) = runtime.dom_host().owner_document_handle(target) else { return Ok(None); };
    let child = runtime.child_browsing_context_host_for_document_handle(document);
    if child.is_some_and(|frame| !runtime.child_browsing_context_is_live(frame)) { return Ok(None); }
    let Some(endpoint) = runtime.window_endpoint_for_document(document) else { return Ok(None); };
    let dispatch = endpoint.dispatch_scope();
    let Some(owner) = runtime.current_window_execution_context_owner(dispatch) else { return Ok(None); };
    if let Some((_, context)) = runtime.window_execution_context(scope, owner, dispatch) { return Ok(Some(context)); }
    if let Some(frame) = child {
        return runtime.ensure_prebootstrapped_child_default_context(scope, frame).map(Some);
    }
    Ok(None)
}

/// 补齐内部工厂事件的UI状态；参数为owner作用域、host、命中target与事件，无返回值，不接管标准dispatchEvent或脚本构造器。
pub(super) fn initialize_native_mouse_fields<'s>(scope: &mut v8::PinScope<'s, '_>, runtime: &mut JsContextHost, target: DomHandle, event: v8::Local<'s, v8::Object>) {
    let is_mouse = crate::context_bootstrap::event_is_mouse_event(scope, event);
    let data = crate::context_bootstrap::event_backing(scope, event);
    let is_keyboard = moli_webapi_declare::web_api_object_type(scope, data).is_some_and(|interface| interface.name() == "KeyboardEvent");
    let Some(kind) = data.get(scope, v8str(scope, "type").into()).and_then(|value| value.to_string(scope)).map(|value| value.to_rust_string_lossy(scope)) else { return; };
    if !crate::context_bootstrap::event_is_ui_event(scope, event) { return; }
    let document = runtime.dom_host().owner_document_handle(target).unwrap_or_else(|| runtime.document_handle());
    let context = runtime.window_endpoint_for_document(document).and_then(|endpoint| {
        let dispatch = endpoint.dispatch_scope();
        let owner = runtime.current_window_execution_context_owner(dispatch)?;
        runtime.window_execution_context(scope, owner, dispatch).map(|(_, context)| context)
    }).unwrap_or_else(|| scope.get_current_context());
    let view = context.global(scope);
    {
        let target_scope = &mut v8::ContextScope::new(scope, context);
        crate::context_bootstrap::stamp_native_event_now(target_scope, event);
    }
    let from_pointer = !matches!(kind.as_str(), "click" | "auxclick" | "contextmenu") || data.get(scope, v8str(scope, "pointerId").into()).and_then(|value| value.number_value(scope)).is_some_and(|id| id >= 0.0);
    if is_mouse && from_pointer {
        let position = scope.get_slot::<MouseState>().and_then(|state| state.0.borrow().active);
        if let Some(position) = position {
            let moving = matches!(kind.as_str(), "mousemove" | "pointermove" | "pointerrawupdate");
            for (name, value) in [("screenX", position.screen_x), ("screenY", position.screen_y), ("movementX", if moving { position.dx } else { 0.0 }), ("movementY", if moving { position.dy } else { 0.0 })] {
                let value = v8::Number::new(scope, value);
                data.set(scope, v8str(scope, name).into(), value.into());
            }
            if matches!(kind.as_str(), "mousemove" | "mouseover" | "mouseout" | "mouseenter" | "mouseleave") {
                let value = v8::Integer::new(scope, 0);
                data.set(scope, v8str(scope, "which").into(), value.into());
            }
        }
    }
    data.set(scope, v8str(scope, "view").into(), view.into());
    let capability = if !is_keyboard && (!is_mouse || !from_pointer || kind.starts_with("pointer") || !has_native_mouse_input(scope)) { v8::null(scope).into() } else {
        let scope = &mut v8::ContextScope::new(scope, context);
        let global = context.global(scope);
        let touch = !is_keyboard && scope.get_slot::<MouseState>().and_then(|state| state.0.borrow().active).is_some_and(|position| position.pointer_type == 2);
        let key = if touch { "__moliTouchInputCapabilities" } else { "__moliMouseInputCapabilities" };
        if let Some(value) = get_private_value(scope, global, key) { value } else {
            let init = v8::Object::new(scope);
            let fires_touch = v8::Boolean::new(scope, touch);
            init.set(scope, v8str(scope, "firesTouchEvents").into(), fires_touch.into());
            let Some(value) = crate::context_bootstrap::ensure_intrinsic_interface_constructor(scope, "InputDeviceCapabilities").ok().and_then(|constructor| constructor.new_instance(scope, &[init.into()])) else { return; };
            set_private_value(scope, global, key, value.into());
            value.into()
        }
    };
    data.set(scope, v8str(scope, "sourceCapabilities").into(), capability);
}
