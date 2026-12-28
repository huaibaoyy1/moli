//! 接口对象、单例属性与冻结数组；期望值全部取自 Chrome 156 的实际输出。

use super::web_audio_nodes::evaluate;

/// 语音接口的前缀名与正式名。
#[test]
fn prefixed_speech_interfaces_have_standard_names() {
    let result = evaluate(r##"return ['SpeechRecognition','SpeechGrammar','SpeechGrammarList','SpeechRecognitionEvent','SpeechRecognitionErrorEvent','webkitSpeechRecognition','webkitSpeechGrammar','webkitSpeechGrammarList','webkitSpeechRecognitionEvent','webkitSpeechRecognitionError'].map(n=>{const c=globalThis[n],d=Object.getOwnPropertyDescriptor(globalThis,n);return n+':'+(c&&c.name)+':'+(c&&c.prototype[Symbol.toStringTag])+':'+(d&&[+d.writable,+d.enumerable,+d.configurable])}).join('|')"##);
    assert_eq!(result, r##"SpeechRecognition:SpeechRecognition:SpeechRecognition:1,0,1|SpeechGrammar:SpeechGrammar:SpeechGrammar:1,0,1|SpeechGrammarList:SpeechGrammarList:SpeechGrammarList:1,0,1|SpeechRecognitionEvent:SpeechRecognitionEvent:SpeechRecognitionEvent:1,0,1|SpeechRecognitionErrorEvent:SpeechRecognitionErrorEvent:SpeechRecognitionErrorEvent:1,0,1|webkitSpeechRecognition:SpeechRecognition:SpeechRecognition:1,0,1|webkitSpeechGrammar:SpeechGrammar:SpeechGrammar:1,0,1|webkitSpeechGrammarList:SpeechGrammarList:SpeechGrammarList:1,0,1|webkitSpeechRecognitionEvent:SpeechRecognitionEvent:SpeechRecognitionEvent:1,0,1|webkitSpeechRecognitionError:SpeechRecognitionErrorEvent:SpeechRecognitionErrorEvent:1,0,1"##);
}

/// 前缀名与正式名是同一个构造函数。
#[test]
fn prefixed_speech_interfaces_are_aliases() {
    let result = evaluate(r##"return [SpeechRecognition===webkitSpeechRecognition,globalThis.SpeechGrammar===webkitSpeechGrammar,globalThis.SpeechGrammarList===webkitSpeechGrammarList,SpeechRecognitionEvent===webkitSpeechRecognitionEvent,SpeechRecognitionErrorEvent===webkitSpeechRecognitionError].join()"##);
    assert_eq!(result, r##"true,true,true,true,true"##);
}

/// `isTrusted` 取值函数每个事件接口一个，且只接受该接口的实例。
#[test]
fn is_trusted_getter_is_shared_per_interface() {
    let result = evaluate(r##"return (()=>{const g=(o)=>Object.getOwnPropertyDescriptor(o,'isTrusted').get;class X extends Event{};const e=new Event('a'),m=new MouseEvent('a'),f=g(e);return [g(e)===g(m),g(e)===g(new Event('b')),g(new X('a'))===f,f.name,f.length,Object.getOwnPropertyNames(f).join('+'),g(document.createEvent('Event'))===f,g(document.createEvent('CustomEvent'))===g(new CustomEvent('a')),(()=>{try{return f.call(m)}catch(e){return e.message}})(),(()=>{try{return g(m).call(e)}catch(e){return e.message}})()].join('|')})()"##);
    assert_eq!(result, r##"false|true|true|get isTrusted|0|length+name|true|true|false|Illegal invocation"##);
}

/// `wgslLanguageFeatures` 的内容、迭代器与同一性。
#[test]
fn wgsl_language_features_are_a_shared_setlike() {
    let result = evaluate(r##"return (()=>{const w=navigator.gpu&&navigator.gpu.wgslLanguageFeatures;return [String(w),w.size,w===navigator.gpu.wgslLanguageFeatures,[...w].join(),String(w.entries()),String(w.values()),Object.prototype.toString.call(w[Symbol.iterator]()),w.has('x'),(()=>{let r=[];w.forEach((a,b,c)=>r.push(a===b&&c===w));return r.length+','+r[0]})()].join('|')})()"##);
    assert_eq!(result, r##"[object WGSLLanguageFeatures]|13|true|packed_4x8_integer_dot_product,subgroup_uniformity,immediate_address_space,subgroup_id,linear_indexing,readonly_and_readwrite_storage_textures,swizzle_assignment,unrestricted_pointer_parameters,buffer_view,pointer_composite_access,texture_and_sampler_let,texture_formats_tier1,uniform_buffer_standard_layout|[object WGSLLanguageFeatures Iterator]|[object WGSLLanguageFeatures Iterator]|[object WGSLLanguageFeatures Iterator]|false|13,true"##);
}

/// 虚拟键盘矩形。
#[test]
fn virtual_keyboard_rect_is_a_dom_rect() {
    let result = evaluate(r##"return [String(navigator.virtualKeyboard.boundingRect),navigator.virtualKeyboard.boundingRect===navigator.virtualKeyboard.boundingRect,JSON.stringify(navigator.virtualKeyboard.boundingRect)].join('|')"##);
    assert_eq!(result, r##"[object DOMRect]|true|{"x":0,"y":0,"width":0,"height":0,"top":0,"right":0,"bottom":0,"left":0}"##);
}

/// 恒定的冻结字符串列表。
#[test]
fn constant_string_lists_are_frozen_and_shared() {
    let result = evaluate(r##"return [Object.isFrozen(PushManager.supportedContentEncodings),PushManager.supportedContentEncodings===PushManager.supportedContentEncodings,PushManager.supportedContentEncodings.join(),PressureObserver.knownSources===PressureObserver.knownSources,PressureObserver.knownSources.join(),Object.isFrozen(PressureObserver.knownSources)].join('|')"##);
    assert_eq!(result, r##"true|true|aes128gcm,aesgcm|true|cpu|true"##);
}

/// 插件集合的自有属性特性。
#[test]
fn plugin_collections_have_readonly_members() {
    let result = evaluate(r##"return [navigator.plugins,navigator.mimeTypes,navigator.plugins[0]].map(o=>JSON.stringify(Object.entries(Object.getOwnPropertyDescriptors(o)).map(([k,d])=>[k,+d.writable,+d.enumerable,+d.configurable]))).join('|')"##);
    assert_eq!(result, r##"[["0",0,1,1],["1",0,1,1],["2",0,1,1],["3",0,1,1],["4",0,1,1],["PDF Viewer",0,0,1],["Chrome PDF Viewer",0,0,1],["Chromium PDF Viewer",0,0,1],["Microsoft Edge PDF Viewer",0,0,1],["WebKit built-in PDF",0,0,1]]|[["0",0,1,1],["1",0,1,1],["application/pdf",0,0,1],["text/pdf",0,0,1]]|[["0",0,1,1],["1",0,1,1],["application/pdf",0,0,1],["text/pdf",0,0,1]]"##);
}

/// `userAgentData.brands`。
#[test]
fn ua_brands_are_a_fresh_frozen_array() {
    let result = evaluate(r##"return (()=>{const u=navigator.userAgentData.brands;const d=Object.getOwnPropertyDescriptor(u,'length');return [Object.isFrozen(u),d.writable,Object.isFrozen(u[0]),navigator.userAgentData.brands===u].join()})()"##);
    assert_eq!(result, r##"true,false,false,false"##);
}

/// 通知与文件条目的数组。
#[test]
fn notification_and_entry_lists_are_frozen() {
    let result = evaluate(r##"return (()=>{const n=new Notification('a');const a=Object.isFrozen(n.actions),v=Object.isFrozen(n.vibrate);const i=document.createElement('input');return [a,v,n.actions===n.actions,Object.isFrozen(i.webkitEntries),i.webkitEntries===i.webkitEntries].join()})()"##);
    assert_eq!(result, r##"true,true,true,true,false"##);
}

/// `createImageBitmap()` 的参数与来源错误。
#[test]
fn create_image_bitmap_reports_chrome_errors() {
    let result = evaluate(r##"return Promise.all([()=>createImageBitmap(),()=>createImageBitmap(1),()=>createImageBitmap(new Blob(['a'])),()=>createImageBitmap(new ImageData(2,2),0,0,0,1),()=>createImageBitmap(new ImageData(2,2),0,0,1),()=>createImageBitmap(new ImageData(2,2),0,0,1,1).then(b=>b.width),()=>createImageBitmap(new OffscreenCanvas(2,2)).then(b=>b.width),()=>createImageBitmap(new OffscreenCanvas(0,2)),()=>createImageBitmap(new ImageData(4,4),{resizeWidth:2}).then(b=>b.width+'x'+b.height),()=>createImageBitmap(new ImageData(4,4),{resizeWidth:0}),()=>createImageBitmap(null)].map(f=>{try{return Promise.resolve(f()).catch(e=>e.name+': '+e.message)}catch(e){return 'sync '+e.message}})).then(a=>a.join('\n'))"##);
    assert_eq!(result, r##"TypeError: Failed to execute 'createImageBitmap' on 'Window': 1 argument required, but only 0 present.
TypeError: Failed to execute 'createImageBitmap' on 'Window': The provided value is not of type '(Blob or HTMLCanvasElement or HTMLImageElement or HTMLVideoElement or ImageBitmap or ImageData or OffscreenCanvas or SVGImageElement or VideoFrame)'.
InvalidStateError: The source image could not be decoded.
RangeError: Failed to execute 'createImageBitmap' on 'Window': The crop rect width is 0.
TypeError: Failed to execute 'createImageBitmap' on 'Window': Overload resolution failed.
1
InvalidStateError: Failed to execute 'createImageBitmap' on 'Window': The ImageBitmap could not be allocated.
InvalidStateError: Failed to execute 'createImageBitmap' on 'Window': The image source's width is 0.
2x2
InvalidStateError: Failed to execute 'createImageBitmap' on 'Window': The options's resizeWidth or resizeHeight is 0.
TypeError: Failed to execute 'createImageBitmap' on 'Window': The provided value is not of type '(Blob or HTMLCanvasElement or HTMLImageElement or HTMLVideoElement or ImageBitmap or ImageData or OffscreenCanvas or SVGImageElement or VideoFrame)'."##);
}

/// 动画的缺省时间线与 `null` 时间线。
#[test]
fn animation_defaults_to_the_document_timeline() {
    let result = evaluate(r##"return typeof Animation=='undefined'?'无':[new Animation().timeline===document.timeline,new Animation(null).timeline===document.timeline,new Animation(null,null).timeline,new Animation(null,undefined).timeline===document.timeline,new Animation(null,null).playState,(()=>{try{new Animation(null,1)}catch(e){return e.message}})(),document.body.animate([],{timeline:null}).timeline,document.body.animate([],{timeline:null}).playState,document.body.animate([],{timeline:undefined}).timeline===document.timeline,document.body.animate([],1).playState,document.body.animate(null).timeline===document.timeline,(()=>{try{document.body.animate(null,{timeline:1})}catch(e){return e.message}})(),new Animation().playState].join()"##);
    assert_eq!(result, r##"true,true,,true,idle,Failed to construct 'Animation': parameter 2 is not of type 'AnimationTimeline'.,,idle,true,running,true,Failed to execute 'animate' on 'Element': Failed to read the 'timeline' property from 'KeyframeAnimationOptions': Failed to convert value to 'AnimationTimeline'.,idle"##);
}
