pub(crate) struct RuntimeMutationApplyResult {
    changed: bool,
    meta_refresh_candidates: Vec<MetaRefreshNavigation>,
    meta_referrer_policies: Vec<(DomHandle, String)>,
    #[cfg(feature = "devtools-protocol")]
    devtools_dom_mutations: Vec<super::devtools_mutations::DevToolsDomMutationFact>,
    runtime_script_start_candidates: Vec<crate::mutation_coordinator::RuntimeScriptStartCandidate>,
    removed_open_popovers: Vec<DomHandle>,
    changed_slots: Vec<DomHandle>,
    stylesheet_owner_changes: Vec<crate::dom::native::DomStylesheetOwnerChange>,
    inline_style_attribute_csp_mutations: Vec<InlineStyleAttributeCspMutation>,
    connected_style_csp_roots: Vec<DomHandle>,
}

#[derive(Clone, Debug)]
pub(super) struct InlineStyleAttributeCspMutation {
    target: DomHandle,
    new_value: Option<String>,
}

impl InlineStyleAttributeCspMutation {
    pub(super) fn target(&self) -> DomHandle {
        self.target
    }

    pub(super) fn new_value(&self) -> Option<&str> {
        self.new_value.as_deref()
    }
}

/// 一次 DOM 改动里要按内容安全策略检查的 `style` 属性与新接入的子树。
#[derive(Default)]
pub(crate) struct StyleCspMutations {
    pub(super) attributes: Vec<InlineStyleAttributeCspMutation>,
    pub(super) connected_roots: Vec<DomHandle>,
}

impl StyleCspMutations {
    pub(crate) fn from_effects(
        dom_host: &crate::dom::native::DomHost,
        effects: &DomMutationEffects,
    ) -> Self {
        let attributes = effects
            .style()
            .attribute_mutations()
            .iter()
            .filter(|mutation| {
                mutation.namespace().is_none()
                    && dom_host
                        .node(mutation.target())
                        .and_then(Node::as_element)
                        .is_some_and(|element| {
                            element
                                .normalized_attribute_name(mutation.local_name())
                                .eq_ignore_ascii_case("style")
                        })
            })
            .map(|mutation| InlineStyleAttributeCspMutation {
                target: mutation.target(),
                new_value: mutation.new_value().map(str::to_owned),
            })
            .collect();
        let mut connected_roots = effects.tree().connected_roots().to_vec();
        for &root in effects.scripts().connected_roots() {
            if !connected_roots.contains(&root) {
                connected_roots.push(root);
            }
        }
        Self {
            attributes,
            connected_roots,
        }
    }
}

