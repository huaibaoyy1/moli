use super::file_api::initialize_file_api_runtime_queues;
use super::shared::*;
use super::webassembly_runtime::install_webassembly_runtime_extensions;
use super::window_events::*;
use super::{
    chrome_runtime::install_chrome_runtime_state,
    crypto::install_window_crypto_runtime_state,
    css_runtime::install_css_runtime_state,
    exposed_interfaces::is_lazy_exposed_interface,
    indexed_db::ensure_indexed_db_runtime_state,
    location_runtime::{location_href_slot, sync_document_location_runtime_state_from_window},
    navigation_bootstrap::install_window_location_history_navigation_runtime_state,
    navigator_runtime::{bind_window_navigator_identity_seed, install_navigator_runtime_state},
    performance_runtime::install_default_window_performance_seed,
    trusted_types::install_trusted_types_runtime_state,
    web_storage::{
        install_storage_runtime_state, window_local_storage_getter, window_session_storage_getter,
    },
    window_accessors::{
        WINDOW_DOCUMENT_SLOT, window_document_getter_template, window_inner_width_getter,
        window_length_getter, window_outer_height_getter,
    },
    window_runtime::window_noop_callback,
    window_template::install_window_named_properties_object,
};
use crate::web_api_interfaces;
use crate::{
    document_runtime::{DocumentRuntime, DomHandle},
    native_bridge::{
        self, JsContextHost,
        document::{
            document_all_value_for_receiver, document_cookie_for_receiver,
            set_document_cookie_for_receiver,
        },
    },
    network_host,
    util::{
        callback_data_index_value, callback_data_item, context_host_ptr_from_global_bridge,
        create_script_origin_with_base_url, get_private_value, script_base_url_continuation_data,
        set_private_value, throw_type_error, v8_string, v8str,
    },
    webidl,
    webidl_iterator::install_webidl_collection_iterator_intrinsics,
    window_host,
};
use anyhow::{Result, anyhow, bail};
use moli_script::html_script_element_supports_type;
use moli_webapi_declare::WebApiObject;

#[cfg(test)]
mod tests;

pub(crate) const ORIGINAL_WEBASSEMBLY_INSTANCE_CONSTRUCTOR_SLOT: &str =
    "__moliOriginalWebAssemblyInstanceConstructor";
pub(crate) const ORIGINAL_WEBASSEMBLY_COMPILE_ERROR_CONSTRUCTOR_SLOT: &str =
    "__moliOriginalWebAssemblyCompileErrorConstructor";
pub(crate) const ORIGINAL_WEBASSEMBLY_LINK_ERROR_CONSTRUCTOR_SLOT: &str =
    "__moliOriginalWebAssemblyLinkErrorConstructor";
pub(crate) const ORIGINAL_WEBASSEMBLY_GLOBAL_VALUE_GETTER_SLOT: &str =
    "__moliOriginalWebAssemblyGlobalValueGetter";
const WINDOW_INDEXED_DB_SURFACE_SLOT: &str = "moli.Window.indexedDB";
const WINDOW_ORIGIN_RUNTIME_SLOT: &str = "__moliWindowOriginRuntime";
const WINDOW_STATUS_RUNTIME_SLOT: &str = "__moliWindowStatusRuntime";
const WINDOW_INTRINSIC_EVAL_SLOT: &str = "__moliWindowIntrinsicEval";
pub(in crate::context_bootstrap) const WINDOW_SECURE_CONTEXT_AVAILABLE_SLOT: &str =
    "__moliWindowSecureContextAvailable";


// 保持同一模块作用域，避免拆分后改变 callback 的可见性和 Realm 绑定。
include!("runtime_state/declarations.rs");
include!("runtime_state/window_bindings.rs");
include!("runtime_state/document_bindings.rs");

fn webdriver_constructor_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.is_construct_call() {
        rv.set(args.this().into());
        return;
    }
    webidl::throw_type_error(scope, "WebDriver constructor requires 'new'");
}
#[cfg(feature = "wpt-extensions")]
fn webdriver_delete_all_cookies_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        unsafe { &mut *host_ptr }.delete_all_cookies_for_wpt();
    }
    rv.set(v8::undefined(scope).into());
}

