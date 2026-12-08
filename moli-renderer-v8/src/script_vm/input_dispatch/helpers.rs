use anyhow::Result;
use std::cell::Cell;
use std::rc::Rc;

use super::input_dispatch_outcome;
use super::input_helpers::{
    MouseReleaseFollowUp, PendingMousePress, mouse_button_mask, single_changed_mouse_button,
};
use super::inspector::{
    current_selection_state, is_space_key, key_target_info, option_is_disabled, radio_group_members,
};
use super::{ActiveDragSession, ActiveScrollbarDrag, ActiveTouchPoint, ScriptVm};
use crate::document_runtime::DomHandle;
use crate::dom::{
    forms::InputType,
    native::{Node, SelectedFile},
};
use crate::native_bridge::element::{
    TextEditInputType, TouchEventPoint, activate_handle_after_pointer_release,
    activate_handle_via_click_with_detail_and_modifiers,
    cache_input_files_from_selected_files, construct_drag_event, construct_keyboard_event,
    construct_mouse_event_with_detail_and_modifiers, construct_mouse_event_with_modifiers,
    construct_mouse_event_with_related_target_and_modifiers, construct_pointer_event,
    construct_pointer_event_with_modifiers, construct_pointer_event_with_related_target,
    construct_pointer_event_with_related_target_and_modifiers, construct_simple_event,
    construct_touch_event, construct_touch_event_with_points, construct_wheel_event,
    contenteditable_editing_host, dispatch_public_event, input_surface_hit_test, is_text_control,
    observable_input_hit_test, perform_auxiliary_link_default_action, perform_drop_default_action,
    perform_implicit_submission_from_control, perform_mouse_focus_default_action,
    perform_scrollbar_scroll_default_action, perform_wheel_scroll_default_action,
    replace_contenteditable_selection, replace_text_control_selection,
    select_contenteditable_contents, text_control_set_selection_range_internal,
    text_control_set_selection_range_with_direction_internal, text_control_value, update_focus,
};
use crate::native_bridge::{
    CurrentInputEvent, CurrentInputEventScope, PointerCaptureDispatchEvent,
};
use crate::runtime::{
    RendererDragData, RendererInputDispatchOutcome, RendererPointerEventProperties,
    RendererTouchPoint,
};
use crate::util::{
    node_wrapper_from_handle, utf16_len, utf16_next_scalar_boundary,
    utf16_previous_scalar_boundary, utf16_scalar_boundary_at_or_after, utf16_units,
};

/// 生成同Document的原生边界引用；参数为目标Realm作用域与相关节点，返回包装或None，无错误；跨Document输入不暴露另一Window的DOM节点。
fn related_target_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: Option<DomHandle>,
) -> Option<v8::Local<'s, v8::Value>> {
    let handle = handle?;
    let runtime_ptr = crate::util::context_host_ptr_from_global_bridge(scope)?;
    let runtime = unsafe { &*runtime_ptr };
    let identity = runtime.window_execution_context_identity_for_access_check(scope.get_current_context())?;
    let document = runtime.dom_host().owner_document_handle(handle)?;
    if runtime.window_endpoint_for_document(document)?.dispatch_scope() != identity.dispatch_scope() { return None; }
    node_wrapper_from_handle(scope, handle).map(Into::into)
}

fn tracks_mouse_hover_for_event(event_name: &str) -> bool {
    matches!(event_name, "mousedown" | "mouseup" | "mousemove")
}

fn pointer_event_name_for_mouse_event(event_name: &str) -> Option<&'static str> {
    match event_name {
        "mousedown" => Some("pointerdown"),
        "mouseup" => Some("pointerup"),
        "mousemove" => Some("pointermove"),
        _ => None,
    }
}

fn pointer_event_name_for_touch_event(event_name: &str) -> Option<&'static str> {
    match event_name {
        "touchstart" => Some("pointerdown"),
        "touchmove" => Some("pointermove"),
        "touchend" => Some("pointerup"),
        "touchcancel" => Some("pointercancel"),
        _ => None,
    }
}

fn can_suppress_compat_mouse_event(event_name: &str) -> bool {
    matches!(event_name, "mousedown" | "mouseup" | "mousemove")
}

const MOUSE_POINTER_ID: i32 = 1;
const TOUCH_POINTER_ID: i32 = 2;

struct PreparedMouseInputDispatch {
    button: i32,
    buttons: i32,
    released_press: Option<PendingMousePress>,
}

