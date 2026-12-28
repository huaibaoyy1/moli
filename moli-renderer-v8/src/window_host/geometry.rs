
/// `ScrollOptions.behavior` 的取值；滚动总是立即完成，因此只校验不区分。
#[derive(Clone, Copy, crate::webidl::WebIdlEnum)]
#[webidl(name = "ScrollBehavior", rename_all = "kebab-case")]
enum ScrollBehavior { Auto, Instant, Smooth }

/// 校验滚动选项里的 `behavior`；非法时抛出 TypeError 并返回 false。
pub(crate) fn validate_scroll_behavior(scope: &mut v8::PinScope<'_, '_>, options: v8::Local<'_, v8::Object>) -> bool {
    let options = v8::Local::new(scope, options);
    let result = crate::webidl::optional_member::<crate::webidl::EnumValue<ScrollBehavior>>(scope, options, "behavior", crate::webidl::Context::member("ScrollOptions", "behavior"));
    result.map_err(|error| crate::webidl::throw_error(scope, &error)).is_ok()
}

/// 校验 `scroll`/`scrollTo`/`scrollBy` 的单参数形式；两个及以上参数按坐标处理。非法时抛出 TypeError 并返回 false。
pub(crate) fn validate_scroll_to_options(scope: &mut v8::PinScope<'_, '_>, args: &v8::FunctionCallbackArguments<'_>) -> bool {
    if args.length() != 1 || args.get(0).is_null_or_undefined() { return true; }
    let Ok(options) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        throw_type_error(scope, "The provided value is not of type 'ScrollToOptions'.");
        return false;
    };
    validate_scroll_behavior(scope, options)
}

/// 返回已完成的滚动 Promise，结果为 Chrome 154 的 `{interrupted: false}`；滚动同步生效，不存在被打断的情况。
pub(crate) fn set_scroll_completion(scope: &mut v8::PinScope<'_, '_>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return };
    let result = v8::Object::new(scope);
    let interrupted = v8::Boolean::new(scope, false);
    let _ = result.create_data_property(scope, v8str(scope, "interrupted").into(), interrupted.into());
    let _ = resolver.resolve(scope, result.into());
    rv.set(resolver.get_promise(scope).into());
}

pub(super) fn window_scroll_to_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    let global = scope.get_current_context().global(scope);
    let current_x = scroll_x(scope, global);
    let current_y = scroll_y(scope, global);
    if !validate_scroll_to_options(scope, &args) { return; }
    let (x, y) = parse_scroll_coordinates(scope, &args, current_x, current_y);
    scroll_window_to(scope, host_ptr, x, y);
    set_scroll_completion(scope, rv);
}

pub(super) fn window_scroll_by_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    let global = scope.get_current_context().global(scope);
    let current_x = scroll_x(scope, global);
    let current_y = scroll_y(scope, global);
    if !validate_scroll_to_options(scope, &args) { return; }
    let (dx, dy) = parse_scroll_coordinates(scope, &args, 0.0, 0.0);
    scroll_window_to(scope, host_ptr, current_x + dx, current_y + dy);
    set_scroll_completion(scope, rv);
}

pub(crate) fn scroll_window_to(
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    x: f64,
    y: f64,
) {
    let x = x.max(0.0);
    let y = y.max(0.0);
    let (document, scrolling_element) = {
        let runtime = unsafe { &*host_ptr };
        let document = runtime
            .current_window_document_task_target(scope)
            .and_then(|target| match target.dispatch_scope() {
                crate::native_bridge::OwnerDispatchScope::Top => Some(runtime.document_handle()),
                crate::native_bridge::OwnerDispatchScope::Child(handle) => {
                    runtime.child_browsing_context_document_handle(handle)
                }
                crate::native_bridge::OwnerDispatchScope::LightweightPopup(popup_id) => {
                    runtime.lightweight_popup_document_handle(popup_id)
                }
            });
        let scrolling_element = document.and_then(|document| {
            runtime
                .dom_host()
                .dom()
                .document_element_handle_for_document(document)
        });
        (document, scrolling_element)
    };
    let scrolling_element_changed = scrolling_element.is_some_and(|handle| {
        unsafe { &mut *host_ptr }
            .dom_host_mut()
            .node_mut(handle)
            .and_then(|node| node.data_mut().as_element_mut())
            .is_some_and(|element| element.set_scroll_left(x) | element.set_scroll_top(y))
    });
    let global = scope.get_current_context().global(scope);
    if !set_scroll_position(scope, global, x, y) && !scrolling_element_changed {
        return;
    }
    queue_scroll_observable_effects(scope, host_ptr, document, true);
}

