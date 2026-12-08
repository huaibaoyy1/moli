(() => {
  const rows = [];
  /** 记录实例与继承属性描述符；参数为名称及工厂，返回空；工厂异常作为证据记录，不修改页面原型。 */
  function sample(name, factory) {
    try {
      const value = factory();
      if (value == null) { rows.push({ name, unavailable: true }); return; }
      const own = Object.getOwnPropertyNames(value).map(key => {
        const d = Object.getOwnPropertyDescriptor(value, key);
        if (!d) return { key, descriptorMissing: true, ancestors: [] };
        const ancestors = [];
        for (let p = Object.getPrototypeOf(value), depth = 1; p && depth < 12; p = Object.getPrototypeOf(p), depth++) {
          if (Object.hasOwn(p, key)) ancestors.push({ depth, tag: p[Symbol.toStringTag] || p.constructor?.name || '', accessor: !!Object.getOwnPropertyDescriptor(p, key)?.get });
        }
        return { key, enumerable: d.enumerable, configurable: d.configurable, accessor: typeof d.get === 'function', setter: typeof d.set === 'function', writable: d.writable ?? null, type: 'value' in d ? typeof d.value : 'getter', ancestors };
      });
      rows.push({ name, tag: Object.prototype.toString.call(value), keys: Object.keys(value), own });
    } catch (error) { rows.push({ name, error: error.name + ': ' + error.message }); }
  }
  let audio;
  const audioContext = () => audio ||= new OfflineAudioContext(1, 128, 44100);
  const svg = () => document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  let parsed;
  const parsedDocument = () => parsed ||= new DOMParser().parseFromString('<!doctype html><p id="x">fixture</p>', 'text/html');
  let shadow;
  const shadowRoot = () => shadow ||= document.createElement('div').attachShadow({ mode: 'open' });
  const factories = {
    navigator: () => navigator, screen: () => screen, screenOrientation: () => screen.orientation,
    performance: () => performance, performanceTiming: () => performance.timing, performanceNavigation: () => performance.navigation, performanceMemory: () => performance.memory,
    location: () => location, history: () => history, documentImplementation: () => document.implementation, documentTimeline: () => document.timeline,
    documentFeaturePolicy: () => document.featurePolicy, documentFonts: () => document.fonts,
    navigatorPermissions: () => navigator.permissions, navigatorConnection: () => navigator.connection, navigatorMediaCapabilities: () => navigator.mediaCapabilities,
    navigatorPlugins: () => navigator.plugins, navigatorMimeTypes: () => navigator.mimeTypes, navigatorStorage: () => navigator.storage,
    crypto: () => crypto, subtleCrypto: () => crypto.subtle,
    DOMRect: () => new DOMRect(1, 2, 3, 4), DOMRectReadOnly: () => new DOMRectReadOnly(1, 2, 3, 4), DOMPoint: () => new DOMPoint(1, 2), DOMPointReadOnly: () => new DOMPointReadOnly(1, 2), DOMMatrix: () => new DOMMatrix(),
    URL: () => new URL('https://example.test/a'), URLSearchParams: () => new URLSearchParams('a=b'), Headers: () => new Headers(), Request: () => new Request('https://example.test/a'), Response: () => new Response('ok'),
    Blob: () => new Blob(['x']), File: () => new File(['x'], 'x.txt'), TextEncoder: () => new TextEncoder(), TextDecoder: () => new TextDecoder(),
    AbortController: () => new AbortController(), AbortSignal: () => new AbortController().signal, EventTarget: () => new EventTarget(),
    DOMParser: () => new DOMParser(), XMLSerializer: () => new XMLSerializer(), Range: () => document.createRange(), DOMTokenList: () => document.createElement('div').classList,
    CSSStyleDeclaration: () => document.createElement('div').style, NamedNodeMap: () => document.createElement('div').attributes,
    canvas2d: () => document.createElement('canvas').getContext('2d'), CanvasGradient: () => document.createElement('canvas').getContext('2d').createLinearGradient(0, 0, 1, 1), ImageData: () => new ImageData(1, 1),
    WebGLRenderingContext: () => document.createElement('canvas').getContext('webgl'), WebGL2RenderingContext: () => document.createElement('canvas').getContext('webgl2'),
    MutationObserver: () => new MutationObserver(() => {}), ResizeObserver: () => new ResizeObserver(() => {}), IntersectionObserver: () => new IntersectionObserver(() => {}), PerformanceObserver: () => new PerformanceObserver(() => {}),
    XMLHttpRequest: () => new XMLHttpRequest(), XMLHttpRequestUpload: () => new XMLHttpRequest().upload, MediaQueryList: () => matchMedia('(min-width: 1px)'),
    Animation: () => new Animation(), KeyframeEffect: () => new KeyframeEffect(null, []), DocumentFragment: () => document.createDocumentFragment(), ShadowRoot: shadowRoot,
    FileReader: () => new FileReader(), FileSystem: () => document.createElement('input').webkitEntries?.[0]?.filesystem,
    SVGMatrix: () => svg().createSVGMatrix(), SVGTransform: () => svg().createSVGTransform(), SVGLength: () => svg().createSVGLength(), SVGNumber: () => svg().createSVGNumber(), SVGLengthList: () => document.createElementNS('http://www.w3.org/2000/svg', 'text').x.baseVal, SVGTransformList: () => document.createElementNS('http://www.w3.org/2000/svg', 'g').transform.baseVal,
    OfflineAudioContext: audioContext, AudioDestinationNode: () => audioContext().destination, AudioListener: () => audioContext().listener, GainNode: () => audioContext().createGain(), OscillatorNode: () => audioContext().createOscillator(), AudioBufferSourceNode: () => audioContext().createBufferSource(), BiquadFilterNode: () => audioContext().createBiquadFilter(), DynamicsCompressorNode: () => audioContext().createDynamicsCompressor(), AnalyserNode: () => audioContext().createAnalyser(), AudioParam: () => audioContext().createGain().gain,
    Navigation: () => navigation, NavigationHistoryEntry: () => navigation.currentEntry,
    TrustedTypePolicyFactory: () => globalThis.trustedTypes, Attr: () => document.createAttribute('x'), NodeIterator: () => document.createNodeIterator(document),
    DeprecatedStorageQuota: () => navigator.webkitTemporaryStorage, DeprecatedPersistentStorageQuota: () => navigator.webkitPersistentStorage, DeprecatedStorageInfo: () => globalThis.webkitStorageInfo,
    Document: () => document, HTMLBodyElement: () => document.body, HTMLDivElement: () => document.createElement('div'), HTMLInputElement: () => document.createElement('input'), HTMLCanvasElement: () => document.createElement('canvas'), HTMLImageElement: () => new Image(), HTMLAudioElement: () => new Audio(), HTMLVideoElement: () => document.createElement('video'), HTMLIFrameElement: () => document.createElement('iframe'), HTMLFormElement: () => document.createElement('form'), HTMLSelectElement: () => document.createElement('select'), HTMLOptionElement: () => new Option('x'), HTMLScriptElement: () => document.createElement('script'),
    Text: () => document.createTextNode('x'), Comment: () => document.createComment('x'), DocumentType: () => document.implementation.createDocumentType('html', '', ''), TreeWalker: () => document.createTreeWalker(document),
    parsedDocument, parsedImplementation: () => parsedDocument().implementation, parsedAttr: () => parsedDocument().getElementById('x').getAttributeNode('id'), parsedNodeIterator: () => parsedDocument().createNodeIterator(parsedDocument()), parsedElement: () => parsedDocument().getElementById('x'),
    SVGSVGElement: svg, SVGAnimatedLength: () => svg().width, SVGAnimatedTransformList: () => document.createElementNS('http://www.w3.org/2000/svg', 'g').transform,
    CSSStyleSheet: () => new CSSStyleSheet(), VTTCue: () => new VTTCue(0, 1, 'x'), MediaSource: () => new MediaSource(), MediaStream: () => new MediaStream(), DataTransfer: () => new DataTransfer(), DataTransferItemList: () => new DataTransfer().items,
    WebSocket: () => { const socket = new WebSocket(location.origin.replace(/^http/, 'ws') + '/ownership-ws'); socket.onerror = () => {}; socket.close(); return socket; },
    documentStyleSheets: () => document.styleSheets, parsedStyleSheets: () => parsedDocument().styleSheets, shadowStyleSheets: () => shadowRoot().styleSheets,
    DocumentAfterCaches: () => document, parsedDocumentAfterCaches: parsedDocument, ShadowRootAfterCaches: shadowRoot
  };
  for (const [name, factory] of Object.entries(factories)) sample(name, factory);
  return { userAgent: navigator.userAgent, realm: 'Window ' + location.href, collectedAt: new Date().toISOString(), rows };
})()