/// Consumes runtime/V8 followups only after the low-level mutation function
/// has returned and released all mutable `DomHost` and coordinator borrows.
pub(super) fn finish_runtime_mutation_effects(
    runtime: &mut DocumentRuntime,
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    result: RuntimeMutationApplyResult,
) -> bool {
    let RuntimeMutationApplyResult {
        changed,
        meta_refresh_candidates,
        meta_referrer_policies,
        #[cfg(feature = "devtools-protocol")]
        devtools_dom_mutations,
        runtime_script_start_candidates,
        removed_open_popovers,
        changed_slots,
        stylesheet_owner_changes,
        inline_style_attribute_csp_mutations,
        connected_style_csp_roots,
    } = result;

    #[cfg(feature = "devtools-protocol")]
    runtime.queue_devtools_dom_mutations(devtools_dom_mutations);

    if !meta_referrer_policies.is_empty() {
        unsafe { &mut *host_ptr }.apply_meta_referrer_policies(meta_referrer_policies);
    }
    if let Some(scheduled) = runtime.note_top_level_meta_refresh_candidates(meta_refresh_candidates)
    {
        let delay_ms = scheduled.navigation.delay_ms;
        let url = scheduled.navigation.url.clone();
        let owner = scheduled.owner;
        let (task, ready_at) = scheduled.into_internal_loading_task();
        tracing::debug!(
            owner = ?owner,
            %url,
            delay_ms,
            ?ready_at,
            "rescheduled top-level meta refresh after a DOM mutation"
        );
        if unsafe { &*host_ptr }
            .page_internal_loading_sender()
            .schedule_at(task, ready_at)
            .is_err()
        {
            tracing::debug!("dropped meta refresh because its Page source closed");
        }
    }

    for candidate in runtime_script_start_candidates {
        finish_runtime_script_start_candidate(runtime, scope, host_ptr, candidate);
    }

    for popover in removed_open_popovers {
        crate::native_bridge::element::dispatch_popover_removal_events(scope, host_ptr, popover);
    }
    unsafe { &mut *host_ptr }.queue_slotchange_events(scope, &changed_slots);

    if changed {
        runtime.apply_style_csp_mutation_followups(
            scope,
            host_ptr,
            &inline_style_attribute_csp_mutations,
            &connected_style_csp_roots,
            &stylesheet_owner_changes,
        );
    }
    runtime.apply_pending_stylesheet_source_css_projections(scope, host_ptr);
    if changed && !stylesheet_owner_changes.is_empty() {
        let mut prime_result = ConnectedStyleLoadPrimeResult::default();
        let prepared_owner_changes =
            runtime.prepare_stylesheet_owner_runtime_changes(&stylesheet_owner_changes);
        let (canceled_load_event_bindings, prepared_owner_changes) =
            prepared_owner_changes.into_parts();
        for binding in canceled_load_event_bindings {
            let settled = unsafe { &mut *host_ptr }.settle_main_style_load_event(binding);
            tracing::debug!(
                owner = ?binding.owner(),
                element = ?binding.element(),
                load_delay_token = ?binding.load_delay_token(),
                settled,
                "settled invalidated connected-style lease at mutation commit"
            );
        }
        for prepared_owner_change in prepared_owner_changes {
            let owner = prepared_owner_change.owner();
            if let Some(url) = prepared_owner_change.cached_linked_stylesheet_url() {
                let _ = unsafe { &mut *host_ptr }
                    .install_cached_linked_stylesheet_for_owner(owner, url);
            }
            let inline_source = unsafe { &*host_ptr }.owner_style_sheet_processing_source(owner);
            let prepared_loads = runtime.prepare_connected_style_loads(owner, false);
            for prepared_load in prepared_loads {
                // A native DOM callback already owns this exact live host.
                // Commit touches only FrameOwnerStore and never dereferences
                // the runtime pointer; apply resumes after that borrow ends.
                let event_admission = unsafe { &mut *host_ptr }
                    .commit_connected_style_load_event_plan(prepared_load.event_plan());
                let Some(event_admission) = event_admission else {
                    tracing::debug!(
                        owner = ?prepared_load.owner(),
                        "discarded mutation connected-style plan rejected by the current main Document"
                    );
                    continue;
                };
                debug_assert_eq!(prepared_load.owner(), owner);
                prime_result.extend(runtime.apply_prepared_connected_style_load(
                    prepared_load,
                    inline_source.clone(),
                    event_admission,
                    host_ptr,
                ));
            }
        }
        crate::native_bridge::document::apply_stylesheet_owner_css_projections(
            scope,
            unsafe { &*host_ptr },
            &stylesheet_owner_changes,
        );
        let completed_clients = prime_result.take_completed_stylesheet_clients();
        runtime.settle_stylesheet_link_clients_in_current_scope(scope, host_ptr, completed_clients);
        runtime
            .pending_connected_style_load_prime_result
            .extend(prime_result);
    }
    changed
}

pub(super) fn finish_runtime_script_start_candidate(
    runtime: &mut DocumentRuntime,
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    candidate: crate::mutation_coordinator::RuntimeScriptStartCandidate,
) {
    let node = candidate.into_node();
    let Some(owner_document_handle) = runtime.dom_host.owner_document_handle(node) else {
        return;
    };
    if owner_document_handle != runtime.dom_host.document_handle() {
        start_connected_child_document_script(
            runtime,
            scope,
            host_ptr,
            node,
            owner_document_handle,
        );
        return;
    }
    let wrapper = unsafe { &mut *host_ptr }
        .native_bridge_mut()
        .wrap_handle(scope, host_ptr, node);
    let Some(wrapper) = wrapper else {
        return;
    };

    let host_script_handle = native_bridge::script_handle(scope, wrapper).unwrap_or_else(|| {
        let handle = format!("dynamic-script-native-{}", node.index());
        native_bridge::set_script_handle(scope, wrapper, &handle);
        handle
    });
    let Some(plan) = runtime.host_plan_script_start(node, &host_script_handle) else {
        return;
    };
    match unsafe { &mut *host_ptr }.commit_current_main_runtime_script_start(scope, runtime, plan) {
        Ok(Some(committed)) => {
            execute_committed_inline_classic_script(runtime, scope, host_ptr, committed);
        }
        Ok(None) => {}
        Err(message) => {
            if let Some(message) = v8::String::new(scope, &message) {
                let exception = v8::Exception::error(scope, message);
                scope.throw_exception(exception);
            }
        }
    }
}

