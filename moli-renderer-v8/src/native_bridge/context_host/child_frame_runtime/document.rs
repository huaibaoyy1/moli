use super::super::{JsContextHost, WindowExecutionContextOwner};
use super::document_slots::sync_child_document_window_slots;
use crate::context_bootstrap::bind_current_child_window_document;
use crate::document_runtime::DomHandle;
use crate::document_script_scheduler::FrameDocumentClassicScriptSchedulerWork;
use crate::dom::native::Node;
use crate::dom_parser::DOM_PARSER_FOREIGN_NODE_SLOT;
use crate::native_bridge::{
    OwnerDispatchScope,
    document::{detached_native_handle_for_runtime, is_html_document},
    node::remove_child_to_current_reaction_queue,
    throw_dom_exception,
};
use crate::util::{context_host_ptr_from_global_bridge, get_private_value, set_private_value};
use url::Url;

pub(crate) const CHILD_DOCUMENT_CONTEXT_HANDLE_SLOT: &str = "__lmChildDocumentContextHandle";
const STREAM_METHODS_OWNER: &str = "__moliChildStreamMethodsOwner";

/// 读取document的owner标记；scope/document/slot须属当前owner，缺失或类型不符返回None，不执行JS或抛错。
fn document_u64_slot<'s>(scope: &mut v8::PinScope<'s, '_>, document: v8::Local<'s, v8::Object>, slot: &str) -> Option<u64> {
    let value = get_private_value(scope, document, slot)?;
    let value = v8::Local::<v8::BigInt>::try_from(value).ok()?;
    let (version, exact) = value.u64_value();
    exact.then_some(version)
}

impl JsContextHost {
    fn child_browsing_context_has_uncommitted_navigation_seed(&self, handle: DomHandle) -> bool {
        let Some(entry) = self.child_browsing_contexts.get(&handle) else {
            return false;
        };
        entry.has_uncommitted_navigation_seed()
    }

    fn child_document_stream_is_blocked_by_navigation(&self, handle: DomHandle) -> bool {
        self.child_browsing_contexts
            .get(&handle)
            .is_some_and(|entry| entry.has_pending_live_navigation())
    }

