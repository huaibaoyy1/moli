JSON.stringify({
  url: location.href,
  title: document.title,
  ready: document.readyState,
  userAgent: navigator.userAgent,
  languages: navigator.languages,
  heapLimit: performance.memory?.jsHeapSizeLimit ?? null,
})