fn start_connected_child_document_script(
    runtime: &mut DocumentRuntime,
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    node: DomHandle,
    owner_document_handle: DomHandle,
) {
    use crate::host::{
        RuntimeScriptStartDecision, ScriptElementLoader, ScriptElementLoaderOptions,
    };
    let (preparation, decision) = ScriptElementLoader::prepare(
        &mut runtime.dom_host,
        &runtime.document,
        node,
        ScriptElementLoaderOptions::with_scripting_enabled(
            unsafe { &*host_ptr }.document_scripting_enabled(owner_document_handle),
        ),
    )
    .into_parts();
    match decision {
        RuntimeScriptStartDecision::Skip { commit_start, .. } => {
            if commit_start {
                let _ = runtime.dom_host.set_script_already_started(node, true);
            }
        }
        RuntimeScriptStartDecision::ExecuteInlineClassic { source } => {
            if let Err(error) = unsafe { &mut *host_ptr }
                .execute_child_dynamic_inline_classic_script_on_current_stack(
                    scope,
                    owner_document_handle,
                    node,
                    source,
                )
            {
                // Script exceptions are reported in the child Window. They do
                // not escape from the DOM operation that inserted the element.
                tracing::debug!(%error, "child dynamic inline classic script failed");
            }
        }
        RuntimeScriptStartDecision::Queue {
            source,
            kind,
            mode,
            source_kind,
        } => {
            match unsafe { &mut *host_ptr }
                .queue_child_dynamic_external_classic_script_for_current_document(
                    scope,
                    owner_document_handle,
                    node,
                    &preparation,
                    &source,
                    kind,
                    mode,
                    source_kind,
                ) {
                Ok(true) => {}
                Ok(false) => tracing::debug!(
                    node = ?node,
                    owner_document_handle = ?owner_document_handle,
                    kind = ?kind,
                    mode = ?mode,
                    source_kind = ?source_kind,
                    "child runtime script has no supported current-document queue"
                ),
                Err(error) => tracing::warn!(
                    node = ?node,
                    owner_document_handle = ?owner_document_handle,
                    %error,
                    "failed to prepare child runtime external classic script"
                ),
            }
        }
        RuntimeScriptStartDecision::RegisterImportMap { .. }
        | RuntimeScriptStartDecision::RejectExternalImportMap
        | RuntimeScriptStartDecision::QueueFailed { .. } => {}
    }
}

/// 在当前调用栈同步执行刚插入主文档的内联经典脚本。
///
/// 编译或运行抛错时在 `document.currentScript` 仍指向该脚本期间向 `window` 派发 `error`，不会把异常传给执行插入操作的代码。
fn execute_committed_inline_classic_script(
    runtime: &mut DocumentRuntime,
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    committed: crate::host::CommittedInlineClassicScript,
) {
    let (node, host_script_handle, source) = committed.into_parts();
    let nonce =
        crate::host::script_element_nonce_for_csp(&runtime.dom_host, node).map(str::to_owned);
    let request = crate::content_security_policy::ContentSecurityPolicyScriptElementRequest {
        nonce: nonce.as_deref(),
        integrity: None,
        parser_inserted: false,
    };
    let Some(source) = crate::native_bridge::element::inline_script_source_for_execution(
        scope, host_ptr, node, &source, request,
    ) else {
        return;
    };
    unsafe { &mut *host_ptr }.push_current_inline_script(node);
    let result = crate::script_vm::execute_source_text_on_current_stack(scope, &source, None, None, 0, None, false);
    unsafe { &mut *host_ptr }.pop_current_inline_script(node);
    if result.is_ok() {
        let _ = runtime.enqueue_script_event_lifecycle_work(
            crate::host::ScriptEventKind::Load,
            &host_script_handle,
        );
    }
}

