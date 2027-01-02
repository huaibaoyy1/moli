# 技术负债台账

## WebIDL声明文档与receiver默认行为不一致

- 【位置】：`moli-webapi-declare/src/lib.rs`“Receiver checks and Promise-returning members”一节；实际行为见`moli-webapi-declare-derive/src/attrs/types.rs`的`resolve_interface_receiver`。
- 【负债类型】：过时/错误文档。文档称“声明了 interface 的模板默认使用该 interface 进行校验”，派生宏只有显式`receiver`简写或`receiver = ...`才生成校验；TextEncoder等声明依赖回调内手写品牌检查。
- 【确认状态】：待确认（源码行为已核对；应改文档还是改为默认校验需用户决定，后者会改变所有未写receiver的成员的检查位置）。
- 【发现时间】：20261209。
- 【清理代价】：只改文档为小改动；改默认行为需全量核对未写receiver的成员并跑receiver/错误文本回归。
- 【下次跟进】：维护WebIDL派生宏或新增成员需要receiver合同时处理。

## CSS命名属性赋值吞掉值转换异常

- 【位置】：`moli-renderer-v8/src/native_bridge/element/styles/named.rs`，`set_live_style_named_property_value`的`property_string_value(...).unwrap_or_default()`。
- 【负债类型】：旧错误路径把转换失败当空字符串，导致吞掉异常并删除原值。
- 【确认状态】：行为已复现，修复合同待确认；旧DLL写入width=抛错toString对象得到无异常且width空，Codex IAB得到conversion异常且原15px保留。
- 【发现时间】：20261208。
- 【清理代价】：修正转换None分支直接返回并传播原异常，需公开错误行为确认和命名setter回归。
- 【下次跟进】：用户授权该错误行为修正或独立维护CSS参数转换时；本轮只优化内部成本，不混入修复。

## fast脚本预热return后的按压流程不可达

- 【位置】：`walmart/moli-dll-fast.js`，main约187行、main1约347行的return之后。
- 【负债类型】：不可达代码；后面的按压、推进和结果读取不会执行。
- 【确认状态】：待确认是否保留作为手动调试段；不可达事实已由源码确认，不代表用户已确认删除。
- 【发现时间】：20261208。
- 【清理代价】：简单删除或按用户确认拆成独立可运行入口，不改变本轮CPU调查脚本。
- 【下次跟进】：用户明确确认该调试段废弃，或专门整理fast脚本时处理；本轮仅定位，不删除业务代码。

## 开启trace后的深摘要会读取用户数组属性

- 【位置】：`moli-webapi-declare/src/trace.rs`，summary/capture/finish。
- 【负债类型】：诊断副作用与既有日志合同包袱；深摘要读取Array索引，可能触发用户getter，字符串摘要也可能包含正文。
- 【确认状态】：待确认清理合同；S330已修复默认关闭时的多读，但开启trace的既有摘要格式尚未擅自改变。
- 【发现时间】：20261207。
- 【清理代价】：改为不调用用户属性的类型/描述符摘要，并核对依赖旧日志字段的采集流程。
- 【下次跟进】：用户确认调整已开启trace的摘要合同，或专门维护trace行为时处理。

## 综合宿主回归依赖仓库外的私有指纹文件

- 【位置】：`scripts/node-embed-regression.mjs:130`，profileFile固定指向`D:/Chrome_forAI/script/Finerprints/43c829.json`。
- 【负债类型】：不可移植的历史测试依赖；仓库自身无法提供完整fixture闭包。
- 【确认状态】：待确认；S329运行至此报ENOENT，未改测试或伪造配置，不计全套通过。
- 【发现时间】：20261207。
- 【清理代价】：替换为仓库交付的受支持profile并核对相关期望，或显式声明外部fixture路径参数。
- 【下次跟进】：下次维护该综合回归或独立清理测试依赖时处理；本轮原生搜索回归使用自有完整fixture。

## trace采集脚本尚缺原始输入

- 【位置】`Huaibao/examples/webidl-log-1796245496357/operations.js` 的 `collectCanvas`、`collectGlyphPixels`、`collectCustomEvents`、`collectObservers`、`collectStorage`、`collectRTC`、`collectCrypto`、`collectWorker`、`collectIframe`、`collectTimers`、`collectPrototypes`，以及 `collectAudio` / `collectXHR` 的部分阶段。
- 【负债类型】错误采集样例已撤下，原输入和状态尚未恢复；旧脚本也已撤下已知自拟场景，未重新核原trace。
- 【确认状态】用户已确认原自拟场景错误；第二份明确未保存的Object/类型化数组/回调正文待补，不能标成完整还原。
- 【发现时间】20261203。
- 【清理代价】补齐相应原参数/原脚本或可验证的完整采集证据，然后替换缺失标记并逐调用回归；不得以自拟数据代替。
- 【下次跟进】拿到对应原始输入时逐函数恢复；当前用户要求只处理第二份，不继续追第一份文件。

## 手写原生 WebIDL 入口漏 trace

- 【位置】`moli-renderer-v8/src/context_bootstrap/assets/constructor_templates.rs` 的 Streams、DOMMatrix，`events/subclasses/constructor.rs` 的事件子类构造入口，`events/base.rs` 的 `shared_event_is_trusted_getter_function`。
- 【负债类型】手写公开绑定未接入项目 WebIDL 日志。
- 【确认状态】S296 已补齐并验证 S295 复现的 `ReadableStream`、`DOMMatrix`、`MessageEvent` 和 `Event.isTrusted`。同文件内 `WritableStream` 和 `TransformStream` 等其他手写入口尚需继续核对。
- 【发现时间】20261203。
- 【清理代价】为原生手写回调共享纯诊断入口，复测构造、属性描述符、异常和不同 Realm。
- 【下次跟进】独立 WebIDL trace 覆盖批次先清点实际公开绑定，复用 S295 的 Window/Worker 例。 [核对记录](S-offscreen-canvas-trace.md)

## 正式 DLL 额外导出未被发布验证拦截

- 【位置】：`moli-embed/build.rs` `main`、`moli-embed/exports.def`、`scripts/release.py` `verify_library`。
- 【负债类型】：链接导出规则回归及发布验收缺口。当前 release PE 另有 513 个底层导出，包含 V8 Inspector 和 CRDTP。现有发布脚本只校验四项必需 ABI 存在及 ABI 版本。
- 【确认状态】：已复现，待确认清理范围。Rust 1.99.1 使用两份 `/DEF`，独立测试仍导出额外模拟符号，实际 ABI 303 项回归通过。
- 【发现时间】：20261202。
- 【清理代价】：修复 MSVC 最终导出约束并用实际 release PE 验收。深度剥离 V8 静态代码需单独测算和回归。
- 【下次跟进】：独立构建与发布清理任务，保留四项正式 ABI，对编译后动态库核验导出和运行行为。 [现物审计](S-release-cut-audit.md)

## 宿主 Page 时区快照未进入原生时间接口

- 【位置】：`moli-core/src/runtime/embed_support.rs` `EmbeddedPage::new`，`moli-renderer-v8/src/script_vm/document_settings.rs` 文档设置安装。
- 【负债类型】：保留但未消费的环境快照。输入已解析到文档设置，安装时忽略 `country_environment`。
- 【确认状态】：S281 已修复并实测。宿主 Page 的 `Date` 和 `Intl.DateTimeFormat` 使用 Realm 时区，iframe 和 Dedicated Worker 继承。
- 【发现时间】：20261202。
- 【清理代价】：接入各自文档与 Worker 的原生时区，需要覆盖并发 Page 及系统默认回退，不能直接将过程级 ICU 接到每个 Page。
- 【下次跟进】：后续改动 Realm 启动或时间包装时回归 S281 的跨 Page、iframe 和 Worker 用例。

## DevTools 内联样式编辑重复节点判空

- 【位置】：`moli-renderer-v8/src/runtime/page_css.rs` `set_inline_style_sheet_text_for_live_handle`。
- 【负债类型】：不可达的重复判空。第一处 `!node` 已返回，下一条件再次判断相同局部变量。
- 【确认状态】：已清理（S270-B 原生迁移移除重复判断，样式文本回归通过）。
- 【发现时间】：20261201。
- 【清理代价】：迁移到原生样式编辑时移除重复判断，保留节点类型及标签校验。
- 【下次跟进】：已收尾，后续由 S270 的样式编辑回归覆盖。

## 主纠错台账超限

- 【位置】：PLAN/ERRORS.md，当前1033个非空行。
- 【负债类型】：历史记录集中在固定入口，超过700-900行建议上限；已有专题分册但主文件仍偏大。
- 【确认状态】：待确认；本次不重写主文件，历史报告可能引用其行号，避免布局任务顺手迁移造成定位失效。
- 【发现时间】：20261130。
- 【清理代价】：按类别/日期迁移完整条目，保留固定入口/原模式锚点并核对历史引用；不得删记录。
- 【下次跟进】：独立台账维护任务确认引用范围后分册；本次新增布局/时钟模式写专题文件，由已有文档分册链接。

## 持续按压时frame坐标矩阵复用