    pub(crate) fn child_browsing_context_document_wrapper<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        let (document, ready_work) =
            self.child_browsing_context_document_wrapper_with_ready_work(scope, handle);
        for work in ready_work {
            self.push_child_document_script_ready_input(work);
        }
        document
    }

    pub(crate) fn child_browsing_context_document_wrapper_with_ready_work<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> (
        Option<v8::Local<'s, v8::Object>>,
        Vec<FrameDocumentClassicScriptSchedulerWork>,
    ) {
        let mut ready_work = self
            .refresh_child_browsing_context(scope, handle)
            .into_iter()
            .collect::<Vec<_>>();
        let current_realm_child =
            crate::context_bootstrap::child_browsing_context_handle_for_current_realm_scope(scope);
        let context = if current_realm_child == Some(handle) {
            scope.get_current_context()
        } else {
            let context = self
                .current_child_document_task_owner(handle)
                .and_then(|owner| {
                    self.window_execution_context(
                        scope,
                        WindowExecutionContextOwner::Frame(owner.local_window_id),
                        OwnerDispatchScope::Child(handle),
                    )
                });
            let Some((_, context)) = context else {
                // Lifecycle bookkeeping can run before an initial empty frame needs
                // a realm. Defer its wrapper instead of creating it in the caller's realm.
                return (None, ready_work);
            };
            context
        };
        let scope = &mut v8::ContextScope::new(scope, context);
        let live_window = self.child_window_proxy_records.live_window(scope, handle);
        let current_global = scope.get_current_context().global(scope);
        let window = live_window.filter(|window| window.strict_equals(current_global.into()));
        if let Some(document_handle) =
            self.child_browsing_context_document_handle(handle)
                .filter(|document_handle| {
                    self.dom_host()
                        .node(*document_handle)
                        .is_some_and(Node::is_document)
                })
        {
            let host_ptr = self as *mut JsContextHost;
            let Some(document) =
                self.native_bridge_mut()
                    .wrap_handle(scope, host_ptr, document_handle)
            else {
                return (None, ready_work);
            };
            self.clear_child_browsing_context_live_foreign_pairings(scope, document_handle);
            install_child_document_stream_methods(scope, document, handle);
            if let Some(window) = window {
                let _ = bind_current_child_window_document(scope, self, handle, document);
                sync_child_document_window_slots(
                    scope,
                    document,
                    window,
                    !self.child_browsing_context_has_uncommitted_navigation_seed(handle),
                );
                crate::native_bridge::helpers::set_object_slot(
                    scope,
                    window,
                    "document",
                    document.into(),
                );
            }
            ready_work.extend(
                self.sync_child_browsing_context_subtree_into_ready_work(scope, document_handle),
            );
            return (Some(document), ready_work);
        }
        (None, ready_work)
    }

    fn clear_child_browsing_context_live_foreign_pairings(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        document_handle: DomHandle,
    ) {
        let mut stack = vec![document_handle];
        while let Some(current) = stack.pop() {
            let children = self.dom_host().child_handles(current).collect::<Vec<_>>();
            stack.extend(children);
            if let Some(wrapper) = self
                .native_bridge_mut()
                .cached_handle_wrapper(scope, current)
            {
                let undefined = v8::undefined(scope);
                set_private_value(
                    scope,
                    wrapper,
                    DOM_PARSER_FOREIGN_NODE_SLOT,
                    undefined.into(),
                );
            }
        }
    }

    pub(crate) fn cached_detached_iframe_content_document<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.child_window_proxy_records
            .detached_content_document(scope, handle)
    }

    pub(crate) fn set_cached_detached_iframe_content_document(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        document: v8::Local<'_, v8::Object>,
    ) {
        self.child_window_proxy_records
            .set_detached_content_document(scope, handle, document);
    }

    pub(crate) fn cached_detached_iframe_content_window<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.child_window_proxy_records
            .detached_content_window(scope, handle)
    }

    pub(crate) fn set_cached_detached_iframe_content_window(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        window: v8::Local<'_, v8::Object>,
    ) {
        self.child_window_proxy_records
            .set_detached_content_window(scope, handle, window);
    }

    /// GC 之后清理已被回收的分离 iframe 内容缓存条目（见 `prune_collected_detached_content_surfaces`）。
    pub(crate) fn prune_collected_iframe_content_surfaces(&mut self) {
        self.child_window_proxy_records
            .prune_collected_detached_content_surfaces();
    }

    pub(crate) fn clear_cached_detached_iframe_content_surfaces(&mut self, handle: DomHandle) {
        self.child_window_proxy_records
            .clear_detached_content_surfaces(handle);
    }

    pub(in crate::native_bridge::context_host) fn child_browsing_context_committed_document_url(
        &self,
        handle: DomHandle,
    ) -> Option<Url> {
        let entry = self.child_browsing_contexts.get(&handle)?;
        let committed_seed = entry.committed_navigation_entry_seed();
        committed_seed
            .entries
            .iter()
            .find(|entry_snapshot| entry_snapshot.history_index == committed_seed.current_index)
            .and_then(|entry_snapshot| Url::parse(&entry_snapshot.url).ok())
            .or_else(|| self.child_browsing_context_current_url(handle))
    }

    pub(crate) fn sync_child_browsing_context_document_url(
        &mut self,
        _scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
    ) {
        let Some(url) = self.child_browsing_context_committed_document_url(handle) else {
            return;
        };
        if let Some(document_handle) = self.child_browsing_context_document_handle(handle) {
            let _ = self.set_dom_document_url_for_handle(document_handle, url);
        }
    }
}

fn child_document_native_handle_for_runtime<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    document: v8::Local<'s, v8::Object>,
) -> Option<DomHandle> {
    if let Some(handle) = detached_native_handle_for_runtime(scope, runtime_ptr, document) {
        return Some(handle);
    }
    let Ok((object_runtime_ptr, handle)) =
        crate::native_bridge::node::node_runtime_and_handle_from_object(scope, document)
    else {
        return None;
    };
    if object_runtime_ptr != runtime_ptr {
        return None;
    }
    unsafe { &*runtime_ptr }
        .dom_host()
        .node(handle)
        .is_some_and(Node::is_document)
        .then_some(handle)
}