pub(crate) fn window_get_computed_style_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.length() == 0 {
        throw_type_error(
            scope,
            "Failed to execute 'getComputedStyle' on 'Window': 1 argument required, but only 0 present.",
        );
        return;
    }
    let Some(host_ptr) = context_host_ptr_from_window_object(scope, args.this()) else {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    };
    if crate::native_bridge::reject_cross_origin_window_receiver(scope, args.this(), unsafe { &*host_ptr }) { return; }
    let handle = current_or_live_delegate_node_arg_handle(scope, host_ptr, args.get(0))
        .filter(|handle| unsafe { &*host_ptr }.dom_host().node(*handle).is_some_and(|node| node.is_element()));
    let Some(handle) = handle else {
        throw_type_error(scope, "parameter 1 is not of type 'Element'.");
        return;
    };
    let pseudo_argument = computed_style_pseudo_argument_from_function_args(scope, &args);
    let child_window_handle = object_child_window_handle(scope, args.this())
        .or_else(|| dom_handle_from_marker_value(scope, args.data()));
    match build_computed_style_object(
        scope,
        host_ptr,
        handle,
        child_window_handle,
        pseudo_argument,
    ) {
        Some(style) => rv.set(style.into()),
        None => rv.set_null(),
    }
}

pub(crate) fn build_computed_style_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    handle: DomHandle,
    child_window_handle: Option<DomHandle>,
    pseudo_argument: ComputedStylePseudoArgument,
) -> Option<v8::Local<'s, v8::Object>> {
    if let Some(child_window_handle) = child_window_handle {
        let _ = unsafe { &mut *host_ptr }
            .child_browsing_context_document_wrapper(scope, child_window_handle);
    }
    unsafe { &*host_ptr }.drain_pending_style_invalidations_for_computed_style_read();
    let host_ref = unsafe { &*host_ptr };
    let target_context =
        computed_style_target_context(scope, host_ref, handle, child_window_handle);
    if target_context.returns_empty_style() {
        host_ref.retire_computed_style_for_inactive_handle(handle);
    }
    let cached_target_empty = match target_context {
        ComputedStyleTargetContext::ChildFrameDocument { .. } => {
            Some(target_context.returns_empty_style())
        }
        ComputedStyleTargetContext::ActiveDocument
        | ComputedStyleTargetContext::EmptyForDetached => None,
    };
    let viewport = child_window_handle
        .and_then(|child_handle| iframe_handle_viewport(host_ref, child_handle))
        .unwrap_or_else(|| target_context.viewport(host_ref));
    let ComputedStylePseudoArgument {
        forced_empty,
        pseudo_element,
        pseudo_key,
    } = pseudo_argument;
    let descriptor =
        ComputedStyleDescriptor::new(pseudo_key, computed_style_target_key(target_context));
    let host = unsafe { &mut *host_ptr };
    if let Some(shadow_root) = host.dom_host().containing_shadow_root(handle)
        && let Some(root) = host
            .native_bridge_mut()
            .wrap_handle(scope, host_ptr, shadow_root)
    {
        super::native_bridge::element::ensure_shadow_root_adopted_style_sheets_initialized(
            scope,
            host,
            shadow_root,
            root,
        );
    }
    let style = host
        .native_bridge_mut()
        .wrap_computed_style(scope, host_ptr, handle, descriptor)?;
    let empty = v8::Boolean::new(scope, forced_empty);
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_FORCED_EMPTY_COMPUTED_SLOT,
        empty.into(),
    );
    let target_empty = cached_target_empty
        .map(|empty| v8::Boolean::new(scope, empty).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_TARGET_EMPTY_COMPUTED_SLOT,
        target_empty,
    );
    let target_context_epoch = cached_target_empty
        .map(|_| v8::BigInt::new_from_u64(scope, host.style_target_context_epoch()).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_TARGET_CONTEXT_EPOCH_SLOT,
        target_context_epoch,
    );
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_READ_DOCUMENT_SLOT,
        v8::undefined(scope).into(),
    );
    let pseudo_value = pseudo_element
        .as_deref()
        .and_then(|pseudo_element| v8_string(scope, pseudo_element).map(Into::into))
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_PSEUDO_ELEMENT_SLOT,
        pseudo_value,
    );
    let width = viewport
        .width
        .map(|width| v8::Number::new(scope, width).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(scope, style, STYLE_DECLARATION_VIEWPORT_WIDTH_SLOT, width);
    let height = viewport
        .height
        .map(|height| v8::Number::new(scope, height).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(scope, style, STYLE_DECLARATION_VIEWPORT_HEIGHT_SLOT, height);
    let screen_width = viewport
        .screen_width
        .map(|screen_width| v8::Number::new(scope, screen_width).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_SCREEN_WIDTH_SLOT,
        screen_width,
    );
    let screen_height = viewport
        .screen_height
        .map(|screen_height| v8::Number::new(scope, screen_height).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_SCREEN_HEIGHT_SLOT,
        screen_height,
    );
    Some(style)
}

fn computed_style_target_key(target_context: ComputedStyleTargetContext) -> ComputedStyleTargetKey {
    match target_context {
        ComputedStyleTargetContext::ChildFrameDocument { frame_handle, .. } => {
            ComputedStyleTargetKey::ChildFrame(frame_handle)
        }
        ComputedStyleTargetContext::ActiveDocument
        | ComputedStyleTargetContext::EmptyForDetached => ComputedStyleTargetKey::Dynamic,
    }
}

pub(crate) struct ComputedStylePseudoArgument {
    pub(crate) forced_empty: bool,
    pub(crate) pseudo_element: Option<String>,
    pub(crate) pseudo_key: ComputedStylePseudoKey,
}

impl ComputedStylePseudoArgument {
    pub(crate) fn originating_element() -> Self {
        Self {
            forced_empty: false,
            pseudo_element: None,
            pseudo_key: ComputedStylePseudoKey::Originating,
        }
    }
}

pub(crate) fn computed_style_pseudo_argument_from_function_args<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> ComputedStylePseudoArgument {
    computed_style_pseudo_argument(get_computed_style_pseudo_element_argument(scope, args))
}

fn computed_style_pseudo_argument(
    pseudo_element: moli_selector::GetComputedStylePseudoElement,
) -> ComputedStylePseudoArgument {
    match pseudo_element {
        moli_selector::GetComputedStylePseudoElement::OriginatingElement => {
            ComputedStylePseudoArgument {
                forced_empty: false,
                pseudo_element: None,
                pseudo_key: ComputedStylePseudoKey::Originating,
            }
        }
        moli_selector::GetComputedStylePseudoElement::EmptyStyle => ComputedStylePseudoArgument {
            forced_empty: true,
            pseudo_element: None,
            pseudo_key: ComputedStylePseudoKey::ForcedEmpty,
        },
        moli_selector::GetComputedStylePseudoElement::PseudoElement(pseudo_element)
            if computed_style_pseudo_element_supported_by_stylo(&pseudo_element) =>
        {
            ComputedStylePseudoArgument {
                forced_empty: false,
                pseudo_key: ComputedStylePseudoKey::from_stylo_pseudo(&pseudo_element)
                    .unwrap_or(ComputedStylePseudoKey::ForcedEmpty),
                pseudo_element: Some(pseudo_element),
            }
        }
        moli_selector::GetComputedStylePseudoElement::PseudoElement(_) => {
            ComputedStylePseudoArgument {
                forced_empty: true,
                pseudo_element: None,
                pseudo_key: ComputedStylePseudoKey::ForcedEmpty,
            }
        }
    }
}

fn computed_style_pseudo_element_supported_by_stylo(pseudo_element: &str) -> bool {
    ComputedStylePseudoKey::from_stylo_pseudo(pseudo_element).is_some()
}

fn get_computed_style_pseudo_element_argument<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> moli_selector::GetComputedStylePseudoElement {
    if args.length() < 2 || args.get(1).is_undefined() {
        return moli_selector::GetComputedStylePseudoElement::OriginatingElement;
    }
    let Some(value) = args.get(1).to_string(scope) else {
        return moli_selector::GetComputedStylePseudoElement::EmptyStyle;
    };
    moli_selector::get_computed_style_pseudo_element(&value.to_rust_string_lossy(scope))
}

/// 读取事件所属Window的滚动坐标；参数为合法MouseEvent与轴，返回page坐标，无布局IO，不读取页面可替换的scrollX属性。
fn mouse_event_page_coordinate<'s>(scope: &mut v8::PinScope<'s, '_>, event: v8::Local<'s, v8::Object>, horizontal: bool) -> f64 {
    let coordinate = crate::context_bootstrap::event_attribute(scope, event, if horizontal { "clientX" } else { "clientY" }).and_then(|value| value.number_value(scope)).unwrap_or(0.0);
    let view = crate::context_bootstrap::event_attribute(scope, event, "view").and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .or_else(|| event.get_creation_context(scope).map(|context| context.global(scope)));
    coordinate + view.map(|view| if horizontal { scroll_x(scope, view) } else { scroll_y(scope, view) }).unwrap_or(0.0)
}

