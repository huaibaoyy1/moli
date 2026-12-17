use super::super::{JsContextHost, PendingWindowMessageEndpoint};
use crate::{
    context_bootstrap::{
        CHILD_BROWSING_CONTEXT_HANDLE_SLOT,
        dispatch_cross_document_navigation_navigate_event_for_window,
    },
    definitions::{define_function_accessor_property, define_get_set_property},
    document_runtime::DomHandle,
    document_script_scheduler::FrameDocumentClassicScriptSchedulerWork,
    native_bridge::{
        bridge::throw_dom_exception,
        child_window_surface::bind_materialized_child_window_indexed_db_factory,
    },
    util::{
        context_host_ptr_from_global_bridge, get_private_value, new_null_prototype_object,
        serialize_v8_array, serialize_v8_iter_array, set_null_prototype, set_private_value,
        throw_type_error, v8_string, v8str,
    },
    webidl, window_host,
};
use moli_webapi_declare::WebApiObject;
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

mod main_page;

#[derive(Clone, Copy)]
struct ChildWindowProxyFacadeContextHandle(DomHandle);

#[derive(Default)]
pub(in crate::native_bridge::context_host) struct ChildWindowProxyRecords {
    records: HashMap<DomHandle, ChildWindowProxyRecord>,
    // 实时 Window 由 records 持有；已分离的投影由 iframe 包装对象的私有槽追踪，或由页面自己持有。
    // 这两个身份缓存只用弱引用，否则 iframe 移除后整个子 realm 永远回收不掉（上游 `3239d00706`）。
    detached_content_window_wrappers: HashMap<DomHandle, v8::Weak<v8::Object>>,
    detached_content_document_wrappers: HashMap<DomHandle, v8::Weak<v8::Object>>,
}

#[derive(Default)]
struct ChildWindowProxyRecord {
    live_window_wrapper: Option<v8::Global<v8::Object>>,
    facade_context: Option<v8::Global<v8::Context>>,
    browsing_context_parent_window: Option<v8::Global<v8::Object>>,
    browsing_context_top_window: Option<v8::Global<v8::Object>>,
    cross_origin_endpoint_projections:
        HashMap<PendingWindowMessageEndpoint, v8::Global<v8::Object>>,
    realm_top_window_wrapper: Option<v8::Global<v8::Object>>,
    live_window_exposed_to_top: bool,
    cross_origin_window_proxy: Option<v8::Global<v8::Object>>,
    cross_origin_access_surface: Option<v8::Global<v8::Object>>,
    default_execution_context_id: Option<i64>,
}

impl ChildWindowProxyRecords {
    fn record_mut(&mut self, handle: DomHandle) -> &mut ChildWindowProxyRecord {
        self.records.entry(handle).or_default()
    }

