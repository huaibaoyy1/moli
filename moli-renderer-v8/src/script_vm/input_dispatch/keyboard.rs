impl ScriptVm {
    pub(crate) fn insert_text_into_active_control(&mut self, text: &str) -> Result<bool> {
        let handle = self
            .document_runtime
            .active_element_handle()
            .or_else(|| self.document_runtime.document_focus_fallback_handle());
        let Some(handle) = handle else {
            return Ok(false);
        };

        let result = self.with_default_context_scope(|scope, runtime_ptr| {
            if is_text_control(unsafe { &*runtime_ptr }, handle) {
                let _ = replace_text_control_selection(
                    scope,
                    runtime_ptr,
                    handle,
                    text,
                    TextEditInputType::InsertText,
                );
                return Ok(true);
            }
            let runtime = unsafe { &*runtime_ptr };
            let Some(editing_host) = contenteditable_editing_host(runtime, handle) else {
                return Ok(false);
            };
            Ok(replace_contenteditable_selection(
                scope,
                runtime_ptr,
                editing_host,
                text,
                TextEditInputType::InsertText,
            ))
        });
        self.finish_input_command_checkpoint(result)
    }

    pub(crate) fn dispatch_key_event(
        &mut self,
        event_name: &str,
        key: &str,
        code: &str,
        text: &str,
        modifiers: u8,
        auto_repeat: bool,
        should_insert_text: bool,
    ) -> Result<RendererInputDispatchOutcome> {
        if event_name == "keypress" && self.suppress_next_keypress_after_canceled_raw_keydown {
            self.suppress_next_keypress_after_canceled_raw_keydown = false;
            return Ok(input_dispatch_outcome(false));
        }
        if matches!(event_name, "keydown" | "keyup") {
            self.suppress_next_keypress_after_canceled_raw_keydown = false;
        }

        let _current_input_event = CurrentInputEventScope::enter(
            Rc::clone(&self._context_host),
            CurrentInputEvent::keyboard(key, modifiers),
        );
        if event_name == "keydown" && key != "Escape" && !is_modifier_key(key) {
            self._context_host.borrow_mut().notify_user_activation();
        }
        let handle = self
            .document_runtime
            .active_element_handle()
            .or_else(|| self.document_runtime.document_focus_fallback_handle());
        let Some(handle) = handle else {
            return Ok(input_dispatch_outcome(false));
        };

        let key_lower = key.to_ascii_lowercase();
        let alt = modifiers & 1 == 1;
        let ctrl = modifiers & 2 == 2;
        let meta = modifiers & 4 == 4;
        let shift = modifiers & 8 == 8;
        let canceled_raw_keydown = Cell::new(false);

        let result = self.with_default_context_scope(|scope, runtime_ptr| {
            let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, handle)? else { return Ok(input_dispatch_outcome(false)); };
            let scope = &mut v8::ContextScope::new(scope, context);
            let Some(event) = construct_keyboard_event(
                scope,
                event_name,
                key,
                code,
                alt,
                ctrl,
                meta,
                shift,
                auto_repeat,
            ) else {
                return Ok(input_dispatch_outcome(false));
            };
            let dispatched = dispatch_public_event(scope, runtime_ptr, handle, event);
            if !dispatched.allows_default() {
                if event_name == "keydown" && !should_insert_text {
                    canceled_raw_keydown.set(true);
                }
                return Ok(input_dispatch_outcome(false));
            }

            // Combined keydown/text input includes a cancelable keypress before
            // editing. Keep both events in this input turn; an explicit char
            // command already dispatched keypress and must not emit it twice.
            let handle = if event_name == "keydown" && should_insert_text && !text.is_empty() {
                // Like Blink's KeyboardEventManager, resolve focus again after
                // keydown listeners before targeting the character event.
                let runtime = unsafe { &*runtime_ptr };
                let Some(handle) = runtime
                    .active_element_handle()
                    .or_else(|| runtime.document_focus_fallback_handle())
                else {
                    return Ok(input_dispatch_outcome(false));
                };
                let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, handle)? else { return Ok(input_dispatch_outcome(false)); };
                let scope = &mut v8::ContextScope::new(scope, context);
                let Some(keypress) = construct_keyboard_event(
                    scope,
                    "keypress",
                    key,
                    code,
                    alt,
                    ctrl,
                    meta,
                    shift,
                    auto_repeat,
                ) else {
                    return Ok(input_dispatch_outcome(false));
                };
                if !dispatch_public_event(scope, runtime_ptr, handle, keypress).allows_default() {
                    return Ok(input_dispatch_outcome(false));
                }
                handle
            } else {
                handle
            };

            let Some(context) = crate::native_bridge::element::native_input_context(scope, unsafe { &mut *runtime_ptr }, handle)? else { return Ok(input_dispatch_outcome(false)); };
            let scope = &mut v8::ContextScope::new(scope, context);
            let runtime = unsafe { &mut *runtime_ptr };
            let target = key_target_info(runtime, handle);

            let is_enter_key = key_lower == "enter" || (should_insert_text && text == "\r");
            if is_enter_key {
                let is_character_phase =
                    should_insert_text && matches!(event_name, "keydown" | "keypress");
                if target.is_textarea && is_character_phase {
                    return Ok(input_dispatch_outcome(replace_text_control_selection(
                        scope,
                        runtime_ptr,
                        handle,
                        "\n",
                        TextEditInputType::InsertLineBreak,
                    )));
                }
                if is_character_phase
                    && let Some(outcome) = perform_implicit_submission_from_control(
                        scope,
                        runtime_ptr,
                        handle,
                        modifiers,
                    )
                {
                    return Ok(outcome);
                }
                if event_name == "keydown" && (target.is_button_like || target.is_anchor_like) {
                    return Ok(activate_handle_via_click_with_detail_and_modifiers(
                        scope,
                        runtime_ptr,
                        handle,
                        0.0,
                        0.0,
                        0,
                        0,
                        0,
                        modifiers,
                    ));
                }
            }

            if should_insert_text {
                if text.is_empty() {
                    return Ok(input_dispatch_outcome(true));
                }
                if target.is_text_control {
                    return Ok(input_dispatch_outcome(replace_text_control_selection(
                        scope,
                        runtime_ptr,
                        handle,
                        text,
                        TextEditInputType::InsertText,
                    )));
                }
                if let Some(editing_host) = contenteditable_editing_host(runtime, handle) {
                    return Ok(input_dispatch_outcome(replace_contenteditable_selection(
                        scope,
                        runtime_ptr,
                        editing_host,
                        text,
                        TextEditInputType::InsertText,
                    )));
                }
                return Ok(input_dispatch_outcome(true));
            }

            if event_name == "keyup" && is_space_key(&key_lower) {
                if target.is_checkbox || target.is_button_like || target.is_radio {
                    return Ok(activate_handle_via_click_with_detail_and_modifiers(
                        scope,
                        runtime_ptr,
                        handle,
                        0.0,
                        0.0,
                        0,
                        0,
                        0,
                        modifiers,
                    ));
                }
                return Ok(input_dispatch_outcome(true));
            }

            if event_name != "keydown" {
                return Ok(input_dispatch_outcome(true));
            }

            if target.is_radio
                && matches!(
                    key_lower.as_str(),
                    "arrowdown"
                        | "down"
                        | "arrowright"
                        | "right"
                        | "arrowup"
                        | "up"
                        | "arrowleft"
                        | "left"
                )
            {
                let radios = radio_group_members(runtime, handle);
                if radios.is_empty() {
                    return Ok(input_dispatch_outcome(true));
                }
                let current_index = radios.iter().position(|candidate| *candidate == handle);
                let delta = if matches!(
                    key_lower.as_str(),
                    "arrowdown" | "down" | "arrowright" | "right"
                ) {
                    1usize
                } else {
                    radios.len() - 1
                };
                let next_index = current_index
                    .map(|index| (index + delta) % radios.len())
                    .unwrap_or(0);
                let next_handle = radios[next_index];
                let already_checked = runtime
                    .dom_host()
                    .node(next_handle)
                    .and_then(Node::as_element)
                    .is_some_and(|element| element.checked());
                if !already_checked {
                    let _ = runtime.set_checked_state(scope, runtime_ptr, next_handle, true);
                    if let Some(event) = construct_simple_event(scope, "input", true, false, false)
                    {
                        let _ = dispatch_public_event(scope, runtime_ptr, next_handle, event);
                    }
                    if let Some(event) = construct_simple_event(scope, "change", true, false, false)
                    {
                        let _ = dispatch_public_event(scope, runtime_ptr, next_handle, event);
                    }
                }
                update_focus(scope, runtime_ptr, Some(next_handle));
                return Ok(input_dispatch_outcome(true));
            }

            if target.is_select
                && matches!(key_lower.as_str(), "arrowdown" | "down" | "arrowup" | "up")
            {
                let options = runtime.dom_host().select_option_elements(handle);
                if options.is_empty() {
                    return Ok(input_dispatch_outcome(true));
                }
                let current_index = options
                    .iter()
                    .position(|candidate| {
                        runtime
                            .dom_host()
                            .node(*candidate)
                            .and_then(Node::as_element)
                            .is_some_and(|element| element.selected())
                    })
                    .unwrap_or(0);
                let step: i32 = if matches!(key_lower.as_str(), "arrowdown" | "down") {
                    1
                } else {
                    -1
                };
                let mut next_index = current_index as i32;
                loop {
                    let candidate = next_index + step;
                    if candidate < 0 || candidate >= options.len() as i32 {
                        next_index = current_index as i32;
                        break;
                    }
                    next_index = candidate;
                    if !option_is_disabled(runtime, options[next_index as usize]) {
                        break;
                    }
                }
                if next_index as usize == current_index {
                    return Ok(input_dispatch_outcome(true));
                }
                for (index, option) in options.iter().copied().enumerate() {
                    let _ = runtime.set_selected_state(
                        scope,
                        runtime_ptr,
                        option,
                        index == next_index as usize,
                    );
                }
                let _ = runtime.set_select_explicit_none(scope, runtime_ptr, handle, false);
                if let Some(event) = construct_simple_event(scope, "input", true, false, false) {
                    let _ = dispatch_public_event(scope, runtime_ptr, handle, event);
                }
                if let Some(event) = construct_simple_event(scope, "change", true, false, false) {
                    let _ = dispatch_public_event(scope, runtime_ptr, handle, event);
                }
                return Ok(input_dispatch_outcome(true));
            }

            if target.is_text_control && matches!(key_lower.as_str(), "backspace" | "delete") {
                return Ok(input_dispatch_outcome(replace_text_control_selection(
                    scope,
                    runtime_ptr,
                    handle,
                    "",
                    if key_lower == "backspace" {
                        TextEditInputType::DeleteContentBackward
                    } else {
                        TextEditInputType::DeleteContentForward
                    },
                )));
            }

            if target.is_text_control && (ctrl || meta) && key_lower == "a" {
                let value_len = utf16_len(&text_control_value(runtime, handle)) as u32;
                let _ = text_control_set_selection_range_internal(
                    scope,
                    runtime_ptr,
                    handle,
                    0,
                    value_len,
                );
                return Ok(input_dispatch_outcome(true));
            }

            if (ctrl || meta)
                && key_lower == "a"
                && let Some(editing_host) = contenteditable_editing_host(runtime, handle)
            {
                return Ok(input_dispatch_outcome(select_contenteditable_contents(
                    scope,
                    editing_host,
                )));
            }

            if matches!(key_lower.as_str(), "backspace" | "delete")
                && let Some(editing_host) = contenteditable_editing_host(runtime, handle)
            {
                return Ok(input_dispatch_outcome(replace_contenteditable_selection(
                    scope,
                    runtime_ptr,
                    editing_host,
                    "",
                    if key_lower == "backspace" {
                        TextEditInputType::DeleteContentBackward
                    } else {
                        TextEditInputType::DeleteContentForward
                    },
                )));
            }

            if target.is_text_control
                && matches!(
                    key_lower.as_str(),
                    "arrowleft" | "left" | "arrowright" | "right" | "home" | "end"
                )
            {
                let value_units = utf16_units(&text_control_value(runtime, handle));
                let value_len = value_units.len() as u32;
                let (start, end, direction) = current_selection_state(runtime, handle);
                let start = utf16_scalar_boundary_at_or_after(&value_units, start as usize) as u32;
                let end = utf16_scalar_boundary_at_or_after(&value_units, end as usize) as u32;
                if shift {
                    let (anchor, focus) = match direction.as_str() {
                        "backward" => (end, start),
                        "forward" => (start, end),
                        _ => (end, end),
                    };
                    let next_focus = match key_lower.as_str() {
                        "arrowleft" | "left" => {
                            utf16_previous_scalar_boundary(&value_units, focus as usize) as u32
                        }
                        "arrowright" | "right" => {
                            utf16_next_scalar_boundary(&value_units, focus as usize) as u32
                        }
                        "home" => 0,
                        "end" => value_len,
                        _ => focus,
                    };
                    if next_focus == focus
                        && matches!(
                            key_lower.as_str(),
                            "arrowleft" | "left" | "arrowright" | "right"
                        )
                    {
                        return Ok(input_dispatch_outcome(true));
                    }
                    let (next_start, next_end, next_direction) = if next_focus < anchor {
                        (next_focus, anchor, "backward")
                    } else if next_focus > anchor {
                        (anchor, next_focus, "forward")
                    } else {
                        (anchor, anchor, "none")
                    };
                    let _ = text_control_set_selection_range_with_direction_internal(
                        scope,
                        runtime_ptr,
                        handle,
                        next_start,
                        next_end,
                        next_direction,
                    );
                    return Ok(input_dispatch_outcome(true));
                }
                let caret = match key_lower.as_str() {
                    "arrowleft" | "left" => {
                        if start != end {
                            start
                        } else {
                            utf16_previous_scalar_boundary(&value_units, start as usize) as u32
                        }
                    }
                    "arrowright" | "right" => {
                        if start != end {
                            end
                        } else {
                            utf16_next_scalar_boundary(&value_units, end as usize) as u32
                        }
                    }
                    "home" => 0,
                    "end" => value_len,
                    _ => end,
                };
                if start == end
                    && caret == start
                    && matches!(
                        key_lower.as_str(),
                        "arrowleft" | "left" | "arrowright" | "right"
                    )
                {
                    return Ok(input_dispatch_outcome(true));
                }
                let _ = text_control_set_selection_range_internal(
                    scope,
                    runtime_ptr,
                    handle,
                    caret,
                    caret,
                );
                return Ok(input_dispatch_outcome(true));
            }

            Ok(input_dispatch_outcome(true))
        });
        if canceled_raw_keydown.get() {
            self.suppress_next_keypress_after_canceled_raw_keydown = true;
        }
        self.finish_input_event_dispatch_turn(result)
    }
}

/// 按键值本身是否为修饰键（UI Events key 值表的 modifier keys），这类 keydown 不触发 user activation。
fn is_modifier_key(key: &str) -> bool {
    matches!(key, "Alt" | "AltGraph" | "CapsLock" | "Control" | "Fn" | "FnLock" | "Hyper" | "Meta" | "NumLock" | "ScrollLock" | "Shift" | "Super" | "Symbol" | "SymbolLock" | "Accel" | "ShiftLevel5")
}
