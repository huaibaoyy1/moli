# Firefox 162 与 Moli 的 API 表面差异（实测）

> 由 `scripts/gc-bench/surface-diff.cjs` 生成，不要手改。Firefox：Mozilla Firefox 162.0.1（Linux arm64 无头，2026-12-19）；Moli：默认 Chrome 154 身份；BCD 8.1.14。

标记：`名称(旧→新)` 中 m=方法、g=只读访问器、a=可写访问器、v=数据；e=可枚举、w=可写、c=可配置；方法后的数字是 `length`，`=` 后是常量值。`@@x` 为 `Symbol.x`。

成员的准确顺序、新增接口的完整成员见同目录 `firefox-surface.json`。

**平台提醒**：以下 46 个接口在 BCD 中标为 Firefox 支持，但本次 Linux arm64 无头环境没有；Windows 版是否存在须真机确认：`DeviceMotionEventAcceleration` `DeviceMotionEventRotationRate` `External` `GPU` `GPUAdapter` `GPUAdapterInfo` `GPUBindGroup` `GPUBindGroupLayout` `GPUBuffer` `GPUCanvasContext` `GPUCommandBuffer` `GPUCommandEncoder` `GPUCompilationInfo` `GPUCompilationMessage` `GPUComputePassEncoder` `GPUComputePipeline` `GPUDevice` `GPUDeviceLostInfo` `GPUError` `GPUExternalTexture` `GPUInternalError` `GPUOutOfMemoryError` `GPUPipelineError` `GPUPipelineLayout` `GPUQuerySet` `GPUQueue` `GPURenderBundle` `GPURenderBundleEncoder` `GPURenderPassEncoder` `GPURenderPipeline` `GPUSampler` `GPUShaderModule` `GPUSupportedFeatures` `GPUSupportedLimits` `GPUTexture` `GPUTextureView` `GPUUncapturedErrorEvent` `GPUValidationError` `RTCIdentityAssertion` `SVGUnitTypes` `Touch` `TouchEvent` `TouchList` `WEBGL_debug_renderer_info` `WEBGL_lose_context` `WGSLLanguageFeatures`

## Window

统计：共有接口 704 个，其中 202 个成员不同；要补成员 614、要删 1520、类型或描述符不同 86（另有常量值不同 1404）；原型成员顺序不同的接口 368 个。

### 要新增的接口（24）

`InternalError` `GamepadPose` `WebTransportDatagramsWritable` `CSSStyleProperties` `MediaRecorderErrorEvent` `RTCIceCandidatePair` `PaintRequest` `TimeEvent` `MediaStreamTrackAudioSourceNode` `CanvasCaptureMediaStream` `SpeechRecognitionAlternative` `MouseScrollEvent` `CSSMozDocumentRule` `MediaKeyError` `ScrollAreaEvent` `WebTransportSendStream` `WebTransportReceiveStream` `SpeechRecognitionResult` `Directory` `VTTRegion` `SpeechRecognitionResultList` `PaintRequestList` `WebTransportSendGroup` `PopupBlockedEvent`

### 要新增的其他全局（21）

`KeyEvent` `getDefaultComputedStyle` `scrollByLines` `scrollByPages` `updateCommands` `dump` `setResizable` `mozInnerScreenX` `mozInnerScreenY` `scrollMaxX` `scrollMaxY` `fullScreen` `InstallTrigger` `oncopy` `oncut` `ondragexit` `onpaste` `onmozfullscreenchange` `onmozfullscreenerror` `pushManager` `netscape`

### 不该出现的接口（269）

`WebKitMutationObserver` `XRWebGLSubImage` `XRWebGLLayer` `XRWebGLDepthInformation` `XRWebGLBinding` `XRVisibilityMaskChangeEvent` `XRViewport` `XRViewerPose` `XRView` `XRTransientInputHitTestSource` `XRTransientInputHitTestResult` `XRSystem` `XRSubImage` `XRSpace` `XRSessionEvent` `XRSession` `XRRigidTransform` `XRRenderState` `XRReferenceSpaceEvent` `XRReferenceSpace` `XRRay` `XRQuadLayer` `XRProjectionLayer` `XRPose` `XRPlaneSet` `XRPlane` `XRLightProbe` `XRLightEstimate` `XRLayerEvent` `XRLayer` `XRJointSpace` `XRJointPose` `XRInputSourcesChangeEvent` `XRInputSourceEvent` `XRInputSourceArray` `XRInputSource` `XRHitTestSource` `XRHitTestResult` `XRHand` `XRFrame` `XREquirectLayer` `XRDepthInformation` `XRDOMOverlayState` `XRCylinderLayer` `XRCubeLayer` `XRCompositionLayer` `XRCamera` `XRCPUDepthInformation` `XRBoundedReferenceSpace` `XRAnchorSet` `XRAnchor` `WindowControlsOverlayGeometryChangeEvent` `WindowControlsOverlay` `WebMCPEvent` `WGSLLanguageFeatures` `VisibilityStateEntry` `VirtualKeyboardGeometryChangeEvent` `VirtualKeyboard` `Viewport` `USBOutTransferResult` `USBIsochronousOutTransferResult` `USBIsochronousOutTransferPacket` `USBIsochronousInTransferResult` `USBIsochronousInTransferPacket` `USBInterface` `USBInTransferResult` `USBEndpoint` `USBDevice` `USBConnectionEvent` `USBConfiguration` `USBAlternateInterface` `USB` `Translator` `TimelineTriggerRangeList` `TimelineTriggerRange` `TimelineTrigger` `TextUpdateEvent` `TextFormatUpdateEvent` `TextFormat` `TaskAttributionTiming` `SyncManager` `Summarizer` `Subscriber` `SnapEvent` `SensorErrorEvent` `Sensor` `ScreenDetails` `ScreenDetailed` `Scheduling` `RestrictionTarget` `RelativeOrientationSensor` `ProtectedAudience` `Profiler` `PressureRecord` `PressureObserver` `PresentationRequest` `PresentationReceiver` `PresentationConnectionList` `PresentationConnectionCloseEvent` `PresentationConnectionAvailableEvent` `PresentationConnection` `PresentationAvailability` `Presentation` `PermissionsPolicy` `PeriodicSyncManager` `PerformanceTimingConfidence` `PerformanceSoftNavigation` `PerformanceScriptTiming` `PerformanceLongTaskTiming` `PerformanceLongAnimationFrameTiming` `PerformanceElementTiming` `PaymentRequestUpdateEvent` `PaymentRequest` `PaymentMethodChangeEvent` `PaymentManager` `PaymentAddress` `PasswordCredential` `OverconstrainedError` `Origin` `OrientationSensor` `OpaqueRange` `Observable` `OTPCredential` `NotRestoredReasons` `NotRestoredReasonDetails` `NodeRange` `NetworkInformation` `NavigatorManagedData` `MediaStreamTrackVideoStats` `MediaStreamTrackProcessor` `MediaStreamTrackGenerator` `MediaStreamTrackAudioStats` `MediaSourceHandle` `LinearAccelerationSensor` `LayoutShiftAttribution` `LayoutShift` `LaunchQueue` `LaunchParams` `LanguageModel` `LanguageDetector` `KeyboardLayoutMap` `Keyboard` `InteractionContentfulPaint` `InputDeviceCapabilities` `Ink` `ImageCapture` `IdentityProvider` `IdentityCredentialError` `IdentityCredential` `HTMLUserMediaElement` `HTMLSelectedContentElement` `HTMLMicrophoneElement` `HTMLGeolocationElement` `HTMLFencedFrameElement` `HTMLCameraElement` `HIDInputReportEvent` `HIDDevice` `HIDConnectionEvent` `HID` `Gyroscope` `GravitySensor` `GPUValidationError` `GPUUncapturedErrorEvent` `GPUTextureView` `GPUTexture` `GPUSupportedLimits` `GPUSupportedFeatures` `GPUShaderModule` `GPUSampler` `GPURenderPipeline` `GPURenderPassEncoder` `GPURenderBundleEncoder` `GPURenderBundle` `GPUQueue` `GPUQuerySet` `GPUPipelineLayout` `GPUPipelineError` `GPUOutOfMemoryError` `GPUInternalError` `GPUExternalTexture` `GPUError` `GPUDeviceLostInfo` `GPUDevice` `GPUComputePipeline` `GPUComputePassEncoder` `GPUCompilationMessage` `GPUCompilationInfo` `GPUCommandEncoder` `GPUCommandBuffer` `GPUCanvasContext` `GPUBuffer` `GPUBindGroupLayout` `GPUBindGroup` `GPUAdapterInfo` `GPUAdapter` `GPU` `FontData` `FileSystemObserver` `FetchLaterResult` `FencedFrameConfig` `Fence` `FederatedCredential` `FeaturePolicy` `EyeDropper` `EditContext` `DigitalCredential` `DevicePosture` `DelegatedInkTrailPresenter` `CropTarget` `CreateMonitor` `CrashReportContext` `ClipboardChangeEvent` `CharacterBoundsUpdateEvent` `ChapterInformation` `CaptureController` `CSSPseudoElement` `CSSPositionValue` `CSSFunctionRule` `CSSFunctionDescriptors` `CSSFunctionDeclarations` `BrowserCaptureMediaStreamTrack` `BluetoothUUID` `BluetoothRemoteGATTService` `BluetoothRemoteGATTServer` `BluetoothRemoteGATTDescriptor` `BluetoothRemoteGATTCharacteristic` `BluetoothDevice` `BluetoothCharacteristicProperties` `Bluetooth` `BeforeInstallPromptEvent` `BatteryManager` `BackgroundFetchRegistration` `BackgroundFetchRecord` `BackgroundFetchManager` `AudioPlaybackStats` `AnimationTrigger` `Accelerometer` `AbsoluteOrientationSensor` `AudioSinkInfo` `RemotePlayback` `PaymentResponse` `WEBGL_lose_context` `WEBGL_debug_renderer_info` `WebGLObject` `CSSMarginRule` `TouchList` `Touch` `CanvasCaptureMediaStreamTrack` `InputDeviceInfo` `StorageBucket` `StorageBucketManager` `StorageAccessHandle` `StorageEstimate` `NavigatorUAData` `WebSocketStream` `WebSocketError` `IdleDetector` `QuotaExceededError` `DOMError` `InterestEvent` `TouchEvent` `CapturedMouseEvent` `DeviceMotionEventRotationRate` `DeviceMotionEventAcceleration` `CSSFontFeatureValuesMap` `External` `ToolCancelEvent` `ToolActivatedEvent` `ModelContext`

### 不该出现的其他全局（44）

（`huaibao` 按用户决定保留，不隐藏。）

`webkitRTCPeerConnection` `webkitAudioContext` `webkitSpeechRecognitionEvent` `webkitSpeechRecognitionError` `webkitMediaStream` `clearImmediate` `credentialless` `offscreenBuffering` `styleMedia` `onsearch` `onappinstalled` `onbeforeinstallprompt` `onbeforexrselect` `webkitCancelAnimationFrame` `webkitRequestAnimationFrame` `crashReport` `GPUBufferUsage` `GPUColorWrite` `GPUMapMode` `GPUShaderStage` `GPUTextureUsage` `fetchLater` `getScreenDetails` `queryLocalFonts` `showDirectoryPicker` `showOpenFilePicker` `showSaveFilePicker` `viewport` `fence` `launchQueue` `onscrollsnapchange` `onscrollsnapchanging` `requestResize` `webkitRequestFileSystem` `webkitResolveLocalFileSystemURL` `TEMPORARY` `PERSISTENT` `webkitStorageInfo` `chrome` `huaibao` `onmousewheel` `ontouchcancel` `ontouchend` `ontouchmove`

