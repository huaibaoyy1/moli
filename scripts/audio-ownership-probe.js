(async () => {
  const failures = [];
  const samples = [];
  const check = (name, condition, detail) => { if (!condition) failures.push({ name, detail }); };
  const descriptor = (object, key) => {
    for (let owner = object, depth = 0; owner; owner = Object.getPrototypeOf(owner), depth++) {
      const value = Object.getOwnPropertyDescriptor(owner, key);
      if (value) return { ...value, depth, owner: owner.constructor?.name || "Object" };
    }
    return null;
  };
  const inspect = (name, object, keys) => {
    const own = Reflect.ownKeys(object).map(String);
    check(`${name}:no-own-shadow`, own.length === 0, own.join(","));
    for (const key of keys) {
      check(`${name}.${key}:no-own-shadow`, !Object.prototype.hasOwnProperty.call(object, key), own.join(","));
      const property = descriptor(object, key);
      check(`${name}.${key}:prototype-owner`, !!property && property.depth > 0, property?.owner || "missing");
      samples.push({ name, key, owner: property?.owner || null, depth: property?.depth ?? null, accessor: !!property?.get, method: typeof property?.value === "function", own });
    }
  };
  const expectTypeError = async (name, callback) => {
    try { await callback(); failures.push({ name, detail: "expected TypeError" }); }
    catch (error) { check(name, error instanceof TypeError, error?.name || String(error)); }
  };
  const expectIndexSizeError = (name, callback) => {
    try { callback(); failures.push({ name, detail: "expected IndexSizeError" }); }
    catch (error) { check(name, error instanceof DOMException && error.name === "IndexSizeError", error?.name || String(error)); }
  };
  const audio = new AudioContext();
  inspect("AudioContext", audio, ["currentTime", "sampleRate", "state", "destination", "listener"]);
  const listener = audio.listener;
  check("AudioListener.positionX:identity", listener.positionX === listener.positionX, "getter must preserve AudioParam identity");
  inspect("AudioListener", listener, ["positionX", "positionY", "positionZ", "forwardX", "forwardY", "forwardZ", "upX", "upY", "upZ"]);
  const buffer = audio.createBuffer(1, 32, 44100);
  inspect("AudioBuffer", buffer, ["length", "sampleRate", "duration", "numberOfChannels", "getChannelData"]);
  const mono = buffer.getChannelData(0);
  check("AudioBuffer.numberOfChannels", buffer.numberOfChannels === 1, String(buffer.numberOfChannels));
  check("AudioBuffer.getChannelData:length", mono.length === 32, String(mono.length));
  check("AudioBuffer.getChannelData:identity", mono === buffer.getChannelData(0), "channel view identity must be stable");
  const stereo = new AudioBuffer({ length: 8, numberOfChannels: 2, sampleRate: 44100 });
  check("AudioBuffer.constructor:values", stereo.length === 8 && stereo.numberOfChannels === 2 && stereo.sampleRate === 44100, `${stereo.length}/${stereo.numberOfChannels}/${stereo.sampleRate}`);
  check("AudioBuffer.constructor:channels", stereo.getChannelData(0).length === 8 && stereo.getChannelData(1).length === 8 && stereo.getChannelData(0) !== stereo.getChannelData(1), "each channel must have a distinct eight-frame view");
  expectIndexSizeError("AudioBuffer.getChannelData:range", () => stereo.getChannelData(2));
  class DerivedBuffer extends AudioBuffer {}
  const derived = new DerivedBuffer({ length: 8, sampleRate: 44100 });
  check("AudioBuffer.constructor:derived", derived instanceof DerivedBuffer && derived instanceof AudioBuffer && derived.numberOfChannels === 1 && derived.getChannelData(0).length === 8, "native construction must retain new.target prototype");
  await expectTypeError("AudioBuffer.constructor:requires-new", () => AudioBuffer({ length: 8, sampleRate: 44100 }));
  const gain = audio.createGain();
  inspect("GainNode", gain, ["gain", "connect", "disconnect"]);
  check("GainNode.gain:identity", gain.gain === gain.gain, "getter must preserve AudioParam identity");
  await expectTypeError("GainNode.gain:illegal-receiver", () => descriptor(gain, "gain").get.call({}));
  await expectTypeError("AudioNode.connect:illegal-receiver", () => descriptor(gain, "connect").value.call({}));
  const oscillator = audio.createOscillator();
  inspect("OscillatorNode", oscillator, ["type", "frequency", "detune", "connect", "disconnect", "start"]);
  const frequency = oscillator.frequency;
  oscillator.type = "square";
  check("OscillatorNode.type:update", oscillator.type === "square", String(oscillator.type));
  check("OscillatorNode.frequency:identity", oscillator.frequency === frequency, "getter must preserve AudioParam identity");
  oscillator.start(0);
  const source = audio.createBufferSource();
  inspect("AudioBufferSourceNode", source, ["buffer", "playbackRate", "detune", "loop", "loopStart", "loopEnd", "connect", "disconnect", "start"]);
  source.buffer = buffer;
  source.loop = true;
  check("AudioBufferSourceNode.buffer:identity", source.buffer === buffer, "setter/getter must preserve AudioBuffer identity");
  check("AudioBufferSourceNode.loop:update", source.loop === true, String(source.loop));
  source.start(0);
  const biquad = audio.createBiquadFilter();
  inspect("BiquadFilterNode", biquad, ["type", "frequency", "detune", "Q", "gain", "connect", "disconnect"]);
  const biquadFrequency = biquad.frequency;
  biquad.type = "highpass";
  check("BiquadFilterNode.frequency:identity", biquad.frequency === biquadFrequency, "getter must preserve AudioParam identity");
  check("BiquadFilterNode.type:update", biquad.type === "highpass", String(biquad.type));
  const compressor = audio.createDynamicsCompressor();
  inspect("DynamicsCompressorNode", compressor, ["threshold", "knee", "ratio", "attack", "release", "connect", "disconnect"]);
  check("DynamicsCompressorNode.threshold:identity", compressor.threshold === compressor.threshold, "getter must preserve AudioParam identity");
  const analyser = audio.createAnalyser();
  inspect("AnalyserNode", analyser, ["connect", "disconnect", "fftSize", "frequencyBinCount", "getByteFrequencyData", "getByteTimeDomainData", "getFloatFrequencyData", "getFloatTimeDomainData"]);
  const bytes = new Uint8Array(analyser.frequencyBinCount);
  const floats = new Float32Array(analyser.fftSize);
  analyser.getByteFrequencyData(bytes);
  analyser.getFloatTimeDomainData(floats);
  check("AnalyserNode:typed-array-shape", bytes.length === analyser.frequencyBinCount && floats.length === analyser.fftSize, `${bytes.length}/${floats.length}`);
  const processor = audio.createScriptProcessor(256, 1, 1);
  inspect("ScriptProcessorNode", processor, ["bufferSize"]);
  check("ScriptProcessorNode.bufferSize:value", processor.bufferSize === 256, String(processor.bufferSize));
  const offline = new OfflineAudioContext(1, 128, 44100);
  inspect("OfflineAudioContext", offline, ["currentTime", "length", "sampleRate", "state", "destination", "oncomplete", "addEventListener", "removeEventListener", "dispatchEvent", "startRendering"]);
  await expectTypeError("OfflineAudioContext.length:illegal-receiver", () => descriptor(offline, "length").get.call({}));
  await expectTypeError("AudioContext.close:illegal-receiver", () => descriptor(audio, "close").value.call({}));
  const rendered = await offline.startRendering();
  check("OfflineAudioContext.render:length", rendered.getChannelData(0).length === 128, String(rendered.getChannelData(0).length));
  check("OfflineAudioContext.state:closed", offline.state === "closed", String(offline.state));
  await audio.close();
  check("AudioContext.state:closed", audio.state === "closed", String(audio.state));
  return { failures, samples };
})()