- 【位置】：moli-renderer-v8/src/script_vm/input_dispatch/mouse.rs::capture_mouse_frame_surface（约167行）。
- 【负债类型】：已有坐标快照捷径；代码shortcut明确复用按下时root_to_frame。
- 【确认状态】：待确认；源注释列出父滚动/CSS动态移动待覆盖，S242只验证静态frame变换及普通按压移动，未实际复现动态frame偏差。
- 【发现时间】：20261129。
- 【清理代价】：需要复用当前frame矩阵查询并覆盖捕获、父滚动、CSS变位及生命周期，不能直接删除原按压frame路由。
- 【下次跟进】：下次修改capture_mouse_frame_surface，或要求持续按压期间iframe自身滚动/移动的精确路由时。

## Canvas 指纹读取旧辅助函数没有调用方

- 【位置】：`moli-renderer-v8/src/context_bootstrap/canvas.rs::huaibao_profile_value` 与 `canvas/profile.rs::field`。
- 【负债类型】：无调用方的私有读取包装。
- 【确认状态】：待确认。S227 静态搜索只找到函数声明和两层包装间的调用，已有实际消费点使用独立读取逻辑。
- 【发现时间】：20261129。
- 【清理代价】：确认完整构建图后可删除两个内部函数，保留该模块仍被文字键使用的 `encode_component`。
- 【下次跟进】：下一次修改 Canvas 指纹读取实现时，核全构建图后处理。

## CSSCounterStyleRule 占位字段共用私有槽

- 【位置】：`moli-renderer-v8/src/context_bootstrap/css_stylesheet_runtime/types.rs::CssCounterStyleRulePrototypeDeclaration` 和 `moli-renderer-v8/src/context_bootstrap/bulk_surface.rs::bulk_value_slot`。
- 【负债类型】：多个占位属性以接口名为键读写同一私有槽，`symbols` 写入后 `suffix` 能读到相同值。
- 【确认状态】：待确认清理范围。S223 同源回归已复现，占位数据既有行为保留用于验证撤销。
- 【发现时间】：20261128。
- 【清理代价】：按 CSSOM descriptor 分离读取和写入，并走对应样式规则的解析、序列化和失效路径。
- 【下次跟进】：迁移官方 `CSSCounterStyleRule` 的实装时处理，覆盖 live/detached、无效值和原型合同。

## DOM 反射 setter 使用限定名写入

- 【位置】：`moli-renderer-v8/src/native_bridge/element/reflection.rs::set_reflected_attribute`，以及 `moli-dom/src/native/element/mod.rs::Element::set_attribute`。
- 【负债类型】：属性反射写入混用限定名和空命名空间语义。
- 【确认状态】：已修复并通过 S222 开发版验收。旧版在 Canvas 存在外来命名空间的 `width=12` 时执行 `canvas.width=17`，误改外来属性并读回 `300`。新版写入空命名空间，读回 `17`，外来属性保持 `12`。
- 【发现时间】：20261128。
- 【清理代价】：沿原变更事务分开空命名空间与限定名匹配，覆盖字符串、布尔和 nullable 删除三个共享入口。验证同名插入顺序、MutationObserver 及自定义元素反应。 [S222 证据](../doc/evidence/S222_DEV_EXE_20261128.json)
- 【下次跟进】：下次上游改动共享反射入口时，重跑同源 `reflected-attribute-write.js` 探针。

## SVG滤镜接口仍使用占位实现
- 【位置】：`moli-renderer-v8/src/context_bootstrap/svg_runtime/filter_elements.rs`、`simple_elements.rs`、`advanced_elements.rs`；除S183的`setStdDeviation`/`stdDeviationX/Y`和S198的标量`SVGAnimatedNumber`属性外，列表、枚举、颜色、子节点集合及通用SVG属性仍有`bulk_*_callback`占位。
- 【负债类型】：占位方法/属性未完成实现。
- 【确认状态】：待确认（本轮核到官方`setStdDeviation`实现迁移时发现；当前只补了属性写回，未完成animated-number tearoff同步）。
- 【发现时间】：20261027。
- 【清理代价】：按具体官方提交补native receiver、属性解析/回写、内部对象状态和跨Realm回归，不能只删除占位callback。
- 【下次跟进】：下一次SVG滤镜批次优先处理列表/枚举/颜色属性，并继续补齐native接口映射和跨Realm回归。

## Blob.textStream仍是占位实现
- 【位置】：`moli-renderer-v8/src/blob.rs:146`，`blob_text_stream_callback`只做receiver校验并返回`undefined`。
- 【负债类型】：无调用方的占位公开方法。
- 【确认状态】：待确认（本轮Blob构造迁移时发现，未纳入已验证候选）。
- 【发现时间】：20261028。
- 【清理代价】：需要补ReadableStream/文本解码生命周期及跨Realm回归，不能只返回现有Blob字节。
- 【下次跟进】：下一次迁移Blob stream/textStream官方实现时处理；在确认公开需求前不扩大本轮范围。

## Request/Response.textStream仍是占位实现
- 【位置】：`moli-renderer-v8/src/network_host/response/body_methods.rs:42`、`:63`及其`response_text_stream_callback`调用链；`PLAN/S33-FETCH.md`已记录同类差集。
- 【负债类型】：公开方法占位实现/未闭合Body流语义。
- 【确认状态】：待确认（本轮追踪Blob.textStream时发现；当前没有把它当作Blob实现的隐式依赖）。
- 【发现时间】：20261028。
- 【清理代价】：需要基于Response body的ReadableStream和增量文本解码实现，并覆盖clone、锁定、取消、错误、跨Realm和Worker；不能复用Blob一次性字节转换。
- 【下次跟进】：下一次统一处理textStream公开扩展时，与Blob.textStream一并决定保留、移除或转为huaibao扩展。

## 测试域门控后仍编译大量未使用测试辅助
- 【位置】：`moli-renderer-v8`多个`#[cfg(test)]`辅助导出及`moli-renderer-v8/src/context_bootstrap.rs`、`runtime/phase_one/mod.rs`、`service_worker_runtime`导入；默认域关闭时由`cargo check --tests`报告约517条unused/dead_code警告。
- 【负债类型】：测试支持与测试入口耦合，未使用辅助仍进入生产crate测试编译。
- 【确认状态】：待确认（S199第二阶段迁移时发现）。
- 【发现时间】：20261028。
- 【清理代价】：需要把辅助接口和重型测试一起迁到独立测试target或test-support crate，并核对私有可见性；不能直接删除，否则会破坏显式域测试。
- 【下次跟进】：下一次独立测试包迁移时，按网络/生命周期/事件域逐组搬迁并在每组完成后删除对应未使用辅助；若需要改公开生产接口，停止该批次重新评估。
- 【位置】：moli-renderer-v8/src/native_bridge/context_host/layout.rs 的 `layout_input_key()`，以及 image_resources/state.rs、image_resources/css.rs、canvas_resources.rs 的共享 visual resource generation；【负债类型】：废弃/过宽的资源代际兼容（geometry cache 把 paint-only 资源变化当成完整布局输入）；【确认状态】：待确认（S247拆分已按用户要求撤回）；【发现时间】：20261031；【清理代价】：需另行确认原生几何/绘制消费者后修正，S247资源代际拆分已回退，不能再视为已清理；【下次跟进】：后续新增资源消费点核对其几何/绘制归属；已有HTML请求仍保守失效，不把漏掉intrinsic变化当优化。
- 【位置】：moli-renderer-v8 运行时 Date 静态方法表面；Starbucks consent 脚本调用 `Date.parse` 时日志报 `TypeError: Date.parse is not a function`；【负债类型】：废弃字段/标准API缺口；【确认状态】：待确认；【发现时间】：20261031；【清理代价】：需要核对当前 WebIDL/Date 安装边界并补标准 API 回归；【下次跟进】：独立标准 API 兼容任务确认是否已实现及是否允许补齐。
- 【位置】：`moli-renderer-v8/src/network_host/async_fetch.rs:744-754`、`moli-fetch/src/streaming_response.rs:248-287`及`moli-renderer-v8/src/network_host/xhr/delivery/response.rs:439-493`；【负债类型】：XHR流终端/response body完成状态未闭合；【确认状态】：待确认（S209 e-food Cloudflare challenge中Network.loadingFinished可见，但StreamingFinished和XHR readyState=4未出现）；【发现时间】：20261031；【清理代价】：需要核对代理/H2 body channel关闭、completion oneshot和XHR终端交付，并补大响应/流式XHR回归；【下次跟进】：下一次网络流兼容任务优先处理，不通过页面JS特判或屏蔽Cloudflare资源绕过。

## 【位置】：`D:\Chrome_forAI\script\js\perimeterx\px_temp.js:564-595`
- 【负债类型】：大段注释掉的首条 GET 请求实现
- 【确认状态】：待确认
- 【发现时间】：20261108
- 【清理代价】：简单删除，但需确认历史取证脚本不再依赖该注释块作为恢复模板
- 【下次跟进】：下一次修改 PX_INIT 请求头或请求顺序时，确认无调用方后清理

