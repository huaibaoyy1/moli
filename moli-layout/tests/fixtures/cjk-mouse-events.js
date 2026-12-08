/** 复现用户的中文鼠标测试区；无参数和返回值，依赖已有document.body，DOM不可用时抛错；仅创建节点与监听器，不主动派发输入事件。 */
(function createTestMouseEvents() {
    const container = document.createElement('div');
    container.style.cssText = `
        position: fixed;
        top: 20px;
        right: 20px;
        width: 300px;
        padding: 20px;
        background: rgba(0, 0, 0, 0.8);
        color: #fff;
        border-radius: 8px;
        font-family: monospace;
        z-index: 999999;
        box-shadow: 0 4px 12px rgba(0,0,0,0.5);
    `;
    const title = document.createElement('h3');
    title.innerText = "🖱️ 鼠标事件测试区";
    title.style.marginTop = "0";
    container.appendChild(title);
    const colors = ['#ff4757', '#2ed573', '#1e90ff'];
    colors.forEach((color, index) => {
        const box = document.createElement('div');
        box.className = 'test-box';
        box.innerText = `测试区域 ${index + 1}`;
        box.style.cssText = `
            width: 100%;
            height: 60px;
            margin-bottom: 10px;
            background: ${color};
            color: white;
            display: flex;
            align-items: center;
            justify-content: center;
            border-radius: 4px;
            cursor: pointer;
            user-select: none;
            transition: transform 0.1s;
        `;
        box.onmouseenter = () => box.style.transform = 'scale(1.02)';
        box.onmouseleave = () => box.style.transform = 'scale(1)';
        container.appendChild(box);
    });
    const logArea = document.createElement('div');
    logArea.id = 'test-log-area';
    logArea.style.cssText = `
        margin-top: 15px;
        height: 150px;
        overflow-y: auto;
        background: #000;
        padding: 10px;
        border-radius: 4px;
        font-size: 12px;
        line-height: 1.5;
    `;
    container.appendChild(logArea);
    document.body.appendChild(container);
    const mouseEvents = [
        'mousedown', 'mouseup', 'click', 'dblclick',
        'mouseover', 'mouseout', 'mouseenter', 'mouseleave',
        'contextmenu', 'auxclick', 'wheel',
        'pointerdown', 'pointerup', 'pointermove'
    ];
    container.addEventListener('wheel', (e) => {
        if (e.target === logArea) return;
        e.preventDefault();
    }, { passive: false });
    /** 保留原事件过滤与日志路径，使回归使用同一页面构建逻辑；回归不触发这些监听器，避免将输入行为混入文本模型验证。 */
    mouseEvents.forEach(eventName => {
        container.addEventListener(eventName, (e) => {
            if (eventName === 'pointermove') return;
            if (eventName === 'mouseover' && e.target !== e.currentTarget && !e.target.classList.contains('test-box')) return;
            const now = Date.now();
            const diff = (now - e.timeStamp).toFixed(2);
            if (!e.target.classList.contains('test-box') && e.target !== container && eventName !== 'mouseleave') return;
            const logText = `[${eventName}] 目标:${e.target.innerText || '容器'} | diff:${diff}ms | 按键:${e.button}/${e.buttons} | 坐标:(${e.clientX},${e.clientY})`;
            const logEl = document.createElement('div');
            logEl.innerText = logText;
            if (eventName.includes('pointer')) logEl.style.color = '#ffa502';
            else if (eventName.includes('click')) logEl.style.color = '#2ed573';
            else logEl.style.color = '#7bed9f';
            logArea.prepend(logEl);
            if (logArea.childNodes.length > 50) logArea.removeChild(logArea.lastChild);
        });
    });
    console.log("✅ 测试元素已生成，请尝试与右上角的色块进行交互。");
})();
