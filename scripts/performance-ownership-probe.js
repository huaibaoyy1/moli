/**
 * 检查 Performance 对象标准属性的自有/原型归属及数值读取。
 * @param {Performance} performance 当前 Realm 的 Performance 对象。
 * @returns {object} 可序列化的归属、描述符与读取结果。
 * @throws {Error} 对象缺少目标接口时由调用环境处理。
 * @注意 在浏览器控制台或 Moli Page.evaluate 中执行整个 IIFE；探针不修改页面状态。
 */
((performance) => {
  /**
   * 查找属性最先出现的原型层。
   * @param {object} object 接收对象。
   * @param {string} name 属性名。
   * @returns {object|null} 所有者层级及描述符信息。
   * @throws 不主动抛错。
   * @注意 不调用属性 getter。
   */
  const find = (object, name) => {
    let owner = object;
    let depth = 0;
    while (owner) {
      const descriptor = Object.getOwnPropertyDescriptor(owner, name);
      if (descriptor) return { depth, getter: typeof descriptor.get === "function", setter: typeof descriptor.set === "function", enumerable: descriptor.enumerable, configurable: descriptor.configurable };
      owner = Object.getPrototypeOf(owner);
      depth++;
    }
    return null;
  };
  /**
   * 汇总指定属性的实例自有键及原型描述符。
   * @param {object} object 接收对象。
   * @param {string[]} names 要检查的属性名。
   * @returns {object} 可序列化的归属摘要。
   * @throws 不主动抛错。
   * @注意 仅检查属性链，不更改对象。
   */
  const inspect = (object, names) => ({ ownKeys: names.filter(name => Object.prototype.hasOwnProperty.call(object, name)), members: Object.fromEntries(names.map(name => [name, find(object, name)])) });
  /**
   * 安全读取对象的 toJSON 结果。
   * @param {object} object 待序列化对象。
   * @returns {object|null} JSON友好结果或错误摘要。
   * @throws 捕获并转换 toJSON 异常。
   * @注意 仅用于诊断输出。
   */
  const safeJson = object => { try { return object && typeof object.toJSON === "function" ? object.toJSON() : null; } catch (error) { return { error: String(error) }; } };
  const performanceNames = ["timeOrigin", "timing", "navigation", "memory", "eventCounts", "interactionCount", "now", "getEntries", "toJSON"];
  const timingNames = ["navigationStart", "unloadEventStart", "unloadEventEnd", "redirectStart", "redirectEnd", "fetchStart", "domainLookupStart", "domainLookupEnd", "connectStart", "connectEnd", "secureConnectionStart", "requestStart", "responseStart", "responseEnd", "domLoading", "domInteractive", "domContentLoadedEventStart", "domContentLoadedEventEnd", "domComplete", "loadEventStart", "loadEventEnd", "toJSON"];
  const navigationNames = ["type", "redirectCount", "toJSON"];
  const timing = performance.timing;
  const navigation = performance.navigation;
  const memory = performance.memory;
  const entries = performance.getEntries();
  const localPeerConnection = new RTCPeerConnection();
  const localChannel = localPeerConnection.createDataChannel("ownership-probe");
  const iceEvent = new RTCPeerConnectionIceEvent("icecandidate", { candidate: null, composed: true, bubbles: true });
  const dataChannelEvent = new RTCDataChannelEvent("datachannel", { channel: localChannel, composed: true });
  class DerivedIceEvent extends RTCPeerConnectionIceEvent {}
  const derivedIceEvent = new DerivedIceEvent("icecandidate", { candidate: null });
  const entryNames = ["name", "entryType", "startTime", "duration", "toJSON"];
  const resourceNames = ["initiatorType", "nextHopProtocol", "deliveryType", "workerStart", "redirectStart", "redirectEnd", "fetchStart", "domainLookupStart", "domainLookupEnd", "connectStart", "connectEnd", "secureConnectionStart", "requestStart", "responseStart", "responseEnd", "transferSize", "encodedBodySize", "decodedBodySize", "serverTiming"];
  const failures = [];
  const check = (name, condition) => { if (!condition) failures.push(name); };
  const timingJson = safeJson(timing);
  const navigationJson = safeJson(navigation);
  const performanceJson = safeJson(performance);
  const timingMemberNames = timingNames.slice(0, -1);
  const timingValuesMatchJson = timingJson && timingMemberNames.every(name => timing[name] === timingJson[name]);
  const timingGetter = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(timing), "navigationStart")?.get;
  let illegalTimingReceiverThrowsTypeError = false;
  try { timingGetter?.call({}); } catch (error) { illegalTimingReceiverThrowsTypeError = error instanceof TypeError; }
  const iceCandidateGetter = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(iceEvent), "candidate")?.get;
  const dataChannelGetter = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(dataChannelEvent), "channel")?.get;
  const iceTrustedDescriptor = Object.getOwnPropertyDescriptor(iceEvent, "isTrusted");
  const dataChannelTrustedDescriptor = Object.getOwnPropertyDescriptor(dataChannelEvent, "isTrusted");
  let illegalIceReceiverThrowsTypeError = false;
  let illegalDataChannelReceiverThrowsTypeError = false;
  try { iceCandidateGetter?.call({}); } catch (error) { illegalIceReceiverThrowsTypeError = error instanceof TypeError; }
  try { dataChannelGetter?.call({}); } catch (error) { illegalDataChannelReceiverThrowsTypeError = error instanceof TypeError; }
  check("performance-standard-members-are-not-own", performanceNames.filter(name => ["timeOrigin", "timing", "navigation", "memory", "eventCounts", "interactionCount"].includes(name)).every(name => !Object.prototype.hasOwnProperty.call(performance, name)));
  check("performance-values-match-toJSON", performanceJson?.timeOrigin === performance.timeOrigin && performanceJson?.timing?.navigationStart === timing.navigationStart && performanceJson?.navigation?.type === navigation.type);
  check("timing-identity-stable", timing === performance.timing);
  check("timing-members-are-prototype-getters", timingMemberNames.every(name => { const descriptor = find(timing, name); return descriptor?.depth === 1 && descriptor.getter; }));
  check("timing-standard-members-are-not-own", timingMemberNames.every(name => !Object.prototype.hasOwnProperty.call(timing, name)));
  check("timing-values-match-toJSON", timingValuesMatchJson);
  check("timing-illegal-receiver-throws-TypeError", illegalTimingReceiverThrowsTypeError);
  check("navigation-identity-stable", navigation === performance.navigation);
  check("navigation-members-are-prototype-getters", ["type", "redirectCount"].every(name => { const descriptor = find(navigation, name); return descriptor?.depth === 1 && descriptor.getter; }));
  check("navigation-values-match-toJSON", navigationJson?.type === navigation.type && navigationJson?.redirectCount === navigation.redirectCount);
  check("entry-base-members-are-not-own", entries.every(entry => entryNames.every(name => !Object.prototype.hasOwnProperty.call(entry, name))));
  check("entry-base-members-are-prototype-accessors", entries.every(entry => ["name", "entryType", "startTime", "duration"].every(name => find(entry, name)?.getter)));
  check("entry-base-values-match-toJSON", entries.every(entry => { const json = safeJson(entry); return json?.name === entry.name && json?.entryType === entry.entryType && json?.startTime === entry.startTime && json?.duration === entry.duration; }));
  check("resource-members-are-not-own", entries.filter(entry => entry.entryType === "resource" || entry.entryType === "navigation").every(entry => resourceNames.every(name => !Object.prototype.hasOwnProperty.call(entry, name))));
  check("resource-members-are-prototype-accessors", entries.filter(entry => entry.entryType === "resource" || entry.entryType === "navigation").every(entry => resourceNames.every(name => find(entry, name)?.getter)));
  check("ice-event-members-are-not-own", ["composed", "candidate"].every(name => !Object.prototype.hasOwnProperty.call(iceEvent, name)));
  check("ice-event-members-are-prototype-getters", ["composed", "candidate"].every(name => find(iceEvent, name)?.getter));
  check("ice-event-isTrusted-remains-own-enumerable-getter", typeof iceTrustedDescriptor?.get === "function" && iceTrustedDescriptor.enumerable);
  check("ice-event-url-not-exposed", find(iceEvent, "url") === null);
  check("ice-event-values-preserved", iceEvent.candidate === null && iceEvent.composed === true && iceEvent.bubbles === true);
  check("ice-event-illegal-receiver-throws-TypeError", illegalIceReceiverThrowsTypeError);
  check("data-channel-event-members-are-not-own", ["composed", "channel"].every(name => !Object.prototype.hasOwnProperty.call(dataChannelEvent, name)));
  check("data-channel-event-members-are-prototype-getters", ["composed", "channel"].every(name => find(dataChannelEvent, name)?.getter));
  check("data-channel-event-isTrusted-remains-own-enumerable-getter", typeof dataChannelTrustedDescriptor?.get === "function" && dataChannelTrustedDescriptor.enumerable);
  check("data-channel-event-channel-identity", dataChannelEvent.channel === localChannel && dataChannelEvent.composed === true);
  check("data-channel-event-illegal-receiver-throws-TypeError", illegalDataChannelReceiverThrowsTypeError);
  check("ice-event-new-target-fallback", derivedIceEvent instanceof DerivedIceEvent && derivedIceEvent instanceof RTCPeerConnectionIceEvent && derivedIceEvent.candidate === null);
  return {
    failures,
    performance: { identityStable: performance === globalThis.performance, ownership: inspect(performance, performanceNames), timingIdentityStable: timing === performance.timing, navigationIdentityStable: navigation === performance.navigation, toJSON: safeJson(performance) },
    timing: { ownership: inspect(timing, timingNames), values: Object.fromEntries(timingNames.slice(0, -1).map(name => [name, timing[name]])), toJSON: safeJson(timing) },
    navigation: { ownership: inspect(navigation, navigationNames), values: { type: navigation.type, redirectCount: navigation.redirectCount }, toJSON: safeJson(navigation) },
    memory: memory == null ? null : { ownership: inspect(memory, ["totalJSHeapSize", "usedJSHeapSize", "jsHeapSizeLimit"]), values: { totalJSHeapSize: memory.totalJSHeapSize, usedJSHeapSize: memory.usedJSHeapSize, jsHeapSizeLimit: memory.jsHeapSizeLimit } },
    entries: { count: entries.length, samples: entries.slice(0, 8).map(entry => ({ entryType: entry.entryType, ownership: inspect(entry, entry.entryType === "resource" || entry.entryType === "navigation" ? entryNames.concat(resourceNames) : entryNames), toJSON: safeJson(entry) })) },
    rtcEvents: { ice: { ownership: inspect(iceEvent, ["isTrusted", "composed", "candidate"]), values: { candidate: iceEvent.candidate, composed: iceEvent.composed, bubbles: iceEvent.bubbles }, illegalReceiverTypeError: illegalIceReceiverThrowsTypeError, urlExposed: find(iceEvent, "url") !== null, derivedInstance: derivedIceEvent instanceof DerivedIceEvent }, dataChannel: { ownership: inspect(dataChannelEvent, ["isTrusted", "composed", "channel"]), channelIdentity: dataChannelEvent.channel === localChannel, composed: dataChannelEvent.composed, illegalReceiverTypeError: illegalDataChannelReceiverThrowsTypeError } }
  };
})(globalThis.performance)