## 【位置】：`moli-renderer-v8/src/context_bootstrap/stream_adapter/writable.rs::set_transform_stream_start_result` 及 CompressionStream 写入链
- 【负债类型】：异步流写入 Promise 不 settle / 生命周期缺口
- 【确认状态】：待确认（模型怀疑但未确认）
- 【发现时间】：20261108
- 【清理代价】：需要核对 TransformStream start settlement、owner microtask 发布、transform queue pump 和 CompressionStream flush/close，补 CDP 运行回归；不能只返回 resolved Promise。
- 【下次跟进】：下一次修改 Streams/CompressionStream 时优先复现 `writer.write(new Uint8Array(...))`，直到 write/close/read 全链路完成后再清理该条目。

## 【位置】：`moli-renderer-v8/src/context_bootstrap/constructors/text_codecs.rs::TextEncoderPrototypeDeclaration`、`TextDecoderPrototypeDeclaration`
- 【负债类型】：标准WebIDL原型属性可枚举性/安装顺序待核对
- 【确认状态】：待确认（本轮Moli CDP显示`Object.keys(TextEncoder.prototype)`包含`encoding`、`encode`、`encodeInto`；工作区已有未提交改动显式调整这些字段的`enumerable`和声明顺序，尚未取得真实浏览器同轮descriptor证据）
- 【发现时间】：20261108
- 【清理代价】：需要先锁定真实浏览器的`Object.keys`、`Object.getOwnPropertyNames`和三个descriptor，再决定是否回退原型元数据；属于公开API表面变更，不能直接覆盖工作区改动。
- 【下次跟进】：下一次Kasada/标准WebIDL原型差异任务优先用浏览器CDP确认descriptor后处理，并补原型顺序、枚举性和反爬输入回归。

## 【位置】：`moli-canvas/src/text.rs::measure_text_width`、`moli-renderer-v8/src/context_bootstrap/canvas/context2d/text_gradient.rs::canvas_context_measure_text_callback`
- 【负债类型】：Canvas TextMetrics 固定8x8字体 fallback 与真实浏览器字体测量不一致
- 【确认状态】：待确认（本轮同一份Kasada脚本回放已实测浏览器为小数/字体相关宽度，Moli fallback固定返回9/18/234/1458/2187；已有`canvas.canvasText` profile路径但当前旧shape文件未命中Kasada字体key）
- 【发现时间】：20261108
- 【清理代价】：优先生成并传入与浏览器同轮的`canvas.canvasText` shape记录；若要求无profile通用一致性，需要接入真实字体测量后端，不能继续扩大font8x8近似。
- 【下次跟进】：下一次Kasada/Canvas profile任务先采集字体字符串、文本、width及TextMetrics完整字段，生成可命中的profile并验证`reload:true`；若不使用profile，再单独评估系统字体后端。

## 【位置】：`moli-renderer-v8` child Realm/VM environment resolver，Kasada `ips.js` 动态`eval`的`Function.bind.apply`调用链
- 【负债类型】：跨Realm环境值映射错误候选（resolver把应为构造函数的值交成`Window`）
- 【确认状态】：待确认
- 【发现时间】：20261108
- 【清理代价】：需要锁定Kasada iframe同轮VM resolver槽位、真实浏览器对应值和Moli child Realm owner，再修共享环境映射并补iframe/Worker回归；不能用JS特判把`Window`强转函数。
- 【下次跟进】：下一轮从有效主站业务会话复现`/tl`前的Bind错误，先用CDP breakpoint或等价值探针锁定`e(n)`对应槽位，再决定修改声明、Realm初始化或native callback。

## 【位置】：`moli-renderer-v8` Promise/microtask Window callback residence 与 child Realm identity 捕获链
- 【负债类型】：跨异步边界的 child owner 未闭合
- 【确认状态】：待确认
- 【发现时间】：20261108
- 【清理代价】：需要在 Promise/microtask callback 创建、入队、checkpoint执行三处保留并验证 WindowExecutionContextIdentity/OwnerDispatchScope，补主站 Kasada iframe回归；不能仅在同步Window getter或直接`/fp`入口修补。
- 【下次跟进】：下一轮Kasada主站调试先增加callback创建/执行的Realm token、owner、dispatch scope和`window.length`原始值日志，锁定未闭合的异步调度边界后再改源码。
## 【位置】：`moli-renderer-v8/src/runtime/page_vm/tests/mod.rs`

- 【负债类型】：未注册测试根。当前 `runtime/page_vm/mod.rs` 只包含生产片段，源码未找到测试根的编译入口。
- 【确认状态】：待确认。
- 【发现时间】：20261128。
- 【清理代价】：核 crate feature 和包测试枚举，再迁移有效用例或恢复门控注册。
- 【下次跟进】：下次整理 renderer 测试入口时集中处理，避免在该文件树中新增无法运行的回归。

## 【位置】：`moli-renderer-v8/src/context_bootstrap/css_fontface_runtime/font_face.rs::font_face_constructor_callback`

- 【负债类型】：既有 URL 字体加载占位。字符串来源直接建立已解决的 Promise 并设置 `loaded`，没有调用字体解码；开发版探针的坏 WOFF URL 仍得到 resolved。
- 【确认状态】：待确认。
- 【发现时间】：20261128。
- 【清理代价】：需要接入 owner 对应的网络、字体解码和读取任务，按现有 FontFace API 合同重新验证状态、网络失败和字体字节错误。
- 【下次跟进】：FontFace 原生加载专项时处理。S218 只迁实际 CSS 布局字体解码保护，并已验证坏 WOFF 被该路径拒绝。

## 【位置】：`moli-renderer-v8/src/context_bootstrap/streams/transferable/` 与跨 Realm `Window.postMessage` 的可转移流初始化

- 【负债类型】：跨 Realm 流错误对象原型归属疑点。直接跨不透明源 Window 转移 WritableStream 时，旧开发版原 sink 收到 `DataCloneError`，其 `instanceof DOMException` 为 false。源 Window 先经自身 MessagePort 转移时该值为 true。
- 【确认状态】：待确认。已独立复现两条路径，仍需对照规范及真正 owner。
- 【发现时间】：20261128。
- 【清理代价】：追查 Window transfer preparation 所用 V8 Context 和 native bridge，补可读/可写双向与 Realm 回归。
- 【下次跟进】：处理跨源 Window 可转移流归属或 MessagePort 生命周期时复核。证据及重现差异见 `PLAN/S-upstream-stream-feedback.md`。

## 纠错台账存量超长

- 【位置】：PLAN/ERRORS.md；【负债类型】：历史日志类文档超长；【确认状态】：待确认（当前存量超过900非空行，新增性能条目已另分册）；【发现时间】：20261208。
- 【清理代价】：按类别拆分并保留现有入口/锚点，需核对各阶段引用；【下次跟进】：独立台账整理任务，避免在当前性能诊断中扩大文档迁移范围。

## clean脚本并发结果未等待

- 【位置】：walmart/moli-dll-clean.js::main，两次Promise.allSettled；【负债类型】：任务结果未消费，失败被静默吸收，固定等待后无法证明全部finally已结束；【确认状态】：待确认（当前为用户主动剥离负载的实验脚本，暂不改）；【发现时间】：20261208。
- 【清理代价】：等待合并后的任务Promise并汇总错误，不改变Page内部逻辑；【下次跟进】：用户恢复完整入口或将该脚本作为稳定并发基准时处理。

## 旧ABI回归将关闭后的取消当作成功JSON

- 【位置】：scripts/embed-async-abi-regression.py::exercise，close preserves earlier result；【负债类型】：已过时的关闭断言与固定32/8同步拒绝统计；【确认状态】：待确认更新范围（旧/新DLL均JSONDecodeError，当前关闭可取消未完成操作）；【发现时间】：20261208。
- 【清理代价】：改为显式完成/未决取消屏障及按实际投递层统计队列拒绝，不改变产品合同；【下次跟进】：维护ABI全套回归或运行长时deadline测试前专项处理。本轮新回归已覆盖直接ABI/FIFO/过载/取消一次结算。

## OfflineAudioContext重复渲染未拒绝

- 【位置】：moli-renderer-v8/src/context_bootstrap/web_audio_runtime/buffers.rs，offline_audio_context_start_rendering_callback。
- 【负债类型】：既有状态校验缺失，closed后重复startRendering仍创建新结果。
- 【确认状态】：待确认；S347回归发现，非本轮引入，不混入默认停计算需求。
- 【发现时间】：20261208。
- 【清理代价】：需要修正可见错误合同及新增状态转换回归。
- 【下次跟进】：独立WebAudio状态合规维护或用户明确授权时。

## 纠错主台账超长

- 【位置】：PLAN/ERRORS.md，现有1071个非空非注释行。
- 【负债类型】：历史台账未按类别/日期轮转，超过700–900行要求。
- 【确认状态】：待确认；本轮新增模式已写ERRORS-rendering.md并从域入口链接，旧记录未迁移。
- 【发现时间】：20261209。
- 【清理代价】：分类归档并保留原入口/既有引用；需核对依赖锚点和读取流程。
- 【下次跟进】：独立台账整理或下次维护ERRORS入口时，核对引用后迁移旧记录。

