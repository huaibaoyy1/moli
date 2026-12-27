/**
 * 用 huaibao 原生 hook 模拟 Chrome 的 trustedTypes 行为，先证明差异成因，再改 Rust。
 * 覆盖：属性类入口、document.write、iframe.srcdoc、embed.src、object.data、createPolicy 重名与禁用名。
 * 不覆盖 eval、Function、Worker（原生 hook 不支持），以及 toString、valueOf、文字以外的细节。
 */
(() => {
  const w = huaibao.webidl, TT = trustedTypes, made = new Set(); let defaults = null;
  // hook 读不到页面的 CSP，由测试环境名判断；录制页面 /page 固定按强制处理。
  const mode = () => self.MODE || (location.pathname === '/page' ? 'enforce' : 'none'), enforced = () => ['enforce', 'names'].includes(mode()), reportOnly = () => mode() === 'report';
  const hook = (owner, key, slot, impl) => { const token = w.webidlinstall(Object.getOwnPropertyDescriptor(owner, key)[slot], function (...a) { return impl.call(this, (...b) => w.webidlcalloriginal(token, this, ...b), ...a); }); };
  const violate = (directive, uri, sample, policy) => setTimeout(() => document.dispatchEvent(new SecurityPolicyViolationEvent('securitypolicyviolation', {violatedDirective: directive, effectiveDirective: directive, blockedURI: uri, disposition: reportOnly() ? 'report' : 'enforce', sample, originalPolicy: policy, bubbles: true, composed: true})), 0);
  const is = {TrustedHTML: v => TT.isHTML(v), TrustedScript: v => TT.isScript(v), TrustedScriptURL: v => TT.isScriptURL(v)};
  /** 按 Chrome 顺序处理一个入口：可信值放行 → 默认策略 → 违规事件与 TypeError。 */
  const sink = (kind, value, name, where) => {
    if (!(enforced() || reportOnly()) || is[kind](value)) return value;
    const text = String(value), create = defaults && defaults['create' + kind.slice(7)];
    if (create) { const r = create(text, kind, name); if (r !== null && r !== undefined) return String(r); }
    violate('require-trusted-types-for', 'trusted-types-sink', name + '|' + text.slice(0, 40), "require-trusted-types-for 'script'");
    if (reportOnly()) return value;
    throw new TypeError(`Failed to ${where}: This document requires '${kind}' assignment${create ? " and the 'default' policy failed to execute" : ''}.`);
  };
  const attr = (el, ns, name, value, api) => {
    const kind = TT.getAttributeType(el.localName, name, el.namespaceURI, ns || ''); if (!kind) return value;
    const local = name.toLowerCase(); return sink(kind, value, (local.startsWith('on') ? 'Element' : el.constructor.name) + ' ' + local, `execute '${api}' on 'Element'`);
  };
  hook(Element.prototype, 'setAttribute', 'value', function (call, name, value, ...r) { return call(name, attr(this, '', String(name), value, 'setAttribute'), ...r); });
  hook(Element.prototype, 'setAttributeNS', 'value', function (call, ns, name, value, ...r) { return call(ns, name, attr(this, ns, String(name).split(':').pop(), value, 'setAttributeNS'), ...r); });
  hook(Element.prototype, 'setAttributeNode', 'value', function (call, node) { attr(this, node.namespaceURI, node.localName, node.value, 'setAttributeNode'); return call(node); });
  hook(Document.prototype, 'write', 'value', function (call, ...parts) { return parts.every(is.TrustedHTML) ? call(...parts) : call(sink('TrustedHTML', parts.map(String).join(''), 'Document write', "execute 'write' on 'Document'")); });
  for (const [C, key, kind] of [[HTMLIFrameElement, 'srcdoc', 'TrustedHTML'], [HTMLEmbedElement, 'src', 'TrustedScriptURL'], [HTMLObjectElement, 'data', 'TrustedScriptURL']])
    hook(C.prototype, key, 'set', function (call, v) { return call(sink(kind, v, `${C.name} ${key}`, `set the '${key}' property on '${C.name}'`)); });
  hook(TrustedTypePolicyFactory.prototype, 'createPolicy', 'value', function (call, ...a) {
    if (!a.length || typeof a[0] === 'symbol') return call(...a); const name = String(a[0]), prefix = "Failed to execute 'createPolicy' on 'TrustedTypePolicyFactory': Policy ";
    if (made.has(name) && (name === 'default' || mode() === 'names2')) throw new TypeError(`${prefix}with name "${name}" already exists.`);
    let policy;
    try { policy = call(name, ...a.slice(1)); } catch (e) {
      if (!/Content Security Policy disallows/.test(e.message)) throw e;
      violate('trusted-types', 'trusted-types-policy', name, mode() === 'names2' ? 'trusted-types a dup' : "trusted-types a dup default n1 'allow-duplicates'; require-trusted-types-for 'script'");
      throw new TypeError(`${prefix}"${name}" disallowed.`);
    }
    made.add(name); if (name === 'default') defaults = a[1] || {}; return policy;
  });
})();