/// 取按下/释放节点最近公共祖先；参数为同Page原生host与节点，返回点击目标，断开或不同Document返回None；哈希集合保持O(depth)而非交叉扫描。
fn mouse_click_target(runtime: &crate::native_bridge::JsContextHost, pressed: DomHandle, released: DomHandle) -> Option<DomHandle> {
    let dom = runtime.dom_host();
    if !dom.is_connected(pressed) || !dom.is_connected(released) || dom.owner_document_handle(pressed) != dom.owner_document_handle(released) { return None; }
    let parent = |handle| dom.node(handle).and_then(|node| node.parent_node()).or_else(|| dom.shadow_root_host(handle));
    let mut ancestors = std::collections::HashSet::new();
    let mut current = Some(pressed);
    while let Some(handle) = current { ancestors.insert(handle); current = parent(handle); }
    current = Some(released);
    while let Some(handle) = current { if ancestors.contains(&handle) { return Some(handle); } current = parent(handle); }
    None
}

/// 保存派发前的目标祖先链；参数为host/目标，返回深至浅节点，缺失节点结束，无错误；供页面回调移除目标后的事件延续使用。
fn mouse_target_ancestors(runtime: &crate::native_bridge::JsContextHost, target: DomHandle) -> Vec<DomHandle> {
    let mut chain = Vec::new();
    let mut current = Some(target);
    while let Some(handle) = current {
        let Some(node) = runtime.dom_host().node(handle) else { break; };
        chain.push(handle);
        current = node.parent_node().or_else(|| runtime.dom_host().shadow_root_host(handle));
    }
    chain
}

/// 选择真正可拖动源；参数为host和按下目标，返回最近显式/默认draggable祖先，无错误；普通文本容器留给原生选区默认动作。
fn draggable_mouse_target(runtime: &crate::native_bridge::JsContextHost, target: DomHandle) -> Option<DomHandle> {
    mouse_target_ancestors(runtime, target).into_iter().find(|handle| {
        let Some(element) = runtime.dom_host().node(*handle).and_then(Node::as_element) else { return false; };
        match element.attribute("draggable") {
            Some(value) if value.eq_ignore_ascii_case("true") => true,
            Some(value) if value.eq_ignore_ascii_case("false") => false,
            _ => element.local_name() == "img" || element.local_name() == "a" && element.has_attribute("href"),
        }
    })
}

fn touch_pointer_id(touch_id: i32) -> i32 {
    TOUCH_POINTER_ID.saturating_add(touch_id.max(0))
}

fn activates_pointer_capture_for_mouse_event(event_name: &str, buttons: i32) -> bool {
    matches!(event_name, "mousedown" | "mouseup") || (event_name == "mousemove" && buttons != 0)
}

fn button_for_touch_pointer_event(event_name: &str) -> i32 {
    match event_name {
        "touchstart" | "touchend" => 0,
        _ => -1,
    }
}

fn buttons_for_touch_pointer_event(event_name: &str) -> i32 {
    match event_name {
        "touchend" | "touchcancel" => 0,
        _ => 1,
    }
}

fn touch_pointer_properties(event_name: &str, pointer_id: i32) -> RendererPointerEventProperties {
    RendererPointerEventProperties {
        pointer_id,
        pointer_type: "touch".to_owned(),
        pressure: match event_name {
            "touchend" | "touchcancel" => 0.0,
            _ => 0.5,
        },
        ..RendererPointerEventProperties::default()
    }
}

/// 按capture目标Realm创建事件；参数含设备/目标序列与坐标，返回执行结果，Realm预引导错误传播，已失活目标跳过而不进入其他Window。
fn dispatch_pointer_capture_events(
    scope: &mut v8::PinScope<'_, '_>,
    runtime_ptr: *mut crate::native_bridge::JsContextHost,
    pointer_id: i32,
    events: &[PointerCaptureDispatchEvent],
    x: f64,
    y: f64,
    button: i32,
    buttons: i32,
    pointer: &RendererPointerEventProperties,
    modifiers: u8,
) -> Result<()> {
    for capture_event in events {
        if capture_event.event_name == "gotpointercapture"
            && !unsafe { &*runtime_ptr }.pointer_capture_target_is_connected(capture_event.target)
        {
            unsafe { &mut *runtime_ptr }
                .clear_pointer_capture_target_if_matches(pointer_id, capture_event.target);
            continue;
        }
        let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, capture_event.target)? else { continue; };
        let scope = &mut v8::ContextScope::new(scope, context);
        if let Some(event) = construct_pointer_event_with_modifiers(
            scope,
            capture_event.event_name,
            x,
            y,
            button,
            buttons,
            pointer,
            modifiers,
        ) {
            let _ = dispatch_public_event(scope, runtime_ptr, capture_event.target, event);
        }
        if capture_event.event_name == "gotpointercapture" {
            let lost_target = unsafe { &mut *runtime_ptr }
                .lost_pointer_capture_target_after_got(pointer_id, capture_event.target);
            if let Some(lost_target) = lost_target
                && let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, lost_target)?
            {
                let scope = &mut v8::ContextScope::new(scope, context);
                if let Some(event) = construct_pointer_event_with_modifiers(
                    scope,
                    "lostpointercapture",
                    x,
                    y,
                    button,
                    buttons,
                    pointer,
                    modifiers,
                ) {
                    let _ = dispatch_public_event(scope, runtime_ptr, lost_target, event);
                }
            }
        }
    }
    Ok(())
}