    pub(in crate::native_bridge::context_host) fn shell<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_, ()>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        let record = self.records.get(&handle)?;
        record
            .live_window_wrapper
            .as_ref()
            .or(record.cross_origin_window_proxy.as_ref())
            .map(|window| v8::Local::new(scope, window))
    }

    pub(in crate::native_bridge::context_host) fn live_window<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_, ()>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.records
            .get(&handle)?
            .live_window_wrapper
            .as_ref()
            .map(|window| v8::Local::new(scope, window))
    }

    pub(in crate::native_bridge::context_host) fn has_live_window(
        &self,
        handle: DomHandle,
    ) -> bool {
        self.records
            .get(&handle)
            .is_some_and(|record| record.live_window_wrapper.is_some())
    }

    pub(in crate::native_bridge::context_host) fn set_facade_context(
        &mut self,
        handle: DomHandle,
        context: v8::Global<v8::Context>,
    ) {
        let record = self.record_mut(handle);
        record.facade_context = Some(context);
        // Endpoint projections are wrappers in the accessing child realm. A
        // replacement LocalWindow gets fresh wrappers even though the stable
        // target WindowProxy identities remain the same.
        record.cross_origin_endpoint_projections.clear();
    }

    pub(in crate::native_bridge::context_host) fn take_facade_context(
        &mut self,
        handle: DomHandle,
    ) -> Option<v8::Global<v8::Context>> {
        self.records.get_mut(&handle)?.facade_context.take()
    }

    pub(in crate::native_bridge::context_host) fn promote_shell_to_live(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        window: v8::Local<'_, v8::Object>,
    ) {
        let record = self.record_mut(handle);
        record.cross_origin_window_proxy = None;
        record.cross_origin_access_surface = None;
        record.live_window_wrapper = Some(v8::Global::new(scope, window));
    }

    pub(in crate::native_bridge::context_host) fn set_browsing_context_parent_top(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        parent: v8::Local<'_, v8::Object>,
        top: v8::Local<'_, v8::Object>,
    ) {
        let record = self.record_mut(handle);
        record
            .browsing_context_parent_window
            .get_or_insert_with(|| v8::Global::new(scope, parent));
        record
            .browsing_context_top_window
            .get_or_insert_with(|| v8::Global::new(scope, top));
    }

    pub(in crate::native_bridge::context_host) fn browsing_context_parent<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_, ()>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.records
            .get(&handle)?
            .browsing_context_parent_window
            .as_ref()
            .map(|parent| v8::Local::new(scope, parent))
    }

    pub(in crate::native_bridge::context_host) fn browsing_context_top<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_, ()>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.records
            .get(&handle)?
            .browsing_context_top_window
            .as_ref()
            .map(|top| v8::Local::new(scope, top))
    }

    fn cross_origin_endpoint_projection<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
        endpoint: PendingWindowMessageEndpoint,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.records
            .get(&handle)?
            .cross_origin_endpoint_projections
            .get(&endpoint)
            .map(|projection| v8::Local::new(scope, projection))
    }

    fn set_cross_origin_endpoint_projection(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        endpoint: PendingWindowMessageEndpoint,
        projection: v8::Local<'_, v8::Object>,
    ) {
        self.record_mut(handle)
            .cross_origin_endpoint_projections
            .insert(endpoint, v8::Global::new(scope, projection));
    }

    pub(in crate::native_bridge::context_host) fn set_realm_top(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        top: v8::Local<'_, v8::Object>,
    ) {
        if moli_trace::window_message_trace_enabled() {
            let global = scope.get_current_context().global(scope);
            tracing::info!(
                target: "moli_window_message_trace",
                handle = handle.index(),
                top_is_target_global = top.strict_equals(global.into()),
                stage = "child_window_proxy_realm_top_installed",
            );
        }
        self.record_mut(handle).realm_top_window_wrapper = Some(v8::Global::new(scope, top));
    }

    pub(in crate::native_bridge::context_host) fn realm_top<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.records
            .get(&handle)?
            .realm_top_window_wrapper
            .as_ref()
            .map(|top| v8::Local::new(scope, top))
    }

    pub(in crate::native_bridge::context_host) fn mark_live_window_exposed_to_top(
        &mut self,
        handle: DomHandle,
    ) {
        self.record_mut(handle).live_window_exposed_to_top = true;
    }

    pub(in crate::native_bridge::context_host) fn live_window_exposed_to_top(
        &self,
        handle: DomHandle,
    ) -> bool {
        self.records
            .get(&handle)
            .is_some_and(|record| record.live_window_exposed_to_top)
    }

    pub(in crate::native_bridge::context_host) fn cross_origin_proxy<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.records
            .get(&handle)?
            .cross_origin_window_proxy
            .as_ref()
            .map(|proxy| v8::Local::new(scope, proxy))
    }

    pub(in crate::native_bridge::context_host) fn has_cross_origin_proxy(
        &self,
        handle: DomHandle,
    ) -> bool {
        self.records
            .get(&handle)
            .is_some_and(|record| record.cross_origin_window_proxy.is_some())
    }

    pub(in crate::native_bridge::context_host) fn set_cross_origin_proxy(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        proxy: v8::Local<'_, v8::Object>,
    ) {
        self.record_mut(handle).cross_origin_window_proxy = Some(v8::Global::new(scope, proxy));
    }

    fn set_cross_origin_access_surface(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        access_surface: v8::Local<'_, v8::Object>,
    ) {
        self.record_mut(handle).cross_origin_access_surface =
            Some(v8::Global::new(scope, access_surface));
    }

    fn cross_origin_handler_data<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<(v8::Local<'s, v8::Object>, v8::Local<'s, v8::Object>)> {
        let record = self.records.get(&handle)?;
        let access_surface = record.cross_origin_access_surface.as_ref()?;
        let window_proxy = record.live_window_wrapper.as_ref()?;
        Some((
            v8::Local::new(scope, access_surface),
            v8::Local::new(scope, window_proxy),
        ))
    }

    pub(in crate::native_bridge::context_host) fn set_default_execution_context_id(
        &mut self,
        handle: DomHandle,
        execution_context_id: i64,
    ) {
        self.record_mut(handle).default_execution_context_id = Some(execution_context_id);
    }

    pub(in crate::native_bridge::context_host) fn clear_default_execution_context_id(
        &mut self,
        handle: DomHandle,
    ) {
        let Some(record) = self.records.get_mut(&handle) else {
            return;
        };
        record.default_execution_context_id = None;
        record.realm_top_window_wrapper = None;
    }

    pub(in crate::native_bridge::context_host) fn clear_default_execution_context_id_if_matches(
        &mut self,
        handle: DomHandle,
        expected_execution_context_id: i64,
    ) -> bool {
        // A replacement Document reuses the browsing-context handle. Its context
        // binding must survive delayed retirement of the previous LocalWindow.
        let Some(record) = self.records.get_mut(&handle) else {
            return false;
        };
        if record.default_execution_context_id != Some(expected_execution_context_id) {
            return false;
        }
        record.default_execution_context_id = None;
        record.realm_top_window_wrapper = None;
        true
    }

    pub(in crate::native_bridge::context_host) fn default_execution_context_id(
        &self,
        handle: DomHandle,
    ) -> Option<i64> {
        self.records.get(&handle)?.default_execution_context_id
    }

    pub(in crate::native_bridge::context_host) fn clear_live_records(&mut self, handle: DomHandle) {
        self.records.remove(&handle);
    }

    pub(in crate::native_bridge::context_host) fn retain_live_records(
        &mut self,
        live_handles: &HashSet<DomHandle>,
    ) {
        self.records
            .retain(|handle, _| live_handles.contains(handle));
    }

    pub(in crate::native_bridge::context_host) fn detached_content_document<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.detached_content_document_wrappers
            .get(&handle)
            .and_then(|wrapper| wrapper.to_local(scope))
    }

    pub(in crate::native_bridge::context_host) fn set_detached_content_document(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        document: v8::Local<'_, v8::Object>,
    ) {
        self.detached_content_document_wrappers
            .insert(handle, v8::Weak::new(scope, document));
    }

    pub(in crate::native_bridge::context_host) fn detached_content_window<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.detached_content_window_wrappers
            .get(&handle)
            .and_then(|wrapper| wrapper.to_local(scope))
    }

    pub(in crate::native_bridge::context_host) fn set_detached_content_window(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        window: v8::Local<'_, v8::Object>,
    ) {
        self.detached_content_window_wrappers
            .insert(handle, v8::Weak::new(scope, window));
    }

    /// 丢弃目标已被 GC 回收的弱引用条目，稀疏时收缩容量。
    ///
    /// 只在 V8 GC 调用返回之后执行，不跨 GC 持有 Host 借用；空的 Weak 句柄仍占着原生控制块，必须显式删除（上游 `622beac089`）。
    /// 仍可被页面访问的条目保持不动，身份不变。
    pub(in crate::native_bridge::context_host) fn prune_collected_detached_content_surfaces(
        &mut self,
    ) {
        for cache in [
            &mut self.detached_content_window_wrappers,
            &mut self.detached_content_document_wrappers,
        ] {
            cache.retain(|_, wrapper| !wrapper.is_empty());
            if cache.is_empty() {
                *cache = HashMap::new();
            } else if cache.len() <= cache.capacity() / 4 {
                cache.shrink_to_fit();
            }
        }
    }

    pub(in crate::native_bridge::context_host) fn clear_detached_content_surfaces(
        &mut self,
        handle: DomHandle,
    ) {
        self.detached_content_window_wrappers.remove(&handle);
        self.detached_content_document_wrappers.remove(&handle);
    }
}

