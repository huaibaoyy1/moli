(async () => {
    const results = {};
    const ns = 'urn:moli:reflection-write';
    const native = (el, key) => el.getAttributeNS(null, key);
    const foreign = (el, key) => el.getAttributeNS(ns, key);
    const check = (name, test) => {
        try { results[name] = test(); }
        catch (error) { results[name] = String(error); }
    };
    const equal = (actual, expected) => JSON.stringify(actual) === JSON.stringify(expected) ? true : actual;
    const delay = () => new Promise(resolve => setTimeout(resolve, 0));

    for (const order of ['foreignOnly', 'foreignFirst', 'nativeFirst', 'foreignEqualValue']) {
        check(`canvas_${order}`, () => {
            const canvas = document.createElement('canvas');
            if (order === 'nativeFirst') canvas.setAttributeNS(null, 'width', '9');
            const original = order === 'foreignEqualValue' ? '17' : '12';
            canvas.setAttributeNS(ns, 'width', original);
            if (order === 'foreignFirst') canvas.setAttributeNS(null, 'width', '9');
            canvas.width = 17;
            return equal([native(canvas, 'width'), foreign(canvas, 'width'), canvas.width], ['17', original, 17]);
        });
    }
    check('qualifiedNameSetter', () => {
        const el = document.createElement('div');
        el.setAttributeNS(ns, 'title', 'foreign');
        el.setAttributeNS(null, 'title', 'native');
        el.setAttribute('title', 'qualified');
        return equal([el.getAttribute('title'), native(el, 'title'), foreign(el, 'title')], ['qualified', 'native', 'qualified']);
    });
    check('qualifiedNameRemovalAndToggle', () => {
        const el = document.createElement('track');
        el.setAttributeNS(ns, 'default', 'foreign');
        el.setAttributeNS(null, 'default', 'native');
        el.removeAttribute('default');
        const afterRemove = [native(el, 'default'), foreign(el, 'default')];
        const toggle = el.toggleAttribute('default');
        return equal([afterRemove, toggle, native(el, 'default')], [['native', null], false, null]);
    });
    check('stringReflectionReadback', () => {
        const el = document.createElement('div');
        el.setAttributeNS(ns, 'title', 'foreign');
        const before = el.title;
        el.title = 'native';
        return equal([before, el.title, native(el, 'title'), foreign(el, 'title')], ['', 'native', 'native', 'foreign']);
    });
    check('booleanReflectionWriteAndRemove', () => {
        const el = document.createElement('track');
        el.setAttributeNS(ns, 'default', 'foreign');
        const before = el.default;
        el.default = true;
        const enabled = [el.default, native(el, 'default'), foreign(el, 'default')];
        el.default = false;
        return equal([before, enabled, el.default, native(el, 'default'), foreign(el, 'default')],
            [false, [true, '', 'foreign'], false, null, 'foreign']);
    });
    check('nullableReflectionWriteAndRemove', () => {
        const el = document.createElement('div');
        el.setAttributeNS(ns, 'aria-label', 'foreign');
        const before = el.ariaLabel;
        el.ariaLabel = 'label';
        const set = [el.ariaLabel, native(el, 'aria-label'), foreign(el, 'aria-label')];
        el.ariaLabel = null;
        return equal([before, set, el.ariaLabel, native(el, 'aria-label'), foreign(el, 'aria-label')],
            [null, ['label', 'label', 'foreign'], null, null, 'foreign']);
    });
    check('classListWrites', () => {
        const el = document.createElement('div');
        el.setAttributeNS(ns, 'class', 'foreign');
        el.classList.add('one');
        el.classList.value = 'one two two';
        el.classList.replace('two', 'three');
        return equal([el.classList.value, [...el.classList], native(el, 'class'), foreign(el, 'class')],
            ['one three', ['one', 'three'], 'one three', 'foreign']);
    });
    for (const [tag, key, initial, value] of [['img', 'loading', 'eager', 'lazy'], ['iframe', 'loading', 'eager', 'lazy'], ['track', 'kind', 'captions', 'metadata']]) {
        check(`${tag}_${key}`, () => {
            const el = document.createElement(tag);
            el.setAttributeNS(ns, key, initial);
            el[key] = value;
            return equal([native(el, key), foreign(el, key), el[key]], [value, initial, value]);
        });
    }
    check('observerNamespaceAndOldValue', () => {
        const canvas = document.createElement('canvas');
        canvas.setAttributeNS(ns, 'width', '12');
        const list = [];
        const observer = new MutationObserver(records => list.push(...records));
        observer.observe(canvas, {attributes: true, attributeOldValue: true});
        canvas.width = 17;
        canvas.width = 21;
        canvas.width = 21;
        const records = observer.takeRecords().map(r => [r.attributeName, r.attributeNamespace, r.oldValue]);
        observer.disconnect();
        return equal([records, list.length, foreign(canvas, 'width')],
            [[['width', null, null], ['width', null, '17'], ['width', null, '21']], 0, '12']);
    });
    check('customElementReactionOrder', () => {
        const calls = [];
        class ReflectedProbe extends HTMLElement {
            static observedAttributes = ['class'];
            attributeChangedCallback(name, oldValue, value) { calls.push([name, oldValue, value]); }
        }
        customElements.define('reflected-write-probe', ReflectedProbe);
        const el = document.createElement('reflected-write-probe');
        el.setAttributeNS(ns, 'class', 'foreign');
        calls.length = 0;
        calls.push('before');
        el.className = 'one';
        calls.push('middle');
        el.className = 'two';
        calls.push('after');
        return equal([calls, native(el, 'class'), foreign(el, 'class')],
            [['before', ['class', null, 'one'], 'middle', ['class', 'one', 'two'], 'after'], 'two', 'foreign']);
    });
    check('setterReceiverAndConversion', () => {
        const setter = Object.getOwnPropertyDescriptor(HTMLCanvasElement.prototype, 'width').set;
        const el = document.createElement('canvas');
        let calls = 0;
        setter.call(el, {valueOf() { calls++; return 23; }});
        let badReceiver = false;
        try { setter.call({}, 12); }
        catch (error) { badReceiver = error instanceof TypeError; }
        return equal([badReceiver, calls, el.width, native(el, 'width')], [true, 1, 23, '23']);
    });
    check('crossRealmCanvasSetter', () => {
        const frame = document.body.appendChild(document.createElement('iframe'));
        const canvas = frame.contentDocument.createElement('canvas');
        canvas.setAttributeNS(ns, 'width', '12');
        Object.getOwnPropertyDescriptor(HTMLCanvasElement.prototype, 'width').set.call(canvas, 27);
        return equal([native(canvas, 'width'), foreign(canvas, 'width'), canvas.width], ['27', '12', 27]);
    });

    const host = document.body.appendChild(document.createElement('div'));
    const root = host.attachShadow({mode: 'open'});
    root.innerHTML = '<slot></slot><slot name="alternate"></slot>';
    const leaf = host.appendChild(document.createElement('span'));
    const alternate = root.lastChild;
    await delay();
    let slotChanges = 0;
    alternate.addEventListener('slotchange', () => slotChanges++);
    leaf.slot = 'alternate';
    await delay();
    results.slotPropertyFollowup = equal([leaf.assignedSlot === alternate, slotChanges], [true, 1]);

    const frame = document.body.appendChild(document.createElement('iframe'));
    frame.srcdoc = '<!doctype html><title>reflected content</title>';
    for (let i = 0; i < 8 && frame.contentDocument?.title !== 'reflected content'; i++) await delay();
    results.iframeSrcdocFollowup = equal([frame.contentDocument?.title, native(frame, 'srcdoc')],
        ['reflected content', '<!doctype html><title>reflected content</title>']);

    const script = document.body.appendChild(document.createElement('script'));
    script.src = new URL('/reflected-script.js', location.href).href;
    for (let i = 0; i < 40 && globalThis.reflectedScriptRan !== true; i++) {
        await new Promise(resolve => setTimeout(resolve, 20));
    }
    results.scriptSrcFollowup = globalThis.reflectedScriptRan === true;
    globalThis.reflectedAttributeWriteResult = results;
})().catch(error => { globalThis.reflectedAttributeWriteResult = {error: String(error)}; });