/// 读取原生层相对位置；参数为事件与轴，返回坐标或布局错误，复用dirty布局/批量样式读取，不产生每次移动的强制重排。
fn mouse_event_layer_coordinate<'s>(scope: &mut v8::PinScope<'s, '_>, event: v8::Local<'s, v8::Object>, horizontal: bool) -> Result<f64, moli_layout::LayoutError> {
    let page = mouse_event_page_coordinate(scope, event, horizontal);
    let Some(target) = crate::context_bootstrap::event_attribute(scope, event, "target").and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) else { return Ok(page.floor()); };
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object(scope, target) else { return Ok(page.floor()); };
    let runtime = unsafe { &*runtime_ptr };
    let mut ancestors = Vec::new();
    let mut current = Some(handle);
    while let Some(handle) = current {
        let Some(node) = runtime.dom_host().node(handle) else { break; };
        if node.is_element() { ancestors.push(handle); }
        current = node.parent_node();
    }
    let properties = ["position", "transform", "opacity", "overflow-x", "overflow-y"].map(str::to_owned);
    let styles = crate::native_bridge::element::computed_style_property_values_for_document_snapshot(runtime, ancestors.iter().copied(), &properties);
    // 当前布局无PaintLayer对象；由同一原生CSS计算结果选择最近自绘制层，保留边框原点和变换后的首角点。
    for (handle, style) in ancestors.into_iter().zip(styles) {
        if style.len() != properties.len() { continue; }
        let layer = !style[0].is_empty() && style[0] != "static" || !style[1].is_empty() && style[1] != "none" || style[2].parse::<f64>().is_ok_and(|opacity| opacity < 1.0)
            || style[3..].iter().any(|value| matches!(value.as_str(), "hidden" | "scroll" | "auto"));
        if !layer { continue; }
        let Some(document) = runtime.layout_document_for_source(handle) else { continue; };
        let answer = crate::native_bridge::element::observable_geometry_query(runtime, document, &moli_layout::LayoutQuery::BoxModel { source: handle })?;
        if let moli_layout::LayoutQueryAnswer::BoxModel(Some(model)) = answer {
            let client = crate::context_bootstrap::event_attribute(scope, event, if horizontal { "clientX" } else { "clientY" }).and_then(|value| value.number_value(scope)).unwrap_or(0.0);
            return Ok((client - f64::from(if horizontal { model.border.points[0].x } else { model.border.points[0].y })).floor());
        }
    }
    Ok(page.floor())
}

