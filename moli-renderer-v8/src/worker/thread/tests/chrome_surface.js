async () => {
  const read = async stream => { const reader = stream.getReader(); let text = ''; for (;;) { const { done, value } = await reader.read(); if (done) return text; text += value; } };
  const fails = call => { try { call(); return 'accepted'; } catch (error) { return `${error.name}: ${error.message}`; } };
  const bytes = () => new Response(new Uint8Array([228, 189, 160, 33])).body;
  const response = new Response('x', { headers: { 'Content-Type': 'Text/Plain;Charset=UTF-8' } });
  const controller = new TaskController({ priority: 'background' });
  const order = [];
  await Promise.all([scheduler.postTask(() => order.push('background'), { priority: 'background' }), scheduler.postTask(() => order.push('blocking'), { priority: 'user-blocking' })]);
  return {
    decoder: await read(bytes().pipeThrough(new TextDecoderStream())),
    textStream: await read(new Blob(['stream']).textStream()),
    blobType: (await response.blob()).type,
    names: [Performance.name, performance.constructor === Performance, String(performance)],
    priority: [controller.signal.priority, controller.signal instanceof AbortSignal],
    order,
    readonly: fails(() => { 'use strict'; performance.timeOrigin = 1; }),
    dictionary: fails(() => new PromiseRejectionEvent('x', null)),
    clone: fails(() => { const used = new Response('x'); used.text(); used.clone(); })
  };
}
