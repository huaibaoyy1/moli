import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { createServer } from 'node:http';
import { readFile, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { probeIframeScheduling } from './iframe-scheduling-probe.mjs';

/** 采集真实RTC关闭/候选及定时器参数；无参数，返回有限事件和SDP，不连接远端；API错误记录，所有PC由finally关闭，不人工派发候选或close事件。 */
export async function probeRtcClose() {
    const result = { cases: [], timers: null };
    const identity = {};
    result.timers = await new Promise(resolve => setTimeout(function(value, flag, text) { resolve({ same: value === identity, flag, text, count: arguments.length }); }, 0, identity, true, 'extra'));
    for (const mode of ['immediate-pc-close', 'local-description-close', 'channel-close']) {
        const pc = new RTCPeerConnection({ iceServers: [] }), channel = pc.createDataChannel(''), events = [], row = { mode, events };
        result.cases.push(row);
        const state = () => ({ signaling: pc.signalingState, gathering: pc.iceGatheringState, ice: pc.iceConnectionState, connection: pc.connectionState, channel: channel.readyState });
        const candidate = event => events.push({ type: 'candidate-property', candidate: event.candidate === null ? null : event.candidate?.candidate });
        const closed = () => events.push({ type: 'channel-close-property' });
        pc.onicecandidate = candidate; channel.onclose = closed;
        row.handlers = { candidateSame: pc.onicecandidate === candidate, candidateType: typeof pc.onicecandidate, closeSame: channel.onclose === closed, closeType: typeof channel.onclose };
        pc.addEventListener('icecandidate', event => events.push({ type: 'candidate-listener', candidate: event.candidate === null ? null : event.candidate?.candidate }));
        for (const name of ['icegatheringstatechange', 'iceconnectionstatechange', 'connectionstatechange', 'signalingstatechange']) pc.addEventListener(name, () => events.push({ type: name, state: state() }));
        for (const name of ['closing', 'close', 'open', 'error']) channel.addEventListener(name, () => events.push({ type: 'channel-' + name + '-listener', state: state() }));
        try {
            row.initial = state();
            if (mode !== 'immediate-pc-close') {
                const offer = await pc.createOffer(); row.offer = { type: offer.type, sdp: offer.sdp };
                await pc.setLocalDescription(offer); row.afterDescription = state();
                await new Promise(resolve => setTimeout(resolve, 120)); row.beforeClose = state();
            }
            row.timer = await new Promise(resolve => setTimeout((peer, flag) => { const same = peer === pc; if (mode === 'channel-close') channel.close(); else peer.close(); events.push({ type: 'close-method-returned', flag, same }); resolve({ flag, same }); }, 0, pc, true));
            row.afterClose = state(); await new Promise(resolve => setTimeout(resolve, 120)); row.final = state();
        } catch (error) { row.error = { name: error.name, message: error.message }; }
        finally { pc.close(); }
    }
    return result;
}

/** 区分外层JS URL、字符串文档和内层脚本交付；无参数，返回四种链式timer序列；单轮超时留证，finally清理临时全局和iframe，不修改标准API。 */
export async function probeIframePhases() {
    const rows = [];
    for (const mode of ['nested', 'direct', 'warm-nested', 'precreated-nested']) {
        const events = [], frames = [], keys = ['xi_stage162', 'phase_stage162'], saved = keys.map(key => Object.getOwnPropertyDescriptor(window, key)), start = performance.now();
        let done, stopped = false;
        const complete = new Promise(resolve => { done = resolve; });
        const log = (type, index, more = {}) => events.push({ type, index, at: performance.now() - start, ...more });
        window.phase_stage162 = (phase, index) => log(phase, index);
        const create = i => { const f = document.createElement('iframe'); document.body.append(f); frames[i] = f; return f; };
        try {
            if (mode === 'precreated-nested') for (let i = 0; i < 4; i++) { const f = create(i); f.contentWindow.eval('0'); }
            let delivered = 0;
            const next = index => setTimeout(() => {
                if (stopped) return;
                const frame = frames[index] ?? create(index);
                if (mode === 'warm-nested') frame.contentWindow.eval('0');
                window.xi_stage162 = child => { const outer = mode === 'direct' ? child.frameElement : child.frameElement?.ownerDocument.defaultView.frameElement; log('callback', index, { actual: frames.indexOf(outer) }); if (++delivered === 4) done(); };
                log('register', index);
                if (mode === 'direct') frame.contentWindow.location.href = "javascript:(window.parent.phase_stage162('direct'," + index + "),window.parent.xi_stage162(window),'')";
                else {
                    const html = '<iframe src="javascript:(window.parent.parent.phase_stage162(\'inner\',' + index + '),window.parent.parent.xi_stage162(window),\'\')"></iframe>';
                    frame.contentWindow.location.href = "javascript:(window.parent.phase_stage162('outer'," + index + '),' + JSON.stringify(html) + ')';
                }
                if (index < 3) next(index + 1);
            }, 0);
            next(0); await Promise.race([complete, new Promise(resolve => setTimeout(resolve, 600))]); rows.push({ mode, events, delivered });
        } catch (error) { rows.push({ mode, events, error: { name: error.name, message: error.message } }); }
        finally { stopped = true; for (const frame of frames) frame.remove(); for (let i = 0; i < keys.length; i++) { if (saved[i]) Object.defineProperty(window, keys[i], saved[i]); else delete window[keys[i]]; } }
    }
    return rows;
}

/** 在最新quick DLL直接执行同一探针；output为证据文件，返回空；断言/加载失败透传且关闭自有资源，不启动浏览器oracle或编译。 */
export async function run(output) {
    const server = createServer((request, response) => { response.setHeader('Content-Type', 'text/html'); response.end('<!doctype html><body>56/74 provenance</body>'); });
    await new Promise(resolveListen => server.listen(0, '127.0.0.1', resolveListen));
    const libraryPath = resolve('target/quick-dev/huaibao.dll'), meta = { at: new Date().toISOString(), role: 'Moli SUT; native APIs and private diagnostic markers', libraryPath, librarySha256: createHash('sha256').update(await readFile(libraryPath)).digest('hex'), fixture: `http://127.0.0.1:${server.address().port}`, probes: { rtc: probeRtcClose.toString(), iframePhases: probeIframePhases.toString(), originalScheduling: probeIframeScheduling.toString() } };
    let browser;
    try {
        browser = await createRequire(import.meta.url)(resolve('bindings/node/index.js')).createBrowser({ libraryPath });
        const page = await browser.newPage(); await page.goto(meta.fixture);
        meta.rtc = await page.evaluate(`(${probeRtcClose.toString()})()`); assert.deepEqual(meta.rtc.timers, { same: true, flag: true, text: 'extra', count: 3 });
        meta.iframePhases = await page.evaluate(`(${probeIframePhases.toString()})()`);
        meta.originalScheduling = await page.evaluate(`(${probeIframeScheduling.toString()})()`);
        console.log(JSON.stringify({ timers: meta.rtc.timers, rtc: meta.rtc.cases.map(x => ({ mode: x.mode, handlers: x.handlers, timer: x.timer, final: x.final, events: x.events.map(e => e.type) })), iframe: meta.iframePhases.map(x => ({ mode: x.mode, delivered: x.delivered, error: x.error, order: x.events.map(e => [e.type, e.index, e.actual]) })) }));
    } catch (error) { meta.error = error.stack; throw error; }
    finally { await browser?.close(); server.closeAllConnections(); server.close(); await writeFile(output, JSON.stringify(meta, null, 2)); }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) run(process.argv[2] ?? 'doc/evidence/STARBUCKS_56_74_NATIVE_20261019.json').catch(error => { console.error(error.stack); process.exitCode = 1; });