/// 登记文档所属的 frame，`Document` 原型上的 `open`、`write` 等方法据此转到子框架实现；文档自己不带这些方法。
/// scope/document/handle 须属当前 Realm；连接状态每次核对。
fn install_child_document_stream_methods<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
    handle: DomHandle,
) {
    if let Some(runtime_ptr) = context_host_ptr_from_global_bridge(scope)
        && let Some(document_handle) =
            child_document_native_handle_for_runtime(scope, runtime_ptr, document)
    {
        let runtime = unsafe { &mut *runtime_ptr };
        if !runtime.dom_host().is_connected(document_handle) {
            runtime
                .dom_host_mut()
                .mark_subtree_connected_preserving_owner_document(document_handle);
        }
    }
    if document_u64_slot(scope, document, STREAM_METHODS_OWNER) == Some(handle.index() as u64) { return; }
    let handle_value = v8::BigInt::new_from_u64(scope, handle.index() as u64).into();
    set_private_value(scope, document, CHILD_DOCUMENT_CONTEXT_HANDLE_SLOT, handle_value);
    set_private_value(scope, document, STREAM_METHODS_OWNER, handle_value);
}

/// 子框架文档所属的 frame 句柄；不是由子框架流管理的文档返回 None。
fn child_document_stream_handle<'s>(scope: &mut v8::PinScope<'s, '_>, document: v8::Local<'s, v8::Object>) -> Option<DomHandle> {
    document_u64_slot(scope, document, STREAM_METHODS_OWNER).map(|index| DomHandle::new(index as usize))
}

/// `Document` 原型上的文档流方法。
#[derive(Clone, Copy)]
pub(in crate::native_bridge) enum DocumentStreamMethod {
    Open,
    Write,
    Writeln,
    Close,
}

/// 接收者是子框架的文档时由这里处理并返回 true，否则返回 false，由主文档的实现继续。
pub(in crate::native_bridge) fn call_child_document_stream_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    method: DocumentStreamMethod,
) -> bool {
    let Some(handle) = child_document_stream_handle(scope, args.this()) else {
        return crate::native_bridge::context_host::call_lightweight_popup_document_stream_method(scope, args, rv, method);
    };
    match method {
        DocumentStreamMethod::Open => child_document_open(scope, args, rv, handle),
        DocumentStreamMethod::Write => child_document_write(scope, args, rv, handle, false),
        DocumentStreamMethod::Writeln => child_document_write(scope, args, rv, handle, true),
        DocumentStreamMethod::Close => child_document_close(scope, args, rv, handle),
    }
    true
}

fn child_document_open<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    handle: DomHandle,
) {
    let document = args.this();
    if args.length() >= 3 {
        redirect_child_document_open_to_window_open(scope, handle, document, args, rv);
        return;
    }
    if child_document_has_invalid_dynamic_markup_state(scope, document) {
        throw_dynamic_markup_invalid_state(scope);
        return;
    }
    let _ = begin_child_document_stream_replacement(scope, handle, document);
    rv.set(document.into());
}

fn child_document_write<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    handle: DomHandle,
    append_newline: bool,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    crate::custom_elements::with_custom_element_reaction_scope(scope, host_ptr, |scope| {
        let document = args.this();
        let mut texts = Vec::with_capacity(args.length() as usize);
        for index in 0..args.length() {
            let Some(value) = args.get(index).to_string(scope) else {
                return;
            };
            texts.push(value.to_rust_string_lossy(scope));
        }
        let host = unsafe { &*host_ptr };
        let requirements = match host.child_browsing_context_document_handle(handle) {
            Some(document) => host.trusted_types_requirements_for_node(scope, document),
            None => host.trusted_types_for_script_requirements(scope),
        };
        let Some(trusted) = crate::context_bootstrap::trusted_document_write_text(scope, args, &texts, requirements, append_newline) else {
            return;
        };
        let mut chunk = trusted.unwrap_or_else(|| texts.concat());
        if append_newline {
            chunk.push('\n');
        }
        // Argument conversion precedes both the XML and parser-constructor guards.
        if child_document_has_invalid_dynamic_markup_state(scope, document) {
            throw_dynamic_markup_invalid_state(scope);
            return;
        }
        let host = unsafe { &mut *host_ptr };
        if host.child_document_stream_is_blocked_by_navigation(handle) {
            rv.set_undefined();
            return;
        }
        let script_context = if host.child_document_parser_is_active(handle) {
            match unsafe { &mut *host_ptr }
                .ensure_prebootstrapped_child_default_context(scope, handle)
            {
                Ok(context) => context,
                Err(error) => {
                    tracing::warn!(
                        %error,
                        child_handle = handle.index(),
                        "failed to enter the child LocalWindow context for document.write"
                    );
                    rv.set_undefined();
                    return;
                }
            }
        } else {
            let Some(context) = begin_child_document_stream_replacement(scope, handle, document)
            else {
                rv.set_undefined();
                return;
            };
            context
        };
        let Some(document_handle) =
            child_document_native_handle_for_runtime(scope, host_ptr, document)
        else {
            rv.set_undefined();
            return;
        };
        let _ = unsafe { &mut *host_ptr }.pump_child_document_write_parser(
            scope,
            script_context,
            handle,
            document_handle,
            Some(chunk),
            false,
        );
        rv.set_undefined();
    });
}

