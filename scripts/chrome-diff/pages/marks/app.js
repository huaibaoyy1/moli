// A 十个 canvas 交叉画图
function canvases() {
  const list = Array.from({length: 10}, () => { const c = document.createElement('canvas'); c.width = 60; c.height = 20; return c; });
  const ctx = list.map(c => c.getContext('2d'));
  for (let round = 0; round < 5; round++) for (let i = 0; i < 10; i++) {
    const c = ctx[(i * 3 + round) % 10];
    c.fillStyle = 'rgb(' + round * 40 + ',' + i * 20 + ',90)';
    c.fillRect(i, round, 10 + i, 5);
  }
  const sizes = list.map(c => c.toDataURL().length > 0);
  note('canvas', sizes.every(Boolean));
  note('data', ctx[7].getImageData(0, 0, 4, 4).data.length);
}
// B eval 与 Function 生成的代码
function dynamic() {
  const local = 3;
  note('direct', eval('local + "ab".at(-1)'));
  note('indirect', (0, eval)('[3,1,2].toSorted().join("")'));
  note('ctor', new Function('a', 'return a + Intl.DateTimeFormat().resolvedOptions().locale.length')(1));
}
// C 深层计算：错误值很晚才被使用
function deep() {
  const seed = [...'moli'].reduce((h, ch) => (h * 31 + ch.codePointAt(0)) >>> 0, 7);
  const big = Array.from({length: 200}, (_, i) => Math.sin(i + seed % 7)).map(v => v.toFixed(12)).join('');
  note('deep', big.length);
}
// D 类型与外形
function shapes() {
  const kinds = [typeof document.all, typeof Symbol.iterator, Object.prototype.toString.call(navigator)];
  const keys = Reflect.ownKeys(Navigator.prototype).length > 10;
  const self = note.toString().length, native = Function.prototype.toString.call(document.querySelector).includes('native');
  note('kinds', kinds.join() + keys + self + native);
}
// E 事件与异步先后
async function events() {
  const seen = [];
  const el = document.createElement('button');
  el.addEventListener('click', e => seen.push(e.type + e.isTrusted + e.detail));
  el.click();
  Promise.resolve().then(() => seen.push('micro'));
  await new Promise(r => setTimeout(() => { seen.push('timer'); r(); }, 5));
  note('events', seen.join());
}
// F Worker：普通文件与 blob
async function workers() {
  const ask = u => new Promise((ok, no) => { const w = new Worker(u); w.onmessage = e => { ok(e.data); w.terminate(); }; w.onerror = no; w.postMessage(21); });
  note('file', await ask('worker.js'));
  note('blob', await ask(URL.createObjectURL(new Blob(['onmessage = e => postMessage(e.data + [1, [2, [3]]].flat(Infinity).length)']))));
}
// G 异常
function errors() {
  for (const f of [() => null.x, () => document.querySelector('['), () => new URL('::'), () => structuredClone(() => {})]) try { f(); } catch (e) { note('err', e.name + e.message.length); }
}
// H 动态插入的脚本、时间与随机数
function misc() {
  const s = document.createElement('script'); s.textContent = 'window.late = "x".padStart(3, "-");'; document.head.append(s);
  note('late', late + (s.text.length));
  note('time', Date.now() > 0 && performance.now() >= 0 && Math.random() < 1);
}
(async () => { canvases(); dynamic(); deep(); shapes(); await events(); await workers(); errors(); misc(); document.title = out.join('&'); })();
