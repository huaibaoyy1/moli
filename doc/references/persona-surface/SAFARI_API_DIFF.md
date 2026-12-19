# Safari 27.3 与 Moli 的 API 表面差异（由 MDN 兼容数据推得，非真机）

> 由 `scripts/gc-bench/surface-diff.cjs` 生成，不要手改。Firefox：Mozilla Firefox 162.0.1（Linux arm64 无头，2026-12-19）；Moli：默认 Chrome 154 身份；BCD 8.1.14。

**可信度**：用同一方法预测 Firefox 162 并与实测比较，接口误差 46 个，成员检查 5448 项、误差 62 项（98.9% 一致）。Safari 的误差没有真机可验证。已知的一类误报：`Event.isTrusted`、`Error.cause` 这类实例自有属性不在原型上，会被列为“要补”，动手前先核对 Moli 的实例。

**查不到的内容**：成员顺序、描述符、`webkit*` 非标准成员、常量、Worker 表面、CSS 属性列表；这些必须用 `surface-probe.html` 在 Mac 上采集。

## 要新增的接口（28）

`AudioSession` `AudioTrack` `AudioTrackList` `BufferedChangeEvent` `CSSPrimitiveValue` `CSSStyleProperties` `CSSValue` `CSSValueList` `Counter` `DataCue` `GestureEvent` `HTMLModelElement` `ManagedMediaSource` `ManagedSourceBuffer` `MediaController` `MediaRecorderErrorEvent` `MerchantValidationEvent` `RGBColor` `Rect` `VTTRegion` `VideoTrack` `VideoTrackGenerator` `VideoTrackList` `WebKitPoint` `WebTransportDatagramsWritable` `WebTransportReceiveStream` `WebTransportSendGroup` `WebTransportSendStream`

## 不该出现的接口（228）