/// 先释放原生capture状态再投递终止事件；参数含设备/坐标，返回结果，Realm错误传播且状态已释放，不保留过期capture。
fn release_pointer_capture_after_pointer_end(
    scope: &mut v8::PinScope<'_, '_>,
    runtime_ptr: *mut crate::native_bridge::JsContextHost,
    pointer_id: i32,
    x: f64,
    y: f64,
    button: i32,
    buttons: i32,
    pointer: &RendererPointerEventProperties,
    modifiers: u8,
) -> Result<()> {
    let release_capture_events = {
        let runtime = unsafe { &mut *runtime_ptr };
        runtime.release_pending_pointer_capture_target(pointer_id);
        let events = runtime.process_pending_pointer_capture(pointer_id);
        runtime.set_pointer_capture_active(pointer_id, false);
        events
    };
    dispatch_pointer_capture_events(
        scope,
        runtime_ptr,
        pointer_id,
        &release_capture_events,
        x,
        y,
        button,
        buttons,
        pointer,
        modifiers,
    )
}

/// 在各边界目标自己的Realm创建Touch兼容指针事件；参数为旧/新目标与设备，返回结果，失活目标跳过，初始化错误传播。
fn dispatch_touch_pointer_boundary_events(
    scope: &mut v8::PinScope<'_, '_>,
    runtime_ptr: *mut crate::native_bridge::JsContextHost,
    previous: Option<DomHandle>,
    current: Option<DomHandle>,
    x: f64,
    y: f64,
    button: i32,
    buttons: i32,
    pointer: &RendererPointerEventProperties,
) -> Result<()> {
    if previous == current {
        return Ok(());
    }
    if let Some(previous_handle) = previous
        && let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, previous_handle)?
    {
        let scope = &mut v8::ContextScope::new(scope, context);
        let related_target = related_target_value(scope, current);
        if let Some(event) = construct_pointer_event_with_related_target(
            scope,
            "pointerout",
            x,
            y,
            button,
            buttons,
            pointer,
            related_target,
        ) {
            let _ = dispatch_public_event(scope, runtime_ptr, previous_handle, event);
        }
        let related_target = related_target_value(scope, current);
        if let Some(event) = construct_pointer_event_with_related_target(
            scope,
            "pointerleave",
            x,
            y,
            button,
            buttons,
            pointer,
            related_target,
        ) {
            let _ = dispatch_public_event(scope, runtime_ptr, previous_handle, event);
        }
    }
    if let Some(current_handle) = current
        && let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, current_handle)?
    {
        let scope = &mut v8::ContextScope::new(scope, context);
        let related_target = related_target_value(scope, previous);
        if let Some(event) = construct_pointer_event_with_related_target(
            scope,
            "pointerover",
            x,
            y,
            button,
            buttons,
            pointer,
            related_target,
        ) {
            let _ = dispatch_public_event(scope, runtime_ptr, current_handle, event);
        }
        let related_target = related_target_value(scope, previous);
        if let Some(event) = construct_pointer_event_with_related_target(
            scope,
            "pointerenter",
            x,
            y,
            button,
            buttons,
            pointer,
            related_target,
        ) {
            let _ = dispatch_public_event(scope, runtime_ptr, current_handle, event);
        }
    }
    Ok(())
}

impl ScriptVm {
    /// Completes one JS-capable input protocol command.
    ///
    /// Entering a V8 realm only authorizes the command body; it is not a task
    /// boundary. Input commands therefore submit their Page-agent checkpoint
    /// explicitly after all synchronous dispatch/default-action state has been
    /// settled. If the body failed after partially entering author code, the
    /// checkpoint still runs, while the original body error remains primary.
    fn finish_input_command_checkpoint<T>(&mut self, result: Result<T>) -> Result<T> {
        let checkpoint = self.perform_owner_lane_task_microtask_checkpoints();
        match result {
            Ok(value) => {
                checkpoint?;
                Ok(value)
            }
            Err(error) => {
                if let Err(checkpoint_error) = checkpoint {
                    tracing::warn!(
                        %checkpoint_error,
                        "input command body and command-end checkpoint both failed"
                    );
                }
                Err(error)
            }
        }
    }