#[cfg(feature = "wpt-extensions")]
pub(crate) fn install_wpt_webdriver_runtime_state(
    scope: &mut v8::PinScope<'_, '_>,
    global: v8::Local<'_, v8::Object>,
) -> Result<()> {
    if global
        .get(scope, v8str(scope, "webdriver").into())
        .is_some_and(|value| !value.is_undefined())
    {
        return Ok(());
    }

    let constructor_key = v8str(scope, "WebDriver");
    let constructor = v8::Function::builder(webdriver_constructor_callback)
        .length(0)
        .build(scope)
        .ok_or_else(|| anyhow!("failed to create WebDriver constructor"))?;
    constructor.set_name(constructor_key);

    let prototype = constructor
        .get(scope, v8str(scope, "prototype").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .ok_or_else(|| anyhow!("failed to get WebDriver.prototype"))?;
    WebDriverPrototypeDeclaration::new()
        .initialize(scope, prototype)
        .map_err(|error| anyhow!("failed to initialize WebDriver.prototype: {error}"))?;
    WebDriverPrototypeMetadataDeclaration::new(constructor)
        .initialize(scope, prototype)
        .map_err(|error| anyhow!("failed to initialize WebDriver prototype metadata: {error}"))?;
    define_global_value(scope, global, "WebDriver", constructor.into())?;
    let webdriver = WebDriverObjectDeclaration::new()
        .bind(scope)
        .map_err(|error| anyhow!("failed to create WebDriver object: {error}"))?;
    define_global_value(scope, global, "webdriver", webdriver.into())
}

pub(crate) fn finish_context_bootstrap(
    scope: &mut v8::PinScope<'_, '_>,
    document_runtime: &mut JsContextHost,
    secure_context_url: &url::Url,
) -> Result<()> {
    super::window_accessors::initialize_cross_origin_window_cache(scope)?;
    super::exposed_interfaces::initialize_realm_interface_registry(
        scope,
        super::exposed_interfaces::RealmKind::Window,
    )?;
    install_window_named_properties_object(scope)?;
    let global = scope.get_current_context().global(scope);
    let secure_context = moli_url::is_potentially_trustworthy_url(secure_context_url);
    super::exposed_interfaces::install_late_window_globals(scope, global, secure_context)?;
    super::global_surface::install_on_global(scope, global, secure_context);
    // V8 creates its inspector-aware console as an own global property after
    // applying the embedder ObjectTemplate. Preserve it for forwarding, then
    // replace it with Moli's observable console object. This property
    // cannot use the Window ObjectTemplate accessor path because V8's own
    // console shadows that descriptor during context creation.
    let console_key = v8str(scope, "console");
    if let Some(original_console) = global.get(scope, console_key.into()) {
        set_private_value(
            scope,
            global,
            WINDOW_ORIGINAL_CONSOLE_SLOT,
            original_console,
        );
    }
    let _ = global.delete(scope, console_key.into());
    install_window_runtime_state(scope, global, document_runtime, secure_context_url)?;
    super::huaibao::install(scope, global)?;
    // WPT harness helper only. Normal builds keep the feature disabled so pages
    // do not observe non-standard `webdriver` / `WebDriver` globals.
    #[cfg(feature = "wpt-extensions")]
    if document_runtime.wpt_extensions_enabled() {
        install_wpt_webdriver_runtime_state(scope, global)?;
    }

    install_node_filter_constants(scope, global);
    for (ctor_name, tag) in [
        ("NodeList", "NodeList"),
        ("HTMLCollection", "HTMLCollection"),
        ("PluginArray", "PluginArray"),
        ("MimeTypeArray", "MimeTypeArray"),
        ("Plugin", "Plugin"),
        ("MimeType", "MimeType"),
        ("Attr", "Attr"),
        ("NamedNodeMap", "NamedNodeMap"),
        ("HTMLAllCollection", "HTMLAllCollection"),
        ("DOMException", "DOMException"),
        ("DocumentType", "DocumentType"),
        ("DOMImplementation", "DOMImplementation"),
        ("DOMTokenList", "DOMTokenList"),
        ("DOMStringMap", "DOMStringMap"),
        ("CustomElementRegistry", "CustomElementRegistry"),
        ("HTMLFormControlsCollection", "HTMLFormControlsCollection"),
        ("HTMLOptionsCollection", "HTMLOptionsCollection"),
        ("RadioNodeList", "RadioNodeList"),
        ("ValidityState", "ValidityState"),
        ("EventTarget", "EventTarget"),
        ("HTMLLabelElement", "HTMLLabelElement"),
        ("NodeIterator", "NodeIterator"),
        ("TreeWalker", "TreeWalker"),
        ("XPathEvaluator", "XPathEvaluator"),
        ("XPathExpression", "XPathExpression"),
        ("XPathResult", "XPathResult"),
        ("SVGLength", "SVGLength"),
        ("SVGNumber", "SVGNumber"),
        ("SVGRect", "SVGRect"),
        ("SVGAnimatedLength", "SVGAnimatedLength"),
        ("SVGLengthList", "SVGLengthList"),
        ("SVGAnimatedLengthList", "SVGAnimatedLengthList"),
        ("SVGAnimatedNumber", "SVGAnimatedNumber"),
        ("SVGNumberList", "SVGNumberList"),
        ("SVGAnimatedNumberList", "SVGAnimatedNumberList"),
        ("SVGAnimatedEnumeration", "SVGAnimatedEnumeration"),
        ("SVGUnitTypes", "SVGUnitTypes"),
        ("SVGAnimatedTransformList", "SVGAnimatedTransformList"),
        ("SVGTransformList", "SVGTransformList"),
        ("SVGTransform", "SVGTransform"),
        ("SVGMatrix", "SVGMatrix"),
        ("StyleSheet", "StyleSheet"),
        ("StyleSheetList", "StyleSheetList"),
        ("MediaList", "MediaList"),
        ("CSSRuleList", "CSSRuleList"),
        ("CSSRule", "CSSRule"),
        ("CSSGroupingRule", "CSSGroupingRule"),
        ("CSSConditionRule", "CSSConditionRule"),
        ("CSSMediaRule", "CSSMediaRule"),
        ("CSSSupportsRule", "CSSSupportsRule"),
        ("CSSContainerRule", "CSSContainerRule"),
        ("CSSLayerBlockRule", "CSSLayerBlockRule"),
        ("CSSLayerStatementRule", "CSSLayerStatementRule"),
        ("CSSScopeRule", "CSSScopeRule"),
        ("CSSImportRule", "CSSImportRule"),
        ("CSSFontFaceRule", "CSSFontFaceRule"),
        ("CSSFontFeatureValuesRule", "CSSFontFeatureValuesRule"),
        ("CSSKeyframesRule", "CSSKeyframesRule"),
        ("CSSKeyframeRule", "CSSKeyframeRule"),
        ("CSSPageRule", "CSSPageRule"),
        ("CSSMarginRule", "CSSMarginRule"),
        ("CSSNamespaceRule", "CSSNamespaceRule"),
        ("CSSCounterStyleRule", "CSSCounterStyleRule"),
        ("CSSStyleRule", "CSSStyleRule"),
        ("CSSNestedDeclarations", "CSSNestedDeclarations"),
        ("CSSStyleDeclaration", "CSSStyleDeclaration"),
        ("CSSStyleProperties", "CSSStyleProperties"),
        ("CSSFontFaceDescriptors", "CSSFontFaceDescriptors"),
        ("CSSPageDescriptors", "CSSPageDescriptors"),
        ("CSSStyleSheet", "CSSStyleSheet"),
        ("FontFace", "FontFace"),
        ("FontFaceSet", "FontFaceSet"),
        ("FontFaceSetLoadEvent", "FontFaceSetLoadEvent"),
        ("BaseAudioContext", "BaseAudioContext"),
        ("OfflineAudioContext", "OfflineAudioContext"),
        ("AudioDestinationNode", "AudioDestinationNode"),
        ("OscillatorNode", "OscillatorNode"),
        ("DynamicsCompressorNode", "DynamicsCompressorNode"),
        ("AnalyserNode", "AnalyserNode"),
        ("BiquadFilterNode", "BiquadFilterNode"),
        ("AudioParam", "AudioParam"),
        ("AudioBuffer", "AudioBuffer"),
        ("AbortSignal", "AbortSignal"),
        ("AbortController", "AbortController"),
        ("TextEncoder", "TextEncoder"),
        ("TextDecoder", "TextDecoder"),
        ("ReadableStream", "ReadableStream"),
        ("ReadableStreamDefaultReader", "ReadableStreamDefaultReader"),
        (
            "ReadableStreamDefaultController",
            "ReadableStreamDefaultController",
        ),
        ("WritableStream", "WritableStream"),
        ("WritableStreamDefaultWriter", "WritableStreamDefaultWriter"),
        (
            "WritableStreamDefaultController",
            "WritableStreamDefaultController",
        ),
        ("TransformStream", "TransformStream"),
        (
            "TransformStreamDefaultController",
            "TransformStreamDefaultController",
        ),
        ("TextEncoderStream", "TextEncoderStream"),
        ("TextDecoderStream", "TextDecoderStream"),
        ("Performance", "Performance"),
        ("PerformanceEntry", "PerformanceEntry"),
        ("PerformanceMark", "PerformanceMark"),
        ("PerformanceMeasure", "PerformanceMeasure"),
        ("PerformanceResourceTiming", "PerformanceResourceTiming"),
        ("EventCounts", "EventCounts"),
        ("MediaQueryList", "MediaQueryList"),
        ("MediaError", "MediaError"),
        ("TextTrack", "TextTrack"),
        ("TextTrackList", "TextTrackList"),
        ("TextTrackCue", "TextTrackCue"),
        ("TextTrackCueList", "TextTrackCueList"),
        ("TrackEvent", "TrackEvent"),
        ("VTTCue", "VTTCue"),
        ("Crypto", "Crypto"),
        ("SubtleCrypto", "SubtleCrypto"),
        ("CryptoKey", "CryptoKey"),
        ("VisualViewport", "VisualViewport"),
        ("Navigator", "Navigator"),
        ("Permissions", "Permissions"),
        ("PermissionStatus", "PermissionStatus"),
        ("MediaDevices", "MediaDevices"),
        ("Clipboard", "Clipboard"),
        ("ClipboardItem", "ClipboardItem"),
        ("MediaCapabilities", "MediaCapabilities"),
        ("Screen", "Screen"),
        ("ScreenOrientation", "ScreenOrientation"),
        ("Touch", "Touch"),
        ("TouchList", "TouchList"),
        ("TouchEvent", "TouchEvent"),
        ("BroadcastChannel", "BroadcastChannel"),
        ("EventSource", "EventSource"),
        ("MessageChannel", "MessageChannel"),
        ("MessagePort", "MessagePort"),
        ("Event", "Event"),
        ("CustomEvent", "CustomEvent"),
        ("DragEvent", "DragEvent"),
        ("InputEvent", "InputEvent"),
        ("MessageEvent", "MessageEvent"),
        ("StorageEvent", "StorageEvent"),
        ("PageTransitionEvent", "PageTransitionEvent"),
        ("PopStateEvent", "PopStateEvent"),
        (
            "NavigationCurrentEntryChangeEvent",
            "NavigationCurrentEntryChangeEvent",
        ),
        ("NavigateEvent", "NavigateEvent"),
        ("ErrorEvent", "ErrorEvent"),
        ("CloseEvent", "CloseEvent"),
        ("SubmitEvent", "SubmitEvent"),
        ("FormDataEvent", "FormDataEvent"),
        ("Worker", "Worker"),
        ("SharedWorker", "SharedWorker"),
        ("WebSocket", "WebSocket"),
        ("WebSocketError", "WebSocketError"),
        ("WebSocketStream", "WebSocketStream"),
        ("RTCPeerConnection", "RTCPeerConnection"),
        ("RTCIceCandidate", "RTCIceCandidate"),
        ("RTCSessionDescription", "RTCSessionDescription"),
        ("RTCPeerConnectionIceEvent", "RTCPeerConnectionIceEvent"),
        ("RTCDataChannelEvent", "RTCDataChannelEvent"),
        ("RTCRtpReceiver", "RTCRtpReceiver"),
        ("RTCDataChannel", "RTCDataChannel"),
        ("Blob", "Blob"),
        ("File", "File"),
        ("DataTransfer", "DataTransfer"),
        ("ImageData", "ImageData"),
        ("ImageBitmap", "ImageBitmap"),
        ("CanvasGradient", "CanvasGradient"),
        ("CanvasPattern", "CanvasPattern"),
        ("TextMetrics", "TextMetrics"),
        ("Path2D", "Path2D"),
        ("OffscreenCanvas", "OffscreenCanvas"),
        ("CanvasRenderingContext2D", "CanvasRenderingContext2D"),
        (
            "OffscreenCanvasRenderingContext2D",
            "OffscreenCanvasRenderingContext2D",
        ),
        ("WebGLRenderingContext", "WebGLRenderingContext"),
        ("WebGL2RenderingContext", "WebGL2RenderingContext"),
        ("WebGLObject", "WebGLObject"),
        ("WebGLBuffer", "WebGLBuffer"),
        ("WebGLFramebuffer", "WebGLFramebuffer"),
        ("WebGLProgram", "WebGLProgram"),
        ("WebGLRenderbuffer", "WebGLRenderbuffer"),
        ("WebGLShader", "WebGLShader"),
        ("WebGLUniformLocation", "WebGLUniformLocation"),
        ("WEBGL_debug_renderer_info", "WEBGL_debug_renderer_info"),
        ("WEBGL_lose_context", "WEBGL_lose_context"),
        ("FileList", "FileList"),
        ("FileReader", "FileReader"),
        ("DOMRect", "DOMRect"),
        ("DOMPoint", "DOMPoint"),
        ("CaretPosition", "CaretPosition"),
        ("DOMMatrixReadOnly", "DOMMatrixReadOnly"),
        ("DOMMatrix", "DOMMatrix"),
        ("DOMParser", "DOMParser"),
        ("XMLSerializer", "XMLSerializer"),
        ("MutationObserver", "MutationObserver"),
        ("MutationRecord", "MutationRecord"),
        ("IntersectionObserver", "IntersectionObserver"),
        ("IntersectionObserverEntry", "IntersectionObserverEntry"),
        ("ResizeObserver", "ResizeObserver"),
        ("PerformanceObserver", "PerformanceObserver"),
        (
            "PerformanceObserverEntryList",
            "PerformanceObserverEntryList",
        ),
        ("PerformanceTiming", "PerformanceTiming"),
        ("PerformanceNavigation", "PerformanceNavigation"),
        ("NavigatorUAData", "NavigatorUAData"),
        ("StorageManager", "StorageManager"),
        ("StorageEstimate", "StorageEstimate"),
        ("StorageAccessHandle", "StorageAccessHandle"),
        ("StorageBucketManager", "StorageBucketManager"),
        ("StorageBucket", "StorageBucket"),
        ("FileSystemHandle", "FileSystemHandle"),
        ("FileSystemFileHandle", "FileSystemFileHandle"),
        ("FileSystemDirectoryHandle", "FileSystemDirectoryHandle"),
        (
            "FileSystemWritableFileStream",
            "FileSystemWritableFileStream",
        ),
        ("IdleDeadline", "IdleDeadline"),
        ("AbstractRange", "AbstractRange"),
        ("Range", "Range"),
        ("Selection", "Selection"),
        ("History", "History"),
        ("Location", "Location"),
        ("Navigation", "Navigation"),
        ("NavigationHistoryEntry", "NavigationHistoryEntry"),
        ("NavigationActivation", "NavigationActivation"),
        ("NavigationTransition", "NavigationTransition"),
        ("URL", "URL"),
        ("URLSearchParams", "URLSearchParams"),
        ("FormData", "FormData"),
        ("Headers", "Headers"),
        ("Request", "Request"),
        ("Response", "Response"),
        ("XMLHttpRequest", "XMLHttpRequest"),
        ("IDBFactory", "IDBFactory"),
        ("IDBRequest", "IDBRequest"),
        ("IDBOpenDBRequest", "IDBOpenDBRequest"),
        ("IDBDatabase", "IDBDatabase"),
        ("IDBTransaction", "IDBTransaction"),
        ("IDBObjectStore", "IDBObjectStore"),
        ("IDBIndex", "IDBIndex"),
        ("IDBCursor", "IDBCursor"),
        ("IDBCursorWithValue", "IDBCursorWithValue"),
        ("IDBKeyRange", "IDBKeyRange"),
        ("IDBVersionChangeEvent", "IDBVersionChangeEvent"),
        ("Window", "Window"),
    ] {
        if is_lazy_exposed_interface(scope, ctor_name) {
            continue;
        }
        install_to_string_tag(scope, global, ctor_name, tag);
    }
    install_window_global_accessors(scope, global);

    native_bridge::install_detached_bridge_methods(scope);
    initialize_file_api_runtime_queues(scope, global)?;
    super::exposed_interfaces::capture_eager_intrinsic_interfaces(
        scope,
        global,
        super::exposed_interfaces::RealmKind::Window,
    )?;
    Ok(())
}

pub(crate) fn set_window_origin_runtime_state(
    scope: &mut v8::PinScope<'_, '_>,
    window: v8::Local<'_, v8::Object>,
    origin: &str,
) -> Result<()> {
    let origin_value =
        v8_string(scope, origin).ok_or_else(|| anyhow!("failed to allocate Window.origin"))?;
    set_private_value(
        scope,
        window,
        WINDOW_ORIGIN_RUNTIME_SLOT,
        origin_value.into(),
    );
    Ok(())
}

pub(crate) fn install_webassembly_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let Some(webassembly) = global
        .get(scope, v8str(scope, "WebAssembly").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return Ok(());
    };
    for (name, slot) in [
        ("Instance", ORIGINAL_WEBASSEMBLY_INSTANCE_CONSTRUCTOR_SLOT),
        (
            "CompileError",
            ORIGINAL_WEBASSEMBLY_COMPILE_ERROR_CONSTRUCTOR_SLOT,
        ),
        (
            "LinkError",
            ORIGINAL_WEBASSEMBLY_LINK_ERROR_CONSTRUCTOR_SLOT,
        ),
    ] {
        let Some(constructor) = webassembly
            .get(scope, v8str(scope, name).into())
            .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
        else {
            continue;
        };
        set_private_value(scope, global, slot, constructor.into());
    }
    store_webassembly_global_value_getter(scope, global, webassembly);
    install_webassembly_runtime_extensions(scope)?;
    install_webassembly_namespace_instance(scope, webassembly);
    super::webassembly_runtime::capture_webassembly_default_prototypes(scope, global, webassembly);
    Ok(())
}

