/**
 * 对照普通与 detached 文档工厂的标准成员归属和 legacy DDA 行为。
 * @returns {object} 包含 failures、samples、unsupported 的可序列化结果。
 * @throws {Error} 未预期的探针错误；接口或创建路径不可用时单独记录。
 */
(() => {
  const failures = [], samples = [], unsupported = [];
  const check = (condition, message) => { if (!condition) failures.push(message); };
  const reject = (callback, name) => { let caught = false; try { callback(); } catch (error) { caught = error.name === "TypeError"; } check(caught, `${name}: illegal receiver`); };
  const inspect = (name, object, fields, allowNamed = false) => {
    const own = Reflect.ownKeys(object).map(String), owners = {};
    if (!allowNamed) check(own.length === 0, `${name}: unexpected own keys ${JSON.stringify(own)}`);
    else {
      check(!Reflect.ownKeys(object).some(key => typeof key === "symbol"), `${name}: own symbol`);
      for (const field of fields) check(!Object.hasOwn(object, field), `${name}.${field}: own standard member`);
    }
    for (const field of fields) {
      let prototype = Object.getPrototypeOf(object);
      while (prototype && !Object.hasOwn(prototype, field)) prototype = Object.getPrototypeOf(prototype);
      const descriptor = prototype && Object.getOwnPropertyDescriptor(prototype, field);
      check(!!descriptor, `${name}.${field}: missing prototype member`);
      owners[field] = prototype?.constructor?.name || null;
      if (descriptor?.get) {
        check(descriptor.get.call(object) === object[field], `${name}.${field}: getter identity/value`);
        reject(() => descriptor.get.call({}), `${name}.${field}`);
      }
    }
    samples.push({ name, own, owners });
  };
  const documents = [["Window", document]];
  try { documents.push(["CreatedHTML", document.implementation.createHTMLDocument("probe")]); }
  catch (error) { unsupported.push(`createHTMLDocument: ${error.name}: ${error.message}`); }
  try { documents.push(["ParsedHTML", new DOMParser().parseFromString("<!doctype html><html><body></body></html>", "text/html")]); }
  catch (error) { unsupported.push(`DOMParser HTML: ${error.name}: ${error.message}`); }
  try { documents.push(["ParsedXML", new DOMParser().parseFromString("<root/>", "text/xml")]); }
  catch (error) { unsupported.push(`DOMParser XML: ${error.name}: ${error.message}`); }
  for (const [label, doc] of documents) {
    try {
      const root = doc.createElement("div"), child = doc.createElement("span");
      root.appendChild(child);
      const filter = { acceptNode: () => NodeFilter.FILTER_ACCEPT };
      const iterator = doc.createNodeIterator(root, NodeFilter.SHOW_ELEMENT, filter);
      if (iterator === null || iterator === undefined) unsupported.push(`${label}: NodeIterator factory`);
      else {
        inspect(`${label}.NodeIterator`, iterator, ["root", "whatToShow", "filter", "referenceNode", "pointerBeforeReferenceNode", "nextNode", "previousNode", "detach"]);
        check(iterator.root === root && iterator.filter === filter && iterator.whatToShow === NodeFilter.SHOW_ELEMENT, `${label}.NodeIterator: original state`);
        check(iterator.nextNode() === root && iterator.nextNode() === child && iterator.nextNode() === null, `${label}.NodeIterator: traversal`);
        check(iterator.previousNode() === child, `${label}.NodeIterator: reverse traversal`);
        reject(() => iterator.nextNode.call({}), `${label}.NodeIterator.nextNode`);
        iterator.detach();
      }
    } catch (error) { failures.push(`${label}.NodeIterator: ${error.name}: ${error.message}`); }
    try {
      const root = doc.createElement("div"), left = doc.createElement("span"), right = doc.createElement("b");
      root.appendChild(left); root.appendChild(right);
      const filter = { acceptNode: () => NodeFilter.FILTER_ACCEPT };
      const walker = doc.createTreeWalker(root, NodeFilter.SHOW_ELEMENT, filter);
      if (walker === null || walker === undefined) unsupported.push(`${label}: TreeWalker factory`);
      else {
        inspect(`${label}.TreeWalker`, walker, ["root", "whatToShow", "filter", "currentNode", "firstChild", "nextSibling", "parentNode", "nextNode"]);
        check(walker.root === root && walker.currentNode === root && walker.filter === filter, `${label}.TreeWalker: original state`);
        check(walker.firstChild() === left && walker.nextSibling() === right && walker.parentNode() === root && walker.nextNode() === left, `${label}.TreeWalker: traversal`);
        reject(() => walker.nextSibling.call({}), `${label}.TreeWalker.nextSibling`);
      }
    } catch (error) { failures.push(`${label}.TreeWalker: ${error.name}: ${error.message}`); }
    let holder = null;
    try {
      if (!doc.body) { unsupported.push(`${label}: HTMLDocument.all`); continue; }
      holder = doc.createElement("div");
      const named = doc.createElement("span");
      named.id = "moli_ownership_named";
      holder.appendChild(named);
      const collision = doc.createElement("span");
      collision.id = "length";
      holder.appendChild(collision);
      doc.body.appendChild(holder);
      const all = doc.all;
      if (all === null || all === undefined) { unsupported.push(`${label}: document.all`); continue; }
      inspect(`${label}.HTMLAllCollection`, all, ["length", "item", "namedItem"], true);
      check(typeof all === "undefined" && all == null && !Boolean(all), `${label}.HTMLAllCollection: IsHTMLDDA`);
      check(all instanceof HTMLAllCollection, `${label}.HTMLAllCollection: prototype`);
      check(typeof all.length === "number" && all.length > 0 && all.item(0) === all[0], `${label}.HTMLAllCollection: length/index`);
      check(all.namedItem("moli_ownership_named") === named && all.item("moli_ownership_named") === named && all.moli_ownership_named === named, `${label}.HTMLAllCollection: named item`);
      check(all("moli_ownership_named") === named && all(0) === all[0], `${label}.HTMLAllCollection: call-as-function`);
      check(all.namedItem("length") === collision && typeof all.length === "number", `${label}.HTMLAllCollection: prototype visibility collision`);
      reject(() => all.item.call({}, 0), `${label}.HTMLAllCollection.item`);
      reject(() => all.namedItem.call({}, "x"), `${label}.HTMLAllCollection.namedItem`);
    } catch (error) { failures.push(`${label}.HTMLAllCollection: ${error.name}: ${error.message}`); }
    finally { if (holder?.parentNode) holder.parentNode.removeChild(holder); }
  }
  return { failures, samples, unsupported };
})()
