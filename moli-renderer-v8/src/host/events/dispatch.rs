pub(crate) fn dispatch_public_event<'s, 'i>(
    registry: &mut HostEventTargetRegistry,
    scope: &mut v8::PinScope<'s, 'i>,
    host_ptr: *mut JsContextHost,
    dispatch_target: EventTargetHandle,
    propagation_path: &[EventTargetHandle],
    event: v8::Local<'s, v8::Object>,
) -> std::result::Result<PublicEventDispatchResult, String> {
    dispatch_public_event_with_original_target(
        registry,
        scope,
        host_ptr,
        dispatch_target,
        dispatch_target,
        propagation_path,
        event,
    )
}

pub(crate) fn dispatch_public_event_with_original_target<'s, 'i>(
    registry: &mut HostEventTargetRegistry,
    scope: &mut v8::PinScope<'s, 'i>,
    host_ptr: *mut JsContextHost,
    dispatch_target: EventTargetHandle,
    original_target: EventTargetHandle,
    propagation_path: &[EventTargetHandle],
    event: v8::Local<'s, v8::Object>,
) -> std::result::Result<PublicEventDispatchResult, String> {
    unsafe { &*host_ptr }.debug_assert_not_in_structural_mutation("public event dispatch");
    let target_object = event_target_object(scope, host_ptr, dispatch_target)?;
    let event_type = normalize_public_event_record(scope, event, target_object.into())?;

    let bubbles = event_bool_property(scope, event, "bubbles");
    let original_related_target = event_related_target_handle(scope, host_ptr, event);
    let original_source_target = event_source_target_handle(scope, host_ptr, event);
    let filtered_path;
    let propagation_path = if let Some(related_target) = original_related_target {
        filtered_path = propagation_path_for_related_target(
            host_ptr,
            original_target,
            related_target,
            propagation_path,
        );
        filtered_path.as_slice()
    } else {
        propagation_path
    };
    let post_dispatch_target =
        post_dispatch_retargeted_target(host_ptr, original_target, propagation_path);
    let post_dispatch_related_target = original_related_target.map(|original_related_target| {
        post_dispatch_retargeted_target(host_ptr, original_related_target, propagation_path)
    });
    let post_dispatch_source_target = original_source_target.and_then(|source_target| {
        post_dispatch_retargeted_target(host_ptr, source_target, propagation_path)
    });
    let invocation_targets_in_shadow_tree = propagation_path
        .iter()
        .copied()
        .filter(|target| invocation_target_is_in_shadow_tree(host_ptr, *target))
        .collect::<Vec<_>>();

    set_event_internal_flag(scope, event, EVENT_DISPATCHING_SLOT, true);
    // Per DOM spec § "event dispatch": each invocation of the inner-invoke
    // algorithm bails out when the stop-propagation (or stop-immediate-
    // propagation) flag is set. A test that calls stopPropagation() (or
    // assigns cancelBubble = true) BEFORE dispatchEvent() expects the very
    // first phase to short-circuit, so seed `stopped` from the pre-existing
    // flag rather than always starting at false.
    let mut stopped = event_internal_bool_flag(scope, event, EVENT_STOP_PROPAGATION_SLOT)
        || event_internal_bool_flag(scope, event, EVENT_STOP_IMMEDIATE_SLOT);

    if !stopped && propagation_path.len() > 1 {
        for ancestor in propagation_path[1..].iter().rev() {
            if !event_target_is_current(host_ptr, *ancestor) {
                stopped = true;
                break;
            }
            let ancestor_obj = event_target_object(scope, host_ptr, *ancestor)?;
            set_event_current_target(scope, event, ancestor_obj.into());
            set_event_target_for_current_target(
                scope,
                host_ptr,
                event,
                original_target,
                *ancestor,
            )?;
            set_event_related_target_for_current_target(
                scope,
                host_ptr,
                event,
                original_related_target,
                *ancestor,
            )?;
            set_event_source_for_current_target(
                scope,
                host_ptr,
                event,
                original_source_target,
                *ancestor,
            )?;
            set_event_composed_path_for_current_target(
                scope,
                host_ptr,
                event,
                propagation_path,
                *ancestor,
            )?;
            set_event_phase(
                scope,
                event,
                event_phase_for_current_target(host_ptr, original_target, *ancestor, 1),
            );

            let status = call_event_target_listeners_filtered(
                registry,
                scope,
                host_ptr,
                *ancestor,
                invocation_targets_in_shadow_tree.contains(ancestor),
                &event_type,
                event,
                true,
                false,
            )?;
            if status == DispatchStatus::StopImmediate || status == DispatchStatus::StopPropagation
            {
                stopped = true;
                break;
            }
        }
    }

    if !stopped && !propagation_path.is_empty() {
        set_event_current_target(scope, event, target_object.into());
        set_event_target_for_current_target(
            scope,
            host_ptr,
            event,
            original_target,
            dispatch_target,
        )?;
        set_event_related_target_for_current_target(
            scope,
            host_ptr,
            event,
            original_related_target,
            dispatch_target,
        )?;
        set_event_source_for_current_target(
            scope,
            host_ptr,
            event,
            original_source_target,
            dispatch_target,
        )?;
        set_event_composed_path_for_current_target(
            scope,
            host_ptr,
            event,
            propagation_path,
            dispatch_target,
        )?;
        set_event_phase(scope, event, 2);

        invoke_event_target_handler_property(
            registry,
            scope,
            host_ptr,
            dispatch_target,
            invocation_targets_in_shadow_tree.contains(&dispatch_target),
            target_object,
            &event_type,
            event,
        );

        let stop_immediate = event_internal_bool_flag(scope, event, EVENT_STOP_IMMEDIATE_SLOT);
        let stop_prop = event_internal_bool_flag(scope, event, EVENT_STOP_PROPAGATION_SLOT);
        if !stop_immediate {
            if stop_prop {
                stopped = true;
            }
            let status = call_event_target_listeners_filtered(
                registry,
                scope,
                host_ptr,
                dispatch_target,
                invocation_targets_in_shadow_tree.contains(&dispatch_target),
                &event_type,
                event,
                true,
                true,
            )?;
            if status == DispatchStatus::StopPropagation {
                stopped = true;
            }
            if status == DispatchStatus::StopImmediate {
                stopped = true;
            } else if !stopped {
                let status = call_event_target_listeners_filtered(
                    registry,
                    scope,
                    host_ptr,
                    dispatch_target,
                    invocation_targets_in_shadow_tree.contains(&dispatch_target),
                    &event_type,
                    event,
                    false,
                    true,
                )?;
                if status == DispatchStatus::StopImmediate
                    || status == DispatchStatus::StopPropagation
                {
                    stopped = true;
                }
            }
        } else {
            stopped = true;
        }
    }

    if !stopped && !bubbles && propagation_path.len() > 1 {
        for ancestor in propagation_path[1..].iter() {
            if !event_target_is_current(host_ptr, *ancestor) {
                break;
            }
            if retarget_event_target(host_ptr, original_target, *ancestor) != *ancestor {
                continue;
            }
            let ancestor_obj = event_target_object(scope, host_ptr, *ancestor)?;
            set_event_current_target(scope, event, ancestor_obj.into());
            set_event_target_for_current_target(
                scope,
                host_ptr,
                event,
                original_target,
                *ancestor,
            )?;
            set_event_related_target_for_current_target(
                scope,
                host_ptr,
                event,
                original_related_target,
                *ancestor,
            )?;
            set_event_source_for_current_target(
                scope,
                host_ptr,
                event,
                original_source_target,
                *ancestor,
            )?;
            set_event_composed_path_for_current_target(
                scope,
                host_ptr,
                event,
                propagation_path,
                *ancestor,
            )?;
            set_event_phase(scope, event, 2);

            let status = call_event_target_listeners_filtered(
                registry,
                scope,
                host_ptr,
                *ancestor,
                invocation_targets_in_shadow_tree.contains(ancestor),
                &event_type,
                event,
                true,
                true,
            )?;
            if status == DispatchStatus::StopImmediate || status == DispatchStatus::StopPropagation
            {
                stopped = true;
                break;
            }
            let status = call_event_target_listeners_filtered(
                registry,
                scope,
                host_ptr,
                *ancestor,
                invocation_targets_in_shadow_tree.contains(ancestor),
                &event_type,
                event,
                false,
                true,
            )?;
            if status == DispatchStatus::StopImmediate || status == DispatchStatus::StopPropagation
            {
                stopped = true;
                break;
            }
        }
    }

    if !stopped && bubbles && propagation_path.len() > 1 {
        for ancestor in propagation_path[1..].iter() {
            if !event_target_is_current(host_ptr, *ancestor) {
                break;
            }
            // HTMLFormElement's local event handling stops a nested submit/reset before the
            // ancestor form's bubble listeners run. Capture still traverses the full path.
            if stops_submit_or_reset_at_ancestor_form(
                host_ptr,
                original_target,
                *ancestor,
                &event_type,
            ) {
                break;
            }
            let ancestor_obj = event_target_object(scope, host_ptr, *ancestor)?;
            set_event_current_target(scope, event, ancestor_obj.into());
            set_event_target_for_current_target(
                scope,
                host_ptr,
                event,
                original_target,
                *ancestor,
            )?;
            set_event_related_target_for_current_target(
                scope,
                host_ptr,
                event,
                original_related_target,
                *ancestor,
            )?;
            set_event_source_for_current_target(
                scope,
                host_ptr,
                event,
                original_source_target,
                *ancestor,
            )?;
            set_event_composed_path_for_current_target(
                scope,
                host_ptr,
                event,
                propagation_path,
                *ancestor,
            )?;
            set_event_phase(
                scope,
                event,
                event_phase_for_current_target(host_ptr, original_target, *ancestor, 3),
            );

            invoke_event_target_handler_property(
                registry,
                scope,
                host_ptr,
                *ancestor,
                invocation_targets_in_shadow_tree.contains(ancestor),
                ancestor_obj,
                &event_type,
                event,
            );
            if event_internal_bool_flag(scope, event, EVENT_STOP_IMMEDIATE_SLOT) {
                break;
            }
            let status = call_event_target_listeners_filtered(
                registry,
                scope,
                host_ptr,
                *ancestor,
                invocation_targets_in_shadow_tree.contains(ancestor),
                &event_type,
                event,
                false,
                false,
            )?;
            if status == DispatchStatus::StopImmediate
                || status == DispatchStatus::StopPropagation
                || event_internal_bool_flag(scope, event, EVENT_STOP_PROPAGATION_SLOT)
            {
                break;
            }
        }
    }

    set_event_post_dispatch_targets(
        scope,
        host_ptr,
        event,
        post_dispatch_target,
        post_dispatch_related_target,
    )?;
    set_event_post_dispatch_source(scope, host_ptr, event, post_dispatch_source_target)?;
    if event_type == "mouseover"
        && !event_default_prevented(scope, event)
        && let EventTargetHandle::Node(handle) = dispatch_target
    {
        crate::native_bridge::element::perform_hover_interest_default_action_for_dispatched_event(
            scope, host_ptr, handle,
        );
    }
    if event_type == "keydown"
        && event_bool_property(scope, event, "isTrusted")
        && !event_default_prevented(scope, event)
    {
        crate::native_bridge::element::perform_tab_focus_default_action_for_dispatched_event(
            scope, host_ptr, event,
        );
        crate::native_bridge::element::perform_access_key_default_action_for_dispatched_event(
            scope, host_ptr, event,
        );
    }
    set_event_phase(scope, event, 0);
    set_event_internal_flag(scope, event, EVENT_DISPATCHING_SLOT, false);
    set_event_internal_flag(scope, event, EVENT_STOP_PROPAGATION_SLOT, false);
    set_event_internal_flag(scope, event, EVENT_STOP_IMMEDIATE_SLOT, false);
    set_event_internal_flag(scope, event, EVENT_PASSIVE_SLOT, false);
    let current_target_key = v8str(scope, "currentTarget");
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        current_target_key.into(),
        v8::null(scope).into(),
    );
    clear_event_composed_path(scope, event);
    Ok(PublicEventDispatchResult {
        default_prevented: event_default_prevented(scope, event),
    })
}