fn child_document_close<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    handle: DomHandle,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    crate::custom_elements::with_custom_element_reaction_scope(scope, host_ptr, |scope| {
        let document = args.this();
        if child_document_has_invalid_dynamic_markup_state(scope, document) {
            throw_dynamic_markup_invalid_state(scope);
            return;
        }
        let Some(document_handle) =
            child_document_native_handle_for_runtime(scope, host_ptr, document)
        else {
            rv.set_undefined();
            return;
        };
        let host = unsafe { &mut *host_ptr };
        if host.child_document_stream_is_blocked_by_navigation(handle) {
            rv.set_undefined();
            return;
        }
        let script_context = match unsafe { &mut *host_ptr }
            .ensure_prebootstrapped_child_default_context(scope, handle)
        {
            Ok(context) => context,
            Err(error) => {
                tracing::warn!(
                    %error,
                    child_handle = handle.index(),
                    "failed to enter the child LocalWindow context for document.close"
                );
                rv.set_undefined();
                return;
            }
        };
        if unsafe { &*host_ptr }.child_document_parser_is_active(handle) {
            unsafe { &mut *host_ptr }.note_child_frame_load_started_for_parent(handle);
        }
        let _ = unsafe { &mut *host_ptr }.pump_child_document_write_parser(
            scope,
            script_context,
            handle,
            document_handle,
            None,
            true,
        );
        rv.set_undefined();
    });
}

fn redirect_child_document_open_to_window_open<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: DomHandle,
    document: v8::Local<'s, v8::Object>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    let Some(default_view) = child_document_default_view(scope, document) else {
        throw_dom_exception(
            scope,
            "InvalidAccessError",
            15,
            "The document has no window associated.",
        );
        return;
    };
    let raw_url = args
        .get(0)
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default();
    let target_name = args
        .get(1)
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default();
    if target_name == "_self" {
        if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
            let host = unsafe { &mut *host_ptr };
            let target = if raw_url.trim().is_empty() {
                Url::parse("about:blank").expect("static about:blank should parse")
            } else {
                host.resolve_child_browsing_context_url(handle, raw_url.trim())
            };
            let _ = host.navigate_child_browsing_context_to_url(scope, handle, target.as_str());
        }
        rv.set(default_view.into());
        return;
    }

    rv.set(default_view.into());
}

fn child_document_default_view<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    crate::native_bridge::document::document_window(scope, document)
}

fn child_document_has_invalid_dynamic_markup_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
) -> bool {
    context_host_ptr_from_global_bridge(scope)
        .and_then(|host_ptr| {
            let host = unsafe { &*host_ptr };
            child_document_native_handle_for_runtime(scope, host_ptr, document).map(|document| {
                !is_html_document(host, document)
                    || host.has_throw_on_dynamic_markup_insertion_counter(document)
            })
        })
        .unwrap_or(false)
}

fn throw_dynamic_markup_invalid_state(scope: &mut v8::PinScope<'_, '_>) {
    throw_dom_exception(
        scope,
        "InvalidStateError",
        11,
        "The object is in an invalid state.",
    );
}

