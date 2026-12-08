/**
 * 核对事件实例与原型的归属，供 Codex 浏览器和被测 Moli 使用同一探针。
 * @returns {Promise<object>} 可 JSON 序列化的事件与 FileReader 样本、失败项和未支持接口。
 * @throws {Error} 仅非预期的探针执行错误；接口构造失败单独记录，不能当作通过。
 */
(async () => {
  const failures = [], samples = [], unsupported = [];
  const target = document.createElement("div"), payload = { marker: 17 };
  const init = {
    Event: { bubbles: true, cancelable: true, composed: true }, UIEvent: { detail: 7, view: window },
    MouseEvent: { clientX: 21, clientY: 34, movementX: 3, bubbles: true }, KeyboardEvent: { key: "a", code: "KeyA" },
    CustomEvent: { detail: payload }, InputEvent: { data: "a", inputType: "insertText", isComposing: true },
    MessageEvent: { data: payload, origin: "https://example.test" }, ErrorEvent: { message: "sample", error: payload },
    PromiseRejectionEvent: { promise: Promise.resolve(1), reason: payload }, PopStateEvent: { state: payload },
    HashChangeEvent: { oldURL: "https://example.test/a", newURL: "https://example.test/b" },
    PageTransitionEvent: { persisted: true }, StorageEvent: { key: "key", oldValue: "old", newValue: "new" },
    ProgressEvent: { lengthComputable: true, loaded: 7, total: 11 }, CloseEvent: { code: 1000, reason: "done", wasClean: true },
    SubmitEvent: { submitter: target }, FormDataEvent: { formData: new FormData() }, CommandEvent: { command: "run", source: target },
    InterestEvent: { source: target }, ToggleEvent: { oldState: "closed", newState: "open", source: target },
    CapturedMouseEvent: { surfaceX: 23, surfaceY: 29 }, FontFaceSetLoadEvent: { fontfaces: [] },
    AnimationEvent: { animationName: "fade", elapsedTime: 1.5 }, TransitionEvent: { propertyName: "opacity", elapsedTime: 2.5 },
    WebGLContextEvent: { statusMessage: "sample" }, BlobEvent: { data: new Blob(["x"]), timecode: 3 },
    MediaQueryListEvent: { media: "screen", matches: true }, IDBVersionChangeEvent: { oldVersion: 2, newVersion: 3 },
    DeviceOrientationEvent: { alpha: 12, beta: 23, gamma: 34 }, DeviceMotionEvent: { interval: 100, acceleration: { x: 1, y: 2, z: 3 } },
    ToolActivatedEvent: { toolName: "sample" }, ToolCancelEvent: { toolName: "sample" }
  };
  const fields = {
    Event: { type: "probe", bubbles: true, cancelable: true, composed: true }, UIEvent: { detail: 7, view: window },
    MouseEvent: { clientX: 21, clientY: 34, movementX: 3 }, KeyboardEvent: { key: "a", code: "KeyA" },
    CustomEvent: { detail: payload }, InputEvent: { data: "a", inputType: "insertText", isComposing: true },
    MessageEvent: { data: payload, origin: "https://example.test" }, ErrorEvent: { message: "sample", error: payload },
    PromiseRejectionEvent: { reason: payload }, PopStateEvent: { state: payload },
    HashChangeEvent: init.HashChangeEvent, PageTransitionEvent: init.PageTransitionEvent,
    StorageEvent: init.StorageEvent, ProgressEvent: init.ProgressEvent, CloseEvent: init.CloseEvent,
    SubmitEvent: { submitter: target }, CommandEvent: init.CommandEvent, InterestEvent: init.InterestEvent, ToggleEvent: init.ToggleEvent,
    CapturedMouseEvent: init.CapturedMouseEvent, AnimationEvent: init.AnimationEvent, TransitionEvent: init.TransitionEvent,
    WebGLContextEvent: init.WebGLContextEvent, BlobEvent: { timecode: 3 }, MediaQueryListEvent: init.MediaQueryListEvent,
    IDBVersionChangeEvent: init.IDBVersionChangeEvent, DeviceOrientationEvent: init.DeviceOrientationEvent,
    DeviceMotionEvent: { interval: 100 }, ToolActivatedEvent: init.ToolActivatedEvent, ToolCancelEvent: init.ToolCancelEvent
  };
  if (typeof AudioBuffer === "function") {
    try {
      const buffer = new AudioBuffer({ length: 1, sampleRate: 44100 });
      init.AudioProcessingEvent = { inputBuffer: buffer, outputBuffer: buffer, playbackTime: 2 };
      fields.AudioProcessingEvent = init.AudioProcessingEvent;
      init.OfflineAudioCompletionEvent = { renderedBuffer: buffer };
      fields.OfflineAudioCompletionEvent = init.OfflineAudioCompletionEvent;
    } catch (error) { failures.push(`AudioBuffer fixture preparation: ${error.name}: ${error.message}`); }
  }
  if (typeof navigation !== "undefined" && navigation.currentEntry) {
    init.NavigationCurrentEntryChangeEvent = { from: navigation.currentEntry, navigationType: "push" };
    fields.NavigationCurrentEntryChangeEvent = init.NavigationCurrentEntryChangeEvent;
  }
  const names = ["Event", "UIEvent", "MouseEvent", "PointerEvent", "WheelEvent", "KeyboardEvent", "FocusEvent", "CompositionEvent", "CustomEvent", "InputEvent", "DragEvent", "ClipboardEvent", "CapturedMouseEvent", "TouchEvent", "MessageEvent", "ErrorEvent", "PromiseRejectionEvent", "PopStateEvent", "HashChangeEvent", "PageTransitionEvent", "StorageEvent", "ProgressEvent", "CloseEvent", "SubmitEvent", "FormDataEvent", "CommandEvent", "InterestEvent", "ToggleEvent", "TrackEvent", "FontFaceSetLoadEvent", "AnimationEvent", "TransitionEvent", "WebGLContextEvent", "BlobEvent", "MediaQueryListEvent", "IDBVersionChangeEvent", "DeviceOrientationEvent", "DeviceMotionEvent", "ToolActivatedEvent", "ToolCancelEvent", "SecurityPolicyViolationEvent", "MediaStreamEvent", "PictureInPictureEvent", "AudioProcessingEvent", "OfflineAudioCompletionEvent", "NavigationCurrentEntryChangeEvent"];
  for (const name of names) {
    if (typeof globalThis[name] !== "function") { unsupported.push({ name, reason: "missing" }); continue; }
    let event;
    try { event = new globalThis[name]("probe", init[name] || {}); }
    catch (error) { unsupported.push({ name, reason: `${error.name}: ${error.message}` }); continue; }
    try {
      const keys = Object.keys(event), own = Reflect.ownKeys(event).map(String), trusted = Object.getOwnPropertyDescriptor(event, "isTrusted");
      const check = (condition, message) => { if (!condition) failures.push(`${name}: ${message}`); };
      check(keys.length === 1 && keys[0] === "isTrusted", `Object.keys=${JSON.stringify(keys)}`);
      check(own.length === 1 && own[0] === "isTrusted", `Reflect.ownKeys=${JSON.stringify(own)}`);
      check(trusted && typeof trusted.get === "function" && trusted.set === undefined && trusted.enumerable === true && trusted.configurable === false, "isTrusted descriptor");
      check(event.isTrusted === false, "constructed event must be untrusted");
      const owners = {}, descriptors = {};
      for (const [property, expected] of Object.entries(fields[name] || {})) {
        check(event[property] === expected, `${property} payload`);
        check(!Object.hasOwn(event, property), `${property} must be inherited`);
        let prototype = Object.getPrototypeOf(event);
        while (prototype && !Object.hasOwn(prototype, property)) prototype = Object.getPrototypeOf(prototype);
        const descriptor = prototype && Object.getOwnPropertyDescriptor(prototype, property);
        owners[property] = prototype?.constructor?.name || null;
        descriptors[property] = descriptor ? { getter: typeof descriptor.get, setter: typeof descriptor.set, enumerable: descriptor.enumerable, configurable: descriptor.configurable } : null;
        check(descriptor && typeof descriptor.get === "function" && descriptor.enumerable === true && descriptor.configurable === true, `${property} prototype descriptor`);
        if (descriptor?.get) {
          check(descriptor.get.call(event) === expected, `${property} legal receiver`);
          let rejected = false;
          try { descriptor.get.call({}); } catch (error) { rejected = error.name === "TypeError"; }
          check(rejected, `${property} illegal receiver`);
        }
      }
      let received = null;
      const receiver = new EventTarget();
      receiver.addEventListener("probe", value => { received = value; });
      receiver.dispatchEvent(event);
      check(received === event && event.isTrusted === false, "ordinary dispatch identity/trust");
      samples.push({ name, keys, own, owners, descriptors, trusted: { getter: typeof trusted?.get, setter: typeof trusted?.set, enumerable: trusted?.enumerable, configurable: trusted?.configurable } });
    } catch (error) { failures.push(`${name}: probe operation ${error.name}: ${error.message}`); samples.push({ name, operationError: `${error.name}: ${error.message}` }); }
  }
  const event = new MouseEvent("probe", { clientX: 13 });
  const getter = Object.getOwnPropertyDescriptor(MouseEvent.prototype, "clientX").get;
  let rejected = false;
  try { getter.call(new Event("probe")); } catch (error) { rejected = error.name === "TypeError"; }
  if (!rejected) failures.push("MouseEvent.clientX accepted unrelated Event receiver");
  const forged = Object.create(MouseEvent.prototype);
  rejected = false;
  try { getter.call(forged); } catch (error) { rejected = error.name === "TypeError"; }
  if (!rejected) failures.push("MouseEvent.clientX accepted forged prototype receiver");
  if (getter.call(event) !== 13) failures.push("MouseEvent.clientX legal call failed");
  await new Promise(resolve => {
    const reader = new FileReader(), types = [];
    const timer = setTimeout(() => { failures.push("FileReader events: timeout"); resolve(); }, 5000);
    for (const type of ["loadstart", "progress", "load", "loadend", "error", "abort"]) reader.addEventListener(type, event => {
      try {
        types.push(type);
        const own = Reflect.ownKeys(event).map(String), owners = {};
        if (own.length !== 1 || own[0] !== "isTrusted") failures.push(`FileReader.${type}: own keys ${JSON.stringify(own)}`);
        if (!(event instanceof ProgressEvent) || event.isTrusted !== true || event.target !== reader || event.currentTarget !== reader) failures.push(`FileReader.${type}: brand/trust/target`);
        for (const property of ["type", "target", "currentTarget", "bubbles", "cancelable", "loaded", "total", "lengthComputable"]) {
          let prototype = Object.getPrototypeOf(event);
          while (prototype && !Object.hasOwn(prototype, property)) prototype = Object.getPrototypeOf(prototype);
          const descriptor = prototype && Object.getOwnPropertyDescriptor(prototype, property);
          owners[property] = prototype?.constructor?.name || null;
          if (Object.hasOwn(event, property) || !descriptor || typeof descriptor.get !== "function" || descriptor.get.call(event) !== event[property]) failures.push(`FileReader.${type}.${property}: prototype getter`);
          if (descriptor?.get) {
            let rejected = false;
            try { descriptor.get.call({}); } catch (error) { rejected = error.name === "TypeError"; }
            if (!rejected) failures.push(`FileReader.${type}.${property}: illegal receiver`);
          }
        }
        const trusted = Object.getOwnPropertyDescriptor(event, "isTrusted");
        if (!trusted || typeof trusted.get !== "function" || trusted.enumerable !== true || trusted.configurable !== false || trusted.set !== undefined) failures.push(`FileReader.${type}: isTrusted descriptor`);
        samples.push({ name: `FileReader.${type}`, own, owners, loaded: event.loaded, total: event.total, lengthComputable: event.lengthComputable });
      } catch (error) { failures.push(`FileReader.${type}: ${error.name}: ${error.message}`); }
      if (type === "loadend") {
        clearTimeout(timer);
        if (!["loadstart", "load", "loadend"].every(value => types.includes(value)) || reader.result !== "event-probe") failures.push("FileReader events: completion/order");
        resolve();
      }
    });
    try { reader.readAsText(new Blob(["event-probe"], { type: "text/plain" })); }
    catch (error) { clearTimeout(timer); failures.push(`FileReader read: ${error.name}: ${error.message}`); resolve(); }
  });
  return { samples, unsupported, failures };
})()
