impl ScriptVm {
    pub(crate) fn dispatch_touch_event_at_point(
        &mut self,
        x: f64,
        y: f64,
        event_name: &str,
        activate: bool,
    ) -> Result<RendererInputDispatchOutcome> {
        let hit_handle = observable_input_hit_test(
            &self._context_host.borrow(),
            self.document_runtime.document_handle(),
            moli_layout::LayoutPoint::new(x as f32, y as f32),
        )?
        .map(|hit| hit.handle);
        if event_name == "touchstart" && hit_handle.is_none() {
            return Ok(input_dispatch_outcome(false));
        }
        if event_name == "touchstart" {
            self.active_touch_event_handle = hit_handle;
        }
        if matches!(event_name, "touchstart" | "touchmove") {
            self.active_touch_point = Some(RendererTouchPoint { id: 0, x, y });
        }
        let touch_handle = match event_name {
            "touchmove" | "touchend" | "touchcancel" => {
                self.active_touch_event_handle.or(hit_handle)
            }
            _ => hit_handle,
        };
        let pointer_event_name = pointer_event_name_for_touch_event(event_name);
        if event_name == "touchend" {
            self._context_host.borrow_mut().notify_user_activation();
        }
        let pointer = touch_pointer_properties(event_name, TOUCH_POINTER_ID);
        let _input = self.with_default_context_scope(|scope, _| Ok(crate::native_bridge::element::begin_native_mouse_input(scope, x, y, None, &pointer)))?;
        let button = button_for_touch_pointer_event(event_name);
        let buttons = buttons_for_touch_pointer_event(event_name);
        let mut pending_pointer_capture_events = Vec::new();
        if pointer_event_name.is_some() {
            let mut context_host = self._context_host.borrow_mut();
            context_host.set_pointer_capture_active(TOUCH_POINTER_ID, true);
            if event_name == "touchstart" {
                if let Some(handle) = hit_handle {
                    // Blink sets implicit pending capture for touch before
                    // dispatching pointerdown; it is settled before the next
                    // pointer event in the stream.
                    context_host.set_pending_pointer_capture_target(TOUCH_POINTER_ID, handle);
                }
            } else {
                pending_pointer_capture_events =
                    context_host.process_pending_pointer_capture(TOUCH_POINTER_ID);
            }
        }
        if !pending_pointer_capture_events.is_empty() {
            self.with_default_context_scope(|scope, runtime_ptr| {
                dispatch_pointer_capture_events(
                    scope,
                    runtime_ptr,
                    TOUCH_POINTER_ID,
                    &pending_pointer_capture_events,
                    x,
                    y,
                    button,
                    buttons,
                    &pointer,
                    0,
                )?;
                Ok(())
            })?;
        }
        let pointer_handle = pointer_event_name
            .is_some()
            .then(|| {
                self._context_host
                    .borrow()
                    .active_pointer_capture_target(TOUCH_POINTER_ID)
            })
            .flatten()
            .or(hit_handle);
        let pointer_transition = if pointer_event_name.is_some() {
            if let Some(pointer_handle) = pointer_handle {
                let previous = self.active_touch_pointer_handle;
                if previous != Some(pointer_handle) {
                    self.active_touch_pointer_handle = Some(pointer_handle);
                    Some((previous, Some(pointer_handle)))
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };
        let should_finish_touch = matches!(event_name, "touchend" | "touchcancel");
        let finish_pointer_handle = should_finish_touch
            .then_some(self.active_touch_pointer_handle)
            .flatten();

        let Some(handle) = touch_handle.or(pointer_handle) else {
            return Ok(input_dispatch_outcome(false));
        };

        let result = self.with_default_context_scope(|scope, runtime_ptr| {
            let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, handle)? else { return Ok(input_dispatch_outcome(false)); };
            let scope = &mut v8::ContextScope::new(scope, context);
            if let Some((previous, current)) = pointer_transition {
                dispatch_touch_pointer_boundary_events(
                    scope,
                    runtime_ptr,
                    previous,
                    current,
                    x,
                    y,
                    button,
                    buttons,
                    &pointer,
                )?;
            }
            if let Some(pointer_event_name) = pointer_event_name
                && let Some(pointer_handle) = pointer_handle
                && let Some(event) = construct_pointer_event(
                    scope,
                    pointer_event_name,
                    x,
                    y,
                    button,
                    buttons,
                    &pointer,
                )
            {
                let _ = dispatch_public_event(scope, runtime_ptr, pointer_handle, event);
            }
            if should_finish_touch {
                release_pointer_capture_after_pointer_end(
                    scope,
                    runtime_ptr,
                    TOUCH_POINTER_ID,
                    x,
                    y,
                    button,
                    buttons,
                    &pointer,
                    0,
                )?;
            }
            let runtime = unsafe { &mut *runtime_ptr };
            if let Some(target) =
                runtime
                    .native_bridge_mut()
                    .wrap_handle(scope, runtime_ptr, handle)
                && let Some(event) = construct_touch_event(scope, event_name, x, y, target)
            {
                let _ = dispatch_public_event(scope, runtime_ptr, handle, event);
            }
            if should_finish_touch {
                dispatch_touch_pointer_boundary_events(
                    scope,
                    runtime_ptr,
                    finish_pointer_handle,
                    None,
                    x,
                    y,
                    button,
                    buttons,
                    &pointer,
                )?;
            }
            if activate {
                return Ok(activate_handle_via_click_with_detail_and_modifiers(
                    scope,
                    runtime_ptr,
                    handle,
                    x,
                    y,
                    0,
                    0,
                    1,
                    0,
                ));
            }
            Ok(input_dispatch_outcome(true))
        });
        if should_finish_touch {
            self.active_touch_pointer_handle = None;
            self.active_touch_event_handle = None;
            self.active_touch_point = None;
        }
        self.finish_input_event_dispatch_turn(result)
    }

    pub(crate) fn dispatch_touch_event_at_points(
        &mut self,
        points: &[RendererTouchPoint],
        event_name: &str,
        activate: bool,
    ) -> Result<RendererInputDispatchOutcome> {
        if activate
            && event_name == "touchend"
            && self.active_touch_event_handle.is_none()
            && let [point] = points
        {
            let started =
                self.dispatch_touch_event_at_point(point.x, point.y, "touchstart", false)?;
            if !started.handled
                || started.triggered_top_level_navigation
                || started.pending_download.is_some()
                || started.pending_file_chooser.is_some()
            {
                return Ok(started);
            }
        }
        if points.is_empty()
            && matches!(event_name, "touchend" | "touchcancel")
            && let Some(point) = self.active_touch_point
        {
            return self.dispatch_touch_event_at_point(point.x, point.y, event_name, activate);
        }
        if let [point] = points
            && point.id == 0
            && self.active_touch_points.is_empty()
        {
            return self.dispatch_touch_event_at_point(point.x, point.y, event_name, activate);
        }
        self.dispatch_multi_touch_event_at_points(points, event_name)
    }

    fn dispatch_multi_touch_event_at_points(
        &mut self,
        points: &[RendererTouchPoint],
        event_name: &str,
    ) -> Result<RendererInputDispatchOutcome> {
        struct ChangedTouchPoint {
            point: RendererTouchPoint,
            pointer_id: i32,
            pointer_handle: DomHandle,
            pending_capture_events: Vec<PointerCaptureDispatchEvent>,
            pointer_transition: Option<(Option<DomHandle>, DomHandle)>,
            finish_pointer_handle: Option<DomHandle>,
        }

        if points.is_empty() {
            return Ok(input_dispatch_outcome(false));
        }

        let is_end = matches!(event_name, "touchend" | "touchcancel");
        let mut changed_points = Vec::new();
        for point in points {
            let hit_handle = observable_input_hit_test(
                &self._context_host.borrow(),
                self.document_runtime.document_handle(),
                moli_layout::LayoutPoint::new(point.x as f32, point.y as f32),
            )?
            .map(|hit| hit.handle);
            let target = match event_name {
                "touchstart" => hit_handle,
                "touchmove" | "touchend" | "touchcancel" => self
                    .active_touch_points
                    .get(&point.id)
                    .map(|active| active.target)
                    .or(hit_handle),
                _ => hit_handle,
            };
            if let Some(target) = target {
                changed_points.push((*point, target));
            }
        }
        if changed_points.is_empty() {
            return Ok(input_dispatch_outcome(false));
        }

        match event_name {
            "touchstart" | "touchmove" => {
                for (point, target) in &changed_points {
                    self.active_touch_points.insert(
                        point.id,
                        ActiveTouchPoint {
                            x: point.x,
                            y: point.y,
                            target: *target,
                        },
                    );
                }
            }
            "touchend" | "touchcancel" => {
                for (point, _) in &changed_points {
                    self.active_touch_points.remove(&point.id);
                }
            }
            _ => {}
        }

        let pointer_event_name = pointer_event_name_for_touch_event(event_name);
        let button = button_for_touch_pointer_event(event_name);
        let buttons = buttons_for_touch_pointer_event(event_name);
        let mut changed_pointer_points = Vec::new();
        if pointer_event_name.is_some() {
            for (point, target) in &changed_points {
                let pointer_id = touch_pointer_id(point.id);
                let (pointer_handle, pending_capture_events) = {
                    let mut context_host = self._context_host.borrow_mut();
                    context_host.set_pointer_capture_active(pointer_id, true);
                    let pending_capture_events = if event_name == "touchstart" {
                        // Touch contacts get implicit pending capture before
                        // pointerdown. It is processed before the next pointer
                        // event for the same contact.
                        context_host.set_pending_pointer_capture_target(pointer_id, *target);
                        Vec::new()
                    } else {
                        context_host.process_pending_pointer_capture(pointer_id)
                    };
                    let pointer_handle = context_host
                        .active_pointer_capture_target(pointer_id)
                        .unwrap_or(*target);
                    (pointer_handle, pending_capture_events)
                };
                let previous_pointer_handle = self
                    .active_touch_pointer_handles
                    .insert(point.id, pointer_handle);
                let pointer_transition = (previous_pointer_handle != Some(pointer_handle))
                    .then_some((previous_pointer_handle, pointer_handle));
                let finish_pointer_handle = is_end.then_some(pointer_handle);
                changed_pointer_points.push(ChangedTouchPoint {
                    point: *point,
                    pointer_id,
                    pointer_handle,
                    pending_capture_events,
                    pointer_transition,
                    finish_pointer_handle,
                });
            }
        }

        let event_target = changed_points[0].1;
        let active_snapshot = self
            .active_touch_points
            .iter()
            .map(|(id, point)| (*id, *point))
            .collect::<Vec<_>>();
        let result = self.with_default_context_scope(|scope, runtime_ptr| {
            for changed in &changed_pointer_points {
                let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, changed.pointer_handle)? else { continue; };
                let scope = &mut v8::ContextScope::new(scope, context);
                let pointer = touch_pointer_properties(event_name, changed.pointer_id);
                if !changed.pending_capture_events.is_empty() {
                    dispatch_pointer_capture_events(
                        scope,
                        runtime_ptr,
                        changed.pointer_id,
                        &changed.pending_capture_events,
                        changed.point.x,
                        changed.point.y,
                        button,
                        buttons,
                        &pointer,
                        0,
                    )?;
                }
                if let Some((previous, current)) = changed.pointer_transition {
                    dispatch_touch_pointer_boundary_events(
                        scope,
                        runtime_ptr,
                        previous,
                        Some(current),
                        changed.point.x,
                        changed.point.y,
                        button,
                        buttons,
                        &pointer,
                    )?;
                }
                if let Some(pointer_event_name) = pointer_event_name
                    && let Some(event) = construct_pointer_event(
                        scope,
                        pointer_event_name,
                        changed.point.x,
                        changed.point.y,
                        button,
                        buttons,
                        &pointer,
                    )
                {
                    let _ =
                        dispatch_public_event(scope, runtime_ptr, changed.pointer_handle, event);
                }
                if let Some(finish_pointer_handle) = changed.finish_pointer_handle {
                    release_pointer_capture_after_pointer_end(
                        scope,
                        runtime_ptr,
                        changed.pointer_id,
                        changed.point.x,
                        changed.point.y,
                        button,
                        buttons,
                        &pointer,
                        0,
                    )?;
                    dispatch_touch_pointer_boundary_events(
                        scope,
                        runtime_ptr,
                        Some(finish_pointer_handle),
                        None,
                        changed.point.x,
                        changed.point.y,
                        button,
                        buttons,
                        &pointer,
                    )?;
                }
            }
            let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, event_target)? else { return Ok(input_dispatch_outcome(false)); };
            let scope = &mut v8::ContextScope::new(scope, context);
            let runtime = unsafe { &mut *runtime_ptr };
            let mut active_event_points = Vec::with_capacity(active_snapshot.len());
            for (id, point) in &active_snapshot {
                let Some(target) =
                    runtime
                        .native_bridge_mut()
                        .wrap_handle(scope, runtime_ptr, point.target)
                else {
                    return Ok(input_dispatch_outcome(false));
                };
                active_event_points.push(TouchEventPoint {
                    identifier: *id,
                    x: point.x,
                    y: point.y,
                    target,
                    is_target_touch: point.target == event_target,
                });
            }

            let mut changed_event_points = Vec::with_capacity(changed_points.len());
            for (point, target_handle) in &changed_points {
                let Some(target) =
                    runtime
                        .native_bridge_mut()
                        .wrap_handle(scope, runtime_ptr, *target_handle)
                else {
                    return Ok(input_dispatch_outcome(false));
                };
                changed_event_points.push(TouchEventPoint {
                    identifier: point.id,
                    x: point.x,
                    y: point.y,
                    target,
                    is_target_touch: *target_handle == event_target,
                });
            }

            if let Some(event) = construct_touch_event_with_points(
                scope,
                event_name,
                &active_event_points,
                &changed_event_points,
            ) {
                let _ = dispatch_public_event(scope, runtime_ptr, event_target, event);
            }
            Ok(input_dispatch_outcome(true))
        });
        if is_end && self.active_touch_points.is_empty() {
            self.active_touch_pointer_handle = None;
            self.active_touch_pointer_handles.clear();
            self.active_touch_event_handle = None;
        } else if is_end {
            for (point, _) in &changed_points {
                self.active_touch_pointer_handles.remove(&point.id);
            }
        }
        self.finish_input_event_dispatch_turn(result)
    }

}
