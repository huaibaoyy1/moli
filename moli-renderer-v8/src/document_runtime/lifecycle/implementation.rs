use super::*;
use crate::module_script_continuation::ModuleScriptContinuationStore;
use crate::page_task_queue::PostParsePageOwnedWork;

mod document_processing;
mod post_parse_owner;
#[cfg(test)]
use post_parse_owner::PostParsePageTaskPopBlocker;

const IMAGE_PRIORITY_BOOST_TARGET: usize = 5;
const SMALL_IMAGE_MAX_AREA: f64 = 10_000.0;

fn image_dimension_for_priority_boost(value: Option<&str>) -> Option<f64> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    let dimension = value.parse::<f64>().ok()?;
    (dimension.is_finite() && dimension >= 0.0).then_some(dimension)
}

/// 判断图片是否过小而不参与首批提升；参数为 `width`/`height` 属性原文，返回布尔，无错误。预加载扫描器与元素加载共用。
pub(crate) fn image_is_small_for_priority_boost(width: Option<&str>, height: Option<&str>) -> bool {
    // Mirrors Chromium's ResourceFetcher small-image test for the first-N image
    // priority boost. If both dimensions are known, <= 10000px^2 is small. If
    // only one known dimension is zero, it is also small. Unknown dimensions are
    // intentionally treated as non-small so they remain eligible for the
    // first-N boost, matching Chromium's preload-scanner behavior.
    let width = image_dimension_for_priority_boost(width);
    let height = image_dimension_for_priority_boost(height);
    if let (Some(width), Some(height)) = (width, height) {
        return width * height <= SMALL_IMAGE_MAX_AREA;
    }
    width == Some(0.0) || height == Some(0.0)
}

// Document lifecycle state stays owned by `DocumentRuntime`; this module groups
// the host document state accessors, current-script/parser visibility
// bookkeeping, and pending resource-load delivery that feed DCL/load decisions.
impl DocumentRuntime {
    pub(crate) fn retire_v8_execution_state_for_context_teardown(&mut self) {
        self.timeouts = HostTimeoutScheduler::default();
        self.events = HostEventTargetRegistry::default();
        self.script_lifecycle.clear_for_context_teardown();
        self.root_document_parser = None;
        self.document_write_script_preload_scanner = None;
        self.document_write_script_preloads.clear();
        self.pending_parser_blocking_work = None;
        self.pending_parser_post_step_runtime_work = Default::default();
        self.reset_main_parser_continuation_for_document_replacement();
        self.main_document_script_preloads.clear();
    }

    pub(crate) fn bind_main_document_script_preload_store(
        &mut self,
        store: crate::runtime::DocumentScriptPreloadStore,
    ) {
        self.main_document_script_preloads = store;
    }

    pub(crate) fn clear_main_document_script_preload_store(&mut self) {
        self.main_document_script_preloads.clear();
    }

    pub(super) fn bind_main_document_runtime_producer(
        &mut self,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) -> bool {
        self.script_lifecycle
            .scripts_mut()
            .bind_main_document_runtime_producer(owner)
    }

    pub(crate) fn has_main_document_runtime_route(&self) -> bool {
        self.script_lifecycle
            .scripts()
            .has_main_document_runtime_route()
    }

    pub(super) fn bind_stylesheet_task_producer(
        &mut self,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) {
        let sender = self.stylesheet_lifecycle.task_sender.clone();
        let producer = sender.bind_producer(owner);
        let completion_producer = producer.clone();
        self.stylesheet_lifecycle
            .fetches
            .set_completion_publisher(Some(Arc::new(move |completion| {
                let _ = completion_producer.send_blocking_completion(completion);
            })));
        self.stylesheet_lifecycle.task_producer = Some(producer);
    }

    /// Installs every Page task capability for one exact main Document as one
    /// synchronous owner transaction. Callers cannot publish work while only
    /// a subset of the runtime, stylesheet, and parser routes has advanced.
    pub(crate) fn replace_main_document_task_capabilities(
        &mut self,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) -> bool {
        assert_eq!(
            self.main_frame_document_task_owner(),
            Some(owner),
            "main Document task capabilities must match the runtime incarnation"
        );
        let main_runtime_route_bound = self.bind_main_document_runtime_producer(owner);
        self.bind_stylesheet_task_producer(owner);
        self.bind_main_parser_continuation_producer(owner);
        main_runtime_route_bound
    }