const CROSS_ORIGIN_DENIED_WINDOW_PROPERTIES: &[&str] = &[
    "customElements",
    "document",
    "external",
    "frameElement",
    "history",
    "indexedDB",
    "localStorage",
    "locationbar",
    "menubar",
    "name",
    "navigation",
    "sessionStorage",
    "navigator",
    "performance",
    "console",
    "screen",
    "visualViewport",
    "crypto",
    "caches",
    "clientInformation",
    "cookieStore",
    "credentialless",
    "crossOriginIsolated",
    "documentPictureInPicture",
    "fetch",
    "isSecureContext",
    "origin",
    "originAgentCluster",
    "scheduler",
    "speechSynthesis",
    "structuredClone",
    "trustedTypes",
    "queueMicrotask",
    "setTimeout",
    "clearTimeout",
    "setInterval",
    "clearInterval",
    "clearImmediate",
    "requestAnimationFrame",
    "cancelAnimationFrame",
    "requestIdleCallback",
    "cancelIdleCallback",
    "addEventListener",
    "removeEventListener",
    "dispatchEvent",
    "getComputedStyle",
    "getSelection",
    "matchMedia",
    "event",
    "onabort",
    "onafterprint",
    "onbeforeprint",
    "onbeforeunload",
    "onblur",
    "oncancel",
    "oncanplay",
    "oncanplaythrough",
    "onchange",
    "onclick",
    "onclose",
    "oncontextmenu",
    "ondblclick",
    "ondrag",
    "ondragend",
    "ondragenter",
    "ondragleave",
    "ondragover",
    "ondragstart",
    "ondrop",
    "ondurationchange",
    "onemptied",
    "onended",
    "onerror",
    "onfocus",
    "onhashchange",
    "oninput",
    "oninvalid",
    "onkeydown",
    "onkeypress",
    "onkeyup",
    "onload",
    "onloadeddata",
    "onloadedmetadata",
    "onloadstart",
    "onmessage",
    "onmousedown",
    "onmousemove",
    "onmouseout",
    "onmouseover",
    "onmouseup",
    "onmousewheel",
    "onoffline",
    "ononline",
    "onpagehide",
    "onpageshow",
    "onpause",
    "onplay",
    "onplaying",
    "onpopstate",
    "onprogress",
    "onratechange",
    "onreset",
    "onresize",
    "onscroll",
    "onseeked",
    "onseeking",
    "onselect",
    "onstalled",
    "onstorage",
    "onsubmit",
    "onsuspend",
    "ontimeupdate",
    "onunhandledrejection",
    "onunload",
    "onvolumechange",
    "onwaiting",
    "onrejectionhandled",
    "innerWidth",
    "innerHeight",
    "outerWidth",
    "outerHeight",
    "devicePixelRatio",
    "scrollX",
    "scrollY",
    "pageXOffset",
    "pageYOffset",
    "personalbar",
    "scrollbars",
    "statusbar",
    "status",
    "screenX",
    "screenY",
    "toolbar",
    "scroll",
    "scrollTo",
    "scrollBy",
    "moveBy",
    "moveTo",
    "resizeBy",
    "resizeTo",
    "open",
    "stop",
    "print",
    "find",
    "alert",
    "confirm",
    "prompt",
    "reportError",
    "btoa",
    "atob",
];