## 缓存命中原始响应体逐个起线程且无背压

- 【位置】：moli-fetch/src/runtime.rs，缓存命中流式原始响应处理处 `thread::spawn(move || send_cached_raw_body_chunks(...))` 与 `send_cached_raw_body_chunks`（写入 `mpsc::UnboundedSender<Vec<u8>>`）。
- 【负债类型】：性能/内存。每个缓存命中都新建一个 OS 线程；无界 channel 没有背压，接收端不读时整个正文会堆在内存里。上游已改为在共享 worker 池读取、有界队列加 512KiB 排队预算（`0bb1411f6d` 及其前置）。
- 【确认状态】：待确认；S374 移植 C6 时发现，本轮只把读块提到 64KiB，未改线程与 channel。
- 【发现时间】：20261217。
- 【清理代价】：改为复用 `moli_file_api::body_data::read_body_on_worker` 一类共享执行器，并把 body channel 改为有界；会影响所有消费该 channel 的调用方与取消路径，需要回归缓存命中、取消、大文件流。
- 【下次跟进】：做网络内存优化批次（S372 C 组）或排查缓存命中多的页面线程数/内存时。

## 内部数组用 Array::new + set_index，会经过页面可改写的 Array.prototype

- 【位置】：moli-renderer-v8/src 下约 10 处 `v8::Array::new(scope, n)` 后接 `set_index`，例如 `streams/transferable/state.rs:87`、`stream_adapter/writable.rs:639,788`、`web_audio_runtime/worklet.rs:321,426`、`css_fontface_runtime/events.rs:305`、`performance_runtime/entries.rs:593`、`selection_callbacks/ranges.rs:247`。
- 【负债类型】：一致性和健壮性。对空洞数组 `set_index` 会经过页面在 `Array.prototype` 上定义的下标访问器，内部暂存值可能被吞掉或替换；返回给页面的数组也没有自有元素。
- 【确认状态】：待确认；S376 只修了 stream 模块里存放拒绝原因的几处（上游 `650a15fa7e` 及同类）。
- 【发现时间】：20261217。
- 【清理代价】：逐处改为 `Array::new_with_elements`，或先收集再一次性创建；需逐处确认是否依赖空洞或之后扩容。
- 【下次跟进】：涉及这些模块的改动，或做页面可检测差异的批量清理时。

## follow 模式无 Location 的 3xx 被过滤成 opaqueredirect

- 【位置】：moli-renderer-v8/src/network_host/response/materialize.rs `network_response_filter`（只要最终状态是 3xx 就返回 `OpaqueRedirect`），共 5 个调用方。
- 【负债类型】：规范一致性。follow 模式最终仍是 3xx，说明没有 Location；规范要求原样交付（`basic:302`），本地实测为 `opaqueredirect:0`。上游改为只有“3xx 且带 Location”才是 opaqueredirect，manual 模式在结算时按请求模式单独处理（`c053c08137`）。
- 【确认状态】：已实测（S376 基线）；未修，因为要把重定向模式传进 5 个调用方（样式表、模块脚本、Service Worker 都依赖这个分类）。
  - 20261217 Chromium 130 对照确认：无 Location 的 302 在 follow 和 error 模式下都是 `basic:302`，manual 为 `opaqueredirect:0`（与本地一致）。
  - error 模式本地按规范和上游 `c053c08137` 抛 TypeError，Chromium 130 不抛。高版本是否已改无法确认，暂按规范保留。
  - S379 曾计划修复后撤下：window fetch 主路径的网络完成通知 `response_filter` 固定为 None，`PendingSubresourceFetchState` 有约 40 处创建点没有重定向模式；改 `moli_fetch::ResponseHead` 又会碰缓存元数据。检测价值低，不值得这个改动面。
- 【发现时间】：20261217。
- 【清理代价】：给 `network_response_filter` 增加重定向模式参数，或在 manual 模式的结算点单独标记；回归 fetch/XHR/样式表/模块/Service Worker 的重定向用例。
- 【下次跟进】：做网络正确性批次时。

## statusText 只按协议版本区分，未透传 HTTP/1 reason，缓存命中不知道协议版本

- 【位置】：moli-renderer-v8/src/network_host/browser_response.rs `http_status_text`（带 `shortcut` 注释）；moli-fetch 中 `ResponseHead`、缓存命中构造处 `negotiated_http_version: None`（runtime.rs 约 2116、2178）。
- 【负债类型】：指纹一致性。
  - HTTP/1 服务器发 `200 Fine` 时，Chrome 的 statusText 是 "Fine"，本地是 "OK"。
  - H2 响应从 HTTP 缓存读出时没有协议版本，回落为 "OK"，Chrome 为 ""。
- 【确认状态】：已确认（S378 实测 HTTP/1 自定义 reason 为 "OK"）；有意保留的捷径。
- 【发现时间】：20261217。
- 【清理代价】：按上游 `cfc97efe51`，在 ResponseHead、Response、RawResponse、NavigationResponse 和流式响应中加 `status_text`，用 `wreq_proto::ext::ReasonPhrase` 填充，并持久化到磁盘缓存元数据。缓存格式改动属于历史数据风险，要先过安全刹车。
- 【下次跟进】：目标站点出现 HTTP/1 自定义 reason，或可缓存的 fetch 被检测时。

## 主文档只有响应头时关闭 Page 要等网络层超时

- 【位置】：Page 关闭链路 `moli-core/src/runtime/embed_support.rs` `EmbeddedPage::close` → `Page::close_async` → renderer/网络 owner 释放；复现脚本思路见 S381（服务器对主文档只发响应头、不发正文）。
- 【负债类型】：资源释放被在途主文档请求阻塞。关闭后约到导航开始 30 秒才完成原生释放，期间 `browser.close()` 等待；同 Browser 其他 Page 不受影响（实测最坏 12ms）。
- 【确认状态】：待确认（旧 SDK 主动 `page.close()` 同样等待 24 秒，非 S381 引入；有正文字节或用户在其他阶段关闭时为毫秒级）。
- 【发现时间】：20261219。
- 【清理代价】：需定位导航在“已收响应头、未收正文”阶段的取消路径，让关闭立即中止主文档请求；涉及网络 owner 与导航 continuation，需编译验收。
- 【下次跟进】：维护导航取消/网络 owner 关闭顺序，或用户反馈 `browser.close()` 偶发很慢时处理。

## `IntersectionObserverEntry.time` 用了 epoch 时间

- 【位置】：`moli-renderer-v8/src/observer_runtime/intersection.rs` 与 `intersection_api.rs`（`entry.time`）。
- 【负债类型】：时间基准错误。返回 `1797690178614.6147` 这类 epoch 毫秒；Chromium 返回相对 `performance.timeOrigin` 的 DOM 时间（对照值 `227.9000015258789`）。页面可据此区分。
- 【确认状态】：待确认（旧 SDK 已有，非 S383 引入）。
- 【发现时间】：20261219。
- 【清理代价】：小，改用 `current_dom_time_millis` 同一坐标；需同时核对 ResizeObserver/PerformanceObserver 等出口并编译验收。
- 【下次跟进】：下一次改动 renderer 并触发三平台构建时一并处理。

## 默认 Chrome 身份与真 Chrome 154 的差异（C7–C16）

- 【位置】：逐项落点见 `PLAN/S-persona-handoff.md` §2.6，名单见 `doc/references/persona-surface/CHROME154_API_DIFF.md`。
- 【负债类型】：全局描述符与顺序不同、Worker 缺 158 个全局等，页面或服务器可直接区分。
- 【确认状态】：已确认（S383 SDK 对 Google Chrome 正式版 154.0.8037.92，Linux arm64；平台相关项待 Windows 复核）。
- 【发现时间】：20261219。
- 【清理代价】：C1–C6 已在 S385 修复；C7–C11 涉及公开表面，需用户同意；C12 大。
- 【下次跟进】：用户决定范围后开工。

## `page.evaluate` 内直接改 `location` 不发请求

- 【位置】：Node/DLL 的 `page.evaluate()` 与主框架脚本导航（`moli-renderer-v8/src/runtime/page_vm/followed_navigation.rs`、宿主 evaluate 入口），根因未查。
- 【负债类型】：行为错误。`await page.evaluate("location.href='/next'")` 后服务器收不到请求，等 1.5 秒也不加载；S392 起 `location.pathname` 保持原地址，此前会立即显示 `/next`。`location.assign()`、`reload()`、链接 `click()`、表单 `submit()` 相同；同样的代码放进 `setTimeout(…, 0)` 则正常导航。`Huaibao/HUAIBAO_NETWORK.md` 仍把前一种写法作为示例。
- 【确认状态】：已确认（S383 与 S385 arm64 SDK 的 `location.href=`、`location.assign()` 均复现）。
- 【发现时间】：20261219。
- 【清理代价】：待查；修复前调用方用 `setTimeout` 触发。
- 【下次跟进】：下一次改导航或宿主 evaluate 时处理，并同步手册示例。

## moli-fetch 有 16 个旧传输层单测失败

