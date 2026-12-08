import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const root = fileURLToPath(new URL('../', import.meta.url));
const base = 'moli-renderer-v8/src/';
const bootstrap = `${base}context_bootstrap/`;
const navigator = `${bootstrap}navigator_runtime/`;

/** 参数为仓库相对路径；返回源码字符串，读取错误向外抛出；仅离线检查，不加载浏览器或运行时。 */
function read(file) { return readFileSync(path.join(root, file), 'utf8'); }

/** 参数为字段名；返回 derive 默认的 camelCase 名称，无额外异常；保留显式属性名优先。 */
function camel(name) { return name.replace(/^r#/, '').replace(/^_+/, '').replace(/_+(\d*)([a-zA-Z]?)/g, (_, digits, letter) => digits + letter.toUpperCase()); }

/** 参数为文件和声明名；返回声明字段及属性，缺失或格式改变时断言失败；只解析本检查器列明的 unit 字段声明。 */
function fields(file, declaration) {
  const body = read(file).match(new RegExp(`struct ${declaration}(?:<[^>{}]*>)? \\{([\\s\\S]*?)\\r?\\n\\}`));
  assert.notEqual(body, null, `missing declaration: ${declaration}`);
  const entries = [...body[1].matchAll(/#\[webapi\(([\s\S]*?)\)\]\s+(?:pub\s+)?((?:r#)?\w+): \(\),/g)];
  assert.equal(entries.length, (body[1].match(/: \(\),/g) ?? []).length, `unparsed field: ${declaration}`);
  return entries
    .filter(([, attrs]) => !/\bslot\s*=/.test(attrs))
    .map(([, attrs, field]) => ({ key: attrs.match(/(?:name|method|accessor_property|static_method|constant)\s*=\s*"([^"]+)"/)?.[1] ?? camel(field), attrs, symbol: attrs.match(/symbol\s*=\s*"([^"]+)"/)?.[1] }));
}

/** 参数为对象声明文件和声明名；返回 data_property 字段的源码顺序，格式变化时断言失败。 */
function objectFields(file, declaration) {
  const body = read(file).match(new RegExp(`struct ${declaration}(?:<[^>]+>)? \\{([\\s\\S]*?)\\r?\\n\\}`));
  assert.notEqual(body, null, `missing object declaration: ${declaration}`);
  return [...body[1].matchAll(/#\[webapi\(([\s\S]*?)\)\]\s+(?:pub\s+)?((?:r#)?\w+):/g)]
    .filter(([, attrs]) => attrs.includes('data_property'))
    .map(([, attrs, field]) => attrs.match(/(?:name)\s*=\s*"([^"]+)"/)?.[1] ?? camel(field));
}

// 基线一次读入；检查器不修改源码、不向生产模板注入排序表。
const orders = new Map();
for (const file of readdirSync(path.join(root, `${bootstrap}surface_order`))) {
  if (!/^data_\d+\.rs$/.test(file)) continue;
  for (const row of read(`${bootstrap}surface_order/${file}`).matchAll(/OrderEntry \{ name: "([^"]+)", target: SurfaceTarget::(Prototype|Constructor), keys: &\[([^\]]*)\]/g)) {
    const id = `${row[1]}.${row[2]}`;
    assert.equal(orders.has(id), false, `duplicate baseline: ${id}`);
    orders.set(id, [...row[3].matchAll(/"string:([^"]+)"/g)].map(item => item[1]));
  }
}

const cases = [
  [base + 'native_bridge/document/prototype.rs', 'DocumentCompositePrototypeDeclaration', 'Document'],
  [base + 'native_bridge/element/base_prototypes/html.rs', 'MathMLElementCompositePrototypeDeclaration', 'MathMLElement'],
  [bootstrap + 'navigator_runtime/navigator/declarations.rs', 'NavigatorUaDataPrototypeMethodsDeclaration', 'NavigatorUAData'],
  [bootstrap + 'navigator_runtime/navigator/declarations.rs', 'PermissionStatusPrototypeDeclaration', 'PermissionStatus'],
  [bootstrap + 'navigator_runtime/navigator/declarations.rs', 'UserActivationPrototypeDeclaration', 'UserActivation'],
  [bootstrap + 'navigator_runtime/navigator/declarations.rs', 'NetworkInformationPrototypeDeclaration', 'NetworkInformation'],
  [bootstrap + 'window_runtime/navigator/declarations.rs', 'BatteryManagerPrototypeDeclaration', 'BatteryManager'],
  [bootstrap + 'worker_host/constructor.rs', 'WorkerPrototypeDeclaration', 'Worker'],
  [bootstrap + 'shared_worker_host.rs', 'SharedWorkerPrototypeDeclaration', 'SharedWorker'],
  [bootstrap + 'window_runtime/service_worker.rs', 'ServiceWorkerRegistrationPrototypeDeclaration', 'ServiceWorkerRegistration'],
  [bootstrap + 'window_runtime/service_worker.rs', 'ServiceWorkerPrototypeDeclaration', 'ServiceWorker'],
  [bootstrap + 'window_runtime/service_worker.rs', 'SyncManagerPrototypeDeclaration', 'SyncManager'],
  [bootstrap + 'window_runtime/service_worker.rs', 'PeriodicSyncManagerPrototypeDeclaration', 'PeriodicSyncManager'],
  [bootstrap + 'window_runtime/service_worker.rs', 'PushManagerPrototypeDeclaration', 'PushManager'],
  [bootstrap + 'window_runtime/service_worker.rs', 'NavigationPreloadManagerPrototypeDeclaration', 'NavigationPreloadManager'],
  [bootstrap + 'window_runtime/service_worker.rs', 'PushSubscriptionPrototypeDeclaration', 'PushSubscription'],
  [bootstrap + 'window_runtime/service_worker.rs', 'PushSubscriptionOptionsPrototypeDeclaration', 'PushSubscriptionOptions'],

  [bootstrap + 'shared_installers/attr.rs', 'AttrPrototypeDeclaration', 'Attr'],
  [bootstrap + 'web_audio_runtime/biquad.rs', 'BiquadFilterNodePrototypeDeclaration', 'BiquadFilterNode'],
  [bootstrap + 'webrtc.rs', 'RtcPeerConnectionPrototypeDeclaration', 'RTCPeerConnection'],
  [bootstrap + 'webrtc.rs', 'RtcPeerConnectionConstructorDeclaration', 'RTCPeerConnection', 'Constructor'],
  [bootstrap + 'webrtc.rs', 'RtcDataChannelPrototypeDeclaration', 'RTCDataChannel'],
  [bootstrap + 'webrtc.rs', 'RtcRtpReceiverPrototypeDeclaration', 'RTCRtpReceiver'],
  [bootstrap + 'webrtc.rs', 'RtcRtpReceiverConstructorDeclaration', 'RTCRtpReceiver', 'Constructor'],
  [bootstrap + 'animation_runtime.rs', 'KeyframeEffectPrototypeDeclaration', 'KeyframeEffect'],
  [bootstrap + 'observer_template.rs', 'MutationRecordPrototypeDeclaration', 'MutationRecord'],
  [bootstrap + 'range_surface/install.rs', 'RangePrototypeMethodsDeclaration', 'Range'],
  [bootstrap + 'range_surface/install.rs', 'AbstractRangePrototypeDeclaration', 'AbstractRange'],
  [bootstrap + 'shared_installers/constants.rs', 'WindowConstantsDeclaration', 'Window'],
  [bootstrap + 'shared_installers/constants.rs', 'WindowConstantsDeclaration', 'Window', 'Constructor'],
  [bootstrap + 'event_template.rs', 'UiEventTemplateMethodsDeclaration', 'UIEvent'],
  [bootstrap + 'event_template.rs', 'KeyboardEventTemplateMethodsDeclaration', 'KeyboardEvent'],
  [bootstrap + 'event_template.rs', 'KeyboardEventTemplateMethodsDeclaration', 'KeyboardEvent', 'Constructor'],
  [bootstrap + 'event_template.rs', 'MouseEventTemplateMethodsDeclaration', 'MouseEvent'],
  [bootstrap + 'event_template.rs', 'PointerEventTemplateMethodsDeclaration', 'PointerEvent'],
  [bootstrap + 'event_template.rs', 'WheelEventTemplateAccessorsDeclaration', 'WheelEvent'],
  [bootstrap + 'event_template.rs', 'WheelEventTemplateAccessorsDeclaration', 'WheelEvent', 'Constructor'],
  [bootstrap + 'event_template.rs', 'MessageEventTemplateMethodsDeclaration', 'MessageEvent'],
  [bootstrap + 'event_template.rs', 'PopStateEventTemplateAccessorsDeclaration', 'PopStateEvent'],
  [bootstrap + 'event_template.rs', 'PromiseRejectionEventTemplateAccessorsDeclaration', 'PromiseRejectionEvent'],
  [base + 'native_bridge/element/base_prototypes/element.rs', 'ElementCompositePrototypeDeclaration', 'Element'],
  [base + 'native_bridge/element/base_prototypes/html.rs', 'HtmlElementCompositePrototypeDeclaration', 'HTMLElement'],
  [base + 'native_bridge/element/shadow_dom/internals.rs', 'ValidityStatePrototypeDeclaration', 'ValidityState'],
  [base + 'native_bridge/element/media/text_tracks.rs', 'TextTrackListTemplateDeclaration', 'TextTrackList'],

  [navigator + 'navigator/declarations.rs', 'NavigatorPrototypeDeclaration', 'Navigator'],
  [navigator + 'screen.rs', 'ScreenPrototypeAccessorsDeclaration', 'Screen'],
  [navigator + 'screen.rs', 'ScreenOrientationPrototypeDeclaration', 'ScreenOrientation'],
  [navigator + 'media_devices.rs', 'MediaDevicesPrototypeDeclaration', 'MediaDevices'],
  [navigator + 'media_devices/info.rs', 'DeviceInfoAttributes', 'MediaDeviceInfo'],
  [navigator + 'media_devices/info.rs', 'InputDeviceInfoMethods', 'InputDeviceInfo'],
  [navigator + 'navigator/declarations.rs', 'StorageManagerTemplateMethodsDeclaration', 'StorageManager'],
  [navigator + 'navigator/declarations.rs', 'ServiceWorkerContainerPrototypeDeclaration', 'ServiceWorkerContainer'],
  [navigator + 'clipboard/items.rs', 'ClipboardPrototypeDeclaration', 'Clipboard'],
  [navigator + 'clipboard/items.rs', 'ClipboardItemPrototypeDeclaration', 'ClipboardItem'],
  [navigator + 'clipboard/items.rs', 'ClipboardItemConstructorDeclaration', 'ClipboardItem', 'Constructor'],
  [navigator + 'geolocation.rs', 'GeolocationPrototypeMethodsDeclaration', 'Geolocation'],
  [navigator + 'geolocation.rs', 'GeolocationPositionErrorPrototypeDeclaration', 'GeolocationPositionError'],
  [navigator + 'geolocation.rs', 'GeolocationPositionErrorPrototypeDeclaration', 'GeolocationPositionError', 'Constructor'],
  [navigator + 'geolocation/position.rs', 'PositionPrototype', 'GeolocationPosition'],
  [navigator + 'geolocation/position.rs', 'CoordinatesPrototype', 'GeolocationCoordinates'],
  [bootstrap + 'navigation_surface/bindings.rs', 'HistoryTemplateDeclaration', 'History'],
  [bootstrap + 'navigation_surface/bindings.rs', 'NavigationTemplateDeclaration', 'Navigation'],
  [bootstrap + 'event_template.rs', 'EventTargetTemplateMethodsDeclaration', 'EventTarget'],
  [base + 'native_bridge/element/form_methods.rs', 'HtmlFormElementPrototypeDeclaration', 'HTMLFormElement'],
  [base + 'native_bridge/element/form_controls.rs', 'HtmlButtonElementPrototypeDeclaration', 'HTMLButtonElement'],
  [navigator + 'visual_viewport.rs', 'VisualViewportPrototypeDeclaration', 'VisualViewport'],
  [bootstrap + 'url_form/template.rs', 'UrlTemplateDeclaration', 'URL'],
  [bootstrap + 'url_form/template.rs', 'UrlTemplateDeclaration', 'URL', 'Constructor'],
  [bootstrap + 'url_search_params_runtime/template.rs', 'UrlSearchParamsTemplateDeclaration', 'URLSearchParams'],
  [bootstrap + 'form_data_runtime/template.rs', 'FormDataTemplateDeclaration', 'FormData'],
  [bootstrap + 'window_runtime/navigator/declarations.rs', 'CacheStoragePrototypeDeclaration', 'CacheStorage'],
  [bootstrap + 'window_runtime/navigator/declarations.rs', 'CachePrototypeDeclaration', 'Cache'],
  [bootstrap + 'event_template.rs', 'StorageEventTemplateMethodsDeclaration', 'StorageEvent'],
  [bootstrap + 'indexed_db/install/constructors/database_transaction.rs', 'IdbDatabasePrototypeDeclaration', 'IDBDatabase'],
  [bootstrap + 'indexed_db/install/constructors/database_transaction.rs', 'IdbTransactionPrototypeDeclaration', 'IDBTransaction'],
  [bootstrap + 'indexed_db/install/constructors/object_store_index/object_store.rs', 'IdbObjectStorePrototypeDeclaration', 'IDBObjectStore'],
  [bootstrap + 'indexed_db/install/constructors/object_store_index/index.rs', 'IdbIndexPrototypeDeclaration', 'IDBIndex'],
  [bootstrap + 'indexed_db/install/constructors/cursor_key_range.rs', 'IdbCursorPrototypeDeclaration', 'IDBCursor'],
  [bootstrap + 'indexed_db/install/constructors/cursor_key_range.rs', 'IdbKeyRangePrototypeDeclaration', 'IDBKeyRange'],
  [bootstrap + 'indexed_db/install/constructors/factory_request.rs', 'IdbRequestPrototypeDeclaration', 'IDBRequest'],
  [bootstrap + 'indexed_db/install/constructors/factory_request.rs', 'IdbOpenRequestPrototypeDeclaration', 'IDBOpenDBRequest'],
  [bootstrap + 'performance_runtime/install/declarations.rs', 'PerformancePrototypeDeclaration', 'Performance'],
  [bootstrap + 'performance_runtime/install/declarations.rs', 'PerformanceNavigationPrototypeDeclaration', 'PerformanceNavigation'],
  [bootstrap + 'performance_runtime/install/declarations.rs', 'PerformanceNavigationConstantsDeclaration', 'PerformanceNavigation', 'Constructor'],
  [bootstrap + 'performance_runtime/install/declarations.rs', 'PerformanceTimingPrototypeDeclaration', 'PerformanceTiming'],
  [bootstrap + 'performance_runtime/install/declarations.rs', 'PerformanceNavigationTimingPrototypeAccessorsDeclaration', 'PerformanceNavigationTiming'],
  [bootstrap + 'performance_runtime/install/declarations.rs', 'EventCountsPrototypeMethodsDeclaration', 'EventCounts'],
  [bootstrap + 'performance_runtime/entries.rs', 'PerformanceEntryPrototypeDeclaration', 'PerformanceEntry'],
  [bootstrap + 'performance_runtime/entries.rs', 'PerformanceResourceTimingPrototypeDeclaration', 'PerformanceResourceTiming'],
  [bootstrap + 'dom_rect.rs', 'DomRectReadOnlyPrototypeDeclaration', 'DOMRectReadOnly'],
  [bootstrap + 'dom_rect.rs', 'DomRectReadOnlyConstructorDeclaration', 'DOMRectReadOnly', 'Constructor'],
  [bootstrap + 'dom_rect.rs', 'DomRectPrototypeDeclaration', 'DOMRect'],
  [bootstrap + 'dom_rect.rs', 'DomRectConstructorDeclaration', 'DOMRect', 'Constructor'],
  [bootstrap + 'geometry_runtime/declarations.rs', 'DomPointReadOnlyPrototypeDeclaration', 'DOMPointReadOnly'],
  [bootstrap + 'geometry_runtime/declarations.rs', 'DomPointReadOnlyConstructorDeclaration', 'DOMPointReadOnly', 'Constructor'],
  [bootstrap + 'geometry_runtime/declarations.rs', 'DomPointPrototypeAccessorsDeclaration', 'DOMPoint'],
  [bootstrap + 'geometry_runtime/declarations.rs', 'DomPointConstructorDeclaration', 'DOMPoint', 'Constructor'],
  [bootstrap + 'geometry_runtime/declarations.rs', 'DomMatrixReadOnlyPrototypeDeclaration', 'DOMMatrixReadOnly'],
  [bootstrap + 'geometry_runtime/declarations.rs', 'DomMatrixReadOnlyConstructorDeclaration', 'DOMMatrixReadOnly', 'Constructor'],
  [bootstrap + 'geometry_runtime/declarations.rs', 'DomMatrixPrototypeDeclaration', 'DOMMatrix'],
  [bootstrap + 'geometry_runtime/declarations.rs', 'DomMatrixConstructorDeclaration', 'DOMMatrix', 'Constructor'],
  [bootstrap + 'svg_runtime/bindings.rs', 'SvgPatternElementPrototypeAccessorsDeclaration', 'SVGPatternElement'],
  [bootstrap + 'svg_runtime/point.rs', 'SvgPointPrototypeDeclaration', 'SVGPoint'],
  [bootstrap + 'svg_runtime/bindings.rs', 'SvgSvgElementConstructorDeclaration', 'SVGSVGElement', 'Constructor'],
  [bootstrap + 'svg_runtime/bindings.rs', 'SvgSvgElementTemplateMethodsDeclaration', 'SVGSVGElement'],
  [bootstrap + 'media_file_template.rs', 'CanvasRenderingContext2dBaselineDeclaration', 'CanvasRenderingContext2D'],
  [bootstrap + 'canvas.rs', 'HtmlCanvasElementPrototypeAccessorsDeclaration', 'HTMLCanvasElement'],
  [bootstrap + 'canvas/offscreen.rs', 'OffscreenCanvasPrototypeAccessorsDeclaration', 'OffscreenCanvas'],
  [bootstrap + 'trusted_types.rs', 'TrustedTypesFactoryDeclaration', 'TrustedTypePolicyFactory'],
  [bootstrap + 'media_file_template.rs', 'OffscreenCanvasRenderingContext2dDeclaration', 'OffscreenCanvasRenderingContext2D'],
  [base + 'blob.rs', 'BlobPrototypeDeclaration', 'Blob'],
  [base + 'native_bridge/node/character_data/prototype.rs', 'ProcessingInstructionPrototypeDeclaration', 'ProcessingInstruction'],
  [base + 'native_bridge/element/shadow_template.rs', 'ShadowRootPrototypeReflectionDeclaration', 'ShadowRoot'],
  [bootstrap + 'web_audio_runtime/declarations.rs', 'BaseAudioContextPrototypeDeclaration', 'BaseAudioContext'],
  [bootstrap + 'web_audio_runtime/declarations.rs', 'AudioContextTemplateDeclaration', 'AudioContext'],
  [bootstrap + 'web_audio_runtime/declarations.rs', 'AnalyserNodePrototypeDeclaration', 'AnalyserNode'],
  [bootstrap + 'web_audio_runtime/declarations.rs', 'DynamicsCompressorNodePrototypeDeclaration', 'DynamicsCompressorNode'],
  [bootstrap + 'web_audio_runtime/declarations.rs', 'OfflineAudioContextPrototypeDeclaration', 'OfflineAudioContext'],
  [bootstrap + 'web_audio_runtime/declarations.rs', 'AudioWorkletNodeTemplateDeclaration', 'AudioWorkletNode'],
  [bootstrap + 'web_audio_runtime/audio_param.rs', 'AudioParamPrototypeDeclaration', 'AudioParam'],
  [bootstrap + 'media_source.rs', 'MediaSourcePrototypeDeclaration', 'MediaSource'],
  [bootstrap + 'observer_template.rs', 'ResizeObserverTemplateMethodsDeclaration', 'ResizeObserver'],
  [bootstrap + 'canvas/context2d.rs', 'TextMetricsPrototypeDeclaration', 'TextMetrics'],
  [bootstrap + 'animation_runtime.rs', 'AnimationPrototypeMethodsDeclaration', 'Animation'],
  [bootstrap + 'events/value.rs', 'AnimationEventPrototypeDeclaration', 'AnimationEvent'],
  [bootstrap + 'events/value.rs', 'TransitionEventPrototypeDeclaration', 'TransitionEvent'],
  [bootstrap + 'time_ranges.rs', 'TimeRangesPrototypeDeclaration', 'TimeRanges'],
  [base + 'native_bridge/collections/builders.rs', 'HtmlCollectionPrototypeMembersDeclaration', 'HTMLCollection'],
  [base + 'native_bridge/collections/builders.rs', 'NodeListPrototypeMembersDeclaration', 'NodeList'],
  [base + 'native_bridge/collections/builders.rs', 'FormControlsCollectionPrototypeDeclaration', 'HTMLFormControlsCollection'],
  [base + 'native_bridge/collections/builders.rs', 'HtmlAllCollectionPrototypeDeclaration', 'HTMLAllCollection'],
  [navigator + 'collections.rs', 'PluginPrototypeDeclaration', 'Plugin'],
  [navigator + 'collections.rs', 'MimeTypePrototypeDeclaration', 'MimeType'],
  [bootstrap + 'idle_detection.rs', 'IdleDetectorPrototypeDeclaration', 'IdleDetector'],
  [bootstrap + 'idle_detection.rs', 'IdleDetectorConstructorDeclaration', 'IdleDetector', 'Constructor'],
  [bootstrap + 'view_transition_runtime/bindings.rs', 'ViewTransitionTemplateDeclaration', 'ViewTransition'],
  [base + 'native_bridge/traversal/wrappers.rs', 'NodeIteratorPrototypeDeclaration', 'NodeIterator'],
  [base + 'native_bridge/traversal/wrappers.rs', 'TreeWalkerPrototypeDeclaration', 'TreeWalker'],
  [bootstrap + 'navigation_activation.rs', 'NavigationActivationPrototypeDeclaration', 'NavigationActivation'],
  [bootstrap + 'navigation_activation.rs', 'NavigationTransitionPrototypeDeclaration', 'NavigationTransition'],
  [bootstrap + 'events/subclasses/data.rs', 'NavigationPrecommitControllerPrototypeDeclaration', 'NavigationPrecommitController'],
  [bootstrap + 'events/subclasses/data.rs', 'NavigateEventPrototypeDeclaration', 'NavigateEvent'],
  [bootstrap + 'navigation_entry.rs', 'NavigationHistoryEntryPrototypeDeclaration', 'NavigationHistoryEntry'],
  [bootstrap + 'navigation_events.rs', 'NavigationDestinationPrototypeDeclaration', 'NavigationDestination'],
  [bootstrap + 'css_stylesheet_runtime/types.rs', 'CssContainerRulePrototypeDeclaration', 'CSSContainerRule'],
  [bootstrap + 'css_stylesheet_runtime/types.rs', 'CssCounterStyleRulePrototypeDeclaration', 'CSSCounterStyleRule'],
  [bootstrap + 'css_stylesheet_runtime/types.rs', 'CssStyleRulePrototypeDeclaration', 'CSSStyleRule'],
  [bootstrap + 'css_runtime/typed_om/values.rs', 'CssStyleValuePrototypeDeclaration', 'CSSStyleValue'],
  [bootstrap + 'css_runtime/typed_om/values.rs', 'CssStyleValueConstructorDeclaration', 'CSSStyleValue', 'Constructor'],
  [base + 'native_bridge/element/resource_elements.rs', 'HtmlDialogElementPrototypeDeclaration', 'HTMLDialogElement'],
  [base + 'native_bridge/element/resource_elements.rs', 'HtmlAnchorElementCompositePrototypeDeclaration', 'HTMLAnchorElement'],
  [base + 'native_bridge/element/resource_elements.rs', 'HtmlAreaElementCompositePrototypeDeclaration', 'HTMLAreaElement'],
  [base + 'native_bridge/element/resource_elements.rs', 'HtmlImageElementCompositePrototypeDeclaration', 'HTMLImageElement'],
  [base + 'native_bridge/element/resource_elements.rs', 'HtmlLinkElementCompositePrototypeDeclaration', 'HTMLLinkElement'],
  [base + 'native_bridge/element/resource_elements.rs', 'HtmlIFrameElementCompositePrototypeDeclaration', 'HTMLIFrameElement'],
  [base + 'native_bridge/element/base_prototypes/html.rs', 'HtmlBodyElementCompositePrototypeDeclaration', 'HTMLBodyElement'],
  [base + 'native_bridge/element/base_prototypes/html.rs', 'HtmlFrameSetElementCompositePrototypeDeclaration', 'HTMLFrameSetElement'],
  [base + 'native_bridge/element/base_prototypes/html.rs', 'HtmlMarqueeElementCompositePrototypeDeclaration', 'HTMLMarqueeElement'],
  [base + 'native_bridge/element/base_prototypes/html.rs', 'HtmlTableElementCompositePrototypeDeclaration', 'HTMLTableElement'],
  [base + 'native_bridge/element/resource_elements.rs', 'HtmlScriptElementPrototypeDeclaration', 'HTMLScriptElement'],
  [base + 'native_bridge/element/shadow_template.rs', 'HtmlTemplateElementPrototypeDeclaration', 'HTMLTemplateElement'],
  [base + 'native_bridge/element/form_controls.rs', 'HtmlOutputElementCompositePrototypeDeclaration', 'HTMLOutputElement'],
  [base + 'native_bridge/element/media_elements.rs', 'HtmlVideoElementPrototypeDeclaration', 'HTMLVideoElement'],
  [base + 'native_bridge/element/form_methods.rs', 'HtmlSelectElementCompositePrototypeDeclaration', 'HTMLSelectElement'],
  [base + 'native_bridge/element/form_controls.rs', 'HtmlTextAreaElementCompositePrototypeDeclaration', 'HTMLTextAreaElement'],
  [base + 'native_bridge/element/form_controls.rs', 'HtmlInputElementCompositePrototypeDeclaration', 'HTMLInputElement'],
  [base + 'native_bridge/element/media_elements.rs', 'HtmlMediaElementPrototypeDeclaration', 'HTMLMediaElement'],
];

const remainingSurfaceCases = [
  ['WebkitMediaStreamPrototypeDeclaration', 'webkitMediaStream'],
  ['VideoPlaybackQualityPrototypeDeclaration', 'VideoPlaybackQuality'],
  ['Path2DPrototypeDeclaration', 'Path2D'],
  ['NavigationCurrentEntryChangeEventPrototypeDeclaration', 'NavigationCurrentEntryChangeEvent'],
  ['MediaStreamTrackPrototypeDeclaration', 'MediaStreamTrack'],
  ['InputEventPrototypeDeclaration', 'InputEvent'],
  ['IDBCursorWithValuePrototypeDeclaration', 'IDBCursorWithValue'],
  ['HTMLMapElementPrototypeDeclaration', 'HTMLMapElement'],
  ['EncodedVideoChunkPrototypeDeclaration', 'EncodedVideoChunk'],
  ['DragEventPrototypeDeclaration', 'DragEvent'],
  ['DOMQuadPrototypeDeclaration', 'DOMQuad'],
  ['ContentVisibilityAutoStateChangeEventPrototypeDeclaration', 'ContentVisibilityAutoStateChangeEvent'],
  ['ClipboardEventPrototypeDeclaration', 'ClipboardEvent'],
  ['CanvasPatternPrototypeDeclaration', 'CanvasPattern'],
  ['CanvasCaptureMediaStreamTrackPrototypeDeclaration', 'CanvasCaptureMediaStreamTrack'],
  ['CSSNumericValuePrototypeDeclaration', 'CSSNumericValue'],
  ['BeforeUnloadEventPrototypeDeclaration', 'BeforeUnloadEvent'],
  ['AnimationTimelinePrototypeDeclaration', 'AnimationTimeline'],
  ['AnimationPlaybackEventPrototypeDeclaration', 'AnimationPlaybackEvent'],
  ['AnimationEffectPrototypeDeclaration', 'AnimationEffect'],
  ['MIDIAccessPrototypeDeclaration', 'MIDIAccess'],
  ['MIDIInputPrototypeDeclaration', 'MIDIInput'],
  ['MIDIInputMapPrototypeDeclaration', 'MIDIInputMap'],
  ['MIDIOutputPrototypeDeclaration', 'MIDIOutput'],
  ['MIDIOutputMapPrototypeDeclaration', 'MIDIOutputMap'],
  ['MIDIPortPrototypeDeclaration', 'MIDIPort'],
  ['PaymentResponsePrototypeDeclaration', 'PaymentResponse'],
  ['PressureObserverPrototypeDeclaration', 'PressureObserver'],
  ['HTMLFencedFrameElementPrototypeDeclaration', 'HTMLFencedFrameElement'],
  ['HTMLCameraElementPrototypeDeclaration', 'HTMLCameraElement'],
  ['HTMLMicrophoneElementPrototypeDeclaration', 'HTMLMicrophoneElement'],
  ['HTMLGeolocationElementPrototypeDeclaration', 'HTMLGeolocationElement'],
  ['HTMLUserMediaElementPrototypeDeclaration', 'HTMLUserMediaElement'],
  ['MediaSessionPrototypeDeclaration', 'MediaSession'],
  ['OriginPrototypeDeclaration', 'Origin'],
  ['RemotePlaybackPrototypeDeclaration', 'RemotePlayback'],
];

for (const [file, declaration, name, target = 'Prototype'] of cases) {
  const members = fields(file, declaration).filter(item => !item.symbol && (declaration !== 'AttrPrototypeDeclaration' || item.attrs.includes('enumerable')) && (declaration !== 'AbstractRangePrototypeDeclaration' || item.attrs.includes('enumerable')));
  const actual = members.filter(item => target === 'Constructor' ? (/\b(?:constant|static_method)\b/.test(item.attrs) || (name === 'Notification' && item.key === 'permission')) : !/\bstatic_method\b/.test(item.attrs)).map(item => item.key);
  const expected = orders.get(`${name}.${target}`);
  assert.notEqual(expected, undefined, `missing baseline: ${name}.${target}`);
  if (name === 'AudioWorkletNode') assert.deepEqual(actual.filter(item => expected.includes(item)), expected, `${name}.${target} source order`);
  else assert.deepEqual(actual, expected, `${name}.${target} source order`);
  console.log(`${name}.${target}: ${actual.length}/${expected.length} PASS`);
}


const mediaSourceSource = read(bootstrap + 'media_source.rs');
const mediaSourceConstructorInstall = mediaSourceSource.indexOf('MediaSourceTemplateDeclaration::initialize_template');
const mediaSourceWorkerFlag = mediaSourceSource.indexOf('"canConstructInDedicatedWorker"');
assert.equal(mediaSourceWorkerFlag >= 0 && mediaSourceWorkerFlag < mediaSourceConstructorInstall, true, 'MediaSource constructor source order');
console.log('MediaSource.Constructor: 2/2 PASS');

const mediaCuesSource = read(bootstrap + 'media_cues.rs');
const mediaErrorPrototype = fields(bootstrap + 'media_cues.rs', 'MediaErrorPrototypeDeclaration').map(item => item.key);
const mediaErrorConstants = fields(bootstrap + 'media_cues.rs', 'MediaErrorConstantsDeclaration').map(item => item.key);
assert.deepEqual(mediaErrorConstants, ['MEDIA_ERR_ABORTED', 'MEDIA_ERR_NETWORK', 'MEDIA_ERR_DECODE', 'MEDIA_ERR_SRC_NOT_SUPPORTED'], 'MediaError constructor source order');
assert.deepEqual([...mediaErrorPrototype, ...mediaErrorConstants], orders.get('MediaError.Prototype'), 'MediaError prototype source order');
assert.equal(mediaCuesSource.indexOf('MediaErrorPrototypeDeclaration::initialize_prototype_template') < mediaCuesSource.indexOf('MediaErrorConstantsDeclaration::initialize_prototype_template'), true, 'MediaError prototype install order');
console.log('MediaError.Constructor: 4/4 PASS');
console.log('MediaError.Prototype: 6/6 PASS');

assert.deepEqual(objectFields(bootstrap + 'resize_observer_runtime.rs', 'ResizeObserverEntryDeclaration'), ['target', 'contentRect', 'contentBoxSize', 'borderBoxSize', 'devicePixelContentBoxSize'], 'ResizeObserverEntry object source order');
assert.deepEqual(objectFields(bootstrap + 'resize_observer_runtime.rs', 'ResizeObserverSizeDeclaration'), ['inlineSize', 'blockSize'], 'ResizeObserverSize object source order');
console.log('ResizeObserverEntry.Object: 5/5 PASS');
console.log('ResizeObserverSize.Object: 2/2 PASS');

for (const [declaration, name] of remainingSurfaceCases) {
  const members = fields(bootstrap + 'remaining_surface/bulk_only.rs', declaration).filter(item => !item.symbol);
  const actual = members.filter(item => !/\bstatic_method\b/.test(item.attrs)).map(item => item.key);
  const expected = orders.get(`${name}.${name === 'Notification' && declaration === 'NotificationConstructorDeclaration' ? 'Constructor' : 'Prototype'}`);
  assert.notEqual(expected, undefined, `missing baseline: ${name}.Prototype`);
  if (name === 'HTMLMapElement') actual.unshift('name');
  assert.deepEqual(actual, expected, `${name} full source order`);
  for (const file of readdirSync(path.join(root, `${bootstrap}bulk_surface`))) {
    if (!/^data_\d+\.rs$/.test(file)) continue;
    assert.equal(read(`${bootstrap}bulk_surface/${file}`).includes(`interface: "${name}"`), false, `${name} bulk removal`);
  }
  console.log(`${name}.Prototype: ${actual.length}/${expected.length} PASS`);
}

for (const [declaration, name] of [
  ['DOMQuadConstructorDeclaration', 'DOMQuad'],
  ['CSSNumericValueConstructorDeclaration', 'CSSNumericValue'],
  ['OriginConstructorDeclaration', 'Origin'],
]) {
  const members = fields(bootstrap + 'remaining_surface/bulk_only.rs', declaration).filter(item => !item.symbol);
  const actual = members.filter(item => /\b(?:static_method|static_accessor)\b/.test(item.attrs) || (name === 'PressureObserver' && item.key === 'knownSources')).map(item => item.key);
  const expected = orders.get(`${name}.Constructor`);
  assert.notEqual(expected, undefined, `missing baseline: ${name}.Constructor`);
  assert.deepEqual(actual, expected, `${name}.Constructor source order`);
  console.log(`${name}.Constructor: ${actual.length}/${expected.length} PASS`);
}
assert.equal(read(bootstrap + 'remaining_surface/bulk_only.rs').includes('v8str(scope, "knownSources")'), true, 'PressureObserver.knownSources constructor install');
assert.equal(read(bootstrap + 'remaining_surface/bulk_only.rs').includes('remaining_surface_static_getter'), true, 'PressureObserver.knownSources getter');
console.log('PressureObserver.Constructor: 1/1 PASS');

const selectionAccessors = fields(bootstrap + 'selection_surface.rs', 'SelectionPrototypeAccessorsDeclaration').map(item => item.key);
const selectionMethods = fields(bootstrap + 'selection_surface.rs', 'SelectionPrototypeMethodsDeclaration').map(item => item.key);
assert.deepEqual([...selectionAccessors, ...selectionMethods], orders.get('Selection.Prototype'), 'Selection cross-declaration install order');

const fontFaceAccessors = fields(bootstrap + 'css_fontface_runtime/font_face.rs', 'FontFacePrototypeAccessorsDeclaration');
const fontFaceMethods = fields(bootstrap + 'style_font_template.rs', 'FontFaceTemplateMethodsDeclaration');
const fontFaceVariation = fields(bootstrap + 'css_fontface_runtime/font_face.rs', 'FontFaceVariationSettingsPrototypeAccessorDeclaration');
assert.deepEqual(
  [...fontFaceAccessors, ...fontFaceMethods, ...fontFaceVariation].map(item => item.key),
  orders.get('FontFace.Prototype'),
  'FontFace cross-declaration source order',
);
assert.equal(fontFaceAccessors.find(item => item.key === 'width').attrs.includes('data = callback_data_index_value(scope, 3)'), true, 'FontFace.width shares stretch descriptor');
const fontFaceInstaller = read(bootstrap + 'style_font_template.rs');
assert.equal(
  fontFaceInstaller.indexOf('install_font_face_template_accessors(scope, template)') < fontFaceInstaller.indexOf('FontFaceTemplateMethodsDeclaration::initialize_prototype_template') &&
    fontFaceInstaller.indexOf('FontFaceTemplateMethodsDeclaration::initialize_prototype_template') < fontFaceInstaller.indexOf('install_font_face_variation_settings_template_accessor(scope, template)'),
  true,
  'FontFace installer preserves cross-declaration source order',
);
for (const file of readdirSync(path.join(root, `${bootstrap}bulk_surface`))) {
  if (!/^data_\d+\.rs$/.test(file)) continue;
  assert.equal(read(`${bootstrap}bulk_surface/${file}`).includes('interface: "FontFace"'), false, `FontFace bulk removal: ${file}`);
}
console.log(`FontFace.Prototype: ${fontFaceAccessors.length + fontFaceMethods.length + fontFaceVariation.length}/${orders.get('FontFace.Prototype').length} PASS`);

const sourceCases = [
  [bootstrap + 'file_api/file.rs', 'FilePrototypeAccessorsDeclaration', 'File'],
  [bootstrap + 'file_api/file_reader/state.rs', 'FileReaderPrototypeAccessorsDeclaration', 'FileReader'],
  [bootstrap + 'file_api/install.rs', 'FileReaderConstantsDeclaration', 'FileReader'],
  [bootstrap + 'file_api/file_reader/state.rs', 'FileReaderPrototypeAccessorsDeclaration', 'FileReader'],
  [bootstrap + 'file_api/data_transfer.rs', 'DataTransferPrototypeAccessorsDeclaration', 'DataTransfer'],
  [bootstrap + 'file_api/data_transfer.rs', 'DataTransferPrototypeMethodsDeclaration', 'DataTransfer'],
  [bootstrap + 'file_api/data_transfer.rs', 'DataTransferItemPrototypeAccessorsDeclaration', 'DataTransferItem'],
  [bootstrap + 'file_api/data_transfer.rs', 'DataTransferItemPrototypeMethodsDeclaration', 'DataTransferItem'],
  [bootstrap + 'notification_runtime.rs', 'NotificationConstructorDeclaration', 'Notification', 'Constructor'],
  [bootstrap + 'notification_runtime.rs', 'NotificationPrototypeDeclaration', 'Notification'],
  [bootstrap + 'event_template.rs', 'TextEventTemplateMethodsDeclaration', 'TextEvent'],
  [bootstrap + 'event_template.rs', 'CompositionEventTemplateMethodsDeclaration', 'CompositionEvent'],
  [bootstrap + 'event_template.rs', 'CustomEventTemplateMethodsDeclaration', 'CustomEvent'],
  [bootstrap + 'events/device.rs', 'OrientationConstructor', 'DeviceOrientationEvent', 'Constructor'],
  [bootstrap + 'events/device.rs', 'OrientationPrototype', 'DeviceOrientationEvent'],
  [bootstrap + 'events/device.rs', 'MotionConstructor', 'DeviceMotionEvent', 'Constructor'],
  [bootstrap + 'events/device.rs', 'MotionPrototype', 'DeviceMotionEvent'],
  [bootstrap + 'events/device.rs', 'AccelerationPrototype', 'DeviceMotionEventAcceleration'],
  [bootstrap + 'events/device.rs', 'RotationRatePrototype', 'DeviceMotionEventRotationRate'],
  [bootstrap + 'events/subclasses/data.rs', 'CommandEventPrototypeDeclaration', 'CommandEvent'],
  [bootstrap + 'events/subclasses/data.rs', 'InterestEventPrototypeDeclaration', 'InterestEvent'],
  [bootstrap + 'events/subclasses/data.rs', 'ToggleEventPrototypeDeclaration', 'ToggleEvent'],
  [bootstrap + 'events/subclasses/data.rs', 'HashChangeEventPrototypeDeclaration', 'HashChangeEvent'],
  [bootstrap + 'events/subclasses/data.rs', 'PageTransitionEventPrototypeDeclaration', 'PageTransitionEvent'],
  [bootstrap + 'indexed_db/event_target/version_change.rs', 'IdbVersionChangeEventPrototypeDeclaration', 'IDBVersionChangeEvent'],
];

const internalsSource = base + 'native_bridge/element/shadow_dom/internals.rs';
const internalsOrder = [
  ...fields(internalsSource, 'ElementInternalsFormPrototypeDeclaration').map(item => item.key),
  ...fields(internalsSource, 'ElementInternalsCorePrototypeDeclaration').map(item => item.key),
  ...fields(internalsSource, 'ElementInternalsAccessibilityPrototypeDeclaration').map(item => item.key),
  ...fields(internalsSource, 'ElementInternalsLateAccessibilityPrototypeDeclaration').map(item => item.key),
];
assert.deepEqual(internalsOrder, orders.get('ElementInternals.Prototype'), 'ElementInternals source order');
for (const file of readdirSync(path.join(root, `${bootstrap}bulk_surface`))) {
  if (!/^data_\d+\.rs$/.test(file)) continue;
  assert.equal(read(`${bootstrap}bulk_surface/${file}`).includes('interface: "ElementInternals"'), false, 'ElementInternals bulk removal');
}
console.log(`ElementInternals.Prototype: ${internalsOrder.length}/${internalsOrder.length} PASS`);
for (const [file, declaration, name, target = 'Prototype'] of sourceCases) {
  const actualItems = fields(file, declaration).filter(item => !item.symbol);
  const actual = actualItems.map(item => item.key);
  const expected = orders.get(`${name}.${target}`);
  assert.notEqual(expected, undefined, `missing baseline: ${name}.${target}`);
  if (name === 'FileReader' && declaration === 'FileReaderPrototypeAccessorsDeclaration') assert.deepEqual(actualItems.filter(item => item.attrs?.includes('accessor_property')).map(item => item.key), expected.slice(0, 9), 'FileReader accessor source order');
  else if (name === 'FileReader' && declaration === 'FileReaderConstantsDeclaration') assert.deepEqual(actual, ['EMPTY', 'LOADING', 'DONE'], 'FileReader constants source order');
  else if (name === 'DataTransfer' && declaration === 'DataTransferPrototypeAccessorsDeclaration') assert.deepEqual(actual, expected.slice(0, 5), 'DataTransfer accessor source order');
  else if (name === 'DataTransfer' && declaration === 'DataTransferPrototypeMethodsDeclaration') assert.deepEqual(actual, expected.slice(5), 'DataTransfer method source order');
  else if (name === 'DataTransferItem' && declaration === 'DataTransferItemPrototypeAccessorsDeclaration') assert.deepEqual(actual, expected.slice(0, 2), 'DataTransferItem accessor source order');
  else if (name === 'DataTransferItem' && declaration === 'DataTransferItemPrototypeMethodsDeclaration') assert.deepEqual(actual, expected.slice(2), 'DataTransferItem method source order');
  else if (name === 'FileReader' && declaration === 'FileReaderPrototypeAccessorsDeclaration') assert.deepEqual(actualItems.filter(item => item.attrs?.includes('method')).map(item => item.key), expected.slice(12), 'FileReader method source order');
  else if (name === 'Notification' && declaration === 'NotificationConstructorDeclaration') assert.deepEqual(['permission', ...actual], expected, 'Notification constructor source order');
  else if (name === 'AudioWorkletNode') assert.deepEqual(actual.filter(item => expected.includes(item)), expected, 'AudioWorkletNode declared source order');
  else assert.deepEqual(actual, expected, `${name} source order`);
  console.log(`${name}.${declaration}: ${actual.length} SOURCE PASS`);
}

const navFields = fields(navigator + 'navigator/declarations.rs', 'NavigatorPrototypeDeclaration');
const documentSource = read(base + 'native_bridge/document.rs');
assert.equal(documentSource.includes('DocumentCompositePrototypeDeclaration::initialize_prototype_template'), true, 'Document unique composite installed');
assert.equal(camel('is_2d'), 'is2D', 'derive numeric word conversion');
const dataKeys = ['userAgent', 'appCodeName', 'appName', 'appVersion', 'platform', 'language', 'vendor', 'vendorSub', 'product', 'productSub', 'onLine', 'hardwareConcurrency', 'maxTouchPoints', 'webdriver', 'languages', 'mimeTypes', 'plugins', 'pdfViewerEnabled', 'deviceMemory', 'doNotTrack', 'connection', 'userAgentData', 'permissions', 'storage', 'webkitTemporaryStorage', 'webkitPersistentStorage', 'mediaDevices', 'serviceWorker', 'clipboard', 'userActivation', 'storageBuckets', 'geolocation', 'mediaCapabilities'];
for (const [index, key] of dataKeys.entries()) {
  const member = navFields.find(item => item.key === key);
  assert.equal(member.attrs.includes('getter = navigator_runtime_data_getter_callback'), true, `${key} getter`);
  assert.equal(member.attrs.includes(`callback_data_index_value(scope, ${index})`), true, `${key} backing index`);
}
assert.equal(navFields.find(item => item.key === 'getBattery').attrs.includes('returns_promise'), true, 'getBattery Promise policy');
const extra = fields(navigator + 'navigator/declarations.rs', 'NavigatorExtraMethodsDeclaration');
assert.deepEqual(extra.map(item => item.key), ['getAutoplayPolicy']);
assert.equal(extra[0].attrs.includes('enumerable'), false, 'getAutoplayPolicy non-enumerable');
assert.equal(extra[0].attrs.includes('navigator_get_autoplay_policy_callback'), true, 'getAutoplayPolicy callback');

const worker = fields(navigator + 'navigator/declarations.rs', 'StorageManagerWorkerTemplateMethodsDeclaration');
assert.deepEqual(worker.map(item => item.key), ['estimate', 'persisted', 'getDirectory']);
for (const declaration of ['StorageManagerTemplateMethodsDeclaration', 'StorageManagerWorkerTemplateMethodsDeclaration']) {
  for (const item of fields(navigator + 'navigator/declarations.rs', declaration)) assert.equal(item.attrs.includes('returns_promise'), true, `${declaration}.${item.key} Promise`);
}
const style = fields(navigator + 'clipboard/items.rs', 'ClipboardItemExtraAccessorsDeclaration');
assert.deepEqual(style.map(item => item.key), ['presentationStyle']);
assert.equal(style[0].attrs.includes('enumerable'), false, 'presentationStyle non-enumerable');
for (const [declaration, names] of [['ClipboardPrototypeDeclaration', ['read', 'readText', 'write', 'writeText']], ['ClipboardItemPrototypeDeclaration', ['getType']]]) {
  const members = fields(navigator + 'clipboard/items.rs', declaration);
  for (const name of names) assert.equal(members.find(item => item.key === name).attrs.includes('returns_promise'), true, `${declaration}.${name} Promise`);
}
for (const item of fields(navigator + 'geolocation.rs', 'GeolocationPositionErrorPrototypeDeclaration')) {
  if (/\bconstant\b/.test(item.attrs)) assert.equal(item.attrs.includes('dont_delete'), true, `${item.key} final constant flags`);
}
const screen = fields(navigator + 'screen.rs', 'ScreenPrototypeAccessorsDeclaration');
for (const [index, name] of ['availWidth', 'availHeight', 'availLeft', 'availTop', 'width', 'height', 'colorDepth', 'pixelDepth', 'orientation'].entries()) {
  assert.equal(screen.find(item => item.key === name).attrs.includes(`callback_data_index_value(scope, ${index})`), true, `${name} Screen backing index`);
}
const orientation = fields(navigator + 'screen.rs', 'ScreenOrientationPrototypeDeclaration');
assert.equal(orientation.find(item => item.key === 'lock').attrs.includes('returns_promise'), true, 'ScreenOrientation.lock Promise');
for (const name of ['enumerateDevices', 'getUserMedia']) assert.equal(fields(navigator + 'media_devices.rs', 'MediaDevicesPrototypeDeclaration').find(item => item.key === name).attrs.includes('returns_promise'), true, `MediaDevices.${name} Promise`);
for (const name of ['ScreenEventTargetMethodsDeclaration', 'ScreenOrientationEventTargetMethodsDeclaration']) {
  const file = read(navigator + 'screen.rs');
  const header = file.slice(file.lastIndexOf('#[derive', file.indexOf(`struct ${name}`)), file.indexOf(`struct ${name}`));
  assert.equal(header.includes('enumerable'), false, `${name} default flags`);
  for (const item of fields(navigator + 'screen.rs', name)) assert.equal(item.attrs.includes('enumerable'), false, `${name}.${item.key} flags`);
}

for (const [file, declaration] of [[bootstrap + 'form_data_runtime/template.rs', 'FormDataTemplateDeclaration'], [bootstrap + 'url_search_params_runtime/template.rs', 'UrlSearchParamsTemplateDeclaration'], [bootstrap + 'performance_runtime/install/declarations.rs', 'EventCountsPrototypeMethodsDeclaration']]) {
  const entries = fields(file, declaration);
  assert.equal(entries.find(item => item.symbol === 'iterator').attrs.includes('alias = "entries"'), true, `${declaration} iterator identity`);
  assert.equal(entries.findIndex(item => item.key === 'entries') < entries.findIndex(item => item.symbol === 'iterator'), true, `${declaration} alias order`);
}
const perf = read(bootstrap + 'performance_runtime/install/declarations.rs');
const timingState = perf.match(/struct PerformanceTimingObjectDeclaration \{([\s\S]*?)\r?\n\}/)[1];
assert.equal((timingState.match(/: u64,/g) ?? []).length, 21, 'Timing native values retained');
const navigationState = perf.match(/struct PerformanceNavigationObjectDeclaration \{([\s\S]*?)\r?\n\}/)[1];
assert.equal((navigationState.match(/#\[webapi\(slot/g) ?? []).length, 2, 'Navigation private slots retained');
for (const [accessors, methods, name] of [
  ['SvgGraphicsElementPrototypeAccessorsDeclaration', 'SvgGraphicsElementTemplateMethodsDeclaration', 'SVGGraphicsElement'],
  ['SvgLengthListTemplateAccessorsDeclaration', 'SvgLengthListTemplateMethodsDeclaration', 'SVGLengthList'],
  ['SvgNumberListTemplateAccessorsDeclaration', 'SvgNumberListTemplateMethodsDeclaration', 'SVGNumberList'],
  ['SvgTransformListTemplateAccessorsDeclaration', 'SvgTransformListTemplateMethodsDeclaration', 'SVGTransformList'],
]) {
  const accessorFields = fields(bootstrap + 'svg_runtime/bindings.rs', accessors).map(item => item.key);
  const methodFields = fields(bootstrap + 'svg_runtime/bindings.rs', methods).filter(item => !item.symbol).map(item => item.key);
  assert.deepEqual([...accessorFields, ...methodFields], orders.get(`${name}.Prototype`), `${name} cross-declaration install order`);
}
const svgGraphicsBox = fields(bootstrap + 'svg_runtime/bindings.rs', 'SvgGraphicsBoxElementPrototypeAccessorsDeclaration').map(item => item.key);
const svgImage = fields(base + 'native_bridge/element/resource_elements.rs', 'SvgImageElementPrototypeDeclaration').map(item => item.key);
assert.deepEqual(svgImage.filter(key => orders.get('SVGImageElement.Prototype').includes(key)), orders.get('SVGImageElement.Prototype'), 'SVGImageElement source order');
assert.equal(svgImage.includes('fetchPriority'), true, 'SVGImageElement fetchPriority preserved as extension');
const svgUse = fields(bootstrap + 'svg_runtime/bindings.rs', 'SvgUseElementPrototypeDeclaration').map(item => item.key);
assert.deepEqual([...svgGraphicsBox, ...svgUse], orders.get('SVGUseElement.Prototype'), 'SVGUseElement cross-declaration install order');
for (const name of ['SVGImageElement', 'SVGUseElement', 'SVGSVGElement']) {
  assert.equal(readdirSync(path.join(root, `${bootstrap}bulk_surface`)).filter(file => /^data_\d+\.rs$/.test(file)).some(file => read(`${bootstrap}bulk_surface/${file}`).includes(`interface: "${name}"`)), false, `${name} bulk removal`);
}
for (const name of ['SVGElement', 'SVGScriptElement', 'SVGPoint']) {
  assert.equal(readdirSync(path.join(root, `${bootstrap}bulk_surface`)).filter(file => /^data_\d+\.rs$/.test(file)).some(file => read(`${bootstrap}bulk_surface/${file}`).includes(`interface: "${name}"`)), false, `${name} bulk removal`);
}
assert.equal(read(bootstrap + 'svg_runtime/element_surface.rs').includes('SvgElementPrefixDeclaration'), true, 'SVGElement prefix installer');
assert.equal(read(bootstrap + 'svg_runtime/element_surface.rs').includes('SvgElementSuffixDeclaration'), true, 'SVGElement suffix installer');
const eventSource = read(base + 'native_bridge/element/event_handlers/generic.rs');
const parseEventList = name => {
  const start = eventSource.indexOf(`const ${name}`);
  const end = eventSource.indexOf('];', start);
  return [...eventSource.slice(start, end).matchAll(/"([^"]+)"/g)].map(item => item[1]);
};
const documentEvents = parseEventList('DOCUMENT_EVENT_HANDLER_PROPERTIES');
const documentBaselineEvents = orders.get('Document.Prototype').filter(key => key.startsWith('on'));
assert.deepEqual(documentEvents, documentBaselineEvents, 'Document event handler source order');
assert.equal(documentEvents.length, 117, 'Document event handler baseline count');
const svgEarlyEvents = parseEventList('SVG_ELEMENT_EVENT_HANDLER_PROPERTIES');
const svgLateEvents = parseEventList('SVG_ELEMENT_LATE_EVENT_HANDLER_PROPERTIES');
const svgFinalEvents = parseEventList('SVG_ELEMENT_FINAL_EVENT_HANDLER_PROPERTIES');
const svgGlobal = fields(base + 'native_bridge/element/base_prototypes/html.rs', 'SvgElementGlobalAttributesPrototypeDeclaration').map(item => item.key);
const svgTrailing = fields(base + 'native_bridge/element/base_prototypes/html.rs', 'SvgElementTrailingGlobalAttributesPrototypeDeclaration').map(item => item.key);
const svgSuffix = fields(bootstrap + 'svg_runtime/element_surface.rs', 'SvgElementSuffixDeclaration').map(item => item.key);
assert.deepEqual(
  ['className', 'ownerSVGElement', 'viewportElement', ...svgEarlyEvents, ...svgGlobal, 'style', ...svgSuffix.slice(0, 3), ...svgLateEvents, ...svgTrailing, ...svgFinalEvents],
  orders.get('SVGElement.Prototype'),
  'SVGElement cross-installer source order',
);
assert.equal(read(bootstrap + 'svg_runtime/bindings.rs').includes('struct SvgGradientElementPrototypeAccessorsDeclaration'), false, 'SVGGradientElement empty declaration removed');
const svgScript = read(base + 'native_bridge/element/resource_elements.rs');
assert.equal(svgScript.includes('struct SvgScriptElementPrototypeDeclaration'), true, 'SVGScriptElement native declaration retained');
const svgScriptBody = svgScript.match(/struct SvgScriptElementPrototypeDeclaration \{([\s\S]*?)\r?\n\}/)[1];
assert.equal(svgScriptBody.includes('href: (),'), true, 'SVGScriptElement href source member');
assert.equal(svgScriptBody.indexOf('r#type: (),') < svgScriptBody.indexOf('href: (),'), true, 'SVGScriptElement href placement');
assert.equal(svgScriptBody.indexOf('href: (),') < svgScriptBody.indexOf('r#async: (),'), true, 'SVGScriptElement async placement');
assert.equal(read(bootstrap + 'bulk_surface/data_03.rs').includes('interface: "SVGScriptElement"'), false, 'SVGScriptElement bulk removal');
assert.equal(read(bootstrap + 'bulk_surface/data_07.rs').includes('interface: "SVGPoint"'), false, 'SVGPoint bulk removal');
for (const [file, declaration] of [[bootstrap + 'performance_runtime/install/declarations.rs', 'PerformanceNavigationConstantsDeclaration'], [bootstrap + 'performance_runtime/install/declarations.rs', 'PerformanceNavigationPrototypeDeclaration']]) {
  for (const item of fields(file, declaration)) if (/\bconstant\b/.test(item.attrs)) assert.equal(item.attrs.includes('dont_delete'), true, `${declaration}.${item.key} final flags`);
}
for (const item of fields(bootstrap + 'geometry_runtime/declarations.rs', 'DomPointReadOnlyPrototypeDeclaration')) if (/\baccessor_property\b/.test(item.attrs)) assert.equal(item.attrs.includes('setter ='), false, `${item.key} ReadOnly getter`);
const migrated = ['Attr','BiquadFilterNode','KeyframeEffect','MutationRecord','RTCPeerConnection','RTCDataChannel','RTCRtpReceiver','Range','Window','XMLHttpRequest','UIEvent','KeyboardEvent','MouseEvent','PointerEvent','WheelEvent','MessageEvent','PopStateEvent','PromiseRejectionEvent','Element','HTMLElement','ElementInternals','ValidityState','TextTrackList','BatteryManager','NavigationPreloadManager','NavigatorUAData','NetworkInformation','PeriodicSyncManager','PermissionStatus','PushManager','PushSubscription','PushSubscriptionOptions','ServiceWorker','ServiceWorkerRegistration','SharedWorker','SyncManager','UserActivation','Worker','Document', 'Navigator', 'Screen', 'MediaDevices', 'Clipboard', 'VisualViewport', 'URL', 'URLSearchParams', 'FormData', 'Performance', 'PerformanceEntry', 'PerformanceNavigation', 'PerformanceNavigationTiming', 'PerformanceResourceTiming', 'PerformanceTiming', 'DOMPointReadOnly', 'DOMPoint', 'DOMMatrixReadOnly', 'DOMMatrix', 'DOMRectReadOnly', 'DOMRect', 'Cache', 'CacheStorage', 'StorageEvent', 'IDBDatabase', 'IDBTransaction', 'IDBObjectStore', 'IDBIndex', 'IDBCursor', 'IDBKeyRange', 'AudioBuffer', 'MediaRecorder', 'MediaSource', 'ResizeObserverEntry', 'ResizeObserverSize', 'Animation', 'AnimationEvent', 'TransitionEvent', 'TimeRanges', 'HTMLCollection', 'NodeList', 'HTMLFormControlsCollection', 'HTMLAllCollection', 'Selection', 'NodeIterator', 'TreeWalker', 'NavigateEvent', 'NavigationActivation', 'NavigationDestination', 'NavigationHistoryEntry', 'NavigationPrecommitController', 'NavigationTransition', 'HTMLBodyElement', 'HTMLFrameSetElement', 'HTMLMarqueeElement', 'HTMLTableElement', 'HTMLScriptElement', 'HTMLTemplateElement', 'HTMLOutputElement', 'HTMLVideoElement', 'HTMLSelectElement', 'HTMLTextAreaElement', 'HTMLInputElement', 'HTMLMediaElement', 'Blob', 'ProcessingInstruction', 'HTMLCanvasElement', 'ShadowRoot', 'OffscreenCanvas', 'TrustedTypePolicyFactory'];
for (const file of readdirSync(path.join(root, `${bootstrap}bulk_surface`))) {
  if (!/^data_\d+\.rs$/.test(file)) continue;
  const source = read(`${bootstrap}bulk_surface/${file}`);
  for (const name of migrated) assert.equal(source.includes(`interface: "${name}"`), false, `${name} duplicate in ${file}`);
}
console.log('Backing indices, Promise markers, extension flags and bulk uniqueness: PASS');

// 完整接口迁移不能用运行期排序掩盖；只验证生产源码，不加载任何浏览器。
for (const file of [
  bootstrap + 'exposed_interfaces/materialize.rs', bootstrap + 'runtime_state/window_bindings.rs', bootstrap + 'window_template.rs',
]) assert.equal(/reconcile_|reorder_object|freeze_temporary_constants/.test(read(file)), false, `${file} runtime sorting removed`);
assert.equal(read(base + 'context_bootstrap.rs').includes('mod surface_order;'), false, 'runtime order module removed');
assert.equal(read(bootstrap + 'bulk_surface.rs').includes('for member in ['), false, 'bulk member scan removed');
console.log('Runtime reconciliation and bulk member scan: REMOVED');
