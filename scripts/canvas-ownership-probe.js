(() => {
  const failures = [];
  const rows = [];
  const assert = (condition, label, detail) => {
    if (!condition) failures.push({ label, detail });
  };
  const getterDescriptor = (value, name) => {
    for (let prototype = Object.getPrototypeOf(value); prototype; prototype = Object.getPrototypeOf(prototype)) {
      const descriptor = Object.getOwnPropertyDescriptor(prototype, name);
      if (descriptor) return { prototype, descriptor };
    }
    return null;
  };
  const checkContext = (name, owner, context, tag) => {
    const ownCanvas = Object.prototype.hasOwnProperty.call(context, "canvas");
    const inherited = getterDescriptor(context, "canvas");
    const directPrototypeGetter = !!inherited && inherited.prototype === Object.getPrototypeOf(context);
    let value, callValue, illegalReceiver;
    try { value = context.canvas; } catch (error) { failures.push({ label: name + ".canvas", detail: error.name + ": " + error.message }); }
    if (inherited?.descriptor.get) {
      try { callValue = inherited.descriptor.get.call(context); } catch (error) { failures.push({ label: name + ".canvas getter", detail: error.name + ": " + error.message }); }
      try { inherited.descriptor.get.call({}); illegalReceiver = false; } catch (error) { illegalReceiver = error instanceof TypeError; }
    }
    assert(!ownCanvas, name + " has no own canvas", Object.getOwnPropertyNames(context));
    assert(directPrototypeGetter, name + ".canvas is declared on the interface prototype", inherited?.descriptor);
    assert(!!inherited?.descriptor.get && !inherited.descriptor.set, name + " inherits readonly canvas getter", inherited?.descriptor);
    assert(value === owner && callValue === owner, name + ".canvas returns its owner", { same: value === owner, getterSame: callValue === owner });
    assert(illegalReceiver === true, name + " rejects an illegal getter receiver", illegalReceiver);
    assert(Object.prototype.toString.call(context) === tag, name + " retains native tag", Object.prototype.toString.call(context));
    rows.push({ name, ownCanvas, directPrototypeGetter, keys: Object.keys(context), ownNames: Object.getOwnPropertyNames(context), inheritedCanvas: inherited && { enumerable: inherited.descriptor.enumerable, configurable: inherited.descriptor.configurable, getter: typeof inherited.descriptor.get, setter: typeof inherited.descriptor.set }, ownerIdentity: value === owner, getterIdentity: callValue === owner, illegalReceiver });
  };
  try {
    const canvas2d = document.createElement("canvas");
    const canvasWebgl = document.createElement("canvas");
    const canvasWebgl2 = document.createElement("canvas");
    checkContext("CanvasRenderingContext2D", canvas2d, canvas2d.getContext("2d"), "[object CanvasRenderingContext2D]");
    checkContext("WebGLRenderingContext", canvasWebgl, canvasWebgl.getContext("webgl"), "[object WebGLRenderingContext]");
    checkContext("WebGL2RenderingContext", canvasWebgl2, canvasWebgl2.getContext("webgl2"), "[object WebGL2RenderingContext]");
    const offscreen2d = new OffscreenCanvas(4, 4);
    const offscreenWebgl = new OffscreenCanvas(4, 4);
    const offscreenWebgl2 = new OffscreenCanvas(4, 4);
    checkContext("OffscreenCanvasRenderingContext2D", offscreen2d, offscreen2d.getContext("2d"), "[object OffscreenCanvasRenderingContext2D]");
    checkContext("OffscreenWebGLRenderingContext", offscreenWebgl, offscreenWebgl.getContext("webgl"), "[object WebGLRenderingContext]");
    checkContext("OffscreenWebGL2RenderingContext", offscreenWebgl2, offscreenWebgl2.getContext("webgl2"), "[object WebGL2RenderingContext]");
    const imageData = new ImageData(1, 1);
    rows.push({ name: "ImageData.data control", ownData: Object.prototype.hasOwnProperty.call(imageData, "data"), dataType: Object.prototype.toString.call(imageData.data), dataLength: imageData.data.length });
    assert(Object.prototype.hasOwnProperty.call(imageData, "data") && imageData.data instanceof Uint8ClampedArray, "ImageData.data keeps its browser-native own property", { own: Object.prototype.hasOwnProperty.call(imageData, "data"), type: Object.prototype.toString.call(imageData.data) });
    const dataDescriptor = Object.getOwnPropertyDescriptor(imageData, "data");
    assert(dataDescriptor?.value === imageData.data && dataDescriptor.writable === false && dataDescriptor.enumerable === true && dataDescriptor.configurable === true, "ImageData.data keeps its native descriptor", dataDescriptor);
    assert(Object.getOwnPropertyDescriptor(ImageData.prototype, "data").get.call(imageData) === imageData.data, "ImageData.data keeps the prototype getter and pixel identity", null);
    const gradient = canvas2d.getContext("2d").createLinearGradient(0, 0, 1, 1);
    gradient.addColorStop(0, "#000");
    rows.push({ name: "CanvasGradient identity control", nativeInstance: gradient instanceof CanvasGradient, addColorStop: "returned" });
    assert(gradient instanceof CanvasGradient, "factory gradient remains a native instance", Object.prototype.toString.call(gradient));
  } catch (error) {
    failures.push({ label: "probe", detail: error.name + ": " + error.message });
  }
  return { failures, rows, userAgent: navigator.userAgent, realm: "Window " + location.href, collectedAt: new Date().toISOString() };
})()