- 【位置】：`moli-fetch/src/tests/header_eof.rs`（7 个）、`header_bytes.rs`（1 个）、`tls_credentials.rs`（2 个）、`tests/mod.rs` 的 `network_metadata_*` 与 `web_bot_auth_*`（6 个）。
- 【负债类型】：过期测试或换用 wreq 后丢失的能力，未逐个归因。例如“只有响应头就断开”现在报错，网络观察记录里没有 `Host`。
- 【确认状态】：待确认。改动前的 `2929b83cb9` 同样失败，Actions 不跑 `cargo test`，所以一直没有暴露。
- 【发现时间】：20261219。
- 【清理代价】：中，需逐个判断是改测试还是补传输能力。
- 【下次跟进】：改 `moli-fetch` 传输或网络观察时处理。

## 请求头与真 Chrome 154 的剩余差异（S385 后）

- 【位置】：`moli-fetch/src/blocking/{mod.rs,priority.rs}`、`moli-fetch/src/wreq_transport/wire_headers.rs`，以及 renderer 的请求构造处。
- 【负债类型】：取值或顺序不同，服务器可区分；明细见 `PLAN/S-persona-handoff.md` §2.6 的“C1–C6 剩余”。
- 【确认状态】：已确认，未授权处理。
- 【发现时间】：20261219。
- 【清理代价】：小到中；自定义头的散列穿插可直接照搬 独立仓库 `huaibaoyy1/huaibao-wreq` 的 `rust/src/blink_order.rs`（已用真 Chrome 抓包验证）。
- 【下次跟进】：用户决定继续处理默认身份差异时。

## S387 画布、字体与 SVG 的简化实现

- 【位置】：`moli-renderer-v8/src/context_bootstrap/canvas/{bitmap_renderer.rs,webgl_glsl.rs}`、`moli-renderer-v8/src/context_bootstrap/css_fontface_runtime/font_face/loading.rs`、`moli-renderer-v8/src/context_bootstrap/svg_runtime/{angle.rs,text_metrics.rs,builders/geometry.rs,callbacks/values.rs}`。
- 【负债类型】：有意的捷径（代码内均有 `shortcut:` 注释）：着色器只识别必错源码；带裁剪的清屏不记录；`url()` 字体不发请求即视为成功；位图画布按左上角裁剪；SVG 文字不处理 `dx`/`dy`、曲线、字距；挂在元素上的相对长度不换算；极大/极小数不输出指数形式。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：中到大，着色器与 SVG 文字需要完整解析器或排版引擎。
- 【下次跟进】：页面依赖其中任一行为时。

## S387 计时与 WebRTC 的估算值

- 【位置】：`moli-renderer-v8/src/context_bootstrap/performance_runtime.rs`、`moli-renderer-v8/src/context_bootstrap/webrtc/{configuration.rs,transceiver.rs}`。
- 【负债类型】：网络层只有起止时间，`connectStart` 等中间阶段是插值；自备证书不写入指纹；收发器没有轨道，`addTransceiver` 不收 `MediaStreamTrack`。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：中，计时需传输层提供分段时间。
- 【下次跟进】：接入传输层分段计时或媒体采集时。

## 压缩响应丢失 `Content-Encoding` 与传输大小

- 【位置】：`moli-fetch/src/wreq_transport.rs`，由 `wreq` 自动解压；读取方为 `moli-renderer-v8/src/runtime/page_surface/inspector_messages.rs` 的 `navigation_response`。
- 【负债类型】：依赖库解压时删除 `Content-Encoding`、`Content-Length`。压缩响应的计时条目 `contentEncoding` 为空，`encodedBodySize`、`transferSize` 按解码后大小计算；真 Chrome 154 分别为 `gzip` 与压缩后大小。
- 【确认状态】：已确认，gzip 主文档实测：Chrome 为 439/139/18072，Moli 为 18372/18072/18072。
- 【发现时间】：20261222。
- 【清理代价】：中，需关闭自动解压，由传输层自行解压并统计字节。
- 【下次跟进】：页面核对压缩大小，或维护传输层时。

## S387 窗口成员未完整实现

- 【位置】：`moli-renderer-v8/src/context_bootstrap/window_members.rs`、`moli-renderer-v8/src/context_bootstrap/window_members/{cookie_store.rs,task_signal.rs}`、`moli-renderer-v8/src/context_bootstrap/window_runtime/navigator/declarations.rs`。
- 【负债类型】：`cookieStore` 不派发 `change`；`documentPictureInPicture` 始终按缺少用户激活拒绝；`styleMedia` 只认类型名；`TaskSignal.any` 的派生信号被强引用；运行期授权不传给 Worker；Worker 没有 `scheduler` 与 `GPU*` 常量，却保留真 Chrome 154 没有的 `navigator.serviceWorker`。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：小到中。
- 【下次跟进】：页面依赖或用户确认时；Worker 的 `serviceWorker` 需用户决定。

## S387 滚动没有动画过程

- 【位置】：`moli-renderer-v8/src/window_host/geometry.rs`、`moli-renderer-v8/src/native_bridge/element/geometry/metrics.rs`。
- 【负债类型】：`behavior: "smooth"` 也立即到位，返回的 Promise 立即完成且 `interrupted` 恒为 false。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：中，需要逐帧滚动。
- 【下次跟进】：页面检查平滑滚动过程时。

## S387 SVG 成员与占位方法未完整实现

- 【位置】：`moli-renderer-v8/src/context_bootstrap/svg_runtime/`、`moli-renderer-v8/src/context_bootstrap/bulk_surface.rs`。
- 【负债类型】：
  - `SVGSVGElement` 的 `checkIntersection`、`checkEnclosure`、`getIntersectionList`、`getEnclosureList` 返回 undefined，`getCurrentTime()` 恒为 0，动画元素 `targetElement` 为 null，`dur` 不认 `hh:mm:ss`。
  - `SVGLengthList`、`SVGNumberList`、`SVGTransformList` 没有下标访问；`appendItem(p)` 返回同一对象；`setStdDeviation()` 会写回 attribute。
  - `MIDIInputMap`、`MIDIOutputMap` 没有迭代器。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：中，逐项实现。
- 【下次跟进】：用户决定是否纳入后续批次。

## S387 剩余报错文案差异

- 【位置】：`moli-renderer-v8/src/native_bridge/element/attributes/attr_nodes.rs`、`moli-renderer-v8/src/network_host/fetch.rs` 及各接口的缺参检查。
- 【负债类型】：少数报错正文或前缀与 Chrome 154 不同：`setAttributeNodeNS` 前缀写成 `setAttributeNode`；XML 文档 `createElement`、`Response.json()`、`mediaCapabilities.decodingInfo()`、WebAssembly 流式接口缺前缀；`ReadableStream` 非法 `type` 应为 RangeError；`XMLDocument`、`HTMLDocument` 直接构造的前缀写成 `Document`；`fetch` 的非法 URL、网络失败与 RequestInit 校验文案不同。
- 【确认状态】：已确认，对照脚本为 `scripts/gc-bench/missing-probe/error-*.js`。
- 【发现时间】：20261222。
- 【清理代价】：小，逐条修正。
- 【下次跟进】：处理第二份差异清单时一并修正。

## 部分接口的构造函数未实现

- 【位置】：`moli-renderer-v8/src/context_bootstrap/constructors/core.rs` 的 `unsupported_constructor_callback`。
- 【负债类型】：`new X()` 在 Chrome 能成功，Moli 抛 `NotSupportedError`；误用时的报错已与 Chrome 一致。S388 已补约 35 个，剩余主要是 `EncodedVideoChunk`、`EncodedAudioChunk`、`MediaRecorder`、`VideoDecoder`、`VideoFrame`、`AudioData`、`ImageDecoder`、`MediaStreamTrackEvent`，它们的参数校验也未做；Worker 内缺 `RTC*`、`EventSource` 构造与 `webkitRequestFileSystem*`。名单用 `scripts/gc-bench/missing-probe/ctor.js` 对比两端得到。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：大，按接口逐个实现。
- 【下次跟进】：用户决定是否纳入后续批次。

## vendor/stylo-0.20.0 需随上游手动更新

- 【位置】：`vendor/stylo-0.20.0/`。
- 【负债类型】：为替换写死的系统颜色表而引入整个 `style` 包；颜色为 Linux 版 Chrome 154 实测，Windows 未核对。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：小，升级 stylo 时重放 `MOLI_VENDORING.md` 所列两处改动。
- 【下次跟进】：升级 stylo，或拿到 Windows 实测颜色时。

## S388 `new Event()`、`createElement`、`hasFocus()`、`nodeType` 单次调用慢

- 【位置】：`moli-renderer-v8/src/context_bootstrap/events/`、`native_bridge/document/`、`native_bridge/node/`。
- 【负债类型】：性能：同机单次耗时为 Chrome 的数倍到二十余倍（`document.nodeType` 0.67 对 0.028 微秒）。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：中，需逐个把回调改成少查私有槽的快路径。
- 【下次跟进】：页面脚本耗时成为瓶颈时。

## S388 流式正文上传未实现

- 【位置】：`moli-renderer-v8/src/network_host/fetch/`。
- 【负债类型】：`fetch()` 只校验 `duplex`，流式正文仍整体读完再发送。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：中。
- 【下次跟进】：有站点依赖边读边发时。

