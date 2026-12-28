use super::*;
use crate::host::HostTimerOwner;
use crate::host::PublicEventDispatchResult;
use crate::script_provenance::CompiledStringProvenance;

// This module is the first extraction slice from `document_runtime.rs`.
//
// The goal of this move is intentionally narrow: pull event delivery, public dispatch
// plumbing, and timer queue entrypoints into one place without changing ownership of
// `DocumentRuntime.events` or `DocumentRuntime.timeouts`, and without renaming the public
// methods that the rest of the runtime already calls.
//
// In other words, this is not yet a full "event runtime" abstraction. It is a boundary-
// shaping step that makes the next refactors cheaper:
// - callers still talk to `DocumentRuntime`
// - behavior remains anchored in the same state objects
// - but the code is no longer mixed into unrelated DOM / lifecycle / script logic
//
// That keeps this commit structural rather than semantic, which is the safest way to start
// shrinking `document_runtime.rs`.
impl DocumentRuntime {
    /// A reused Window and retained nodes keep their existing EventTargets.
    /// The new Document has a fresh handle and receives no old listeners.
    pub(crate) fn retain_event_targets_from_initial_document(&mut self, initial: &mut Self) {
        self.events = std::mem::take(&mut initial.events);
        // Timers belong to the retained LocalWindow and concrete realm. Child
        // and isolated-realm timers have already been canceled by retirement.
        self.timeouts = std::mem::take(&mut initial.timeouts);
    }

    pub(crate) fn clear_event_state_for_document_replacement(
        &mut self,
        document_handle: DomHandle,
        clear_window: bool,
    ) -> std::collections::HashSet<crate::native_bridge::EventCallbackId> {
        // `Document::open()` clears the shadow-including current document tree,
        // the Document, and its Window. A node that was already detached is not
        // reached by that traversal and keeps its listeners.
        let dom_host = &self.dom_host;
        self.events.clear_targets_matching(|target| match target {
            EventTargetHandle::Window => clear_window,
            EventTargetHandle::ChildWindow(_) => clear_window,
            EventTargetHandle::Node(handle) => {
                handle == document_handle
                    || (dom_host.owner_document_handle(handle) == Some(document_handle)
                        && dom_host.is_connected(handle))
            }
        })
    }

    fn dispatch_error_already_reported(message: &str) -> bool {
        message.starts_with("event handler `") || message.starts_with("callback `")
    }

    pub(crate) fn dispatch_public_event_best_effort<'s, 'i>(
        &mut self,
        scope: &mut v8::PinScope<'s, 'i>,
        host_ptr: *mut JsContextHost,
        dispatch_target: EventTargetHandle,
        event: v8::Local<'s, v8::Object>,
        context: &str,
    ) -> std::result::Result<PublicEventDispatchResult, String> {
        match self.dispatch_public_event(scope, host_ptr, dispatch_target, event) {
            Ok(dispatched) => Ok(dispatched),
            Err(message) => {
                if !Self::dispatch_error_already_reported(&message) {
                    tracing::error!(
                        context,
                        message = message.as_str(),
                        "public event dispatch failed"
                    );
                }
                Err(message)
            }
        }
    }

