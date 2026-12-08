/** 验证shift及默认voice；无参数，返回JSON报告，依赖配套HTTP页面和同源child，基础错误抛出；不替换标准API，finally清理所有自建timer、Worker及DOM。 */
(async()=>{
    const rows=[],timing=[];let timers=[];
    const names=['Microsoft Huihui - Chinese (Simplified, PRC)','Microsoft Kangkang - Chinese (Simplified, PRC)','Microsoft Yaoyao - Chinese (Simplified, PRC)'];
    /** 断言值及说明，无返回，失败抛Error，由各场景收集。 */
    function check(value,message){if(!value)throw Error(message);}
    /** 登记当前场景timer；参数为回调、延迟及是否重复，返回ID，原生异常传播；不修改全局setTimeout。 */
    function timer(run,delay,repeat=false){const id=repeat?setInterval(run,delay):setTimeout(run,delay);timers.push(id);return id;}
    /** 运行独立场景；参数为名称/函数，返回Promise，记录失败继续其余场景，finally释放当前Window timer并恢复运行。 */
    async function test(name,run){timers=[];huaibao.clock.freeze();try{await run();rows.push({name,passed:true});}catch(error){rows.push({name,passed:false,error:String(error.stack??error)});}finally{for(const id of timers)clearTimeout(id);timers=[];huaibao.clock.resume();}}
    /** 同时捕获同步/Promise失败；参数为操作，返回布尔，不把未知成功状态当拒绝。 */
    async function rejected(run){try{await run();return false;}catch{return true;}}
    await test('default-three-native-voices',()=>{
        const voices=speechSynthesis.getVoices();check(voices.length===3,'voice count '+JSON.stringify({type:typeof voices,array:Array.isArray(voices),value:voices}));
        check(voices.every((voice,index)=>voice instanceof SpeechSynthesisVoice&&voice.voiceURI===names[index]&&voice.name===names[index]&&voice.lang==='zh-CN'&&voice.localService===true&&voice.default===(index===0)),'voice fields/brand');
        const again=speechSynthesis.getVoices();check(again!==voices&&again[0]===voices[0],'voice list/element identity');voices.length=0;check(speechSynthesis.getVoices().length===3,'public array mutation changed defaults');
        const get=Object.getOwnPropertyDescriptor(SpeechSynthesisVoice.prototype,'name').get;check(get.call(again[0])===names[0],'voice legal getter');
        check(Object.getPrototypeOf(again[0])===SpeechSynthesisVoice.prototype&&Object.getOwnPropertyNames(again[0]).length===0,'voice prototype/own keys');
        let illegal=false;try{get.call({});}catch(error){illegal=error instanceof TypeError;}check(illegal,'voice illegal getter');
        let construct=false;try{new SpeechSynthesisVoice();}catch(error){construct=error instanceof TypeError;}check(construct,'voice constructor');
        const utterance=new SpeechSynthesisUtterance('测试');utterance.voice=again[0];check(utterance.voice===again[0],'voice native assignment');
    });
    await test('shift-discards-timeouts-and-interval-history',async()=>{
        let ticks=0,once=0;timer(()=>ticks++,1,true);timer(()=>once++,5);
        const before=huaibao.clock.state(),result=await huaibao.clock.shift(9000);
        check(result.dropped===9001&&ticks===0&&once===0,'callbacks executed or wrong dropped '+JSON.stringify({result,ticks,once}));
        check(result.frozen&&huaibao.clock.state().frozen,'shift did not freeze');
        check(Math.abs(result.now-before.now-9000)<.2&&Math.abs(result.performanceNow-before.performanceNow-9000)<.2,'clock readout');
        await huaibao.clock.advance(1);check(ticks===1&&once===0,'one fresh cycle failed');
        await huaibao.clock.advance(9);check(ticks===10&&once===0,'discarded timeout/history replayed');
        timing.push({shiftedMs:9000,dropped:result.dropped,afterTenMs:ticks});
    });
    await test('paused-and-future-window-timers',async()=>{
        let paused=0,future=0,due=0;const id=timer(()=>paused++,20,true);huaibao.timers.pause(id);timer(()=>future++,20);timer(()=>due++,2);
        const remaining=huaibao.timers.list().find(row=>row.id===id).remainingMs;
        const result=await huaibao.clock.shift(10);check(result.dropped===1&&paused===0&&future===0&&due===0,'wrong task selection');
        check(huaibao.timers.list().find(row=>row.id===id).remainingMs===remaining,'paused remaining changed');
        await huaibao.clock.advance(10);check(future===1&&paused===0&&due===0,'future/paused/drop');
        huaibao.timers.resume(id);await huaibao.clock.advance(20);check(paused===1,'paused timer lost');
    });
    await test('iframe-window-timers-included-and-voices-inherited',async()=>{
        const frame=document.createElement('iframe');const loaded=new Promise(resolve=>frame.onload=resolve);frame.src='/child';document.body.appendChild(frame);await loaded;
        try{const child=frame.contentWindow;child.eval('window.childTicks=0;window.childTimer=setInterval(()=>childTicks++,10)');const voices=child.speechSynthesis.getVoices();check(voices.length===3&&voices[0].name===names[0],'child default voices');const result=await huaibao.clock.shift(100);check(result.dropped===10&&child.childTicks===0,'child missed timer not discarded');await huaibao.clock.advance(10);check(child.childTicks===1,'child next cycle');}finally{frame.contentWindow.clearInterval(frame.contentWindow.childTimer);frame.remove();}
    });
    await test('animation-frame-not-counted-as-window-timer',async()=>{
        let raf=0;const id=requestAnimationFrame(()=>raf++);try{const result=await huaibao.clock.shift(100);check(result.dropped===0&&raf===0,'RAF state '+JSON.stringify({result,raf}));await huaibao.clock.advance(1);check(raf===1,'RAF task lost');}finally{cancelAnimationFrame(id);}
    });
    await test('worker-queue-remains-pending',async()=>{
        const url=URL.createObjectURL(new Blob([`let fired=0;onmessage=event=>{if(event.data==='arm'){setTimeout(()=>{fired++;postMessage({kind:'fired',fired})},100);postMessage({kind:'armed'})}else if(event.data==='status')postMessage({kind:'status',fired})};postMessage({kind:'ready'});`],{type:'application/javascript'}));
        const worker=new Worker(url),messages=[],waiters=[];
        worker.onmessage=event=>{messages.push(event.data);for(const waiter of waiters)if(waiter.kind===event.data.kind)waiter.resolve(event.data);};
        const wait=kind=>{const value=messages.find(row=>row.kind===kind);return value?Promise.resolve(value):new Promise(resolve=>waiters.push({kind,resolve}));};
        try{await wait('ready');worker.postMessage('arm');await wait('armed');const before=await huaibao.workers.controlTimers(worker,'list');const result=await huaibao.clock.shift(1000);worker.postMessage('status');const status=await wait('status');const after=await huaibao.workers.controlTimers(worker,'list');check(result.dropped===0&&status.fired===0&&after.length===before.length&&after.length===1,'worker queue changed or ran');await huaibao.clock.advance(1);const fired=await wait('fired');check(fired.fired===1,'worker timer disappeared');}finally{worker.terminate();URL.revokeObjectURL(url);}
    });
    await test('input-press-held-through-shift-and-one-cycle',async()=>{
        const button=document.createElement('button');button.style.cssText='position:fixed;left:20px;top:20px;width:120px;height:45px';document.body.appendChild(button);const events=[];
        for(const type of ['pointerdown','pointerup','click'])button.addEventListener(type,event=>events.push({type,trusted:event.isTrusted,stamp:event.timeStamp}));
        try{await huaibao.input.pointerDown(button);let refreshes=0;timer(()=>refreshes++,1,true);const result=await huaibao.clock.shift(8000);check(events.length===1&&refreshes===0&&result.dropped===8000,'input changed by shift');await huaibao.clock.advance(1);check(refreshes===1,'not exactly one post-shift refresh');await huaibao.input.pointerUp();check(events.map(row=>row.type).join(',')==='pointerdown,pointerup,click'&&events.every(row=>row.trusted),'input sequence lost');check(events[1].stamp-events[0].stamp>=8000,'logical hold duration');}finally{try{await huaibao.input.pointerUp();}catch{}button.remove();}
    });
    await test('advance-in-flight-rejects-shift-without-dropping',async()=>{
        let count=0;timer(()=>count++,10);const pending=huaibao.clock.advance(20);check(await rejected(()=>huaibao.clock.shift(9000)),'overlap accepted');await pending;check(count===1,'advance task was discarded');
    });
    await test('input-queue-in-flight-rejects-shift',async()=>{
        const before=huaibao.clock.state().now;const pending=huaibao.input.mouseMove([{x:30,y:30,timeOffsetMs:50}]);check(await rejected(()=>huaibao.clock.shift(9000)),'input overlap accepted');await pending;check(Math.abs(huaibao.clock.state().now-before-50)<.2,'input queue or time modified');
    });
    await test('shift-from-advance-timer-is-rejected',async()=>{
        let pending;timer(()=>{pending=huaibao.clock.shift(100).then(()=>false,()=>true)},1);await huaibao.clock.advance(1);check(await pending,'nested shift accepted');
    });
    await test('invalid-delta-and-zero-shift',async()=>{
        const before=huaibao.clock.state();for(const value of [-1,NaN,Infinity,86400000001,undefined])check(await rejected(()=>huaibao.clock.shift(value)),'invalid shift accepted');check(huaibao.clock.state().now===before.now,'invalid shift changed time');let count=0;timer(()=>count++,0);const result=await huaibao.clock.shift(0);check(result.dropped===1&&count===0,'zero shift failed');await huaibao.clock.advance(1);check(count===0,'zero-shift timeout replayed');
    });
    await test('method-shape-and-plain-call',async()=>{
        const fn=huaibao.clock.shift;check(fn.name==='shift'&&fn.length===1,'shape');check(await rejected(()=>Reflect.construct(fn,[1])),'constructable');const result=await fn.call(null,1);check(result.frozen&&typeof result.performanceNow==='number','plain call');
    });
    return JSON.stringify({passed:rows.every(row=>row.passed),cases:rows.length,rows,timing,voices:names});
})()
