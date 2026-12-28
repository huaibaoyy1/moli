# Moli 项目级协作规则

## 全局项目状态声明（强制）

- 项目阶段：未上线（开发中）
- 兼容性策略：未上线时不写兼容分支，直接修正或删除错误逻辑；涉及外部感知、历史数据或通信契约的破坏性变更，仍须先停下确认。

## 官方上游同步（强制）

- 上游同步的长期入口是[官方上游同步手册](doc/references/UPSTREAM_SYNC.md)；当前快照、已迁移补丁、待处理差异和证据必须在该文档或其链接的机器证据中维护，不能只留在聊天记录里。
- 本项目的`main`工作区允许有未提交二开用于日常开发，但禁止在未固化基线的脏工作区直接pull、merge或rebase上游。实际同步前必须创建本地可恢复提交，或保存等价的完整patch/工作区快照；本地提交不等于发布，也不要求推送远端。
- 每次同步先记录：本地HEAD、工作区状态、官方仓库、目标tag/commit、共同祖先、上游提交数和路径差集；同步后记录本地集成commit、未接入/已接入/拒绝/阻塞状态及测试证据。
- 官方变更分为五类：`PORT-STUB-IMPLEMENTATION`（本地已有原型方法和绑定位置保持不变，只把当前空函数/占位callback补成官方对应实现）、`PORT-INTERNAL`（内部实现、生命周期、资源和性能）、`PORT-CORRECTNESS`（不改变公开合同的标准行为修复）、`DEFER`（需要依赖闭包、真实站点或大范围构建）、`REJECT-LOCAL-CONTRACT`（原型顺序、描述符、非法receiver、错误文本、已有Huaibao/指纹合同）。前两类优先核对，最后一类不得因追版本自动接入。
- 官方新增或修改“绑定在原型上的方法”时，不能因为安装位置属于原型就整段拒绝，也不能直接复制官方安装顺序：先判断是已有方法的内部实现更新，还是新增公开方法；前者定位本地声明/元数据、原型安装器、native callback/bridge、内部状态和测试后迁移实现，后者必须单独记录为公开API变更并同步当前手册、示例、更新记录和回归。
- 对本地已经存在但函数体为空、只返回占位值或只留TODO的原型方法，默认按`PORT-STUB-IMPLEMENTATION`处理：只补对应函数体、native callback、内部状态和必要测试，保留现有绑定位置、原型顺序、描述符、方法归属、receiver检查和错误合同。官方补丁中涉及安装器的部分必须拆掉，不得为了填空函数重排或重装原型。
- 非法receiver校验必须只有一个责任方：WebIDL生成声明明确启用`receiver`元数据时，由生成器在进入callback前完成品牌/receiver校验，callback不得再次抛同一非法调用错误；声明未启用`receiver`时，callback必须复用现有品牌检查并保持错误文本。native handle获取、参数转换和内部槽检查属于后续步骤，不能把它们误认为第二次receiver校验。
- 原型方法迁移的本地落点以当前源码结构为准，不以官方文件路径为准。迁移后必须复核原型顺序、描述符、方法归属、构造语义、合法/非法receiver、错误类型/文本、返回值和跨Realm行为；官方只改变函数体或资源生命周期时，只接内部逻辑，不带入其表面差异。
- 禁止整目录覆盖、直接接受`ours/theirs`后只看编译、把官方版本号当成已同步、把路径重叠数当成冲突数。已拆分文件必须按语义和调用链迁移，并保留本地owner、Realm、线程、错误处理和安全校验。
- 一次只接入一个逻辑批次；批次必须先核官方提交的依赖闭包，再改源码，再跑针对性回归。公开行为可能变化时，必须额外检查原型链、描述符、构造/receiver、返回值和错误合同；内部优化也必须有前后实测，不能凭commit标题宣称性能收益。
- 子代理只负责各自文件边界内的实现、静态检查和必要的最小编译确认；不要求子代理重复运行workspace级`cargo test`、浏览器oracle、Moli运行探针或最终验收。主线程合并各子域后统一运行一次quick/check、定向harness、浏览器oracle和最终证据收尾。
- 浏览器行为验收遵守[浏览器oracle规则](doc/references/BROWSER_ORACLE_POLICY.md)：被测Moli和Codex浏览器证据分开记录；Codex浏览器不可用时标记阻塞，不得回退本机Chrome。
- 上游同步只改内部实现且不改变用法时，仍须更新[ Moli更新记录](doc/references/MOLI_IMPROVEMENTS.md)，明确“使用手册无需改动”及未验证项；公开配置、扩展或ABI变化必须同时更新当前手册、示例和独立更新记录。
- 每次同步收尾必须更新`PLAN/EXECUTION_PLAN.md`对应阶段；未完成依赖、未验证行为或只迁移部分补丁时，状态保持“进行中”或“阻塞”，不得写成完整跟上游。