    pub(crate) fn queue_timeout<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        callback: v8::Local<'s, v8::Function>,
        delay_ms: u64,
        owner: HostTimerOwner,
        extra_args: Vec<v8::Global<v8::Value>>,
    ) -> u32 {
        self.timeouts
            .queue_once(scope, callback, delay_ms, owner, extra_args)
    }

    pub(crate) fn queue_internal_task<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        callback: v8::Local<'s, v8::Function>,
    ) {
        self.timeouts.queue_internal_task(scope, callback);
    }

    /// 排入所属Window的延迟原生内部任务；参数为作用域/原生函数/真实毫秒延迟，返回是否登记成功；失效owner返回false，不暴露用户timer或改标准API。
    pub(crate) fn queue_internal_task_after<'s>(&mut self, scope: &mut v8::PinScope<'s, '_>, callback: v8::Local<'s, v8::Function>, delay_ms: u64) -> bool { self.timeouts.queue_internal_task_after(scope, callback, delay_ms) }

    pub(crate) fn queue_timeout_with_receiver<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        callback: v8::Local<'s, v8::Function>,
        receiver: v8::Local<'s, v8::Object>,
        delay_ms: u32,
        owner: HostTimerOwner,
        extra_args: Vec<v8::Global<v8::Value>>,
    ) -> u32 {
        self.timeouts.queue_once_with_receiver(
            scope,
            callback,
            receiver,
            u64::from(delay_ms),
            owner,
            extra_args,
        )
    }

    pub(crate) fn queue_window_timer_callback<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        callback: moli_webidl_callback::WebIdlCallbackFunction,
        target_receiver: v8::Local<'s, v8::Object>,
        delay_ms: u32,
        owner: HostTimerOwner,
        extra_args: Vec<v8::Global<v8::Value>>,
    ) -> u32 {
        self.timeouts.queue_window_timer_callback(
            scope,
            callback,
            target_receiver,
            delay_ms,
            owner,
            extra_args,
        )
    }

    pub(crate) fn queue_window_timer_callback_interval<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        callback: moli_webidl_callback::WebIdlCallbackFunction,
        target_receiver: v8::Local<'s, v8::Object>,
        delay_ms: u32,
        owner: HostTimerOwner,
        extra_args: Vec<v8::Global<v8::Value>>,
    ) -> u32 {
        self.timeouts.queue_window_timer_callback_interval(
            scope,
            callback,
            target_receiver,
            delay_ms,
            owner,
            extra_args,
        )
    }

    pub(crate) fn queue_window_animation_frame_callback<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        callback: moli_webidl_callback::WebIdlCallbackFunction,
        target_receiver: v8::Local<'s, v8::Object>,
        timestamp: f64,
        delay_ms: u32,
        owner: HostTimerOwner,
    ) -> u32 {
        self.timeouts.queue_window_animation_frame_callback(
            scope,
            callback,
            target_receiver,
            timestamp,
            delay_ms,
            owner,
        )
    }

    pub(crate) fn queue_window_idle_callback<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        callback: moli_webidl_callback::WebIdlCallbackFunction,
        target_receiver: v8::Local<'s, v8::Object>,
        timeout_deadline_ms: f64,
        delay_ms: u32,
        owner: HostTimerOwner,
    ) -> u32 {
        self.timeouts.queue_window_idle_callback(
            scope,
            callback,
            target_receiver,
            timeout_deadline_ms,
            delay_ms,
            owner,
        )
    }

    pub(crate) fn queue_window_geolocation_callback<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        callback: moli_webidl_callback::WebIdlCallbackFunction,
        geolocation: v8::Local<'s, v8::Object>,
        result: v8::Global<v8::Value>,
        owner: HostTimerOwner,
        watch_id: Option<i32>,
    ) -> u32 {
        self.timeouts.queue_window_geolocation_callback(
            scope,
            callback,
            geolocation,
            result,
            owner,
            watch_id,
        )
    }

    pub(crate) fn queue_source_timeout_with_receiver<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        context: v8::Local<'s, v8::Context>,
        receiver: v8::Local<'s, v8::Object>,
        source: String,
        provenance: CompiledStringProvenance,
        delay_ms: u32,
        owner: HostTimerOwner,
        extra_args: Vec<v8::Global<v8::Value>>,
    ) -> u32 {
        self.timeouts.queue_source_once_with_receiver(
            scope, context, receiver, source, provenance, delay_ms, owner, extra_args,
        )
    }

    pub(crate) fn queue_source_interval_with_receiver<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        context: v8::Local<'s, v8::Context>,
        receiver: v8::Local<'s, v8::Object>,
        source: String,
        provenance: CompiledStringProvenance,
        delay_ms: u32,
        owner: HostTimerOwner,
        extra_args: Vec<v8::Global<v8::Value>>,
    ) -> u32 {
        self.timeouts.queue_source_interval_with_receiver(
            scope, context, receiver, source, provenance, delay_ms, owner, extra_args,
        )
    }

    pub(crate) fn queue_resource_timing_buffer_full_task<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        context: v8::Local<'s, v8::Context>,
        performance: v8::Local<'s, v8::Object>,
        buffer_id: crate::native_bridge::ResourceTimingBufferId,
    ) -> u32 {
        self.timeouts
            .queue_resource_timing_buffer_full(scope, context, performance, buffer_id)
    }

    pub(crate) fn cancel_timer(&mut self, id: u32) {
        self.timeouts.cancel(id);
    }

    pub(crate) fn cancel_window_timer_for_receiver<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        receiver: v8::Local<'s, v8::Object>,
        id: u32,
    ) -> bool {
        self.timeouts
            .cancel_window_timer_for_receiver(scope, receiver, id)
    }

    pub(crate) fn cancel_geolocation_watch<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        geolocation: v8::Local<'s, v8::Object>,
        watch_id: i32,
    ) -> bool {
        self.timeouts
            .cancel_geolocation_watch(scope, geolocation, watch_id)
    }

    pub(crate) fn cancel_window_execution_context_timers(
        &mut self,
        owner: crate::native_bridge::WindowExecutionContextOwner,
    ) -> usize {
        self.timeouts.cancel_window_execution_context_timers(owner)
    }

    pub(crate) fn cancel_timers_for_context_token(
        &mut self,
        context_token: crate::native_bridge::RuntimeObservableContextToken,
    ) -> usize {
        self.timeouts.cancel_timers_for_context_token(context_token)
    }

    /// 返回当前Realm用户timer快照；参数为Realm标识，无错误，不暴露回调或内部指针。
    pub(crate) fn controlled_timer_list(&self, realm: crate::native_bridge::RuntimeObservableContextToken) -> Vec<crate::host::TimerControlSnapshot> { self.timeouts.control_list(realm) }
    /// 控制当前Realm用户timer；id为空表示全部，返回改变数，无错误，不触及内部生命周期。
    pub(crate) fn control_user_timers(&mut self, realm: crate::native_bridge::RuntimeObservableContextToken, id: Option<u32>, action: crate::host::TimerControlAction) -> usize { self.timeouts.control_timers(realm,id,action) }
    /// 原生推进使用逻辑期限；无参数，返回可选期限，无错误，不能用于真实sleep。
    pub(crate) fn logical_next_timeout_deadline(&self) -> Option<std::time::Instant> { self.timeouts.logical_next_deadline() }
    /// 仅跳过本Page所有Window的到期用户timer；through为跳读终点，返回丢弃轮数，计数失败不修改；Worker和input来源不参与。
    pub(crate) fn skip_window_timers_until(&mut self,through:std::time::Instant)->Result<u64,&'static str>{self.timeouts.skip_user_until(through)}

    pub(crate) fn run_next_timeout_body(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        selection: crate::page_task_queue::RendererPageTimerSelection,
    ) -> HostTimeoutRunResult {
        self.timeouts.run_next_body(scope, selection)
    }

    #[cfg(test)]
    pub(crate) fn has_ready_timeout(&self) -> bool {
        self.timeouts.has_ready_timer()
    }

    pub(crate) fn next_ready_timeout_deadline(
        &self,
        selection: crate::page_task_queue::RendererPageTimerSelection,
    ) -> Option<std::time::Instant> {
        self.timeouts.next_ready_timer_deadline(selection)
    }

    pub(crate) fn ms_to_next_timeout(&self) -> Option<u64> {
        self.timeouts.ms_to_next()
    }

    pub(crate) fn next_timeout_deadline(&self) -> Option<std::time::Instant> {
        self.timeouts.next_deadline()
    }

    pub(crate) fn event_listener_callback_ids(
        &self,
        target: EventTargetHandle,
        event_type: &str,
        capture: bool,
    ) -> Vec<crate::native_bridge::EventCallbackId> {
        self.events
            .listener_callback_ids(target, event_type, capture)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn inspector_event_listener_snapshots(
        &self,
        target: EventTargetHandle,
    ) -> Vec<crate::host::EventListenerInspectorSnapshot> {
        self.events.inspector_listener_snapshots(target)
    }

    pub(crate) fn insert_event_listener(
        &mut self,
        target: EventTargetHandle,
        event_type: &str,
        registration: crate::host::EventListenerRegistration,
    ) {
        self.events
            .insert_listener(target, event_type, registration);
    }

    pub(crate) fn remove_event_listener_by_id(
        &mut self,
        target: EventTargetHandle,
        event_type: &str,
        callback_id: crate::native_bridge::EventCallbackId,
        capture: bool,
    ) -> bool {
        self.events
            .remove_listener_by_id(target, event_type, callback_id, capture)
    }

    pub(crate) fn remove_event_callback_registrations(
        &mut self,
        retired: &std::collections::HashSet<crate::native_bridge::EventCallbackId>,
    ) {
        self.events.remove_callback_registrations(retired);
    }

    pub(crate) fn set_event_handler_property(
        &mut self,
        target: EventTargetHandle,
        event_type: &str,
        callback_id: Option<crate::native_bridge::EventCallbackId>,
    ) -> Option<crate::native_bridge::EventCallbackId> {
        self.events
            .set_event_handler_property(target, event_type, callback_id)
    }

    pub(crate) fn clear_event_handler_property(
        &mut self,
        target: EventTargetHandle,
        event_type: &str,
    ) -> Option<crate::native_bridge::EventCallbackId> {
        self.events.clear_event_handler_property(target, event_type)
    }

    pub(crate) fn mark_event_handler_attribute(&mut self, target: EventTargetHandle, event_type: &str) -> Option<crate::native_bridge::EventCallbackId> {
        self.events.mark_event_handler_attribute(target, event_type)
    }

    pub(crate) fn mark_window_handler_body(&mut self, body: DomHandle, event_type: &str) -> Option<crate::native_bridge::EventCallbackId> {
        self.events.mark_window_handler_body(body, event_type)
    }

    pub(crate) fn window_handler_body(&self, event_type: &str) -> Option<DomHandle> {
        self.events.window_handler_body(event_type)
    }

    pub(crate) fn begin_event_handler_compilation(&mut self, target: EventTargetHandle, event_type: &str) -> Option<u64> {
        self.events.begin_event_handler_compilation(target, event_type)
    }

    pub(crate) fn restore_event_handler_position(&mut self, target: EventTargetHandle, event_type: &str, position: Option<u64>) {
        self.events.restore_event_handler_position(target, event_type, position);
    }

    /// body 或 frameset 上转给窗口的 `on*` 内容属性变化时，同步窗口的处理函数。
    pub(crate) fn sync_body_window_event_content_attribute(
        &mut self,
        handle: DomHandle,
        name: &str,
        namespace: Option<&str>,
        present: bool,
    ) -> Option<crate::native_bridge::EventCallbackId> {
        if namespace.is_some() || !name.get(..2).is_some_and(|prefix| prefix.eq_ignore_ascii_case("on")) {
            return None;
        }
        let name = name.to_ascii_lowercase();
        let event_type = name.strip_prefix("on").filter(|event_type| crate::native_bridge::element::is_window_reflecting_body_event(event_type))?;
        // 与 Chrome 一致：只看元素类型和所属文档，没接入文档的 body 也会设置窗口的处理函数。
        let dom = self.dom_host();
        if !(dom.is_html_element_named(handle, "body") || dom.is_html_element_named(handle, "frameset")) || dom.owner_document_handle(handle) != Some(self.document_handle()) {
            return None;
        }
        if present {
            self.mark_window_handler_body(handle, event_type)
        } else {
            self.set_event_handler_property(EventTargetHandle::Window, event_type, None)
        }
    }

    pub(crate) fn event_handler_property_callback_id(
        &self,
        target: EventTargetHandle,
        event_type: &str,
    ) -> Option<Option<crate::native_bridge::EventCallbackId>> {
        self.events
            .event_handler_property_callback_id(target, event_type)
    }

    pub(crate) fn has_event_listener(&self, target: EventTargetHandle, event_type: &str) -> bool {
        self.events.has_listener(target, event_type)
    }

    pub(crate) fn dispatch_document_event(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        event_type: &str,
    ) -> std::result::Result<(), String> {
        let (bubbles, cancelable) = host_event_defaults(event_type);
        let document_handle = self.document_handle();
        let document_target = EventTargetHandle::Node(document_handle);
        // `DOMContentLoaded` and similar document-scoped lifecycle events are observable from
        // both `document.addEventListener(...)` and `window.addEventListener(...)`.
        //
        // The older `dispatch_host_event(...)` helper only dispatches against a single concrete
        // target and does not walk the document -> window propagation path. That was good enough
        // for host-only events like `load` on `window`, but it is incorrect for document events:
        // `window.addEventListener('DOMContentLoaded', ...)` would never fire even though the
        // event defaults say it bubbles.
        //
        // Here we intentionally build a real propagation path rooted at `document`, create a host
        // event whose original target is also `document`, and then route it through the same
        // public-event dispatch path used for DOM events. That keeps `event.target === document`
        // while still letting the listener bubble up to `window`.
        let propagation_path = self.build_propagation_path(document_target, false);
        let document_value = event_target_value(scope, host_ptr, document_target)?;
        let event = create_host_event(
            scope,
            event_type,
            document_value,
            document_value,
            bubbles,
            cancelable,
        )?;
        dispatch_public_event_with_original_target(
            &mut self.events,
            scope,
            host_ptr,
            document_target,
            document_target,
            &propagation_path,
            event,
        )
        .map(|_| ())
    }

    pub(crate) fn dispatch_public_event<'s, 'i>(
        &mut self,
        scope: &mut v8::PinScope<'s, 'i>,
        host_ptr: *mut JsContextHost,
        dispatch_target: EventTargetHandle,
        event: v8::Local<'s, v8::Object>,
    ) -> std::result::Result<PublicEventDispatchResult, String> {
        let event_type = public_event_type(scope, event);
        let composed = crate::context_bootstrap::event_backing(scope, event)
            .get(scope, v8str(scope, "composed").into())
            .is_some_and(|value| value.boolean_value(scope));
        let mut path = if let Some(source_target) =
            source_target_for_reference_event(scope, host_ptr, event)
        {
            self.build_source_scoped_propagation_path(dispatch_target, source_target)
        } else {
            self.build_propagation_path(dispatch_target, composed)
        };
        self.append_child_document_window_to_path(scope, host_ptr, &mut path);
        trim_window_from_subresource_load_path(dispatch_target, event_type.as_deref(), &mut path);
        dispatch_public_event(
            &mut self.events,
            scope,
            host_ptr,
            dispatch_target,
            &path,
            event,
        )
    }

    pub(crate) fn dispatch_public_event_with_original_target<'s, 'i>(
        &mut self,
        scope: &mut v8::PinScope<'s, 'i>,
        host_ptr: *mut JsContextHost,
        dispatch_target: EventTargetHandle,
        original_target: EventTargetHandle,
        event: v8::Local<'s, v8::Object>,
    ) -> std::result::Result<PublicEventDispatchResult, String> {
        let event_type = public_event_type(scope, event);
        let composed = crate::context_bootstrap::event_backing(scope, event)
            .get(scope, v8str(scope, "composed").into())
            .is_some_and(|value| value.boolean_value(scope));
        let mut path = self.build_propagation_path(dispatch_target, composed);
        self.append_child_document_window_to_path(scope, host_ptr, &mut path);
        trim_window_from_subresource_load_path(dispatch_target, event_type.as_deref(), &mut path);
        dispatch_public_event_with_original_target(
            &mut self.events,
            scope,
            host_ptr,
            dispatch_target,
            original_target,
            &path,
            event,
        )
    }

    /// 依据目标和 composed 标志构建从目标到最远祖先的路径。路径可能在 ShadowRoot 结束，无异常。
    pub(crate) fn build_propagation_path(
        &self,
        target: EventTargetHandle,
        composed: bool,
    ) -> Vec<EventTargetHandle> {
        let mut path = vec![target];
        if let EventTargetHandle::Node(mut current) = target {
            // 分配到 slot 不改变原目标的节点树，只有原 ShadowRoot 能挡住非 composed 事件。
            let original_shadow_root = if composed {
                None
            } else {
                self.dom_host.containing_shadow_root(current)
            };
            loop {
                if let Some(slot) = self.dom_host.assigned_slot_for_node(current) {
                    path.push(EventTargetHandle::Node(slot));
                    current = slot;
                    continue;
                }
                if let Some(parent) = self.parent_node(current) {
                    path.push(EventTargetHandle::Node(parent));
                    current = parent;
                    continue;
                }
                if self.dom_host.is_shadow_root(current) {
                    if original_shadow_root == Some(current) {
                        break;
                    }
                    let Some(host) = self.dom_host.shadow_root_host(current) else {
                        break;
                    };
                    path.push(EventTargetHandle::Node(host));
                    current = host;
                    continue;
                }
                break;
            }
        }
        let ended_at_shadow_root = matches!(
            path.last(),
            Some(EventTargetHandle::Node(handle)) if self.dom_host.is_shadow_root(*handle)
        );
        let ended_at_connected_tree = matches!(
            path.last(),
            Some(EventTargetHandle::Node(handle)) if self.dom_host.is_connected(*handle)
        );
        if !target.is_window() && !ended_at_shadow_root && ended_at_connected_tree {
            path.push(EventTargetHandle::Window);
        }
        path
    }

    fn append_child_document_window_to_path(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        path: &mut Vec<EventTargetHandle>,
    ) {
        if path
            .iter()
            .any(|target| matches!(target, EventTargetHandle::ChildWindow(_)))
        {
            return;
        }
        let trailing_main_window = path.last() == Some(&EventTargetHandle::Window);
        let document_target = if trailing_main_window {
            path.get(path.len().saturating_sub(2)).copied()
        } else {
            path.last().copied()
        };
        let Some(EventTargetHandle::Node(document_handle)) = document_target else {
            return;
        };
        if !self
            .dom_host()
            .node(document_handle)
            .is_some_and(moli_dom::native::Node::is_document)
        {
            return;
        }
        let host = unsafe { &*host_ptr };
        if let Some(child_handle) =
            host.child_browsing_context_handle_by_document_handle(scope, document_handle)
            && let Some(target) = host.current_child_window_event_target(child_handle)
        {
            if trailing_main_window {
                path.pop();
            }
            path.push(EventTargetHandle::ChildWindow(target));
        }
    }

    fn build_source_scoped_propagation_path(
        &self,
        target: EventTargetHandle,
        source: EventTargetHandle,
    ) -> Vec<EventTargetHandle> {
        let full_path = self.build_propagation_path(target, true);
        let (EventTargetHandle::Node(target_handle), EventTargetHandle::Node(source_handle)) =
            (target, source)
        else {
            return full_path;
        };
        let Some(source_root) = self.dom_host.root_node_handle(source_handle) else {
            return full_path;
        };
        let source_root_is_shadow = self.dom_host.is_shadow_root(source_root);
        let source_root_is_document = source_root == self.document_handle();
        let mut filtered = Vec::new();
        for entry in full_path {
            let include = match entry {
                EventTargetHandle::Window | EventTargetHandle::ChildWindow(_) => {
                    source_root_is_document
                }
                EventTargetHandle::Node(handle) => {
                    self.dom_host.root_node_handle(handle) == Some(source_root)
                        || self.flat_tree_contains_for_event_path(handle, target_handle)
                }
            };
            if include {
                filtered.push(entry);
            }
            if source_root_is_shadow && entry == EventTargetHandle::Node(source_root) {
                break;
            }
        }
        if filtered.is_empty() {
            self.build_propagation_path(target, false)
        } else {
            filtered
        }
    }

    fn flat_tree_contains_for_event_path(&self, root: NativeNodeId, target: NativeNodeId) -> bool {
        let mut stack = vec![root];
        let mut visited = Vec::new();
        while let Some(handle) = stack.pop() {
            if handle == target {
                return true;
            }
            if visited.contains(&handle) {
                continue;
            }
            visited.push(handle);
            if self.dom_host.is_html_element_named(handle, "slot")
                && self.dom_host.containing_shadow_root(handle).is_some()
            {
                stack.extend(
                    self.dom_host
                        .assigned_nodes_for_slot_with_options(handle, true)
                        .into_iter()
                        .rev(),
                );
                continue;
            }
            let mut child = self.dom_host.first_child(handle);
            while let Some(child_handle) = child {
                stack.push(child_handle);
                child = self.dom_host.next_sibling(child_handle);
            }
        }
        false
    }
}

