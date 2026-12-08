(async () => {
    const cases = [];
    const foreign = 'urn:moli-upstream-audit';

    /** 核验预期与实测；不符时抛错，用例名和实际值可供定位。 */
    function equal(name, actual, expected) {
        if (JSON.stringify(actual) !== JSON.stringify(expected)) {
            throw new Error(name + ': ' + JSON.stringify(actual) + ' != ' + JSON.stringify(expected));
        }
        cases.push(name);
    }

    const host = document.createElement('div');
    document.body.append(host);
    const root = host.attachShadow({ mode: 'closed' });
    const fallback = document.createElement('slot');
    const named = document.createElement('slot');
    const child = document.createElement('span');
    named.setAttributeNS(foreign, 'name', 'ignored-name');
    named.setAttributeNS(null, 'name', 'chosen');
    child.setAttributeNS(foreign, 'slot', 'chosen');
    root.append(fallback, named);
    host.append(child);
    equal('空命名空间决定 slot 和 name', [fallback.assignedNodes().includes(child), named.assignedNodes().includes(child)], [true, false]);
    child.setAttributeNS(null, 'slot', 'chosen');
    equal('空命名空间 slot 覆盖外来属性', [fallback.assignedNodes().includes(child), named.assignedNodes().includes(child)], [false, true]);
    child.removeAttributeNS(null, 'slot');
    equal('移除空命名空间 slot 恢复默认槽', [fallback.assignedNodes().includes(child), named.assignedNodes().includes(child)], [true, false]);
    equal('通用属性读取仍看得到外来属性', child.getAttribute('slot'), 'chosen');
    named.removeAttributeNS(null, 'name');
    fallback.remove();
    equal('外来 name 不会让槽变成命名槽', named.assignedNodes().includes(child), true);

    const styled = document.createElement('div');
    document.body.append(styled);
    const style = styled.style;
    const changes = [];
    const observer = new MutationObserver(records => changes.push(...records.map(row => row.attributeNamespace)));
    observer.observe(styled, { attributes: true });
    styled.setAttributeNS(foreign, 'style', 'display:none;color:red;width:77px');
    equal('外来 style 不参与 CSSOM 或计算样式', [style.width, getComputedStyle(styled).display], ['', 'block']);
    style.width = '22px';
    equal('CSSOM 只写空命名空间且保留对象身份',
        [styled.style === style, style.width, styled.getAttributeNS(null, 'style'), styled.getAttributeNS(foreign, 'style')],
        [true, '22px', 'width: 22px;', 'display:none;color:red;width:77px']);
    styled.setAttribute('style', 'display:none;width:99px');
    equal('普通 setAttribute 更新匹配的外来属性', [style.width, styled.getAttributeNS(foreign, 'style')], ['22px', 'display:none;width:99px']);
    styled.removeAttribute('style');
    equal('普通 removeAttribute 保留内联声明', [style.width, styled.getAttributeNS(foreign, 'style')], ['22px', null]);
    style.cssText = 'width: 31px;';
    equal('cssText 继续复用原声明', [styled.style === style, style.width], [true, '31px']);
    await Promise.resolve();
    equal('MutationObserver 中的属性命名空间', changes, [foreign, null, foreign, foreign, null]);
    observer.disconnect();

    /** 运行独占 Blob Worker 用例，按真实消息顺序驱动，返回 Worker 的事件记录。 */
    function workerOrder(mode) {
        return new Promise((resolve, reject) => {
            const body = () => {
                const order = [];
                let port;
                let mode;
                globalThis.onmessage = event => {
                    if (event.data && typeof event.data === 'object') {
                        mode = event.data.mode;
                        port = event.data.port;
                        port.addEventListener('message', event => {
                            const value = event.data;
                            order.push('m' + value);
                            if (mode === 'close' && value === 1) port.close();
                            Promise.resolve().then(() => {
                                order.push('p' + value);
                                if (value === 2 && mode !== 'delayed') postMessage(order);
                            });
                        });
                        if (mode !== 'delayed') port.start();
                        postMessage('ready');
                    } else if (event.data === 'start') {
                        order.push('start');
                        port.start();
                    } else if (event.data === 'after') {
                        order.push('after');
                        if (mode === 'delayed') postMessage(order);
                    }
                };
            };
            const url = URL.createObjectURL(new Blob(['(' + body.toString() + ')()'], { type: 'application/javascript' }));
            const worker = new Worker(url);
            const pair = new MessageChannel();
            const timeout = setTimeout(() => finish(new Error('Worker port timeout: ' + mode)), 4500);
            function finish(error, result) {
                clearTimeout(timeout);
                worker.terminate();
                pair.port1.close();
                URL.revokeObjectURL(url);
                if (error) reject(error);
                else resolve(result);
            }
            worker.onerror = event => finish(new Error(event.message));
            worker.onmessage = event => {
                if (event.data !== 'ready') { finish(null, event.data); return; }
                if (mode === 'backlog' || mode === 'close') return;
                pair.port1.postMessage(1);
                if (mode === 'cross-task') worker.postMessage('after');
                pair.port1.postMessage(2);
                if (mode === 'delayed') {
                    worker.postMessage('start');
                    worker.postMessage('after');
                }
            };
            if (mode === 'backlog' || mode === 'close') {
                pair.port1.postMessage(1);
                pair.port1.postMessage(2);
            }
            worker.postMessage({ port: pair.port2, mode }, [pair.port2]);
        });
    }

    equal('转移前积压逐条 checkpoint', await workerOrder('backlog'), ['m1', 'p1', 'm2', 'p2']);
    equal('MessagePort 唤醒不会提前消费后续任务', await workerOrder('cross-task'), ['m1', 'p1', 'after', 'm2', 'p2']);
    equal('延迟 start 恢复积压的顺序', await workerOrder('delayed'), ['start', 'm1', 'p1', 'm2', 'p2', 'after']);
    equal('回调中关闭仍交付已经接受的积压', await workerOrder('close'), ['m1', 'p1', 'm2', 'p2']);

    return JSON.stringify({ passed: true, cases });
})()
