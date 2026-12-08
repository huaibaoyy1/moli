import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {setTimeout as delay} from 'node:timers/promises';
import {pathToFileURL} from 'node:url';
import {Cdp} from '../../../scripts/quick-page.mjs';

/**
 * 依次移动、按下、释放鼠标，按根视口CSS坐标完成左键单击；不查询元素或自动滚动。
 * @param {function} send 已绑定目标Page session的CDP发送函数。
 * @param {number} x 根视口横坐标，必须有限。
 * @param {number} y 根视口纵坐标，必须有限。
 * @returns {Promise<void>} 输入命令完成，不代表业务操作成功。
 * @throws {Error} 坐标非法或协议失败；已派发事件不回滚，调用方不要自动重试点击。
 */
export async function clickAt(send, x, y) {
    assert(Number.isFinite(x) && Number.isFinite(y), 'x/y必须是有限数字');
    await send('Input.dispatchMouseEvent', {type:'mouseMoved', x, y, button:'none', buttons:0});
    await send('Input.dispatchMouseEvent', {type:'mousePressed', x, y, button:'left', buttons:1, clickCount:1});
    await send('Input.dispatchMouseEvent', {type:'mouseReleased', x, y, button:'left', buttons:0, clickCount:1});
}

/** 运行独立点击例；参数为可选URL/x/y，默认自建iframe closed按钮；返回完成Promise，连接/导航/断言失败抛错，finally只关闭本例Context及HTTP，保留用户Moli服务。 */
async function main(args) {
    assert(args.length === 0 || args.length === 3, '用法：node Huaibao/examples/input/click.mjs [URL x y]');
    const demo = args.length === 0;
    const x = demo ? 145 : Number(args[1]), y = demo ? 100 : Number(args[2]);
    assert(Number.isFinite(x) && Number.isFinite(y), 'x/y必须是有限数字');
    const endpoint = process.env.MOLI_ENDPOINT ?? 'http://127.0.0.1:9333';
    let server, cdp, browserContextId;
    try {
        let url = args[0];
        if (demo) {
            server = createServer((request, response) => {
                response.setHeader('content-type', 'text/html;charset=utf-8');
                response.end(request.url === '/child' ? `<!doctype html><body style="margin:0"><script>const host=document.createElement('div');document.body.appendChild(host);const root=host.attachShadow({mode:'closed'});const button=document.createElement('button');button.textContent='Click';button.style.cssText='position:absolute;left:20px;top:20px;width:80px;height:30px';root.appendChild(button);button.addEventListener('click',event=>parent.postMessage({probe:'native-click',trusted:event.isTrusted,closed:host.shadowRoot===null},'*'));</script>` : `<!doctype html><body style="margin:0"><script>addEventListener('message',event=>{if(event.data?.probe==='native-click')globalThis.clickResult=event.data});</script><iframe src="/child" style="position:absolute;left:80px;top:60px;width:200px;height:120px;border:5px solid"></iframe>`);
            });
            await new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); });
            url = `http://127.0.0.1:${server.address().port}/`;
        }
        const response = await fetch(new URL('/json/version', endpoint), {signal:AbortSignal.timeout(5000)});
        assert(response.ok, `Moli服务返回${response.status}`);
        const info = await response.json();
        assert.equal(new URL(info.webSocketDebuggerUrl).pathname, '/devtools/browser/moli-browser');
        cdp = await Cdp.connect(info.webSocketDebuggerUrl, 15000);
        ({browserContextId} = await cdp.send('Target.createBrowserContext'));
        const {targetId} = await cdp.send('Target.createTarget', {browserContextId, url:'about:blank'});
        const {sessionId} = await cdp.send('Target.attachToTarget', {targetId, flatten:true});
        const send = (method, params) => cdp.send(method, params, sessionId);
        await send('Page.enable');
        const navigation = await send('Page.navigate', {url});
        assert(!navigation.errorText, navigation.errorText);
        const ready = await send('Runtime.evaluate', {expression:"new Promise(resolve=>document.readyState==='complete'?resolve():addEventListener('load',resolve,{once:true}))", awaitPromise:true});
        assert.equal(ready.exceptionDetails, undefined, JSON.stringify(ready.exceptionDetails));
        await clickAt(send, x, y);
        let result;
        if (demo) {
            for (let attempt = 0; attempt < 50; attempt++) {
                const reply = await send('Runtime.evaluate', {expression:'globalThis.clickResult', returnByValue:true});
                assert.equal(reply.exceptionDetails, undefined, JSON.stringify(reply.exceptionDetails));
                result = reply.result.value;
                if (result) break;
                await delay(20);
            }
            assert.deepEqual(result, {probe:'native-click', trusted:true, closed:true});
        }
        console.log(JSON.stringify({dispatched:true, x, y, ...(demo ? {passed:true, result} : {url})}));
    } finally {
        try { if (browserContextId) await cdp.send('Target.disposeBrowserContext', {browserContextId}); }
        finally { cdp?.socket.close(); if (server?.listening) { server.closeAllConnections(); await new Promise(done => server.close(done)); } }
    }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main(process.argv.slice(2));