### 全局描述符不同（68）

`ViewTimeline(mwc0→mwc1)` `RTCSessionDescription(mwc0→mwc1)` `FormDataEvent(mwc2→mwc1)` `SpeechRecognitionEvent(mwc1→mwc2)` `AudioProcessingEvent(mwc2→mwc0)` `SpeechRecognitionErrorEvent(mwc1→mwc2)` `innerHeight(gec→aec)` `pageXOffset(gec→aec)` `scrollY(gec→aec)` `pageYOffset(gec→aec)` `outerWidth(gec→aec)` `devicePixelRatio(gec→aec)` `ondevicemotion(vewc→aec)` `ondeviceorientation(vewc→aec)` `ondeviceorientationabsolute(vewc→aec)` `cookieStore(vewc→gec)` `originAgentCluster(vewc→gec)` `documentPictureInPicture(vewc→gec)` `onauxclick(vewc→aec)` `onbeforeinput(vewc→aec)` `onbeforematch(vewc→aec)` `onbeforetoggle(vewc→aec)` `oncontentvisibilityautostatechange(vewc→aec)` `oncontextlost(vewc→aec)` `oncommand(vewc→aec)` `oncontextrestored(vewc→aec)` `oncuechange(vewc→aec)` `onformdata(vewc→aec)` `onmouseenter(vewc→aec)` `onmouseleave(vewc→aec)` `onwheel(vewc→aec)` `onscrollend(vewc→aec)` `onsecuritypolicyviolation(vewc→aec)` `onslotchange(vewc→aec)` `onselectstart(vewc→aec)` `onselectionchange(vewc→aec)` `ontoggle(vewc→aec)` `onpointercancel(vewc→aec)` `onpointerdown(vewc→aec)` `onpointerup(vewc→aec)` `onpointermove(vewc→aec)` `onpointerout(vewc→aec)` `onpointerover(vewc→aec)` `onpointerenter(vewc→aec)` `onpointerleave(vewc→aec)` `onpointerrawupdate(vewc→aec)` `ongotpointercapture(vewc→aec)` `onlostpointercapture(vewc→aec)` `onanimationcancel(vewc→aec)` `onanimationend(vewc→aec)` `onanimationiteration(vewc→aec)` `onanimationstart(vewc→aec)` `ontransitioncancel(vewc→aec)` `ontransitionend(vewc→aec)` `ontransitionrun(vewc→aec)` `ontransitionstart(vewc→aec)` `onwebkitanimationend(vewc→aec)` `onwebkitanimationiteration(vewc→aec)` `onwebkitanimationstart(vewc→aec)` `onwebkittransitionend(vewc→aec)` `onlanguagechange(vewc→aec)` `onpagereveal(vewc→aec)` `onpageswap(vewc→aec)` `ongamepadconnected(vewc→aec)` `ongamepaddisconnected(vewc→aec)` `isSecureContext(vc→gec)` `scheduler(vewc→aec)` `trustedTypes(vwc→gec)`

### 共有接口的成员差异

