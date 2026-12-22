use super::*;

#[test]
fn svg_filter_interfaces_preserve_native_inheritance_and_realm_contracts() {
    let mut vm = new_storage_page_task_executor_test_vm("https://svg-filter-interfaces.test/");
    vm.eval("document.body.innerHTML = '<iframe id=child></iframe>'")
        .unwrap();
    assert_eq!(vm.eval(r#"(() => {
  const assert = (ok, message) => { if (!ok) throw Error(message); };
  const ns = 'http://www.w3.org/2000/svg';
  const child = document.getElementById('child').contentWindow;
  const detached = document.implementation.createHTMLDocument('');
  const xml = new DOMParser().parseFromString('<svg xmlns="' + ns + '"/>', 'image/svg+xml');
  for (const [name, parentName] of [["SVGFEComponentTransferElement","SVGElement"],["SVGFEFloodElement","SVGElement"],["SVGFEImageElement","SVGElement"],["SVGFEMergeElement","SVGElement"],["SVGFEMergeNodeElement","SVGElement"],["SVGFETileElement","SVGElement"]]) {
    for (const w of [window, child]) {
      const C = w[name], parent = w[parentName];
      assert(typeof C === 'function' && C.name === name, name + ' exposed');
      assert(Object.getPrototypeOf(C.prototype) === parent.prototype, name + ' prototype inheritance');
      assert(Object.getPrototypeOf(C) === parent, name + ' interface inheritance');
      let error;
      try { new C(); } catch (caught) { error = caught; }
      assert(error instanceof w.TypeError, name + ' illegal constructor realm');
    }
  }
  const nodeType = Object.getOwnPropertyDescriptor(Node.prototype, 'nodeType').get;
  for (const [tag, name] of [["feComponentTransfer","SVGFEComponentTransferElement"],["feFlood","SVGFEFloodElement"],["feImage","SVGFEImageElement"],["feMerge","SVGFEMergeElement"],["feMergeNode","SVGFEMergeNodeElement"],["feTile","SVGFETileElement"]]) {
    for (const [doc, w] of [[document, window], [child.document, child], [detached, window], [xml, window]]) {
      const element = doc.createElementNS(ns, tag), C = w[name];
      assert(element instanceof C && element instanceof w.SVGElement && element instanceof w.Node, tag + ' native factory brand');
      assert(Object.getPrototypeOf(element) === C.prototype && element.constructor === C, tag + ' factory prototype');
      assert(Object.prototype.toString.call(element) === '[object ' + name + ']', tag + ' native tag');
      assert(element.cloneNode(false) instanceof C, tag + ' cloned brand');
      assert(doc.importNode(element, false) instanceof C, tag + ' imported brand');
      element.setAttribute('data-test', 'value');
      assert(element.getAttribute('data-test') === 'value' && nodeType.call(element) === 1, tag + ' inherited DOM behavior');
      for (const receiver of [Object.create(element), new Proxy(element, {})]) {
        let error;
        try { nodeType.call(receiver); } catch (caught) { error = caught; }
        assert(error instanceof TypeError, tag + ' rejects forged native identity');
      }
      assert(!(doc.createElement(tag) instanceof C), tag + ' namespace-sensitive factory');
    }
    const parsed = new DOMParser().parseFromString('<svg xmlns="' + ns + '"><' + tag + '/></svg>', 'image/svg+xml');
    assert(parsed.documentElement.firstElementChild instanceof window[name], tag + ' parsed XML brand');
  }
  return true;
})()"#).unwrap(), "true");
}

