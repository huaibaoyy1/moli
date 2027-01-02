// 替换 WPT 的 testharnessreport.js：把结果放到 window.__wpt，由运行脚本读取
add_completion_callback((t,s)=>{window.__wpt=JSON.stringify({h:s.status,m:s.message,t:t.map(x=>[x.name,x.status,x.message])})});
