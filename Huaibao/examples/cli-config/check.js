(() => {
    const { startup, userAgent } = globalThis.examplePage ?? {};
    if (startup !== 'document-start' || userAgent !== 'Moli-Local-Example/1.0') {
        throw new Error('先确认启动脚本路径、UA 参数和本地示例网址');
    }
    return JSON.stringify({ passed: true, startup, userAgent });
})()