## S388 `cache` 模式只区分是否存储

- 【位置】：`moli-renderer-v8/src/network_host/fetch/`、`worker/global_scope/fetch.rs`。
- 【负债类型】：`only-if-cached`、`force-cache` 校验已对齐，命中策略未按规范实现。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：中。
- 【下次跟进】：有站点依赖缓存命中语义时。

## S388 `isConfigSupported()` 的 `prefer-hardware` 恒为不支持

- 【位置】：`context_bootstrap/webcodecs_support.rs`。
- 【负债类型】：没有硬件编解码能力，按无显卡的 Chrome 返回。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：小，可加配置入口。
- 【下次跟进】：需要按机器返回时。

## S388 模块原始异常最多保存 32 个

- 【位置】：`moli-renderer-v8/src/script_exception.rs`。
- 【负债类型】：同一 isolate 未派发的异常超过 32 个时，较早的只剩文字。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：小。
- 【下次跟进】：出现大量并发模块失败时。

## S388 `CSSNumericValue` 的 `add/sub/mul/div/min/max/to/toSum/equals` 与 `parse` 仍占位

- 【位置】：`context_bootstrap/css_runtime/typed_om/`。
- 【负债类型】：构造、`type()`、序列化已实现，运算未实现。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：中。
- 【下次跟进】：有站点使用 Typed OM 运算时。

## S388 `Sanitizer` 修改方法未实现

- 【位置】：`context_bootstrap/constructors/data_objects/sanitizer.rs`。
- 【负债类型】：构造与 `get()` 可用，`allowElement()` 等修改方法多为占位。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：中。
- 【下次跟进】：`setHTML()` 类需求出现时。

## S388 `CapturedMouseEvent` 构造代码不可达

- 【位置】：`context_bootstrap/events/`。
- 【负债类型】：接口按 Chrome 不再暴露，事件构造代码保留未删。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：小，删除对应分支与规格。
- 【下次跟进】：下次改事件子类时。

## S388 `TimelineTrigger`、`MediaMetadata.chapterInfo`、音频节点部分选项只做表面

- 【位置】：`context_bootstrap/constructors/data_objects/`、`web_audio_runtime/construct.rs`。
- 【负债类型】：`TimelineTrigger` 只存个数；`chapterInfo` 恒空；部分音频选项不逐项校验。
- 【确认状态】：已确认。
- 【发现时间】：20261222。
- 【清理代价】：中。
- 【下次跟进】：有站点读取这些值时。

## S388 没有渲染帧概念带来的差异

- 【位置】：`moli-renderer-v8/src/observer_runtime/`、`context_bootstrap/resize_observer_runtime.rs`、图片加载路径。
- 【负债类型】：
  - `loading=lazy` 的图片即使可见、或滚动到可见后也不加载；补上会增加流量，须用户决定。
  - 样式表或图片加载等非 DOM 变动引起的尺寸变化不触发观察者检查；父页修改子框架 DOM 时只检查当前上下文登记的 `ResizeObserver`。
  - `ResizeObserver loop completed with undelivered notifications.` 错误事件未派发。
  - 观察者用延后任务模拟一帧，平时为 17 毫秒，上次布局超过一帧时取其耗时的四倍；大页面上通知会比 Chrome 晚（4000 个元素约晚半秒）。升级条件：布局支持增量计算后改回每帧一次。
- 【确认状态】：已确认，均与 Chrome 154 实测对照。
- 【发现时间】：20261222。
- 【清理代价】：大，需要引入页面渲染帧。
- 【下次跟进】：有站点依赖懒加载图片或上述通知时。

## S388 请求头与缓存的剩余差异

- 【位置】：`moli-fetch/src/`、`moli-renderer-v8/src/network_host/`。
- 【负债类型】：
  - 页面外链脚本中 `import()` 的 `Referer`、样式表内字体与图片的 `Referer` 不同；媒体请求缺 `Range: bytes=0-`。
  - `link rel=prefetch` 的 `Sec-Fetch-Mode` 为 `cors`（Chrome 为 `no-cors`）；ServiceWorker 脚本请求多带 `Cookie`；不请求页面图标与 `manifest`；自定义请求头与内置头的先后次序不同。
  - 默认没有 HTTP 缓存目录，因此不发 `If-None-Match`。
  - Worker 的网络请求不产生 `resource` 计时条目；导航后旧框架中的 `fetch()` 以 `The global scope is shutting down.` 拒绝，在 `pagehide`、`unload` 中调用则不落定，Chrome 同源时会完成；旧框架导航到跨源地址后，Chrome 对其中的 `fetch`、`sendBeacon`、`setTimeout` 同步抛 `SecurityError`，我们不抛。
  - 网络观察记录（供调试协议使用）只有交给传输层的头，明文 HTTP/1.1 请求缺 `Host`；实际发出的请求有。
  - `URLPattern` 是空实现；XHR 的 blob 对 `*/*` 类型处理不同；JSON 模块解析失败的文件名不同。
- 【确认状态】：已确认，均与 Chrome 154 实测对照。
- 【发现时间】：20261222。
- 【清理代价】：中，逐项修正。
- 【下次跟进】：有站点读取这些值时。

## S388 平台接口只做表面

- 【位置】：`moli-renderer-v8/src/context_bootstrap/window_members/`、`constructors/data_objects/`。
- 【负债类型】：
  - `navigator.locks` 只在同一 Realm 内互斥，跨框架与 Worker 不互斥。
  - `credentials.create({password})` 返回 null，公钥请求一直不结束；XR 的 inline 会话不支持；`registerProtocolHandler()` 不校验协议名。
  - `AudioContext.state` 在没有用户手势时应为 `suspended`；`OfflineAudioContext` 不做真实渲染。
  - `PerformanceObserver.observe(null)`、`MutationObserver.observe(document, null)`、`crypto.subtle.deriveBits(null, …)` 的报错不同；`permissions.query({name: "top-level-storage-access"})` 的非法来源应抛 TypeError。
  - SVG、`AudioNode` 若干成员对错误接收者的处理或文案不同；其他返回 Promise 的 `Window` 方法未核对跨源接收者。
  - AI 相关接口在 Chrome 中的真实错误未知，目前按不可用处理。
- 【确认状态】：已确认，均与 Chrome 154 实测对照。
- 【发现时间】：20261222。
- 【清理代价】：大，按接口逐个实现。
- 【下次跟进】：有站点使用对应接口时。

## S388 CSS 序列化与计算样式的剩余差异

- 【位置】：`moli-css-parse/`、`moli-renderer-v8/src/context_bootstrap/css_runtime/`、`vendor/stylo-0.20.0/`。
- 【负债类型】：
  - 约 70 个较新的 CSS 属性不支持；`-webkit-border-image`、`-webkit-mask-position-x/-y` 缺失或名字不同，`-webkit-line-break`、`-webkit-text-decorations-in-effect` 多支持；不支持的属性 `getPropertyValue()` 仍返回所设的值。
  - `-webkit-border-radius: 6px 7px`、`-webkit-mask*`、`-webkit-transform-origin`、`transform-origin`、`text-decoration`、`-webkit-text-stroke`、`src: local(Bar)` 的序列化不同；计算样式的简写未对齐。
  - `CSSRule.cssText` 可写（约 20 个上游测试依赖）；`@page` 的描述符顺序与 `removeProperty("margin")` 不同；系统颜色 `accentcolor` 等取值不同。
- 【确认状态】：已确认，均与 Chrome 154 实测对照。
- 【发现时间】：20261222。
- 【清理代价】：中，逐项修正。
- 【下次跟进】：有站点比较这些序列化结果时。

## S388 接口形状的零星差异

- 【位置】：`moli-renderer-v8/src/context_bootstrap/`、`moli-renderer-v8/src/worker/`。
- 【负债类型】：
  - `on*` 属性赋非函数对象、`Worker.prototype.onerror` 与 `constructor` 的顺序、IndexedDB 原型自有的 `addEventListener`、Trusted Types 多出的 `valueOf`、Worker 的 `DOMMatrix` 多出成员。
  - Worker 若干接口构造失败时缺 `Failed to construct` 前缀；WebAssembly 流式接口、`RTCDataChannelEvent`、`ReadableStreamBYOBReader` 的文案不同。
  - `a.host`、`a.hostname` 设非法值时 Chrome 不改写 `href`，Moli 会先规范化；上游测试依赖现状。
  - WebGL 默认扩展名单、默认视口与画布缩小的采样算法不同；加载期间的导航替换规则不同。
- 【确认状态】：已确认，均与 Chrome 154 实测对照。
- 【发现时间】：20261222。
- 【清理代价】：小，逐条修正。
- 【下次跟进】：修改对应接口时。

## S388 源阶段导入的实现只供单测使用

- 【位置】：`moli-renderer-v8/src/v8_platform.rs`、`module_runtime/`、`worker/module_runtime/`。
- 【负债类型】：
  - Chrome 154 没有开启 `import source` 与 `import.source()`，正式构建已关闭对应的 V8 标志；模块图里的实现和单测仍保留，`moli-core/tests/scripts.rs` 中 6 个集成测试因此标为忽略。