const CROSS_ORIGIN_LOCATION_DENIED_PROPERTIES: &[&str] = &[
    "ancestorOrigins",
    "assign",
    "hash",
    "host",
    "hostname",
    "origin",
    "pathname",
    "port",
    "protocol",
    "reload",
    "search",
    "toString",
];

const CROSS_ORIGIN_WINDOW_NOOP_METHODS: &[&str] = &["blur", "close", "focus"];

const CROSS_ORIGIN_WINDOW_LOCATION_SLOT: &str = "__moliCrossOriginWindowLocation";
const CROSS_ORIGIN_LOCATION_PROXY_SLOT: &str = "__moliCrossOriginLocationProxy";
const CROSS_ORIGIN_LOCATION_PROXY_SELF_SLOT: &str = "__moliCrossOriginLocationProxySelf";
const DETACHED_CROSS_ORIGIN_WINDOW_PROXY_SLOT: &str = "__moliDetachedCrossOriginWindowProxy";
const CROSS_ORIGIN_TOP_WINDOW_PROXY_SLOT: &str = "__moliCrossOriginTopWindowProxy";
const CROSS_ORIGIN_LIGHTWEIGHT_POPUP_ID_SLOT: &str = "__moliCrossOriginLightweightPopupId";
const CROSS_ORIGIN_WINDOW_NAMED_CHILD_SLOTS: &str = "__moliCrossOriginWindowNamedChildSlots";

const CROSS_ORIGIN_ACCESS_ERROR: &str =
    "Blocked a frame with a different origin from accessing a cross-origin frame.";
