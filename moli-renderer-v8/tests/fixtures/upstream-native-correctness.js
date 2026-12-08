(async () => {
    const results = {};
    const check = (name, test) => {
        try { results[name] = test(); }
        catch (error) { results[name] = String(error); }
    };
    const ns = 'urn:moli:fixture';
    const reflects = (tag, key, foreignValue, nativeValue, before, after) => {
        const element = document.createElement(tag);
        element.setAttributeNS(ns, key, foreignValue);
        const initial = element[key];
        const ordinary = element.getAttribute(key);
        element.setAttributeNS(null, key, nativeValue);
        const observed = {initial, after: element[key], ordinary, foreign: element.getAttributeNS(ns, key)};
        return initial === before && observed.after === after && ordinary === foreignValue &&
            observed.foreign === foreignValue ? true : observed;
    };
    check('classListReadWrite', () => {
        const el = document.createElement('div');
        el.setAttributeNS(ns, 'class', 'foreign');
        const list = el.classList;
        const initial = list.length === 0 && list.value === '' && !list.contains('foreign');
        list.remove('foreign');
        const unchanged = el.getAttributeNS(null, 'class') === null;
        el.setAttributeNS(null, 'class', 'one two one');
        return initial && unchanged && list.value === 'one two one' && [...list].join(' ') === 'one two' &&
            el.getAttributeNS(ns, 'class') === 'foreign';
    });
    check('relList', () => {
        const el = document.createElement('a');
        el.setAttributeNS(ns, 'rel', 'nofollow');
        const before = el.relList.length;
        el.setAttributeNS(null, 'rel', 'noopener');
        return before === 0 && el.relList.value === 'noopener' && el.getAttributeNS(ns, 'rel') === 'nofollow';
    });
    check('ordinaryTokenMutations', () => {
        const el = document.createElement('div');
        const list = el.classList;
        list.add('one', 'two', 'one');
        list.toggle('three', true);
        list.replace('two', 'four');
        return list.value === 'one four three' && [...list].join(' ') === 'one four three' &&
            el.getAttributeNS(null, 'class') === 'one four three';
    });
    check('canvasWidth', () => reflects('canvas', 'width', '12', '424', 300, 424));
    check('canvasHeight', () => reflects('canvas', 'height', '69', '198', 150, 198));
    check('offscreenDimensions', () => {
        const canvas = document.createElement('canvas');
        canvas.setAttributeNS(ns, 'width', '12');
        canvas.setAttributeNS(ns, 'height', '69');
        canvas.setAttributeNS(null, 'height', '198');
        const offscreen = canvas.transferControlToOffscreen();
        return offscreen.width === 300 && offscreen.height === 198;
    });
    check('imageLoading', () => reflects('img', 'loading', 'lazy', 'lazy', 'eager', 'lazy'));
    check('iframeLoading', () => reflects('iframe', 'loading', 'lazy', 'lazy', 'eager', 'lazy'));
    check('trackKind', () => reflects('track', 'kind', 'captions', 'metadata', 'subtitles', 'metadata'));
    check('prototypeAndReceiver', () => {
        const descriptors = [
            [DOMTokenList.prototype, 'value'], [HTMLCanvasElement.prototype, 'width'],
            [HTMLImageElement.prototype, 'loading'], [HTMLIFrameElement.prototype, 'loading'],
            [HTMLTrackElement.prototype, 'kind'],
        ];
        return descriptors.every(([proto, key]) => {
            const d = Object.getOwnPropertyDescriptor(proto, key);
            if (!d?.enumerable || !d.configurable || typeof d.get !== 'function' || typeof d.set !== 'function') return false;
            try { d.get.call({}); }
            catch (error) { return error instanceof TypeError; }
            return false;
        });
    });
    check('crossRealmReceivers', () => {
        const frame = document.body.appendChild(document.createElement('iframe'));
        const child = frame.contentDocument;
        const canvas = child.createElement('canvas');
        canvas.setAttributeNS(ns, 'width', '12');
        canvas.setAttributeNS(null, 'width', '222');
        const token = child.createElement('div');
        token.setAttributeNS(ns, 'class', 'foreign');
        token.setAttributeNS(null, 'class', 'native');
        const width = Object.getOwnPropertyDescriptor(HTMLCanvasElement.prototype, 'width').get;
        const value = Object.getOwnPropertyDescriptor(DOMTokenList.prototype, 'value').get;
        return width.call(canvas) === 222 && value.call(token.classList) === 'native';
    });

    const host = document.body.appendChild(document.createElement('div'));
    const slot = host.attachShadow({mode: 'open'}).appendChild(document.createElement('slot'));
    slot.append(document.createComment('fallback'), 'text', document.createElement('span'));
    host.append(document.createComment('light'));
    check('slotFallbackAndElements', () => slot.assignedNodes().length === 0 &&
        slot.assignedNodes({flatten: true}).map(node => node.nodeType).join() === '3,1' &&
        slot.assignedElements({flatten: true})[0] === slot.lastChild);
    check('nestedSlotFallback', () => {
        const el = document.createElement('div');
        const root = el.attachShadow({mode: 'open'});
        root.innerHTML = '<slot><slot name="nested"><!--skip-->fallback</slot></slot>';
        const outer = root.firstChild;
        if (outer.assignedNodes({flatten: true}).map(node => node.textContent).join() !== 'fallback') return false;
        const assigned = el.appendChild(document.createElement('span'));
        assigned.slot = 'nested';
        return outer.assignedNodes({flatten: true})[0] === assigned && assigned.assignedSlot === outer.firstChild;
    });
    check('manualSlot', () => {
        const el = document.createElement('div');
        const manual = el.attachShadow({mode: 'open', slotAssignment: 'manual'}).appendChild(document.createElement('slot'));
        const text = el.appendChild(document.createTextNode('manual'));
        const comment = el.appendChild(document.createComment('skip'));
        manual.assign(text);
        try { manual.assign(comment); }
        catch (error) { return error instanceof TypeError && manual.assignedNodes()[0] === text && text.assignedSlot === manual; }
        return false;
    });
    check('slotCDATA', () => {
        const xml = document.implementation.createDocument('http://www.w3.org/1999/xhtml', 'div');
        const root = xml.documentElement.attachShadow({mode: 'open'});
        const xmlSlot = root.appendChild(xml.createElementNS('http://www.w3.org/1999/xhtml', 'slot'));
        const fallback = xmlSlot.appendChild(xml.createCDATASection('fallback'));
        if (xmlSlot.assignedNodes({flatten: true})[0] !== fallback) return false;
        const text = xml.documentElement.appendChild(xml.createCDATASection('assigned'));
        return xmlSlot.assignedNodes()[0] === text && text.assignedSlot === xmlSlot;
    });

    const makeStyledRoot = () => {
        const el = document.body.appendChild(document.createElement('article'));
        const root = el.attachShadow({mode: 'open'});
        root.innerHTML = '<style>:host, .target { z-index: 1 }</style><div class="target"></div>';
        return {el, root, style: root.firstChild, target: root.lastChild};
    };
    const indices = ({el, target}) => [getComputedStyle(el).zIndex, getComputedStyle(target).zIndex].join();
    check('shadowStylesheetRemoval', () => {
        const first = makeStyledRoot(), second = makeStyledRoot();
        const before = [indices(first), indices(second)].join('|');
        first.style.remove();
        const after = [indices(first), indices(second)].join('|');
        first.root.prepend(first.style);
        const reconnected = indices(first);
        return before === '1,1|1,1' && after === 'auto,auto|1,1' && reconnected === '1,1';
    });
    check('documentStylesheetRemoval', () => {
        const el = document.body.appendChild(document.createElement('div'));
        el.className = 'document-style-fixture';
        const style = document.head.appendChild(document.createElement('style'));
        style.textContent = '.document-style-fixture { z-index: 2 }';
        const before = getComputedStyle(el).zIndex;
        style.remove();
        return before === '2' && getComputedStyle(el).zIndex === 'auto';
    });

    let slotChanges = 0;
    slot.addEventListener('slotchange', () => slotChanges++);
    await new Promise(resolve => setTimeout(resolve, 0));
    const beforeComment = slotChanges;
    host.append(document.createComment('irrelevant'));
    await new Promise(resolve => setTimeout(resolve, 0));
    const beforeText = slotChanges;
    host.append(document.createTextNode('assigned'));
    await new Promise(resolve => setTimeout(resolve, 0));
    const assigned = slot.assignedNodes().length;
    results.slotchange = beforeComment === beforeText && slotChanges === beforeText + 1 && assigned === 1
        ? true : [beforeComment, beforeText, slotChanges, assigned];
    globalThis.upstreamNativeCorrectness = results;
})().catch(error => { globalThis.upstreamNativeCorrectness = {error: String(error)}; });