/// 计算相对padding边缘原始坐标；参数为合法事件与轴，返回值或V8异常，非派发时回退raw page，布局错误传播；公开出口再按真实事件类别投影，避免先floor client损失精度。
fn mouse_event_offset_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    horizontal: bool,
) -> Option<f64> {
    if crate::context_bootstrap::event_private_value(scope, event, "__moliPositionlessMouseEvent").is_some_and(|value| value.is_true()) { return Some(0.0); }
    if !event_is_dispatching(scope, event) { return Some(mouse_event_page_coordinate(scope, event, horizontal)); }
    let client_x = crate::context_bootstrap::event_attribute(scope, event, "clientX")
        .and_then(|value| value.number_value(scope))
        .unwrap_or(0.0);
    let client_y = crate::context_bootstrap::event_attribute(scope, event, "clientY")
        .and_then(|value| value.number_value(scope))
        .unwrap_or(0.0);
    let coordinate = if horizontal { client_x } else { client_y };
    let Some(target) = crate::context_bootstrap::event_backing(scope, event)
        .get(scope, v8str(scope, "target").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return Some(mouse_event_page_coordinate(scope, event, horizontal));
    };
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object(scope, target) else {
        return Some(coordinate);
    };
    let offset = match observable_event_offset(
        unsafe { &*runtime_ptr },
        handle,
        moli_layout::LayoutPoint::new(client_x as f32, client_y as f32),
    ) {
        Ok(offset) => offset,
        Err(error) => {
            let message = v8_string(
                scope,
                &format!("Layout failed while resolving MouseEvent offset: {error}"),
            )?;
            let exception = v8::Exception::error(scope, message);
            scope.throw_exception(exception);
            return None;
        }
    };
    Some(f64::from(if horizontal { offset.x } else { offset.y }))
}

