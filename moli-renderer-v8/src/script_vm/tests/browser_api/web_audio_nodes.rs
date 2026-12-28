//! 期望值全部取自 Chrome 156 的实际输出；音频节点的默认值、校验顺序与报错文字须逐字一致。

use super::*;

/// 在页面里执行片段，返回其（兑现后的）字符串结果。
pub(super) fn evaluate(script: &str) -> String {
    let mut vm = new_parsed_test_vm("https://audio-nodes.test/", "<!doctype html><body></body>");
    vm.exec(&format!("(async () => {{ globalThis.__audioResult = String(await (async () => {{ {script}\n }})()); }})().catch(error => {{ globalThis.__audioResult = 'rejected ' + error; }});"), None)
        .expect("audio probe should execute");
    for _ in 0..8 {
        if vm.eval("typeof globalThis.__audioResult").expect("probe state") == "string" { break; }
    }
    vm.eval("globalThis.__audioResult").expect("audio probe should settle")
}

/// 声道数、模式与解释方式的取值限制。
#[test]
fn channel_setters_follow_each_node_rules() {
    let result = evaluate(r##"const T=f=>{try{return String(f())}catch(e){return e.name+': '+e.message}};const a=new OfflineAudioContext(3,1,44100),b=new AudioContext();const g=a.createGain(),d=a.createDynamicsCompressor(),s=a.createScriptProcessor(),f=a.destination,o=b.destination;return [()=>{g.channelCount=0},()=>{g.channelCount=33},()=>{g.channelCount=5;return g.channelCount},()=>{g.channelCountMode='explicit';return g.channelCountMode},()=>{g.channelCountMode='x';return g.channelCountMode},()=>{g.channelInterpretation='discrete';return g.channelInterpretation},()=>{g.channelInterpretation='x';return g.channelInterpretation},()=>{d.channelCount=3},()=>{d.channelCount=0},()=>{d.channelCountMode='max'},()=>{d.channelCountMode='explicit';return d.channelCountMode},()=>{s.channelCount=1},()=>{s.channelCountMode='max'},()=>{s.channelInterpretation='discrete';return s.channelInterpretation},()=>{f.channelCount=1},()=>{f.channelCount=3},()=>{f.channelCountMode='max'},()=>{o.channelCount=3},()=>{o.channelCount=1;return o.channelCount},()=>{o.channelCountMode='max';return o.channelCountMode},()=>{f.channelInterpretation='discrete';return f.channelInterpretation}].map(T).join('\n')"##);
    assert_eq!(result, r##"NotSupportedError: Failed to set the 'channelCount' property on 'AudioNode': The channel count provided (0) is outside the range [1, 32].
NotSupportedError: Failed to set the 'channelCount' property on 'AudioNode': The channel count provided (33) is outside the range [1, 32].
5
explicit
explicit
discrete
discrete
NotSupportedError: Failed to set the 'channelCount' property on 'AudioNode': The channelCount provided (3) is outside the range [1, 2].
NotSupportedError: Failed to set the 'channelCount' property on 'AudioNode': The channelCount provided (0) is outside the range [1, 2].
NotSupportedError: Failed to set the 'channelCountMode' property on 'AudioNode': The provided value 'max' is not an allowed value for ChannelCountMode
explicit
NotSupportedError: Failed to set the 'channelCount' property on 'AudioNode': channelCount cannot be changed from 2 to 1
NotSupportedError: Failed to set the 'channelCountMode' property on 'AudioNode': channelCountMode cannot be changed from 'explicit' to 'max'
discrete
undefined
undefined
undefined
IndexSizeError: Failed to set the 'channelCount' property on 'AudioNode': The channel count provided (3) is outside the range [1, 2].
1
max
discrete"##);
}

/// 各节点构造选项的转换与校验。
#[test]
fn constructor_options_are_validated_in_dictionary_order() {
    let result = evaluate(r##"const T=f=>{try{return String(f())}catch(e){return e.name+': '+e.message}};const a=new OfflineAudioContext(1,1,44100);const k=(n,o)=>new globalThis[n](a,o);return [()=>k('WaveShaperNode',{curve:[0,1],oversample:'2x'}).curve,()=>k('WaveShaperNode',{oversample:'x'}),()=>k('WaveShaperNode',{curve:[1]}),()=>k('WaveShaperNode',1),()=>k('ConvolverNode',{disableNormalization:true}).normalize,()=>k('ConvolverNode',{buffer:1}),()=>k('PannerNode',{panningModel:'x'}),()=>k('PannerNode',{panningModel:'HRTF',positionX:3,orientationX:2,refDistance:4}).positionX.value,()=>k('PannerNode',{refDistance:-1}),()=>k('PannerNode',{distanceModel:'x'}),()=>k('ChannelSplitterNode',{numberOfOutputs:40}),()=>k('ChannelSplitterNode',{numberOfOutputs:2}).channelCount,()=>k('ChannelSplitterNode',{channelCount:2}),()=>k('ChannelMergerNode',{numberOfInputs:2}).numberOfInputs,()=>k('ChannelMergerNode',{channelCount:2}),()=>k('DelayNode',{maxDelayTime:2,delayTime:1.5}).delayTime.maxValue,()=>k('DelayNode',{maxDelayTime:0}),()=>k('IIRFilterNode',{}),()=>k('IIRFilterNode',{feedback:[1]}),()=>k('IIRFilterNode',{feedback:[1],feedforward:[1]}),()=>k('IIRFilterNode',{feedback:[0],feedforward:[1]}),()=>k('PeriodicWave',{real:[1]}),()=>k('PeriodicWave',{real:[1,2]}),()=>k('PeriodicWave',{imag:[1,2],real:[1]}),()=>k('PeriodicWave',1),()=>k('StereoPannerNode',{pan:.5}).pan.value,()=>k('ConstantSourceNode',{offset:2}).offset.value,()=>k('PannerNode',{channelCount:3}),()=>k('GainNode',{channelCount:0}),()=>k('GainNode',{channelCountMode:'x'}),()=>k('GainNode',{channelInterpretation:'x'}),()=>new DelayNode(1),()=>k('IIRFilterNode'),()=>k('OscillatorNode',{type:'custom',periodicWave:a.createPeriodicWave([0,1],[0,1])}).type,()=>{const o=a.createOscillator();o.setPeriodicWave(a.createPeriodicWave([0,1],[0,1]));return o.type},()=>{const o=a.createOscillator();o.setPeriodicWave(1)}].map(T).join('\n')"##);
    assert_eq!(result, r##"0,1
TypeError: Failed to construct 'WaveShaperNode': Failed to read the 'oversample' property from 'WaveShaperOptions': The provided value 'x' is not a valid enum value of type OverSampleType.
InvalidAccessError: Failed to construct 'WaveShaperNode': The curve length provided (1) is less than the minimum bound (2).
TypeError: Failed to construct 'WaveShaperNode': The provided value is not of type 'WaveShaperOptions'.
false
TypeError: Failed to construct 'ConvolverNode': Failed to read the 'buffer' property from 'ConvolverOptions': Failed to convert value to 'AudioBuffer'.
TypeError: Failed to construct 'PannerNode': Failed to read the 'panningModel' property from 'PannerOptions': The provided value 'x' is not a valid enum value of type PanningModelType.
3
RangeError: Failed to construct 'PannerNode': The refDistance provided (-1) is less than the minimum bound (0).
TypeError: Failed to construct 'PannerNode': Failed to read the 'distanceModel' property from 'PannerOptions': The provided value 'x' is not a valid enum value of type DistanceModelType.
IndexSizeError: Failed to construct 'ChannelSplitterNode': The number of outputs provided (40) is outside the range [1, 32].
2
InvalidStateError: Failed to construct 'ChannelSplitterNode': ChannelSplitter: channelCount cannot be changed from 6
2
InvalidStateError: Failed to construct 'ChannelMergerNode': ChannelMerger: channelCount cannot be changed from 1
2
NotSupportedError: Failed to construct 'DelayNode': The max delay time provided (0) is outside the range (0, 180).
TypeError: Failed to construct 'IIRFilterNode': Failed to read the 'feedback' property from 'IIRFilterOptions': Required member is undefined.
TypeError: Failed to construct 'IIRFilterNode': Failed to read the 'feedforward' property from 'IIRFilterOptions': Required member is undefined.
[object IIRFilterNode]
InvalidStateError: Failed to construct 'IIRFilterNode': First feedback coefficient cannot be zero.
IndexSizeError: Failed to construct 'PeriodicWave': The length of the real array provided (1) is less than the minimum bound (2).
[object PeriodicWave]
IndexSizeError: Failed to construct 'PeriodicWave': length of real array (1) and length of imaginary array (2) must match.
TypeError: Failed to construct 'PeriodicWave': The provided value is not of type 'PeriodicWaveOptions'.
0.5
2
NotSupportedError: Failed to construct 'PannerNode': The channelCount provided (3) is outside the range [1, 2].
NotSupportedError: Failed to construct 'GainNode': The channel count provided (0) is outside the range [1, 32].
TypeError: Failed to construct 'GainNode': Failed to read the 'channelCountMode' property from 'AudioNodeOptions': The provided value 'x' is not a valid enum value of type ChannelCountMode.
TypeError: Failed to construct 'GainNode': Failed to read the 'channelInterpretation' property from 'AudioNodeOptions': The provided value 'x' is not a valid enum value of type ChannelInterpretation.
TypeError: Failed to construct 'DelayNode': parameter 1 is not of type 'BaseAudioContext'.
TypeError: Failed to construct 'IIRFilterNode': The provided value is not of type 'IIRFilterOptions'.
custom
custom
TypeError: Failed to execute 'setPeriodicWave' on 'OscillatorNode': parameter 1 is not of type 'PeriodicWave'."##);
}

/// `connect()` 的重载、端口与上下文检查。
#[test]
fn connect_checks_ports_and_contexts() {
    let result = evaluate(r##"const T=f=>{try{return String(f())}catch(e){return e.name+': '+e.message}};const a=new OfflineAudioContext(3,1,44100),c=new OfflineAudioContext(1,1,44100);const g=a.createGain(),h=a.createGain(),o=a.createOscillator(),s=a.createChannelSplitter(2),m=a.createChannelMerger(2);return [()=>g.connect(h)===h,()=>g.connect(h.gain),()=>g.connect(c.destination),()=>g.connect(c.createGain().gain),()=>g.connect(1),()=>g.connect({}),()=>g.connect(null),()=>g.connect(h,1),()=>g.connect(h,0,1),()=>g.connect(o),()=>a.destination.connect(g),()=>g.connect(h.gain,1),()=>g.connect(h.gain,0,5),()=>s.connect(m,1,1)===m,()=>s.connect(m,2),()=>s.connect(m,0,2),()=>g.connect(h,-1),()=>g.connect(),()=>g.connect(g)===g].map(T).join('\n')"##);
    assert_eq!(result, r##"true
undefined
InvalidAccessError: Failed to execute 'connect' on 'AudioNode': cannot connect to an AudioNode belonging to a different audio context.
InvalidAccessError: Failed to execute 'connect' on 'AudioNode': cannot connect to an AudioParam belonging to a different audio context.
TypeError: Failed to execute 'connect' on 'AudioNode': Overload resolution failed.
TypeError: Failed to execute 'connect' on 'AudioNode': Overload resolution failed.
TypeError: Failed to execute 'connect' on 'AudioNode': Overload resolution failed.
IndexSizeError: Failed to execute 'connect' on 'AudioNode': output index (1) exceeds number of outputs (1).
IndexSizeError: Failed to execute 'connect' on 'AudioNode': input index (1) exceeds number of inputs (1).
IndexSizeError: Failed to execute 'connect' on 'AudioNode': input index (0) exceeds number of inputs (0).
IndexSizeError: Failed to execute 'connect' on 'AudioNode': output index (0) exceeds number of outputs (0).
IndexSizeError: Failed to execute 'connect' on 'AudioNode': output index (1) exceeds number of outputs (1).
TypeError: Failed to execute 'connect' on 'AudioNode': parameter 1 is not of type 'AudioNode'.
true
IndexSizeError: Failed to execute 'connect' on 'AudioNode': output index (2) exceeds number of outputs (2).
IndexSizeError: Failed to execute 'connect' on 'AudioNode': input index (2) exceeds number of inputs (2).
IndexSizeError: Failed to execute 'connect' on 'AudioNode': output index (4294967295) exceeds number of outputs (1).
TypeError: Failed to execute 'connect' on 'AudioNode': 1 argument required, but only 0 present.
true"##);
}

/// `disconnect()` 的端口检查与未连接报错。
#[test]
fn disconnect_reports_missing_connections() {
    let result = evaluate(r##"const T=f=>{try{return String(f())}catch(e){return e.name+': '+e.message}};const a=new OfflineAudioContext(3,1,44100),c=new OfflineAudioContext(1,1,44100);const g=a.createGain(),h=a.createGain(),o=a.createOscillator(),s=a.createChannelSplitter(2),m=a.createChannelMerger(2);return [()=>g.disconnect(),()=>g.disconnect(0),()=>g.disconnect(1),()=>g.disconnect(h),()=>g.disconnect(h.gain),()=>{g.connect(h);return g.disconnect(h)},()=>{g.connect(h.gain);return g.disconnect(h.gain)},()=>{g.connect(h);g.disconnect(h,1)},()=>{g.connect(h);g.disconnect(h,0,1)},()=>{g.connect(h);g.disconnect(h,0,0)},()=>g.disconnect(h,0),()=>g.disconnect(h,0,0),()=>{g.connect(h.gain);g.disconnect(h.gain,1)},()=>{g.disconnect(h.gain,0)},()=>{g.disconnect(h.gain,0)},()=>g.disconnect({}),()=>g.disconnect('a'),()=>g.disconnect(-1),()=>g.disconnect(null),()=>g.disconnect(undefined),()=>a.destination.disconnect(0),()=>{s.connect(m,1,1);s.disconnect(m,0,0)},()=>s.disconnect(m,1,1),()=>g.disconnect(c.destination)].map(T).join('\n')"##);
    assert_eq!(result, r##"undefined
undefined
IndexSizeError: Failed to execute 'disconnect' on 'AudioNode': The output index provided (1) is outside the range [0, 0].
InvalidAccessError: Failed to execute 'disconnect' on 'AudioNode': the given destination is not connected.
InvalidAccessError: Failed to execute 'disconnect' on 'AudioNode': the given AudioParam is not connected.
undefined
undefined
IndexSizeError: Failed to execute 'disconnect' on 'AudioNode': The output index provided (1) is outside the range [0, 0].
IndexSizeError: Failed to execute 'disconnect' on 'AudioNode': The input index provided (1) is outside the range [0, 0].
undefined
InvalidAccessError: Failed to execute 'disconnect' on 'AudioNode': output (0) is not connected to the given destination.
InvalidAccessError: Failed to execute 'disconnect' on 'AudioNode': output (0) is not connected to the input (0) of the destination.
IndexSizeError: Failed to execute 'disconnect' on 'AudioNode': The output index provided (1) is outside the range [0, 0].
undefined
InvalidAccessError: Failed to execute 'disconnect' on 'AudioNode': specified destination AudioParam and node output (0) are not connected.
undefined
undefined
IndexSizeError: Failed to execute 'disconnect' on 'AudioNode': The output index provided (4294967295) is outside the range [0, 0].
undefined
undefined
IndexSizeError: Failed to execute 'disconnect' on 'AudioNode': The output index provided (0) is outside the range [0, 4294967295].
InvalidAccessError: Failed to execute 'disconnect' on 'AudioNode': output (0) is not connected to the input (0) of the destination.
undefined
InvalidAccessError: Failed to execute 'disconnect' on 'AudioNode': cannot disconnect from an AudioNode belonging to a different audio context."##);
}

/// 全部节点属性与 `AudioParam` 的默认值和范围。
#[test]
fn node_attributes_have_chrome_defaults() {
    let result = evaluate(r##"return (()=>{const a=new OfflineAudioContext(3,1,44100),b=new AudioContext();const P=p=>[p.defaultValue,p.value,p.minValue,p.maxValue,p.automationRate].join();const out=[];const show=(l,n)=>{for(let p=Object.getPrototypeOf(n);p&&p!==EventTarget.prototype&&p!==Object.prototype;p=Object.getPrototypeOf(p))for(const k of Object.keys(p)){let v;try{v=n[k]}catch(e){v=e.message}if(v instanceof AudioParam)out.push(l+'.'+k+'='+P(v));else if(typeof v!=='function'&&k!=='context')out.push(l+'.'+k+'='+String(v))}};show('L',a.listener);show('G',a.createGain());show('O',a.createOscillator());show('BS',a.createBufferSource());show('BQ',a.createBiquadFilter());show('DC',a.createDynamicsCompressor());show('AN',a.createAnalyser());show('SP',a.createScriptProcessor());show('MD',b.createMediaStreamDestination());show('ME',b.createMediaElementSource(document.createElement('audio')));return out.join('\n')})()"##);
    assert_eq!(result, r##"L.positionX=0,0,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
L.positionY=0,0,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
L.positionZ=0,0,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
L.forwardX=0,0,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
L.forwardY=0,0,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
L.forwardZ=-1,-1,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
L.upX=0,0,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
L.upY=1,1,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
L.upZ=0,0,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
G.gain=1,1,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
G.numberOfInputs=1
G.numberOfOutputs=1
G.channelCount=2
G.channelCountMode=max
G.channelInterpretation=speakers
O.type=sine
O.frequency=440,440,-22050,22050,a-rate
O.detune=0,0,-153600,153600,a-rate
O.onended=null
O.numberOfInputs=0
O.numberOfOutputs=1
O.channelCount=2
O.channelCountMode=max
O.channelInterpretation=speakers
BS.buffer=null
BS.playbackRate=1,1,-3.4028234663852886e+38,3.4028234663852886e+38,k-rate
BS.detune=0,0,-3.4028234663852886e+38,3.4028234663852886e+38,k-rate
BS.loop=false
BS.loopStart=0
BS.loopEnd=0
BS.onended=null
BS.numberOfInputs=0
BS.numberOfOutputs=1
BS.channelCount=2
BS.channelCountMode=max
BS.channelInterpretation=speakers
BQ.type=lowpass
BQ.frequency=350,350,0,22050,a-rate
BQ.detune=0,0,-153600,153600,a-rate
BQ.Q=1,1,-3.4028234663852886e+38,3.4028234663852886e+38,a-rate
BQ.gain=0,0,-3.4028234663852886e+38,1541.273681640625,a-rate
BQ.numberOfInputs=1
BQ.numberOfOutputs=1
BQ.channelCount=2
BQ.channelCountMode=max
BQ.channelInterpretation=speakers
DC.threshold=-24,-24,-100,0,k-rate
DC.knee=30,30,0,40,k-rate
DC.ratio=12,12,1,20,k-rate
DC.reduction=0
DC.attack=0.003000000026077032,0.003000000026077032,0,1,k-rate
DC.release=0.25,0.25,0,1,k-rate
DC.numberOfInputs=1
DC.numberOfOutputs=1
DC.channelCount=2
DC.channelCountMode=clamped-max
DC.channelInterpretation=speakers
AN.fftSize=2048
AN.frequencyBinCount=1024
AN.minDecibels=-100
AN.maxDecibels=-30
AN.smoothingTimeConstant=0.8
AN.numberOfInputs=1
AN.numberOfOutputs=1
AN.channelCount=2
AN.channelCountMode=max
AN.channelInterpretation=speakers
SP.onaudioprocess=null
SP.bufferSize=256
SP.numberOfInputs=1
SP.numberOfOutputs=1
SP.channelCount=2
SP.channelCountMode=explicit
SP.channelInterpretation=speakers
MD.stream=[object MediaStream]
MD.numberOfInputs=1
MD.numberOfOutputs=0
MD.channelCount=2
MD.channelCountMode=explicit
MD.channelInterpretation=speakers
ME.mediaElement=[object HTMLAudioElement]
ME.numberOfInputs=0
ME.numberOfOutputs=1
ME.channelCount=2
ME.channelCountMode=max
ME.channelInterpretation=speakers"##);
}

/// 脚本处理、缓冲音源与分析节点的校验。
#[test]
fn remaining_node_attributes_validate_like_chrome() {
    let result = evaluate(r##"const T=f=>{try{return String(f())}catch(e){return e.name+': '+e.message}};const a=new OfflineAudioContext(3,1,44100),b=new AudioContext();const f=a.destination;return [()=>{f.channelCount=1;return f.channelCount},()=>{f.channelCountMode='max';return f.channelCountMode},()=>{b.destination.channelCount=0},()=>a.createScriptProcessor(100),()=>a.createScriptProcessor(256,0,0),()=>a.createScriptProcessor(256,33,0),()=>a.createScriptProcessor(256,1,33),()=>a.createScriptProcessor(256,1,1).channelCount,()=>a.createScriptProcessor(0).bufferSize,()=>a.createScriptProcessor(256).onaudioprocess,()=>{const g=a.createGain();g.gain.automationRate='k-rate';return g.gain.automationRate},()=>{const g=a.createDynamicsCompressor();g.ratio.automationRate='a-rate'},()=>{const x=a.createBufferSource();x.buffer=1},()=>{const x=a.createBufferSource(),y=a.createBuffer(1,1,44100);x.buffer=y;x.buffer=null;x.buffer=y},()=>{const x=a.createBufferSource(),y=a.createBuffer(1,1,44100);x.buffer=y;x.buffer=y;return x.buffer===y},()=>{const x=a.createBufferSource(),y=a.createBuffer(1,1,44100);x.buffer=y;x.buffer=a.createBuffer(1,1,44100)},()=>{const x=a.createBufferSource();x.loop=1;x.loopStart='3';return x.loop+','+x.loopStart},()=>{const x=a.createBufferSource();x.loopStart=NaN},()=>{const x=a.createBufferSource();x.start(0,-1)},()=>{const x=a.createBufferSource();x.start(0,0,-1)},()=>new AudioBufferSourceNode(a,{buffer:a.createBuffer(1,1,44100),loop:true,playbackRate:2}).playbackRate.value,()=>new AudioBufferSourceNode(a).buffer,()=>{const x=a.createAnalyser();x.fftSize=100},()=>{const x=a.createAnalyser();x.minDecibels=0},()=>{const x=a.createAnalyser();x.smoothingTimeConstant=2},()=>{const x=a.createAnalyser();x.maxDecibels=-100}].map(T).join('\n')"##);
    assert_eq!(result, r##"1
max
NotSupportedError: Failed to set the 'channelCount' property on 'AudioNode': The channel count cannot be set to 0.
IndexSizeError: Failed to execute 'createScriptProcessor' on 'BaseAudioContext': buffer size (100) must be 0 or a power of two between 256 and 16384.
IndexSizeError: Failed to execute 'createScriptProcessor' on 'BaseAudioContext': number of input channels and output channels cannot both be zero.
IndexSizeError: Failed to execute 'createScriptProcessor' on 'BaseAudioContext': number of input channels (33) exceeds maximum (32).
IndexSizeError: Failed to execute 'createScriptProcessor' on 'BaseAudioContext': number of output channels (33) exceeds maximum (32).
1
256
null
k-rate
InvalidStateError: Failed to set the 'automationRate' property on 'AudioParam': DynamicsCompressor.ratio.automationRate is fixed and cannot be changed to "a-rate"
TypeError: Failed to set the 'buffer' property on 'AudioBufferSourceNode': Failed to convert value to 'AudioBuffer'.
InvalidStateError: Failed to set the 'buffer' property on 'AudioBufferSourceNode': Cannot set buffer to non-null after it has been already been set to a non-null buffer
InvalidStateError: Failed to set the 'buffer' property on 'AudioBufferSourceNode': Cannot set buffer to non-null after it has been already been set to a non-null buffer
InvalidStateError: Failed to set the 'buffer' property on 'AudioBufferSourceNode': Cannot set buffer to non-null after it has been already been set to a non-null buffer
true,3
TypeError: Failed to set the 'loopStart' property on 'AudioBufferSourceNode': The provided double value is non-finite.
RangeError: Failed to execute 'start' on 'AudioBufferSourceNode': The offset provided (-1) is less than the minimum bound (0).
RangeError: Failed to execute 'start' on 'AudioBufferSourceNode': The duration provided (-1) is less than the minimum bound (0).
2
null
IndexSizeError: Failed to set the 'fftSize' property on 'AnalyserNode': The value provided (100) is not a power of two.
IndexSizeError: Failed to set the 'minDecibels' property on 'AnalyserNode': The minDecibels provided (0) is greater than the maximum bound (-30).
IndexSizeError: Failed to set the 'smoothingTimeConstant' property on 'AnalyserNode': The smoothing value provided (2) is outside the range [0, 1].
IndexSizeError: Failed to set the 'maxDecibels' property on 'AnalyserNode': The maxDecibels provided (-100) is less than or equal to the minimum bound (-100)."##);
}

/// `AudioParam` 的取值范围、自动化方法校验与曲线重叠。
#[test]
fn audio_param_automation_validates_and_detects_overlaps() {
    let result = evaluate(r##"const T=f=>{try{return String(f())}catch(e){return e.name+': '+e.message}};const a=new OfflineAudioContext(3,1,44100);const p=a.createGain().gain,q=a.createDynamicsCompressor().threshold;return [()=>{p.value=0.1;return p.value},()=>{q.value=5;return q.value},()=>{q.value=-500;return q.value},()=>{p.value=NaN},()=>{p.value='x'},()=>{p.value=1e40},()=>p.setValueAtTime(1,0)===p,()=>p.setValueAtTime(1,-1),()=>p.setValueAtTime(NaN,0),()=>p.setValueAtTime(1),()=>p.setValueAtTime(1,NaN),()=>p.linearRampToValueAtTime(1,-1),()=>p.exponentialRampToValueAtTime(0,1),()=>p.exponentialRampToValueAtTime(1e-50,1),()=>p.exponentialRampToValueAtTime(1,-1),()=>p.setTargetAtTime(1,-1,1),()=>p.setTargetAtTime(1,0,-1),()=>p.setTargetAtTime(1,0,0)===p,()=>p.setValueCurveAtTime([1],0,1),()=>p.setValueCurveAtTime([1,2],-1,1),()=>p.setValueCurveAtTime([1,2],0,0),()=>p.setValueCurveAtTime([1,2],0,-1),()=>p.setValueCurveAtTime(1,0,1),()=>p.setValueCurveAtTime([1,NaN],0,1),()=>p.setValueCurveAtTime([1,2],5,1)===p,()=>p.setValueAtTime(1,5.5),()=>p.linearRampToValueAtTime(1,5.5),()=>p.setTargetAtTime(1,5.5,1),()=>p.exponentialRampToValueAtTime(1,5.5),()=>p.setValueCurveAtTime([1,2],5.5,1),()=>p.setValueCurveAtTime([1,2],4,2),()=>p.setValueAtTime(1,6)===p,()=>p.cancelScheduledValues(-1),()=>p.cancelScheduledValues(NaN),()=>p.cancelAndHoldAtTime(-1),()=>p.cancelScheduledValues(0)===p,()=>p.cancelAndHoldAtTime(0)===p,()=>p.value,()=>{p.automationRate='x';return p.automationRate}].map(T).join('\n')"##);
    assert_eq!(result, r##"0.10000000149011612
0
-100
TypeError: Failed to set the 'value' property on 'AudioParam': The provided float value is non-finite.
TypeError: Failed to set the 'value' property on 'AudioParam': The provided float value is non-finite.
TypeError: Failed to set the 'value' property on 'AudioParam': The provided float value is non-finite.
true
RangeError: Failed to execute 'setValueAtTime' on 'AudioParam': Time must be a finite non-negative number: -1
TypeError: Failed to execute 'setValueAtTime' on 'AudioParam': The provided float value is non-finite.
TypeError: Failed to execute 'setValueAtTime' on 'AudioParam': 2 arguments required, but only 1 present.
TypeError: Failed to execute 'setValueAtTime' on 'AudioParam': The provided double value is non-finite.
RangeError: Failed to execute 'linearRampToValueAtTime' on 'AudioParam': Time must be a finite non-negative number: -1
RangeError: Failed to execute 'exponentialRampToValueAtTime' on 'AudioParam': The float target value provided (0) should not be in the range (-1.40130e-45, 1.40130e-45).
RangeError: Failed to execute 'exponentialRampToValueAtTime' on 'AudioParam': The float target value provided (0) should not be in the range (-1.40130e-45, 1.40130e-45).
RangeError: Failed to execute 'exponentialRampToValueAtTime' on 'AudioParam': Time must be a finite non-negative number: -1
RangeError: Failed to execute 'setTargetAtTime' on 'AudioParam': Time must be a finite non-negative number: -1
RangeError: Failed to execute 'setTargetAtTime' on 'AudioParam': Time constant must be a finite non-negative number: -1
true
InvalidStateError: Failed to execute 'setValueCurveAtTime' on 'AudioParam': The curve length provided (1) is less than the minimum bound (2).
RangeError: Failed to execute 'setValueCurveAtTime' on 'AudioParam': Time must be a finite non-negative number: -1
RangeError: Failed to execute 'setValueCurveAtTime' on 'AudioParam': Duration must be a finite positive number: 0
RangeError: Failed to execute 'setValueCurveAtTime' on 'AudioParam': Duration must be a finite positive number: -1
TypeError: Failed to execute 'setValueCurveAtTime' on 'AudioParam': The provided value cannot be converted to a sequence.
TypeError: Failed to execute 'setValueCurveAtTime' on 'AudioParam': The provided float value is non-finite.
true
NotSupportedError: Failed to execute 'setValueAtTime' on 'AudioParam': setValueAtTime(1, 5.5) overlaps setValueCurveAtTime(..., 5, 1)
NotSupportedError: Failed to execute 'linearRampToValueAtTime' on 'AudioParam': linearRampToValueAtTime(1, 5.5) overlaps setValueCurveAtTime(..., 5, 1)
NotSupportedError: Failed to execute 'setTargetAtTime' on 'AudioParam': setTargetAtTime(1, 5.5, 1) overlaps setValueCurveAtTime(..., 5, 1)
NotSupportedError: Failed to execute 'exponentialRampToValueAtTime' on 'AudioParam': exponentialRampToValue(1, 5.5) overlaps setValueCurveAtTime(..., 5, 1)
NotSupportedError: Failed to execute 'setValueCurveAtTime' on 'AudioParam': setValueCurveAtTime(..., 5.5, 1) overlaps setValueCurveAtTime(..., 5, 1)
NotSupportedError: Failed to execute 'setValueCurveAtTime' on 'AudioParam': setValueCurveAtTime(..., 4, 2) overlaps setValueCurveAtTime(..., 5, 1)
true
RangeError: Failed to execute 'cancelScheduledValues' on 'AudioParam': Time must be a finite non-negative number: -1
TypeError: Failed to execute 'cancelScheduledValues' on 'AudioParam': The provided double value is non-finite.
RangeError: Failed to execute 'cancelAndHoldAtTime' on 'AudioParam': Time must be a finite non-negative number: -1
true
true
0.10000000149011612
a-rate"##);
}

/// 参数与振荡器状态。
#[test]
fn oscillator_and_param_state_follow_chrome() {
    let result = evaluate(r##"const T=f=>{try{return String(f())}catch(e){return e.name+': '+e.message}};const a=new OfflineAudioContext(1,10,44100);const p=a.createGain().gain;p.setValueAtTime(3,0);const before=p.value;const q=a.createGain().gain;q.setValueAtTime(3,5);const o=a.createOscillator();const r=[before,q.value,T(()=>{o.type='x';return o.type}),T(()=>{o.type='custom'}),T(()=>{const b=a.createBufferSource();b.playbackRate.automationRate='a-rate'}),T(()=>{const b=a.createBufferSource();b.detune.automationRate='k-rate';return b.detune.automationRate})];return a.startRendering().then(()=>r.concat(p.value,q.value,a.state,a.currentTime).join('\n'))"##);
    assert_eq!(result, r##"1
1
sine
InvalidStateError: Failed to set the 'type' property on 'OscillatorNode': 'type' cannot be set directly to 'custom'.  Use setPeriodicWave() to create a custom Oscillator type.
InvalidStateError: Failed to set the 'automationRate' property on 'AudioParam': AudioBufferSource.playbackRate.automationRate is fixed and cannot be changed to "a-rate"
InvalidStateError: Failed to set the 'automationRate' property on 'AudioParam': AudioBufferSource.detune.automationRate is fixed and cannot be changed to "k-rate"
1
1
closed
0.0029024943310657597"##);
}

/// 分析节点、滤波器与选项的校验。
#[test]
fn analyser_and_filter_options_are_validated() {
    let result = evaluate(r##"const T=f=>{try{return String(f())}catch(e){return e.name+': '+e.message}};const a=new OfflineAudioContext(1,1,44100);const an=a.createAnalyser(),b=a.createBiquadFilter();return [()=>{an.fftSize=16},()=>{an.fftSize=65536},()=>{an.fftSize=64;return an.fftSize},()=>{an.maxDecibels=-20;return an.maxDecibels},()=>{an.minDecibels=NaN},()=>{an.smoothingTimeConstant=-1},()=>an.getByteFrequencyData(1),()=>an.getFloatFrequencyData(new Uint8Array(1)),()=>{b.type='x';return b.type},()=>b.getFrequencyResponse(new Float32Array(1),new Float32Array(1)),()=>b.getFrequencyResponse(new Float32Array(1),new Float32Array(1),new Float32Array(2)),()=>b.getFrequencyResponse(1,1,1),()=>new AnalyserNode(a,{fftSize:100}),()=>new AnalyserNode(a,{minDecibels:0}),()=>new AnalyserNode(a,{minDecibels:-10,maxDecibels:-5}).minDecibels,()=>new AnalyserNode(a,{smoothingTimeConstant:2}),()=>new BiquadFilterNode(a,{type:'x'}),()=>new BiquadFilterNode(a,{type:'peaking',Q:3,frequency:100}).Q.value,()=>new GainNode(a,{gain:NaN}),()=>new GainNode(a,{gain:.1}).gain.value,()=>new DynamicsCompressorNode(a,{ratio:50}).ratio.value,()=>new DynamicsCompressorNode(a,{channelCountMode:'max'})].map(T).join('\n')"##);
    assert_eq!(result, r##"IndexSizeError: Failed to set the 'fftSize' property on 'AnalyserNode': The FFT size provided (16) is outside the range [32, 32768].
IndexSizeError: Failed to set the 'fftSize' property on 'AnalyserNode': The FFT size provided (65536) is outside the range [32, 32768].
64
-20
TypeError: Failed to set the 'minDecibels' property on 'AnalyserNode': The provided double value is non-finite.
IndexSizeError: Failed to set the 'smoothingTimeConstant' property on 'AnalyserNode': The smoothing value provided (-1) is outside the range [0, 1].
TypeError: Failed to execute 'getByteFrequencyData' on 'AnalyserNode': parameter 1 is not of type 'Uint8Array'.
TypeError: Failed to execute 'getFloatFrequencyData' on 'AnalyserNode': parameter 1 is not of type 'Float32Array'.
lowpass
TypeError: Failed to execute 'getFrequencyResponse' on 'BiquadFilterNode': 3 arguments required, but only 2 present.
InvalidAccessError: Failed to execute 'getFrequencyResponse' on 'BiquadFilterNode': The phaseResponse length provided (2) is outside the range [1, 1].
TypeError: Failed to execute 'getFrequencyResponse' on 'BiquadFilterNode': parameter 1 is not of type 'Float32Array'.
IndexSizeError: Failed to construct 'AnalyserNode': The value provided (100) is not a power of two.
IndexSizeError: Failed to construct 'AnalyserNode': maxDecibels (-30) must be greater than or equal to minDecibels ( 0).
-10
IndexSizeError: Failed to construct 'AnalyserNode': The smoothing value provided (2) is outside the range [0, 1].
TypeError: Failed to construct 'BiquadFilterNode': Failed to read the 'type' property from 'BiquadFilterOptions': The provided value 'x' is not a valid enum value of type BiquadFilterType.
3
TypeError: Failed to construct 'GainNode': Failed to read the 'gain' property from 'GainOptions': The provided float value is non-finite.
0.10000000149011612
20
NotSupportedError: Failed to construct 'DynamicsCompressorNode': The provided value 'max' is not an allowed value for ChannelCountMode"##);
}

/// 二阶滤波器与 IIR 滤波器的频率响应。
#[test]
fn filters_report_frequency_response() {
    let result = evaluate(r##"const res=(t)=>{const c=new OfflineAudioContext(1,1,44100),b=c.createBiquadFilter();b.type=t;b.frequency.value=1000;b.Q.value=2;b.gain.value=6;b.detune.value=100;const f=new Float32Array([0,100,1000,5000,22050]),m=new Float32Array(5),p=new Float32Array(5);b.getFrequencyResponse(f,m,p);return t+':'+m+'|'+p};return ['lowpass','highpass','bandpass','lowshelf','highshelf','peaking','notch','allpass'].map(res).join('\n')"##);
    assert_eq!(result, r##"lowpass:1,1.0060912370681763,1.3200591802597046,0.042488448321819305,0|0,-0.07536058872938156,-1.4257800579071045,-2.974761962890625,0
highpass:0,0.008929536677896976,1.1755505800247192,1.0286043882369995,1|0,3.0662319660186768,1.7158125638961792,0.16683073341846466,3.677932035083317e-18
bandpass:0,0.04747310280799866,0.9741257429122925,0.1054084450006485,2.3151211634243862e-18|0,1.5233054161071777,0.22797629237174988,-1.4651917219161987,-1.5707963705062866
lowshelf:1.9952623844146729,1.9951449632644653,1.4677921533584595,1.0012727975845337,1|0,-0.04666881635785103,-0.47913286089897156,-0.10385462641716003,-2.272909929970652e-18
highshelf:1,1.000058889389038,1.359363079071045,1.99272620677948,1.9952623844146729|0,0.04666881635785103,0.47913286089897156,0.10385462641716003,2.272909929970652e-18
peaking:1,1.0016840696334839,1.9214450120925903,1.0083119869232178,1|0,0.03339902311563492,0.15389558672904968,-0.07372231781482697,-1.6312153673983262e-18
notch:1,0.9988725185394287,0.2260066419839859,0.9944289922714233,1|0,-0.04749095439910889,-1.3428200483322144,0.1056046262383461,2.3151211634243862e-18
allpass:1,1,1,1,1|0,-0.09498190879821777,-2.6856400966644287,0.2112092524766922,4.6302423268487725e-18"##);
}

/// 解码失败的通知顺序与媒体流节点。
#[test]
fn decode_failure_detaches_the_buffer() {
    let result = evaluate(r##"const b=new AudioContext(),B=new ArrayBuffer(8);let c=[];const p=b.decodeAudioData(B,()=>c.push('s'),e=>c.push('e'+e.name));const d=b.createMediaStreamDestination();return p.catch(e=>e.name+' '+(e instanceof DOMException)).then(r=>[r,B.byteLength,c.join(),d.stream.getTracks().map(t=>t.kind+t.label+t.readyState+t.enabled).join(),d.stream===d.stream,d.stream.active,String(b.createMediaStreamSource(d.stream).mediaStream===d.stream),b.createMediaStreamSource(d.stream).numberOfOutputs].join('\n'))"##);
    assert_eq!(result, r##"EncodingError true
0
eEncodingError
audioMediaStreamAudioDestinationNodelivetrue
true
true
true
1"##);
}

/// `setSinkId()`、`decodeAudioData()` 参数与曲线重叠。
#[test]
fn sink_and_decode_arguments_are_validated() {
    let result = evaluate(r##"const E=p=>p.then(x=>'ok '+x,e=>e.name+': '+e.message);const b=new AudioContext();return Promise.all([E(b.decodeAudioData()),E(b.decodeAudioData(new ArrayBuffer(4),1)),E(b.setSinkId()),E(b.setSinkId({type:'x'})),E(b.setSinkId({})),E(b.setSinkId(1))]).then(r=>r.concat((()=>{const p=new OfflineAudioContext(1,1,44100).createGain().gain;p.setValueCurveAtTime([1,2],5,1);const T=f=>{try{return f()===p}catch(e){return e.message}};return [T(()=>p.setValueAtTime(1,5)),T(()=>p.setValueAtTime(2,8)),T(()=>p.setValueCurveAtTime([1,2],8,1)),T(()=>p.setValueCurveAtTime([1,2],7,1)),T(()=>p.setValueCurveAtTime([1,2],7,2)),T(()=>p.setValueCurveAtTime([1,2],6,1)),T(()=>{p.cancelScheduledValues(5);return p.setValueAtTime(1,5.5)}),(()=>{const q=new OfflineAudioContext(1,1,44100).createGain().gain;q.setValueCurveAtTime([1,2],5,1);try{q.value=3;return 'v'+q.value}catch(e){return e.message}})()]})()).join('\n'))"##);
    assert_eq!(result, r##"TypeError: Failed to execute 'decodeAudioData' on 'BaseAudioContext': 1 argument required, but only 0 present.
TypeError: Failed to execute 'decodeAudioData' on 'BaseAudioContext': parameter 2 is not of type 'Function'.
TypeError: Failed to execute 'setSinkId' on 'AudioContext': 1 argument required, but only 0 present.
TypeError: Failed to execute 'setSinkId' on 'AudioContext': Failed to read the 'type' property from 'AudioSinkOptions': The provided value 'x' is not a valid enum value of type AudioSinkType.
TypeError: Failed to execute 'setSinkId' on 'AudioContext': Failed to read the 'type' property from 'AudioSinkOptions': Required member is undefined.
NotFoundError: AudioContext.setSinkId(): failed: the device 1 is not found.
Failed to execute 'setValueAtTime' on 'AudioParam': setValueAtTime(1, 5) overlaps setValueCurveAtTime(..., 5, 1)
true
true
true
Failed to execute 'setValueCurveAtTime' on 'AudioParam': setValueCurveAtTime(..., 7, 2) overlaps setValueAtTime(2, 8)
true
true
v3"##);
}

/// 离线渲染的暂停、重复启动与完成后的状态。
#[test]
fn offline_rendering_suspends_and_finishes_once() {
    let result = evaluate(r##"const E=p=>p.then(x=>'ok '+x,e=>e.name+': '+e.message);const a=new OfflineAudioContext(1,1000,44100),log=[];a.onstatechange=()=>log.push('sc:'+a.state);a.oncomplete=()=>log.push('complete');const s=a.suspend(0).then(()=>{log.push('susp '+a.state);a.resume()});return Promise.all([E(a.suspend(0)),E(a.suspend(NaN)),E(a.suspend()),E(a.startRendering()),E(a.startRendering()),s]).then(r=>new Promise(k=>(async()=>{for(let i=0;i<50;i++)await 0;(()=>k(r.concat(log,a.state,'len').join('\n')))()})())).then(r=>Promise.all([E(a.resume()),E(a.suspend(0)),E(a.startRendering())]).then(q=>r+'\n'+q.join('\n')))"##);
    assert_eq!(result, r##"InvalidStateError: Failed to execute 'suspend' on 'OfflineAudioContext': cannot schedule more than one suspend at frame 0 (0 seconds)
TypeError: Failed to execute 'suspend' on 'OfflineAudioContext': The provided double value is non-finite.
TypeError: Failed to execute 'suspend' on 'OfflineAudioContext': 1 argument required, but only 0 present.
ok [object AudioBuffer]
InvalidStateError: Failed to execute 'startRendering' on 'OfflineAudioContext': cannot startRendering when an OfflineAudioContext is running

sc:running
susp suspended
sc:running
sc:running
complete
sc:closed
closed
len
InvalidStateError: Failed to execute 'resume' on 'OfflineAudioContext': cannot resume an offline context that has not started
InvalidStateError: Failed to execute 'suspend' on 'OfflineAudioContext': the rendering is already finished
InvalidStateError: Failed to execute 'startRendering' on 'OfflineAudioContext': cannot call startRendering on an OfflineAudioContext in a stopped state."##);
}

/// 关闭后的实时上下文。
#[test]
fn closed_context_rejects_state_changes() {
    let result = evaluate(r##"const E=p=>p.then(x=>'ok '+x,e=>e.name+': '+e.message);const b=new AudioContext(),log=[];b.onstatechange=()=>log.push('sc:'+b.state);return b.close().then(()=>Promise.all([E(b.close()),E(b.resume()),E(b.suspend()),E(b.setSinkId('')),E(b.decodeAudioData(new ArrayBuffer(3)))])).then(r=>r.concat(b.state,log,(()=>{try{return String(b.createGain())}catch(e){return e.message}})()).join('\n'))"##);
    assert_eq!(result, r##"InvalidStateError: Cannot close a closed AudioContext.
InvalidStateError: Cannot resume a closed AudioContext.
InvalidStateError: Cannot suspend a closed AudioContext.
InvalidStateError: Cannot proceed setSinkId on a closed AudioContext.
EncodingError: Unable to decode audio data
closed
sc:closed
[object GainNode]"##);
}