- **EventTarget**：原型删：`when`
- **Window**：原型删：`TEMPORARY` `PERSISTENT`；原型改：`@@toStringTag(vwc→vc)`；静态删：`TEMPORARY` `PERSISTENT`
- **Document**：原型补：`releaseCapture` `mozSetImageElement` `mozCancelFullScreen` `enableStyleSheetsForSet` `mozFullScreen` `mozFullScreenEnabled` `selectedStyleSheetSet` `lastStyleSheetSet` `preferredStyleSheetSet` `styleSheetSets` `mozFullScreenElement` `ondragexit` `onmozfullscreenchange` `onmozfullscreenerror`；原型删：`xmlEncoding` `xmlVersion` `xmlStandalone` `wasDiscarded` `prerendering` `featurePolicy` `webkitVisibilityState` `webkitHidden` `onbeforecopy` `onbeforecut` `onbeforepaste` `onfreeze` `onprerenderingchange` `onresume` `onsearch` `webkitIsFullScreen` `webkitCurrentFullScreenElement` `webkitFullscreenEnabled` `webkitFullscreenElement` `onwebkitfullscreenchange` `onwebkitfullscreenerror` `onmousewheel` `onbeforexrselect` `hasUnpartitionedCookieAccess` `webkitCancelFullScreen` `webkitExitFullscreen` `modelContext` `browsingTopics` `hasPrivateToken` `hasRedemptionRecord` `onscrollsnapchange` `onscrollsnapchanging`；原型改：`importNode(mewc2→mewc1)` `caretRangeFromPoint(mewc2→mewc0)`
- **HTMLDocument**：原型删：`location`
- **Performance**：原型删：`memory`
- **RegExp**：静态改：`input(ac→ae)` `lastMatch(ac→ge)` `lastParen(ac→ge)` `leftContext(ac→ge)` `rightContext(ac→ge)` `$1(ac→ge)` `$2(ac→ge)` `$3(ac→ge)` `$4(ac→ge)` `$5(ac→ge)` `$6(ac→ge)` `$7(ac→ge)` `$8(ac→ge)` `$9(ac→ge)` `$_(ac→a)` `$&(ac→g)` `$+(ac→g)` `$`(ac→g)` `$'(ac→g)`
- **Promise**：静态补：`allKeyed` `allSettledKeyed`
- **Error**：原型补：`stack`；静态改：`stackTraceLimit(vewc=10→vewc=128)`
- **Iterator**：原型补：`includes` `join` `chunks` `windows`；静态补：`zip` `zipKeyed`
- **Element**：原型补：`mozMatchesSelector` `setCapture` `releaseCapture` `mozRequestFullScreen` `scrollTopMax` `scrollLeftMax` `ariaOwnsElements`；原型删：`onbeforecopy` `onbeforecut` `onbeforepaste` `onsearch` `elementTiming` `onwebkitfullscreenchange` `onwebkitfullscreenerror` `activeViewTransition` `scrollIntoViewIfNeeded` `startViewTransition` `webkitRequestFullScreen` `webkitRequestFullscreen` `ariaActionsElements` `pseudo`
- **HTMLElement**：原型补：`accessKeyLabel` `headingOffset` `headingReset` `ondragexit` `onmozfullscreenchange` `onmozfullscreenerror`；原型删：`editContext` `virtualKeyboardPolicy` `writingSuggestions` `onmousewheel` `onbeforexrselect` `onscrollsnapchange` `onscrollsnapchanging` `focusGroup` `focusGroupStart`
- **HTMLButtonElement**：原型删：`interestForElement`
- **Navigation**：原型改：`navigate(mewc2→mewc1)`
- **HTMLAllCollection**：原型补：`@@iterator`；原型改：`item(mewc1→mewc0)`
- **Event**：原型补：`originalTarget` `explicitOriginalTarget` `ALT_MASK` `CONTROL_MASK` `SHIFT_MASK` `META_MASK`；静态补：`ALT_MASK` `CONTROL_MASK` `SHIFT_MASK` `META_MASK`
- **DocumentFragment**：原型删：`getElementsByTagName` `getElementsByTagNameNS` `getElementsByClassName` `getElementsByName`；原型改：`querySelector(mewc0→mewc1)` `querySelectorAll(mewc0→mewc1)`
- **MessageEvent**：原型删：`userActivation`
- **RTCRtpTransceiver**：原型删：`getHeaderExtensionsToNegotiate` `getNegotiatedHeaderExtensions` `setHeaderExtensionsToNegotiate`
- **UIEvent**：原型补：`layerX` `layerY` `rangeParent` `rangeOffset` `SCROLL_PAGE_UP` `SCROLL_PAGE_DOWN`；原型删：`sourceCapabilities` `pseudoTarget`；静态补：`SCROLL_PAGE_UP` `SCROLL_PAGE_DOWN`
- **SVGElement**：原型补：`id` `ondragexit` `onmozfullscreenchange` `onmozfullscreenerror`；原型删：`onmousewheel` `onbeforexrselect` `onscrollsnapchange` `onscrollsnapchanging` `focusGroup` `focusGroupStart`；原型改：`className(aec→gec)`
- **CSSRule**：原型删：`MARGIN_RULE`；静态删：`MARGIN_RULE`
- **SVGGraphicsElement**：原型删：`nearestViewportElement` `farthestViewportElement`
- **HTMLAnchorElement**：原型删：`interestForElement` `hrefTranslate` `attributionSrc`
- **HTMLMediaElement**：原型补：`fastSeek` `mozGetMetadata` `mozCaptureStream` `mozCaptureStreamUntilEnded` `mozFragmentEnd` `mozAudioCaptured`；原型删：`controlsList` `webkitAudioDecodedByteCount` `webkitVideoDecodedByteCount` `loading` `remote` `disableRemotePlayback`
- **KeyframeEffect**：原型补：`iterationComposite`
- **MIDIInputMap**：原型补：`@@iterator`
- **TrustedScript**：原型删：`valueOf`；原型改：`@@toStringTag(vwc→vc)`
- **CSSStyleDeclaration**：原型删：`cssFloat`
- **BlobEvent**：原型删：`timecode`
- **PerformanceEntry**：原型删：`navigationId`
- **SVGTextContentElement**：原型改：`getCharNumAtPosition(mewc1→mewc0)`
- **SVGTextPathElement**：原型补：`side`
- **MessagePort**：原型删：`onclose`
- **SVGImageElement**：原型补：`referrerPolicy`；原型改：`fetchPriority(ac→aec)`
- **CSSFontFaceDescriptors**：原型补：`fontWidth` `font-width` `@@iterator`；原型删：`length` `cssText` `setProperty` `getPropertyValue` `removeProperty` `getPropertyPriority` `item` `accent-color` `accentColor` `all` `align-content` `alignContent` `align-items` `alignItems` `align-self` `alignSelf` `alignment-baseline` `alignmentBaseline` `aspect-ratio` `aspectRatio` `baseline-shift` `baselineShift` `animation` `animation-delay` `animationDelay` `animation-direction` `animationDirection` `animation-duration` `animationDuration` `animation-fill-mode` `animationFillMode` `animation-iteration-count` `animationIterationCount` `animation-name` `animationName` `animation-play-state` `animationPlayState` `animation-range` `animationRange` `animation-range-end` `animationRangeEnd` `animation-range-start` `animationRangeStart` `animation-timeline` `animationTimeline` `animation-timing-function` `animationTimingFunction` `appearance` `backface-visibility` `backfaceVisibility` `background` `background-attachment` `backgroundAttachment` `background-blend-mode` `backgroundBlendMode` `background-clip` `backgroundClip` `background-color` `backgroundColor` `background-image` `backgroundImage` `background-origin` `backgroundOrigin` `background-position` `backgroundPosition` `background-repeat` `backgroundRepeat` `background-size` `backgroundSize` `baseline-source` `baselineSource` `block-size` `blockSize` `bookmark-level` `bookmarkLevel` `bookmark-state` `bookmarkState` `border` `border-block-end-color` `borderBlockEndColor` `border-block-start-color` `borderBlockStartColor` `border-bottom` `borderBottom` `border-bottom-color` `borderBottomColor` `border-bottom-left-radius` `borderBottomLeftRadius` `border-bottom-right-radius` `borderBottomRightRadius` `border-bottom-style` `borderBottomStyle` `border-bottom-width` `borderBottomWidth` `border-collapse` `borderCollapse` `border-color` `borderColor` `border-image` `borderImage` `border-image-outset` `borderImageOutset` `border-image-repeat` `borderImageRepeat` `border-image-slice` `borderImageSlice` `border-image-source` `borderImageSource` `border-image-width` `borderImageWidth` `border-inline-end-color` `borderInlineEndColor` `border-inline-start-color` `borderInlineStartColor` `border-left` `borderLeft` `border-left-color` `borderLeftColor` `border-left-style` `borderLeftStyle` `border-left-width` `borderLeftWidth` `border-radius` `borderRadius` `border-right` `borderRight` `border-right-color` `borderRightColor` `border-right-style` `borderRightStyle` `border-right-width` `borderRightWidth` `border-spacing` `borderSpacing` `border-style` `borderStyle` `border-top` `borderTop` `border-top-color` `borderTopColor` `border-top-left-radius` `borderTopLeftRadius` `border-top-right-radius` `borderTopRightRadius` `border-top-style` `borderTopStyle` `border-top-width` `borderTopWidth` `border-width` `borderWidth` `bottom` `box-shadow` `boxShadow` `box-sizing` `boxSizing` `caption-side` `captionSide` `caret-color` `caretColor` `clear` `clip` `clip-path` `clipPath` `color` `color-scheme` `colorScheme` `column-gap` `columnGap` `column-rule-width` `columnRuleWidth` `column-span` `columnSpan` `column-width` `columnWidth` `container` `container-name` `containerName` `container-type` `containerType` `content` `content-visibility` `contentVisibility` `cursor` `direction` `display` `empty-cells` `emptyCells` `filter` `flex` `flex-basis` `flexBasis` `flex-direction` `flexDirection` `flex-flow` `flexFlow` `flex-grow` `flexGrow` `flex-shrink` `flexShrink` `flex-wrap` `flexWrap` `float` `cssFloat` `font` `font-kerning` `fontKerning` `font-size` `fontSize` `font-variant` `fontVariant` `font-variant-alternates` `fontVariantAlternates` `font-variant-caps` `fontVariantCaps` `font-variant-east-asian` `fontVariantEastAsian` `font-variant-emoji` `fontVariantEmoji` `font-variant-ligatures` `fontVariantLigatures` `font-variant-numeric` `fontVariantNumeric` `font-variant-position` `fontVariantPosition` `forced-color-adjust` `forcedColorAdjust` `gap` `grid-column` `gridColumn` `grid-column-end` `gridColumnEnd` `grid-column-start` `gridColumnStart` `height` `inset` `isolation` `justify-content` `justifyContent` `justify-self` `justifySelf` `left` `letter-spacing` `letterSpacing` `line-height` `lineHeight` `link-parameters` `linkParameters` `list-style` `listStyle` `list-style-image` `listStyleImage` `list-style-position` `listStylePosition` `list-style-type` `listStyleType` `margin` `margin-block` `marginBlock` `margin-block-end` `marginBlockEnd` `margin-block-start` `marginBlockStart` `margin-bottom` `marginBottom` `margin-inline` `marginInline` `margin-inline-end` `marginInlineEnd` `margin-inline-start` `marginInlineStart` `margin-left` `marginLeft` `margin-right` `marginRight` `margin-top` `marginTop` `mask` `mask-clip` `maskClip` `mask-composite` `maskComposite` `mask-image` `maskImage` `mask-mode` `maskMode` `mask-origin` `maskOrigin` `mask-position` `maskPosition` `mask-repeat` `maskRepeat` `mask-size` `maskSize` `max-height` `maxHeight` `max-width` `maxWidth` `min-height` `minHeight` `min-width` `minWidth` `mix-blend-mode` `mixBlendMode` `object-position` `objectPosition` `opacity` `order` `orphans` `overscroll-behavior` `overscrollBehavior` `overscroll-behavior-block` `overscrollBehaviorBlock` `overscroll-behavior-inline` `overscrollBehaviorInline` `overscroll-behavior-x` `overscrollBehaviorX` `overscroll-behavior-y` `overscrollBehaviorY` `overflow` `overflow-x` `overflowX` `overflow-y` `overflowY` `outline` `outline-color` `outlineColor` `outline-style` `outlineStyle` `outline-width` `outlineWidth` `padding` `padding-bottom` `paddingBottom` `padding-block-end` `paddingBlockEnd` `padding-block-start` `paddingBlockStart` `padding-inline-end` `paddingInlineEnd` `padding-inline-start` `paddingInlineStart` `padding-left` `paddingLeft` `padding-right` `paddingRight` `padding-top` `paddingTop` `page-break-after` `pageBreakAfter` `page-break-before` `pageBreakBefore` `page-break-inside` `pageBreakInside` `perspective` `perspective-origin` `perspectiveOrigin` `place-content` `placeContent` `pointer-events` `pointerEvents` `position` `print-color-adjust` `printColorAdjust` `quotes` `reading-flow` `readingFlow` `reading-order` `readingOrder` `right` `rotate` `row-gap` `rowGap` `scale` `scroll-margin-top` `scrollMarginTop` `scroll-padding-bottom` `scrollPaddingBottom` `scroll-snap-align` `scrollSnapAlign` `scrollbar-color` `scrollbarColor` `scrollbar-width` `scrollbarWidth` `shape-margin` `shapeMargin` `table-layout` `tableLayout` `text-align` `textAlign` `text-decoration` `textDecoration` `text-decoration-color` `textDecorationColor` `text-decoration-fill` `textDecorationFill` `text-decoration-inset` `textDecorationInset` `text-decoration-line` `textDecorationLine` `text-decoration-skip-ink` `textDecorationSkipInk` `text-decoration-skip-spaces` `textDecorationSkipSpaces` `text-decoration-stroke` `textDecorationStroke` `text-decoration-style` `textDecorationStyle` `text-decoration-thickness` `textDecorationThickness` `text-emphasis` `textEmphasis` `text-emphasis-color` `textEmphasisColor` `text-emphasis-position` `textEmphasisPosition` `text-emphasis-style` `textEmphasisStyle` `text-indent` `textIndent` `text-shadow` `textShadow` `text-size-adjust` `textSizeAdjust` `text-transform` `textTransform` `text-underline-offset` `textUnderlineOffset` `text-underline-position` `textUnderlinePosition` `tab-size` `tabSize` `top` `touch-action` `touchAction` `transform` `transform-origin` `transformOrigin` `transform-style` `transformStyle` `transition` `transition-behavior` `transitionBehavior` `transition-delay` `transitionDelay` `transition-duration` `transitionDuration` `transition-property` `transitionProperty` `transition-timing-function` `transitionTimingFunction` `unicode-bidi` `unicodeBidi` `user-select` `userSelect` `visibility` `widows` `will-change` `willChange` `zoom` `-webkit-text-fill-color` `WebkitTextFillColor` `webkitTextFillColor` `-webkit-text-stroke` `WebkitTextStroke` `webkitTextStroke` `-webkit-text-stroke-color` `WebkitTextStrokeColor` `webkitTextStrokeColor` `-webkit-text-stroke-width` `WebkitTextStrokeWidth` `webkitTextStrokeWidth` `white-space` `whiteSpace` `width` `z-index` `zIndex` `word-spacing` `wordSpacing` `writing-mode` `writingMode` `box-decoration-break` `boxDecorationBreak` `break-inside` `breakInside` `color-interpolation` `colorInterpolation` `color-interpolation-filters` `colorInterpolationFilters` `column-fill` `columnFill` `contain` `dominant-baseline` `dominantBaseline` `field-sizing` `fieldSizing` `font-synthesis-style` `fontSynthesisStyle` `grid-auto-flow` `gridAutoFlow` `hyphens` `image-orientation` `imageOrientation` `image-rendering` `imageRendering` `justify-items` `justifyItems` `line-break` `lineBreak` `mask-type` `maskType` `math-shift` `mathShift` `math-style` `mathStyle` `object-fit` `objectFit` `overflow-anchor` `overflowAnchor` `overflow-wrap` `overflowWrap` `paint-order` `paintOrder` `position-area` `positionArea` `position-try-order` `positionTryOrder` `position-visibility` `positionVisibility` `resize` `ruby-align` `rubyAlign` `ruby-position` `rubyPosition` `scroll-behavior` `scrollBehavior` `scroll-snap-stop` `scrollSnapStop` `scroll-snap-type` `scrollSnapType` `scrollbar-gutter` `scrollbarGutter` `shape-rendering` `shapeRendering` `stroke-linecap` `strokeLinecap` `stroke-linejoin` `strokeLinejoin` `text-align-last` `textAlignLast` `text-anchor` `textAnchor` `text-autospace` `textAutospace` `text-box-edge` `textBoxEdge` `text-box-trim` `textBoxTrim` `text-combine-upright` `textCombineUpright` `text-justify` `textJustify` `text-orientation` `textOrientation` `text-rendering` `textRendering` `text-wrap-mode` `textWrapMode` `text-wrap-style` `textWrapStyle` `transform-box` `transformBox` `vector-effect` `vectorEffect` `-webkit-text-security` `WebkitTextSecurity` `webkitTextSecurity` `white-space-collapse` `whiteSpaceCollapse` `word-break` `wordBreak` `break-after` `breakAfter` `break-before` `breakBefore` `clip-rule` `clipRule` `fill-rule` `fillRule` `font-synthesis-small-caps` `fontSynthesisSmallCaps` `font-synthesis-weight` `fontSynthesisWeight` `overflow-block` `overflowBlock` `overflow-inline` `overflowInline` `border-block-end-style` `borderBlockEndStyle` `border-block-start-style` `borderBlockStartStyle` `border-inline-end-style` `borderInlineEndStyle` `border-inline-start-style` `borderInlineStartStyle` `column-rule-style` `columnRuleStyle` `anchor-name` `anchorName` `animation-composition` `animationComposition` `backdrop-filter` `backdropFilter` `background-position-x` `backgroundPositionX` `background-position-y` `backgroundPositionY` `column-count` `columnCount` `counter-increment` `counterIncrement` `counter-reset` `counterReset` `counter-set` `counterSet` `d` `font-palette` `fontPalette` `font-size-adjust` `fontSizeAdjust` `grid-template-areas` `gridTemplateAreas` `hyphenate-character` `hyphenateCharacter` `hyphenate-limit-chars` `hyphenateLimitChars` `initial-letter` `initialLetter` `math-depth` `mathDepth` `offset-anchor` `offsetAnchor` `offset-path` `offsetPath` `offset-position` `offsetPosition` `offset-rotate` `offsetRotate` `outline-offset` `outlineOffset` `overflow-clip-margin` `overflowClipMargin` `page` `position-anchor` `positionAnchor` `position-try-fallbacks` `positionTryFallbacks` `scroll-timeline-axis` `scrollTimelineAxis` `scroll-timeline-name` `scrollTimelineName` `shape-outside` `shapeOutside` `stroke-dasharray` `strokeDasharray` `stroke-dashoffset` `strokeDashoffset` `stroke-width` `strokeWidth` `text-overflow` `textOverflow` `translate` `view-timeline-axis` `viewTimelineAxis` `view-timeline-inset` `viewTimelineInset` `view-timeline-name` `viewTimelineName` `view-transition-class` `viewTransitionClass` `view-transition-name` `viewTransitionName` `-webkit-line-clamp` `WebkitLineClamp` `webkitLineClamp` `fill` `stroke` `grid-template-columns` `gridTemplateColumns` `grid-template-rows` `gridTemplateRows` `grid-auto-columns` `gridAutoColumns` `grid-auto-rows` `gridAutoRows` `fill-opacity` `fillOpacity` `stroke-opacity` `strokeOpacity` `anchor-scope` `anchorScope` `timeline-scope` `timelineScope` `stroke-miterlimit` `strokeMiterlimit` `marker-end` `markerEnd` `marker-mid` `markerMid` `marker-start` `markerStart` `contain-intrinsic-block-size` `containIntrinsicBlockSize` `contain-intrinsic-height` `containIntrinsicHeight` `contain-intrinsic-inline-size` `containIntrinsicInlineSize` `contain-intrinsic-width` `containIntrinsicWidth` `grid-row-end` `gridRowEnd` `grid-row-start` `gridRowStart` `max-block-size` `maxBlockSize` `max-inline-size` `maxInlineSize` `flood-opacity` `floodOpacity` `shape-image-threshold` `shapeImageThreshold` `stop-opacity` `stopOpacity` `cx` `cy` `offset-distance` `offsetDistance` `x` `y` `border-end-end-radius` `borderEndEndRadius` `border-end-start-radius` `borderEndStartRadius` `border-start-end-radius` `borderStartEndRadius` `border-start-start-radius` `borderStartStartRadius` `corner-bottom-left-shape` `cornerBottomLeftShape` `corner-bottom-right-shape` `cornerBottomRightShape` `corner-end-end-shape` `cornerEndEndShape` `corner-end-start-shape` `cornerEndStartShape` `corner-start-end-shape` `cornerStartEndShape` `corner-start-start-shape` `cornerStartStartShape` `corner-top-left-shape` `cornerTopLeftShape` `corner-top-right-shape` `cornerTopRightShape` `inset-block-end` `insetBlockEnd` `inset-block-start` `insetBlockStart` `inset-inline-end` `insetInlineEnd` `inset-inline-start` `insetInlineStart` `scroll-margin-block-end` `scrollMarginBlockEnd` `scroll-margin-block-start` `scrollMarginBlockStart` `scroll-margin-bottom` `scrollMarginBottom` `scroll-margin-inline-end` `scrollMarginInlineEnd` `scroll-margin-inline-start` `scrollMarginInlineStart` `scroll-margin-left` `scrollMarginLeft` `scroll-margin-right` `scrollMarginRight` `inline-size` `inlineSize` `min-block-size` `minBlockSize` `min-inline-size` `minInlineSize` `border-block-end-width` `borderBlockEndWidth` `border-block-start-width` `borderBlockStartWidth` `border-inline-end-width` `borderInlineEndWidth` `border-inline-start-width` `borderInlineStartWidth` `r` `rx` `ry` `scroll-padding-block-end` `scrollPaddingBlockEnd` `scroll-padding-block-start` `scrollPaddingBlockStart` `scroll-padding-inline-end` `scrollPaddingInlineEnd` `scroll-padding-inline-start` `scrollPaddingInlineStart` `scroll-padding-left` `scrollPaddingLeft` `scroll-padding-right` `scrollPaddingRight` `scroll-padding-top` `scrollPaddingTop` `column-rule-color` `columnRuleColor` `flood-color` `floodColor` `lighting-color` `lightingColor` `stop-color` `stopColor` `scroll-margin` `scrollMargin` `scroll-margin-block` `scrollMarginBlock` `scroll-margin-inline` `scrollMarginInline` `padding-block` `paddingBlock` `padding-inline` `paddingInline` `scroll-padding` `scrollPadding` `scroll-padding-block` `scrollPaddingBlock` `scroll-padding-inline` `scrollPaddingInline` `border-block-color` `borderBlockColor` `border-inline-color` `borderInlineColor` `border-block-width` `borderBlockWidth` `border-inline-width` `borderInlineWidth` `border-block-style` `borderBlockStyle` `border-inline-style` `borderInlineStyle` `border-block-start` `borderBlockStart` `border-block-end` `borderBlockEnd` `border-inline-start` `borderInlineStart` `border-inline-end` `borderInlineEnd` `border-block` `borderBlock` `border-inline` `borderInline` `vertical-align` `verticalAlign` `offset` `-webkit-perspective` `WebkitPerspective` `webkitPerspective` `-webkit-transform` `WebkitTransform` `webkitTransform` `inset-block` `insetBlock` `inset-inline` `insetInline` `contain-intrinsic-size` `containIntrinsicSize` `grid-row` `gridRow` `grid-area` `gridArea` `grid-template` `gridTemplate` `grid` `place-self` `placeSelf` `place-items` `placeItems` `position-try` `positionTry` `marker` `scroll-timeline` `scrollTimeline` `view-timeline` `viewTimeline` `corner-shape` `cornerShape` `corner-top-shape` `cornerTopShape` `corner-right-shape` `cornerRightShape` `corner-bottom-shape` `cornerBottomShape` `corner-left-shape` `cornerLeftShape` `corner-block-start-shape` `cornerBlockStartShape` `corner-block-end-shape` `cornerBlockEndShape` `corner-inline-start-shape` `cornerInlineStartShape` `corner-inline-end-shape` `cornerInlineEndShape` `columns` `column-rule` `columnRule` `font-synthesis` `fontSynthesis` `text-box` `textBox` `text-wrap` `textWrap` `-webkit-align-content` `WebkitAlignContent` `webkitAlignContent` `-webkit-align-items` `WebkitAlignItems` `webkitAlignItems` `-webkit-align-self` `WebkitAlignSelf` `webkitAlignSelf` `-webkit-animation-delay` `WebkitAnimationDelay` `webkitAnimationDelay` `-webkit-animation-direction` `WebkitAnimationDirection` `webkitAnimationDirection` `-webkit-animation-duration` `WebkitAnimationDuration` `webkitAnimationDuration` `-webkit-animation-fill-mode` `WebkitAnimationFillMode` `webkitAnimationFillMode` `-webkit-animation-iteration-count` `WebkitAnimationIterationCount` `webkitAnimationIterationCount` `-webkit-animation-name` `WebkitAnimationName` `webkitAnimationName` `-webkit-animation-play-state` `WebkitAnimationPlayState` `webkitAnimationPlayState` `-webkit-animation-timing-function` `WebkitAnimationTimingFunction` `webkitAnimationTimingFunction` `-webkit-appearance` `WebkitAppearance` `webkitAppearance` `-webkit-background-size` `WebkitBackgroundSize` `webkitBackgroundSize` `-webkit-box-shadow` `WebkitBoxShadow` `webkitBoxShadow` `-webkit-clip-path` `WebkitClipPath` `webkitClipPath` `grid-column-gap` `gridColumnGap` `-webkit-filter` `WebkitFilter` `webkitFilter` `-webkit-flex-basis` `WebkitFlexBasis` `webkitFlexBasis` `-webkit-flex-grow` `WebkitFlexGrow` `webkitFlexGrow` `-webkit-flex-shrink` `WebkitFlexShrink` `webkitFlexShrink` `-webkit-font-feature-settings` `WebkitFontFeatureSettings` `webkitFontFeatureSettings` `-webkit-justify-content` `WebkitJustifyContent` `webkitJustifyContent` `-webkit-order` `WebkitOrder` `webkitOrder` `word-wrap` `wordWrap` `-webkit-perspective-origin` `WebkitPerspectiveOrigin` `webkitPerspectiveOrigin` `color-adjust` `colorAdjust` `grid-row-gap` `gridRowGap` `-webkit-transform-origin` `WebkitTransformOrigin` `webkitTransformOrigin` `-webkit-transform-style` `WebkitTransformStyle` `webkitTransformStyle` `-webkit-transition-delay` `WebkitTransitionDelay` `webkitTransitionDelay` `-webkit-transition-duration` `WebkitTransitionDuration` `webkitTransitionDuration` `-webkit-transition-property` `WebkitTransitionProperty` `webkitTransitionProperty` `-webkit-transition-timing-function` `WebkitTransitionTimingFunction` `webkitTransitionTimingFunction` `-webkit-mask-image` `WebkitMaskImage` `webkitMaskImage` `-webkit-mask-position-x` `WebkitMaskPositionX` `webkitMaskPositionX` `-webkit-mask-position-y` `WebkitMaskPositionY` `webkitMaskPositionY` `-webkit-mask-repeat` `WebkitMaskRepeat` `webkitMaskRepeat` `-webkit-mask-size` `WebkitMaskSize` `webkitMaskSize` `-webkit-border-top-left-radius` `WebkitBorderTopLeftRadius` `webkitBorderTopLeftRadius` `-webkit-border-top-right-radius` `WebkitBorderTopRightRadius` `webkitBorderTopRightRadius` `-webkit-border-bottom-right-radius` `WebkitBorderBottomRightRadius` `webkitBorderBottomRightRadius` `-webkit-border-bottom-left-radius` `WebkitBorderBottomLeftRadius` `webkitBorderBottomLeftRadius` `-webkit-background-clip` `WebkitBackgroundClip` `webkitBackgroundClip` `-webkit-background-origin` `WebkitBackgroundOrigin` `webkitBackgroundOrigin` `-webkit-backface-visibility` `WebkitBackfaceVisibility` `webkitBackfaceVisibility` `-webkit-flex-direction` `WebkitFlexDirection` `webkitFlexDirection` `-webkit-flex-wrap` `WebkitFlexWrap` `webkitFlexWrap` `-webkit-box-sizing` `WebkitBoxSizing` `webkitBoxSizing` `-webkit-mask-clip` `WebkitMaskClip` `webkitMaskClip` `-webkit-mask-origin` `WebkitMaskOrigin` `webkitMaskOrigin` `-webkit-mask-composite` `WebkitMaskComposite` `webkitMaskComposite` `-webkit-border-image` `WebkitBorderImage` `webkitBorderImage` `-webkit-flex-flow` `WebkitFlexFlow` `webkitFlexFlow` `-webkit-flex` `WebkitFlex` `webkitFlex` `grid-gap` `gridGap` `-webkit-transition` `WebkitTransition` `webkitTransition` `-webkit-animation` `WebkitAnimation` `webkitAnimation` `-webkit-mask` `WebkitMask` `webkitMask` `-webkit-mask-position` `WebkitMaskPosition` `webkitMaskPosition` `-webkit-border-radius` `WebkitBorderRadius` `webkitBorderRadius` `WebKitBackgroundClip` `webkitMaskBoxImage` `-webkit-mask-box-image` `WebkitMaskBoxImage` `webkitMaskBoxImageOutset` `-webkit-mask-box-image-outset` `WebkitMaskBoxImageOutset` `webkitMaskBoxImageRepeat` `-webkit-mask-box-image-repeat` `WebkitMaskBoxImageRepeat` `webkitMaskBoxImageSlice` `-webkit-mask-box-image-slice` `WebkitMaskBoxImageSlice` `webkitMaskBoxImageSource` `-webkit-mask-box-image-source` `WebkitMaskBoxImageSource` `webkitMaskBoxImageWidth` `-webkit-mask-box-image-width` `WebkitMaskBoxImageWidth` `webkitUserSelect` `-webkit-user-select` `WebkitUserSelect`
- **RTCPeerConnectionIceErrorEvent**：原型删：`hostCandidate`
- **AnimationEvent**：原型删：`pseudoTarget`
- **TextTrack**：原型补：`inBandMetadataTrackDispatchType`
- **CSSSupportsRule**：原型删：`matches`
- **TextMetrics**：原型补：`emHeightAscent` `emHeightDescent`
- **Worker**：原型补：`onmessageerror`
- **HTMLTemplateElement**：原型删：`htmlFor` `shadowRootReferenceTarget`
- **HTMLInputElement**：原型补：`colorSpace` `textLength`；原型删：`incremental` `createValueRange` `@@iterator`
- **MediaKeySession**：原型补：`error`
- **SVGPathElement**：原型补：`getPathSegmentAtLength` `getPathData` `setPathData`
- **HTMLScriptElement**：原型删：`attributionSrc`
- **MediaStream**：原型删：`onactive` `oninactive`
- **FileSystemWritableFileStream**：原型删：`mode`
- **Screen**：原型补：`mozLockOrientation` `mozUnlockOrientation` `top` `left` `mozOrientation` `onmozorientationchange`；原型删：`onchange` `isExtended` `addEventListener` `removeEventListener` `dispatchEvent`
- **IDBDatabase**：原型删：`addEventListener` `removeEventListener` `dispatchEvent`
- **SubmitEvent**：原型删：`agentInvoked` `respondWith`
- **SVGAElement**：原型补：`origin` `protocol` `username` `password` `host` `hostname` `port` `pathname` `search` `hash`；原型删：`interestForElement`
- **FileSystemEntry**：原型补：`getParent`
- **WebGL2RenderingContext**：原型常量值不同 453 个（取值见 JSON）；原型删：`drawingBufferFormat` `drawingBufferStorage` `makeXRCompatible`；静态常量值不同 453 个（取值见 JSON）
- **ViewTimeline**：原型改：`constructor(mwc0→mwc1)`；构造器 length：0 → 1
- **AudioWorklet**：原型补：`port`
- **MediaSession**：原型删：`setCameraActive` `setMicrophoneActive`
- **XPathResult**：原型改：`iterateNext(mwc0→mewc0)` `snapshotItem(mwc1→mewc1)` `resultType(gc→gec)` `numberValue(gc→gec)` `stringValue(gc→gec)` `booleanValue(gc→gec)` `singleNodeValue(gc→gec)` `invalidIteratorState(gc→gec)` `snapshotLength(gc→gec)`
- **Response**：原型删：`textStream`
- **IDBIndex**：原型补：`mozGetAll` `mozGetAllKeys`；原型改：`name(gec→aec)`
- **MIDIOutput**：原型补：`clear`
- **XMLHttpRequest**：原型补：`mozAnon` `mozSystem`；原型删：`setAttributionReporting` `setPrivateToken`
- **MouseEvent**：原型补：`initNSMouseEvent` `mozPressure` `mozInputSource` `MOZ_SOURCE_UNKNOWN` `MOZ_SOURCE_MOUSE` `MOZ_SOURCE_PEN` `MOZ_SOURCE_ERASER` `MOZ_SOURCE_CURSOR` `MOZ_SOURCE_TOUCH` `MOZ_SOURCE_KEYBOARD`；原型删：`fromElement` `toElement` `layerX` `layerY`；静态补：`MOZ_SOURCE_UNKNOWN` `MOZ_SOURCE_MOUSE` `MOZ_SOURCE_PEN` `MOZ_SOURCE_ERASER` `MOZ_SOURCE_CURSOR` `MOZ_SOURCE_TOUCH` `MOZ_SOURCE_KEYBOARD`
- **AbstractRange**：原型改：`startContainer(gc→gec)` `endContainer(gc→gec)`
- **VideoPlaybackQuality**：原型删：`corruptedVideoFrames`
- **CSSPositionTryDescriptors**：原型补：`paddingBlock` `padding-block` `paddingInline` `padding-inline` `webkitAlignSelf` `WebkitAlignSelf` `-webkit-align-self` `MozMarginStart` `-moz-margin-start` `MozMarginEnd` `-moz-margin-end` `@@iterator`
- **AudioListener**：原型删：`positionX` `positionY` `positionZ` `forwardX` `forwardY` `forwardZ` `upX` `upY` `upZ`
- **TrustedScriptURL**：原型删：`valueOf`；原型改：`@@toStringTag(vwc→vc)`
- **MutationObserver**：原型改：`observe(mewc2→mewc1)`
- **FileSystemHandle**：原型补：`move`；原型删：`queryPermission` `remove` `requestPermission` `getUniqueId`
- **FileSystemFileHandle**：原型删：`move`
- **SVGTransform**：原型改：`setMatrix(mewc1→mewc0)`
- **SVGMatrix**：原型改：`multiply(mewc1→mewc0)`
- **KeyboardEvent**：原型补：`DOM_VK_CANCEL` `DOM_VK_HELP` `DOM_VK_BACK_SPACE` `DOM_VK_TAB` `DOM_VK_CLEAR` `DOM_VK_RETURN` `DOM_VK_SHIFT` `DOM_VK_CONTROL` `DOM_VK_ALT` `DOM_VK_PAUSE` `DOM_VK_CAPS_LOCK` `DOM_VK_KANA` `DOM_VK_HANGUL` `DOM_VK_EISU` `DOM_VK_JUNJA` `DOM_VK_FINAL` `DOM_VK_HANJA` `DOM_VK_KANJI` `DOM_VK_ESCAPE` `DOM_VK_CONVERT` `DOM_VK_NONCONVERT` `DOM_VK_ACCEPT` `DOM_VK_MODECHANGE` `DOM_VK_SPACE` `DOM_VK_PAGE_UP` `DOM_VK_PAGE_DOWN` `DOM_VK_END` `DOM_VK_HOME` `DOM_VK_LEFT` `DOM_VK_UP` `DOM_VK_RIGHT` `DOM_VK_DOWN` `DOM_VK_SELECT` `DOM_VK_PRINT` `DOM_VK_EXECUTE` `DOM_VK_PRINTSCREEN` `DOM_VK_INSERT` `DOM_VK_DELETE` `DOM_VK_0` `DOM_VK_1` `DOM_VK_2` `DOM_VK_3` `DOM_VK_4` `DOM_VK_5` `DOM_VK_6` `DOM_VK_7` `DOM_VK_8` `DOM_VK_9` `DOM_VK_COLON` `DOM_VK_SEMICOLON` `DOM_VK_LESS_THAN` `DOM_VK_EQUALS` `DOM_VK_GREATER_THAN` `DOM_VK_QUESTION_MARK` `DOM_VK_AT` `DOM_VK_A` `DOM_VK_B` `DOM_VK_C` `DOM_VK_D` `DOM_VK_E` `DOM_VK_F` `DOM_VK_G` `DOM_VK_H` `DOM_VK_I` `DOM_VK_J` `DOM_VK_K` `DOM_VK_L` `DOM_VK_M` `DOM_VK_N` `DOM_VK_O` `DOM_VK_P` `DOM_VK_Q` `DOM_VK_R` `DOM_VK_S` `DOM_VK_T` `DOM_VK_U` `DOM_VK_V` `DOM_VK_W` `DOM_VK_X` `DOM_VK_Y` `DOM_VK_Z` `DOM_VK_WIN` `DOM_VK_CONTEXT_MENU` `DOM_VK_SLEEP` `DOM_VK_NUMPAD0` `DOM_VK_NUMPAD1` `DOM_VK_NUMPAD2` `DOM_VK_NUMPAD3` `DOM_VK_NUMPAD4` `DOM_VK_NUMPAD5` `DOM_VK_NUMPAD6` `DOM_VK_NUMPAD7` `DOM_VK_NUMPAD8` `DOM_VK_NUMPAD9` `DOM_VK_MULTIPLY` `DOM_VK_ADD` `DOM_VK_SEPARATOR` `DOM_VK_SUBTRACT` `DOM_VK_DECIMAL` `DOM_VK_DIVIDE` `DOM_VK_F1` `DOM_VK_F2` `DOM_VK_F3` `DOM_VK_F4` `DOM_VK_F5` `DOM_VK_F6` `DOM_VK_F7` `DOM_VK_F8` `DOM_VK_F9` `DOM_VK_F10` `DOM_VK_F11` `DOM_VK_F12` `DOM_VK_F13` `DOM_VK_F14` `DOM_VK_F15` `DOM_VK_F16` `DOM_VK_F17` `DOM_VK_F18` `DOM_VK_F19` `DOM_VK_F20` `DOM_VK_F21` `DOM_VK_F22` `DOM_VK_F23` `DOM_VK_F24` `DOM_VK_NUM_LOCK` `DOM_VK_SCROLL_LOCK` `DOM_VK_WIN_OEM_FJ_JISHO` `DOM_VK_WIN_OEM_FJ_MASSHOU` `DOM_VK_WIN_OEM_FJ_TOUROKU` `DOM_VK_WIN_OEM_FJ_LOYA` `DOM_VK_WIN_OEM_FJ_ROYA` `DOM_VK_CIRCUMFLEX` `DOM_VK_EXCLAMATION` `DOM_VK_DOUBLE_QUOTE` `DOM_VK_HASH` `DOM_VK_DOLLAR` `DOM_VK_PERCENT` `DOM_VK_AMPERSAND` `DOM_VK_UNDERSCORE` `DOM_VK_OPEN_PAREN` `DOM_VK_CLOSE_PAREN` `DOM_VK_ASTERISK` `DOM_VK_PLUS` `DOM_VK_PIPE` `DOM_VK_HYPHEN_MINUS` `DOM_VK_OPEN_CURLY_BRACKET` `DOM_VK_CLOSE_CURLY_BRACKET` `DOM_VK_TILDE` `DOM_VK_VOLUME_MUTE` `DOM_VK_VOLUME_DOWN` `DOM_VK_VOLUME_UP` `DOM_VK_COMMA` `DOM_VK_PERIOD` `DOM_VK_SLASH` `DOM_VK_BACK_QUOTE` `DOM_VK_OPEN_BRACKET` `DOM_VK_BACK_SLASH` `DOM_VK_CLOSE_BRACKET` `DOM_VK_QUOTE` `DOM_VK_META` `DOM_VK_ALTGR` `DOM_VK_WIN_ICO_HELP` `DOM_VK_WIN_ICO_00` `DOM_VK_PROCESSKEY` `DOM_VK_WIN_ICO_CLEAR` `DOM_VK_WIN_OEM_RESET` `DOM_VK_WIN_OEM_JUMP` `DOM_VK_WIN_OEM_PA1` `DOM_VK_WIN_OEM_PA2` `DOM_VK_WIN_OEM_PA3` `DOM_VK_WIN_OEM_WSCTRL` `DOM_VK_WIN_OEM_CUSEL` `DOM_VK_WIN_OEM_ATTN` `DOM_VK_WIN_OEM_FINISH` `DOM_VK_WIN_OEM_COPY` `DOM_VK_WIN_OEM_AUTO` `DOM_VK_WIN_OEM_ENLW` `DOM_VK_WIN_OEM_BACKTAB` `DOM_VK_ATTN` `DOM_VK_CRSEL` `DOM_VK_EXSEL` `DOM_VK_EREOF` `DOM_VK_PLAY` `DOM_VK_ZOOM` `DOM_VK_PA1` `DOM_VK_WIN_OEM_CLEAR`；静态补：`DOM_VK_CANCEL` `DOM_VK_HELP` `DOM_VK_BACK_SPACE` `DOM_VK_TAB` `DOM_VK_CLEAR` `DOM_VK_RETURN` `DOM_VK_SHIFT` `DOM_VK_CONTROL` `DOM_VK_ALT` `DOM_VK_PAUSE` `DOM_VK_CAPS_LOCK` `DOM_VK_KANA` `DOM_VK_HANGUL` `DOM_VK_EISU` `DOM_VK_JUNJA` `DOM_VK_FINAL` `DOM_VK_HANJA` `DOM_VK_KANJI` `DOM_VK_ESCAPE` `DOM_VK_CONVERT` `DOM_VK_NONCONVERT` `DOM_VK_ACCEPT` `DOM_VK_MODECHANGE` `DOM_VK_SPACE` `DOM_VK_PAGE_UP` `DOM_VK_PAGE_DOWN` `DOM_VK_END` `DOM_VK_HOME` `DOM_VK_LEFT` `DOM_VK_UP` `DOM_VK_RIGHT` `DOM_VK_DOWN` `DOM_VK_SELECT` `DOM_VK_PRINT` `DOM_VK_EXECUTE` `DOM_VK_PRINTSCREEN` `DOM_VK_INSERT` `DOM_VK_DELETE` `DOM_VK_0` `DOM_VK_1` `DOM_VK_2` `DOM_VK_3` `DOM_VK_4` `DOM_VK_5` `DOM_VK_6` `DOM_VK_7` `DOM_VK_8` `DOM_VK_9` `DOM_VK_COLON` `DOM_VK_SEMICOLON` `DOM_VK_LESS_THAN` `DOM_VK_EQUALS` `DOM_VK_GREATER_THAN` `DOM_VK_QUESTION_MARK` `DOM_VK_AT` `DOM_VK_A` `DOM_VK_B` `DOM_VK_C` `DOM_VK_D` `DOM_VK_E` `DOM_VK_F` `DOM_VK_G` `DOM_VK_H` `DOM_VK_I` `DOM_VK_J` `DOM_VK_K` `DOM_VK_L` `DOM_VK_M` `DOM_VK_N` `DOM_VK_O` `DOM_VK_P` `DOM_VK_Q` `DOM_VK_R` `DOM_VK_S` `DOM_VK_T` `DOM_VK_U` `DOM_VK_V` `DOM_VK_W` `DOM_VK_X` `DOM_VK_Y` `DOM_VK_Z` `DOM_VK_WIN` `DOM_VK_CONTEXT_MENU` `DOM_VK_SLEEP` `DOM_VK_NUMPAD0` `DOM_VK_NUMPAD1` `DOM_VK_NUMPAD2` `DOM_VK_NUMPAD3` `DOM_VK_NUMPAD4` `DOM_VK_NUMPAD5` `DOM_VK_NUMPAD6` `DOM_VK_NUMPAD7` `DOM_VK_NUMPAD8` `DOM_VK_NUMPAD9` `DOM_VK_MULTIPLY` `DOM_VK_ADD` `DOM_VK_SEPARATOR` `DOM_VK_SUBTRACT` `DOM_VK_DECIMAL` `DOM_VK_DIVIDE` `DOM_VK_F1` `DOM_VK_F2` `DOM_VK_F3` `DOM_VK_F4` `DOM_VK_F5` `DOM_VK_F6` `DOM_VK_F7` `DOM_VK_F8` `DOM_VK_F9` `DOM_VK_F10` `DOM_VK_F11` `DOM_VK_F12` `DOM_VK_F13` `DOM_VK_F14` `DOM_VK_F15` `DOM_VK_F16` `DOM_VK_F17` `DOM_VK_F18` `DOM_VK_F19` `DOM_VK_F20` `DOM_VK_F21` `DOM_VK_F22` `DOM_VK_F23` `DOM_VK_F24` `DOM_VK_NUM_LOCK` `DOM_VK_SCROLL_LOCK` `DOM_VK_WIN_OEM_FJ_JISHO` `DOM_VK_WIN_OEM_FJ_MASSHOU` `DOM_VK_WIN_OEM_FJ_TOUROKU` `DOM_VK_WIN_OEM_FJ_LOYA` `DOM_VK_WIN_OEM_FJ_ROYA` `DOM_VK_CIRCUMFLEX` `DOM_VK_EXCLAMATION` `DOM_VK_DOUBLE_QUOTE` `DOM_VK_HASH` `DOM_VK_DOLLAR` `DOM_VK_PERCENT` `DOM_VK_AMPERSAND` `DOM_VK_UNDERSCORE` `DOM_VK_OPEN_PAREN` `DOM_VK_CLOSE_PAREN` `DOM_VK_ASTERISK` `DOM_VK_PLUS` `DOM_VK_PIPE` `DOM_VK_HYPHEN_MINUS` `DOM_VK_OPEN_CURLY_BRACKET` `DOM_VK_CLOSE_CURLY_BRACKET` `DOM_VK_TILDE` `DOM_VK_VOLUME_MUTE` `DOM_VK_VOLUME_DOWN` `DOM_VK_VOLUME_UP` `DOM_VK_COMMA` `DOM_VK_PERIOD` `DOM_VK_SLASH` `DOM_VK_BACK_QUOTE` `DOM_VK_OPEN_BRACKET` `DOM_VK_BACK_SLASH` `DOM_VK_CLOSE_BRACKET` `DOM_VK_QUOTE` `DOM_VK_META` `DOM_VK_ALTGR` `DOM_VK_WIN_ICO_HELP` `DOM_VK_WIN_ICO_00` `DOM_VK_PROCESSKEY` `DOM_VK_WIN_ICO_CLEAR` `DOM_VK_WIN_OEM_RESET` `DOM_VK_WIN_OEM_JUMP` `DOM_VK_WIN_OEM_PA1` `DOM_VK_WIN_OEM_PA2` `DOM_VK_WIN_OEM_PA3` `DOM_VK_WIN_OEM_WSCTRL` `DOM_VK_WIN_OEM_CUSEL` `DOM_VK_WIN_OEM_ATTN` `DOM_VK_WIN_OEM_FINISH` `DOM_VK_WIN_OEM_COPY` `DOM_VK_WIN_OEM_AUTO` `DOM_VK_WIN_OEM_ENLW` `DOM_VK_WIN_OEM_BACKTAB` `DOM_VK_ATTN` `DOM_VK_CRSEL` `DOM_VK_EXSEL` `DOM_VK_EREOF` `DOM_VK_PLAY` `DOM_VK_ZOOM` `DOM_VK_PA1` `DOM_VK_WIN_OEM_CLEAR`
- **MediaStreamTrack**：原型删：`stats` `contentHint` `oncapturehandlechange` `getCaptureHandle`
- **Navigator**：原型补：`mozGetUserMedia` `taintEnabled` `oscpu` `buildID` `globalPrivacyControl`；原型删：`scheduling` `webkitTemporaryStorage` `webkitPersistentStorage` `windowControlsOverlay` `connection` `vibrate` `cpuPerformance` `deprecatedRunAdAuctionEnforcesKAnonymity` `protectedAudience` `bluetooth` `keyboard` `managed` `virtualKeyboard` `deviceMemory` `userAgentData` `gpu` `ink` `devicePosture` `hid` `presentation` `usb` `xr` `storageBuckets` `adAuctionComponents` `runAdAuction` `canLoadAdAuctionFencedFrame` `canShare` `share` `clearAppBadge` `getBattery` `getUserMedia` `setAppBadge` `webkitGetUserMedia` `clearOriginJoinedAdInterestGroups` `createAuctionNonce` `joinAdInterestGroup` `leaveAdInterestGroup` `updateAdInterestGroups` `deprecatedReplaceInURN` `deprecatedURNToURL` `getInstalledRelatedApps` `getInterestGroupAdAuctionData` `unregisterProtocolHandler`；原型改：`getAutoplayPolicy(mwc1→mewc1)`
- **VTTCue**：原型补：`region` `lineAlign` `positionAlign`
- **NavigateEvent**：原型删：`deferPageSwap`
- **HTMLFrameSetElement**：原型补：`onpagereveal` `onpageswap`；原型删：`onblur` `onerror` `onfocus` `onload` `onresize` `onscroll`
- **HTMLFormControlsCollection**：原型补：`@@iterator`
- **BarProp**：原型改：`visible(gec→aec)`
- **MIDIOutputMap**：原型补：`@@iterator`
- **GamepadHapticActuator**：原型补：`pulse`；原型删：`effects` `playEffect` `reset`
- **WebGLProgram**：父接口：`WebGLObject` → `Object`
- **DeviceMotionEvent**：原型补：`initDeviceMotionEvent`；静态删：`requestPermission`
- **WebTransportDatagramDuplexStream**：原型补：`createWritable`；原型删：`incomingHighWaterMark` `outgoingHighWaterMark`
- **Selection**：原型补：`caretBidiLevel`；原型删：`baseNode` `baseOffset` `extentNode` `extentOffset`
- **WebGLVertexArrayObject**：父接口：`WebGLObject` → `Object`
- **RTCSessionDescription**：原型改：`constructor(mwc0→mwc1)`；构造器 length：0 → 1
- **ClipboardItem**：原型改：`presentationStyle(gc→gec)`
- **HTMLCanvasElement**：原型补：`mozOpaque` `mozPrintCallback`
- **SVGFEImageElement**：原型补：`crossOrigin` `fetchPriority` `referrerPolicy`
- **IntersectionObserverEntry**：原型删：`isVisible`
- **ImageData**：原型删：`colorSpace` `pixelFormat`
- **RTCEncodedVideoFrame**：原型删：`toString`
- **HTMLImageElement**：原型删：`browsingTopics` `attributionSrc`
- **Image**：原型删：`browsingTopics` `attributionSrc`
- **WebGLBuffer**：父接口：`WebGLObject` → `Object`
- **Notification**：原型补：`navigate`；原型删：`badge` `vibrate` `timestamp` `renotify` `image`；静态改：`maxActions(ve=2→gec)`
- **SVGPoint**：原型改：`matrixTransform(mewc1→mewc0)`
- **HTMLIFrameElement**：原型删：`csp` `featurePolicy` `credentialless` `allowPaymentRequest` `privateToken` `browsingTopics` `adAuctionHeaders`
- **HighlightRegistry**：原型改：`@@iterator(mewc0→mwc0)`
- **AudioParam**：原型删：`automationRate` `cancelAndHoldAtTime`
- **Sanitizer**：原型补：`setJavascriptURLs`；原型删：`allowProcessingInstruction` `removeProcessingInstruction`
- **IDBVersionChangeEvent**：原型删：`dataLoss` `dataLossMessage`
- **IDBTransaction**：原型删：`addEventListener` `removeEventListener` `dispatchEvent`
- **WebGLRenderbuffer**：父接口：`WebGLObject` → `Object`
- **ReadableStream**：静态补：`from`
- **CanvasRenderingContext2D**：原型删：`imageSmoothingQuality`；原型改：`createConicGradient(mewc1→mewc3)` `createImageData(mewc2→mewc1)`
- **HTMLFormElement**：原型补：`@@iterator`；原型改：`requestSubmit(mewc1→mewc0)`
- **RTCRtpSender**：原型删：`rtcpTransport` `createEncodedStreams`
- **RTCDataChannel**：原型删：`reliable`；原型改：`binaryType(gec→aec)`
- **WebGLTransformFeedback**：父接口：`WebGLObject` → `Object`
- **SVGTransformList**：原型改：`createSVGTransformFromMatrix(mewc1→mewc0)`
- **SubtleCrypto**：原型删：`decapsulateBits` `decapsulateKey` `encapsulateBits` `encapsulateKey` `getPublicKey`；静态删：`supports`
- **RTCPeerConnection**：原型补：`setIdentityProvider` `getIdentityAssertion` `peerIdentity` `idpLoginUrl` `onaddtrack`；原型删：`onremovestream` `createDTMFSender` `removeStream`；原型改：`setRemoteDescription(mewc0→mewc1)` `addIceCandidate(mewc1→mewc0)` `setConfiguration(mewc1→mewc0)`
- **WebTransport**：原型补：`getStats` `exportKeyingMaterial` `createSendGroup` `reliability` `congestionControl` `anticipatedConcurrentIncomingUnidirectionalStreams` `anticipatedConcurrentIncomingBidirectionalStreams` `responseHeaders` `draining`；静态补：`supportsReliableOnly`
- **FormDataEvent**：原型改：`constructor(mwc2→mwc1)`；构造器 length：2 → 1
- **OffscreenCanvas**：原型补：`toBlob`
- **PushSubscriptionOptions**：原型删：`userVisibleOnly`
- **FileSystemDirectoryHandle**：原型删：`move`
- **TrustedTypePolicyFactory**：原型删：`getTypeMapping`
- **BaseAudioContext**：原型补：`resume`；原型删：`renderQuantumSize`
- **OfflineAudioContext**：原型删：`resume` `suspend`
- **HTMLBodyElement**：原型补：`onpagereveal` `onpageswap`；原型删：`onblur` `onerror` `onfocus` `onload` `onresize` `onscroll`
- **ServiceWorkerRegistration**：原型删：`paymentManager` `backgroundFetch` `periodicSync` `sync`
- **AudioContext**：原型补：`createMediaStreamTrackSource`；原型删：`onerror` `resume` `playbackStats` `sinkId` `onsinkchange` `setSinkId`
- **ShadowRoot**：原型补：`mozFullScreenElement`；原型删：`getElementsByTagName` `getElementsByTagNameNS` `getElementsByClassName` `getElementsByName` `getSelection` `referenceTarget`；原型改：`getElementById(mwc1→mewc1)`
- **SpeechRecognitionEvent**：原型补：`interpretation` `emma`；原型改：`constructor(mwc1→mwc2)`；构造器 length：1 → 2
- **RTCIceCandidate**：原型删：`relayProtocol` `url`
- **SpeechRecognition**：原型删：`quality`
- **WebGLSync**：父接口：`WebGLObject` → `Object`
- **CSSMediaRule**：原型删：`matches`
- **IDBRequest**：原型删：`addEventListener` `removeEventListener` `dispatchEvent`
- **RTCIceTransport**：原型删：`getLocalCandidates` `getLocalParameters` `getRemoteCandidates` `getRemoteParameters`
- **Request**：原型删：`isHistoryNavigation` `targetAddressSpace` `isReloadNavigation` `textStream`
- **Gamepad**：原型补：`hand` `pose` `hapticActuators`；原型删：`vibrationActuator`
- **CSSPageDescriptors**：原型补：`marginBlock` `margin-block` `marginInline` `margin-inline` `paddingBlock` `padding-block` `paddingInline` `padding-inline` `@@iterator`；原型删：`length` `cssText` `setProperty` `getPropertyValue` `removeProperty` `getPropertyPriority` `item` `marks` `bleed`
- **Blob**：原型删：`textStream`
- **Range**：原型删：`expand`；父接口：`NodeRange` → `AbstractRange`
- **HTMLAreaElement**：原型补：`hreflang` `type`；原型删：`interestForElement` `attributionSrc`
- **AudioBuffer**：原型补：`copyFromChannel` `copyToChannel`
- **VideoFrame**：原型删：`rotation` `flip` `metadata`
- **IDBObjectStore**：原型补：`mozGetAll`；原型改：`name(gec→aec)`
- **WebGLTexture**：父接口：`WebGLObject` → `Object`
- **AudioProcessingEvent**：原型改：`constructor(mwc2→mwc0)`；构造器 length：2 → 0
- **WebGLQuery**：父接口：`WebGLObject` → `Object`
- **DataTransferItemList**：原型删：`item`
- **CSSFontFeatureValuesRule**：原型补：`valueText`；原型删：`annotation` `ornaments` `stylistic` `swash` `characterVariant` `styleset`
- **RTCEncodedAudioFrame**：原型删：`toString`
- **DataTransfer**：原型补：`addElement` `mozCursor` `mozUserCancelled` `mozSourceNode`；原型改：`clearData(mewc1→mewc0)`
- **TransitionEvent**：原型删：`pseudoTarget`
- **ScreenOrientation**：原型删：`addEventListener` `removeEventListener` `dispatchEvent`
- **MediaRecorder**：原型删：`audioBitrateMode`
- **CSSStyleRule**：原型删：`cssRules` `deleteRule` `insertRule`；父接口：`CSSRule` → `CSSGroupingRule`
- **SVGSVGElement**：原型删：`checkEnclosure` `checkIntersection` `getEnclosureList` `getIntersectionList`；原型改：`createSVGTransformFromMatrix(mewc1→mewc0)`
- **IDBKeyRange**：静态改：`lowerBound(mewc2→mewc1)` `upperBound(mewc2→mewc1)` `bound(mewc4→mewc2)`
- **HTMLTableElement**：原型改：`insertRow(mewc1→mewc0)`
- **ImageBitmapRenderingContext**：原型补：`transferImageBitmap`
- **SVGMarkerElement**：原型补：`SVG_MARKER_ORIENT_AUTO_START_REVERSE`；静态补：`SVG_MARKER_ORIENT_AUTO_START_REVERSE`
- **DOMException**：原型补：`result` `filename` `lineNumber` `columnNumber` `data` `stack`
- **RTCError**：原型删：`httpRequestStatusCode`
- **CSSCounterStyleRule**：原型改：`name(gec→aec)`
- **SVGSymbolElement**：原型补：`requiredExtensions` `systemLanguage`
- **DeviceOrientationEvent**：原型补：`initDeviceOrientationEvent`；静态删：`requestPermission`
- **WebGLShader**：父接口：`WebGLObject` → `Object`
- **Clipboard**：原型删：`onclipboardchange`
- **SVGFECompositeElement**：原型补：`SVG_FECOMPOSITE_OPERATOR_LIGHTER`；静态补：`SVG_FECOMPOSITE_OPERATOR_LIGHTER`
- **Credential**：静态删：`isConditionalMediationAvailable`
- **StaticRange**：父接口：`NodeRange` → `AbstractRange`
- **TrustedHTML**：原型删：`valueOf`；原型改：`@@toStringTag(vwc→vc)`
- **WebGLRenderingContext**：原型常量值不同 249 个（取值见 JSON）；原型删：`drawingBufferFormat` `RGB8` `RGBA8` `drawingBufferStorage` `makeXRCompatible`；静态常量值不同 249 个（取值见 JSON）；静态删：`RGB8` `RGBA8`
- **Highlight**：原型改：`add(mewc0→mewc1)`
- **IntersectionObserver**：原型删：`delay` `trackVisibility`；原型改：`takeRecords(mwc0→mewc0)`
- **MediaMetadata**：原型删：`chapterInfo`
- **WebGLSampler**：父接口：`WebGLObject` → `Object`
- **RTCRtpReceiver**：原型删：`rtcpTransport` `playoutDelayHint` `createEncodedStreams`
- **MediaSource**：静态删：`canConstructInDedicatedWorker`
- **DragEvent**：原型补：`initDragEvent`
- **WheelEvent**：原型删：`momentum`
- **WebGLFramebuffer**：父接口：`WebGLObject` → `Object`
- **PublicKeyCredential**：静态删：`signalAllAcceptedCredentials` `signalCurrentUserDetails` `signalUnknownCredential`
- **HTMLTextAreaElement**：原型删：`createValueRange`
- **MediaDevices**：原型补：`selectAudioOutput`；原型删：`setCaptureHandleConfig`；原型改：`getUserMedia(mewc1→mewc0)`
- **ViewTransition**：原型删：`transitionRoot` `waitUntil`
- **SpeechRecognitionErrorEvent**：原型改：`constructor(mwc1→mwc2)`；构造器 length：1 → 2
- **PerformanceResourceTiming**：原型删：`contentEncoding` `workerRouterEvaluationStart` `workerCacheLookupStart` `workerMatchedSourceType` `workerFinalSourceType`
- **PerformanceNavigationTiming**：原型删：`confidence` `criticalCHRestart` `activationStart` `notRestoredReasons`
- **ElementInternals**：原型补：`ariaOwnsElements`；原型删：`ariaActionsElements`；原型改：`setValidity(mewc1→mewc0)`
- **ProcessingInstruction**：原型删：`getAttribute` `getAttributeNames` `hasAttribute` `hasAttributes` `removeAttribute` `setAttribute` `toggleAttribute`
- **HTMLDialogElement**：原型改：`close(mewc1→mewc0)`
- **OffscreenCanvasRenderingContext2D**：原型补：`commit`；原型删：`imageSmoothingQuality` `getContextAttributes`；原型改：`createConicGradient(mewc1→mewc3)` `createImageData(mewc2→mewc1)`
- **File**：原型删：`lastModifiedDate`
- **SVGMaskElement**：原型补：`SVG_MASKTYPE_LUMINANCE` `SVG_MASKTYPE_ALPHA`；原型删：`requiredExtensions` `systemLanguage`；静态补：`SVG_MASKTYPE_LUMINANCE` `SVG_MASKTYPE_ALPHA`
- **SVGScriptElement**：原型补：`defer` `crossOrigin` `referrerPolicy`；原型改：`fetchPriority(ac→aec)`
- **MediaKeys**：原型补：`keySystem`
- **SVGPatternElement**：原型删：`requiredExtensions` `systemLanguage`
- **FileSystemDirectoryEntry**：原型补：`getFile` `getDirectory`
- **MathMLElement**：原型补：`ondragexit` `onmozfullscreenchange` `onmozfullscreenerror`；原型删：`onmousewheel` `onbeforexrselect` `onscrollsnapchange` `onscrollsnapchanging` `focusGroup` `focusGroupStart` `ontouchstart` `ontouchend` `ontouchmove` `ontouchcancel` `onstorage`
- **HTMLVideoElement**：原型补：`mozParsedFrames` `mozDecodedFrames` `mozPresentedFrames` `mozPaintedFrames` `mozFrameDelay` `mozHasAudio`；原型删：`webkitDecodedFrameCount` `webkitDroppedFrameCount` `playsInline`
- **DataTransferItem**：原型删：`getAsFileSystemHandle`
- **WebSocket**：原型改：`@@toStringTag(gc→vc)`