/// 共享MouseEvent坐标品牌检查；参数为回调、返回槽及轴/层模式，返回JS数值，非法receiver抛TypeError、布局失败抛Error。
fn mouse_event_position_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>, horizontal: bool, layer: bool) {
    if !event_is_mouse_event(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let value = if layer { mouse_event_layer_coordinate(scope, args.this(), horizontal) } else { Ok(mouse_event_page_coordinate(scope, args.this(), horizontal)) };
    match value {
        Ok(value) => { let value = if !layer && crate::context_bootstrap::event_mouse_coordinates_are_integer(scope, args.this()) { value.floor() } else { value }; rv.set(v8::Number::new(scope, value).into()); }
        Err(error) => { if let Some(message) = v8_string(scope, &format!("Layout failed while resolving MouseEvent layer: {error}")) { let error = v8::Exception::error(scope, message); scope.throw_exception(error); } }
    }
}

/// 参数为原生回调；返回pageX，品牌或布局错误沿共享坐标入口处理。
pub(crate) fn mouse_event_page_x_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) { mouse_event_position_getter(scope, args, rv, true, false); }
/// 参数为原生回调；返回pageY，品牌或布局错误沿共享坐标入口处理。
pub(crate) fn mouse_event_page_y_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) { mouse_event_position_getter(scope, args, rv, false, false); }
/// 参数为原生回调；返回layerX，品牌或布局错误沿共享坐标入口处理。
pub(crate) fn mouse_event_layer_x_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) { mouse_event_position_getter(scope, args, rv, true, true); }
/// 参数为原生回调；返回layerY，品牌或布局错误沿共享坐标入口处理。
pub(crate) fn mouse_event_layer_y_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) { mouse_event_position_getter(scope, args, rv, false, true); }

pub(crate) fn mouse_event_offset_x_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !event_is_mouse_event(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(value) = mouse_event_offset_getter(scope, args.this(), true) {
        let value = if crate::context_bootstrap::event_mouse_coordinates_are_integer(scope, args.this()) { value.round() } else { value };
        rv.set(v8::Number::new(scope, value).into());
    }
}

pub(crate) fn mouse_event_offset_y_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !event_is_mouse_event(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(value) = mouse_event_offset_getter(scope, args.this(), false) {
        let value = if crate::context_bootstrap::event_mouse_coordinates_are_integer(scope, args.this()) { value.round() } else { value };
        rv.set(v8::Number::new(scope, value).into());
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WindowMessageTaskRunResult {
    Idle,
    Blocked,
    Completed,
}