fn public_event_type(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
) -> Option<String> {
    crate::context_bootstrap::event_attribute(scope, event, "type")
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

fn trim_window_from_subresource_load_path(
    dispatch_target: EventTargetHandle,
    event_type: Option<&str>,
    path: &mut Vec<EventTargetHandle>,
) {
    // Chromium keeps element/resource `load` events off Window even for capture
    // listeners. The document/window lifecycle load is dispatched with Window
    // as the concrete target and must keep its Window target path.
    if event_type != Some("load") || dispatch_target.is_window() {
        return;
    }
    if path.last().is_some_and(|target| target.is_window()) {
        path.pop();
    }
}

fn source_target_for_reference_event(
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    event: v8::Local<'_, v8::Object>,
) -> Option<EventTargetHandle> {
    let event_type = public_event_type(scope, event)?;
    let source = match event_type.as_str() {
        "beforetoggle" | "command" | "interest" | "loseinterest" | "toggle" => {
            crate::context_bootstrap::event_attribute(scope, event, "source")?
        }
        "submit" => crate::context_bootstrap::submit_event_submitter_value(scope, event)?,
        _ => return None,
    };
    if source.is_null_or_undefined() || !source.is_object() {
        return None;
    }
    let object = v8::Local::<v8::Object>::try_from(source).ok()?;
    let (runtime_ptr, handle) =
        crate::native_bridge::node_runtime_and_handle_from_object(scope, object).ok()?;
    (runtime_ptr == host_ptr).then_some(EventTargetHandle::Node(handle))
}
