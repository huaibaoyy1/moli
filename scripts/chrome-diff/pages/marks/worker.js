onmessage = e => { const n = navigator.hardwareConcurrency; postMessage([typeof n, e.data * 2].join()); };