`AbsoluteOrientationSensor` `Accelerometer` `AnimationTrigger` `AudioPlaybackStats` `AudioSinkInfo` `BackgroundFetchManager` `BackgroundFetchRecord` `BackgroundFetchRegistration` `BatteryManager` `BeforeInstallPromptEvent` `Bluetooth` `BluetoothCharacteristicProperties` `BluetoothDevice` `BluetoothRemoteGATTCharacteristic` `BluetoothRemoteGATTDescriptor` `BluetoothRemoteGATTServer` `BluetoothRemoteGATTService` `BluetoothUUID` `BrowserCaptureMediaStreamTrack` `CSSFontFeatureValuesMap` `CSSMarginRule` `CSSPositionValue` `CSSPseudoElement` `CaptureController` `ChapterInformation` `CharacterBoundsUpdateEvent` `ClipboardChangeEvent` `CookieStoreManager` `CrashReportContext` `CreateMonitor` `CropTarget` `DOMError` `DelegatedInkTrailPresenter` `DeviceMotionEventAcceleration` `DeviceMotionEventRotationRate` `DevicePosture` `DocumentPictureInPicture` `DocumentPictureInPictureEvent` `EditContext` `External` `EyeDropper` `FeaturePolicy` `FederatedCredential` `Fence` `FencedFrameConfig` `FetchLaterResult` `FileSystemObserver` `FontData` `FontFaceSetLoadEvent` `GravitySensor` `Gyroscope` `HID` `HIDConnectionEvent` `HIDDevice` `HIDInputReportEvent` `HTMLCameraElement` `HTMLFencedFrameElement` `HTMLGeolocationElement` `HTMLMicrophoneElement` `HTMLUserMediaElement` `IdentityCredential` `IdentityCredentialError` `IdentityProvider` `IdleDeadline` `IdleDetector` `Ink` `InputDeviceCapabilities` `InteractionContentfulPaint` `InterestEvent` `Keyboard` `KeyboardLayoutMap` `LanguageDetector` `LanguageModel` `LaunchParams` `LaunchQueue` `LayoutShift` `LayoutShiftAttribution` `LinearAccelerationSensor` `MIDIAccess` `MIDIConnectionEvent` `MIDIInput` `MIDIInputMap` `MIDIMessageEvent` `MIDIOutput` `MIDIOutputMap` `MIDIPort` `MediaStreamEvent` `MediaStreamTrackAudioStats` `MediaStreamTrackGenerator` `MediaStreamTrackVideoStats` `NavigatorLogin` `NavigatorManagedData` `NavigatorUAData` `NetworkInformation` `NodeRange` `NotRestoredReasonDetails` `NotRestoredReasons` `OTPCredential` `Observable` `OrientationSensor` `PasswordCredential` `PaymentManager` `PerformanceElementTiming` `PerformanceLongAnimationFrameTiming` `PerformanceLongTaskTiming` `PerformanceScriptTiming` `PerformanceSoftNavigation` `PerformanceTimingConfidence` `PeriodicSyncManager` `PermissionsPolicy` `Presentation` `PresentationAvailability` `PresentationConnection` `PresentationConnectionAvailableEvent` `PresentationConnectionCloseEvent` `PresentationConnectionList` `PresentationReceiver` `PresentationRequest` `PressureObserver` `PressureRecord` `Profiler` `ProtectedAudience` `RelativeOrientationSensor` `RestrictionTarget` `Sanitizer` `Scheduler` `Scheduling` `ScreenDetailed` `ScreenDetails` `Sensor` `SensorErrorEvent` `Serial` `SerialPort` `SnapEvent` `SpeechGrammar` `SpeechGrammarList` `SpeechRecognition` `SpeechRecognitionPhrase` `StorageAccessHandle` `StorageBucket` `StorageBucketManager` `Subscriber` `Summarizer` `SyncManager` `TaskAttributionTiming` `TaskController` `TaskPriorityChangeEvent` `TaskSignal` `TextFormat` `TextFormatUpdateEvent` `TextUpdateEvent` `TimelineTrigger` `TimelineTriggerRange` `TimelineTriggerRangeList` `Touch` `TouchEvent` `TouchList` `Translator` `USB` `USBAlternateInterface` `USBConfiguration` `USBConnectionEvent` `USBDevice` `USBEndpoint` `USBInTransferResult` `USBInterface` `USBIsochronousInTransferPacket` `USBIsochronousInTransferResult` `USBIsochronousOutTransferPacket` `USBIsochronousOutTransferResult` `USBOutTransferResult` `Viewport` `VirtualKeyboard` `VisibilityStateEntry` `WebGLObject` `WebSocketError` `WebSocketStream` `WindowControlsOverlay` `WindowControlsOverlayGeometryChangeEvent` `XRAnchor` `XRAnchorSet` `XRBoundedReferenceSpace` `XRCPUDepthInformation` `XRCamera` `XRCompositionLayer` `XRCubeLayer` `XRCylinderLayer` `XRDepthInformation` `XREquirectLayer` `XRFrame` `XRHand` `XRHitTestResult` `XRHitTestSource` `XRInputSource` `XRInputSourceArray` `XRInputSourceEvent` `XRInputSourcesChangeEvent` `XRJointPose` `XRJointSpace` `XRLayer` `XRLayerEvent` `XRLightEstimate` `XRLightProbe` `XRPlane` `XRPlaneSet` `XRPose` `XRProjectionLayer` `XRQuadLayer` `XRRay` `XRReferenceSpace` `XRReferenceSpaceEvent` `XRRenderState` `XRRigidTransform` `XRSession` `XRSessionEvent` `XRSpace` `XRSubImage` `XRSystem` `XRTransientInputHitTestResult` `XRTransientInputHitTestSource` `XRView` `XRViewerPose` `XRViewport` `XRVisibilityMaskChangeEvent` `XRWebGLBinding` `XRWebGLDepthInformation` `XRWebGLLayer` `XRWebGLSubImage`

## 共有接口要补的成员（121）

