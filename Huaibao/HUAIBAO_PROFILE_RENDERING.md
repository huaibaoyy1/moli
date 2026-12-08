# Canvas与音频配置输出

统一DLL/CDP PageOptions默认`canvasBackend: "profile"`、`audioRendering: false`，不要求提供fingerprint。配置未命中不回退绘制或音频合成。裸CLI/基础Rust入口未应用PageOptions时仍使用其原生默认；开发EXE需通过PageOptions创建Context，不能仅启动serve便假定进入配置模式。

| 字段 | 合法值、缺省与null | 生效与范围 |
| --- | --- | --- |
| canvasBackend | profile / original / tiny-skia；省略/null为profile；未知值拒绝 | 新Page创建/reset；主文档、iframe、Dedicated Worker继承；tiny-skia未编入时拒绝 |
| audioRendering | boolean；省略false；null、字符串、数值拒绝 | 新Page创建/reset；iframe继承；Dedicated Worker未暴露WebAudio |

reset省略字段保留原配置，明确指定才替换；没有运行时切换方法。dev/release共用实现，不依赖CDP或日志feature；本轮构建验证范围见验收报告（内部历史记录：`doc/reports/PROFILE_RENDERING_20261208.md`）。

| 接口 | 配置位置及匹配键 | 默认模式未命中 |
| --- | --- | --- |
| toDataURL(type?) | fingerprint.profile.canvas.dataurl[cap]；显式MIME、宽度字符串、image/png依次尝试 | 字符串data:,；零尺寸也为data:, |
| measureText(text) | canvas.canvasText；Offscreen用canvas.ofcanvasText；键为font去空格+encodeURIComponent(text) | 全零TextMetrics；部分配置未给的成员为0 |
| getImageData(x,y,w,h) | canvas.ImageData；键为最近fillText的encodeURIComponent(text)+x,y,w,h；值为逗号分隔RGBA字节，须匹配4*w*h；保留已有5x5备用键 | 请求尺寸全零ImageData及Uint8ClampedArray；w/h为0仍报IndexSizeError |
| toBlob(callback,type?) | 同toDataURL查表，解码data URL字节；不校验字节是否构成可显示图片 | 空Blob；异步Blob任务交付；零尺寸交付null |
| OffscreenCanvas.convertToBlob(options?) | options.type为MIME字符串，省略PNG；options.quality沿现有支持范围，不改变配置内容 | Promise得到空Blob；零尺寸Promise拒绝IndexSizeError |
| AudioBuffer通道数据 | audio.offline优先，其次audio.readings、canvas.Audioredings | 全零Float32Array |
| Analyser数据 | audio.analyser | 调用者数组填零，包括byteTimeDomain；配置数组未覆盖的尾部为0 |

dataurl的PNG备用键只在未指定MIME或指定image/png时尝试；显式其他MIME无匹配且无宽度键时视为未命中。Blob输出采用配置data URL中的MIME与字节；没有配置则按受支持请求类型（PNG/JPEG/WebP，其他归PNG）构造空Blob。

TextMetrics可配置数值成员：width、abba/abbd/abbl/abbr（actualBoundingBoxAscent/Descent/Left/Right）、fbba/fbbd（fontBoundingBoxAscent/Descent）。表、键或数值缺失按未命中处理。音频值支持数值、数值数组或逗号分隔数值字符串；多值从索引0覆盖；单数值沿既有合同写到4500（长度不够不写）。这些覆盖保留现有profile读取合同，不代替API参数校验。配置data URL格式错误时toDataURL仍原样返回字符串，Blob输出为空；不要用错误URL配置推断真实编码。

配置模式的fillRect/fillText/drawImage等保留参数和必要上下文状态，不进行像素绘制；不在getContext/改宽高时分配整幅像素后备。getImageData、Blob、AudioBuffer等输出本身需要的数组/字节仍须分配，超大请求仍会占内存。WebGL保持既有参数/状态模拟和profile覆盖，没有新增真实GPU后端。关闭音频计算不自动禁止音频网络请求，网络阻断使用resources。

以下是可直接传给Node/DLL的PageOptions；fingerprint.profile为内联对象，与fingerprint.file互斥；baseDir是文件相对路径基准，本例没有外部资源：

```js
const page = await browser.newPage({
  baseDir: process.cwd(), canvasBackend: 'profile', audioRendering: false,
  fingerprint: { name: 'fixed', cap: 'shape', profile: {
    canvas: {
      dataurl: { shape: { 'image/png': 'data:image/png;base64,AQID' } },
      canvasText: { '10pxsans-serifabc': { width: 12.5 } },
      ofcanvasText: { '10pxsans-serifabc': { width: 7 } },
      ImageData: { 'abc0,0,1,1': '1,2,3,255' }
    }, audio: { offline: [0.25, -0.5], analyser: [1, 2] }
  } }
});
try {
  console.log(await page.evaluate(`(() => {
    const c=document.createElement('canvas'),x=c.getContext('2d');
    x.font='10px sans-serif';x.fillText('abc',0,1);
    return {url:c.toDataURL('image/png'),width:x.measureText('abc').width,pixels:Array.from(x.getImageData(0,0,1,1).data)};
  })()`));
} finally { await page.close(); }
```

前置依赖：已创建的browser，初始化/关闭见[Node嵌入](NODE_EMBED_USAGE.md)。预期width=12.5、pixels=[1,2,3,255]；改文本为missing则width=0，改cap且无对应dataurl表则data:,。AQID仅演示三个原始字节，不是PNG图片。需要真实图片请提供完整合法PNG data URL；需要绘制结果显式`canvasBackend: 'original'`，需要现有音频合成显式`audioRendering: true`。后者仍是当前Moli合成能力，不声明完整浏览器DSP。

完整可执行入口：仓库根运行`node Huaibao/examples/profile-rendering/node.mjs`，需Node和当前`target/quick-dev/huaibao.dll`及匹配SDK；可传第一个参数替换DLL路径，失败退出非零。预期空URL、空Blob、全零音频，释放顺序Page后Browser。页面公共脚本是[probe.js](examples/profile-rendering/probe.js)，可由当前EXE PageOptions运行器或DLL evaluate加载；开发EXE配置入口见[快速Page](QUICK_PAGE_EXAMPLE.md)，不连接本机Chrome。

独立布局/CSS/字体计算开关见[rendering配置](HUAIBAO_RENDERING_OPTIONS.md)，与本文Canvas/音频选择分开；默认三项全开。
