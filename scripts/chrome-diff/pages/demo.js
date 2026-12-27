// 示例业务：第 4 步 Chrome 会抛错并走另一条分支，用来演示“第一处不同”。
const box = document.getElementById('a');
box.classList.add('ready');
box.setAttribute('title', 'demo');
try { box.setAttribute('onclick', 'go()'); box.dataset.path = 'plain'; } catch (e) { box.dataset.path = 'guarded'; }
document.addEventListener('step', () => document.title = box.dataset.path);
document.dispatchEvent(new CustomEvent('step'));
