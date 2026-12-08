(() => {
    const original = TextEncoder.prototype.encode;
    const originalDescriptor = Object.getOwnPropertyDescriptor(TextEncoder.prototype, "encode");
    const log = [];
    const apiLog = { fontsCheck: [], measureText: [], xhr: [] };
    const hex = bytes => Array.from(bytes, value => value.toString(16).padStart(2, "0")).join("");
    const summarize = (input, output) => ({
        index: log.length,
        inputType: typeof input,
        inputLength: typeof input === "string" ? input.length : undefined,
        inputPreview: typeof input === "string" ? input.slice(0, 96) : undefined,
        outputLength: output.length,
        outputHeadHex: hex(output.slice(0, 32)),
        outputTailHex: hex(output.slice(Math.max(0, output.length - 32))),
        stack: String(new Error().stack || "").split("\n").slice(2, 7),
    });
    const encode = function(input) {
        const output = original.call(this, input);
        log.push(summarize(input, output));
        globalThis.__kasadaTextEncoderLog = log;
        globalThis.__kasadaTextEncoderLast = log.at(-1);
        return output;
    };
    Object.defineProperty(encode, "name", { value: "encode" });
    Object.defineProperty(TextEncoder.prototype, "encode", { configurable: true, enumerable: originalDescriptor?.enumerable ?? false, writable: true, value: encode });
    globalThis.__kasadaTextEncoderLog = log;
    globalThis.__kasadaApiLog = apiLog;
    try {
        const xhrProto = XMLHttpRequest.prototype;
        const open = xhrProto.open;
        Object.defineProperty(xhrProto, "open", { configurable: true, enumerable: Object.getOwnPropertyDescriptor(xhrProto, "open")?.enumerable ?? false, writable: true, value: function(method, url, ...rest) { this.__kasadaProbeUrl = String(url); this.__kasadaProbeMethod = String(method); return open.call(this, method, url, ...rest); } });
        const send = xhrProto.send;
        Object.defineProperty(xhrProto, "send", { configurable: true, enumerable: Object.getOwnPropertyDescriptor(xhrProto, "send")?.enumerable ?? false, writable: true, value: function(...args) { this.addEventListener("load", () => { if (!/\/tl(?:\?|$)/.test(this.__kasadaProbeUrl || "")) return; let text; try { text = this.responseText; } catch (error) { text = `THREW:${error.name}`; } let headers; try { headers = this.getAllResponseHeaders(); } catch (error) { headers = `THREW:${error.name}`; } apiLog.xhr.push({ method: this.__kasadaProbeMethod, url: this.__kasadaProbeUrl, status: this.status, readyState: this.readyState, responseType: this.responseType, responseText: text, headers }); }); return send.apply(this, args); } });
    } catch { }
    try {
        const fontProto = document.fonts && Object.getPrototypeOf(document.fonts);
        const fontCheck = fontProto && fontProto.check;
        if (typeof fontCheck === "function") Object.defineProperty(fontProto, "check", { configurable: true, enumerable: Object.getOwnPropertyDescriptor(fontProto, "check")?.enumerable ?? false, writable: true, value: function(...args) { const result = fontCheck.apply(this, args); apiLog.fontsCheck.push({ args: args.map(String), result }); return result; } });
    } catch { }
    try {
        const canvasProto = globalThis.CanvasRenderingContext2D?.prototype;
        const measureText = canvasProto?.measureText;
        if (typeof measureText === "function") Object.defineProperty(canvasProto, "measureText", { configurable: true, enumerable: Object.getOwnPropertyDescriptor(canvasProto, "measureText")?.enumerable ?? false, writable: true, value: function(...args) { const result = measureText.apply(this, args); apiLog.measureText.push({ font: this.font, args: args.map(String), width: result?.width, actualBoundingBoxLeft: result?.actualBoundingBoxLeft, actualBoundingBoxRight: result?.actualBoundingBoxRight }); return result; } });
    } catch { }
})();