    pub(crate) fn enqueue_main_document_completion_recheck(
        &mut self,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) -> bool {
        self.script_lifecycle
            .scripts_mut()
            .enqueue_main_document_completion_recheck(owner)
    }

    pub(crate) fn begin_main_document_completion_recheck_turn(&mut self) {
        self.script_lifecycle
            .scripts_mut()
            .begin_main_document_completion_recheck_turn();
    }

    /// Publish one explicit lifecycle payload through the production
    /// main-Document runtime producer for selected-task tests.
    ///
    /// This helper only replaces the page algorithm that creates the payload;
    /// admission, exact-owner stamping, source selection, body execution and
    /// task completion remain the production path.
    #[cfg(test)]
    pub(crate) fn enqueue_main_document_runtime_lifecycle_work_for_test(
        &mut self,
        work: PostParseLifecycleWork,
    ) {
        self.script_lifecycle
            .scripts_mut()
            .enqueue_post_parse_lifecycle_work(work);
    }

    pub(super) fn stylesheet_fetcher(
        &self,
    ) -> crate::stylesheet_blocking::RendererStylesheetFetcher {
        let authority = self
            .current_document_resource_loader()
            .expect("stylesheet fetch requires its committed Document authority");
        crate::stylesheet_blocking::RendererStylesheetFetcher::new(
            authority,
            self.stylesheet_service_worker_fetch_context(),
        )
    }

    pub(super) fn stylesheet_fetcher_for_owner(
        &self,
        owner: DomHandle,
        host_ptr: *mut JsContextHost,
    ) -> crate::stylesheet_blocking::RendererStylesheetFetcher {
        if host_ptr.is_null() {
            return self.stylesheet_fetcher();
        }
        let host = unsafe { &*host_ptr };
        let scope = host
            .owner_dispatch_scope_for_node(owner)
            .expect("stylesheet owner must have a Document scope");
        let loader = host
            .document_resource_loader_for_dispatch_scope(scope)
            .expect("stylesheet owner must retain its Document authority");
        let client_id = host.service_worker_client_id_for_subresource_owner(scope);
        crate::stylesheet_blocking::RendererStylesheetFetcher::new(
            loader,
            Some(
                crate::stylesheet_blocking::ServiceWorkerStylesheetFetchContext {
                    browser_context_runtime: host.browser_context_runtime(),
                    client_id,
                },
            ),
        )
    }

    pub(super) fn speculative_stylesheet_fetcher(
        &self,
        request_resource_type: moli_fetch::RequestResourceType,
        link_preload: bool,
    ) -> crate::stylesheet_blocking::RendererStylesheetFetcher {
        let authority = self
            .current_document_resource_loader()
            .expect("stylesheet preload requires its committed Document authority");
        crate::stylesheet_blocking::RendererStylesheetFetcher::for_speculative_preload(
            authority,
            self.stylesheet_service_worker_fetch_context(),
            request_resource_type,
            link_preload,
        )
    }