- **AggregateError**：`errors`
- **AudioBuffer**：`copyFromChannel` `copyToChannel`
- **CSSFontFaceDescriptors**：`fontWidth`
- **CSSStyleDeclaration**：`getPropertyCSSValue`
- **Document**：`location`
- **Element**：`ariaOwnsElements`
- **ElementInternals**：`ariaOwnsElements`
- **Error**：`cause` `stack`
- **Event**：`isTrusted`
- **FileSystemDirectoryEntry**：`getDirectory` `getFile`
- **FileSystemEntry**：`getParent`
- **FileSystemFileHandle**：`createSyncAccessHandle`
- **FileSystemHandle**：`move`
- **GPUAdapter**：`isFallbackAdapter`
- **GamepadHapticActuator**：`canPlayEffectType`
- **HTMLAnchorElement**：`attributionSourceId`
- **HTMLAudioElement**：`Audio`
- **HTMLElement**：`accessKeyLabel` `headingOffset` `headingReset`
- **HTMLImageElement**：`Image`
- **HTMLInputElement**：`alpha` `colorSpace` `switch`
- **HTMLMediaElement**：`audioTracks` `controller` `fastSeek` `getStartDate` `mediaGroup` `videoTracks`
- **HTMLOptionElement**：`Option`
- **Iterator**：`chunks` `includes` `join` `windows` `zip` `zipKeyed`
- **KeyboardEvent**：`keyIdentifier`
- **KeyframeEffect**：`iterationComposite`
- **Location**：`ancestorOrigins` `assign` `hash` `host` `hostname` `href` `origin` `pathname` `port` `protocol` `reload` `replace` `search` `toString`
- **MediaSession**：`setScreenshareActive`
- **MediaSource**：`handle`
- **MouseEvent**：`webkitForce`
- **Navigator**：`audioSession` `globalPrivacyControl`
- **Notification**：`navigate`
- **Object**：`defineGetter` `defineSetter` `lookupGetter` `lookupSetter` `proto`
- **PerformanceResourceTiming**：`workerFinalRouterSource` `workerMatchedRouterSource`
- **RTCDataChannel**：`priority` `transferable`
- **RTCPeerConnectionIceEvent**：`url`
- **Range**：`collapsed` `compareNode` `endContainer` `endOffset` `startContainer` `startOffset`
- **ReadableStream**：`transferable`
- **RegExp**：`lastIndex` `n`
- **SVGFEGaussianBlurElement**：`edgeMode`
- **SVGMarkerElement**：`orient`
- **SVGPathElement**：`getPathSegAtLength` `getPointAtLength` `getTotalLength` `pathLength`
- **SVGSVGElement**：`currentView` `useCurrentView`
- **SourceBuffer**：`audioTracks` `textTracks` `videoTracks`
- **StaticRange**：`collapsed` `endContainer` `endOffset` `startContainer` `startOffset`
- **SuppressedError**：`error` `suppressed`
- **TextMetrics**：`emHeightAscent` `emHeightDescent`
- **TextTrack**：`inBandMetadataTrackDispatchType` `sourceBuffer`
- **VTTCue**：`lineAlign` `positionAlign` `region`
- **VideoPlaybackQuality**：`totalFrameDelay`
- **WebTransport**：`anticipatedConcurrentIncomingBidirectionalStreams` `anticipatedConcurrentIncomingUnidirectionalStreams` `congestionControl` `createSendGroup` `draining` `exportKeyingMaterial` `getStats` `reliability` `responseHeaders`
- **WebTransportDatagramDuplexStream**：`createWritable`
- **Window**：`browser` `pushManager` `webkitConvertPointFromNodeToPage` `webkitConvertPointFromPageToNode`

## 共有接口不该有的成员（264）

