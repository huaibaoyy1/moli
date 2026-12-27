/** 逐条比较两份记号日志。日志每行是“编号 值”，编号对应同一个源码位置。 */
const fs = require('node:fs');

/** 按行读取大文件，不整份载入内存。 */
function* lines(file) {
  const fd = fs.openSync(file, 'r'), size = 1 << 22, buf = Buffer.alloc(size); let rest = Buffer.alloc(0);
  try { for (let n; (n = fs.readSync(fd, buf, 0, size, null));) { const all = Buffer.concat([rest, buf.subarray(0, n)]), end = all.lastIndexOf(10); if (end < 0) { rest = all; continue; } rest = Buffer.from(all.subarray(end + 1)); yield* all.toString('utf8', 0, end).split('\n'); } } finally { fs.closeSync(fd); }
}
exports.lines = lines;
const split = line => { const i = line.indexOf(' '); return [+line.slice(0, i), line.slice(i + 1)]; };

/**
 * 返回 {steps, values, flow}：values 是同一位置值不同的清单（按位置去重计数），flow 是两边开始走不同代码的地方。
 * 对象比较类型、内容和“是不是同一个”，不直接比编号，因为前面多出一个对象会让后面的编号全部错开。
 */
exports.compare = (fileA, fileB, noise = new Set()) => {
  const a = lines(fileA), b = lines(fileB), values = new Map(), pair = new Map(), back = new Map(), recent = []; let steps = 0;
  const same = (x, y) => {
    if (x[0] !== '@' || y[0] !== '@') return x === y;
    const cx = x.indexOf(':'), cy = y.indexOf(':'); if (x.slice(cx) !== y.slice(cy)) return false;
    const ix = x.slice(0, cx), iy = y.slice(0, cy); if (!pair.has(ix) && !back.has(iy)) { pair.set(ix, iy); back.set(iy, ix); return true; }
    return pair.get(ix) === iy;
  };
  for (;;) {
    const x = a.next(), y = b.next(); if (x.done && y.done) return {steps, values: [...values.values()], flow: null};
    const [sa, va] = x.done ? [-1, ''] : split(x.value), [sb, vb] = y.done ? [-1, ''] : split(y.value);
    if (sa !== sb) { const tail = (first, it) => { const r = first.done ? [] : [split(first.value)]; for (let i = 0; i < 3 && !first.done; i++) { const n = it.next(); if (n.done) break; r.push(split(n.value)); } return r; }; return {steps, values: [...values.values()], flow: {step: steps + 1, before: [...recent], a: tail(x, a), b: tail(y, b)}}; }
    steps++;
    if (va !== vb && !noise.has(sa) && !same(va, vb)) { const old = values.get(sa); if (old) old.count++; else values.set(sa, {site: sa, step: steps, a: va, b: vb, count: 1, before: [...recent]}); }
    recent.push([sa, va]); if (recent.length > 6) recent.shift();
  }
};