pub(super) fn prepare_runtime_mutation_effects(
    dom_host: &DomHost,
    document_url: &Url,
    effects: &DomMutationEffects,
    options: RuntimeMutationOptions,
) -> RuntimeMutationApplyResult {
    let stylesheet_owner_changes = effects.stylesheet_owners().changes().to_vec();
    let meta_refresh_candidates = super::meta_refresh::meta_refresh_navigations_from_mutation(
        dom_host,
        effects,
        document_url,
    );
    let meta_referrer_policies =
        super::meta_refresh::meta_referrer_policies_from_mutation(dom_host, effects);
    let StyleCspMutations {
        attributes: inline_style_attribute_csp_mutations,
        connected_roots: connected_style_csp_roots,
    } = if options.check_inline_style_csp {
        StyleCspMutations::from_effects(dom_host, effects)
    } else {
        StyleCspMutations::default()
    };
    #[cfg(feature = "devtools-protocol")]
    let devtools_dom_mutations =
        super::devtools_mutations::capture_devtools_dom_mutation_facts(dom_host, effects);
    RuntimeMutationApplyResult {
        changed: effects.did_change(),
        meta_refresh_candidates,
        meta_referrer_policies,
        #[cfg(feature = "devtools-protocol")]
        devtools_dom_mutations,
        runtime_script_start_candidates: Vec::new(),
        removed_open_popovers: effects.tree().removed_open_popovers().to_vec(),
        changed_slots: effects.slots().changed_slots().to_vec(),
        stylesheet_owner_changes,
        inline_style_attribute_csp_mutations,
        connected_style_csp_roots,
    }
}

pub(super) fn apply_runtime_mutation_effects_to_dom_host(
    mutations: &mut MutationCoordinator,
    document: &HostDocumentState,
    scripts: &mut HostScriptScheduler,
    events: &mut HostEventTargetRegistry,
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    dom_host: &mut DomHost,
    effects: DomMutationEffects,
    options: RuntimeMutationOptions,
) -> RuntimeMutationApplyResult {
    let cpu_profile_enabled = moli_trace::cpu_profile_enabled();
    let total_started = cpu_profile_enabled.then(Instant::now);
    let preparation_started = cpu_profile_enabled.then(Instant::now);
    let mut result = prepare_runtime_mutation_effects(dom_host, document.url(), &effects, options);
    let preparation_us = preparation_started
        .map(|started| started.elapsed().as_micros())
        .unwrap_or_default();
    let started = dom_binding_timing_started();
    let mutation_result =
        mutations.apply(scope, host_ptr, dom_host, scripts, events, effects, options);
    if let Some(started) = total_started {
        let total_us = started.elapsed().as_micros();
        if total_us >= 500 {
            tracing::info!(
                target: "moli_cpu_profile",
                stage = "apply_runtime_mutation_effects",
                preparation_us,
                coordinator_us = total_us.saturating_sub(preparation_us),
                total_us,
            );
        }
    }
    record_dom_binding_timing("mutation.apply", started);
    result.changed = mutation_result.changed;
    result.runtime_script_start_candidates = mutation_result.runtime_script_start_candidates;
    result
}

fn should_dispatch_attribute_changed_for_set(
    changed: bool,
    old_value: Option<&str>,
    new_value: &str,
) -> bool {
    // DOM attribute setters still enqueue custom-element reactions when an
    // existing attribute is set to the same serialized value. This matches
    // Chromium and WPT custom-elements/reactions same-value expectations.
    changed || old_value == Some(new_value)
}

fn style_state_impact_for_attribute_mutation(
    host: &DomHost,
    handle: DomHandle,
    namespace: Option<&str>,
    name: &str,
) -> StyloElementState {
    namespace
        .is_none()
        .then(|| style_engine::normalized_style_attribute_name(host, handle, name))
        .as_deref()
        .map(style_state_impact_for_attribute)
        .unwrap_or_else(StyloElementState::empty)
}