- **AudioContext**：`playbackStats` `setSinkId` `sinkId`
- **BaseAudioContext**：`renderQuantumSize`
- **Blob**：`textStream`
- **CSSFontFaceDescriptors**：`fontLanguageOverride` `fontVariationSettings`
- **CSSFontFeatureValuesRule**：`annotation` `characterVariant` `ornaments` `styleset` `stylistic` `swash`
- **CSSPageDescriptors**：`pageOrientation`
- **CSSStyleDeclaration**：`cssFloat`
- **CanvasRenderingContext2D**：`filter` `fontKerning` `fontStretch` `fontVariantCaps` `isContextLost` `lang` `textRendering`
- **DataTransferItem**：`getAsFileSystemHandle`
- **Document**：`browsingTopics` `featurePolicy` `hasPrivateToken` `hasRedemptionRecord` `hasUnpartitionedCookieAccess` `moveBefore` `prerendering` `wasDiscarded`
- **DocumentFragment**：`moveBefore`
- **Element**：`activeViewTransition` `ariaActionsElements` `elementTiming` `moveBefore` `pseudo` `setHTML` `startViewTransition`
- **ElementInternals**：`ariaColIndexText` `ariaDescription` `ariaRowIndexText`
- **EventTarget**：`when`
- **File**：`lastModifiedDate`
- **FileSystemHandle**：`queryPermission` `remove` `requestPermission`
- **FontFace**：`variant` `variationSettings`
- **GPUComputePassEncoder**：`setImmediates` `writeTimestamp`
- **GPURenderBundleEncoder**：`setImmediates`
- **GPURenderPassEncoder**：`setImmediates` `writeTimestamp`
- **GPUSupportedLimits**：`maxImmediateSize`
- **GamepadButton**：`touched`
- **GamepadHapticActuator**：`effects`
- **HTMLAnchorElement**：`attributionSrc` `hrefTranslate` `interestForElement`
- **HTMLAreaElement**：`attributionSrc` `interestForElement`
- **HTMLButtonElement**：`interestForElement`
- **HTMLElement**：`autocapitalize` `editContext` `focusGroup` `focusGroupStart` `virtualKeyboardPolicy`
- **HTMLIFrameElement**：`adAuctionHeaders` `allowPaymentRequest` `browsingTopics` `credentialless` `csp` `featurePolicy` `privateToken`
- **HTMLImageElement**：`attributionSrc`
- **HTMLInputElement**：`incremental`
- **HTMLMediaElement**：`captureStream` `controlsList` `loading`
- **HTMLScriptElement**：`attributionSrc`
- **HTMLSelectElement**：`showPicker`
- **HTMLTemplateElement**：`htmlFor` `shadowRootReferenceTarget`
- **ImageData**：`pixelFormat`
- **IntersectionObserver**：`delay` `trackVisibility`
- **IntersectionObserverEntry**：`isVisible`
- **MediaDevices**：`setCaptureHandleConfig`
- **MediaKeys**：`getStatusForPolicy`
- **MediaMetadata**：`chapterInfo`
- **MediaRecorder**：`audioBitrateMode`
- **MediaStreamTrack**：`getCaptureHandle` `stats`
- **MediaStreamTrackProcessor**：`discardedFrames` `totalFrames`
- **MessageEvent**：`userActivation`
- **Navigator**：`adAuctionComponents` `bluetooth` `canLoadAdAuctionFencedFrame` `clearOriginJoinedAdInterestGroups` `connection` `cpuPerformance` `createAuctionNonce` `deprecatedReplaceInURN` `deprecatedRunAdAuctionEnforcesKAnonymity` `deviceMemory` `devicePosture` `doNotTrack` `getAutoplayPolicy` `getBattery` `getInstalledRelatedApps` `getInterestGroupAdAuctionData` `getUserMedia` `hid` `ink` `joinAdInterestGroup` `keyboard` `leaveAdInterestGroup` `login` `managed` `presentation` `protectedAudience` `registerProtocolHandler` `requestMIDIAccess` `runAdAuction` `scheduling` `serial` `storageBuckets` `unregisterProtocolHandler` `updateAdInterestGroups` `usb` `userAgentData` `vibrate` `virtualKeyboard` `windowControlsOverlay` `xr`
- **Notification**：`actions` `badge` `icon` `image` `renotify` `requireInteraction` `tag` `timestamp` `vibrate`
- **OffscreenCanvasRenderingContext2D**：`filter` `fontKerning` `fontStretch` `fontVariantCaps` `getContextAttributes` `isContextLost` `lang` `textRendering`
- **Performance**：`memory`
- **PerformanceEntry**：`navigationId`
- **PerformanceNavigationTiming**：`activationStart` `confidence` `criticalCHRestart` `notRestoredReasons`
- **PerformancePaintTiming**：`paintTime` `presentationTime`
- **PerformanceResourceTiming**：`contentEncoding` `contentType` `renderBlockingStatus` `responseStatus` `workerFinalSourceType` `workerMatchedSourceType`
- **PointerEvent**：`persistentDeviceId`
- **ProcessingInstruction**：`getAttribute` `getAttributeNames` `hasAttribute` `hasAttributes` `removeAttribute` `setAttribute` `toggleAttribute`
- **RTCDataChannel**：`reliable`
- **RTCError**：`httpRequestStatusCode`
- **RTCIceCandidate**：`relayProtocol` `url`
- **RTCIceTransport**：`getLocalCandidates` `getLocalParameters` `getRemoteCandidates` `getRemoteParameters` `role`
- **RTCPeerConnection**：`addStream` `createDTMFSender` `getLocalStreams` `getRemoteStreams` `removeStream`
- **RTCPeerConnectionIceErrorEvent**：`hostCandidate`
- **RTCRtpReceiver**：`createEncodedStreams` `rtcpTransport`
- **RTCRtpSender**：`createEncodedStreams` `rtcpTransport`
- **RTCRtpTransceiver**：`getHeaderExtensionsToNegotiate` `getNegotiatedHeaderExtensions` `setHeaderExtensionsToNegotiate`
- **Request**：`isHistoryNavigation` `isReloadNavigation` `targetAddressSpace` `textStream`
- **ResizeObserverEntry**：`devicePixelContentBoxSize`
- **Response**：`textStream`
- **SVGAElement**：`download` `interestForElement` `ping` `referrerPolicy`
- **SVGElement**：`focusGroup` `focusGroupStart`
- **SVGImageElement**：`decoding`
- **Screen**：`isExtended`
- **ScreenOrientation**：`lock` `unlock`
- **ServiceWorkerRegistration**：`backgroundFetch` `cookies` `paymentManager` `periodicSync` `sync`
- **ShadowRoot**：`getSelection` `referenceTarget` `setHTML`
- **SubtleCrypto**：`decapsulateBits` `decapsulateKey` `encapsulateBits` `encapsulateKey` `getPublicKey`
- **UIEvent**：`sourceCapabilities`
- **VideoFrame**：`flip` `metadata` `rotation`
- **ViewTransition**：`transitionRoot` `waitUntil`
- **WebGL2RenderingContext**：`drawingBufferFormat` `drawingBufferStorage` `makeXRCompatible` `unpackColorSpace`
- **WebGLRenderingContext**：`drawingBufferFormat` `drawingBufferStorage` `makeXRCompatible` `unpackColorSpace`
- **WebTransportDatagramDuplexStream**：`incomingHighWaterMark` `outgoingHighWaterMark` `writable`
- **WheelEvent**：`momentum`
- **Window**：`cancelIdleCallback` `clearImmediate` `crashReport` `credentialless` `documentPictureInPicture` `external` `fence` `fetchLater` `getScreenDetails` `launchQueue` `queryLocalFonts` `requestIdleCallback` `requestResize` `showDirectoryPicker` `showOpenFilePicker` `showSaveFilePicker` `viewport`
- **XMLHttpRequest**：`setAttributionReporting` `setPrivateToken`

