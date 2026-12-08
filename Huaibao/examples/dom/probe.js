/** 验证深层查询的真实对象、选择器和frame生命周期；无参数，返回可序列化报告，依赖配套/child、/outer及deepDomCrossOrigin，基础初始化错误抛错；finally移除本探针节点，不修改标准API。 */
(async()=>{
    const rows = [];
    /** 参数为断言值和说明，无返回；失败抛Error，供各独立场景记录。 */
    function check(value, message) { if (!value) throw Error(message); }
    /** 参数为场景名及异步执行函数，返回完成Promise；保留错误继续其余场景，不把失败当跳过。 */
    async function test(name, run) { try { await run(); rows.push({name,passed:true}); } catch (error) { rows.push({name,passed:false,error:String(error.stack ?? error)}); } }
    /** 参数为函数和预期错误名，返回是否观察到对应异常；不吞其他错误的类型差异。 */
    function throws(run, name) { try { run(); return false; } catch (error) { return error.name === name; } }
    /** 创建本探针元素；参数为父节点、标签、id，返回真实元素；DOM异常传播，只供fixture使用。 */
    function element(parent, tag, id) { const node=document.createElement(tag); node.id=id; parent.appendChild(node); return node; }
    /** 创建可匹配按钮；参数为父节点和id，返回元素；DOM异常传播，不生成事件。 */
    function button(parent, id) { const node=element(parent,'button',id); node.setAttribute('data-deep','yes'); node.textContent=id; return node; }
    /** 加载测试frame；参数为父节点、id、URL，返回就绪iframe；失败由外层真实超时拦截，不访问frame内部以预热查询。 */
    async function frame(parent, id, url) { const node=document.createElement('iframe'); node.id=id; const loaded=new Promise(resolve=>node.onload=resolve); node.src=url; parent.appendChild(node); await loaded; return node; }
    check(typeof huaibao.dom?.queryAll === 'function', 'native dom methods missing');
    const standardQuery=Document.prototype.querySelectorAll;
    const holder=element(document.body,'section','deep-fixture');
    let order=[];
    try {
        button(holder,'root-light');
        const closedHost=element(holder,'div','closed-host');
        const closed=closedHost.attachShadow({mode:'closed'}); button(closed,'root-closed');
        const nestedOpen=element(closed,'div','nested-open-host').attachShadow({mode:'open'}); button(nestedOpen,'nested-open');
        const nestedClosed=element(closed,'div','nested-closed-host').attachShadow({mode:'closed'}); button(nestedClosed,'nested-closed');
        const slot=element(closed,'slot','deep-slot'); slot.name='demo';
        const assigned=button(closedHost,'slotted'); assigned.slot='demo';
        const openHost=element(holder,'div','open-host'); const open=openHost.attachShadow({mode:'open'}); button(open,'root-open');
        const shadowFrame=await frame(closed,'shadow-frame',location.origin+'/child?case=shadow-frame');
        const same=await frame(holder,'same-frame',location.origin+'/child?case=same');
        const cross=await frame(holder,'cross-frame',deepDomCrossOrigin+'/child?case=cross');
        const outer=await frame(holder,'outer-frame',location.origin+'/outer');
        const expected=['root-light','slotted','root-closed','root-open','same-light','cross-light','nested-open','nested-closed','shadow-frame-light','same-shadow','cross-shadow','nested-frame-light','shadow-frame-shadow','nested-frame-shadow'];
        await test('open-closed-native-root-identity',()=>{
            check(huaibao.dom.getShadowRoot(closedHost)===closed && huaibao.dom.getShadowRoot(openHost)===open,'root identity');
            check(closedHost.shadowRoot===null && openHost.shadowRoot===open,'standard shadowRoot');
            check(closed instanceof ShadowRoot && closed.mode==='closed' && closed.host===closedHost,'native ShadowRoot shape');
            check(closed.querySelector('#root-closed').getAttribute('data-deep')==='yes','legal root method');
        });
        await test('null-and-detached-host',()=>{
            check(huaibao.dom.getShadowRoot(holder)===null,'no root must be null');
            const host=document.createElement('div'),root=host.attachShadow({mode:'closed'});
            check(huaibao.dom.getShadowRoot(host)===root,'detached native root');
        });
        await test('all-domains-native-elements-stable-order',()=>{
            const nodes=huaibao.dom.queryAll('[data-deep]'); order=nodes.map(node=>node.id);
            check(Array.isArray(nodes) && Object.getPrototypeOf(nodes)===Array.prototype,'caller Array realm');
            check(JSON.stringify(order)===JSON.stringify(expected),'domain order: '+JSON.stringify(order));
            check(nodes.every(node=>node.nodeType===1&&Element.prototype.getAttribute.call(node,'data-deep')==='yes'),'legal native Element methods');
            check(JSON.stringify(huaibao.dom.queryAll('[data-deep]').map(node=>node.id))===JSON.stringify(order),'repeat order');
        });
        await test('slot-and-selector-list-deduplicate',()=>{
            const nodes=huaibao.dom.queryAll('[data-deep],button[data-deep]');
            check(nodes.length===14 && new Set(nodes).size===14 && nodes.filter(node=>node===assigned).length===1,'duplicate nodes');
        });
        await test('standard-query-and-cross-tree-selector-boundaries',()=>{
            check(Document.prototype.querySelectorAll===standardQuery && document.querySelectorAll('[data-deep]').length===2,'standard query changed');
            check(huaibao.dom.queryAll('#closed-host button').map(node=>node.id).join(',')==='slotted','shadow ancestor crossed');
            check(huaibao.dom.queryAll('#same-frame button').length===0,'frame ancestor crossed');
            check(huaibao.dom.queryAll('.does-not-exist').length===0,'empty result');
        });
        await test('same-origin-node-and-root-owner-realm',()=>{
            const node=huaibao.dom.queryAll('#same-shadow')[0];
            check(node instanceof same.contentWindow.HTMLButtonElement && !(node instanceof HTMLButtonElement),'element realm');
            check(node.ownerDocument===same.contentDocument && node.getRootNode()===huaibao.dom.getShadowRoot(same.contentDocument.getElementById('same-host')),'child document/root');
        });
        await test('cross-origin-native-query',()=>{
            const node=huaibao.dom.queryAll('#cross-shadow')[0],host=huaibao.dom.queryAll('#cross-host')[0];
            const root=huaibao.dom.getShadowRoot(host);
            check(node && node.ownerDocument.URL.startsWith(deepDomCrossOrigin) && Object.getPrototypeOf(node)!==HTMLButtonElement.prototype,'cross-origin element realm');
            check(root.host===host && root.querySelector('button')===node && root.mode==='closed','cross-origin actual root');
        });
        await test('nested-frame-and-shadow-frame',()=>{
            check(huaibao.dom.queryAll('#nested-frame-shadow').length===1,'nested iframe');
            check(huaibao.dom.queryAll('#shadow-frame-shadow').length===1 && shadowFrame.isConnected && outer.isConnected,'frame under closed root');
        });
        await test('child-call-scope-and-cross-realm-arguments',()=>{
            const dom=same.contentWindow.huaibao.dom,nodes=dom.queryAll('[data-deep]');
            check(nodes instanceof same.contentWindow.Array && nodes.map(node=>node.id).join(',')==='same-light,same-shadow','child scope leaked parent');
            check(dom.getShadowRoot(closedHost)===closed,'cross-realm valid host');
        });
        await test('invalid-arguments-syntax-and-no-coercion',()=>{
            for(const value of [undefined,null,{},42,new String('button')])check(throws(()=>huaibao.dom.queryAll(value),'TypeError'),'query argument');
            for(const value of ['', '['])check(throws(()=>huaibao.dom.queryAll(value),'SyntaxError'),'selector syntax');
            for(const value of [undefined,null,document,{},Object.create(Element.prototype)])check(throws(()=>huaibao.dom.getShadowRoot(value),'TypeError'),'host argument');
            let coerced=false;check(throws(()=>huaibao.dom.queryAll({toString(){coerced=true;return '*'}}),'TypeError')&&!coerced,'implicit coercion');
        });
        await test('method-shape-construction-and-call',()=>{
            const get=huaibao.dom.getShadowRoot,query=huaibao.dom.queryAll;
            check(get.name==='getShadowRoot'&&get.length===1&&query.name==='queryAll'&&query.length===1,'function shape');
            check(throws(()=>Reflect.construct(get,[closedHost]),'TypeError')&&throws(()=>Reflect.construct(query,['button']),'TypeError'),'constructable methods');
            check(get.call(null,closedHost)===closed&&query.call({},'#root-closed').length===1,'plain method call');
            const flags=(object,key)=>{const d=Object.getOwnPropertyDescriptor(object,key);return [d.enumerable,d.configurable,d.writable].join(',')};
            check(flags(huaibao.dom,'queryAll')===flags(huaibao.clock,'state'),'descriptor flags');
        });
        await test('static-array-and-dom-removal',()=>{
            const snapshot=huaibao.dom.queryAll('[data-deep]');const extra=button(holder,'later');
            check(snapshot.length===14&&huaibao.dom.queryAll('[data-deep]').length===15,'static array');
            extra.remove();check(huaibao.dom.queryAll('#later').length===0,'removed node remains');
        });
        await test('frame-navigation-replaces-old-document',async()=>{
            const oldQuery=same.contentWindow.huaibao.dom.queryAll;
            const oldHost=huaibao.dom.queryAll('#same-host')[0];
            const oldRoot=huaibao.dom.getShadowRoot(oldHost),oldButton=oldRoot.querySelector('button');
            const loaded=new Promise(resolve=>same.onload=resolve);same.src=location.origin+'/child?case=replaced';await loaded;
            check(huaibao.dom.queryAll('#same-shadow').length===0&&huaibao.dom.queryAll('#replaced-shadow').length===1,'old frame document retained');
            check(throws(()=>oldQuery('[data-deep]'),'TypeError'),'retired realm query remained active');
            check(huaibao.dom.getShadowRoot(oldHost)===oldRoot&&oldRoot.host===oldHost&&oldRoot.querySelector('button')===oldButton,'retained detached node identity changed');
        });
        await test('removed-frame-owner-does-not-query',()=>{
            const oldQuery=same.contentWindow.huaibao.dom.queryAll;same.remove();
            check(huaibao.dom.queryAll('#replaced-shadow').length===0,'removed frame included');
            check(throws(()=>oldQuery('[data-deep]'),'TypeError'),'removed owner query active');
            cross.remove();check(huaibao.dom.queryAll('#cross-shadow').length===0,'removed cross frame included');
        });
        return JSON.stringify({passed:rows.every(row=>row.passed),cases:rows.length,rows,order});
    }finally{holder.remove();}
})()
