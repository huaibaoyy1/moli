/**
 * 核对导航、SVG 与 Attr 的实例归属及原生状态读取。
 * @returns {Promise<object>} 可序列化的 failures、samples、unsupported。
 * @throws {Error} 未预期的探针错误；接口缺失会单列，不能计作通过。
 */
(async () => {
  const failures = [], samples = [], unsupported = [];
  const check = (condition, message) => { if (!condition) failures.push(message); };
  const reject = (callback, label) => { let rejected = false; try { callback(); } catch (error) { rejected = error.name === "TypeError"; } check(rejected, `${label}: illegal receiver`); };
  const inspect = (name, object, fields, indexed = false) => {
    const keys = Reflect.ownKeys(object), own = keys.map(String), owners = {}, indices = [];
    for (const key of keys) {
      const validIndex = indexed && typeof key === "string" && /^(0|[1-9]\d*)$/.test(key) && Number(key) < object.numberOfItems;
      check(validIndex, `${name}: unexpected own key ${String(key)}`);
      if (validIndex) {
        const descriptor = Object.getOwnPropertyDescriptor(object, key);
        const snapshot = value => name === "SVGTransformList" ? [Object.prototype.toString.call(value), value.type, value.angle, ...["a", "b", "c", "d", "e", "f"].map(field => value.matrix[field])] : [Object.prototype.toString.call(value), value.unitType, value.value, value.valueInSpecifiedUnits, value.valueAsString];
        const current = snapshot(object.getItem(Number(key))), stored = descriptor && "value" in descriptor ? snapshot(descriptor.value) : null;
        check(descriptor && "value" in descriptor && descriptor.enumerable === true && descriptor.configurable === true && descriptor.writable === true && JSON.stringify(stored) === JSON.stringify(current), `${name}[${key}]: indexed descriptor/native value`);
        indices.push({ key, writable: descriptor.writable, enumerable: descriptor.enumerable, configurable: descriptor.configurable, value: stored });
      }
    }
    for (const property of fields) {
      check(!Object.hasOwn(object, property), `${name}.${property}: own property`);
      let prototype = Object.getPrototypeOf(object);
      while (prototype && !Object.hasOwn(prototype, property)) prototype = Object.getPrototypeOf(prototype);
      const descriptor = prototype && Object.getOwnPropertyDescriptor(prototype, property);
      check(!!descriptor, `${name}.${property}: missing prototype member`);
      owners[property] = prototype?.constructor?.name || null;
      if (descriptor?.get) {
        check(descriptor.enumerable === true && descriptor.configurable === true, `${name}.${property}: descriptor`);
        check(descriptor.get.call(object) === object[property], `${name}.${property}: legal getter`);
        reject(() => descriptor.get.call({}), `${name}.${property}`);
      }
    }
    samples.push({ name, own, owners, indices });
  };
  try {
    const element = document.createElement("div");
    element.setAttribute("data-probe", "one");
    const attr = element.getAttributeNode("data-probe");
    inspect("Attr", attr, ["name", "value", "localName", "prefix", "namespaceURI", "specified", "ownerElement", "ownerDocument", "nodeType", "nodeName", "nodeValue", "textContent", "baseURI", "cloneNode", "lookupNamespaceURI"]);
    check(attr.name === "data-probe" && attr.nodeName === "data-probe" && attr.nodeType === 2, "Attr: identity fields");
    check(attr.ownerElement === element && attr.ownerDocument === document, "Attr: owners");
    attr.value = "two";
    check(element.getAttribute("data-probe") === "two" && attr.nodeValue === "two", "Attr: value setter");
    Node.prototype.__lookupSetter__("nodeValue").call(attr, "three");
    check(attr.value === "three" && element.getAttribute("data-probe") === "three", "Attr: inherited nodeValue setter");
    attr.textContent = "four";
    check(attr.value === "four" && element.getAttribute("data-probe") === "four", "Attr: inherited textContent setter");
    const clone = Node.prototype.cloneNode.call(attr);
    inspect("AttrClone", clone, ["name", "value", "ownerElement", "ownerDocument", "cloneNode"]);
    check(clone !== attr && clone.value === "four" && clone.ownerElement === null && clone.ownerDocument === document, "Attr: clone state");
    const ns = document.createElementNS("urn:probe", "p:root");
    ns.setAttribute("test", "v");
    const nsAttr = ns.getAttributeNode("test");
    check(Node.prototype.lookupNamespaceURI.call(nsAttr, "p") === "urn:probe", "Attr: inherited namespace lookup");
    check(attr.parentNode === null && attr.parentElement === null && attr.getRootNode() === attr && !attr.isConnected && attr.childNodes.length === 0, "Attr: independent tree root");
    element.removeAttributeNode(attr);
    check(attr.ownerElement === null && attr.value === "four", "Attr: detached snapshot");
    reject(() => Object.getOwnPropertyDescriptor(Attr.prototype, "value").get.call(Object.create(Attr.prototype)), "Attr.value forged");
    reject(() => Node.prototype.cloneNode.call({}), "Node.cloneNode");
  } catch (error) { failures.push(`Attr: ${error.name}: ${error.message}`); }
  try {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    if (typeof svg.createSVGMatrix !== "function") unsupported.push("SVGMatrix");
    else {
      const matrix = svg.createSVGMatrix();
      inspect("SVGMatrix", matrix, ["a", "b", "c", "d", "e", "f", "multiply", "inverse", "translate", "scale"]);
      matrix.a = 2; matrix.d = 3; matrix.e = 5;
      const translated = matrix.translate(4, 6);
      check(translated.a === 2 && translated.d === 3 && translated.e === 13 && translated.f === 18 && matrix.e === 5, "SVGMatrix: translate result and original");
      const identity = matrix.multiply(matrix.inverse());
      check(Math.abs(identity.a - 1) < 1e-9 && Math.abs(identity.d - 1) < 1e-9 && Math.abs(identity.e) < 1e-9, "SVGMatrix: inverse/multiply");
      reject(() => matrix.translate.call({}, 1, 2), "SVGMatrix.translate");
      const transform = svg.createSVGTransform();
      inspect("SVGTransform", transform, ["type", "angle", "matrix", "setMatrix", "setTranslate", "setScale"]);
      transform.setTranslate(7, 11);
      check(transform.type === 2 && transform.matrix.e === 7 && transform.matrix.f === 11, "SVGTransform: translate");
      reject(() => transform.setTranslate.call({}, 1, 2), "SVGTransform.setTranslate");
      const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
      group.setAttribute("transform", "translate(2 3)");
      const list = group.transform.baseVal;
      inspect("SVGTransformList", list, ["length", "numberOfItems", "getItem", "appendItem", "removeItem", "clear", "consolidate"], true);
      check(list.numberOfItems === 1 && list.getItem(0).matrix.e === 2, "SVGTransformList: initial attribute");
      list.appendItem(transform);
      check(list.numberOfItems === 2 && group.getAttribute("transform").includes("7"), "SVGTransformList: live append");
      const consolidated = list.consolidate();
      check(list.numberOfItems === 1 && consolidated.matrix.e === 9 && consolidated.matrix.f === 14, "SVGTransformList: consolidate");
      reject(() => list.clear.call({}), "SVGTransformList.clear");
      const text = document.createElementNS("http://www.w3.org/2000/svg", "text");
      text.setAttribute("x", "1 2");
      const lengths = text.x.baseVal;
      inspect("SVGLengthList", lengths, ["length", "numberOfItems", "getItem", "clear", "appendItem"], true);
      check(lengths.numberOfItems === 2 && lengths.getItem(0).value === 1, "SVGLengthList: native attribute");
      lengths.getItem(0).value = 8;
      check(text.getAttribute("x").startsWith("8"), "SVGLengthList: live item setter");
      reject(() => lengths.getItem.call({}, 0), "SVGLengthList.getItem");
    }
  } catch (error) { failures.push(`SVG: ${error.name}: ${error.message}`); }
  if (typeof navigation === "undefined" || !navigation.currentEntry) unsupported.push("NavigationHistoryEntry");
  else {
    const entry = navigation.currentEntry, originalState = entry.getState();
    try {
      inspect("Navigation", navigation, ["currentEntry", "entries", "onnavigate", "oncurrententrychange"]);
      inspect("NavigationHistoryEntry", entry, ["key", "id", "url", "index", "sameDocument", "getState", "ondispose", "addEventListener", "dispatchEvent"]);
      if (originalState !== undefined) {
        navigation.updateCurrentEntry({ state: { marker: 71 } });
        const state = entry.getState(); state.marker = 0;
        check(entry.getState().marker === 71, "NavigationHistoryEntry: cloned state");
      } else {
        check(entry.getState() === undefined, "NavigationHistoryEntry: initial undefined state");
        unsupported.push("NavigationHistoryEntry state mutation: undefined initial state cannot be restored by updateCurrentEntry");
      }
      let count = 0;
      entry.ondispose = () => count++;
      entry.dispatchEvent(new Event("dispose"));
      check(count === 1 && !Object.hasOwn(entry, "ondispose"), "NavigationHistoryEntry: inherited ondispose handler");
      entry.ondispose = null;
      let destination = null;
      const capture = event => { destination = event.destination; event.preventDefault(); };
      navigation.addEventListener("navigate", capture);
      const result = navigation.navigate("#ownership-probe", { state: { marker: 83 } });
      result.committed.catch(() => {}); result.finished.catch(() => {});
      navigation.removeEventListener("navigate", capture);
      check(destination !== null, "NavigationDestination: captured before sending");
      if (destination) {
        inspect("NavigationDestination", destination, ["key", "id", "url", "index", "sameDocument", "getState"]);
        check(new URL(destination.url).hash === "#ownership-probe", "NavigationDestination: URL field order");
        check(destination.getState().marker === 83, "NavigationDestination: native state");
      }
      reject(() => entry.getState.call({}), "NavigationHistoryEntry.getState");
    } catch (error) { failures.push(`Navigation: ${error.name}: ${error.message}`); }
    finally {
      if (originalState !== undefined) {
        try { navigation.updateCurrentEntry({ state: originalState }); }
        catch (error) { failures.push(`Navigation state restore: ${error.name}: ${error.message}`); }
      }
    }
  }
  return { failures, samples, unsupported };
})()