## Dev原生WebIDL日志规则

- 涉及浏览器差异排查时，优先使用开发版 exe 的日志，不改网页的 JS，也不在页面注入替换函数。参数、字段和查看工具见[对照手册](doc/references/CHROME_DIFF_HANDBOOK.md)与[配置说明](Huaibao/MOLI_CONFIGURATION.md)。
- 日志分三档：原生接口调用、JS 函数进出、指定脚本的每一步。V8 自带函数、WebAssembly、网络底层的内部过程不在日志里，不能宣称已覆盖。
- 日志含字符串内容，可能有 Cookie、令牌，不得提交或外发，用完删除。
- 日志代码只编译进开发版。正式包由 `build-core.yml` 检查，发现日志代码会直接失败；新增日志一律放在 `#[cfg(debug_assertions)]` 或 `step-trace` 特性里。
- 网页不得看到任何内部属性：内部数据用私有槽（`set_private_value`）或内部字段存放，不得用 `__moli…` 之类的公开属性，也不得按内部名字去读网页对象。改动后用 `scripts/chrome-diff` 的 `own-keys` 用例检查。`window.huaibao` 是有意公开的，不在此列。
- `MOLI_WEBIDL_TRACE`等环境变量只作开发测试备用入口；release必须通过编译期debug边界删除日志实现、文件writer、栈采集和环境读取。默认关闭不改变页面API、描述符、时序或返回值。
- 新版日志对照先锁JS/seed/profile SHA，再按`seq + Realm + source stack + operation + task`关联Moli与浏览器证据；调用栈是调用来源线索，不自动等于最终77槽生产根因。涉及Starbucks时同步更新`JS_LOG_PROVENANCE.md`、当前台账、证据和S阶段文档。

## 根据 trace 提取采集脚本（强制）

独立化只改变代码组织，不改变原采集语义；证据不足就标缺失，禁止自行补造。

1. 默认按“原样还原”处理。
   “生成独立脚本”“提取采集项”只授权拆分、封装和汇总，不授权重新设计采集场景。

2. 写代码前必须逐项核对原始记录。
   核对画布尺寸、上下文选项、shader全文、数组内容及长度、参数类型、调用顺序、对象归属、返回类型和结果编码。
   必须正确解码转义并读取完整字段，不能未经核对就宣称内容缺失或截断。

3. 禁止改变影响结果的输入和处理。
   不得替换字体、文本、坐标、颜色、顶点、shader版本、上下文配置、音频参数或测试正文。
   不得擅自修正原算法、增删调用、增加诊断调用，或替换为代表场景和微基准。
   数组长度、零值尾部、浮点精度、Base64编码范围和返回类型均属于原合同，必须保留。

4. 缺失输入不得猜测。
   Object{}、Float32Array{}、function等摘要不能推导出对象内容、数组元素或回调正文。
   关键输入缺失时，对应项返回 missing-original-input。
   已知部分可以单独保留，但必须标为部分还原，不能生成缺失阶段的替代结果。
   日志未记录某段普通JS，不代表原脚本没有执行它。

5. 证据冲突必须明确标出。
   trace、原JS和用户补充内容不一致时，记录双方原值及来源，不静默改写或择一冒充一致。
   关键冲突未解决，不得标记为原样还原完成。

6. 每类采集使用独立 collectXxx()。
   函数直接调用已确认的API，返回该项数据；末尾显式汇总到 result.xxx。
   不在运行脚本中内嵌日志、历史返回值或比较基线。
   资源清理应在结果取得后执行，不得影响采集过程。

