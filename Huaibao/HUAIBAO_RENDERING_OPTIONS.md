# 独立关闭布局、样式和字体计算

此配置属于原生PageOptions，DLL/CDP使用同一JSON；不需要页面脚本hook。三个成员默认true，保留宿主已有策略，只在显式false时关闭。DLL原有默认是真实按需布局；EXE对照真实布局时仍需以`serve --layout`启动，不带该参数的既有简化几何模式不会因省略rendering而改变。创建前设置，导航和iframe沿用；reset省略rendering保留全部，提供部分成员只覆盖给定值。已有Page不热切换。创建时rendering:{}为全开；reset({rendering:{}})不覆盖任何旧成员。

```js
const page = await browser.newPage({
  rendering: { layout: false, styles: true, fonts: false }
});
```

该组合保留CSS选择器、变量继承、calc计算，关闭几何布局和字体计算。这里的order是无单位表达式，不需要几何；依赖实际盒尺寸的解析值（如百分比宽高）在关闭布局后不能保证与真实布局一致。用户CSS例子得到order=["0","0","83"]；把styles也关掉则为["0","0","0"]。这是两种明确不同的合同，不能同时要求关闭选择器计算又保留其结果。

| 路径 | 类型、缺省和null | 关闭后的行为 |
| --- | --- | --- |
| rendering | 对象；省略/{}为全开；null/非对象/未知字段拒绝 | 不隐式改变canvasBackend、audioRendering或网络CSS配置 |
| rendering.layout | boolean，省略true；null/非布尔拒绝 | 不建/刷新布局；offset/client/scroll尺寸和DOM/Range几何返回零/空；没有命中元素的几何定位。需要布局的截图/打印不能继续生成真实布局 |
| rendering.styles | boolean，省略true；null/非布尔拒绝 | 保留style、styleSheet、cssRules等CSSOM解析/读写；getComputedStyle只读自身内联原始值及静态初值（含固定HTML元素display默认值）；不匹配选择器、不继承、不解var/calc、不采样动画值 |
| rendering.fonts | boolean，省略true；null/非布尔拒绝 | 不提交字体资源加载或解析字体文件，不初始化字体整形服务；文本对布局的尺寸贡献为零；SVG解码使用空字体库，保留非文字图形。元素显式盒尺寸仍由layout决定 |

全部关闭：`{rendering:{layout:false,styles:false,fonts:false}}`。只关一项：`{rendering:{fonts:false}}`。非法例子：`{rendering:{layout:0}}`、`{rendering:null}`，创建失败；reset校验失败保留旧Page。选项名称区分大小写。

Canvas配置输出仍优先：measureText命中canvas.canvasText/ofcanvasText时返回配置；未命中且fonts:false返回零TextMetrics，即使canvasBackend显式original。关闭字体不影响原生图形矩形绘制；Dedicated Worker及其子Worker继承字体开关。Worker没有DOM，不新增布局/CSS API。音频开关与三者独立，默认仍为audioRendering:false。

styles:false且layout:true时，布局只消费可直接表示的自身内联盒值和静态值，不重新启用级联或继承。支持直接px/百分比尺寸、边距/内边距/定位及基础flex值；复杂表达式、var/calc、相对字体单位不进行样式求值，不能当完整浏览器布局模式。无级联盒值缓存只在styles:false/layout:true使用，最多1024个元素；超过4KiB的内联属性不复制进缓存。缓存校验自身style及tag，断开节点在容量清理时移除，Page销毁释放全部。保留DOM/CSSOM和返回对象意味着仍有解析/对象分配成本；关闭开关不等于零CPU/零内存，也不停止页面JS或定时器；不负责清空其他Page或进程之前已建立的共享缓存。

资源控制独立：rendering.fonts:false阻止原生字体使用/加载路径；CSS文件网络请求仍由resources控制，需要阻止时另加`resources:{blockTypes:['Stylesheet']}`。styles:false仍保留CSSOM，故不自动删除样式表或阻止其下载。Window视口/指纹字段不会因layout:false自动归零；零几何指元素/文本布局结果。

从仓库根运行`node Huaibao/examples/rendering-options/node.mjs`，依赖当前开发DLL、匹配Node SDK和Node运行时；第一个参数可替换Core库路径。示例自建Page，输出保留CSS计算但几何为零的结果；finally先关闭Page再关闭Browser，错误退出非零。公共页面探针[probe.js](examples/rendering-options/probe.js)可由EXE PageOptions运行器或DLL evaluate加载。开发EXE入口见[快速Page](QUICK_PAGE_EXAMPLE.md)，不开启/连接本机Chrome。

接口状态：实现与验收进度见报告（内部历史记录：`doc/reports/RENDERING_OPTIONS_20261209.md`）；release本轮未构建，不把文档存在当旧产物已支持。