## Dedicated Worker

统计：共有接口 154 个，其中 57 个成员不同；要补成员 79、要删 66、类型或描述符不同 34（另有常量值不同 1404）；原型成员顺序不同的接口 113 个。

### 要新增的接口（94）

`InternalError` `AudioData` `AudioDecoder` `AudioEncoder` `CSSStyleValue` `CSSImageValue` `CSSKeywordValue` `CSSNumericValue` `CSSMathValue` `CSSMathClamp` `CSSMathInvert` `CSSMathMax` `CSSMathMin` `CSSMathNegate` `CSSMathProduct` `CSSMathSum` `CSSTransformComponent` `CSSMatrixComponent` `CSSNumericArray` `CSSPerspective` `CSSRotate` `CSSScale` `CSSSkew` `CSSSkewX` `CSSSkewY` `CSSTransformValue` `CSSTranslate` `CSSUnitValue` `CSSUnparsedValue` `CSSVariableReferenceValue` `DOMMatrixReadOnly` `DOMMatrix` `DOMPointReadOnly` `DOMPoint` `DOMQuad` `Directory` `EncodedAudioChunk` `FontFace` `FontFaceSet` `FontFaceSetLoadEvent` `IDBRecord` `ImageBitmapRenderingContext` `ImageDecoder` `ImageTrack` `ImageTrackList` `Lock` `LockManager` `NavigationPreloadManager` `PerformanceEntry` `PerformanceMark` `PerformanceMeasure` `PerformanceObserver` `PerformanceObserverEntryList` `PerformanceResourceTiming` `PerformanceServerTiming` `PermissionStatus` `Permissions` `PushManager` `PushSubscription` `PushSubscriptionOptions` `RTCDataChannel` `RTCEncodedAudioFrame` `RTCEncodedVideoFrame` `RTCError` `RTCErrorEvent` `RTCRtpScriptTransformer` `RTCTransformEvent` `ReportBody` `ReportingObserver` `Scheduler` `Serial` `SerialPort` `ServiceWorker` `ServiceWorkerContainer` `ServiceWorkerRegistration` `StylePropertyMapReadOnly` `TaskController` `TaskPriorityChangeEvent` `TaskSignal` `TrustedTypePolicy` `TrustedTypePolicyFactory` `URLPattern` `VideoColorSpace` `VideoDecoder` `VideoEncoder` `VideoFrame` `WebTransport` `WebTransportBidirectionalStream` `WebTransportDatagramDuplexStream` `WebTransportDatagramsWritable` `WebTransportError` `WebTransportReceiveStream` `WebTransportSendGroup` `WebTransportSendStream`