#[test]
fn svg_filter_set_std_deviation_writes_the_existing_native_attribute() {
    let mut vm = new_storage_page_task_executor_test_vm("https://svg-filter-std-deviation.test/");
    assert_eq!(vm.eval(r#"(() => {
  const ns = 'http://www.w3.org/2000/svg';
  const gaussian = document.createElementNS(ns, 'feGaussianBlur');
  const shadow = document.createElementNS(ns, 'feDropShadow');
  gaussian.setStdDeviation(2.5, 3.25);
  shadow.setStdDeviation(4.5, 5.25);
  if (gaussian.getAttribute('stdDeviation') !== '2.5 3.25') return false;
  if (shadow.getAttribute('stdDeviation') !== '4.5 5.25') return false;
  const gaussianX = gaussian.stdDeviationX, gaussianY = gaussian.stdDeviationY;
  const shadowX = shadow.stdDeviationX, shadowY = shadow.stdDeviationY;
  if (gaussianX.baseVal !== 2.5 || gaussianY.animVal !== 3.25) return false;
  if (shadowX.baseVal !== 4.5 || shadowY.animVal !== 5.25) return false;
  if (gaussian.setStdDeviation(1, 2) !== undefined) return false;
  if (gaussianX.baseVal !== 1 || gaussianY.animVal !== 2) return false;
  if (gaussianX !== gaussian.stdDeviationX || gaussianY !== gaussian.stdDeviationY) return false;
  let error;
  try { SVGFEGaussianBlurElement.prototype.setStdDeviation.call({}); } catch (caught) { error = caught; }
  return error instanceof TypeError && error.message === 'Illegal invocation';
})()"#).unwrap(), "true");
}

#[test]
fn svg_filter_scalar_attributes_use_live_animated_numbers() {
    let mut vm = new_storage_page_task_executor_test_vm("https://svg-filter-numeric.test/");
    assert_eq!(vm.eval(r#"(() => {
  const assert = (ok, message) => { if (!ok) throw Error(message); };
  const ns = 'http://www.w3.org/2000/svg';
  const create = tag => document.createElementNS(ns, tag);
  const offset = create('feOffset');
  offset.setAttribute('dx', '4.5');
  offset.setAttribute('dy', '-2.25');
  const dx = offset.dx, dy = offset.dy;
  assert(dx.baseVal === 4.5 && dx.animVal === 4.5, 'offset dx value');
  assert(dy.baseVal === -2.25 && dy.animVal === -2.25, 'offset dy value');
  assert(dx === offset.dx && dy === offset.dy, 'offset object identity');
  offset.setAttribute('dx', '6.25');
  assert(offset.dx.baseVal === 6.25 && offset.dx === dx, 'offset attribute refresh');

  const shadow = create('feDropShadow');
  shadow.setAttribute('dx', '1.5');
  assert(shadow.dx.baseVal === 1.5 && shadow.dx === shadow.dx, 'drop shadow dx');

  const composite = create('feComposite');
  for (const [name, value] of [['k1', '0.1'], ['k2', '0.2'], ['k3', '0.3'], ['k4', '0.4']]) composite.setAttribute(name, value);
  assert(composite.k1.baseVal === Math.fround(0.1) && composite.k4.animVal === Math.fround(0.4), 'composite coefficients');

  const convolve = create('feConvolveMatrix');
  for (const [name, value] of [['divisor', '2'], ['bias', '-0.5'], ['targetX', '3'], ['targetY', '4']]) convolve.setAttribute(name, value);
  assert(convolve.divisor.baseVal === 2 && convolve.bias.baseVal === -0.5, 'convolve scalar values');
  assert(convolve.targetX.baseVal === 3 && convolve.targetY.animVal === 4, 'convolve target values');

  const lighting = create('feSpecularLighting');
  lighting.setAttribute('surfaceScale', '7');
  lighting.setAttribute('specularConstant', '0.6');
  lighting.setAttribute('specularExponent', '12');
  assert(lighting.surfaceScale.baseVal === 7 && lighting.specularConstant.baseVal === Math.fround(0.6) && lighting.specularExponent.baseVal === 12, 'lighting values');

  const spot = create('feSpotLight');
  spot.setAttribute('specularExponent', '9');
  spot.setAttribute('limitingConeAngle', '30');
  assert(spot.specularExponent.baseVal === 9 && spot.limitingConeAngle.baseVal === 30, 'spot values');

  const turbulence = create('feTurbulence');
  turbulence.setAttribute('numOctaves', '4');
  turbulence.setAttribute('seed', '11');
  assert(turbulence.numOctaves.baseVal === 4 && turbulence.seed.baseVal === 11, 'turbulence values');
  let error;
  try { Object.getOwnPropertyDescriptor(SVGFEOffsetElement.prototype, 'dx').get.call({}); } catch (caught) { error = caught; }
  return error instanceof TypeError && error.message === 'Illegal invocation';
})()"#).unwrap(), "true");
}
