const path = require("node:path");

/**
 * 与DLL的newPage共用PageOptions，指纹文件/模式由同一Rust准备器解释。
 * @param {object} cdp 已连接Moli的轻量CDP客户端。
 * @param {object} [options={}] 与DLL相同的JSON配置，baseDir省略时为进程工作目录。
 * @returns {Promise<object>} 已配置的browserContextId/targetId/sessionId/send/close。
 * @throws {Error} 配置或原生创建失败；清理本次Context后透传错误。
 * @remarks 配置先于初始Realm创建；CDP命令是Moli开发入口，DLL运行不依赖它。
 */
async function createConfiguredPage(cdp, options = {}) {
    if (Object.hasOwn(options, "browserContextId")) throw new TypeError("未知PageOptions字段: browserContextId");
    const {proxy, resources = {}, baseDir = process.cwd(), ...environment} = options;
    const base = baseDir == null ? process.cwd() : path.resolve(baseDir);
    const {browserContextId} = await cdp.send("Target.createBrowserContext", proxy == null ? {} : {proxyServer: proxy});
    /** 关闭本次独立Context；无参数，返回Promise，协议失败拒绝；关闭后本page句柄不可再用。 */
    const close = () => cdp.send("Target.disposeBrowserContext", {browserContextId});
    try {
        if (!browserContextId) throw new Error("Moli页面需要独立BrowserContext ID");
        await cdp.send("Emulation.setHuaibaoPageOptions", {...environment, browserContextId, baseDir: base});
        const {targetId} = await cdp.send("Target.createTarget", {url: "about:blank", browserContextId});
        const {sessionId} = await cdp.send("Target.attachToTarget", {targetId, flatten: true});
        /** method/params为协议方法与参数，返回会话内响应Promise；协议错误拒绝，不改写调用参数。 */
        const send = (method, params) => cdp.send(method, params, sessionId);
        await send("Network.enable");
        await send("Network.setPageResourceOptions", {resources, baseDir: base});
        /** 注册并立即执行主世界源码；source为字符串，返回空Promise，协议/脚本错误拒绝并移除本次注册；已有副作用不回滚，须在导航前await，不覆盖Worker。 */
        const addInitScript = async source => {
            if (typeof source !== "string") throw new TypeError("addInitScript expects a JavaScript source string");
            const {identifier} = await send("Page.addScriptToEvaluateOnNewDocument", {source});
            try {
                const result = await send("Runtime.evaluate", {expression: source});
                if (result.exceptionDetails) throw new Error(JSON.stringify(result.exceptionDetails));
            } catch (error) {
                await send("Page.removeScriptToEvaluateOnNewDocument", {identifier});
                throw error;
            }
        };
        return {browserContextId, targetId, sessionId, send, close, addInitScript};
    } catch (error) {
        await close().catch(cleanupError => console.error("配置失败后的Context清理失败:", cleanupError.message));
        throw error;
    }
}

module.exports = {createConfiguredPage};