- 【确认状态】：已确认，均与 Chrome 154 实测对照。
- 【发现时间】：20261222。
- 【清理代价】：中，涉及模块图与上游同步。
- 【下次跟进】：Chrome 正式版开启该语法，或确认不再需要时整体删除。

## S388 弹窗窗口对象是简化实现

- 【位置】：`moli-renderer-v8/src/context_bootstrap/window_runtime/`（`install_lightweight_popup_legacy_objects` 等），`window.open()` 返回的窗口对象。
- 【负债类型】：
  - 弹窗与打开者共用一个 V8 上下文，窗口对象只有 86 个自有名字，Chrome 154 有 1226 个；页面读 `popup.Array`、`popup.HTMLElement`、`popup.crypto`、`popup.origin`、`popup.eval` 都得到 `undefined`，`popup.isSecureContext` 始终为 `false`。
- 【确认状态】：已确认，与 Chrome 154 实测对照；属于原有设计，不是 S388 引入。
- 【发现时间】：20261222。
- 【清理代价】：大，需要让每个弹窗拥有独立的 Realm，涉及打开者关系、导航与生命周期。
- 【下次跟进】：页面依赖弹窗内的全局对象，或检测脚本检查弹窗窗口时。

## S388 输入公平性单测偶发失败

- 【位置】：`moli-renderer-v8/src/runtime/tests/extracted/input_dispatch.rs` 的 `page_producer_wake_is_admitted_during_sustained_command_input`。
- 【负债类型】：断言消息送达前最多执行 1 条已排队命令，结果取决于线程抢占；满核并行时偶尔不成立，构建流程对失败用例单独重跑后每次都通过。
- 【确认状态】：待确认，S388 前后的单测都出现过。
- 【发现时间】：20261222。
- 【清理代价】：小，改为由测试控制送达时机。
- 【下次跟进】：修改命令队列调度，或单独重跑也失败时。

## S390 与 Chrome 156 的接口差异

- 【位置】：`moli-renderer-v8/src/context_bootstrap/`（`crypto/install.rs`、`constructor_lengths.rs`、`specs/bulk_specs.rs`、`css_runtime/`）与 `moli-fetch/src/blocking/mod.rs`。
- 【负债类型】：默认版本已改为 156，下列 154 到 156 的变化尚未补：
  - `RTCDTMFToneChangeEvent.length` 由 2 变为 1；
  - 静态方法 `SubtleCrypto.supports()`（`crypto_misc.rs` 有断言写明不存在，需同步）；`encapsulateKey`、`encapsulateBits`、`decapsulateKey`、`decapsulateBits` 已有名字但只是占位；
  - `RTCPeerConnection` 的静态或实例方法 `startDiagnosticLogging`、`stopDiagnosticLogging`、`cancelDiagnosticLogging`，需先确认正式版是否默认开放；
  - CSS 属性 `margin-trim`；
  - `Accept` 已声明 `image/jxl`，图片尺寸识别是否支持 JXL 未核对。
- 【确认状态】：已确认，真 Chrome 154 与 156 实测对比；对照用的 156 是 Chrome for Testing。
- 【发现时间】：20261226。
- 【清理代价】：小到中。
- 【下次跟进】：S391 为紧急修复，未处理；下一次改动接口时处理。

## S392 上游修复移植后的遗留

- 【位置】：`moli-renderer-v8/src/` 的 `native_bridge/document/detached_objects/collections.rs`、`context_bootstrap/location_navigation.rs`、`context_bootstrap/worker_host/constructor.rs`。
- 【负债类型】：
  - 脱离文档的 `getElementsByTagName` 仍返回快照，不随后续改动更新；
  - 子 frame 对 `location` 赋值后立刻读到新地址，Chrome 要到提交后才变，上游也只改了顶层；
  - 嵌套 Worker 未按父 Worker 自己的 `worker-src` 检查。
- 【确认状态】：已确认，来自代码核对，未与 Chrome 逐项实测。
- 【发现时间】：20261227。
- 【清理代价】：小到中。
- 【下次跟进】：改动对应模块时。

## moli-protocol-server 有 3 个旧测试失败

- 【位置】：`moli-protocol-server/src/protocol_server/tests/cdp_dynamic_page.rs` 及其子模块：`popup_document_access_keeps_retained_functions_and_checks_borrowed_receivers`、`websocket_cdp_mouse_wheel_scrolls_page_and_honors_prevent_default`、`cdp_ordering_instrumentation_pause_only_allows_io`。
- 【负债类型】：过期测试或行为差异，未逐个归因。依次为：读取页面里不存在的 `__moliNativeBridge`；滚轮后位置为 380，期望 500；调试暂停时等待命令回复超时 30 秒。
- 【确认状态】：待确认。改动前的 `cdfebffb01` 上同样失败（Actions 52106975504）；日常单测任务只跑 `moli-renderer-v8`，所以没有暴露。
- 【发现时间】：20261227。
- 【清理代价】：待查。
- 【下次跟进】：改动 CDP 输入、调试暂停或弹窗文档时。

## S393 升级 V8 158 后的遗留

- 【位置】：`vendor/v8-158.1.0`（官方预编译包）；`moli-renderer-v8/src/module_runtime/`、`worker/module_runtime/`。
- 【负债类型】：
  - 两条报错文字比 Chrome 156 多带出错的值：`Invalid atomic access index: 5`、`Invalid value -1: not (convertible to) a safe integer`。文字在预编译包里，只有自编 V8 才能改；
  - 模块加载器没有 `text` 类型，`import x from "./a.txt" with { type: "text" }` 在页面与 Worker 都不可用，Chrome 156 已默认开启；
  - 部分原生接口单次多约 0.1–3 微秒，4000 节点页面打开慢约 3%；158 的绑定新增了“作用域与句柄属于同一 isolate”的检查，是否由它引起未做归因。
- 【确认状态】：前两条已确认（对照 Chrome 156 所带 V8 `935e47577827` 的源码并实测）；第三条已实测，原因待确认。
- 【发现时间】：20261227。
- 【清理代价】：`text` 模块中等，其余依赖自编 V8 或改 vendor。
- 【下次跟进】：做 Firefox/Safari 身份需要自编 V8 时一并处理报错文字；用户需要 `import text` 时单独做。

## 接口声明与参数转换模块有 6 个旧测试失败

- 【位置】：`moli-webapi-declare/tests/{declare,receivers}.rs` 共 4 条、`moli-webidl/tests/{dictionaries,sequences}.rs` 共 2 条。
- 【负债类型】：过期测试，未逐个归因；多数报 `1 argument required, but only 0 present.` 或报错前缀与断言不同，疑似以前改参数检查与报错文字后没有同步。另外 `moli-v8-platform` 的 `unused_owner_queries_…` 与 `real_isolate_profile_…` 须逐条独占进程运行，同进程并行会互相干扰。
- 【确认状态】：待确认。升级前的 `1223ed66a2` 上同样失败（Actions 52112822707）；日常单测只跑 `moli-renderer-v8`，所以没有暴露。
- 【发现时间】：20261227。
- 【清理代价】：小。
- 【下次跟进】：改动 WebIDL 派生宏或参数转换时。

## 与 Chrome 的差异：待修复清单

按[对照手册](../doc/references/CHROME_DIFF_HANDBOOK.md)确认后的缺陷登记在这里，新条目照手册的格式追加。

### S394 修复后仍有的差异

与 Chrome 159.0.8154.112（Linux arm64）对照得出，20261227。均为待修复，未经 hook 确认，除注明外影响很小。

- `<iframe>` 里 body 的 `onresize`、`onmessage` 等内容属性不转给该 iframe 的 `window`，只有 `onload`、`onstorage` 有效；主文档已修。位置：`moli-renderer-v8/src/native_bridge/element/event_handlers/body_window.rs`。**会让网页的处理函数不执行。**
- `body.onunhandledrejection`、`body.onrejectionhandled` 恒为 `null`，Chrome 里读写的是 `window` 的同名属性。位置：同上，声明在 `base_prototypes/html.rs`。
- `window.onerror`、`onunhandledrejection`、`onrejectionhandled` 总是先于同一事件的 `addEventListener` 监听器执行，Chrome 按登记先后。位置：`moli-renderer-v8/src/context_bootstrap/window_events/`。
- `Sanitizer` 的 `replaceElementWithChildren`、`allowElement` 等修改方法不生效，返回 `false`；只有 `setComments`、`setDataAttributes` 有效。位置：`context_bootstrap/constructors/data_objects/sanitizer.rs`。
- `window.open` 打开的弹窗是简化实现：窗口只有 86 个自有属性，文档自己带 `URL`、`baseURI`、`write` 等。位置：`native_bridge/context_host/popups/`。
- iframe 的 `WebAssembly` 缺 `compile`、`instantiate`、`validate` 等成员，只有构造器。位置：`native_bridge/child_window_surface/webassembly_realm.rs`。**网页在 iframe 里用 WebAssembly 会报错。**
- 没有窗口的文档写 `location`，Chrome 抛 `TypeError`，Moli 不报错。
- 内联脚本首行的报错列号从脚本开头算，Chrome 从 HTML 该行开头算。HTML 解析器只给行号，修复要改解析器。
- `new ViewTimeline()` 不报缺少参数；`RTCPeerConnection.generateCertificate()` 缺参数时同步抛错，Chrome 返回被拒绝的 Promise；`LockManager.request` 先查 receiver 后查参数个数；`MediaSession.setCameraActive` 的报错少接口前缀。
- 复查方法：`scripts/chrome-diff` 的 `scan`、`engine-visible`、`own-keys`、`set-html` 用例。`LanguageModel`、`Summarizer`、`Notification.requestPermission` 的不同来自 Chrome 要下载模型或等用户点允许，不算缺陷；`measureText` 返回 0 是按配置返回的设计，也不算。

