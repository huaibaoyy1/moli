impl ScriptVm {
    #[cfg(test)]
    pub(crate) fn dispatch_mouse_event_at_point(
        &mut self,
        x: f64,
        y: f64,
        event_name: &str,
        button: i32,
        buttons: Option<i32>,
        delta_x: f64,
        delta_y: f64,
    ) -> Result<RendererInputDispatchOutcome> {
        self.dispatch_mouse_event_at_point_with_pointer(
            x,
            y,
            event_name,
            button,
            buttons,
            0,
            delta_x,
            delta_y,
            RendererPointerEventProperties::default(),
        )
    }

    #[cfg(test)]
    pub(crate) fn dispatch_mouse_event_at_point_with_pointer(
        &mut self,
        x: f64,
        y: f64,
        event_name: &str,
        button: i32,
        buttons: Option<i32>,
        click_count: i32,
        delta_x: f64,
        delta_y: f64,
        pointer: RendererPointerEventProperties,
    ) -> Result<RendererInputDispatchOutcome> {
        self.dispatch_mouse_event_at_point_with_pointer_and_modifiers(
            x,
            y,
            event_name,
            button,
            buttons,
            click_count,
            delta_x,
            delta_y,
            pointer,
            0,
        )
    }

    pub(crate) fn dispatch_mouse_event_at_point_with_pointer_and_modifiers(
        &mut self,
        x: f64,
        y: f64,
        event_name: &str,
        button: i32,
        buttons: Option<i32>,
        click_count: i32,
        delta_x: f64,
        delta_y: f64,
        pointer: RendererPointerEventProperties,
        modifiers: u8,
    ) -> Result<RendererInputDispatchOutcome> {
        let surface_hit = self.mouse_input_surface_hit(x, y, event_name)?;
        let prepared = self.prepare_mouse_input_dispatch(event_name, button, buttons);
        let _current_input_event = CurrentInputEventScope::enter(
            Rc::clone(&self._context_host),
            CurrentInputEvent::mouse(event_name, prepared.button, modifiers),
        );
        if event_name == "mousedown" {
            self._context_host.borrow_mut().notify_user_activation();
        }
        let result = self.dispatch_mouse_event_at_point_with_pointer_and_modifiers_body(
            x,
            y,
            event_name,
            prepared,
            surface_hit,
            click_count,
            delta_x,
            delta_y,
            pointer,
            modifiers,
        );
        self.finish_input_event_dispatch_turn(result)
    }

    pub(crate) fn begin_batched_mouse_event_dispatch(&mut self) {
        self._context_host
            .borrow_mut()
            .begin_scroll_observable_effect_batch();
    }

    pub(crate) fn finish_batched_mouse_event_dispatch(
        &mut self,
        dispatch_result: Result<()>,
        commit_effects: bool,
    ) -> Result<()> {
        let effects = self
            ._context_host
            .borrow_mut()
            .finish_scroll_observable_effect_batch();
        let effects_result = match effects.filter(|_| commit_effects) {
            Some(effects) => self.with_default_context_scope(|scope, runtime_ptr| {
                crate::native_bridge::element::apply_scroll_observable_effects(
                    scope,
                    runtime_ptr,
                    effects,
                );
                Ok(())
            }),
            None => Ok(()),
        };
        let result = match (dispatch_result, effects_result) {
            (Ok(()), Ok(())) => Ok(()),
            (Err(dispatch_error), Ok(())) => Err(dispatch_error),
            (Ok(()), Err(effects_error)) => Err(effects_error),
            (Err(dispatch_error), Err(effects_error)) => Err(anyhow::anyhow!(
                "batched input dispatch failed ({dispatch_error:#}) and its derived scroll effects also failed ({effects_error:#})"
            )),
        };
        self.finish_input_event_dispatch_turn(result)
    }

    pub(crate) fn dispatch_mouse_event_at_point_with_pointer_and_modifiers_without_checkpoint(
        &mut self,
        x: f64,
        y: f64,
        event_name: &str,
        button: i32,
        buttons: Option<i32>,
        click_count: i32,
        delta_x: f64,
        delta_y: f64,
        pointer: RendererPointerEventProperties,
        modifiers: u8,
    ) -> Result<RendererInputDispatchOutcome> {
        let surface_hit = self.mouse_input_surface_hit(x, y, event_name)?;
        let prepared = self.prepare_mouse_input_dispatch(event_name, button, buttons);
        let _current_input_event = CurrentInputEventScope::enter(
            Rc::clone(&self._context_host),
            CurrentInputEvent::mouse(event_name, prepared.button, modifiers),
        );
        if event_name == "mousedown" {
            self._context_host.borrow_mut().notify_user_activation();
        }
        self.dispatch_mouse_event_at_point_with_pointer_and_modifiers_body(
            x,
            y,
            event_name,
            prepared,
            surface_hit,
            click_count,
            delta_x,
            delta_y,
            pointer,
            modifiers,
        )
    }

    pub(crate) fn mouse_input_surface_hit(
        &self,
        x: f64,
        y: f64,
        event_name: &str,
    ) -> Result<crate::native_bridge::element::InputSurfaceHit> {
        Ok(input_surface_hit_test(
            &self._context_host.borrow(),
            self.document_runtime.document_handle(),
            moli_layout::LayoutPoint::new(x as f32, y as f32),
            false,
            matches!(event_name, "mousedown" | "mouseup" | "mousemove"),
        )?)
    }

    /// 保持子frame按下Document的拖动/释放路由；参数含原hit/根坐标/按钮/释放记录，返回同Doc内hit，几何错误传播；取消mousedown不解除路由，显式capture优先。
    /// shortcut: 按下期间复用原frame矩阵，覆盖父滚动/CSS动态移动验收后再升级为当前矩阵查询。
    fn capture_mouse_frame_surface(&self, surface: crate::native_bridge::element::InputSurfaceHit, point: moli_layout::LayoutPoint, event: &str, buttons: i32, released: Option<PendingMousePress>) -> Result<crate::native_bridge::element::InputSurfaceHit> {
        if !matches!(event, "mousemove" | "mouseup") || buttons == 0 && event != "mouseup" { return Ok(surface); }
        let Some(press) = released.or(self.pending_mouse_press) else { return Ok(surface); };
        let runtime = self._context_host.borrow();
        if press.document == runtime.document_handle() || runtime.pending_pointer_capture_target(MOUSE_POINTER_ID).is_some()
            || runtime.child_browsing_context_host_for_document_handle(press.document).is_none_or(|frame| !runtime.child_browsing_context_is_live(frame)) { return Ok(surface); }
        let mut captured = input_surface_hit_test(&runtime, press.document, press.root_to_frame.map_point(point), false, true)?;
        if let Some(hit) = captured.input.as_mut() { hit.root_to_frame = hit.root_to_frame.concatenate(press.root_to_frame); }
        if let Some(control) = captured.control.as_mut() {
            match control {
                moli_layout::LayoutControlSurfaceHit::Scrollbar(hit) => hit.viewport_to_local = hit.viewport_to_local.concatenate(press.root_to_frame),
                moli_layout::LayoutControlSurfaceHit::ScrollbarCorner(hit) => hit.viewport_to_local = hit.viewport_to_local.concatenate(press.root_to_frame),
            }
        }
        // viewport外没有几何命中时仍由原Document承接释放，不把源owner切换成父Window。
        if captured.input.is_none() && captured.control.is_none()
            && let Some(root) = runtime.dom_host().dom().document_element_handle_for_document(press.document)
        {
            captured.input = Some(crate::native_bridge::element::InputHit { handle: root, root_to_frame: press.root_to_frame });
        }
        Ok(captured)
    }

    fn prepare_mouse_input_dispatch(
        &mut self,
        event_name: &str,
        button: i32,
        buttons: Option<i32>,
    ) -> PreparedMouseInputDispatch {
        let previous_pressed_buttons = self.pressed_mouse_buttons;
        let released_press = if event_name == "mouseup" {
            self.pending_mouse_press.take()
        } else {
            None
        };
        let button = if button >= 0 {
            button
        } else {
            match event_name {
                "mousedown" => buttons
                    .and_then(|current_buttons| {
                        single_changed_mouse_button(current_buttons & !previous_pressed_buttons)
                    })
                    .unwrap_or(-1),
                "mouseup" => released_press
                    .as_ref()
                    .map(|press| press.button)
                    .or_else(|| {
                        buttons.and_then(|current_buttons| {
                            single_changed_mouse_button(previous_pressed_buttons & !current_buttons)
                        })
                    })
                    .or_else(|| single_changed_mouse_button(previous_pressed_buttons))
                    .unwrap_or(-1),
                _ => button,
            }
        };
        let button_mask = mouse_button_mask(button);
        if let Some(explicit_buttons) = buttons {
            self.pressed_mouse_buttons = explicit_buttons;
        } else {
            match event_name {
                "mousedown" => {
                    self.pending_mouse_press = None;
                    if button_mask != 0 {
                        self.pressed_mouse_buttons |= button_mask;
                    }
                }
                "mouseup" if button_mask != 0 => {
                    self.pressed_mouse_buttons &= !button_mask;
                }
                _ => {}
            }
        }
        let buttons = buttons.unwrap_or(self.pressed_mouse_buttons);
        PreparedMouseInputDispatch {
            button,
            buttons,
            released_press,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn dispatch_mouse_event_at_point_with_pointer_and_modifiers_body(
        &mut self,
        x: f64,
        y: f64,
        event_name: &str,
        prepared: PreparedMouseInputDispatch,
        surface_hit: crate::native_bridge::element::InputSurfaceHit,
        click_count: i32,
        delta_x: f64,
        delta_y: f64,
        pointer: RendererPointerEventProperties,
        modifiers: u8,
    ) -> Result<RendererInputDispatchOutcome> {
        let PreparedMouseInputDispatch {
            button,
            buttons,
            released_press,
        } = prepared;
        let _input = self.with_default_context_scope(|scope, _| Ok(crate::native_bridge::element::begin_native_mouse_input(scope, x, y, None, &pointer)))?;
        self.mouse_root_position=Some((x,y));
        if event_name=="mouseup" && button==0 {self.element_pointer_press=None;}

        if let Some(outcome) =
            self.dispatch_active_scrollbar_mouse_event(x, y, event_name, button, buttons)?
        {
            return Ok(outcome);
        }

        let root_point = moli_layout::LayoutPoint::new(x as f32, y as f32);
        let original_hit = surface_hit.input;
        let surface_hit = self.capture_mouse_frame_surface(surface_hit, root_point, event_name, buttons, released_press)?;
        let explicit_capture = self._context_host.borrow().pending_pointer_capture_target(MOUSE_POINTER_ID).is_some();
        if let Some(control) = surface_hit.control.filter(|_| !explicit_capture) {
            return match control {
                moli_layout::LayoutControlSurfaceHit::Scrollbar(scrollbar) => {
                    self.dispatch_native_scrollbar_hit(scrollbar, event_name, button)
                }
                moli_layout::LayoutControlSurfaceHit::ScrollbarCorner(_) => {
                    // The painted corner is user-agent chrome. It owns no
                    // scroll action, but must consume input rather than leak
                    // pointer/mouse events into the DOM underneath it.
                    Ok(input_dispatch_outcome(true))
                }
            };
        }
        let hit = surface_hit.input;
        let hit_handle = hit.map(|hit| hit.handle);
        let pointer_event_name = pointer_event_name_for_mouse_event(event_name);
        let mut pending_pointer_capture_events = Vec::new();
        if pointer_event_name.is_some() {
            let mut context_host = self._context_host.borrow_mut();
            if event_name == "mousemove" && buttons == 0 {
                context_host.release_pending_pointer_capture_target(MOUSE_POINTER_ID);
            }
            context_host.set_pointer_capture_active(
                MOUSE_POINTER_ID,
                activates_pointer_capture_for_mouse_event(event_name, buttons),
            );
            pending_pointer_capture_events =
                context_host.process_pending_pointer_capture(MOUSE_POINTER_ID);
        }
        if !pending_pointer_capture_events.is_empty() {
            self.with_default_context_scope(|scope, runtime_ptr| {
                dispatch_pointer_capture_events(
                    scope,
                    runtime_ptr,
                    MOUSE_POINTER_ID,
                    &pending_pointer_capture_events,
                    x,
                    y,
                    button,
                    buttons,
                    &pointer,
                    modifiers,
                )?;
                Ok(())
            })?;
        }
        let capture_handle = pointer_event_name
            .is_some()
            .then(|| {
                self._context_host
                    .borrow()
                    .active_pointer_capture_target(MOUSE_POINTER_ID)
            })
            .flatten();
        if tracks_mouse_hover_for_event(event_name) {
            let mut context_host = self._context_host.borrow_mut();
            context_host.set_hovered_element_for_input(hit_handle);
        }
        let wheel_fallback_handle = (event_name == "wheel")
            .then(|| {
                self._context_host
                    .borrow()
                    .dom_host()
                    .document_element_handle()
            })
            .flatten();
        let Some(handle) = capture_handle.or(hit_handle).or(wheel_fallback_handle) else {
            return Ok(input_dispatch_outcome(false));
        };
        let root_to_frame = {
            let runtime = self._context_host.borrow();
            let document = runtime.dom_host().owner_document_handle(handle);
            hit.filter(|hit| runtime.dom_host().owner_document_handle(hit.handle) == document)
                .or_else(|| original_hit.filter(|hit| runtime.dom_host().owner_document_handle(hit.handle) == document))
                .map(|hit| hit.root_to_frame).or_else(|| self.hovered_mouse_handle.filter(|handle| runtime.dom_host().owner_document_handle(*handle) == document).map(|_| self.hovered_mouse_root_to_frame))
                .or_else(|| released_press.or(self.pending_mouse_press).filter(|press| Some(press.document) == document).map(|press| press.root_to_frame))
                .unwrap_or(moli_layout::LayoutTransform2D::IDENTITY)
        };
        let client_point = root_to_frame.map_point(root_point);
        let client_x = f64::from(client_point.x);
        let client_y = f64::from(client_point.y);
        let hover_transition = if tracks_mouse_hover_for_event(event_name) {
            let previous = self.hovered_mouse_handle;
            if previous != Some(handle) {
                let previous_root_to_frame = self.hovered_mouse_root_to_frame;
                self.hovered_mouse_handle = Some(handle);
                self.hovered_mouse_root_to_frame = root_to_frame;
                Some((previous, previous_root_to_frame))
            } else {
                self.hovered_mouse_root_to_frame = root_to_frame;
                None
            }
        } else {
            None
        };
        let drag_start_handle = if event_name == "mousemove"
            && buttons & 1 != 0
            && self.active_drag_session.is_none()
        {
            self.pending_mouse_press.filter(|press| press.default_allowed).and_then(|press| draggable_mouse_target(&self._context_host.borrow(), press.handle))
        } else {
            None
        };

        let follow_up_handle = released_press.filter(|press| press.button == button)
            .and_then(|press| mouse_click_target(&self._context_host.borrow(), press.handle, handle));
        let follow_up = if event_name == "mouseup" {
            match released_press {
                Some(PendingMousePress {
                    handle: _,
                    button: pressed_button,
                    ..
                }) if follow_up_handle.is_some() && pressed_button == button => match button {
                    0 => Some(MouseReleaseFollowUp::ActivateViaClick),
                    1 => Some(MouseReleaseFollowUp::DispatchEvent("auxclick")),
                    2 => Some(MouseReleaseFollowUp::DispatchEvent("auxclick")),
                    _ => None,
                },
                _ => None,
            }
        } else {
            if event_name == "mousedown" && button >= 0 {
                self.pending_mouse_press = self._context_host.borrow().dom_host().owner_document_handle(handle)
                    .map(|document| PendingMousePress { handle, button, default_allowed: false, document, root_to_frame });
            }
            None
        };

        let active_drag_session: *mut Option<ActiveDragSession> = &mut self.active_drag_session;
        let pending_press: *mut Option<PendingMousePress> = &mut self.pending_mouse_press;
        let mouse_target_chain = mouse_target_ancestors(&self._context_host.borrow(), handle);
        let selection_drag_active = self.pending_mouse_press.is_some_and(|press| press.button == 0 && press.default_allowed);

        let mut suppress_compat_mouse_events = self.suppress_compat_mouse_events;
        if event_name == "mousemove" && buttons == 0 {
            suppress_compat_mouse_events = false;
        }

        let result = self.with_default_context_scope(|scope, runtime_ptr| {
            let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, handle)? else { return Ok(input_dispatch_outcome(false)); };
            let scope = &mut v8::ContextScope::new(scope, context);
            let mut pointer_dispatch_handle = handle;
            if let Some((Some(previous_handle), previous_root_to_frame)) = hover_transition
                && let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, previous_handle)?
            {
                let scope = &mut v8::ContextScope::new(scope, context);
                let previous_client_point = previous_root_to_frame.map_point(root_point);
                let previous_client_x = f64::from(previous_client_point.x);
                let previous_client_y = f64::from(previous_client_point.y);
                let related_target = related_target_value(scope, Some(handle));
                if let Some(event) = construct_pointer_event_with_related_target_and_modifiers(
                    scope,
                    "pointerout",
                    previous_client_x,
                    previous_client_y,
                    button,
                    buttons,
                    &pointer,
                    related_target,
                    modifiers,
                ) {
                    let _ = dispatch_public_event(scope, runtime_ptr, previous_handle, event);
                }
                let related_target = related_target_value(scope, Some(handle));
                if let Some(event) = construct_pointer_event_with_related_target_and_modifiers(
                    scope,
                    "pointerleave",
                    previous_client_x,
                    previous_client_y,
                    button,
                    buttons,
                    &pointer,
                    related_target,
                    modifiers,
                ) {
                    let _ = dispatch_public_event(scope, runtime_ptr, previous_handle, event);
                }
            }
            if let Some((previous_handle, _)) = hover_transition {
                let related_target = related_target_value(scope, previous_handle);
                if let Some(event) = construct_pointer_event_with_related_target_and_modifiers(
                    scope,
                    "pointerover",
                    client_x,
                    client_y,
                    button,
                    buttons,
                    &pointer,
                    related_target,
                    modifiers,
                ) {
                    let _ = dispatch_public_event(scope, runtime_ptr, handle, event);
                }
                let related_target = related_target_value(scope, previous_handle);
                if let Some(event) = construct_pointer_event_with_related_target_and_modifiers(
                    scope,
                    "pointerenter",
                    client_x,
                    client_y,
                    button,
                    buttons,
                    &pointer,
                    related_target,
                    modifiers,
                ) {
                    let _ = dispatch_public_event(scope, runtime_ptr, handle, event);
                }
            }
            if pointer_event_name == Some("pointermove")
                && let Some(event) = construct_pointer_event_with_modifiers(
                    scope,
                    "pointerrawupdate",
                    client_x,
                    client_y,
                    button,
                    buttons,
                    &pointer,
                    modifiers,
                )
            {
                let _ = dispatch_public_event(scope, runtime_ptr, pointer_dispatch_handle, event);
                let post_raw_update_capture_events = {
                    let runtime = unsafe { &mut *runtime_ptr };
                    runtime.process_pending_pointer_capture(MOUSE_POINTER_ID)
                };
                dispatch_pointer_capture_events(
                    scope,
                    runtime_ptr,
                    MOUSE_POINTER_ID,
                    &post_raw_update_capture_events,
                    client_x,
                    client_y,
                    button,
                    buttons,
                    &pointer,
                    modifiers,
                )?;
                if !post_raw_update_capture_events.is_empty() {
                    pointer_dispatch_handle = unsafe { &*runtime_ptr }
                        .active_pointer_capture_target(MOUSE_POINTER_ID)
                        .or(hit_handle)
                        .unwrap_or(pointer_dispatch_handle);
                }
            }
            if let Some((Some(previous_handle), previous_root_to_frame)) = hover_transition
                && let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, previous_handle)?
            {
                let scope = &mut v8::ContextScope::new(scope, context);
                let previous_client_point = previous_root_to_frame.map_point(root_point);
                let previous_client_x = f64::from(previous_client_point.x);
                let previous_client_y = f64::from(previous_client_point.y);
                let related_target = related_target_value(scope, Some(handle));
                if let Some(event) = construct_mouse_event_with_related_target_and_modifiers(
                    scope,
                    "mouseout",
                    previous_client_x,
                    previous_client_y,
                    button,
                    buttons,
                    related_target,
                    modifiers,
                ) {
                    let _ = dispatch_public_event(scope, runtime_ptr, previous_handle, event);
                }
                let related_target = related_target_value(scope, Some(handle));
                if let Some(event) = construct_mouse_event_with_related_target_and_modifiers(
                    scope,
                    "mouseleave",
                    previous_client_x,
                    previous_client_y,
                    button,
                    buttons,
                    related_target,
                    modifiers,
                ) {
                    let _ = dispatch_public_event(scope, runtime_ptr, previous_handle, event);
                }
            }
            if let Some((previous_handle, _)) = hover_transition {
                let related_target = related_target_value(scope, previous_handle);
                if let Some(event) = construct_mouse_event_with_related_target_and_modifiers(
                    scope,
                    "mouseover",
                    client_x,
                    client_y,
                    button,
                    buttons,
                    related_target,
                    modifiers,
                ) {
                    let _ = dispatch_public_event(scope, runtime_ptr, handle, event);
                }
                // mouseover可移除/替换命中节点；后续输入沿旧路径最近仍连接祖先继续，不能命中刚替换的新节点。
                if let Some(target) = mouse_target_chain.iter().copied().find(|target| unsafe { &*runtime_ptr }.dom_host().is_connected(*target)) { pointer_dispatch_handle = target; }
                let related_target = related_target_value(scope, previous_handle);
                if let Some(event) = construct_mouse_event_with_related_target_and_modifiers(
                    scope,
                    "mouseenter",
                    client_x,
                    client_y,
                    button,
                    buttons,
                    related_target,
                    modifiers,
                ) {
                    let _ = dispatch_public_event(scope, runtime_ptr, pointer_dispatch_handle, event);
                }
            }
            if let Some(pointer_event_name) = pointer_event_name_for_mouse_event(event_name)
                && let Some(event) = construct_pointer_event_with_modifiers(
                    scope,
                    pointer_event_name,
                    client_x,
                    client_y,
                    button,
                    buttons,
                    &pointer,
                    modifiers,
                )
            {
                let dispatched =
                    dispatch_public_event(scope, runtime_ptr, pointer_dispatch_handle, event);
                if event_name == "mousedown" && !dispatched.allows_default() {
                    suppress_compat_mouse_events = true;
                }
            }
            if event_name == "mouseup" {
                release_pointer_capture_after_pointer_end(
                    scope,
                    runtime_ptr,
                    MOUSE_POINTER_ID,
                    client_x,
                    client_y,
                    button,
                    buttons,
                    &pointer,
                    modifiers,
                )?;
            }
            let suppress_current_mouse_event =
                suppress_compat_mouse_events && can_suppress_compat_mouse_event(event_name);
            if !suppress_current_mouse_event {
                let event = if event_name == "wheel" {
                    construct_wheel_event(
                        scope, event_name, client_x, client_y, delta_x, delta_y, button, buttons,
                        modifiers,
                    )
                } else {
                    construct_mouse_event_with_detail_and_modifiers(
                        scope, event_name, client_x, client_y, if matches!(event_name, "mousedown" | "mouseup") { click_count.max(1) } else { 0 }, button, buttons, modifiers,
                    )
                };
                if let Some(event) = event {
                    let dispatched =
                        dispatch_public_event(scope, runtime_ptr, pointer_dispatch_handle, event);
                    if event_name == "wheel" && dispatched.allows_default() {
                        let _ = perform_wheel_scroll_default_action(
                            scope,
                            runtime_ptr,
                            pointer_dispatch_handle,
                            delta_x,
                            delta_y,
                        )?;
                    }
                    if event_name == "mousedown" && dispatched.allows_default() {
                        if let Some(press) = unsafe { &mut *pending_press }.as_mut().filter(|press| press.handle == handle && press.button == button) { press.default_allowed = true; }
                        // Chromium transfers mouse focus only after the
                        // pointer/mouse down events have run and only when
                        // their default action was not canceled. Focus the
                        // actual hit target rather than a pointer-capture
                        // target retained from an earlier event.
                        perform_mouse_focus_default_action(
                            scope,
                            runtime_ptr,
                            hit_handle.unwrap_or(handle),
                        );
                        if button == 0 {
                            let _ = crate::context_bootstrap::update_document_selection_from_input(scope, runtime_ptr, hit_handle.unwrap_or(handle), client_point, modifiers & 8 != 0)?;
                        }
                    }
                    if event_name == "mousedown" && button == 2
                        && let Some(event) = construct_mouse_event_with_modifiers(scope, "contextmenu", client_x, client_y, button, buttons, modifiers)
                    {
                        let _ = dispatch_public_event(scope, runtime_ptr, pointer_dispatch_handle, event);
                    }
                }
            }
            if event_name == "mousemove" && buttons & 1 != 0 && selection_drag_active && drag_start_handle.is_none() && !suppress_current_mouse_event {
                // mousemove取消不阻止UA延展选区；只由有效按下状态和真实caret变化驱动既有selectionchange队列。
                let _ = crate::context_bootstrap::update_document_selection_from_input(scope, runtime_ptr, pointer_dispatch_handle, client_point, true)?;
            }
            if let Some(drag_start_handle) = drag_start_handle
                && !suppress_current_mouse_event
            {
                // SAFETY: `with_default_context_scope` runs synchronously while `ScriptVm`
                // remains exclusively borrowed, so this field pointer is valid for the
                // duration of the callback.
                let active_drag_session = unsafe { &mut *active_drag_session };
                let empty_drag_data = RendererDragData {
                    items: Vec::new(),
                    files: Vec::new(),
                    directories: Vec::new(),
                    drag_operations_mask: 1,
                };
                if let Some(data_transfer) =
                    crate::context_bootstrap::build_data_transfer_object(scope, &empty_drag_data)
                    && let Some(event) = construct_drag_event(
                        scope,
                        "dragstart",
                        client_x,
                        client_y,
                        data_transfer.into(),
                        0,
                    )
                {
                    if dispatch_public_event(scope, runtime_ptr, drag_start_handle, event)
                        .allows_default()
                    {
                        *active_drag_session = Some(ActiveDragSession {
                            data_transfer: v8::Global::new(scope, data_transfer),
                            drop_allowed: false,
                        });
                    } else {
                        active_drag_session.take();
                    }
                }
            }
            if event_name == "mousemove" && buttons & 1 != 0 {
                let active_drag_session = unsafe { &mut *active_drag_session };
                if let Some(session) = active_drag_session.as_mut() {
                    let data_transfer = v8::Local::new(scope, &session.data_transfer);
                    if let Some(event) = construct_drag_event(
                        scope,
                        "dragover",
                        client_x,
                        client_y,
                        data_transfer.into(),
                        0,
                    ) {
                        session.drop_allowed =
                            !dispatch_public_event(scope, runtime_ptr, handle, event)
                                .allows_default();
                    } else {
                        session.drop_allowed = false;
                    }
                }
            }
            if event_name == "mouseup" && button == 0 {
                let active_drag_session = unsafe { &mut *active_drag_session };
                if let Some(session) = active_drag_session.as_mut() {
                    if session.drop_allowed {
                        let data_transfer = v8::Local::new(scope, &session.data_transfer);
                        let allows_default = if let Some(event) = construct_drag_event(
                            scope,
                            "drop",
                            client_x,
                            client_y,
                            data_transfer.into(),
                            0,
                        ) {
                            dispatch_public_event(scope, runtime_ptr, handle, event)
                                .allows_default()
                        } else {
                            false
                        };
                        if allows_default {
                            let _ = perform_drop_default_action(
                                scope,
                                runtime_ptr,
                                handle,
                                data_transfer,
                            );
                        }
                    }
                    active_drag_session.take();
                }
            }
            match follow_up {
                Some(MouseReleaseFollowUp::ActivateViaClick) => {
                    if event_name == "mouseup" {
                        suppress_compat_mouse_events = false;
                    }
                    let outcome = activate_handle_after_pointer_release(
                        scope,
                        runtime_ptr,
                        follow_up_handle.unwrap_or(handle),
                        client_x,
                        client_y,
                        button,
                        buttons,
                        click_count.max(1),
                        modifiers,
                    );
                    if click_count >= 2
                        && let Some(event) = construct_mouse_event_with_detail_and_modifiers(
                            scope,
                            "dblclick",
                            client_x,
                            client_y,
                            click_count,
                            button,
                            buttons,
                            modifiers,
                        )
                    {
                        let _ = dispatch_public_event(scope, runtime_ptr, follow_up_handle.unwrap_or(handle), event);
                    }
                    return Ok(outcome);
                }
                Some(MouseReleaseFollowUp::DispatchEvent(follow_up_event_name)) => {
                    if event_name == "mouseup" {
                        suppress_compat_mouse_events = false;
                    }
                    let had_pending_top_level_navigation_before_event =
                        unsafe { &*runtime_ptr }.has_pending_location_navigation();
                    let pending_child_navigations_before_event = unsafe { &*runtime_ptr }
                        .pending_live_child_browsing_context_navigation_snapshot();
                    let mut pending_download = None;
                    if let Some(event) = construct_mouse_event_with_detail_and_modifiers(
                        scope,
                        follow_up_event_name,
                        client_x,
                        client_y,
                        click_count.max(1),
                        button,
                        buttons,
                        modifiers,
                    ) {
                        let dispatched = dispatch_public_event(scope, runtime_ptr, follow_up_handle.unwrap_or(handle), event);
                        if follow_up_event_name == "auxclick" && dispatched.allows_default() {
                            pending_download = perform_auxiliary_link_default_action(
                                scope,
                                runtime_ptr,
                                handle,
                                button,
                                modifiers,
                                &pending_child_navigations_before_event,
                            );
                        }
                    }
                    if follow_up_event_name == "auxclick" {
                        return Ok(RendererInputDispatchOutcome {
                            handled: true,
                            triggered_top_level_navigation:
                                !had_pending_top_level_navigation_before_event
                                    && unsafe { &*runtime_ptr }.has_pending_location_navigation(),
                            pending_download,
                            pending_file_chooser: None,
                        });
                    }
                }
                None => {}
            }
            if event_name == "mouseup" {
                suppress_compat_mouse_events = false;
            }
            Ok(input_dispatch_outcome(true))
        });
        self.suppress_compat_mouse_events = suppress_compat_mouse_events;
        result
    }

    fn dispatch_active_scrollbar_mouse_event(
        &mut self,
        x: f64,
        y: f64,
        event_name: &str,
        button: i32,
        buttons: i32,
    ) -> Result<Option<RendererInputDispatchOutcome>> {
        let Some(drag) = self.active_scrollbar_drag else {
            return Ok(None);
        };
        match event_name {
            "mousemove" if buttons & 1 != 0 => {
                let local = drag
                    .viewport_to_local
                    .map_point(moli_layout::LayoutPoint::new(x as f32, y as f32));
                let coordinate = match drag.scrollbar.axis {
                    moli_layout::LayoutScrollbarAxis::Horizontal => local.x,
                    moli_layout::LayoutScrollbarAxis::Vertical => local.y,
                };
                let target = (drag.scrollbar.current_offset
                    + (coordinate - drag.pointer_origin) * drag.scrollbar.drag_ratio())
                .clamp(drag.scrollbar.minimum_offset, drag.scrollbar.maximum_offset);
                self.with_default_context_scope(|scope, runtime_ptr| {
                    perform_scrollbar_scroll_default_action(
                        scope,
                        runtime_ptr,
                        drag.source,
                        drag.scrollbar.axis,
                        f64::from(target),
                    );
                    Ok(())
                })?;
                Ok(Some(input_dispatch_outcome(true)))
            }
            "mouseup" if button == 0 => {
                self.active_scrollbar_drag = None;
                Ok(Some(input_dispatch_outcome(true)))
            }
            "mousemove" => {
                self.active_scrollbar_drag = None;
                Ok(None)
            }
            _ => Ok(Some(input_dispatch_outcome(true))),
        }
    }

    fn dispatch_native_scrollbar_hit(
        &mut self,
        mut hit: moli_layout::LayoutScrollbarHit<DomHandle>,
        event_name: &str,
        button: i32,
    ) -> Result<RendererInputDispatchOutcome> {
        if event_name == "mousedown" && button == 0 {
            // Geometry and range come from the rendered snapshot. Apply each
            // new scroll action to the live offset, even before the next paint.
            if let Some(element) = self
                ._context_host
                .borrow()
                .dom_host()
                .node(hit.source)
                .and_then(Node::as_element)
            {
                hit.scrollbar.current_offset = match hit.scrollbar.axis {
                    moli_layout::LayoutScrollbarAxis::Horizontal => element.scroll_left() as f32,
                    moli_layout::LayoutScrollbarAxis::Vertical => element.scroll_top() as f32,
                };
            }
            match hit.part {
                moli_layout::LayoutScrollbarPart::Thumb => {
                    self.active_scrollbar_drag = Some(ActiveScrollbarDrag {
                        source: hit.source,
                        scrollbar: hit.scrollbar,
                        pointer_origin: hit.scrollbar.local_axis_coordinate(hit.local_point),
                        viewport_to_local: hit.viewport_to_local,
                    });
                }
                part => {
                    let target = match part {
                        moli_layout::LayoutScrollbarPart::BackButton => {
                            hit.scrollbar.line_target(false)
                        }
                        moli_layout::LayoutScrollbarPart::ForwardButton => {
                            hit.scrollbar.line_target(true)
                        }
                        moli_layout::LayoutScrollbarPart::BackTrack => {
                            hit.scrollbar.page_target(false)
                        }
                        moli_layout::LayoutScrollbarPart::ForwardTrack => {
                            hit.scrollbar.page_target(true)
                        }
                        moli_layout::LayoutScrollbarPart::Thumb => unreachable!(),
                    };
                    self.with_default_context_scope(|scope, runtime_ptr| {
                        perform_scrollbar_scroll_default_action(
                            scope,
                            runtime_ptr,
                            hit.source,
                            hit.scrollbar.axis,
                            f64::from(target),
                        );
                        Ok(())
                    })?;
                }
            }
        }
        Ok(input_dispatch_outcome(true))
    }

}
