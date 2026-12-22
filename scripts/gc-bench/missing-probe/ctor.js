addEventListener('load',async()=>{const o={};for(const k of Object.getOwnPropertyNames(window)){let v;try{v=window[k]}catch(e){continue}if(typeof v!=='function'||!v.prototype||!/^[A-Za-z]/.test(k)||!/^(Worker|SharedWorker|WebSocket|EventSource|RTCPeer|Notification|PaymentRequest|webkitSpeech|SpeechRec|Animation$|AudioContext|webkitAudio)/.test(k))continue;
let r;try{r=new v();r='ok '+Object.prototype.toString.call(r)}catch(e){r=e&&(e.name+': '+e.message)}let c;try{c=v();c='ok'}catch(e){c=e&&(e.name+': '+e.message)}o[k]=[r,c]}
await fetch('/report',{method:'POST',body:JSON.stringify(o)})});