fn stops_submit_or_reset_at_ancestor_form(
    host_ptr: *mut JsContextHost,
    original_target: EventTargetHandle,
    current_target: EventTargetHandle,
    event_type: &str,
) -> bool {
    if !matches!(event_type, "submit" | "reset") || current_target == original_target {
        return false;
    }
    let EventTargetHandle::Node(handle) = current_target else {
        return false;
    };
    unsafe { &*host_ptr }
        .dom_host()
        .is_html_element_named(handle, "form")
}

pub(crate) fn dispatch_host_event(
    registry: &mut HostEventTargetRegistry,
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    dispatch_target: EventTargetHandle,
    event_target: EventTargetHandle,
    event_type: &str,
    bubbles: bool,
    cancelable: bool,
) -> std::result::Result<(), String> {
    unsafe { &*host_ptr }.debug_assert_not_in_structural_mutation("host event dispatch");
    let current_target_key = v8str(scope, "currentTarget");
    let target_object = event_target_object(scope, host_ptr, dispatch_target)?;
    let target_value = event_target_value(scope, host_ptr, event_target)?;
    let event = create_host_event(
        scope,
        event_type,
        target_object.into(),
        target_value,
        bubbles,
        cancelable,
    )?;

    let invocation_target_in_shadow_tree =
        invocation_target_is_in_shadow_tree(host_ptr, dispatch_target);
    let dispatch_result = run_host_event_dispatch(
        registry,
        scope,
        host_ptr,
        dispatch_target,
        invocation_target_in_shadow_tree,
        target_object,
        event_type,
        event,
    );
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        current_target_key.into(),
        v8::null(scope).into(),
    );
    dispatch_result
}

fn run_host_event_dispatch<'s>(
    registry: &mut HostEventTargetRegistry,
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    dispatch_target: EventTargetHandle,
    invocation_target_in_shadow_tree: bool,
    target_object: v8::Local<'s, v8::Object>,
    event_type: &str,
    event: v8::Local<'s, v8::Object>,
) -> std::result::Result<(), String> {
    invoke_event_handler_property(
        registry,
        scope,
        host_ptr,
        dispatch_target,
        invocation_target_in_shadow_tree,
        target_object,
        event_type,
        event,
    );

    let status = registry.call_listeners_filtered(
        scope,
        host_ptr,
        dispatch_target,
        invocation_target_in_shadow_tree,
        event_type,
        event,
        true,
        true,
    )?;
    if status != DispatchStatus::StopImmediate {
        let _ = registry.call_listeners_filtered(
            scope,
            host_ptr,
            dispatch_target,
            invocation_target_in_shadow_tree,
            event_type,
            event,
            false,
            true,
        )?;
    }
    Ok(())
}