## S395/S396 与 Chrome 156 的剩余差异（发现日期 20261228，均待确认是否处理）

有意不做的（跟进条件：有网站因此失败）：

- 音频：`decodeAudioData` 不解码真实音频，非振荡器音源按静音渲染；AudioWorklet 能注册、收发消息，但没有真实渲染，后续 `addModule` 沿用首次的 `credentials`。位置：`context_bootstrap/web_audio_runtime/`。
- WebRTC：全部在 Rust 里模拟，只有同一窗口里的两个连接能互通；没有真实媒体，轨道不会 `unmute`；页面自备的证书指纹不使用；ICE 重启后不重走 `checking`；统计是固定的合成值。位置：`context_bootstrap/webrtc/`。
- `MediaRecorder` 没有编码器；画布轨道不产出画面；`applyConstraints` 只保存约束。`VideoFrame.copyTo` 不写像素；ImageData 与位图只记录颜色空间，不换算像素。
- `fetchLater()` 只返回未激活的结果，不真正发送，也不检查配额。位置：`network_host/beacon.rs`。
- SVG 的 `getIntersectionList`、`checkEnclosure` 等不计算几何，返回空或 `false`。
- 动画插值不换算单位，也不影响布局；`document.getAnimations()` 不含样式表动画。
- 自动播放策略（`play()`、`AudioContext`）与剪贴板焦点检查没有对齐；没有用户手势时 `open()` 仍会打开弹窗，Chrome 返回 `null`。`requestPointerLock()` 总是失败。
- 可信 `input` 事件的 `getTargetRanges()` 为空；`transferControlToOffscreen()` 之后不回写占位画布的尺寸。
- 编解码器只有状态机，不产生编码块或解码帧；XSLT 不做转换；Clear Key 会话不解析 cenc 初始化数据；`AudioData`、`VideoFrame` 不能 `structuredClone`。位置：`constructors/data_objects/{codecs,audio_data,media_keys,methods}.rs`。

待修的：

- 脱离文档的旧式节点仍有按名字读写属性的回退路径，网页改写标准属性时理论上能看到。位置：`native_bridge/document/detached_objects/`、`detached_surface/`、`attributes/attr_object/`、`queries/xpath/snapshot.rs`。清理代价：大，要先去掉游离节点的 JS 对象表示。
- 弹窗脚本用 `with (this) {…}` 包装执行，弹窗没有独立 Realm。位置：`native_bridge/context_host/popups/script_execution.rs`。
- 克隆或导入的 `<body>` 不设置窗口处理函数。
- 被 CSP 拦下的 WebAssembly 编译，报错文字仍是 V8 默认内容。
- `NodeFilter`、`EventListener` 回调不可调用时，报错缺最外层的调用位置前缀。
- `transformer.cancel` 是死代码：`stream_adapter/transform_finish.rs` 与 `moli-streams` 的 `TransformCancelAlgorithm`。Chrome 156 不读取该成员，可直接删。
- 加密：ML-KEM、ML-DSA 没有后端，但 `SubtleCrypto.supports` 返回 `true`；Ed448、X448 是死代码。
- Worker 里的 `EventSource` 只建立对象、不发起连接。位置：`network_host/event_source/request.rs`。跟进条件：Worker 接入流式请求。
- OPFS：已删除的句柄再次 `remove()`、桶删除后的操作，错误种类与 Chrome 不同。
- 空壳接口：`MIDI*`、`PaymentResponse`（页面拿不到实例）、`CSSNumericValue` 的运算方法。
- `cookieStore` 不派发 `change` 事件。位置：`context_bootstrap/window_members/cookie_store.rs`。
- `ProcessingInstruction.getAttributeNames()` 按书写次序返回；Chrome 按内部哈希表的次序，例如 `href type` 返回 `type href`。位置：`native_bridge/node/character_data/pi_attributes.rs`。
- 通知操作的 `navigate` 链路是死代码，Chrome 不读取该成员，页面已无法触发。位置：`service_worker_runtime/events.rs`、`page_task_queue/service_worker_tasks.rs`、`notification_runtime.rs`。发现日期 20261228，待确认后删除。
- `document.body` 写 `ongamepadconnected` 属性时 Moli 会编译成处理函数，Chrome 不会；OPFS 的 `createWritable()` 会读 `Object.prototype.start`；流的异步迭代会读 `Array.prototype[0]`。发现日期 20261228。
- 抛出的平台异常（`DOMException`）没有像 Chrome 那样调用 `Error.prototype.toString` 与 `name`、`message`；`console.context()` 返回的对象不转换参数。发现日期 20261228。

只作记录：

- Chrome 里子窗口的 `Temporal` 与父窗口是同一个对象；`Response('a').text()` 是普通任务完成；Blob 正文的 JSON 错误没有前缀和堆栈。
- 平台特性保留不删：`navigator.bluetooth`、`share`、`canShare` 与蓝牙接口在 Linux 版 Chrome 没有，Windows 版有。

## S398 WebSocket 改用 wreq 后的遗留

- 【位置】：`moli-fetch/src/wreq_transport/websocket.rs`、`moli-websocket/src/{headers,handshake}.rs`。
- 【负债类型】：
  - 不声明也不支持 `permessage-deflate`，`ws.extensions` 恒为空；Chrome 会声明。改用 wreq 之前就是这样。
  - `wss://` 经 HTTPS 代理并配置了客户端证书时，代理若索要证书，会收到目标站的证书：wreq 对代理与目标使用同一份 TLS 配置。网页请求早已如此，旧的 curl 版 WebSocket 不会。
- 【确认状态】：已确认。
- 【发现时间】：20270102。
- 【清理代价】：压缩为中（帧编解码加 RSV1、上下文保留与解压上限）；证书要 wreq 支持代理单独的 TLS 配置。
- 【下次跟进】：有网站依赖压缩扩展，或有人同时使用 HTTPS 代理与客户端证书时。

## moli-fetch 有 17 个旧测试失败，其中一处是真实缺陷

- 【位置】：`moli-fetch/src/error.rs::browser_network_error_text`；`moli-fetch/src/tests/` 的 `header_eof`（7 个）、`network_metadata_*`（5 个）、`header_bytes`、`cookie_store`、`web_bot_auth_*`、`tls_credentials`（2 个）。
- 【负债类型】：
  - 真实缺陷：网页请求的证书校验失败时，调试协议里的错误文字是 `net::ERR_CONNECTION_REFUSED`，应为 `net::ERR_CERT_AUTHORITY_INVALID`。wreq 把握手失败归为连接错误，`is_tls()` 不成立。网页脚本看到的结果不受影响。
  - 其余 16 个未逐个归因，怀疑是改用 wreq 后没有更新的断言。
- 【确认状态】：缺陷已确认；其余待确认。S398 改动前的代码上同样失败（Actions 53226819215）；日常单测任务不跑这个包，所以没有暴露。
- 【发现时间】：20270102。
- 【清理代价】：缺陷小；其余中。
- 【下次跟进】：下次改动 `moli-fetch` 时。

## S399 iframe 限制修复时留下的简化

- 【位置】：代码里均有 `shortcut` 注释。
  - `native_bridge/context_host/frame_navigation_access.rs`：跨站子框架未经用户点击跳走顶层页，没有拦截。
  - `native_bridge/context_host/security_policy.rs`：子框架脚本的 CSP 不检查重定向后的地址；`about:` 文档违规事件的 `documentURI` 是创建者来源。
  - `native_bridge/element/forms/submission.rs`：`form-action` 不检查重定向。
  - `native_bridge/context_host/navigation_initiator.rs`：两边都是不透明来源时视为同一来源。
  - `native_bridge/context_host/document_domain.rs`：`originAgentCluster` 的首次结果不跨弹窗共享。
  - `context_bootstrap/navigation_serialize.rs`：弹窗里删掉 `<meta>` 来源策略后会恢复。
  - `network_host/image.rs`：请求被宿主拦截后再放行，`fetch()` 与图片自己的来源策略丢失，只用文档策略。
- 【负债类型】：已知限制的捷径，结果比 Chrome 宽松。
- 【确认状态】：已确认。
- 【发现时间】：20270102。
- 【清理代价】：各自小到中。
- 【下次跟进】：有网站依赖对应行为时；差异清单见 `doc/references/IFRAME_PERMISSIONS_DIFF.md`。
