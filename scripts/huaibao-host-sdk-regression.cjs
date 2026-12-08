const assert = require('node:assert/strict');
const Module = require('node:module');
const { setTimeout: sleep } = require('node:timers/promises');

let sub;
let generation = 0;
let failureListener;
let nextPage = 0;
let review;
const sessions = new Map();
let paused = false;
const calls = [];
const cookie = { name: 'home', value: 'x', domain: '127.0.0.1', path: '/', expires: null, httpOnly: true, secure: false, sameSite: null };
const native = {
  load() {},
  async createEngine() { return 1; },
  async call(_engine, json) {
    const command = JSON.parse(json);
    const key = command.action ?? command.op;
    calls.push(key);
    const response = async () => {
      switch (key) {
        case 'newPage': sessions.set(++nextPage, 0); return { page: nextPage };
        case 'startRequestFailures': failureListener = { page: command.page, subscription: ++generation }; return failureListener.subscription;
        case 'nextRequestFailure':
          if (failureListener?.subscription !== command.subscription) return { active: false, event: null };
          if (failureListener.event) {
            const event = failureListener.event;
            failureListener.event = null;
            return { active: true, event };
          }
          return new Promise(resolve => { failureListener.next = resolve; });
        case 'stopRequestFailures':
          if (failureListener?.subscription === command.subscription) {
            failureListener.next?.({ active: false, event: null });
            failureListener = undefined;
          }
          return null;
        case 'resetPage': {
          if (command.options.fail) throw new Error('invalid Page options');
          const current = sessions.get(command.page) + 1;
          sessions.set(command.page, current);
          if (sub?.page === command.page) {
            for (const complete of sub.waiters) complete(null);
            sub = undefined;
          }
          return { session: current };
        }
        case 'startApproval':
          review = { page: command.page, approval: command.approval };
          return null;
        case 'nextApproval':
          if (review?.approval !== command.approval) return { active: false, response: null };
          if (review.response) return { active: true, response: review.response };
          return new Promise(resolve => { review.notify = resolve; });
        case 'decideApproval':
          assert.equal(command.approval, review.approval);
          review.finish(command.accepted);
          return null;
        case 'stopApproval':
          if (review?.approval === command.approval) {
            review.notify?.({ active: false, response: null });
            review.finish?.(false);
            review = undefined;
          }
          return null;
        case 'startResponses':
          await sleep(15);
          sub = { id: ++generation, page: command.page, main: command.mainDocument, published: 0, ready: [], waiters: [] };
          return sub.id;
        case 'goto': {
          if (command.url.endsWith('/network-failed')) {
            assert.equal(failureListener?.page, command.page);
            const event = { url: command.url, method: 'GET', resourceType: 'document', attempts: 2, retries: 1, elapsedMs: 20, stage: 'headers', reason: 'timeout' };
            if (failureListener.next) failureListener.next({ active: true, event });
            else failureListener.event = event;
            throw new Error('network timed out');
          }
          if (command.approval !== undefined) {
            assert.equal(command.approval, review?.approval);
            assert.equal(command.referrerPolicy, 'no-referrer');
            review.response = { id: command.approval, url: command.url, status: 200, headers: [], text: 'waiting for explicit true' };
            const decision = new Promise(resolve => { review.finish = resolve; });
            review.notify?.({ active: true, response: review.response });
            if (!await decision) throw new Error('navigation rejected by response handler');
            return { url: command.url };
          }
          if (sub?.page === command.page) {
            const result = [command.url, `${command.url}/asset`].slice(0, sub.main ? 1 : 2);
            for (const url of result) {
              const text = url.endsWith('/reject-home') ? 'b-reject-marker' : 'complete-body';
              const item = { id: ++sub.published, url, status: 200, headers: [], text };
              if (sub.waiters.length) sub.waiters.shift()(item);
              else sub.ready.push(item);
            }
          }
          return { url: command.url };
        }
        case 'publishedResponses': return command.subscription === sub?.id ? sub.published : null;
        case 'state': assert.equal(command.session, sessions.get(command.page)); return { enabled: false };
        case 'nextResponse':
          if (command.subscription !== sub?.id) return null;
          return sub.ready.shift() ?? new Promise(resolve => sub.waiters.push(resolve));
        case 'stopResponses':
        case 'close':
        case 'closeAll':
          if (key === 'closeAll' || (key === 'close' && failureListener?.page === command.page)) {
            failureListener?.next?.({ active: false, event: null });
            failureListener = undefined;
          }
          if (key !== 'stopResponses' || command.subscription === sub?.id) {
            for (const resolve of sub?.waiters ?? []) resolve(null);
            sub = undefined;
          }
          return null;
        case 'huaibaoCookies': return !command.domain || command.domain === cookie.domain ? [cookie] : [];
        case 'huaibaoDom': return '<html>fixture</html>';
        case 'huaibaoSetPaused': paused = command.paused; return { paused };
        case 'huaibaoWebIdl':
          if (paused) throw new Error('Page is paused');
          assert.equal(command.source, 'webidl.state.probe = true;');
          return null;
        case 'evaluate':
          if (paused) throw new Error('Page is paused');
          return { kind: 'value', value: 42 };
        case 'closePage':
        case 'closeEngine': return null;
        default: throw new Error(`unexpected operation ${key}`);
      }
    };
    return JSON.stringify(await response());
  },
};

const load = Module._load;
let createBrowser;
try {
  Module._load = function (name, ...args) {
    return name === './build/huaibao.node' ? native : load.call(this, name, ...args);
  };
  ({ createBrowser } = require('../bindings/node/index.js'));
} finally { Module._load = load; }