fn store_webassembly_global_value_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    webassembly: v8::Local<'s, v8::Object>,
) {
    let Some(global_constructor) = webassembly
        .get(scope, v8str(scope, "Global").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    else {
        return;
    };
    let Some(global_prototype) = global_constructor
        .get(scope, v8str(scope, "prototype").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return;
    };
    let Some(descriptor) =
        global_prototype.get_own_property_descriptor(scope, v8str(scope, "value").into())
    else {
        return;
    };
    let Ok(descriptor) = v8::Local::<v8::Object>::try_from(descriptor) else {
        return;
    };
    let Some(getter) = descriptor
        .get(scope, v8str(scope, "get").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    else {
        return;
    };
    set_private_value(
        scope,
        global,
        ORIGINAL_WEBASSEMBLY_GLOBAL_VALUE_GETTER_SLOT,
        getter.into(),
    );
}

fn install_webassembly_namespace_instance<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    webassembly: v8::Local<'s, v8::Object>,
) {
    let key = v8str(scope, "namespaceInstance");
    if webassembly
        .get(scope, key.into())
        .is_some_and(|value| value.is_function())
    {
        return;
    }
    let _ = WebAssemblyNamespaceDeclaration::default().initialize(scope, webassembly);
}

fn webassembly_namespace_instance_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok(namespace) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        throw_type_error(scope, "WebAssembly namespace object expected.");
        return;
    };

    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope)
        && let Some(instance) =
            (unsafe { &*host_ptr }).native_wasm_instance_for_namespace(scope, namespace)
    {
        rv.set(instance.into());
        return;
    }

    if let Some(instance) = crate::worker::worker_wasm_instance_for_namespace(scope, namespace) {
        rv.set(instance.into());
        return;
    }

    throw_type_error(scope, "WebAssembly namespace object expected.");
}
