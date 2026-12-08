/** 构建用户提供的CSS变量/优先级例子并读取结果；无参数，返回纯数据；API错误透传，不改写任何标准函数。 */
globalThis.renderingProbe=function(){
 const style=document.createElement('style');style.textContent='#hx{--p:6} .ha{--p:5} .hb{--q:calc(var(--p) * 4 + 25)} .hb .hc{order:calc(var(--q) + 34)} .hc{order:39}';document.head.appendChild(style);
 const div=document.createElement('div');div.id='hx';div.className='ha';const div2=document.createElement('div');div2.className='hb';const div3=document.createElement('div');div3.className='hc';div2.appendChild(div3);div.appendChild(div2);document.body.appendChild(div);
 const order=[div,div2,div3].map(v=>getComputedStyle(v).order);
 const box=document.createElement('div');box.style.cssText='display:block;width:123px;height:20px';const text=document.createElement('span');text.textContent='MMMMMMMM';box.appendChild(text);document.body.appendChild(box);
 const range=document.createRange();range.selectNodeContents(text);const rect=box.getBoundingClientRect(),tr=range.getBoundingClientRect();const canvas=document.createElement('canvas'),ctx=canvas.getContext('2d');ctx.font='10px sans-serif';
 let badReceiver;try{CSSStyleDeclaration.prototype.getPropertyValue.call({},'width');}catch(e){badReceiver=e.name;}
 return {order,rules:style.sheet.cssRules.length,inlineWidth:box.style.width,computedWidth:getComputedStyle(box).width,offset:box.offsetWidth,rect:{width:rect.width,height:rect.height},textWidth:tr.width,canvasWidth:ctx.measureText('abc').width,badReceiver};
};