## 两边都不在 Window 上、已排除的名字（76）

多为 WebGL 扩展、Worker 或 Service Worker 专有接口：`ANGLE_instanced_arrays` `AudioWorkletGlobalScope` `AudioWorkletProcessor` `CSS` `Client` `Clients` `DedicatedWorkerGlobalScope` `EXT_blend_minmax` `EXT_clip_control` `EXT_color_buffer_float` `EXT_color_buffer_half_float` `EXT_conservative_depth` `EXT_depth_clamp` `EXT_float_blend` `EXT_frag_depth` `EXT_polygon_offset_clamp` `EXT_render_snorm` `EXT_sRGB` `EXT_shader_texture_lod` `EXT_texture_compression_bptc` `EXT_texture_compression_rgtc` `EXT_texture_filter_anisotropic` `EXT_texture_mirror_clamp_to_edge` `EXT_texture_norm16` `ExtendableEvent` `ExtendableMessageEvent` `FetchEvent` `FileReaderSync` `FileSystemSyncAccessHandle` `InstallEvent` `KHR_parallel_shader_compile` `NV_shader_noperspective_interpolation` `NotificationEvent` `OES_draw_buffers_indexed` `OES_element_index_uint` `OES_fbo_render_mipmap` `OES_sample_variables` `OES_shader_multisample_interpolation` `OES_standard_derivatives` `OES_texture_float` `OES_texture_float_linear` `OES_texture_half_float` `OES_texture_half_float_linear` `OES_vertex_array_object` `PushEvent` `PushMessageData` `PushSubscriptionChangeEvent` `RTCRtpScriptTransformer` `RTCTransformEvent` `Report` `ServiceWorkerGlobalScope` `SharedWorkerGlobalScope` `SpeechRecognitionAlternative` `SpeechRecognitionResult` `SpeechRecognitionResultList` `WEBGL_blend_func_extended` `WEBGL_color_buffer_float` `WEBGL_compressed_texture_astc` `WEBGL_compressed_texture_etc` `WEBGL_compressed_texture_etc1` `WEBGL_compressed_texture_pvrtc` `WEBGL_compressed_texture_s3tc` `WEBGL_compressed_texture_s3tc_srgb` `WEBGL_debug_shaders` `WEBGL_depth_texture` `WEBGL_draw_buffers` `WEBGL_multi_draw` `WEBGL_polygon_mode` `WEBGL_render_shared_exponent` `WEBGL_stencil_texturing` `WebGLVertexArrayObjectOES` `WindowClient` `WorkerGlobalScope` `WorkerLocation` `WorkerNavigator` `WorkletGlobalScope`

## 没有兼容数据、无法判断的接口（16）

`WebKitMutationObserver` `WebKitCSSMatrix` `XRDOMOverlayState` `WebMCPEvent` `VirtualKeyboardGeometryChangeEvent` `OpaqueRange` `IntegrityViolationReportBody` `Image` `Audio` `StorageEstimate` `CapturedMouseEvent` `SVGMatrix` `Option` `ToolCancelEvent` `ToolActivatedEvent` `ModelContext`