7. 单独维护输入对应表。
   记录：采集函数 → 原文件及seq范围 → 输入来源 → 已确认内容 → 缺失或冲突。
   来源明确区分：trace直接确认、原JS确认、用户补充、未知。
   不得把推测写成已确认事实。

8. 验收首先检查输入一致性。
   对照原证据检查参数、调用顺序、初始化状态及输出处理，不能只检查“能运行”。
   语法检查、模拟上下文自检、真实浏览器运行分别记录。
   缺失、冲突或未验证项必须逐项列出；函数数量齐全、语法通过不能证明完整还原。

## JS日志溯源与跨会话记录（强制）

- 涉及Starbucks、lopsarr/lopsarr1、VM生产来源、指纹配对或相应差异调查时，先读[追踪方法与交接入口](doc/references/JS_LOG_PROVENANCE.md)，再读其链接的当前台账、S151计划及域进度，从最新断点继续。
- 新证据、被否定假设、用户纠正和更有效的定位方法必须在当次调查中按该文档同步落盘；新JS先核SHA并重建映射，不沿用旧编号或VM地址，不把来源确认当作根因/修补已确认。
- 本节只作长期入口；方法、效率记录和适用边界维护在上述文档，逐项结论维护在其当前台账，避免依赖旧对话才能恢复工作。

## 鼠标轨迹个人校准（长期入口）