### 要新增的其他全局（1）

`onrtctransform`

### 不该出现的接口（7）

`SecurityPolicyViolationEvent` `QuotaExceededError` `NavigatorUAData` `StorageEstimate` `StorageBucketManager` `StorageBucket` `WebGLObject`

### 不该出现的其他全局（22）

（`huaibao` 按用户决定保留，不隐藏。）

`self` `crossOriginIsolated` `isSecureContext` `caches` `performance` `trustedTypes` `createImageBitmap` `navigator` `indexedDB` `btoa` `atob` `location` `onerror` `onoffline` `ononline` `onunhandledrejection` `onrejectionhandled` `setTimeout` `clearTimeout` `setInterval` `clearInterval` `queueMicrotask`

### 全局描述符不同（4）

`postMessage(mwc1→mewc1)` `requestAnimationFrame(mwc1→mewc1)` `cancelAnimationFrame(mwc1→mewc1)` `name(vewc→aec)`

### 共有接口的成员差异

- **EventTarget**：原型删：`when`
- **WorkerGlobalScope**：原型补：`dump` `reportError` `btoa` `atob` `setTimeout` `clearTimeout` `setInterval` `clearInterval` `queueMicrotask` `createImageBitmap` `self` `location` `navigator` `onerror` `onlanguagechange` `onoffline` `ononline` `onrejectionhandled` `onunhandledrejection` `performance` `fonts` `crossOriginIsolated` `isSecureContext` `indexedDB` `caches` `scheduler` `trustedTypes`
- **DedicatedWorkerGlobalScope**：原型删：`TEMPORARY` `PERSISTENT`；静态删：`TEMPORARY` `PERSISTENT`
- **AbortController**：原型改：`abort(mewc1→mewc0)`
- **Blob**：原型删：`textStream`
- **Event**：原型补：`originalTarget` `explicitOriginalTarget` `ALT_MASK` `CONTROL_MASK` `SHIFT_MASK` `META_MASK`；静态补：`ALT_MASK` `CONTROL_MASK` `SHIFT_MASK` `META_MASK`
- **Error**：原型补：`stack`；静态改：`stackTraceLimit(vewc=10→vewc=128)`
- **DOMException**：原型补：`result` `filename` `lineNumber` `columnNumber` `stack`
- **File**：原型删：`lastModifiedDate`
- **FileSystemHandle**：原型补：`move`；原型删：`queryPermission` `remove` `requestPermission` `getUniqueId`
- **FileSystemDirectoryHandle**：原型删：`move`
- **FileSystemFileHandle**：原型删：`move`
- **FileSystemSyncAccessHandle**：原型删：`mode`
- **FileSystemWritableFileStream**：原型删：`mode`
- **IDBDatabase**：原型删：`addEventListener` `removeEventListener` `dispatchEvent`
- **IDBIndex**：原型补：`mozGetAll` `mozGetAllKeys`；原型改：`name(gec→aec)`
- **IDBKeyRange**：静态改：`lowerBound(mewc2→mewc1)` `upperBound(mewc2→mewc1)` `bound(mewc4→mewc2)`
- **IDBObjectStore**：原型补：`mozGetAll`；原型改：`name(gec→aec)`
- **IDBRequest**：原型删：`addEventListener` `removeEventListener` `dispatchEvent`
- **IDBTransaction**：原型删：`addEventListener` `removeEventListener` `dispatchEvent`
- **IDBVersionChangeEvent**：原型删：`dataLoss` `dataLossMessage`
- **ImageData**：原型删：`colorSpace` `pixelFormat`
- **MessageEvent**：原型删：`userActivation`
- **MessagePort**：原型删：`onclose`
- **Notification**：原型补：`navigate`；原型删：`badge` `vibrate` `timestamp` `renotify` `image`；静态删：`requestPermission`；静态改：`maxActions(ve=2→gec)`
- **OffscreenCanvas**：原型补：`toBlob`
- **OffscreenCanvasRenderingContext2D**：原型补：`commit`；原型删：`imageSmoothingQuality` `getContextAttributes`；原型改：`createConicGradient(mewc1→mewc3)` `createImageData(mewc2→mewc1)`
- **Performance**：原型补：`toJSON` `getEntries` `getEntriesByType` `getEntriesByName` `clearResourceTimings` `setResourceTimingBufferSize` `mark` `clearMarks` `measure` `clearMeasures` `onresourcetimingbufferfull`
- **ReadableStream**：静态补：`from`
- **Request**：原型删：`isHistoryNavigation` `targetAddressSpace` `isReloadNavigation` `textStream`
- **Response**：原型删：`textStream`
- **SubtleCrypto**：原型删：`decapsulateBits` `decapsulateKey` `encapsulateBits` `encapsulateKey` `getPublicKey`；静态删：`supports`
- **TextMetrics**：原型补：`emHeightAscent` `emHeightDescent`
- **TrustedHTML**：原型删：`valueOf`；原型改：`@@toStringTag(vwc→vc)`
- **TrustedScript**：原型删：`valueOf`；原型改：`@@toStringTag(vwc→vc)`
- **TrustedScriptURL**：原型删：`valueOf`；原型改：`@@toStringTag(vwc→vc)`
- **WebGL2RenderingContext**：原型常量值不同 453 个（取值见 JSON）；原型删：`drawingBufferFormat` `drawingBufferStorage` `makeXRCompatible`；静态常量值不同 453 个（取值见 JSON）
- **WebGLBuffer**：父接口：`WebGLObject` → `Object`
- **WebGLFramebuffer**：父接口：`WebGLObject` → `Object`
- **WebGLProgram**：父接口：`WebGLObject` → `Object`
- **WebGLQuery**：父接口：`WebGLObject` → `Object`
- **WebGLRenderbuffer**：父接口：`WebGLObject` → `Object`
- **WebGLRenderingContext**：原型常量值不同 249 个（取值见 JSON）；原型删：`drawingBufferFormat` `RGB8` `RGBA8` `drawingBufferStorage` `makeXRCompatible`；静态常量值不同 249 个（取值见 JSON）；静态删：`RGB8` `RGBA8`
- **WebGLSampler**：父接口：`WebGLObject` → `Object`
- **WebGLShader**：父接口：`WebGLObject` → `Object`
- **WebGLSync**：父接口：`WebGLObject` → `Object`
- **WebGLTexture**：父接口：`WebGLObject` → `Object`
- **WebGLTransformFeedback**：父接口：`WebGLObject` → `Object`
- **WebGLVertexArrayObject**：父接口：`WebGLObject` → `Object`
- **WebSocket**：原型改：`@@toStringTag(gc→vc)`
- **Worker**：原型补：`onmessageerror`
- **WorkerLocation**：原型改：`@@toStringTag(vwc→vc)`
- **WorkerNavigator**：原型补：`permissions` `serial` `globalPrivacyControl` `locks`；原型删：`deviceMemory` `connection` `userAgentData` `storageBuckets`
- **XMLHttpRequest**：原型补：`mozAnon` `mozSystem`
- **RegExp**：静态改：`input(ac→ae)` `lastMatch(ac→ge)` `lastParen(ac→ge)` `leftContext(ac→ge)` `rightContext(ac→ge)` `$1(ac→ge)` `$2(ac→ge)` `$3(ac→ge)` `$4(ac→ge)` `$5(ac→ge)` `$6(ac→ge)` `$7(ac→ge)` `$8(ac→ge)` `$9(ac→ge)` `$_(ac→a)` `$&(ac→g)` `$+(ac→g)` `$`(ac→g)` `$'(ac→g)`
- **Promise**：静态补：`allKeyed` `allSettledKeyed`
- **Iterator**：原型补：`includes` `join` `chunks` `windows`；静态补：`zip` `zipKeyed`

## CSS

- 计算样式属性：要补 17 个 `font-optical-sizing` `font-synthesis-position` `font-variation-settings` `font-width` `ime-mode` `mask-position-x` `mask-position-y` `-moz-box-align` `-moz-box-direction` `-moz-box-flex` `-moz-box-ordinal-group` `-moz-box-orient` `-moz-box-pack` `-moz-float-edge` `-moz-force-broken-image-icon` `-moz-orient` `-moz-text-size-adjust`；不该有 23 个 `bookmark-level` `bookmark-state` `corner-bottom-left-shape` `corner-bottom-right-shape` `corner-end-end-shape` `corner-end-start-shape` `corner-start-end-shape` `corner-start-start-shape` `corner-top-left-shape` `corner-top-right-shape` `font-stretch` `initial-letter` `link-parameters` `mask-position` `orphans` `reading-flow` `reading-order` `text-decoration-fill` `text-decoration-skip-spaces` `text-decoration-stroke` `text-size-adjust` `widows` `-webkit-line-clamp`
- `style` 对象可枚举名：Firefox 1191 个，Moli 750 个，完整列表见 JSON 的 `cssStyle`。