    fn finish_input_event_dispatch_turn<T>(&mut self, result: Result<T>) -> Result<T> {
        let result = self.finish_input_command_checkpoint(result);
        if result.is_ok() {
            self.sync_child_browsing_context_records();
        }
        result
    }

}
impl ScriptVm {
    pub(crate) fn dispatch_drag_event_at_point(
        &mut self,
        x: f64,
        y: f64,
        event_name: &str,
        data: RendererDragData,
        modifiers: u8,
    ) -> Result<RendererInputDispatchOutcome> {
        let Some(handle) = observable_input_hit_test(
            &self._context_host.borrow(),
            self.document_runtime.document_handle(),
            moli_layout::LayoutPoint::new(x as f32, y as f32),
        )?
        .map(|hit| hit.handle) else {
            return Ok(input_dispatch_outcome(false));
        };

        let incoming_drag_data_empty = data.items.is_empty() && data.files.is_empty();
        let replace_active_drag_data_transfer = event_name == "dragenter"
            && (!incoming_drag_data_empty || self.active_drag_session.is_none());
        let clear_active_drag_data_transfer = event_name == "drop";
        let active_drag_session: *mut Option<ActiveDragSession> = &mut self.active_drag_session;

        let result = self.with_default_context_scope(move |scope, runtime_ptr| {
            let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, handle)? else { return Ok(input_dispatch_outcome(false)); };
            let scope = &mut v8::ContextScope::new(scope, context);
            // SAFETY: `with_default_context_scope` runs synchronously while `ScriptVm`
            // remains exclusively borrowed, so the field pointer stays valid for the
            // duration of this callback and is not aliased elsewhere.
            let active_drag_session = unsafe { &mut *active_drag_session };
            let data_transfer =
                if replace_active_drag_data_transfer || active_drag_session.is_none() {
                    let Some(data_transfer) =
                        crate::context_bootstrap::build_data_transfer_object(scope, &data)
                    else {
                        return Ok(input_dispatch_outcome(false));
                    };
                    *active_drag_session = Some(ActiveDragSession {
                        data_transfer: v8::Global::new(scope, data_transfer),
                        drop_allowed: false,
                    });
                    data_transfer
                } else {
                    v8::Local::new(
                        scope,
                        &active_drag_session
                            .as_ref()
                            .expect("active drag session should exist when reusing DataTransfer")
                            .data_transfer,
                    )
                };
            crate::context_bootstrap::apply_drag_modifier_drop_effect(
                scope,
                data_transfer,
                modifiers,
            );
            let data_transfer_value: v8::Local<'_, v8::Value> = data_transfer.into();
            let allows_default = if let Some(event) =
                construct_drag_event(scope, event_name, x, y, data_transfer_value, modifiers)
            {
                dispatch_public_event(scope, runtime_ptr, handle, event).allows_default()
            } else {
                false
            };
            if event_name == "dragover"
                && let Some(session) = active_drag_session.as_mut()
            {
                session.drop_allowed = !allows_default;
            }
            if clear_active_drag_data_transfer && allows_default {
                let _ = perform_drop_default_action(scope, runtime_ptr, handle, data_transfer);
            }
            if clear_active_drag_data_transfer {
                active_drag_session.take();
            }
            Ok(input_dispatch_outcome(true))
        });
        self.finish_input_event_dispatch_turn(result)
    }

    pub(crate) fn clear_active_drag_data_transfer(&mut self) -> Result<()> {
        self.active_drag_session.take();
        Ok(())
    }

    pub(crate) fn set_file_input_files(
        &mut self,
        handle: DomHandle,
        files: Vec<SelectedFile>,
        append: bool,
    ) -> Result<bool> {
        let result = self.with_default_context_scope(|scope, runtime_ptr| {
            let runtime = unsafe { &mut *runtime_ptr };
            let Some(element) = runtime.dom_host().node(handle).and_then(Node::as_element) else {
                return Ok(false);
            };
            if !element.is_html_input() || element.input_type() != InputType::File {
                return Ok(false);
            }
            let multiple = element.attribute("multiple").is_some();
            if (append || files.len() > 1) && !multiple {
                return Ok(false);
            }

            let mut selected_files = if append {
                element.selected_files().to_vec()
            } else {
                Vec::new()
            };
            selected_files.extend(files);
            let changed = runtime.set_input_files(handle, selected_files.clone());
            if let Some(input) = node_wrapper_from_handle(scope, handle) {
                let _ = cache_input_files_from_selected_files(scope, input, &selected_files);
            }
            if changed {
                if let Some(event) = construct_simple_event(scope, "input", true, false, false) {
                    let _ = dispatch_public_event(scope, runtime_ptr, handle, event);
                }
                if let Some(event) = construct_simple_event(scope, "change", true, false, false) {
                    let _ = dispatch_public_event(scope, runtime_ptr, handle, event);
                }
            } else if let Some(event) = construct_simple_event(scope, "cancel", true, false, false)
            {
                let _ = dispatch_public_event(scope, runtime_ptr, handle, event);
            }
            Ok(true)
        });
        self.finish_input_command_checkpoint(result)
    }

}