- 排查与真 Chrome 的行为差异、对照 trace 时，先读[对照手册](doc/references/CHROME_DIFF_HANDBOOK.md)：先找第一处不同，用 `huaibao.webidl` 原生 hook 顶替实现，确认是缺陷后写入 `PLAN/DEBT.md` 的待修复清单，不直接改 Rust。不得改写网页 JS 或替换网页函数来采集数据。
- 涉及鼠标轨迹录制、拟合 profile/session、回放库、`perform` 或判别评估时，先读[任务入口](PLAN/S-mouse-trajectory-calibration.md)的“接手必读”，按其标准流程与用户已定决策继续；当前用法见[`HUAIBAO_INPUT.md`个人校准](Huaibao/HUAIBAO_INPUT.md#input-personal-profile)。
- 录制文件与生成的 profile/session/回放库是用户个人行为数据，只放被忽略的`doc/evidence/mouse-calibration/`，不得提交或放入`Huaibao/`。
- 现状、数据取舍和待办维护在该入口文档，不写进本文件。

## 浏览器验收环境（强制）

- 只要任务需要启动、连接、导航、执行脚本、读取 DOM/WebIDL、采集截图或
  做浏览器行为对照，必须使用 Codex 自带的浏览器能力。
- 禁止启动或连接用户本机安装的 Chrome、Chromium、Edge、ChromeDriver、
  本机 CDP 端口，也禁止让 Playwright/Puppeteer/Selenium 自动发现并启动本机
  浏览器。
- Codex 浏览器不可用时，相关阶段必须标记为“阻塞”；不得为了让测试继续而
  静默回退到本机浏览器。
- Moli 自己编译出的 `moli.exe` 是被测对象，不属于浏览器 oracle；验收报告
  必须分别记录“被测 Moli”和“Codex 浏览器 oracle”。
- 每份浏览器证据必须记录 Codex 浏览器的版本/标识、采集时间、Realm、探针
  内容摘要和产物路径。不能只写“Chrome 通过”。
- `D:\node-22.20.0\v8-browser-runtime\tools` 中由本机 Chrome 生成的快照、
  旧报告和旧数字只能作为历史静态基线或差集线索，不能作为当前最终验收
  oracle；重新验收必须使用 Codex 浏览器重新采集。
- 详见 [`doc/references/BROWSER_ORACLE_POLICY.md`](doc/references/BROWSER_ORACLE_POLICY.md)。

## 构建与验证

日常 Windows 二次开发默认运行 `build-windows.bat quick all`，同时生成 `target/quick-dev/moli.exe` 和 `target/quick-dev/huaibao.dll`。Node SDK 一键构建使用 `build-node-windows.bat quick`。`cargo check` 只用于独立 crate 类型错误定位或只需要类型检查证据的场景。发布前运行 `build-windows.bat release`。

不因每次改动自动运行工作区级格式化、Clippy 或 nextest；只有用户明确要求、
阶段验收列为门槛或提交前检查时才运行。

- 日常构建固定使用既有入口及feature图；小范围验证优先复用已构建Core/EXE或直接包含生产模块的小harness，禁止为少量断言默认重编整个renderer测试依赖图。`cargo test`会强制unwind，不能因为同名profile就宣称复用生产abort缓存；必要完整测试须沿用相同VS开发环境，并在计划记录额外磁盘与编译成本。
- 上游小批次默认验证顺序是`cargo check`或`build-windows.bat quick`，然后由主线程按阶段门槛决定是否运行定向测试/运行探针。执行阶段遇到错误时，优先让quick/check暴露源码和类型问题；完整`cargo test`或`--no-run`若会重编整个renderer、占用大量内存或重复已有验证，子代理不得自行启动，必须记录为主线程后置门槛。
- 新增或修改标准API时，开发验证固定分层：先做受影响crate的`cargo check`或最小quick构建，再运行新增API的定向Rust/API测试，随后运行对应的定向WPT case；只有阶段收尾、上游批次验收或发布前才运行完整renderer/WPT回归。`cargo check`只证明类型和编译，不证明页面行为；定向测试和WPT必须实际执行页面脚本后才能记录行为结论。
- 测试默认范围固定为包级而非workspace级：日常使用`cargo test -p <package> --profile quick-dev`，不直接在workspace根目录运行无筛选的`cargo test`；workspace全量测试只作为阶段门槛。`moli-renderer-v8`默认测试保持`renderer-heavy-tests`关闭，网络/生命周期/事件使用各自feature，新API测试使用`renderer-api-tests`，不要把单个新增API塞进重型总测试根。
- 测试名称过滤只限制运行的case，不缩小Rust测试目标的编译图；需要降低编译成本必须使用feature门控、独立target或独立测试crate。`cargo check --tests`只做测试目标类型检查，不执行断言；`cargo test`才记录运行结果。
- 定向Rust/API测试必须覆盖与本次改动相关的最小合同：合法实例、非法receiver、原型/descriptor、返回值和错误；涉及Realm、Promise、Worker、DOM时补对应生命周期分支。只通过纯函数unit test不能宣称Web API完成。
- 测试可以复用与当前源码、feature和构建profile匹配的Moli/Core产物；复用时记录产物路径和源码/构建哈希。Rust源码、feature、生成声明或构建环境变化后不得继续使用旧产物结果；只改测试脚本时可以复用未变化的产物。
- 每个定向测试阶段证据必须记录：准确命令、package/target、feature列表、case过滤器、产物哈希、exit code、运行结果和未覆盖项。完整renderer/WPT测试若因成本未执行，保持“未验证”，不能用`cargo check`替代。
- WPT是Moli运行时对Web平台断言的合规回归，不等于“内部实现与Chrome一模一样”，也不能替代Codex浏览器oracle。WPT通过后仍需按浏览器oracle规则分别记录Moli和Codex浏览器证据；WPT失败先归因到Moli行为、fixture或测试环境，不得用静态Chrome快照覆盖。
- WPT开发命令只选择相关case：`cargo test -p moli-core --test wpt_compat --profile quick-dev --features "devtools-protocol test-support wpt-extensions" <case_filter> -- --exact`；运行前必须有当前源码对应的Moli quick产物，能复用匹配产物时不重复构建。renderer默认`cargo test -p moli-renderer-v8`保持重型feature关闭，完整测试必须显式加`renderer-heavy-tests`。
- 定向WPT按API域登记在`moli-core/tests/wpt_compat.rs`和`moli-wpt-compat/fixtures/wpt/manifest.toml`的已有case或新增case中；新增标准API没有对应WPT断言时，必须补一个最小case或记录为未覆盖，不能只靠Rust unit test宣称浏览器行为通过。
- 构建脚本不得用`PROFILE`等Cargo定义变量作自己的临时变量；`build.rs`不得用`rerun-if-env-changed`监听Cargo提供的`PROFILE/CARGO_CFG_*/CARGO_FEATURE_*`。保留实际外部编译环境变化及release校验，不能屏蔽`VCINSTALLDIR`等变化来伪造命中。缓存清理先核对清单和当前构建，不自动执行`cargo clean`或删除哈希目录。

## 接口、配置与类型注释（强制）

- 后续新增或修改函数、接口、配置字段和导出类型时，必须同次补齐其真实语义注释；中文按语言规范书写（JS/TS使用JSDoc，Rust使用rustdoc，C++保持英文）。公开成员逐字段/逐方法说明，不能只写一个类型总说明或把字段名翻译一遍。
- Node SDK唯一声明源为`bindings/node/index.d.ts`，不存在另建`index.ts`维护一份声明的做法。注释必须覆盖嵌套对象成员、联合/互斥分支、回调、返回对象、开发诊断和所有公开导出；只有类型完整、没有成员注释不算完成。
- 配置注明类型、合法值/范围/单位、默认值、缺省/空对象/null差异、相对路径基准、优先级/互斥、生效时机及Page/iframe/Worker范围；行为变化还要注明是否改变真实计算、网络或内存分配，不能把配置输出等同于无开销。
- 方法JSDoc写清功能、每个参数、返回值、同步错误与Promise拒绝、状态副作用及调用顺序。订阅还须注明回调返回false/true/void的含义、并发/串行、stop是否幂等/取消业务、关闭/reset后旧对象是否失效。错误或能力未验证时明确标记，不依据旧注释猜测默认值。
- 声明注释须与JS包装和Rust解析/消费点、当前手册一致；发现旧默认或作用域错误时一起纠正。只补注释不得悄悄扩大/收紧公开类型或改运行逻辑；若确需改契约，另按破坏性变更规则处理。
- 打包quick/release类型必须从同一声明源生成，保留构建标记并验证release删除dev诊断；不直接维护生成目录的第二份文档。纯注释变更检查声明AST等价，接口变更则检查预期类型差异；二者都须核对公开成员JSDoc、打包裁剪及已有文档检查；纯注释不默认重编Rust/Core/addon。

## GitHub构建源码与忽略规则（强制）

- 对外手册和可复用示例的唯一发布清单是`Huaibao/PUBLIC_FILES.json`。新增、移动或删除手册/示例时，同步该清单、`.gitignore`精确放行、文档打包器和源码输入检查；不得整目录放开旧二进制、站点数据、私有profile或临时采集。
- 交给其他AI时以`Huaibao/AI_QUICKSTART.md`和`Huaibao/README.md`为入口；SDK附带同一套源手册，页面/宿主与dev/release边界必须保留。文档-only补包复用已成功Actions的三平台SDK，核对原生源码无变更且Core/addon摘要不变，不因手册更新重复编译Core。

- 三平台自动构建入口是`.github/workflows/build-core.yml`，目标保持Windows x64、Linux x64、Linux arm64的Core动态库与`huaibao.node`，不恢复官方EXE构建工作流；全平台构建由其中的`windows-dev`任务另外产出同提交的开发版`moli.exe`与`huaibao.dll`；删除旧workflows也必须随提交生效。
- `bindings/node/`源码和本仓库构建脚本是构建输入，必须纳入提交；不得使用`/bindings`整目录忽略或固定旧文件白名单漏掉新增模块。只忽略绑定的build/release、依赖和编译产物；站点数据/私有profile/临时诊断继续忽略，不能为编译批量放开它们。
- 新增/移动构建输入时，同步`.github/scripts/check-core-inputs.mjs`、打包器和工作流；CI在编译前检查必需源码，本地提交前用`--tracked`核对缺失/忽略/未跟踪输入。
- 修改ignore后检查源码正例、产物/隐私目录反例；说明“取消忽略不等于已经提交或推送”。未获得明确指令不代为git add/commit/push，未实际跑GitHub Actions不得声称远端三平台已构建通过。

## 使用手册与更新记录（强制分开）

所有使用手册及配套示例统一放在根目录 [`Huaibao/`](Huaibao/README.md)。

用户可直接运行的示例脚本、PageOptions JSON 和示例专用的 profile、本地响应文件及 HTML 测试页统一放在 [`Huaibao/examples/`](Huaibao/examples/README.md) 或对应的 `Huaibao/` 分册下。通用实现和回归工具从原目录引用这套示例资产。

| 范围 | 当前使用手册 | 独立更新记录 |
| --- | --- | --- |
| Moli库加载、Page/CDP/DLL创建配置、指纹和可选功能 | [MOLI_CONFIGURATION.md](Huaibao/MOLI_CONFIGURATION.md) | [MOLI_IMPROVEMENTS.md](doc/references/MOLI_IMPROVEMENTS.md) |
| Huaibao方法、参数、返回值、Realm与运行控制 | [HUAIBAO_CONTROLS.md](Huaibao/HUAIBAO_CONTROLS.md)及其分册 | [HUAIBAO_UPDATES.md](doc/references/HUAIBAO_UPDATES.md) |

- 涉及配置或扩展时，先读对应当前使用手册和独立更新记录，从已有章节继续维护。四个路径是跨会话固定入口，不为每次任务另建一份“最新使用说明”。
- 使用手册只描述当前用法；新增、修改或删除公开配置/扩展时，在同次改动中更新字段/方法、类型与合法值、默认/省略/null行为、生效时机、Page/iframe/Worker作用域、返回值、错误、能力及构建/产物边界。删除旧用法，不把旧新版本教程堆叠在当前章节。
- 用法变更必须附可直接使用的例子。CDP/DLL共用的PageOptions给出同一份配置，不要求调用者删除字段或转换profile；注明baseDir、依赖、初始化和关闭顺序。canvasBackend等可选能力要说明显式选择、缺省随机、继承、未编入时错误及构建排除；固定配置示例同步维护[示例JSON](Huaibao/examples/MOLI_PAGE_OPTIONS.json)。
- 每次新增、修改或移除公开接口、配置、CLI 参数或调试能力，逐项同步总索引、配置手册、对应分册、所有受影响的示例和独立更新记录。示例必须是随仓库交付的可执行文件，或能从当前手册提取并由注明的运行器直接执行的完整代码块。每例写清工作目录、启动命令、运行时及产物依赖、需替换的值、预期输出、失败示例与清理顺序。引用的配置、脚本和本地测试资源必须存在。新增文件或方法须从 [示例总索引](Huaibao/examples/README.md) 找得到。
- 新增、修改或移除 `fingerprint.profile` 内层消费点时，同次维护 [Page 指纹字段清单](Huaibao/PAGE_FINGERPRINT.md#新增字段时怎么维护)、合成示例与更新记录。逐项核对原生消费点、字段路径、类型和缺省值、动态键、cap/mode 及 Realm 作用域。收尾运行 `node scripts/huaibao-docs-check.mjs` 检查字面量读取与示例，变量键及作用域逐项核对，JSON 解析与 API 读回分开验收。
- 页面示例默认用开发版 EXE 打开真实本地测试 URL，再执行页面脚本。保留可直接传给 DLL `page.evaluate()` 的公共页面脚本。仅宿主 SDK 可调用的方法另列入口和依赖。CLI 无对应参数的 PageOptions 字段需标出宿主配置位置和迁移步骤。
- 文档验收逐项检查配置分支、入口链接、锚点、命令、示例文件、目录和资源路径。跑受影响的可自检示例，参数或共享运行入口变更时复验所有受影响示例。按实际结果记录静态检查与运行验收，既有匹配产物可直接复用，缺少依赖、产物或必要外部环境时标明未执行和原因。
- 嵌套配置必须按实际解析结构递归说明，不能只列顶层字段或只给一份大JSON。对象逐层列子字段；对象数组列每个元素结构；类型联合、互斥与条件依赖逐一举合法分支，并说明非法组合、默认/省略/null、路径基准、优先级及副作用。resources.local[].body/file等分支须各有可复制例子，再给常用组合和冲突后的预期结果；该要求同样适用于Huaibao方法的嵌套参数。
- 嵌套配置的完成门槛是按实际解析器/类型声明逐字段、逐分支核对说明和例子，而不是JSON语法正确或顶层字段齐全。类型联合每种输入、互斥两边、数组元素子字段必须有对应例子或指向完整分册的精确入口；动态map须说明键值和支持边界，不能把任意字段当已实现。固定例子注明依赖/哪些值要替换、匹配或不匹配时的结果；漏子字段、漏合法分支或规则冲突未说明，不得标记文档完成。
- 更新记录单独按日期/阶段续写：问题与原因、旧行为和新行为、影响范围、调用方迁移/破坏性变化、对应使用章节、实际验证及未验证项。Moli修复/性能维护记MOLI_IMPROVEMENTS；Huaibao扩展变更记HUAIBAO_UPDATES。两者同时受影响时分别记各自部分并互链，不复制整份历史或报告。
- 使用手册不追加更新流水；更新记录不代替当前教程。专项报告与证据继续放doc/reports和doc/evidence，只作历史分析/验收依据。纯内部修复若不改用法，在更新记录说明“使用手册无需改动”及原因，不为留痕污染手册。
- 同步检查实际解析器、类型声明、包装器、示例与调用方；参数默认值以当前代码及证据为准，不能从旧注释或旧报告猜测。配置/接口变更未同步使用章节、示例和独立更新条目，不得标为完成。
- 更新记录区分已验收、进行中及阻塞，链接实际证据并与PLAN同步；构建成功不能代替行为验收，本地fixture不能代替真实站点，旧release或关闭feature的产物不能因手册更新就宣称支持新能力。只改文档时优先用现有产物验证可运行示例，明确构建与实际执行的范围。
- 固定入口保持简明；手册、日志变大时按职责拆分并从固定入口链接。AGENTS只维护这些入口和同步约束，完整参数、示例及历史不堆在规则文件中。

## 原生实现与 huaibao 扩展入口（强制）

- 项目新增的非标准公开方法统一挂在 `huaibao` 对象下面，可按职责使用其子对象；不得再散落到全局对象、标准 Web API 实例或原型上。标准 Web API 的补齐仍安装在规范规定的位置，不迁移到 `huaibao`。此规则适用于后续所有新增扩展方法。
- 定时器暂停/恢复、虚拟时间推进、输入事件时间和请求截获/回填等能力必须在 Rust/V8 原生运行时及调度、网络层实现。页面 JS 和 Node/其他语言包装只负责调用、参数传递和结果/事件交付；不得通过注入 JS、替换构造器、覆盖标准方法或原型、代理包装等方式模拟核心能力。
- `huaibao` 是公开调用入口，不能成为暴露原始 V8/DOM 指针或内部可变状态的通道；保持现有 owner、Realm 和线程归属约束。release 外部语言调用不得依赖 CDP 或 dev 调试模块。
- 改动必须保留标准 API 的原型链、属性描述符、方法归属、返回值类型及构造语义。可构造与不可构造、实例方法与静态方法、合法与非法 receiver，均按各 API 的规范分别处理，禁止统一套用 `Illegal invocation` 检查。
- 工厂方法创建的对象必须带有正确的原生类型、内部槽和所属 Realm，使其合法实例方法可正常调用。例如 `createLinearGradient()` 返回的 `CanvasGradient` 必须能够调用 `addColorStop()`；不得因新增控制功能把合法实例误判为非法调用。
- 非法 receiver 应保留该 API 应有的错误；通过 `call/apply` 显式传入合法 receiver 的行为也应保持。原型对象自身是否可作 receiver 按对应 API 判断，不能假定所有原型直接调用都应报错。跨 Realm 的合法调用不能仅因所属全局对象不同被拒绝。
- 修改共享安装器、原生回调或 receiver 校验前，先追踪全部调用方及工厂对象创建路径，从内部槽/类型识别等根因修复；禁止用 JS 特判、排除名单或放宽全部校验掩盖问题。
- 实施验收必须覆盖合法实例、工厂创建对象、合法与非法 receiver、构造行为、原型/描述符、返回值类型及涉及的跨 Realm 调用；区分被测 Moli 与 Codex 浏览器 oracle 的证据。文档规则写入不代表上述实现或验收已经完成。
- 标准属性归属必须与接口及继承链一致：私有状态不能因包装过程变成公开实例自有属性。原型安装与实例包装须共用完整声明元数据；不得靠过滤 `Object.keys`、设成不可枚举或事后删除属性伪装一致。验收同时检查自有键、属性实际所属原型层及描述符；保留 `isTrusted` 等规范要求的实例属性。
- 自定义 trusted 事件是 `huaibao` 下的独立扩展：创建与派发均调用内部能力，扩展派发默认 `isTrusted=true`。不得为此更改标准 `dispatchEvent()` 的实现或行为，也不得把普通脚本事件统一改为 trusted；标准入口与扩展入口的回归分别验收。
