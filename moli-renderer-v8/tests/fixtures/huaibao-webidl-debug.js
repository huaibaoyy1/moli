(async () => {
    const outcome = { tests: {} };
    const check = (name, value) => { outcome.tests[name] = value === true; };
    const testError = fn => {
        try { fn(); return null; }
        catch (error) { return [error.name, error.message]; }
    };
    const shape = fn => ({
        name: fn.name,
        length: fn.length,
        ownKeys: Reflect.ownKeys(fn).map(String),
        ownPrototype: Object.hasOwn(fn, 'prototype'),
        missingPrototypeValue: fn.prototype === undefined,
        ordinaryFunctionParent: Object.getPrototypeOf(fn) === Function.prototype,
        constructible: testError(() => Reflect.construct(Object, [], fn)) === null,
        source: Function.prototype.toString.call(fn),
    });
    const descFlags = d => [d.enumerable, d.configurable, d.writable ?? null];
    const cssProto = CSSCounterStyleRule.prototype;
    const svgProto = SVGAnimationElement.prototype;
    const css = Object.getOwnPropertyDescriptors(cssProto).symbols;
    const svg = Object.getOwnPropertyDescriptors(svgProto).beginElement;
    const { get, set } = css;
    const method = svg.value;
    const signature = () => ({ get: shape(get), set: shape(set), method: shape(method), css: descFlags(css), svg: descFlags(svg) });
    const originalShape = signature();
    outcome.shape = originalShape;
    outcome.renderer = navigator.userAgent;
    outcome.debugAvailable = typeof globalThis.huaibao?.webidl?.webidlinstall === 'function';
    check('originalNoPrototype', ['get', 'set', 'method'].every(k =>
        !originalShape[k].ownPrototype && originalShape[k].missingPrototypeValue && !originalShape[k].constructible));
    if (!outcome.debugAvailable) {
        globalThis.huaibaoWebIdlDebugResult = outcome;
        return;
    }
    check('groupedNames', typeof huaibao.webidl.webidlrestore === 'function' && !Object.hasOwn(huaibao, 'webidlinstall') &&
        huaibao.webidl.webidlinstall.length === 2 && huaibao.webidl.webidlrestore.length === 1);


    const sheet = new CSSStyleSheet();
    sheet.replaceSync('@counter-style shape-test {system: cyclic; symbols: "x";}');
    const instance = sheet.cssRules[0];
    const svgRoot = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    const animation = document.createElementNS('http://www.w3.org/2000/svg', 'animate');
    svgRoot.appendChild(animation);
    document.body.appendChild(svgRoot);
    const bad = () => [testError(() => get.call({})), testError(() => set.call({}, 'x')), testError(() => method.call({}))];
    const invalidBefore = bad();
    outcome.illegalReceiver = invalidBefore;
    set.call(instance, 'native seed');
    check('nativeBeforeRegistration', get.call(instance) === 'native seed' && method.call(animation) === undefined);

    const cssKeys = Reflect.ownKeys(cssProto);
    const svgKeys = Reflect.ownKeys(svgProto);
    const values = new WeakMap();
    const marker = new Error('fixture marker');
    const calls = [];
    let getterThrows = false;
    let useUndefined = false;
    const getToken = huaibao.webidl.webidlinstall(get, function () {
        calls.push(['get', this === instance, arguments.length]);
        if (getterThrows) throw marker;
        if (useUndefined) return undefined;
        return values.get(this) ?? 'js seed';
    });
    const setToken = huaibao.webidl.webidlinstall(set, function (value) {
        calls.push(['set', this === instance, arguments.length]);
        values.set(this, value);
        return 123;
    });
    const methodToken = huaibao.webidl.webidlinstall(method, function () {
        calls.push(['method', this === animation, arguments.length]);
        return 123;
    });
    const newCss = Object.getOwnPropertyDescriptors(cssProto).symbols;
    const newSvg = Object.getOwnPropertyDescriptors(svgProto).beginElement;
    check('sameFunctions', newCss.get === get && newCss.set === set && newSvg.value === method);
    const installedShape = { get: shape(newCss.get), set: shape(newCss.set), method: shape(newSvg.value), css: descFlags(newCss), svg: descFlags(newSvg) };
    outcome.installedShape = installedShape;
    check('sameShape', JSON.stringify(originalShape) === JSON.stringify(installedShape));
    check('samePrototypePropertyOrder', cssKeys.every((k, i) => Reflect.ownKeys(cssProto)[i] === k) && svgKeys.every((k, i) => Reflect.ownKeys(svgProto)[i] === k));
    check('stillNotConstructible', testError(() => new newCss.get())?.[0] === 'TypeError' && testError(() => new newCss.set())?.[0] === 'TypeError' && testError(() => new method())?.[0] === 'TypeError');
    check('duplicateRejected', testError(() => huaibao.webidl.webidlinstall(get, () => 'duplicate'))?.[0] === 'TypeError');
    check('unsupportedRejected', [() => 0, CSSCounterStyleRule]
        .every(fn => testError(() => huaibao.webidl.webidlinstall(fn, () => 0))?.[0] === 'TypeError'));
    check('illegalReceiverPreserved', calls.length === 0 && invalidBefore.every(err => err?.[0] === 'TypeError') &&
        JSON.stringify(invalidBefore) === JSON.stringify(bad()) && calls.length === 0);
    check('getterUsesOriginalSavedReference', get.call(instance, 'ignored') === 'js seed');
    check('setterUsesOriginalSavedReference', set.call(instance, 'override value', 'ignored') === undefined && instance.symbols === 'override value');
    check('setterAssignment', (instance.symbols = 'assigned') === 'assigned' && get.call(instance) === 'assigned');
    check('methodUsesSameBindingForCallAndApply', method.call(animation, 42) === 123 && animation.beginElement() === 123 && method.apply(animation, [42]) === 123);
    check('argumentAndThisContracts', calls.every(([kind, receiver, argc]) => receiver && (kind === 'method' || argc === (kind === 'set' ? 1 : 0))) && calls.filter(([kind]) => kind === 'method').map(([, , argc]) => argc).join() === '1,0,1');
    getterThrows = true;
    let thrown;
    try { get.call(instance); } catch (error) { thrown = error; }
    check('exactJsExceptionWithoutFallback', thrown === marker);
    getterThrows = false;
    useUndefined = true;
    check('undefinedDoesNotFallback', get.call(instance) === undefined);
    useUndefined = false;
    check('nonTargetSiblingUnchanged', instance.suffix === 'native seed' && animation.endElement() === undefined);

    const iframe = document.createElement('iframe');
    const loaded = new Promise(resolve => iframe.addEventListener('load', resolve, {once: true}));
    iframe.src = '/child';
    document.body.appendChild(iframe);
    await loaded;
    const child = iframe.contentWindow;
    const childCss = Object.getOwnPropertyDescriptor(child.CSSCounterStyleRule.prototype, 'symbols');
    const childSheet = new child.CSSStyleSheet();
    childSheet.replaceSync('@counter-style child-test {system: cyclic; symbols: "c";}');
    const childInstance = childSheet.cssRules[0];
    childCss.set.call(childInstance, 'child native');
    check('borrowedAccessPreservesCrossRealmReceiver', get.call(childInstance) === 'child native');
    check('childRegistrationStateIndependent', childCss.get.call(childInstance) === 'child native' &&
        child.huaibao.webidl.webidlrestore(getToken) === false);
    check('foreignTargetAndCallbackRejected',
        testError(() => huaibao.webidl.webidlinstall(childCss.get, () => 0))?.[0] === 'TypeError' &&
        testError(() => huaibao.webidl.webidlinstall(get, child.Function.prototype))?.[0] === 'TypeError');
    check('factoryRejectsForeignCallback',
        testError(() => huaibao.webidl.createFunction({name: 'foreign'}, child.fixtureOverride))?.[0] === 'TypeError');
    const childFunction = child.huaibao.webidl.createFunction({name: 'childFunction'}, child.fixtureOverride);
    check('factoryUsesChildRealm', Object.getPrototypeOf(childFunction) === child.Function.prototype &&
        Function.prototype.toString.call(childFunction) === 'function childFunction() { [native code] }' && childFunction() === 'child override');
    const childToken = child.huaibao.webidl.webidlinstall(childCss.get, child.fixtureOverride);
    check('childOverrideUsesOwnRealm', childCss.get.call(childInstance) === 'child override' && get.call(instance) === 'assigned');
    check('restoreIsSingleUse', huaibao.webidl.webidlrestore(getToken) === true && huaibao.webidl.webidlrestore(getToken) === false &&
        huaibao.webidl.webidlrestore(setToken) === true && huaibao.webidl.webidlrestore(methodToken) === true && huaibao.webidl.webidlrestore(childToken) === false);
    check('restoreUsesOriginalNativeState', get.call(instance) === 'native seed' && method.call(animation) === undefined &&
        Object.getOwnPropertyDescriptors(cssProto).symbols.get === get && Object.getOwnPropertyDescriptors(svgProto).beginElement.value === method);
    const next = huaibao.webidl.webidlinstall(get, () => 'again');
    check('staleTokenCannotRestoreNewRegistration', huaibao.webidl.webidlrestore(getToken) === false && get.call(instance) === 'again' && huaibao.webidl.webidlrestore(next) === true);
    check('childRestoreIndependentAfterParentRestore', childCss.get.call(childInstance) === 'child override' &&
        child.huaibao.webidl.webidlrestore(childToken) === true && childCss.get.call(childInstance) === 'child native');
    iframe.remove();

    const suffix = Object.getOwnPropertyDescriptor(cssProto, 'suffix');
    const prefix = Object.getOwnPropertyDescriptor(cssProto, 'prefix');
    const end = svgProto.endElement;
    const scoped = new WeakMap();
    const suffixGet = huaibao.webidl.webidlinstall(suffix.get, function () { return scoped.get(this) ?? 'suffix'; });
    const suffixSet = huaibao.webidl.webidlinstall(suffix.set, function (value) { scoped.set(this, value); });
    const prefixGet = huaibao.webidl.webidlinstall(prefix.get, () => 'prefix');
    const endToken = huaibao.webidl.webidlinstall(end, value => value * 2);
    suffix.set.call(instance, 'custom');
    check('unlistedBulkMembersIndependent', suffix.get.call(instance) === 'custom' && prefix.get.call(instance) === 'prefix' && get.call(instance) === 'native seed');
    check('unlistedMethodUsesSavedFunction', end.call(animation, 21) === 42 && svgProto.endElement === end);
    check('unlistedIllegalReceiver', testError(() => suffix.get.call({}))?.[1] === 'Illegal invocation' && testError(() => end.call({}))?.[1] === 'Illegal invocation');
    check('unlistedBulkRestore', [suffixGet, suffixSet, prefixGet, endToken].every(token => huaibao.webidl.webidlrestore(token)) && suffix.get.call(instance) === 'native seed');

    const typed = Element.prototype.hasPointerCapture;
    const typedBefore = testError(() => typed.call({}, 9));
    const element = document.createElement('div');
    let typedCalls = 0;
    const typedToken = huaibao.webidl.webidlinstall(typed, function (value) { typedCalls++; return this === element && value === 9; });
    check('generatedReceiverCheckRetained', JSON.stringify(typedBefore) === JSON.stringify(testError(() => typed.call({}, 9))) && typedBefore?.[0] === 'TypeError' && typedCalls === 0);
    check('generatedTypedMethodCanBeReplaced', typed.call(element, 9) === true && element.hasPointerCapture === typed && typedCalls === 1);
    check('generatedTypedMethodRestores', huaibao.webidl.webidlrestore(typedToken) && typed.call(element, 9) === false);
    const read = Blob.prototype.text;
    const blob = new Blob(['native']);
    const describe = error => [error.name, error.message];
    const blobError = await read.call({}).catch(describe);
    let blobCalls = 0;
    const blobToken = huaibao.webidl.webidlinstall(read, function () { blobCalls++; return this === blob ? 'mock' : 'wrong receiver'; });
    const rejected = read.call({});
    check('promiseInvalidReceiverKeepsContract', rejected instanceof Promise &&
        JSON.stringify(await rejected.catch(describe)) === JSON.stringify(blobError) && blobCalls === 0);
    const mock = read.call(blob);
    check('promiseReturnRemainsPromise', mock instanceof Promise && await mock === 'mock' && blobCalls === 1);
    check('promiseRestore', huaibao.webidl.webidlrestore(blobToken) && await read.call(blob) === 'native');
    check('unmanagedIntrinsicFailsClosed', testError(() => huaibao.webidl.webidlinstall(Array.prototype.push, () => 'mock'))?.[0] === 'TypeError');
    globalThis.huaibaoWebIdlDebugResult = outcome;
})().catch(error => { globalThis.huaibaoWebIdlDebugResult = {error: String(error), stack: error.stack}; });