fn begin_child_document_stream_replacement<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    child_handle: DomHandle,
    document: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Context>> {
    let host_ptr = context_host_ptr_from_global_bridge(scope)?;
    let document_handle = child_document_native_handle_for_runtime(scope, host_ptr, document)?;
    let context = JsContextHost::begin_child_document_stream_replacement(
        scope,
        host_ptr,
        child_handle,
        document_handle,
    )?;
    // 别的文档调用时，被打开的文档改用调用方的地址（去掉锚点）；自己打开自己则不变。
    let host = unsafe { &*host_ptr };
    let caller = match host.entered_owner_dispatch_scope(scope) {
        crate::native_bridge::OwnerDispatchScope::Top => Some(host.document_handle()),
        crate::native_bridge::OwnerDispatchScope::Child(handle) => {
            host.child_browsing_context_document_handle(handle)
        }
        crate::native_bridge::OwnerDispatchScope::LightweightPopup(popup) => {
            host.lightweight_popup_document_handle(popup)
        }
    };
    if let Some(caller) = caller.filter(|caller| *caller != document_handle)
        && let Some(window) = host.existing_child_browsing_context_window_wrapper(scope, child_handle)
    {
        let mut url = host.document_url_for_handle(caller);
        url.set_fragment(None);
        if url != host.document_url_for_handle(document_handle) {
            crate::context_bootstrap::replace_url_after_document_open(scope, window, &url);
            let host = unsafe { &*host_ptr };
            if let Some(owner) = host.current_child_document_task_owner(child_handle)
                && let Some(loader) = host.document_resource_loader_for_owner(owner)
            {
                loader.set_document_url(url);
            }
        }
    }
    Some(context)
}