    fn stylesheet_service_worker_fetch_context(
        &self,
    ) -> Option<crate::stylesheet_blocking::ServiceWorkerStylesheetFetchContext> {
        self.stylesheet_lifecycle
            .service_worker_connected_link_context
            .as_ref()
            .map(
                |context| crate::stylesheet_blocking::ServiceWorkerStylesheetFetchContext {
                    browser_context_runtime: context.browser_context_runtime.clone(),
                    client_id: context.client_id,
                },
            )
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn take_pending_devtools_dom_mutations(
        &mut self,
    ) -> Vec<super::devtools_mutations::DevToolsDomMutationFact> {
        std::mem::take(&mut self.pending_devtools_dom_mutations)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn queue_devtools_dom_mutations(
        &mut self,
        mutations: Vec<super::devtools_mutations::DevToolsDomMutationFact>,
    ) {
        if mutations.is_empty() {
            return;
        }
        self.pending_devtools_dom_mutations.extend(mutations);
    }
    pub(crate) fn has_all_blocking_stylesheets_resolved(&self) -> bool {
        !self.stylesheet_lifecycle.fetches.has_any_pending_entries()
    }

    pub(crate) fn set_cookie_store(
        &mut self,
        cookie_store: moli_cookie_jar::SharedBrowserCookieStore,
    ) {
        self.document.set_cookie_store(cookie_store);
    }

    pub(crate) fn clear_cookie_store(&mut self) {
        self.document.clear_cookie_store();
    }

    pub(crate) fn apply_document_cookie_facade_overrides(
        &mut self,
        overrides: &moli_cookie_jar::BrowserCookieFacadeOverrides,
    ) {
        self.document.apply_cookie_facade_overrides(overrides);
    }

    pub(crate) fn clear_document_cookie_facade_overrides(&mut self) {
        self.document.clear_cookie_facade_overrides();
    }

    pub(crate) fn document_cookie_telemetry_snapshot(
        &self,
    ) -> crate::DocumentCookieFacadeTelemetrySnapshot {
        self.document.document_cookie_telemetry_snapshot()
    }

    pub(crate) fn document_cookie_owner_snapshot(&self) -> crate::DocumentCookieOwnerSnapshot {
        self.document.document_cookie_owner_snapshot()
    }

    pub(crate) fn open_document(&mut self) {
        // Production main-frame runtimes finish this transition with
        // `commit_main_document_open`. Rotating first invalidates parser work
        // from the retired Document even while the surrounding owner
        // transaction is still being committed. Standalone runtimes retain
        // this exact fresh token as their new incarnation.
        self.document_incarnation = DocumentRuntimeIncarnationIdentity::standalone();
        // Blink's Document::ImplicitOpen removes every current child and leaves
        // the Document empty. The parser creates html/head/body only when input
        // is subsequently consumed (or when it is closed with empty input).
        // The V8-facing owner performs the observable all-children mutation
        // before entering this state; this clear is also needed by direct
        // runtime callers that do not own a V8 mutation surface.
        self.dom_host.clear_document_contents();
        self.dom_host
            .set_html_quirks_mode_for_parser(html5ever::tree_builder::QuirksMode::NoQuirks);
        self.document.open_document();
        self.prepare_top_level_meta_refresh_for_document_open();
        self.reset_document_owned_stylesheet_lifecycle();
        self.reset_main_parser_continuation_for_document_replacement();
        self.in_document_image_priority_boost_count = 0;
        self.parser_discovered_modulepreloads.clear();
        self.modulepreload_invalid_as_link_errors.clear();
        // Runtime binding calls are historical Page observations accepted at
        // the invoking realm boundary. `document.open()` replaces the
        // Document but does not undo a call that already happened; the exact
        // Page attachment is validated later by the protocol output route.
        // Same-Document history mutation has already taken effect before
        // `document.open()`. Keep its protocol handoff queued with the exact
        // source Document that produced it; replacing the Document shell does
        // not undo the browsing context's URL or session-history mutation.
        self.script_lifecycle.clear_for_document_replacement();
        self.post_parse_schedule_invalidated = true;
        self.dom_content_loaded_dispatched = false;
        #[cfg(feature = "devtools-protocol")]
        self.pending_inspector_issues.clear();
        #[cfg(feature = "devtools-protocol")]
        { self.quirks_mode_issue_reported = false; }
        self.document_write_script_preload_scanner = None;
        self.main_document_script_preloads = Default::default();
        self.document_write_script_preloads.clear();
        self.pending_parser_blocking_work = None;
        self.root_document_parser = None;
        self.delivered_meta_content_security_policies
            .get_mut()
            .clear();
        self.processed_meta_content_security_policy_handles
            .get_mut()
            .clear();
        self.document_input_stream_opened = true;
        self.set_document_ready_state(DocumentReadyState::Loading);
    }

    fn reset_document_owned_stylesheet_lifecycle(&mut self) {
        let task_sender = self.stylesheet_lifecycle.task_sender.clone();
        let service_worker_connected_link_context = self
            .stylesheet_lifecycle
            .service_worker_connected_link_context
            .clone();
        #[cfg(test)]
        let task_test_residence = self.stylesheet_lifecycle.task_test_residence.take();
        self.stylesheet_lifecycle = StylesheetLifecycleState::new(task_sender);
        self.stylesheet_lifecycle
            .service_worker_connected_link_context = service_worker_connected_link_context;
        #[cfg(test)]
        {
            self.stylesheet_lifecycle.task_test_residence = task_test_residence;
            if self.stylesheet_lifecycle.task_test_residence.is_some() {
                self.bind_stylesheet_task_producer(
                    super::runtime_core::test_stylesheet_document_owner(),
                );
            }
        }
        self.pending_stylesheet_source_css_projection_owners.clear();
        self.pending_connected_style_load_prime_result = ConnectedStyleLoadPrimeResult::default();
        self.initial_connected_style_loads_queued = false;
        self.late_preload_stylesheet_handles.clear();
    }

    /// Completes the exact owner transaction started by [`Self::open_document`].
    pub(crate) fn commit_main_document_open(&mut self, owner: FrameDocumentTaskOwner) -> bool {
        assert!(
            matches!(
                self.document_incarnation,
                DocumentRuntimeIncarnationIdentity::Standalone(_)
            ),
            "main Document open must invalidate its retired incarnation before commit"
        );
        self.document_incarnation = DocumentRuntimeIncarnationIdentity::MainFrame(owner);
        self.replace_main_document_task_capabilities(owner)
    }

    pub(crate) fn parser_module_scripts(&self) -> &ModuleScriptContinuationStore {
        self.script_lifecycle.parser_module_scripts()
    }

    pub(crate) fn parser_module_scripts_mut(&mut self) -> &mut ModuleScriptContinuationStore {
        self.script_lifecycle.parser_module_scripts_mut()
    }

    pub(crate) fn parser_module_document_scripts(
        &self,
    ) -> &crate::module_script_continuation::MainDocumentScriptSchedulerStore {
        self.script_lifecycle.parser_module_document_scripts()
    }

    pub(crate) fn parser_module_document_scripts_mut(
        &mut self,
    ) -> &mut crate::module_script_continuation::MainDocumentScriptSchedulerStore {
        self.script_lifecycle.parser_module_document_scripts_mut()
    }

    pub(crate) fn arm_main_parser_deferred_scripts(
        &mut self,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) {
        self.script_lifecycle
            .arm_main_parser_deferred_scripts(owner);
    }

    pub(crate) fn main_parser_deferred_scripts_owner(
        &self,
    ) -> Option<crate::frame_owner_model::FrameDocumentTaskOwner> {
        self.script_lifecycle.main_parser_deferred_scripts_owner()
    }

    pub(crate) fn disarm_main_parser_deferred_scripts(
        &mut self,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) {
        self.script_lifecycle
            .disarm_main_parser_deferred_scripts(owner);
    }

    pub(crate) fn note_dom_content_loaded_dispatched(&mut self) {
        self.dom_content_loaded_dispatched = true;
    }

    pub(crate) fn dom_content_loaded_dispatched(&self) -> bool {
        self.dom_content_loaded_dispatched
    }

    /// Whether parser-owned state still prevents a pending replacement
    /// admission from becoming executable.
    ///
    /// This is deliberately not lifecycle admission state. The lifecycle
    /// journal owns the exact `Pending -> Active` admission, while the
    /// document runtime owns only the input stream and parser-script source
    /// facts that can block it.
    pub(crate) fn document_replacement_parser_is_blocked(&self) -> bool {
        self.document.replace_on_close() || self.has_pending_document_write_parser_blocking_work()
    }

    pub(crate) fn document_input_stream_opened(&self) -> bool {
        self.document_input_stream_opened
    }

    pub(crate) fn document_url(&self) -> &Url {
        self.document.url()
    }

    pub(crate) fn claim_main_image_priority_boost(&mut self, handle: DomHandle) -> bool {
        let eligible = self.dom_host.is_connected(handle)
            && self.dom_host.owner_document_handle(handle) == Some(self.dom_host.document_handle())
            && self
                .dom_host
                .node(handle)
                .and_then(crate::dom::native::Node::as_element)
                .is_some_and(|element| {
                    element.is_html_element("img") && !image_is_small_for_priority_boost(element.attribute("width"), element.attribute("height"))
                });
        self.claim_image_priority_boost_slot(eligible)
    }

    /// 占用一个首批图片提升名额（每个文档 5 个）；参数 `eligible` 为调用方已判定的资格，返回本次请求是否提升，无错误。
    /// 每张图片只能由真正发出请求的一方调用一次：扫描器已预加载的图片，元素加载时不得再占名额。
    pub(crate) fn claim_image_priority_boost_slot(&mut self, eligible: bool) -> bool {
        if !eligible || self.in_document_image_priority_boost_count >= IMAGE_PRIORITY_BOOST_TARGET {
            return false;
        }
        self.in_document_image_priority_boost_count += 1;
        true
    }

    pub(crate) fn set_document_url(
        &mut self,
        url: Url,
    ) -> Option<(Option<DomHandle>, Option<DomHandle>)> {
        let document_handle = self.dom_host.document_handle();
        let previous_target = self.dom_host.document_target_element(document_handle);
        self.document.set_url(url.clone());
        let changed = self.dom_host.set_document_url(url);
        let next_target = self.dom_host.document_target_element(document_handle);
        (changed && previous_target != next_target).then_some((previous_target, next_target))
    }

    pub(crate) fn set_document_ready_state(&mut self, state: DocumentReadyState) {
        self.document.set_ready_state(state);
        let _ = self.dom_host.set_document_ready_state(state);
    }

    pub(crate) fn host_document(&self) -> &HostDocumentState {
        &self.document
    }

    pub(crate) fn host_document_mut(&mut self) -> &mut HostDocumentState {
        &mut self.document
    }

    fn current_script_context(&self) -> Option<&CurrentScriptContext> {
        self.script_context_stack.last()
    }

    pub(crate) fn current_script_handle(&self) -> Option<DomHandle> {
        self.current_script_context()
            .and_then(|context| context.handle)
            .filter(|handle| self.dom_host.node(*handle).is_some())
    }

    fn push_current_script_context(&mut self, spec: CurrentScriptContextSpec) {
        let CurrentScriptContextSpec {
            handle,
            parser_write_insertion_point_active,
            parser_bridge,
        } = spec;
        let handle = handle.filter(|node| self.dom_host.node(*node).is_some());
        let parser_bridge = parser_bridge
            .or_else(|| {
                self.current_script_context().and_then(|context| {
                    context
                        .parser_connected
                        .as_ref()
                        .map(|parser| parser.bridge.clone())
                })
            })
            .filter(|_| parser_write_insertion_point_active);
        let parser_connected = parser_bridge.map(|bridge| {
            let input_context = bridge
                .insertion_controller()
                .input_session()
                .enter_pending_context();
            ParserConnectedScriptContext {
                bridge,
                _input_context: input_context,
            }
        });
        self.script_context_stack.push(CurrentScriptContext {
            handle,
            parser_connected,
        });
    }

    pub(crate) fn set_current_script_context(&mut self, spec: CurrentScriptContextSpec) {
        self.push_current_script_context(spec);
    }

    pub(crate) fn clear_current_script_handle(&mut self) {
        self.script_context_stack.pop();
    }

    pub(crate) fn has_active_parser_write_insertion_point(&self) -> bool {
        self.current_script_context()
            .is_some_and(|context| context.parser_connected.is_some())
    }

    pub(super) fn current_parser_bridge(&self) -> Option<ParserConnectedScriptBridge> {
        self.current_script_context()
            .and_then(|context| context.parser_connected.as_ref())
            .map(|context| context.bridge.clone())
    }

    pub(crate) fn take_post_parse_schedule_invalidated(&mut self) -> bool {
        let invalidated = self.post_parse_schedule_invalidated;
        self.post_parse_schedule_invalidated = false;
        invalidated
    }

    pub(crate) fn take_post_parse_schedule_rebuild(&mut self) -> bool {
        self.take_post_parse_schedule_invalidated()
    }

    pub(crate) fn queue_current_main_document_image_load_events(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
    ) {
        let handles = (0..self.dom_host.dom().nodes().len())
            .map(crate::document_runtime::DomHandle::new)
            .collect::<Vec<_>>();
        for handle in handles {
            let Some(node) = self.dom_host.node(handle) else {
                continue;
            };
            if !node.is_connected()
                || node.owner_document() != Some(self.dom_host.document_handle())
            {
                continue;
            }
            let Some(element) = node.as_element() else {
                continue;
            };
            if !element.is_image_resource_element() || element.image_load_dispatched() {
                continue;
            }
            native_bridge::element::queue_image_load_event_if_needed_with_initiator(
                scope,
                host_ptr,
                handle,
                crate::types::SubresourceRequestInitiatorType::Parser,
            );
        }
    }

    pub(crate) fn queue_current_main_document_media_loads(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
    ) {
        let handles = (0..self.dom_host.dom().nodes().len())
            .map(DomHandle::new)
            .collect::<Vec<_>>();
        for handle in handles {
            let Some(node) = self.dom_host.node(handle) else {
                continue;
            };
            if !node.is_connected()
                || node.owner_document() != Some(self.dom_host.document_handle())
            {
                continue;
            }
            let Some(element) = node.as_element() else {
                continue;
            };
            if element.is_html_element("audio") || element.is_html_element("video") {
                native_bridge::element::queue_media_load_if_needed(scope, host_ptr, handle);
            } else if element.is_html_element("track") {
                native_bridge::element::queue_default_text_track_mode_if_needed(
                    scope, host_ptr, handle,
                );
                native_bridge::element::queue_text_track_load_if_needed(scope, host_ptr, handle);
            }
        }
    }
}