fn style_state_impact_for_attribute(name: &str) -> StyloElementState {
    if name == "checked" || name == "selected" {
        return StyloElementState::CHECKED
            | StyloElementState::DEFAULT
            | StyloElementState::VALIDITY_STATES;
    }
    if name == "disabled" {
        return StyloElementState::DISABLED
            | StyloElementState::ENABLED
            | StyloElementState::VALIDITY_STATES;
    }
    if name == "required" {
        return StyloElementState::REQUIRED
            | StyloElementState::OPTIONAL_
            | StyloElementState::VALIDITY_STATES;
    }
    if name == "readonly" {
        return StyloElementState::READONLY
            | StyloElementState::READWRITE
            | StyloElementState::INRANGE
            | StyloElementState::OUTOFRANGE
            | StyloElementState::VALIDITY_STATES;
    }
    if name == "contenteditable" {
        return StyloElementState::READONLY | StyloElementState::READWRITE;
    }
    if name == "placeholder" {
        return StyloElementState::PLACEHOLDER_SHOWN;
    }
    if name == "min" || name == "max" || name == "step" {
        return StyloElementState::INRANGE
            | StyloElementState::OUTOFRANGE
            | StyloElementState::VALIDITY_STATES;
    }
    if name == "pattern" {
        return StyloElementState::VALIDITY_STATES;
    }
    if name == "type" {
        return StyloElementState::CHECKED
            | StyloElementState::INDETERMINATE
            | StyloElementState::LTR
            | StyloElementState::PLACEHOLDER_SHOWN
            | StyloElementState::READONLY
            | StyloElementState::READWRITE
            | StyloElementState::REQUIRED
            | StyloElementState::RTL
            | StyloElementState::OPTIONAL_
            | StyloElementState::INRANGE
            | StyloElementState::OUTOFRANGE
            | StyloElementState::VALIDITY_STATES;
    }
    if name == "value" {
        return StyloElementState::PLACEHOLDER_SHOWN
            | StyloElementState::LTR
            | StyloElementState::RTL
            | StyloElementState::INRANGE
            | StyloElementState::OUTOFRANGE
            | StyloElementState::VALIDITY_STATES;
    }
    if name == "dir" {
        return StyloElementState::LTR
            | StyloElementState::RTL
            | StyloElementState::HAS_DIR_ATTR
            | StyloElementState::HAS_DIR_ATTR_LTR
            | StyloElementState::HAS_DIR_ATTR_RTL
            | StyloElementState::HAS_DIR_ATTR_LIKE_AUTO;
    }
    StyloElementState::empty()
}

fn push_state_impact(
    impacts: &mut Vec<(DomHandle, StyloElementState)>,
    handle: DomHandle,
    state: StyloElementState,
) {
    if let Some((_, existing_state)) = impacts
        .iter_mut()
        .find(|(existing_handle, _)| *existing_handle == handle)
    {
        *existing_state |= state;
    } else {
        impacts.push((handle, state));
    }
}

fn is_disableable_descendant_for_fieldset(element: &Element) -> bool {
    matches!(
        element.local_name(),
        "button" | "fieldset" | "input" | "select" | "textarea" | "option" | "optgroup"
    )
}

fn is_disableable_descendant_for_select(element: &Element) -> bool {
    matches!(element.local_name(), "option" | "optgroup")
}

fn is_disableable_descendant_for_optgroup(element: &Element) -> bool {
    element.local_name() == "option"
}

impl DocumentRuntime {
    fn note_attribute_layout_activity(
        &self,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        attribute_name: &str,
    ) {
        if attribute_name.eq_ignore_ascii_case("style") {
            unsafe { &mut *host_ptr }.note_element_inline_style_subtree_activity(handle);
        }
    }
}

fn dom_binding_timing_started() -> Option<Instant> {
    moli_trace::dom_binding_timing_enabled().then(Instant::now)
}

fn record_dom_binding_timing(op: &'static str, started: Option<Instant>) {
    if let Some(started) = started {
        moli_trace::record_dom_binding_operation(op, started.elapsed());
    }
}

fn attribute_operation_for_handle(
    dom_host: &DomHost,
    default_op: &'static str,
    handle: DomHandle,
    name: &str,
) -> &'static str {
    if !dom_host.is_html_element_named(handle, "script") {
        return default_op;
    }
    if name.eq_ignore_ascii_case("src") {
        "dom.setAttribute.scriptSrc"
    } else if name.eq_ignore_ascii_case("async") {
        "dom.setAttribute.scriptAsync"
    } else {
        default_op
    }
}

fn trace_resource_dom_mutation(
    dom_host: &DomHost,
    op: &str,
    handle: DomHandle,
    attr_name: Option<&str>,
    attr_value: Option<&str>,
) {
    let Some(element) = dom_host.node(handle).and_then(Node::as_element) else {
        return;
    };
    let local_name = element.local_name();
    let should_trace = matches!(local_name, "script" | "link" | "style")
        || attr_name.is_some_and(|name| matches!(name, "src" | "href" | "rel" | "as" | "type"));
    if !should_trace {
        return;
    }
    let src = element.attribute("src").unwrap_or_default();
    let href = element.attribute("href").unwrap_or_default();
    let rel = element.attribute("rel").unwrap_or_default();
    let value = attr_value.unwrap_or_default();
    debug!(
        %op,
        handle = ?handle,
        local_name,
        attr_name,
        attr_value = value,
        src,
        href,
        rel,
        "resource DOM mutation"
    );
}