(async () => {
  const browser = await createBrowser({ libraryPath: 'mock.dll' });
  const page = await browser.newPage();
  try {
    const seen = [];
    const stop = page.huaibao.network.onResponse(async response => {
      await sleep(35);
      seen.push(response.text);
      return false;
    });
    await page.goto('http://fixture.invalid/start');
    assert.deepEqual(seen, ['complete-body']);
    assert.ok(calls.indexOf('startResponses') < calls.indexOf('goto'));
    await stop();
    await page.goto('http://fixture.invalid/after');
    assert.deepEqual(seen, ['complete-body']);

    const cancel = page.huaibao.network.onResponse(() => assert.fail('external stop must cancel polling'), { mainDocument: true });
    await cancel();
    await cancel();
    await page.goto('http://fixture.invalid/cancel');

    const stopFail = page.huaibao.network.onResponse(() => { throw new Error('handler failed'); });
    await assert.rejects(page.goto('http://fixture.invalid/fail'), /handler failed/);
    assert.match(page.huaibao.network.lastError.message, /handler failed/);
    await stopFail();
    assert.deepEqual(await page.huaibao.pause(), { paused: true });
    assert.deepEqual(await page.huaibao.cookies(), [cookie]);
    assert.deepEqual(await page.huaibao.cookies({ domain: 'different.invalid' }), []);
    assert.equal(await page.huaibao.dom(), '<html>fixture</html>');
    await assert.rejects(page.evaluate('1'), /Page is paused/);
    await assert.rejects(page.huaibao.webidl.run('webidl.state.probe = true;'), /Page is paused/);
    assert.deepEqual(await page.huaibao.resume(), { paused: false });
    await assert.rejects(page.huaibao.webidl.run(null), /JavaScript source string/);
    assert.equal(await page.huaibao.webidl.run('webidl.state.probe = true;'), undefined);
    assert.equal(await page.evaluate('1'), 42);
    for (const decision of [undefined, 'truthy', true]) {
      const done = page.huaibao.network.onResponse(async ({text}) => {
        assert.equal(text, 'waiting for explicit true');
        await sleep(10);
        return decision;
      }, { mode: 'beforeParse' });
      const navigation = page.goto('http://fixture.invalid/approval', { referrerPolicy: 'no-referrer' });
      if (decision === true) assert.equal((await navigation).url, 'http://fixture.invalid/approval');
      else await assert.rejects(navigation, /navigation rejected/);
      await done();
    }
    let entered, releaseHandler;
    const started = new Promise(resolve => { entered = resolve; });
    const complete = new Promise(resolve => { releaseHandler = resolve; });
    const stopApproval = page.huaibao.network.onResponse(() => { entered(); return complete; }, { mode: 'beforeParse' });
    const aborted = assert.rejects(page.goto('http://fixture.invalid/approval', { referrerPolicy: 'no-referrer' }), /navigation rejected/);
    await started;
    await stopApproval();
    await aborted;
    releaseHandler(true);
    const oldNetwork = page.huaibao.network;
    await assert.rejects(page.reset({ fail: true }), /invalid Page options/);
    assert.equal(page.huaibao.network, oldNetwork);
    await page.reset({ fingerprint: { name: 'new', cap: 'shape', profile: {} } });
    await assert.rejects(oldNetwork.state(), /retired/);
    assert.deepEqual(await page.huaibao.network.state(), { enabled: false });
    assert.equal(nextPage, 1);
    let rejectHome = false;
    const stopHome = page.huaibao.network.onResponse(({ text }) => { rejectHome = text.includes('b-reject-marker'); return false; }, { mainDocument: true });
    await page.goto('http://fixture.invalid/reject-home');
    await stopHome();
    assert.equal(rejectHome, true);
    await page.close();
    await assert.rejects(page.goto('http://fixture.invalid/after-close'), /page is closed/);
    const fresh = await browser.newPage();
    try {
      let body;
      const stopFresh = fresh.huaibao.network.onResponse(({ text }) => { body = text; return false; }, { mainDocument: true });
      await fresh.goto('http://fixture.invalid/fresh-home');
      await stopFresh();
      assert.equal(nextPage, 2);
      assert.equal(body, 'complete-body');
      let reused;
      const stopReused = fresh.huaibao.network.onResponse(({ text }) => { reused = text; return false; }, { mainDocument: true });
      await fresh.goto('http://fixture.invalid/reject-home');
      await stopReused();
      assert.equal(nextPage, 2);
      assert.equal(reused, 'b-reject-marker');
      let finish;
      const reported = new Promise(resolve => { finish = resolve; });
      const stopFailure = fresh.huaibao.network.onRequestFailed(async event => {
        await fresh.close();
        finish(event);
      });
      await assert.rejects(fresh.goto('http://fixture.invalid/network-failed'), /network timed out/);
      const event = await Promise.race([reported, sleep(1000).then(() => { throw Error('final failure handler not settled'); })]);
      assert.equal(event.attempts, 2);
      await stopFailure();
    } finally { await fresh.close(); }
    console.log(JSON.stringify({ passed: true, registrationOrder: true, asyncHandlerBeforeGoto: true, autoStop: true, externalStop: true, handlerFailure: true, hostCommands: true, hostWebIdl: true, rejectCloseThenNewPage: true, sameHandleNavigation: true, resetReplacesNetworkSession: true, resetFailurePreservesHandle: true, strictApprovalDecision: true, stopWhileApprovalHandlerRuns: true, closeFromRequestFailed: true }));
  } finally { await page.close(); await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
