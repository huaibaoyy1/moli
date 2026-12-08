# Huaibao 原生深层DOM查询

返回[接口总手册](HUAIBAO_CONTROLS.md)；运行依赖与初始化见[公共启动手册](HUAIBAO_QUICKSTART.md)。本扩展在Rust/V8实现，不依赖CDP；EXE和DLL使用同一页面入口。Worker没有DOM或huaibao入口。

当前文档及其后代iframe都可以调用 `huaibao.dom`。通过DLL使用 `page.evaluate(source)` 在页面内消费真实DOM对象，再将普通数据传回宿主；Node没有 `page.huaibao.dom` 或远程Element句柄，不能直接把返回的Element/ShadowRoot作为宿主可操作对象。

```text
创建Page -> 加载文档 -> 校验当前Window owner及参数
  -> 只读查询原生DOM/ShadowRoot/子frame Document
  -> 在各节点所属Realm复用原生包装 -> 页面内读取/操作
  -> 映射普通JSON后返回宿主 -> 关闭Page/Browser
```

查询不触发点击、滚动或事件，不等待frame加载，不修改标准 `querySelector(All)`、`attachShadow`、`host.shadowRoot` 或同源属性访问器。跨源子frame的原生DOM读取属于本扩展的显式能力，范围仍限于当前文档的后代frame，不读取其他Page。
取得真实元素后，可以在页面内 `await huaibao.input.click(element)` 或使用pointerDown/pointerUp；Node也可直接传深层CSS给 `page.huaibao.input.click(selector)`。这些是独立的原生输入操作，见 [点击及按下释放](HUAIBAO_INPUT.md#input-click)，标准Element.click仍保持自身语义。

<a id="dom-getshadowroot"></a>
## dom.getShadowRoot

**参数**：`huaibao.dom.getShadowRoot(host)`，host必须是当前Page原生宿主管理的真实Element，可以来自同Page的其他Realm，也可以是当前文档的离树元素。不接受Document、普通对象、null、缺省参数或其他Page的对象。

**返回**：实际的 `ShadowRoot` 或 `null`；open和closed均可返回，保持原生类型、方法、host、mode和对象身份。没有shadow root返回null，重复读取返回同一Realm中的规范对象。closed元素的标准 `host.shadowRoot` 仍为null。
frame导航或移除后，queryAll不扫描旧文档；如果调用者仍持有元素且运行时保留其离树文档Realm，getShadowRoot可以继续返回该元素的同一原生根。退出活动文档树不等于已经销毁对象。

**错误**：参数或Window owner无效同步抛TypeError，节点所属Realm不可用时抛TypeError。方法不可构造；作为普通扩展函数可以用call/apply调用，不要求this必须是dom容器。没有异步返回或后台任务。

**预期**：下例读取closed根，标准访问器仍为null。结束删除自建host；函数不会替调用者清理取得的对象引用。

<!-- huaibao-example:dom.getShadowRoot:page -->
```js
await (async()=>{
  const host=document.createElement('div');document.body.appendChild(host);
  try {
    const original=host.attachShadow({mode:'closed'});
    const button=document.createElement('button');button.textContent='closed';original.appendChild(button);
    const root=huaibao.dom.getShadowRoot(host);
    if(root!==original||!(root instanceof ShadowRoot)||root.querySelector('button')!==button||host.shadowRoot!==null)throw Error('ShadowRoot contract failed');
    return {mode:root.mode,text:root.querySelector('button').textContent,standardRoot:host.shadowRoot};
  }finally{host.remove();}
})()
```

Node/DLL通过现有evaluate调用，返回普通快照；启动与关闭顺序见[Node完整文件](examples/node-fixture.mjs)。

<!-- huaibao-example:dom.getShadowRoot:node -->
```js
await (async()=>{
  const value=await page.evaluate(`(()=>{const host=document.createElement('div');document.body.appendChild(host);try{const original=host.attachShadow({mode:'closed'});const root=huaibao.dom.getShadowRoot(host);return {same:root===original,mode:root.mode,standardNull:host.shadowRoot===null}}finally{host.remove()}})()`);
  assert.deepEqual(value,{same:true,mode:'closed',standardNull:true});return value;
})()
```

<a id="dom-queryall"></a>
## dom.queryAll

**参数**：`huaibao.dom.queryAll(selector)`，selector必须是原始CSS字符串。不省略，不接受null、数字、String包装对象或隐式toString转换。使用现有原生CSS选择器语法。

**范围**：从调用Window当前Document开始，进入普通DOM、所有open/closed ShadowRoot和已创建且仍存活的后代iframe Document，递归处理它们的组合，包含跨源子frame。离树子树、其他Page、已删除frame和已退役Document不在扫描范围；尚未加载出目标的frame本次不包含目标，加载后重新查询。

每个Document/ShadowRoot独立匹配选择器，不把CSS祖先关系跨树拼接。例如 `queryAll('button')` 能找到closed根内按钮，但 `queryAll('#host button')` 不会把host与shadow内部按钮视为普通祖先关系。CSS只选择Element，`'*'`不返回Text、Comment、Document或ShadowRoot本身；template.content不作为shadow/frame自动进入。

**返回**：调用Realm的静态 `Array<Element>`，不是NodeList。成员是各自文档Realm的真实元素，可调用标准实例方法。无匹配返回空数组；相同元素只返回一次，slot不会让已分配元素重复出现。结果顺序为当前树域的DOM顺序优先，再按宿主出现顺序广度优先处理发现的shadow/frame树域。结果数组不随后续DOM修改自动更新。

**错误**：缺省/非字符串同步TypeError；空字符串或无效选择器同步SyntaxError，沿用原生选择器错误；失效Window或节点owner不可用同步TypeError。方法不可构造，可call/apply。没有隐式等待、滚动、点击或异步任务。

**预期**：本例找到普通、closed shadow和iframe中的三个按钮。各树里的 `.deep-demo` 正常匹配，标准document查询仍只找到普通按钮。结束移除全部自建节点。

<!-- huaibao-example:dom.queryAll:page -->
```js
await (async()=>{
  const holder=document.createElement('div');document.body.appendChild(holder);
  try {
    const light=document.createElement('button');light.className='deep-demo';holder.appendChild(light);
    const host=document.createElement('div');holder.appendChild(host);host.attachShadow({mode:'closed'}).innerHTML='<button class="deep-demo">shadow</button>';
    const frame=document.createElement('iframe');const loaded=new Promise(resolve=>frame.onload=resolve);frame.srcdoc='<button class="deep-demo">frame</button>';holder.appendChild(frame);await loaded;
    const nodes=huaibao.dom.queryAll('.deep-demo');
    if(!Array.isArray(nodes)||nodes.length!==3||document.querySelectorAll('.deep-demo').length!==1)throw Error('Deep query contract failed');
    return nodes.map(node=>({tag:node.tagName,text:node.textContent}));
  }finally{holder.remove();}
})()
```

<!-- huaibao-example:dom.queryAll:node -->
```js
await (async()=>{
  const value=await page.evaluate(`(()=>{const host=document.createElement('div');document.body.appendChild(host);try{host.attachShadow({mode:'closed'}).innerHTML='<button class="deep-node-demo">native</button>';return huaibao.dom.queryAll('.deep-node-demo').map(node=>({tag:node.tagName,text:node.textContent}))}finally{host.remove()}})()`);
  assert.deepEqual(value,[{tag:'BUTTON',text:'native'}]);return value;
})()
```

## 完整回归与产物

工作目录为仓库根，需要Node ≥22及包含本实现的现有 `target/quick-dev/moli.exe`。运行器自建两个回环HTTP源，打开实际测试URL，执行与DLL共用的 [页面探针](examples/dom/probe.js)，最后关闭自己的进程和服务；不连接CDP、不使用外站、不构建任何产物。

```powershell
node Huaibao/examples/dom/run.mjs
```

成功输出passed=true及实际断言计数；失败非零退出。可设置 `MOLI_EXE` 指向匹配的开发EXE，`--output <JSON路径>`保存原始输出及EXE/脚本哈希，父目录需存在。不要用旧DLL的结果替代新源码验证。本轮按用户要求只构建EXE，DLL公开调用结构复用现有evaluate，但未构建/运行新DLL。

DLL使用时在goto到配套测试页之后，将probe.js的UTF-8内容交给page.evaluate；页面探针要求本地服务提供/child、/outer及deepDomCrossOrigin，运行器提供全部fixture。业务调用无需这些测试资源，可直接使用上面逐方法的完整表达式。结果对象留在其所属Page，导航后重新查询；不要跨Page缓存节点。
