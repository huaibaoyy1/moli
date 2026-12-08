(async () => {
  const check = (value, message) => { if (!value) throw Error(message); };
  const network = huaibao.network;
  check(!network.getTimings().enabled && network.getTimings().entries.length === 0, '计时默认关闭');
  check(await (await fetch('/encoding')).text() === 'gzip, deflate, br, zstd', '默认编码协商头与预期顺序不同');
  await (await fetch('/before')).text();
  check(network.getTimings().entries.length === 0, '关闭状态写入了记录');
  check(network.startTiming() === null, 'startTiming 返回值');

  huaibao.clock.freeze();
  const started = performance.now();
  let text;
  try { text = await (await fetch('/slow?private=fixture')).text(); }
  finally { check(performance.now() === started, '网络响应移动了冻结的页面时钟'); huaibao.clock.resume(); }
  const report = network.getTimings();
  const slow = report.entries.find(row => row.url.endsWith('/slow'));
  check(text === 'headtail' && slow?.state === 'finished' && slow.bodyBytes === 8, '慢响应没有记录完整 ' + JSON.stringify({ text, report }));
  check(slow.headersMs >= 30 && slow.bodyMs >= 55 && slow.totalMs >= 100, '真实响应阶段耗时错误');
  check(report.dropped === null && !slow.url.includes('?'), '页面观察边界或 URL 脱敏错误');
  report.entries.length = 0;
  check(network.getTimings().entries.some(row => row.id === slow.id), '查询修改了原生记录');

  await (await fetch('/redirect')).text();
  await new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    xhr.open('GET', '/xhr');
    xhr.onload = resolve;
    xhr.onerror = reject;
    xhr.send();
  });
  await (await fetch(globalThis.networkTimingOther + '/foreign')).text();
  try { await fetch('/disconnect'); } catch {}
  const finished = network.getTimings().entries;
  check(finished.some(row => row.url.endsWith('/redirect') && row.status === 302) && finished.some(row => row.url.endsWith('/quick') && row.status === 200), '重定向阶段未记录');
  check(!finished.some(row => row.url.endsWith('/foreign')), '页面读到了异源请求');
  check(finished.some(row => row.url.endsWith('/disconnect') && row.state === 'failed'), '失败请求未记录');
  check(finished.some(row => row.url.endsWith('/xhr') && row.status === 200), 'XHR 未进入原生记录');
  check(!finished.some(row => row.url.endsWith('/before')), '关闭时的历史进入本轮');
  return { passed: true, slow, observed: finished.length };
})()
