use super::{
    JsContextHost, OwnerDispatchScope, child_frame_runtime::WINDOW_EVENT_HANDLER_PROPERTIES,
};
use crate::{
    document_runtime::DomHandle,
    document_runtime::EventTargetHandle,
    frame_owner_model::{FrameDocumentTaskOwner, LocalWindowId},
    host::{
        ChildWindowEventTarget, DispatchStatus, create_host_event, event_dispatch_status,
        invoke_prepared_event_callback,
    },
    native_bridge::{
        ACTIVE_CHILD_WINDOW_HANDLE_SLOT, EventCallbackId, PreparedEventCallback,
    },
    util::{get_private_value, set_private_value, v8str},
};
use std::{collections::HashSet, convert::TryFrom};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChildWindowEventRegistrationKind {
    EventListener,
    EventHandlerProperty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChildWindowEventRegistrationId(u64);

pub(super) struct ChildWindowEventListenerEntry {
    registration_id: ChildWindowEventRegistrationId,
    callback_id: EventCallbackId,
    registration_kind: ChildWindowEventRegistrationKind,
    local_window_id: Option<LocalWindowId>,
    capture: bool,
    once: bool,
}

struct ChildWindowEventListenerSnapshot {
    callback_id: EventCallbackId,
    registration_kind: ChildWindowEventRegistrationKind,
    local_window_id: Option<LocalWindowId>,
    once: bool,
}

#[derive(Clone, Copy)]
struct ChildWindowEventDispatchSlot {
    registration_id: ChildWindowEventRegistrationId,
}

struct ReadyChildWindowEventListenerInvocation {
    registration_id: ChildWindowEventRegistrationId,
    registration_kind: ChildWindowEventRegistrationKind,
    once: bool,
    target: ChildWindowEventTarget,
    callback: PreparedEventCallback,
    /// 存着不可调用对象的处理函数属性。
    inert: bool,
}

impl JsContextHost {
    fn child_window_event_requires_runtime_dispatch(
        &self,
        handle: DomHandle,
        event_type: &str,
    ) -> bool {
        if self.child_window_proxy_records.has_live_window(handle)
            || self
                .child_window_event_listeners
                .get(&handle)
                .and_then(|listeners| listeners.get(event_type))
                .is_some_and(|listeners| !listeners.is_empty())
        {
            return true;
        }
        self.child_body_event_attribute(handle, event_type).is_some()
    }

    /// 子框架 body 或 frameset 上转给窗口的 `on*` 内容属性：元素与非空源码。
    fn child_body_event_attribute(&self, handle: DomHandle, event_type: &str) -> Option<(DomHandle, String)> {
        if !matches!(event_type, "load" | "error") && !crate::native_bridge::element::is_window_reflecting_body_event(event_type) {
            return None;
        }
        let document = self.child_browsing_context_document_handle(handle)?;
        let body = self.dom_host().document_body_handle_for_document(document)?;
        let source = self.dom_host().get_attribute(body, &format!("on{event_type}")).filter(|source| !source.is_empty())?;
        Some((body, source.to_string()))
    }

    /// 子框架窗口还没有处理函数时，编译 body 上对应的内容属性并登记；每次改写内容属性后只编译一次。
    pub(crate) fn install_child_body_attribute_handler(&mut self, scope: &mut v8::PinScope<'_, '_>, handle: DomHandle, event_type: &str) {
        let key = (handle, event_type.to_owned());
        if self.child_body_handlers_resolved.contains(&key) {
            return;
        }
        let Some((body, source)) = self.child_body_event_attribute(handle, event_type) else { return };
        self.child_body_handlers_resolved.insert(key);
        let Ok(context) = self.ensure_prebootstrapped_child_default_context(scope, handle) else { return };
        let scope = &mut v8::ContextScope::new(scope, context);
        let host_ptr: *mut JsContextHost = self;
        let Some(handler) = crate::native_bridge::element::compile_body_window_event_handler(scope, host_ptr, body, event_type, &source) else { return };
        self.set_child_window_event_handler_property(scope, handle, &format!("on{event_type}"), Some(handler.into()), context);
    }

    /// 子框架窗口的 `on*` 处理函数，包含 body 内容属性提供的。
    pub(crate) fn child_window_handler_value<'s>(&mut self, scope: &mut v8::PinScope<'s, '_>, handle: DomHandle, handler_name: &str) -> Option<v8::Local<'s, v8::Value>> {
        if let Some(event_type) = child_window_event_type_from_handler_name(handler_name) {
            self.install_child_body_attribute_handler(scope, handle, event_type);
        }
        self.child_window_event_handler_property_value(scope, handle, handler_name)
    }

    /// body 的内容属性新增、改写或移除后调用：丢弃旧处理函数，下次用到时重新编译。
    pub(crate) fn reset_child_body_attribute_handler(&mut self, handle: DomHandle, event_type: &str) {
        self.child_body_handlers_resolved.remove(&(handle, event_type.to_owned()));
        if let Some(callback_id) = self.remove_child_window_event_handler_property(handle, event_type) {
            self.release_event_callback(callback_id);
        }
    }

    fn allocate_child_window_event_registration_id(&mut self) -> ChildWindowEventRegistrationId {
        self.next_child_window_event_registration_id = self
            .next_child_window_event_registration_id
            .checked_add(1)
            .expect("child window event registration id overflow");
        ChildWindowEventRegistrationId(self.next_child_window_event_registration_id)
    }

    pub(in crate::native_bridge::context_host) fn clear_child_window_document_event_state(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
    ) {
        if let Some(window) = self.child_window_proxy_records.live_window(scope, handle) {
            let null = v8::null(scope).into();
            for name in WINDOW_EVENT_HANDLER_PROPERTIES {
                let _ = window.set(scope, v8str(scope, name).into(), null);
            }
        }
        self.clear_child_window_event_listeners(handle);
    }

    pub(crate) fn child_window_event_listener_callback_ids(
        &self,
        handle: DomHandle,
        event_type: &str,
        capture: bool,
    ) -> Vec<EventCallbackId> {
        self.child_window_event_listeners
            .get(&handle)
            .and_then(|target_map| target_map.get(event_type))
            .into_iter()
            .flatten()
            .filter(|entry| {
                entry.registration_kind == ChildWindowEventRegistrationKind::EventListener
                    && entry.capture == capture
            })
            .map(|entry| entry.callback_id)
            .collect()
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn child_window_inspector_listener_snapshots(
        &self,
        target: ChildWindowEventTarget,
    ) -> Vec<crate::host::EventListenerInspectorSnapshot> {
        if !self.child_window_event_target_is_current(target) {
            return Vec::new();
        }
        self.child_window_event_listeners
            .get(&target.child_handle())
            .into_iter()
            .flat_map(|target_map| target_map.iter())
            .flat_map(|(event_type, entries)| {
                entries
                    .iter()
                    .filter(|entry| entry.local_window_id == Some(target.owner().local_window_id))
                    .map(|entry| crate::host::EventListenerInspectorSnapshot {
                        registration_id: entry.registration_id.0,
                        event_type: event_type.clone(),
                        callback_id: entry.callback_id,
                        capture: entry.capture,
                        once: entry.once,
                        passive: false,
                    })
            })
            .collect()
    }

    pub(crate) fn insert_child_window_event_listener(
        &mut self,
        target: ChildWindowEventTarget,
        event_type: &str,
        callback_id: EventCallbackId,
        capture: bool,
        once: bool,
    ) {
        let registration_id = self.allocate_child_window_event_registration_id();
        self.child_window_event_listeners
            .entry(target.child_handle())
            .or_default()
            .entry(event_type.to_owned())
            .or_default()
            .push(ChildWindowEventListenerEntry {
                registration_id,
                callback_id,
                registration_kind: ChildWindowEventRegistrationKind::EventListener,
                local_window_id: Some(target.owner().local_window_id),
                capture,
                once,
            });
    }

    pub(crate) fn set_child_window_event_handler_property<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
        handler_name: &str,
        handler: Option<v8::Local<'s, v8::Object>>,
        callback_relevant_context: v8::Local<'s, v8::Context>,
    ) {
        let Some(event_type) = child_window_event_type_from_handler_name(handler_name) else {
            return;
        };
        // 显式设置过之后，body 上的内容属性不再提供处理函数。
        self.child_body_handlers_resolved.insert((handle, event_type.to_owned()));
        let Some(handler) = handler else {
            if let Some(callback_id) =
                self.remove_child_window_event_handler_property(handle, event_type)
            {
                self.release_event_callback(callback_id);
            }
            return;
        };
        let owner = self.frame_owner_current_child_snapshot(handle);
        let local_window_id = owner.as_ref().map(|owner| owner.local_window_id);
        let incumbent_context = scope
            .get_incumbent_context()
            .unwrap_or_else(|| scope.get_current_context());
        let callback_id = self.register_event_callback(
            scope,
            handler,
            callback_relevant_context,
            incumbent_context,
        );
        let previous_callback_id = self
            .child_window_event_listeners
            .get_mut(&handle)
            .and_then(|target_map| target_map.get_mut(event_type))
            .and_then(|entries| {
                entries.iter_mut().find(|entry| {
                    entry.registration_kind
                        == ChildWindowEventRegistrationKind::EventHandlerProperty
                })
            })
            .map(|entry| {
                let previous_callback_id = entry.callback_id;
                entry.callback_id = callback_id;
                entry.local_window_id = local_window_id;
                previous_callback_id
            });
        if let Some(previous_callback_id) = previous_callback_id {
            self.release_event_callback(previous_callback_id);
            return;
        }
        let registration_id = self.allocate_child_window_event_registration_id();
        self.child_window_event_listeners
            .entry(handle)
            .or_default()
            .entry(event_type.to_owned())
            .or_default()
            .push(ChildWindowEventListenerEntry {
                registration_id,
                callback_id,
                registration_kind: ChildWindowEventRegistrationKind::EventHandlerProperty,
                local_window_id,
                capture: false,
                once: false,
            });
    }

    pub(crate) fn child_window_event_handler_property_value<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
        handler_name: &str,
    ) -> Option<v8::Local<'s, v8::Value>> {
        let event_type = child_window_event_type_from_handler_name(handler_name)?;
        self.child_window_event_listeners
            .get(&handle)
            .and_then(|target_map| target_map.get(event_type))
            .and_then(|entries| {
                entries.iter().find_map(|entry| {
                    (entry.registration_kind
                        == ChildWindowEventRegistrationKind::EventHandlerProperty)
                        .then(|| self.event_callback_value(scope, entry.callback_id))
                        .flatten()
                })
            })
    }

    fn remove_child_window_event_handler_property(
        &mut self,
        handle: DomHandle,
        event_type: &str,
    ) -> Option<EventCallbackId> {
        let target_map = self.child_window_event_listeners.get_mut(&handle)?;
        let entries = target_map.get_mut(event_type)?;
        let callback_id = entries
            .iter()
            .find(|entry| {
                entry.registration_kind == ChildWindowEventRegistrationKind::EventHandlerProperty
            })
            .map(|entry| entry.callback_id);
        entries.retain(|entry| {
            entry.registration_kind != ChildWindowEventRegistrationKind::EventHandlerProperty
        });
        if entries.is_empty() {
            target_map.shift_remove(event_type);
        }
        if target_map.is_empty() {
            self.child_window_event_listeners.remove(&handle);
        }
        callback_id
    }

    pub(crate) fn current_child_window_event_target(
        &self,
        child_handle: DomHandle,
    ) -> Option<ChildWindowEventTarget> {
        let owner = self.frame_owner_current_child_snapshot(child_handle)?;
        Some(ChildWindowEventTarget::new(
            child_handle,
            FrameDocumentTaskOwner::new(
                owner.scheduler_lane_id,
                owner.local_window_id,
                owner.document_id,
            ),
        ))
    }

    pub(crate) fn child_window_event_target_is_current(
        &self,
        target: ChildWindowEventTarget,
    ) -> bool {
        self.frame_owner_store
            .child_document_task_owner_is_current(target.child_handle(), target.owner())
    }

    pub(crate) fn child_window_event_target_wrapper<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        target: ChildWindowEventTarget,
    ) -> Option<v8::Local<'s, v8::Object>> {
        if !self.child_window_event_target_is_current(target) {
            return None;
        }
        let current_context = scope.get_current_context();
        let current_global = current_context.global(scope);
        if self
            .window_execution_context_identity_for_v8_context(scope, current_context)
            .is_some_and(|identity| {
                identity.owner()
                    == crate::native_bridge::WindowExecutionContextOwner::Frame(
                        target.owner().local_window_id,
                    )
                    && identity.dispatch_scope()
                        == crate::native_bridge::OwnerDispatchScope::Child(target.child_handle())
            })
        {
            return Some(current_global);
        }
        self.child_browsing_context_window_wrapper(scope, target.child_handle())
    }

    pub(crate) fn dispatch_child_document_event_for_owner<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        child_handle: DomHandle,
        owner: FrameDocumentTaskOwner,
        document: v8::Local<'s, v8::Object>,
        event_type: &str,
        bubbles: bool,
        cancelable: bool,
    ) -> bool {
        let Some(snapshot) = self.frame_owner_current_child_snapshot(child_handle) else {
            return false;
        };
        if snapshot.scheduler_lane_id != owner.scheduler_lane_id
            || snapshot.local_window_id != owner.local_window_id
            || snapshot.document_id != owner.document_id
            || self.child_browsing_context_document_handle(child_handle)
                != Some(snapshot.document_handle)
        {
            return false;
        }
        let Ok(event) = create_host_event(
            scope,
            event_type,
            document.into(),
            document.into(),
            bubbles,
            cancelable,
        ) else {
            return false;
        };
        let host_ptr = self as *mut JsContextHost;
        self.dispatch_public_event(
            scope,
            host_ptr,
            EventTargetHandle::Node(snapshot.document_handle),
            event,
        )
        .is_ok()
    }

    pub(crate) fn call_child_window_event_path_listeners<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        target: ChildWindowEventTarget,
        event_type: &str,
        event: v8::Local<'s, v8::Object>,
        capture_only: bool,
        at_target: bool,
    ) -> DispatchStatus {
        if !self.child_window_event_target_is_current(target) {
            return DispatchStatus::StopPropagation;
        }
        let Some(_window) = self.child_window_event_target_wrapper(scope, target) else {
            return DispatchStatus::StopPropagation;
        };
        if at_target && !capture_only {
            return DispatchStatus::Continue;
        }
        if !capture_only {
            self.install_child_body_attribute_handler(scope, target.child_handle(), event_type);
        }
        let registration_kind =
            (!at_target && capture_only).then_some(ChildWindowEventRegistrationKind::EventListener);
        let capture = (!at_target).then_some(capture_only);
        let dispatch_slots = self.child_window_event_dispatch_slots(
            target.child_handle(),
            event_type,
            registration_kind,
            capture,
        );
        if dispatch_slots.is_empty() {
            return DispatchStatus::Continue;
        }

        let previous_active_child_window =
            enter_child_window_event_dispatch(scope, target.child_handle());
        self.push_child_subresource_request_scope(target.child_handle());
        let mut status = DispatchStatus::Continue;
        for slot in dispatch_slots {
            let Some(ready) = self.prepare_child_window_event_listener_invocation(
                scope,
                target.child_handle(),
                event_type,
                slot,
            ) else {
                if let Some(callback_id) = self.remove_child_window_event_registration_by_id(
                    target.child_handle(),
                    event_type,
                    slot.registration_id,
                ) {
                    self.unregister_abort_target_listener(callback_id);
                    self.release_event_callback(callback_id);
                }
                continue;
            };
            if ready.once
                && let Some(callback_id) = self.remove_child_window_event_registration_by_id(
                    target.child_handle(),
                    event_type,
                    ready.registration_id,
                )
            {
                self.unregister_abort_target_listener(callback_id);
                self.release_event_callback(callback_id);
            }
            let registration_kind = ready.registration_kind;
            let (invoked, returned) =
                self.invoke_ready_child_window_event_listener(scope, ready, event_type, event);
            if registration_kind == ChildWindowEventRegistrationKind::EventHandlerProperty {
                apply_child_window_event_handler_return(scope, event_type, event, returned);
            }
            let callback_status = event_dispatch_status(scope, event);
            if !invoked || !self.child_window_event_target_is_current(target) {
                status = DispatchStatus::StopPropagation;
                break;
            }
            if callback_status == DispatchStatus::StopImmediate {
                status = DispatchStatus::StopImmediate;
                break;
            }
            if callback_status == DispatchStatus::StopPropagation {
                status = DispatchStatus::StopPropagation;
            }
        }
        self.pop_child_subresource_request_scope();
        restore_child_window_event_dispatch(scope, previous_active_child_window);
        status
    }

    pub(crate) fn dispatch_child_window_event<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
        event_type: &str,
        event: v8::Local<'s, v8::Object>,
    ) {
        if !self.child_window_event_requires_runtime_dispatch(handle, event_type) {
            return;
        }
        let Some(window) = self.child_browsing_context_window_wrapper(scope, handle) else {
            return;
        };
        let Some(dispatch_target) = self.current_child_window_event_target(handle) else {
            return;
        };
        let previous_active_child_window = enter_child_window_event_dispatch(scope, handle);
        self.push_child_subresource_request_scope(handle);
        let target = if event_type == "unload" {
            self.child_browsing_context_document_wrapper(scope, handle)
                .map(Into::into)
                .unwrap_or_else(|| window.into())
        } else {
            window.into()
        };
        let _ = crate::context_bootstrap::event_backing(scope, event).set(
            scope,
            v8str(scope, "target").into(),
            target,
        );
        let _ = crate::context_bootstrap::event_backing(scope, event).set(
            scope,
            v8str(scope, "currentTarget").into(),
            window.into(),
        );

        self.install_child_body_attribute_handler(scope, handle, event_type);
        let dispatch_slots = self.child_window_event_dispatch_slots(handle, event_type, None, None);
        for slot in dispatch_slots {
            let Some(ready) = self
                .prepare_child_window_event_listener_invocation(scope, handle, event_type, slot)
            else {
                if let Some(callback_id) = self.remove_child_window_event_registration_by_id(
                    handle,
                    event_type,
                    slot.registration_id,
                ) {
                    self.unregister_abort_target_listener(callback_id);
                    self.release_event_callback(callback_id);
                }
                continue;
            };
            if ready.once
                && let Some(callback_id) = self.remove_child_window_event_registration_by_id(
                    handle,
                    event_type,
                    ready.registration_id,
                )
            {
                self.unregister_abort_target_listener(callback_id);
                self.release_event_callback(callback_id);
            }
            let registration_kind = ready.registration_kind;
            let (invoked, returned) =
                self.invoke_ready_child_window_event_listener(scope, ready, event_type, event);
            if registration_kind == ChildWindowEventRegistrationKind::EventHandlerProperty {
                apply_child_window_event_handler_return(scope, event_type, event, returned);
            }
            let status = event_dispatch_status(scope, event);
            if !invoked
                || !self.child_window_event_target_is_current(dispatch_target)
                || status == DispatchStatus::StopImmediate
            {
                break;
            }
        }
        self.pop_child_subresource_request_scope();
        restore_child_window_event_dispatch(scope, previous_active_child_window);
    }

    fn child_window_event_dispatch_slots(
        &self,
        handle: DomHandle,
        event_type: &str,
        registration_kind: Option<ChildWindowEventRegistrationKind>,
        capture: Option<bool>,
    ) -> Vec<ChildWindowEventDispatchSlot> {
        self.child_window_event_listeners
            .get(&handle)
            .and_then(|target_map| target_map.get(event_type))
            .map(|entries| {
                entries
                    .iter()
                    .filter(|entry| {
                        registration_kind.is_none_or(|registration_kind| {
                            entry.registration_kind == registration_kind
                        })
                    })
                    .filter(|entry| capture.is_none_or(|capture| entry.capture == capture))
                    .map(|entry| ChildWindowEventDispatchSlot {
                        registration_id: entry.registration_id,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn prepare_child_window_event_listener_invocation(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        event_type: &str,
        slot: ChildWindowEventDispatchSlot,
    ) -> Option<ReadyChildWindowEventListenerInvocation> {
        let entry = self
            .child_window_event_listeners
            .get(&handle)
            .and_then(|target_map| target_map.get(event_type))?
            .iter()
            .find(|entry| entry.registration_id == slot.registration_id)?;
        let snapshot = ChildWindowEventListenerSnapshot {
            callback_id: entry.callback_id,
            registration_kind: entry.registration_kind,
            local_window_id: entry.local_window_id,
            once: entry.once,
        };
        let target = self.current_child_window_event_target(handle)?;
        if snapshot.local_window_id != Some(target.owner().local_window_id) {
            return None;
        }
        let callback = self.prepare_event_callback(scope, snapshot.callback_id)?;
        // 处理函数属性可以存任意对象，但只有函数会被调用。
        let inert = snapshot.registration_kind == ChildWindowEventRegistrationKind::EventHandlerProperty && !callback.is_callable();
        Some(ReadyChildWindowEventListenerInvocation {
            registration_id: entry.registration_id,
            registration_kind: snapshot.registration_kind,
            once: snapshot.once,
            target,
            callback,
            inert,
        })
    }

    fn invoke_ready_child_window_event_listener<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        ready: ReadyChildWindowEventListenerInvocation,
        event_type: &str,
        event: v8::Local<'s, v8::Object>,
    ) -> (bool, Option<v8::Global<v8::Value>>) {
        if !self.child_window_event_target_is_current(ready.target) {
            return (false, None);
        }
        if ready.inert {
            return (true, None);
        }
        let arguments = child_window_event_callback_arguments(
            scope,
            ready.registration_kind,
            event_type,
            event,
        );
        let returned = invoke_prepared_event_callback(
            scope,
            self as *mut JsContextHost,
            false,
            event_type,
            &format!("child window {event_type} listener"),
            ready.callback,
            EventTargetHandle::ChildWindow(ready.target),
            event,
            &arguments,
        );
        (true, returned)
    }

    fn remove_child_window_event_registration_by_id(
        &mut self,
        handle: DomHandle,
        event_type: &str,
        registration_id: ChildWindowEventRegistrationId,
    ) -> Option<EventCallbackId> {
        let target_map = self.child_window_event_listeners.get_mut(&handle)?;
        let entries = target_map.get_mut(event_type)?;
        let position = entries
            .iter()
            .position(|entry| entry.registration_id == registration_id)?;
        let callback_id = entries.remove(position).callback_id;
        if entries.is_empty() {
            target_map.shift_remove(event_type);
        }
        if target_map.is_empty() {
            self.child_window_event_listeners.remove(&handle);
        }
        Some(callback_id)
    }

    pub(crate) fn remove_child_window_event_listener_by_id(
        &mut self,
        handle: DomHandle,
        event_type: &str,
        callback_id: EventCallbackId,
        capture: bool,
    ) -> bool {
        let registration_id = self
            .child_window_event_listeners
            .get(&handle)
            .and_then(|target_map| target_map.get(event_type))
            .and_then(|entries| {
                entries.iter().find_map(|entry| {
                    (entry.registration_kind == ChildWindowEventRegistrationKind::EventListener
                        && entry.callback_id == callback_id
                        && entry.capture == capture)
                        .then_some(entry.registration_id)
                })
            });
        registration_id.is_some_and(|registration_id| {
            self.remove_child_window_event_registration_by_id(handle, event_type, registration_id)
                .is_some()
        })
    }

    pub(in crate::native_bridge::context_host) fn clear_child_window_event_listeners(
        &mut self,
        handle: DomHandle,
    ) {
        self.child_body_handlers_resolved.retain(|(child, _)| *child != handle);
        let Some(target_map) = self.child_window_event_listeners.remove(&handle) else {
            return;
        };
        for callback_id in target_map
            .into_values()
            .flatten()
            .map(|entry| entry.callback_id)
        {
            self.unregister_abort_target_listener(callback_id);
            self.release_event_callback(callback_id);
        }
    }

    pub(in crate::native_bridge::context_host) fn retire_child_window_event_callbacks(
        &mut self,
        retired: &HashSet<EventCallbackId>,
    ) {
        for target_map in self.child_window_event_listeners.values_mut() {
            target_map.retain(|_, entries| {
                entries.retain(|entry| !retired.contains(&entry.callback_id));
                !entries.is_empty()
            });
        }
        self.child_window_event_listeners
            .retain(|_, target_map| !target_map.is_empty());
    }

    #[cfg(test)]
    pub(crate) fn child_window_event_callback_identities_for_test(
        &self,
        handle: DomHandle,
        event_type: &str,
    ) -> Vec<(
        Option<crate::native_bridge::WindowExecutionContextIdentity>,
        Option<crate::native_bridge::WindowExecutionContextIdentity>,
    )> {
        self.child_window_event_listeners
            .get(&handle)
            .and_then(|target_map| target_map.get(event_type))
            .into_iter()
            .flatten()
            .filter_map(|entry| self.event_callback_identities_for_test(entry.callback_id))
            .collect()
    }
}

fn child_window_event_type_from_handler_name(name: &str) -> Option<&str> {
    name.strip_prefix("on")
        .filter(|event_type| !event_type.is_empty())
}

fn child_window_event_callback_arguments<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration_kind: ChildWindowEventRegistrationKind,
    event_type: &str,
    event: v8::Local<'s, v8::Object>,
) -> Vec<v8::Local<'s, v8::Value>> {
    if registration_kind == ChildWindowEventRegistrationKind::EventHandlerProperty
        && event_type == "error"
    {
        vec![
            crate::context_bootstrap::event_backing(scope, event)
                .get(scope, v8str(scope, "message").into())
                .unwrap_or_else(|| v8::undefined(scope).into()),
            crate::context_bootstrap::event_backing(scope, event)
                .get(scope, v8str(scope, "filename").into())
                .unwrap_or_else(|| v8::undefined(scope).into()),
            crate::context_bootstrap::event_backing(scope, event)
                .get(scope, v8str(scope, "lineno").into())
                .unwrap_or_else(|| v8::Number::new(scope, 0.0).into()),
            crate::context_bootstrap::event_backing(scope, event)
                .get(scope, v8str(scope, "colno").into())
                .unwrap_or_else(|| v8::Number::new(scope, 0.0).into()),
            crate::context_bootstrap::event_backing(scope, event)
                .get(scope, v8str(scope, "error").into())
                .unwrap_or_else(|| v8::null(scope).into()),
        ]
    } else {
        vec![event.into()]
    }
}

fn apply_child_window_event_handler_return(
    scope: &mut v8::PinScope<'_, '_>,
    event_type: &str,
    event: v8::Local<'_, v8::Object>,
    returned: Option<v8::Global<v8::Value>>,
) {
    let Some(returned) = returned else {
        return;
    };
    let returned = v8::Local::new(scope, returned);
    let should_cancel = if event_type == "error" {
        returned.is_boolean() && returned.boolean_value(scope)
    } else {
        returned.is_boolean() && !returned.boolean_value(scope)
    };
    if should_cancel && crate::context_bootstrap::event_bool_attribute(scope, event, "cancelable") {
        let _ = crate::context_bootstrap::event_backing(scope, event).set(
            scope,
            v8str(scope, "defaultPrevented").into(),
            v8::Boolean::new(scope, true).into(),
        );
    }
}

fn enter_child_window_event_dispatch<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: DomHandle,
) -> v8::Local<'s, v8::Value> {
    let global = scope.get_current_context().global(scope);
    let previous = get_private_value(scope, global, ACTIVE_CHILD_WINDOW_HANDLE_SLOT)
        .unwrap_or_else(|| v8::undefined(scope).into());
    let handle_value = v8::BigInt::new_from_u64(scope, handle.index() as u64);
    set_private_value(
        scope,
        global,
        ACTIVE_CHILD_WINDOW_HANDLE_SLOT,
        handle_value.into(),
    );
    previous
}

fn restore_child_window_event_dispatch<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    previous: v8::Local<'s, v8::Value>,
) {
    let global = scope.get_current_context().global(scope);
    set_private_value(scope, global, ACTIVE_CHILD_WINDOW_HANDLE_SLOT, previous);
}