impl JsContextHost {
    fn begin_child_document_stream_replacement<'s>(
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        child_handle: DomHandle,
        document_handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Context>> {
        if unsafe { &*host_ptr }.child_browsing_context_document_handle(child_handle)
            != Some(document_handle)
        {
            return None;
        }
        if unsafe { &*host_ptr }.child_document_stream_is_blocked_by_navigation(child_handle) {
            tracing::debug!(
                ?child_handle,
                ?document_handle,
                "ignored child document stream replacement after navigation started"
            );
            return None;
        }
        let script_context = match unsafe { &mut *host_ptr }
            .ensure_prebootstrapped_child_default_context(scope, child_handle)
        {
            Ok(context) => context,
            Err(error) => {
                tracing::warn!(
                    %error,
                    child_handle = child_handle.index(),
                    ?document_handle,
                    "child document replacement preflight could not materialize its LocalWindow context"
                );
                return None;
            }
        };
        if unsafe { &*host_ptr }.child_document_is_executing_parser_script(document_handle) {
            return Some(script_context);
        }
        let document_url = unsafe { &*host_ptr }.document_url_for_handle(document_handle);
        let document_base_url = unsafe { &*host_ptr }.document_base_url_for_handle(document_handle);
        // Validate the target owner before any unload callback is observable.
        // Descendant unload handlers can run arbitrary script, including a
        // reentrant document.open(), so this admission snapshot must not be
        // committed after callbacks without being refreshed.
        unsafe { &mut *host_ptr }
            .frame_owner_store
            .plan_child_document_open_replacement(
                child_handle,
                document_handle,
                document_url,
                document_base_url,
            )?;

        Self::dispatch_document_open_descendant_frame_unload_lifecycle(
            scope,
            host_ptr,
            document_handle,
        );
        if unsafe { &*host_ptr }
            .child_browsing_contexts
            .get(&child_handle)
            .is_some_and(|entry| entry.pending_attribute_bootstrap_commit())
        {
            unsafe { &mut *host_ptr }
                .cancel_child_browsing_context_attribute_navigation(child_handle);
        }

        if unsafe { &*host_ptr }.child_browsing_context_document_handle(child_handle)
            != Some(document_handle)
            || unsafe { &*host_ptr }.child_document_stream_is_blocked_by_navigation(child_handle)
        {
            return None;
        }
        let document_url = unsafe { &*host_ptr }.document_url_for_handle(document_handle);
        let document_base_url = unsafe { &*host_ptr }.document_base_url_for_handle(document_handle);
        let replacement_plan = unsafe { &mut *host_ptr }
            .frame_owner_store
            .plan_child_document_open_replacement(
                child_handle,
                document_handle,
                document_url.clone(),
                document_base_url.clone(),
            )?;
        let retired_owner = replacement_plan.retired_owner();
        let resource_authority = unsafe { &*host_ptr }
            .document_resource_loader_for_owner(retired_owner)
            .expect("child document.open() requires its exact committed resource authority")
            .clone();
        let document_origin = unsafe { &*host_ptr }
            .child_browsing_context_window_origin(child_handle)
            .expect("child document.open() requires its committed Window origin");
        let children = unsafe { &*host_ptr }
            .dom_host()
            .child_handles(document_handle)
            .collect::<Vec<_>>();
        let current_owner =
            crate::custom_elements::with_custom_element_reaction_scope(scope, host_ptr, |scope| {
                let host = unsafe { &mut *host_ptr };
                let transition = host
                    .frame_owner_store
                    .commit_child_document_open_replacement(replacement_plan);
                let current_owner = transition
                    .current_owner()
                    .expect("committed child document-open replacement must install an owner");
                host.replace_document_resource_loader_for_document_open(
                    crate::native_bridge::WindowDocumentOwner::Frame(retired_owner),
                    crate::network::context::DocumentFetchContext::new(
                        crate::native_bridge::WindowDocumentOwner::Frame(current_owner),
                        document_url.clone(),
                        document_base_url,
                        document_origin,
                    ),
                    crate::network::context::DocumentResourceAuthoritySource::Inherited(
                        resource_authority,
                    ),
                );

                host.clear_child_window_document_event_state(child_handle);
                host.clear_event_callbacks_for_document_replacement(document_handle, false);
                for child in children {
                    let _ = remove_child_to_current_reaction_queue(
                        scope,
                        host_ptr,
                        document_handle,
                        child,
                    );
                }

                if unsafe { &*host_ptr }.current_child_document_task_owner(child_handle)
                    != Some(current_owner)
                {
                    return None;
                }
                let host = unsafe { &mut *host_ptr };
                host.cancel_child_meta_refresh_navigation(child_handle);
                host.cancel_stylesheet_subresource_fetches_for_document_owner(retired_owner);
                host.retire_image_state_for_document(document_handle);
                host.cancel_pending_media_loads_for_document(document_handle);
                host.cancel_pending_text_track_loads_for_document(document_handle);
                host.cancel_child_document_script_work_for_owner(child_handle, retired_owner);
                host.child_document_parsers
                    .clear(retired_owner.document_owner());
                Self::drop_child_browsing_context_subtree_with_window_realm(
                    scope,
                    host_ptr,
                    document_handle,
                );
                if unsafe { &*host_ptr }.current_child_document_task_owner(child_handle)
                    != Some(current_owner)
                {
                    return None;
                }
                let host = unsafe { &mut *host_ptr };
                if let Some(entry) = host.child_browsing_contexts.get_mut(&child_handle) {
                    // document.open() reuses this Document and its mutable origin.
                    entry.clear_script_execution_state();
                }
                host.request_child_frame_realm_materialization(child_handle);
                host.install_empty_child_classic_script_runner_for_current_document(
                    child_handle,
                    current_owner.local_window_id,
                    current_owner.document_id,
                );
                host.dom_host_mut()
                    .mark_subtree_connected_preserving_owner_document(document_handle);
                let security_token_refreshed =
                    host.refresh_child_default_world_security_token(scope, child_handle);
                host.install_child_document_write_parser(
                    child_handle,
                    current_owner.document_owner(),
                    document_handle,
                    document_url,
                );
                // 流没有关闭前不拖住父文档的 load（与 Chrome 一致）；close() 时再重新计入。
                host.release_parent_load_for_open_child_stream(child_handle);
                host.queue_child_frame_document_opened_event(child_handle);
                tracing::debug!(
                    ?child_handle,
                    ?retired_owner,
                    ?current_owner,
                    ?document_handle,
                    security_token_refreshed,
                    "opened child document stream through same-LocalWindow owner transaction"
                );
                Some(current_owner)
            })?;
        (unsafe { &*host_ptr }.current_child_document_task_owner(child_handle)
            == Some(current_owner))
        .then_some(script_context)
    }

    /// Replaces a child frame's current document without invoking page-visible
    /// `Document.open`, `write`, or `close` properties.
    pub(crate) fn set_child_browsing_context_document_content(
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        child_handle: DomHandle,
        html: &str,
    ) -> bool {
        let Some(document_handle) =
            unsafe { &*host_ptr }.child_browsing_context_document_handle(child_handle)
        else {
            return false;
        };
        let Some(script_context) = Self::begin_child_document_stream_replacement(
            scope,
            host_ptr,
            child_handle,
            document_handle,
        ) else {
            return false;
        };
        // Once the replacement stream is open, Page.setDocumentContent has
        // successfully handed the markup to this child Document. A `false`
        // pump result can mean that the parser is intentionally parked on a
        // parser-blocking stylesheet; it is not a missing-Document failure.
        let _ = unsafe { &mut *host_ptr }.pump_child_document_write_parser(
            scope,
            script_context,
            child_handle,
            document_handle,
            Some(html.to_owned()),
            true,
        );
        true
    }
}
