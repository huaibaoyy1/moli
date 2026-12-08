# 执行计划历史记录

原始阶段内容完整保留；当前阶段入口见 [执行计划](EXECUTION_PLAN.md)。

## S120 Browser/Page分组实测（20261015）
- 【阶段】：S120-browser-page-groups
- 【阶段目标】：按相同release输入测1×1、1×4、2×4、4×1、8×1，比较4/8页的增长、速度、CPU及活跃/关闭内存；不修改Core共享模型。
- 【前置依赖】：S106已验收，新包/输入可核对，无竞争构建。
- 【是否可并行】：必须串行，dev计数后各组独立release进程，失败可重试。
- 【当前状态】：已验收
- 【证据】：9组49页0失败；1×4/2×4活跃RSS中位数201/326MiB，同页数4×1/8×1为209/335；建页导航共享队列慢约2.6/2.7倍；详见BROWSER_PAGE_GROUPS_20261015.json及报告。
- 【覆盖进度】：100%
- 【超时时间】：30分钟；每子进程180秒。
- 【步数上限】：65
- 【涉及文件】：精确文件清单见PLAN/S-browser-page-groups.md。
- 【所属子代理】：主线程
- 【是否主线程完成】：是
执行路径：S106 -> 源码边界 -> dev计数 -> 五组release串行 -> 速度/CPU/内存增长 -> 报告验收。
用户干预：追加2Browser×4Page共8Page，与8Browser×1Page比较；不把绑定Browser句柄等同Core Browser实例。

S120状态变更：已完成，覆盖100%；相同输入/最终release、CPU速度内存全部记录，无SDK/Core改动；真正底层Core Browser复用未实施。

S120状态变更：已验收，覆盖100%；相同输入/最终release、CPU速度内存全部记录，无SDK/Core改动；真正底层Core Browser复用未实施。
# S124 Huaibao运行控制方案核对（20261015）
- 【阶段】：S124-huaibao-control-design
- 【阶段目标】：核对timer暂停/恢复、虚拟时间、快速输入、请求接管回填；区分只取请求后关闭与保留Page回填，明确无layout命中限制；补鼠标事件字段/原生创建路径、实例属性归属及几何复用成本审计；普通位移不无条件重排，后续修复共享元数据及错误测试预期；将原生实现、huaibao统一入口及标准API语义保护写入根AGENTS.md；仅方案，实施等待用户明确指令。
- 【前置依赖】：用户要求先理解和核对；已确认推进途中执行到期任务、Node支持回填响应。
- 【是否可并行】：只读定位可并行，合同收敛必须串行；本轮主线程处理。
- 【当前状态】：进行中
- 【证据】：PLAN/S-huaibao-control.md；已定位Node和Rust普通命令串行等待风险、Core子资源回填命令、Window/Worker实时timer及DOM时间helper；根AGENTS.md已加入原生实现与huaibao扩展入口强制规则；新增Page时钟/Date桥接、timer、输入、请求通道落地草案及验收顺序，当前Rust PlatformImpl没有直接的Date取时回调；未实施、未构建。
- 【覆盖进度】：85%；Page/iframe/专用Worker一起推进已确认，300ms周期恢复规则仍在解释核对，调度边界待定。
- 【超时时间】：本轮30分钟；后续实施另定。
- 【步数上限】：40。
- 【涉及文件】：AGENTS.md、PLAN/EXECUTION_PLAN.md、PLAN/S-huaibao-control.md、PLAN/ERRORS.md。
- 【所属子代理】：主线程
- 【是否主线程完成】：是
执行路径：需求确认 -> 源码边界 -> 合同定稿 -> 用户明确实施 -> 时钟/请求控制实现 -> 绑定回归 -> quick/release验收。当前停在方案核对；实现未开始。

# S125 API实例归属与trusted事件实施（20261015）
- 【阶段】：S125-api-ownership
- 【阶段目标】：修复事件及Performance等对象重复实例属性，扩展审计其他创建路径；提供huaibao独立原生trusted事件接口，标准dispatchEvent保持原实现及行为。
- 【前置依赖】：S124已定位根因；用户本轮明确实施，前述独立域子代理授权有效。
- 【是否可并行】：事件/Performance/主线程文件独占可并行；构建验收串行，失败可重试。
- 【当前状态】：阻塞
- 【证据】：quick/release完整构建均exit0，两版124项盘点（117项可创建，7项旧有不可用状态另列）、11合同、无新增不可用工厂及extraOwnProperties=[]全部通过；Node两版各73/0；最终报告doc/reports/API_OWNERSHIP_20261015.md。核心子项已验收，不能把Popup oracle未完成写成整个S125全部完成。
- 【覆盖进度】：99%（核心实现及所有可执行验收完成；剩余1%为Codex环境不保留popup导致完整双端导航对照阻塞）。
- 【超时时间】：主线程180分钟；子域60分钟。
- 【步数上限】：主线程220；子域100。
- 【涉及文件】：PLAN/S-api-ownership.md精确文件租约清单及后续明确登记的追加文件。
- 【所属子代理】：主线程、agent-document-events-1、agent-performance-rtc-1。
- 【是否主线程完成】：否
执行路径：范围/oracle -> 三域并行 -> 并集及调用方 -> quick -> 回归/oracle -> release核对 -> 报告。S124其他控制功能仍处方案阶段。

### S125-PopupOracle 独立验证子项
- 【阶段】：S125-PopupOracle
- 【阶段目标】：Codex浏览器真实popup load/popstate/script dispatch对照；不以普通Window样本冒充popup导航验收。
- 【前置依赖】：popup原生工厂修复、最终quick/release新Core及支持popup的Codex oracle；前两项已完成，最后一项不可用。
- 【是否可并行】：与其他对象回归可并行，不能回退用户本机浏览器。
- 【当前状态】：阻塞
- 【证据】：doc/evidence/API_OWNERSHIP_20261015_POPUP_ENVIRONMENT.json；Codex Chrome155 userGesture=true open(blob)返回closed=true、about:blank、无opener，未保留真实popup。
- 【覆盖进度】：95%（源码及Moli两版popup load/scriptDispatch/popstate/close已通过，独立browser-popup对照未完成）。
- 【超时时间】：当前诊断20分钟；恢复后单探针25秒。
- 【步数上限】：20。
- 【涉及文件】：PLAN/S-popup-ownership.md、scripts/popup-ownership-probe.js、对应POPUP_ORACLE/ENVIRONMENT.json。
- 【所属子代理】：主线程、agent-document-events-1。
- 【是否主线程完成】：否
恢复条件：可保留popup的Codex浏览器能力。其他API与Moli popup实测继续，不把unsupported计作通过。


### S125-Core 核心实现独立子项
- 【阶段】：S125-Core
- 【阶段目标】：验收独立huaibao原生事件入口、已确认实例归属修复、quick/release真实合同及Node绑定调用。
- 【前置依赖】：各源码域冻结、Codex155普通Realm合同、Q5与release完整构建完成。
- 【是否可并行】：必须串行；构建/运行失败修复后重试。
- 【当前状态】：已验收
- 【证据】：QUICK/RELEASE.json均11合同零失败，124项完整、extraOwn=[]、新增不可用工厂0；Node两版各73/0，构建exit0。详见doc/reports/API_OWNERSHIP_20261015.md与PLAN/S-api-ownership-core.md。
- 【覆盖进度】：100%
- 【超时时间】：60分钟。
- 【步数上限】：60。
- 【涉及文件】：PLAN/S-api-ownership-core.md完整具体清单。
- 【所属子代理】：主线程整合。
- 【是否主线程完成】：是。
执行路径：冻结 -> quick -> 合同/Node -> release -> 同合同/Node -> 报告 -> 验收。完整Popup oracle另项阻塞。


S125-Core状态记录：已完成100%及证据落笔后，root对两版合同、完整盘点、DLL哈希、Node73/0和错误模式自检验收通过；S125整体仅Popup完整浏览器oracle阻塞，保持99%。

# S126 Huaibao运行控制实施（20261016）
- 【阶段】：S126-huaibao-extensions
- 【阶段目标】：原生timer控制、Page/iframe/专用Worker虚拟时钟与期限推进、快速鼠标轨迹、Rust发送前请求接管及Node字节回填；修复console顺序/描述符，memory共享真实used/total并按profile配置固定可见上限，保持标准API保护规则。
- 【前置依赖】：S125-Core已验收；用户本轮明确开始，并确认暂停保留剩余延迟且不补跑。
- 【是否可并行】：clock/timers、network/Node、主线程原生输入工厂独占并行；轨迹整合依赖clock，构建/验收串行，失败修复重试。
- 【当前状态】：已验收
- 【证据】：quick/release两版网络各20类、clock各17/0、console默认/profile/iframe/隔离、输入300+300/50timer、Node各75/0、124实例/11合同均零失败；async quick62/0、release54/0，Rust21/0+6/0+2/0，真实release ABI边界4/0，默认双包与哈希同步通过。FINAL.json自动核验、域交集/代码行数及14错误模式自查均通过。
- 【构建及运行记录】：Q8 quick 5m及release 15m40s完整exit0，仅release Core DLL；报告doc/reports/HUAIBAO_CONTROLS_20261016.md，原始证据doc/evidence/，FINAL.json为最终索引。三层计划及子域同步100%已验收；旧S124/S125独立未验收范围保持。
- 【覆盖进度】：100%
- 【超时时间】：整体240分钟；clock子域120分钟；network子域因同Page并发完成链实际阻塞延长至150分钟，达到上限交接断点。
- 【步数上限】：主线程260，两个子域各240。
- 【涉及文件】：PLAN/S-huaibao-extensions.md逐文件清单，新增caller必须先登记。
- 【所属子代理】：主线程、agent-page-clock、agent-network-interception。
- 【是否主线程完成】：否。
执行路径：合同 -> clock/timers与network/Node及输入工厂并行 -> 轨迹接clock -> 命名空间/绑定 -> quick -> 真实回归/形状保护 -> release -> 文档验收。


S126用户干预20261016：追加console截图差异核查与修复，独立主线程console子项；原clock/network实施不停止。精确追加文件及依赖见S-huaibao-extensions.md，先console oracle后源码修复/标准调用回归；不将namespace合法own误删。整体目标增加console标准命名空间成员/描述符及Window/Worker一致性，覆盖进度仍5%。

S126用户干预20261016（Q6后）：明确选择jsHeapSizeLimit按指纹配置固定浏览器上限；used/total继续真实分配变化。console/memory与300点输入Q6真实合同已零失败；接此profile字段后重跑。网络Q6首个请求等待Promise超时，本域继续定位，未验收；总体进行中72%。

# S127 dev 导航与长期文档（20261016）
- 【阶段】：S127-dev-navigation
- 【阶段目标】：两份长期文档及同步更新规则；修复dev EXE经代理导航Starbucks/TI空白且无Network事件。
- 【前置依赖】：S126已验收，用户明确实施，9223已核实为Moli被测进程。
- 【是否可并行】：文档/导航诊断独立可并行；修复、quick、回归、验收串行，失败可重试。
- 【当前状态】：已验收
- 【证据】：quick exit0，最终导航12/0、两真实站点重连/实际内容/子资源、资源14组、Node75/0、owner单元9/0及默认dev包均通过；源码域无并发交集，行数/文档/哈希核对通过，索引DEV_NAVIGATION_20261016_FINAL.json。
- 【覆盖进度】：100%
- 【超时时间】：120分钟；文档域30分钟。
- 【步数上限】：主线程180，文档60。
- 【涉及文件】：PLAN/S-dev-navigation.md精确租约清单。
- 【所属子代理】：主线程、agent-maintenance-docs、agent-network-interception。
- 【是否主线程完成】：否。
执行路径：范围 -> 文档与诊断并行 -> 根因修复 -> quick -> 真实站点/本地回归 -> 文档与证据 -> 验收。

S127进度20261016：文档子项已验收100%（28链接/12示例，五文件租约已归还）；主线仍进行中，整体48%。两站直接Page连接可200/提交，原9223协议actor仍不响应，继续定位初始化/附加/输出等待链；不预设网络发送层根因。
S127进度20261016：两站同代理证据补充，TI断连15秒稳定复现；导航专属精确目标owner实现已交付，源码独占交集为空，quick构建进行中。整体75%，修后实测尚未完成。
S127进度20261016：quick exit0，导航11/0、真实代理两站重连/文档/子资源通过、资源14组及Node75/0通过，95%。独立owner单元第一次feature不一致失败，按devtools实际feature重跑；不把未运行单元计作通过。
S127独立单元重试：源码编译后LNK1108，C盘0.10GiB，已记录并把本次测试TEMP/TMP设到D盘构建目录重试；运行验证及新dev EXE已通过，整体95%，未提前计单元成功。

S127最终：已完成100%及证据落笔后，主线程核对源码域、行数、30链接/12示例、实际新EXE与dev Core/包装哈希，导航12/0、真实站点两组、资源14组、Node75/0、owner9/0及默认包通过，已验收100%。精确Codex调试断连对照不支持、原UI命令未录包、全量业务/画面/其他平台未验的边界保留；release未重编。测试标签/进程已关闭，9223空闲。两域闲置，见S-dev-navigation.md与FINAL.json。

# S128 构建缓存盘点与复用核查（20261016）
- 【阶段】：S128-build-cache
- 【阶段目标】：盘点缓存与失效原因，修正BAT及四guard错误环境监听，以小fixture验证缓存及release隔离；不删除大缓存或改变产品编译策略。
- 【前置依赖】：S127已验收，当前无其他构建；静态盘点先于缓存检查。
- 【是否可并行】：盘点只读可并行，缓存检查/回写必须串行，主线程完成。
- 【当前状态】：已验收
- 【证据】：14目录33.383/29.684GiB；保护检查539 Fresh后因PROFILE/VCINSTALLDIR Dirty停止，未完成重型构建；修前4失败、修后构建合同21/0，产品SHA不变，详见BUILD_CACHE_20261016.json。
- 【覆盖进度】：100%
- 【超时时间】：30分钟；单检查45秒，任何重编即停止。
- 【步数上限】：80。
- 【涉及文件】：PLAN/S-build-cache.md精确清单。
- 【所属子代理】：主线程。
- 【是否主线程完成】：是。
执行路径：身份/进程 -> 并行只读盘点与指纹 -> 固定入口检查 -> 维护记录/规则 -> 验收。
S128目标调整：保护检查已确认PROFILE/VCINSTALLDIR变化的真实Dirty，检查已停止；追加四生产guard、BAT及既有build-profile测试清单见S-build-cache.md，修PROFILE变量和错误Cargo环境监听，保留release保护及第三方编译环境检查。用实际guard小fixture验收，不触发重型全工程构建；当前65%。

S128最终：已完成100%及证据落笔后，21合同/实际Cargo缓存与发布隔离、源码行数/链接/产品SHA复核合格，已验收100%。构建图/VS环境/小验证成本规则已更新，ERRORS记录S127重型测试成本复发。14大缓存未删除、修后全工程热构建未验证，未宣称空间回收或全部Fresh；详见S-build-cache.md与BUILD_CACHE_20261016.json。

# S129 bundled DevTools 前端导航（20261016）
- 【阶段】：S129-devtools-frontend
- 【阶段目标】：采真实前端命令链并修复空文档/无Network，不以直接CDP通过替代原界面验收。
- 【前置依赖】：S127独立根因已修，用户新截图给出devtools://入口；当前实例需重新采集。
- 【是否可并行】：后端只读可并行，修复/构建/回归串行；主线程。
- 【当前状态】：已验收
- 【证据】：DEVTOOLS_FETCH_20261016_FINAL.json；quick exit0、导航12/资源14/SDK75、原界面确认；完整19例17过2缺口转S130，未称全通过。
- 【覆盖进度】：100%（限导航及Normal/Defer；完整19例17过2失败，async/module在S130未开始）
- 【超时时间】：120分钟；单命令10秒。
- 【步数上限】：180。
- 【涉及文件】：PLAN/S-devtools-frontend.md精确清单。
- 【所属子代理】：主线程整合，原生及协议两个独立子域见S-devtools-frontend.md。
- 【是否主线程完成】：否。
执行路径：身份/入口 -> 策略限制下采后端日志 + 原界面重现 -> 实际阻塞链 -> 修复 -> quick -> 对应路径回归 -> 验收。

S129更新：用户已在原界面重现，真实日志与Response URL pattern不匹配主文档但匹配子脚本的本地最小用例均已取得；当前20%。源码域与回归脚本编写可并行，源码租约见S-devtools-frontend.md；quick及修后验收依赖源码归还，完整前端仍未验收。

S129进度60%：实际源码修改为fetch/navigation.rs、fetch/commands/response.rs及主线程fetch/commands/request.rs；原pending types/completion无需编辑。真实EXE六例BEFORE已保存（pattern miss/fulfill/abort/redirect共享actor超时，continueRequest请求未找到，全URLcontinueResponse主文档可完成但子脚本无暂停）；不以简单导航替代对应边界。quick构建正在运行，原界面尚未验收。
S129首轮quick成功2分15秒；6组INTERMEDIATE中/json/list均200、主文档可提交且continueRequest不再RequestNotFound，但严格Script响应暂停仍缺失。当前60%保持进行中；经典Response两域设计及租约见S-devtools-frontend.md，不能把页面能加载当成全部拦截通过。原界面新版9223已启动，待用户复测。

S129原生域已交付90%待整体运行：8个源码文件及新parser_script.rs，Weak精确journal避免待发布action互持，普通owner-progress publication保留原流序列；4个native窄断言仅写入未执行。协议域仍在实现，不提前构建；最终严格fixture已扩14例。当前整体65%，原界面仍待反馈。
S129用户反馈：首轮修复d84c7f79...原bundled界面“页面已加载，Network有请求”，后台TI导航约1.239秒并持续处理后续命令。经典Response两域仍在完成，整体未验收；不让原界面成功掩盖响应拦截缺口。


S129限定范围已完成100%：最终quick3分20秒、导航12/资源14/SDK75、原界面人工确认、最终全量审计17/19（2项转S130未开始，默认脚本仍exit1）。37源码无租约交集、最大1165保守有效行、dev包Core同步、release SHA未变，证据DEVTOOLS_FETCH_20261016_FINAL.json。未编译native4单元、未做最终整合包完整前端/其他平台/全认证与headers-only脚本流式验收。

S129已验收100%（限原导航及Normal/Defer）。完成状态与证据已先写，再核37源diff check、36本地链接、阶段字段及9223健康200。4个native单元未运行、最终整合包界面未再人工测，边界照实保留；完整Script能力仍未完成，S130未开始。
# S130 async/module 原生脚本统一暂停（后续计划）
- 【阶段】：S130-script-fetch-gate
- 【阶段目标】：统一script-text stream/callback的Document原生暂停，补齐async及module根/依赖，保留模块图与安全校验。
- 【前置依赖】：S129验收后独立复核及分配源码租约。
- 【是否可并行】：只读盘点可并行，共享入口设计/实施/构建/回归串行。
- 【当前状态】：未开始
- 【证据】：MODES_BEFORE两例能执行但0 Script暂停；真实边界及限制见S-script-fetch-gate.md。
- 【覆盖进度】：0%。
- 【超时时间】：120分钟，实施前可调整。
- 【步数上限】：180。
- 【涉及文件】：PLAN/S-script-fetch-gate.md所列当前文档；源码租约未分配。
- 【所属子代理】：主线程规划，network-interception域后续承接。
- 【是否主线程完成】：是（仅规划登记）。
执行路径：S129 -> Document绑定/入口复核 -> gate接口 -> 两入口与旧路径收敛 -> quick -> 全模式及模块依赖回归 -> 验收。

# S131 Page顶层身份/堆上限迁移（20261016）
- 【阶段】：S131-page-options
- 【阶段目标】：UA/UAData/memory堆上限与proxy同级，profile不再决定这三项；used/total真实、deviceMemory仍profile。
- 【前置依赖】：用户已确认memory含义，共享DTO/字段合同见S-page-options.md。
- 【是否可并行】：冻结接口后shared-core/Native/Protocol/SDK不同文件可并行，构建及验收串行。
- 【当前状态】：已验收
- 【证据】：quick4m05s+增量1m04s，Core/dev115、Node75、资产21、profile82、资源14组、导航12组、console均通过；Response17/19的既有两缺口保留S130；PAGE_OPTIONS_20261016报告/证据齐备，51文件无域交集。
- 【覆盖进度】：100%。
- 【超时时间】：120分钟；子域60分钟；单用例10秒。
- 【步数上限】：主180，子域120。
- 【涉及文件】：PLAN/S-page-options.md四域精确租约（实际文件名，不是目录）。
- 【所属子代理】：主线程shared-core；native/protocol/sdk三域。
- 【是否主线程完成】：否。
执行路径：用户确认 -> DTO/语义冻结 -> 四域不同文件并行 -> 租约/行数检查 -> quick -> 独立配置/冲突profile/网络与Realm回归 -> 完成/验收；失败可重试。

# S132 performance.now原生时间精度对齐（20261016）
- 【阶段】：S132-performance-clock
- 【阶段目标】：原生修正相对值直接floor到一位小数的路径，按单调时间与原点分别收敛再相减；保留Page虚拟时间、原型/receiver和iframe/Worker合同。
- 【前置依赖】：用户本次明确要求同时实现；S131源码已冻结、quick与配置115项通过。
- 【是否可并行】：原生时钟域与主线程S131文档/回归不同文件可并行；时钟接口确认后主线程探针；统一quick与验收串行，失败可重试。
- 【当前状态】：阻塞
- 【证据】：S132-C原生与Moli合同已完成：quick4m23s、时间36/clock17/Node75/配置115、输入300/300/50通过，五轮Rust各12/12，dev默认包同步。S132-O唯一阻塞，官方源码不代替实时oracle；PERFORMANCE_CLOCK_20261016报告及原始证据齐备。
- 【覆盖进度】：90%（原生/Moli合同90权重已完成，实时oracle10权重仍0）。
- 【超时时间】：120分钟；子域60分钟。
- 【步数上限】：主160，子域120。
- 【涉及文件】：PLAN/S-performance-clock.md精确租约。
- 【所属子代理】：agent-network-interception-native（沿用navigation_lifecycle），主线程验证与文档。
- 【是否主线程完成】：否。
执行路径：用户授权 -> 原生调用方/出生写者盘点 -> 收敛算法与单调坐标 -> Window/Worker/事件/时钟状态读者 -> quick -> 时间合同及S131回归 -> 源码合同验收；浏览器实时对照不可用时单列阻塞。

## S132-C 原生及Moli合同（限定范围）
- 【阶段】：S132-C-core
- 【阶段目标】：正确原生收敛/Realm出生及读者，生产quick和真实Moli推进/标准形状回归。
- 【前置依赖】：原生源码交还、固定quick构建通过。
- 【是否可并行】：独立fixtures可并行，最终汇总验收串行。
- 【当前状态】：已验收
- 【证据】：PERFORMANCE_CLOCK_20261016报告与FINAL.json；时间36/clock17/Node75/配置115、输入300/300/50和五轮Rust12/12，57链接及27文件diff/行数自查通过；先记录已完成/100%/证据后验收。S132-O实时oracle仍阻塞，主阶段90%。
- 【覆盖进度】：100%。
- 【超时时间】：60分钟。
- 【步数上限】：100。
- 【涉及文件】：S-performance-clock.md精确租约及PERFORMANCE_CLOCK_20261016_*证据。
- 【所属子代理】：主线程整合、agent-network-interception-native。
- 【是否主线程完成】：否。

# S133 Location.ancestorOrigins 原生类型与多级祖先链（20261016）
- 【阶段】：S133-ancestor-origins
- 【阶段目标】：原生DOMStringList替代空Array；多级父→顶层origin、about:blank继承、opaque/跨源及Document生命周期正确；尝试上游WPT专项测试。
- 【前置依赖】：用户截图确认类型/iframe缺值，随后明确多级嵌套及WPT；现有实现固定空Array已定位。
- 【是否可并行】：原生实现与WPT工具/主线程合同探针不同文件可并行，接口扩展先登记，构建/验收串行可重试。
- 【当前状态】：阻塞
- 【证据】：S133-C已验收100%，quick3m38s/Core9/WPT37/Node75/clock17/time36及dev默认包均exit0，24文件无域交集、最大有效1229、源码/文档diff exit0及30链接无缺失；原生/WPT子域已验收。S133-O无Codex实时浏览器采集入口，阻塞0%；ANCESTOR_ORIGINS_20261016报告及FINAL.json记录原始与最终结果。
- 【覆盖进度】：90%（原生与Moli合同90权重完成，实时oracle10权重仍0；统一按验收覆盖计）。
- 【超时时间】：主150分钟；原生90分钟；WPT90分钟。
- 【步数上限】：主200，原生160，WPT140。
- 【涉及文件】：PLAN/S-ancestor-origins.md精确租约。
- 【所属子代理】：agent-network-interception-native、agent-benchmark-cli-wpt，主线程整合及合同探针。
- 【是否主线程完成】：否。
执行路径：截图/调用方与上游WPT核对 -> 原生Document/DOMStringList修复 + WPT运行适配 + 合同探针[不同文件并行] -> 固定quick -> 多级/类型/安全/生命周期/实际WPT -> 完成和限定验收；浏览器oracle不可用单列阻塞。

## S133-C 原生及Moli限定合同
- 【阶段】：S133-C-core
- 【阶段目标】：原生类型/Document快照/多级安全继承与所选原样WPT通过。
- 【前置依赖】：19原生源码及WPT输入冻结、quick成功。
- 【是否可并行】：独立fixture可并行，汇总验收串行。
- 【当前状态】：已验收
- 【证据】：ANCESTOR_ORIGINS_20261016报告、FINAL/SCOPE/VERIFY；Core9/9、WPT37/37、Node75/clock17/time36及dev默认包全部exit0；先记录已完成/100%/证据，再完成30链接、租约/行数/diff及纠错自查后限定验收。实时oracle不在此子项验收范围。
- 【覆盖进度】：100%。
- 【超时时间】：60分钟。
- 【步数上限】：100。
- 【涉及文件】：PLAN/S-ancestor-origins.md精确租约及ANCESTOR_ORIGINS_20261016_*证据。
- 【所属子代理】：主线程整合、agent-network-interception-native、agent-benchmark-cli-wpt。
- 【是否主线程完成】：否。

## S133-O 实时浏览器对照
- 【阶段】：S133-O-oracle
- 【阶段目标】：Codex浏览器同探针采样，记录版本/时间/Realm/产物。
- 【前置依赖】：合规Codex浏览器采集入口可用。
- 【是否可并行】：与源码独立可并行；全面双端结论依赖本项。
- 【当前状态】：阻塞
- 【证据】：无可调用采集工具，REPL cua/sky/browser均undefined；未回退本机浏览器，Moli中的WPT不能代替oracle。
- 【覆盖进度】：0%。
- 【超时时间】：入口可用后20分钟。
- 【步数上限】：30。
- 【涉及文件】：doc/evidence/ANCESTOR_ORIGINS_20261016_ORACLE.json（待采）；doc/reports/ANCESTOR_ORIGINS_20261016.md。
- 【所属子代理】：主线程。
- 【是否主线程完成】：是。

# S134 鼠标与键盘原生事件/WPT（20261016）
- 【阶段】：S134-input-events
- 【阶段目标】：完成HTML/iframe的click、mousemove和键盘类型/字段/原型/坐标状态/顺序及范围内原样WPT；保留CSS几何/命中、不补完整重绘/PaintLayer/合成。用户明确SVG内部命中后续做，原始SVG失败保留不计PASS，细项见S-svg-input.md。
- 【前置依赖】：S133 quick可运行，用户明确完整输入专项，现有原生工厂和WPT入口已核。
- 【是否可并行】：原生与WPT工具/Root探针互不写同文件；旧baseline先于覆盖quick，最终构建及验收串行，失败可重试。
- 【当前状态】：阻塞（原生与Moli限定合同已验收；完整WPT/实时oracle未验收）
- 【证据】：第四quick4m36s；字段16/几何7/Node75/clock17/time36/ancestor9/输入300+300+50及默认dev包HTTP smoke全过；原28WPT112PASS/1FAIL/2SVG TIMEOUT，本轮27文件112/113，plain-a仍FAIL。Classic marker实证不同runtime不能替代同target送键；Codex实时oracle不可用。39文件无交集、最大有效1422，详见INPUT_EVENTS_20261016_FINAL/SCOPE/VERIFY及专项报告。
- 【覆盖进度】：94%（整合C权重90%、已验收100%；完整WPT W权重4%、112/113；oracle O权重6%、0%，加权约94%）。
- 【超时时间】：主180分钟，原生/WPT各150分钟。
- 【步数上限】：主260，原生/WPT各240。
- 【涉及文件】：PLAN/S-input-events.md精确租约（源码、runner、fixtures、报告）。
- 【所属子代理】：agent-network-interception-native、agent-benchmark-cli-wpt及主线程。
- 【是否主线程完成】：否。
执行路径：截图/源码/WPT核对 -> 原样fixture与真实native driver+原生修复[不同文件并行] -> 旧baseline -> 冻结/并集 -> quick -> 原样WPT/Core/回归 -> 限定验收；实时Codex oracle不可用单列阻塞，不能用JS派发事件冒充原生。

## S134-C 原生与Moli限定合同
- 【阶段】：S134-C；【阶段目标】：原生HTML/iframe输入合同、工具交付和dev默认包整合，不代替完整WPT/双端oracle。
- 【前置依赖】：两个域交付及第四quick/回归。
- 【是否可并行】：回归可并行，冻结/整合串行。
- 【当前状态】：已完成；【证据】：BUILD_4、CORE_4 16/16、GEOMETRY_4 7/7、NODE_4 75/75及clock/time/ancestor/trajectory/default-package，SCOPE39文件；【覆盖进度】：100%。
- 【超时时间】：30分钟；【步数上限】：60；【涉及文件】：S-input-events.md精确主线程租约及FINAL/SCOPE/VERIFY；【所属子代理】：主线程整合；【是否主线程完成】：是。
- 【当前状态】：已验收（限定上述合同，未将剩余WPT记PASS）。

## S134-W 完整WPT送键时序
- 【阶段】：S134-W；【阶段目标】：同target合法整命令送键与plain-a原样验收。
- 【前置依赖】：同Page/runtime命令事务驱动；当前Classic独立runtime不可替代。
- 【是否可并行】：与oracle可并行；共享源码修复串行。
- 【当前状态】：阻塞；【证据】：CANDIDATE_4 plain-a FAIL、CLASSIC_BINDING_SCALAR sameTarget=false，原断言/标准事件保持；【覆盖进度】：112/113（子测口径，未验收）。
- 【超时时间】：恢复后45分钟；【步数上限】：80；【涉及文件】：scripts/input-events-wpt-driver.mjs、scripts/input-events-wpt.mjs、WPT证据、本S进度；【所属子代理】：agent-benchmark-cli-wpt（租约已交还）；【是否主线程完成】：否。

## S134-O 实时浏览器对照
- 【阶段】：S134-O；【阶段目标】：同探针Codex浏览器版本/时间/Realm及事件对照。
- 【前置依赖】：合规Codex浏览器采集工具可用；【是否可并行】：可独立采集。
- 【当前状态】：阻塞；【证据】：当前无可调用采集工具，未回退本机浏览器；【覆盖进度】：0%。
- 【超时时间】：入口可用后20分钟；【步数上限】：30；【涉及文件】：doc/evidence/INPUT_EVENTS_20261016_ORACLE.json（待采）、专项报告、S-input-events.md；【所属子代理】：主线程；【是否主线程完成】：是。

## S134-S 后续SVG内部几何与命中
- 【阶段】：S134-S-svg-followup
- 【阶段目标】：用户明确留后续，另行盘点并实现SVG内部元素几何/命中，不将当前SVG原样未通过混入HTML/iframe验收。
- 【前置依赖】：用户后续启动与只读方案冻结。
- 【是否可并行】：分析可独立；通用几何同文件实施必须串行。
- 【当前状态】：未开始
- 【证据】：S-svg-input.md及WPT_CANDIDATE_2的SVG两个子测预检intercepted、无Input记录；用户本轮明确排除SVG。
- 【覆盖进度】：0%。
- 【超时时间】：后续启动后120分钟。
- 【步数上限】：160。
- 【涉及文件】：PLAN/S-svg-input.md精确候选文件，未来实施前重新确认租约。
- 【所属子代理】：主线程，未调度。
- 【是否主线程完成】：是（仅计划登记）。

# S135 ghost-cursor原生及独立JS（20261017）
- 【阶段】：S135-ghost-path；【阶段目标】：Rust内部生成并执行轨迹、Node/浏览器可导入的独立单文件生成器；后两方案待定。
- 【前置依赖】：既有huaibao输入/时钟链，上游源码/许可已读，数值/参数合同已冻结于S-ghost-path.md。
- 【是否可并行】：Rust、JS、主线程SDK/测试不同文件并行；冻结、quick、最终整合串行，失败可重试。
- 【当前状态】：阻塞（功能/整合限定合同已验收，实时Codex浏览器oracle未验收）；【证据】：quick重试5m34s、Core双11/11（12向量4130点，误差约5.69e-14）、JS标准Node12PASS与PATH9PASS/3VM-SKIP、旧16事件/7几何/Node75/clock17/time36/300+300+50及默认dev包smoke通过，SCOPE13文件无交集；【覆盖进度】：95%（C权重95%、100%；O权重5%、0%）。
- 【超时时间】：主120分钟、两域各60分钟；【步数上限】：主180、两域各120。
- 【涉及文件】：PLAN/S-ghost-path.md逐项精确租约；【所属子代理】：主线程、native、benchmark-cli-wpt(JS)；【是否主线程完成】：否。
执行路径：合同 -> Rust/JS/SDK探针[不同文件并行] -> 冻结并集 -> quick -> 对照/输入/旧回归 -> dev包和文档限定验收；实时Codex oracle缺失单列阻塞，不以VM模拟替代。

## S135-C 功能与整合
- 【阶段】：S135-C；【阶段目标】：原生生成/直接移动、独立ESM、SDK/回归/默认dev包；不代替实时浏览器预览。
- 【前置依赖】：两域交付、quick、实际跨语言/输入及旧回归；【是否可并行】：独立回归可并行，整合串行。
- 【当前状态】：已完成；【证据】：S-ghost-path.md及GHOST_PATH_20261017_BUILD_1_RETRY/CORE_4/CORE_4_PATH/JS_SUMMARY/DEFAULT_PACKAGE/SCOPE/FINAL/VERIFY；【覆盖进度】：100%。
- 【超时时间】：30分钟；【步数上限】：60；【涉及文件】：S-ghost-path.md的主线程精确租约及最终证据；【所属子代理】：主线程整合；【是否主线程完成】：是。
- 【当前状态】：已验收（原生/Node/Moli限定合同，未跑unit/release不计通过）。

## S135-O 实时浏览器
- 【阶段】：S135-O；【阶段目标】：Codex浏览器ESM与预览版本/时间/Realm采集。
- 【前置依赖】：合规采集工具可用；【是否可并行】：可独立。
- 【当前状态】：阻塞；【证据】：无可调用浏览器工具，未本机回退，Node VM/Moli不能替代；【覆盖进度】：0%。
- 【超时时间】：入口可用后20分钟；【步数上限】：30；【涉及文件】：doc/evidence/GHOST_PATH_20261017_ORACLE.json（待采）、S-ghost-path.md、专项报告；【所属子代理】：主线程；【是否主线程完成】：是。

# S136 MouseEvent坐标投影（20261017）
- 【阶段】：S136-mouse-coordinate；【阶段目标】：修共享原生MouseEvent getter的Chromium floor/Pointer独立分支，保留原始数学/命中数据及时间语义。
- 【前置依赖】：用户实际mousemove截图、Chromium具体getter和caller核对完成。
- 【是否可并行】：native与Root探针/文档不同文件；基线先于覆盖，冻结/quick串行，独立回归可并行。
- 【当前状态】：阻塞（原生/Moli限定已验收，实时oracle不可用）；【证据】：B2 quick3m23、专项14/14、ghost11/事件16/几何7/Node75/clock17/time36全过，WPT28仍112PASS/1FAIL/2延期SVG无新增失败；默认dev包已同步，FINAL/SCOPE/VERIFY与报告保留失败边界；【覆盖进度】：95%（C权重95%、100%；O权重5%、0%）。
- 【超时时间】：主90分钟、native60分钟；【步数上限】：主140、native100。
- 【涉及文件】：S-mouse-coordinate.md精确租约；【所属子代理】：主线程、agent-network-interception-native；【是否主线程完成】：否。
执行路径：具体getter核定 -> 旧Core基线 -> native修复/Root工具文档[独立并行] -> 冻结 -> quick -> 实际小数与旧回归 -> dev同步/限定验收；oracle无入口单列阻塞。

## S136-C 功能与整合
- 【阶段】：S136-C；【阶段目标】：Mouse/Pointer具体投影、工厂/跨Realm与生成后派发，旧回归及dev同步。
- 【前置依赖】：原生域交付、B2和真实回归；【是否可并行】：独立回归可并行，整合串行。
- 【当前状态】：已完成；【证据】：MOUSE_COORDINATES_20261017_BUILD_2/CORE_3/GHOST/EVENTS/GEOMETRY/NODE/CLOCK/TIME/WPT/DEFAULT_PACKAGE及FINAL/SCOPE/VERIFY；【覆盖进度】：100%。
- 【超时时间】：30分钟；【步数上限】：60；【涉及文件】：S-mouse-coordinate.md精确Root租约；【所属子代理】：主线程整合；【是否主线程完成】：是。
- 【当前状态】：已验收（不代表完整offset缓存/实时Chrome/release通过）。

## S136-O 实时浏览器
- 【阶段】：S136-O；【阶段目标】：Codex浏览器同小数探针采样，记录版本/时间/Realm。
- 【前置依赖】：合规工具可用；【是否可并行】：可独立。
- 【当前状态】：阻塞；【证据】：当前无可调用入口，用户原图单列非oracle，未本机回退；【覆盖进度】：0%。
- 【超时时间】：入口可用后20分钟；【步数上限】：30；【涉及文件】：MOUSE_COORDINATES_20261017_ORACLE.json（待采）、专项报告及S文档；【所属子代理】：主线程；【是否主线程完成】：是。

# S137 Huaibao逐方法手册（20261017）
- 【阶段】：S137-huaibao-manual；【阶段目标】：23原生方法、Node独有入口及请求别名逐项详细文档与可执行双端示例，不以分组片段交付。
- 【前置依赖】：五原生容器/SDK清单及示例标记、fixture合同已核定；【是否可并行】：两个文档域与Root工具不同文件并行，覆盖与真实运行最终汇总。
- 【当前状态】：已验收（文档与当前dev本地示例）；【证据】：五册/启动器/工具齐备，COVERAGE的23原生方法/54完整例/0缺失；EXAMPLES_1真实54PASS/0FAIL，两域26+28返回值预期断言通过；VERIFY的106相对链接/31锚点及完整启动代码exit0，SCOPE/FINAL核无文件交集与5产物未替换；【覆盖进度】：100%。
- 【超时时间】：主90分钟、两域各45分钟；【步数上限】：主140、两域各100。
- 【涉及文件】：S-huaibao-manual.md精确租约；【所属子代理】：主线程、native、benchmark-cli-wpt；【是否主线程完成】：否。
执行路径：清单 -> 标记/fixture合同 -> 分域逐方法文档/Root工具[并行] -> 源码覆盖/真实Core示例 -> 链接/版本/清理校验 -> 文档限定验收；不构建或改运行时。

# S138 Page套件选择与更新路径（20261017）
- 【阶段】：S138-page-emulation；【阶段目标】：开放Page顶层emulation原生选择、按套件隔离连接、保留独立UA，调查Rust升级/自定义配置/peet/cyCronet；不提前升级后端。
- 【前置依赖】：40内置枚举及请求链已核，类型/租约冻结见S-page-emulation.md；【是否可并行】：native/工具/Root不同文件并行，构建整合串行。
- 【当前状态】：已验收（当前dev Page选择合同）；【覆盖进度】：100%；【证据】：quick1.99.1成功11m01s，FINAL18/18、40接受17拒绝，Node75/配置83/网络20、DEV2、Moli PEET2均h2；默认dev同步，新Core669207f5…；SCOPE21文件无并行交集、VERIFY129链接/31锚点。S139已清旧缓存，外部新release单列保护。
- 【超时时间】：Root120分钟、两域75分钟；【步数上限】：Root180、两域140。
- 【涉及文件】：S-page-emulation.md最终精确租约，身份快照承载独立值，未修改policy/embed_support/runtime_load；【所属子代理】：主线程、native、benchmark；【是否主线程完成】：否。
执行路径：冻结 -> 原生/回归/入口[并行] -> quick -> 实际握手和旧回归 -> 文档限定验收；失败保留重试，不替换release或自行升级Rust。

# S139 旧Rust缓存及release清理（20261017）
- 【阶段】：S139-old-rust-cache；【阶段目标】：用户明确要求当前构建结束后，清理旧Rust缓存及release全部生成产物；不删除新1.99.1缓存/源码。
- 【前置依赖】：S138当前quick结束、具体清单与路径校验、Root执行信号；【是否可并行】：只读盘点可并行，删除串行，之后才继续S138实际验收。
- 【当前状态】：已验收（清理清单/时点产物）；【覆盖进度】：100%；【证据】：MANIFEST/RESULT及ROOT_VERIFY：14,028目标/97,826文件全删，失败/清单残留0，D盘增加84.48GiB；新图/产物SHA完整，55项约467MiB未知保留。清后S138回归通过；用户随后另开新release重建，不再删除。
- 【超时时间】：60分钟；【步数上限】：120；【涉及文件】：S-old-rust-cache.md精确清单；【所属子代理】：agent-build-profiles-2；【是否主线程完成】：否。

# S140 外部套件与wreq154升级（20261017）
- 【阶段】：S140-external-emulation；【阶段目标】：固定支持Chrome154的上游wreq组合，实现Rust受校验外部套件文件/冻结/池隔离与dev/Node入口。
- 【前置依赖】：S138身份路径、Rust1.99.1和当前无Cargo竞争已核；模型/字段合同见S-external-emulation.md；【是否可并行】：Root模型/native调研独立，协议/测试依赖模型；构建/整合串行。
- 【当前状态】：已验收（当前dev合同）；【覆盖进度】：100%；【证据】：BUILD_3 exit0（1m23）、TEST_CANDIDATE_2真实20/20（46实际HTTP/13源73文件拒绝/纯TLS13完整H2响应）、DEV_CANDIDATE_1 7组74断言、旧83/75/20、PEET2 h2、CA失败后evaluate42、默认SDK2与SHA一致；SCOPE33无交集、VERIFY140链接31锚点及22字段映射，git diff检查exit0。原BUILD_1/TEST_FINAL/DEV失败保留。
- 【超时时间】：主180分钟/native120/协议测试各90；【步数上限】：主260/native200/协议测试各160；【涉及文件】：S-external-emulation.md精确租约；【所属子代理】：主线程、native、async-contracts-external、benchmark；【是否主线程完成】：否。

# S141 默认wreq套件切换到Chrome154（20261017）
- 【阶段】：S141-default-wreq154；【阶段目标】：将Moli隐式wreq套件和默认CDP/HTTP身份从Chrome145切换到Chrome154，保留显式Chrome145及显式UA/UAData/emulation，并修复Puppeteer配置未发送CDP的问题。
- 【前置依赖】：S140已证明Chrome154在枚举、wreq映射、外部套件校验和dev传输路径可用；本阶段不升级依赖、不修改发布产物。
- 【是否可并行】：必须串行；默认值、回归断言和文档需按同一合同更新后统一验收。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：`build-windows.bat quick` exit0；隔离9233端口dev服务`/json/version`返回Chrome/154.0.0.0和154 UA；`page-options-regression.mjs`真实CDP115 assertions/0 failure；默认传输/身份和页面观测断言同步154。Rust单测被已有page_options大整数literal编译错误阻塞，未归因本改动；release未重编。
- 【超时时间】：主线程45分钟；【步数上限】：80；【涉及文件】：PLAN/S-default-wreq154.md及其列出的源码、脚本和维护文档；【所属子代理】：主线程；【是否主线程完成】：是。

执行路径：调用方/默认值盘点[已完成] -> 默认套件与CDP/HTTP身份及断言同步[已完成] -> Puppeteer配置实际发送CDP[已完成] -> 文档同步[已完成] -> quick构建[已完成] -> 真实CDP回归[已完成] -> 阶段验收[已验收]。

# S142 cdp.mjs传输套件接入（20261017）
- 【阶段】：S142-cdp-profile-script；【阶段目标】：让根目录`cdp.mjs`真实发送页面配置命令并加载`browser-profile.json`，统一154 UA/UAData与传输套件。
- 【前置依赖】：S141默认154已完成；根目录profile核为schemaVersion 1/base chrome_154。
- 【是否可并行】：必须串行；代码、profile路径及CDP入口共同组成单一配置流程。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：profile schema 13 TLS/7 HTTP2字段有效，`node --check cdp.mjs`及`git diff --check` exit0；当前9223属于用户进程PID 32576，未触碰。
- 【超时时间】：主线程30分钟；【步数上限】：50；【涉及文件】：cdp.mjs；browser-profile.json；PLAN/S-cdp-profile-script.md；【所属子代理】：主线程；【是否主线程完成】：是。

执行路径：用户结束旧9223 Moli服务[前置] -> 最新quick-dev EXE启动9223[串行] -> `node cdp.mjs`连接 -> 创建专属BrowserContext -> `Emulation.setHuaibaoPageOptions`加载profile -> Fetch策略和导航。

# S143 Page acceptLanguage仅请求头覆盖（20261017）
- 【阶段】：S143-page-accept-language；【阶段目标】：增加Page/CDP/Node的`acceptLanguage`输入，仅覆盖网络`Accept-Language`，保持`navigator.languages`原值。
- 【前置依赖】：S142 CDP页面配置入口已存在；PageEnvironmentOptions是现有统一身份入口。
- 【是否可并行】：必须串行；schema、身份快照、CDP/Node传参和回归必须保持同一语义。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：`node --check cdp.mjs`、quick-page 8 assertions、`git diff --check`通过；`build-windows.bat quick` exit0，生成新的dev EXE/DLL；新增Page identity自检确认Accept-Language为`zh-CN,zh;q=0.9`且navigator.languages仍为`en-US,en`。
- 【超时时间】：主线程45分钟；【步数上限】：80；【涉及文件】：moli-browser-profile/src/page_options.rs；moli-browser-profile/src/identity.rs；moli-protocol/src/domains/emulation/external_profile.rs；moli-embed/src/options.rs；cdp.mjs；scripts/quick-page.mjs；scripts/page-options-regression.mjs；bindings/node/index.js；bindings/node/README.md；doc/references/EXTERNAL_EMULATION.md；doc/references/MOLI_IMPROVEMENTS.md；【所属子代理】：主线程；【是否主线程完成】：是。

执行路径：Page schema增加acceptLanguage[已完成] -> 网络/导航身份分离[已完成] -> CDP/Node传参[已完成] -> quick构建[已完成] -> 自检[已完成] -> 阶段验收[已验收]。

# S144 Chrome原始TLS扩展顺序固定化（20261018）
- 【阶段】：S144-chrome-extension-order；【阶段目标】：关闭`permuteExtensions`随机重排，将截图确认的Chrome原始普通扩展顺序写入`extensionPermutation`，并保留GREASE与`pre_shared_key(41)`的底层动态处理。
- 【前置依赖】：S140外部套件字段与wreq映射已完成；S142已让`cdp.mjs`加载根目录profile。
- 【是否可并行】：必须串行；profile、文档、构建和新连接抓包共享同一配置。
- 【当前状态】：进行中；【证据】：JSON断言、`node --check cdp.mjs`通过；quick构建exit0；Rust映射测试1 passed/0 failed；quick-page自检8/8；tls-capture自检passed。构建输出中的BoringSSL代码显示配置顺序只固定前缀，未列出的后缀仍随机；【覆盖进度】：60%。
- 【超时时间】：主线程45分钟；【步数上限】：80。
- 【涉及文件】：browser-profile.json；doc/references/EXTERNAL_EMULATION.md；doc/references/MOLI_IMPROVEMENTS.md；PLAN/ERRORS.md；PLAN/S144-chrome-extension-order.md；PLAN/EXECUTION_PLAN.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。

执行路径：读取profile/schema[已完成] -> 固定截图前缀并关闭随机开关[已完成] -> JSON/schema校验[已完成] -> quick构建[已完成] -> 查明未列出后缀仍随机[已完成] -> 修正底层后缀行为[未开始] -> 重建与新连接抓包[依赖修正] -> 阶段验收。

# S145 HTTP请求头顺序与请求类型区分（20261018）
- 【阶段】：S145-http-header-order；【阶段目标】：修复Chrome观测到的导航/Fetch HTTP头顺序差异，按请求上下文保留普通头wire顺序，并保证`cdp.mjs`加载的`browser-profile.json`严格校验通过。
- 【前置依赖】：S140外部HTTP/2配置；用户提供同URL顶层导航与控制台fetch的Chrome样本。
- 【是否可并行】：必须串行；请求语义、顺序保留、测试与文档同属一条编码链。
- 【当前状态】：进行中；【证据】：导航/子资源顺序模板、DNT/Priority/缓存条件头和wreq `OrigHeaderMap`已实现；顺序Rust测试1 passed/0 failed；缓存禁用条件头测试1 passed/0 failed；完整`build-windows.bat quick` exit0。新Moli SUT用修正profile及`Network.setCacheDisabled(true)`实测导航20字段、Fetch19字段，导航无Referer、Fetch有Referer，证据见`doc/evidence/HTTP_HEADER_ORDER_20261018_CACHE_DISABLED.json`；POST和Codex Chrome oracle未验；【覆盖进度】：97%。
- 【超时时间】：主线程45分钟；【步数上限】：80。
- 【涉及文件】：moli-fetch/src/wreq_transport.rs；browser-profile.json；moli-fetch/src/wreq_transport/emulation.rs（只读）；moli-fetch/src/blocking/mod.rs（只读）；doc/references/EXTERNAL_EMULATION.md；doc/references/MOLI_IMPROVEMENTS.md；PLAN/ERRORS.md；PLAN/EXECUTION_PLAN.md；PLAN/S145-http-header-order.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。

执行路径：拆分Chrome导航/Fetch样本[已完成] -> 追请求语义和header传输链[已完成] -> 增加按请求类的wire顺序保留[已完成] -> 修复profile严格校验错误[已完成] -> 定向回归[已完成] -> quick构建[已完成] -> 新构建Moli导航/Fetch HTTP/2 wire抓包[已完成] -> Chrome POST与Codex Chrome oracle对照[未开始] -> 文档状态更新[进行中]。

# S146 外部调试脚本原生资源策略（20261018）
- 【阶段】：S146-external-resource-policy；【阶段目标】：外部moli.js改用原生资源策略并验证第二CDP客户端同页刷新，保持调试页面和会话。
- 【前置依赖】：S99现有Core/parser/协议入口与当前脚本调用链已核；【是否可并行】：必须串行，失败可重试。
- 【当前状态】：已验收（脚本与独立Moli fixture）；【证据】：node scripts/external-resource-policy-regression.cjs exit0，10组；doc/evidence/EXTERNAL_RESOURCE_POLICY_20261018.json含EXE/脚本SHA、HTTP阳性基线、第二前端同页四轮GET0与本地不同正文、mock清理；两脚本语法/SHA/diff检查通过；【覆盖进度】：100%。
- 【超时时间】：45分钟；【步数上限】：80；【涉及文件】：PLAN/S-external-resource-policy.md精确清单；【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：调用链[已验收] -> 原生接线[已验收，依赖调用链] -> mock/独立Moli HTTP计数[已验收，依赖接线，串行] -> 文档验收[已验收，依赖测试]。未验Starbucks完整业务、原始服务退出根因或release。

# S151 Starbucks日志采集与修复规划（20261018-20261019）
- 【阶段】：S151；【阶段目标】：轻量CDP采集Moli双日志，逐槽确认19项来源，分别记录来源/根因/补法并形成后续规划；不实施运行时修复。
- 【前置依赖】：A盘点 -> B接线和采集 -> C复测及赋值链 -> E定向生产者/异步补证 -> D分项规划；实施依赖后续实施指令。
- 【是否可并行】：必须串行，主线程；失败在清理自建Context后重试。不启动子代理、本机浏览器或用户9223。
- 【当前状态】：进行中（19项来源已定位，部分根因/补法尚未闭合）；【覆盖进度】：95%。
- 【证据】：doc/reports/STARBUCKS_DIFFERENCE_STATUS.md三类状态；doc/evidence/STARBUCKS_VM_E_FINDINGS_20261019.json及该报告链接的原始事件/元数据。原5轮除55外稳定；基线增强只变55/65且19目标SHA保持；24替换CSS输入精确匹配Chrome；74唯一私有回调名实验只变55/65/74并恢复9字节，载荷尚未匹配Chrome；56当前EXE实测onicecandidate写入后仍undefined；61逐成员C977/M997差集22/2。未将这些证据当作运行时修复或业务通过。
- 【超时时间】：A-D原采样90分钟后停止宽泛探针；新增E定向阶段45分钟；【步数上限】：原120步，E50步；导航/CDP60秒（诊断批量命令120秒）。
- 【涉及文件】：PLAN/S-starbucks-audit.md精确清单（含当前helper、三报告、纠错/登记/维护记录及STARBUCKS_VM_E_FINDINGS/RTC_NATIVE_PROBE/UNIQUE_IFRAME/DEFERRED等证据）。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
A文件与SHA盘点 [已验收]
  -> B轻量CDP/原生资源接线与双日志采集 [已验收，依赖A]
  -> C五轮稳定性/原赋值链 [已验收，依赖B]
  -> E准确生产者/异步补证 [来源19/19，根因局部仍进行中，依赖C]
  -> D分项规划 [进行中，依赖E；台账已落盘]
  -> 原生实施与quick/回归/新Codex oracle [未开始，依赖后续实施指令]
```

未验收缺口：5第0位差的具体置位条件；43早期Chrome1237成员全表；40的JS URL路径chrome.app安装规则（来源已绑定，新oracle待验）；55同条件XHR时间线；59计数域额外1项；72 Chrome逐层Worker基线；以及表中其他部分项。来源19/19与根因全部确认不是同一门槛，整体不标已验收。

用户干预及方法更正、失败探针、逐项断点、原始证据目录与SHA继续保留在S-starbucks-audit.md。后续新JS先核SHA，禁止照搬旧编号/长度；helper现在按每次运行时间生成新证据文件名，且拒绝不匹配的seed SHA，避免覆盖历史或误用VM地址。

# S151-F 日志溯源方法与跨会话入口（20261019）
- 【阶段】：S151-F；【阶段目标】：把可复用方法、当前证据/断点入口及持续改进规则写入项目，供新对话继续；不改变S151根因调查95%的状态。
- 【前置依赖】：S151现有方法/台账/工具及用户本轮持久化要求已确认。
- 【是否可并行】：必须串行（入口、正文和当前记录共享链接）；失败修正文档后可重试。
- 【当前状态】：已验收（限定方法文档与交接入口）；【覆盖进度】：100%；【证据】：7份MD落盘，27个相对链接、根入口、当前seed SHA与工具门槛、阶段必填字段、文档体积/空白、S151父阶段仍95%检查通过；git diff --check exit0。
- 【超时时间】：20分钟；【步数上限】：30。
- 【涉及文件】：AGENTS.md；doc/references/JS_LOG_PROVENANCE.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md；doc/references/MOLI_IMPROVEMENTS.md；PLAN/EXECUTION_PLAN.md；PLAN/S-starbucks-audit.md；PLAN/AGENTS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：读取当前入口/方法/纠错[已完成，前置] -> 写方法/版本与证据入口/效率记录规则[已落盘，串行] -> 根AGENTS与当前记录互链[已落盘，依赖正文] -> 验证链接、状态与无关改动边界[已完成，依赖写入] -> 限定文档验收[已验收]。

# S151-G JS URL iframe暴露的历史关联与Codex核对（20261019）
- 【阶段】：S151-G；【阶段目标】：按用户观察核对普通/Location.href双层JS URL的chrome/chrome.app差异；用户明确未指定74归属，并追加要求查旧分析注释，须用当前引用链判断消费者。
- 【前置依赖】：当前方法/台账、原始增强事件、旧分析目录及oracle规则已读；新行为验收另依赖Codex执行通道恢复。
- 【是否可并行】：历史材料读取与浏览器可用性检查可独立推进；共享台账和因果解释必须串行；主线程，不启动子代理。
- 【当前状态】：进行中（S155已采同路径app与Anchor新oracle，原样40/74修复载荷待验）；【覆盖进度】：80%。
- 【证据】：11-11 southwest_1chrome.txt第29行旧编号9标注href路径无chrome.app；现有子Window -> chrome.app ref17904 -> 第三个observable -> 向量第三项 -> 当前40引用链assert通过。STARBUCKS_IFRAME_HISTORICAL_LINK_20261019.json保留原注释/SHA和原事件；具体物理iframe祖先未因xi覆盖而冒认。Codex导航、重连、Runtime.evaluate和新标签执行均超时，版本/探针结果为null，见STARBUCKS_IFRAME_ORACLE_ATTEMPT_20261019.json及专项报告。
- 【超时时间】：25分钟；【步数上限】：40。
- 【涉及文件】：PLAN/EXECUTION_PLAN.md；PLAN/S-starbucks-audit.md；PLAN/AGENTS.md；PLAN/ERRORS-20261018-STARBUCKS.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md；doc/references/JS_LOG_PROVENANCE.md；doc/references/MOLI_IMPROVEMENTS.md；doc/evidence/STARBUCKS_IFRAME_ORACLE_ATTEMPT_20261019.json；doc/evidence/STARBUCKS_IFRAME_HISTORICAL_LINK_20261019.json；doc/reports/STARBUCKS_IFRAME_ORACLE_20261019.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
当前生产链与用户观察 [已核；观察未指定74]
  +-> 旧注释/SHA/旧编号检索 -> 当前引用身份核对 [静态已完成]
  +-> Codex连接/版本/受控iframe对照 [阻塞；无本机回退]
静态关联 + 有效oracle -> chrome/app/Anchor/回调分项解释 [未验收，依赖oracle]
每次证据/用户澄清 -> 台账/方法/进度即时回写 [已落盘，失败可修正文档重试]
```

恢复条件：Codex浏览器能够响应页面执行请求并返回版本/探针输出。当前只有页签元数据可读；不能据此声称浏览器已验证，不能将用户线索归于74或把chrome.app缺失说成整个chrome对象缺失。S151主阶段仍95%未验收，根因/补法确认数不变。

20261019 S152更新：新HTTP fixture的Worker执行及UAData版本查询成功，Chrome155.0.8059.80结果见WORKER_CODEX_ORACLE_FINAL_20261019.json；上述“只有元数据”是此前尝试记录，通道恢复条件已满足。用户本批聚焦Worker，G的iframe路径对照未续跑，仍不判40行为验收。

S151-G本轮检查：90链接/注释SHA/当前引用绑定/四次路径/版本区别及状态一致性assert通过，git diff --check exit0。静态记录已整理，新oracle仍null，阶段不标已验收。

# S151-H 19项实施层级与修补方案核对（20261019）
- 【阶段】：S151-H；【阶段目标】：按用户要求列清每项数据补齐/原生Rust/诊断脱敏JS的具体方案、文件候选、依赖和验收；明确页面标准API JS hook为0项，未闭合项不编补丁。本轮不实施。
- 【前置依赖】：当前台账、G历史关联、原生源码及配置消费路径只读复核；方案编写不依赖G的oracle恢复，相关实施/验收仍依赖oracle。
- 【是否可并行】：只读文件核查可独立读取；分类、依赖与文档回写串行，主线程。
- 【当前状态】：已验收（仅方案文档完整性；供用户核对，实施未开始）；【覆盖进度】：100%；【证据】：STARBUCKS_REPAIR_PLAN.md完整覆盖19个唯一槽位，125个相对链接/文档体积/0项标准API hook边界/S15195%与G阻塞40%断言通过；七份MD的git diff --check exit0；原生所有者/数据键/未知落点分别标明，不代表补丁或行为验收。
- 【超时时间】：30分钟；【步数上限】：50。
- 【涉及文件】：doc/reports/STARBUCKS_REPAIR_PLAN.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md；doc/references/JS_LOG_PROVENANCE.md；doc/references/MOLI_IMPROVEMENTS.md；PLAN/EXECUTION_PLAN.md；PLAN/S-starbucks-audit.md；PLAN/AGENTS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：读取已确认来源/未验收项[已完成，前置] -> 核对原生消费和调用者[已完成，只读，未冻结的落点明确保留] -> 19项分类/文件/方案及依赖[已完成] -> 文档/全项覆盖与链接检查[已完成，依赖方案] -> 限定方案文档验收[已验收]；供用户核对，不进入实施、构建或页面hook。

# S151-I 按用户取舍及旧Huaibao实现修订方案（20261019）
- 【阶段】：S151-I；【阶段目标】：20改JS方案；17/55暂缓；24核属性数量与长度含义；43先收回内部暴露；只读参考envCode.js及旧实现，修订方案供核对，不实施。
- 【前置依赖】：H方案及用户本轮纠正；先登记 -> 旧实现/现源码核查 -> 修订分项与依赖 -> 文档检查。
- 【是否可并行】：旧资料/现源码可独立读取；方案和共享文档回写必须串行，主线程，无子代理。
- 【当前状态】：已验收（仅修订文档完整性，供用户核对；实施未开始）；【覆盖进度】：100%；【证据】：19项唯一覆盖/17与55暂缓/20仅JS/43部分收口/130链接/文档体积/父95%与G阻塞保持断言通过；八MD git diff --check exit0；旧envCode与shapes_starbucks的SHA、行号及不可照搬项已记当前方案，不代表新行为验收。
- 【超时时间】：30分钟；【步数上限】：50。
- 【涉及文件】：doc/reports/STARBUCKS_REPAIR_PLAN.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md；doc/references/JS_LOG_PROVENANCE.md；doc/references/MOLI_IMPROVEMENTS.md；PLAN/EXECUTION_PLAN.md；PLAN/S-starbucks-audit.md；PLAN/AGENTS.md；PLAN/ERRORS-20261018-STARBUCKS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：用户范围登记[已完成] -> envCode/旧Math/CSS/内部入口核查[已完成，依赖登记] -> 明确JS范围及原生收口方案[已完成，依赖核查] -> 全项/链接/状态检查[已完成，依赖修订] -> 限定方案文档验收[已验收]；实施仍未开始，待用户核对。

# S152 Starbucks Worker原生修复（20261019）
- 【阶段】：S152；【阶段目标】：执行用户授权的Worker修复：Dedicated/嵌套Worker保存并安装创建者profile快照，WebGL精度按参数分类返回；按用户S161指令以可选数量模式验收72，完整API语义不属于本次目标，不顺带改20/24/43及暂缓17/55。
- 【前置依赖】：S151当前台账/I取舍与Worker全调用链只读核查；A范围登记 -> B原生修复 -> C定向回归/quick -> D原JS与Codex oracle -> E分项报告。
- 【是否可并行】：参考/调用者读取可独立；共享创建链改动/构建/文档串行，主线程，不创建子代理或worktree。失败保留证据后重试。
- 【当前状态】：已验收（按用户S161调整为30原生与72显式数量模式）；【覆盖进度】：100%；【证据】：最终品牌版quick exit0/5m19s，WORKER_FINGERPRINT_ACCEPTED为222断言/14组通过，原样Worker生产字段差0且30 SHA等Chrome；S153迁移后236断言/14组、Core时钟17组与原样30仍通过。新Codex155.0.8059.80完整清单/精度/原生品牌/跨Realm已保存；72剩余能力/暴露差集独立，不称全部Worker一致。
- 【超时时间】：120分钟；【步数上限】：180；构建单次30分钟，浏览器单命令30秒。
- 【涉及文件】：moli-renderer-v8/src/worker/thread/state.rs；moli-renderer-v8/src/worker/thread/spawn.rs；moli-renderer-v8/src/worker/thread/bootstrap.rs；moli-renderer-v8/src/context_bootstrap/worker_host/constructor.rs；moli-renderer-v8/src/native_bridge/context_host/workers.rs；moli-renderer-v8/src/native_bridge/context_host/workers/registration.rs；moli-renderer-v8/src/context_bootstrap/canvas/webgl.rs；moli-renderer-v8/src/worker/global_scope/bootstrap.rs（72证据门槛满足才改）；scripts/worker-fingerprint-regression.mjs；doc/evidence/WORKER_FINGERPRINT_20261019.json；doc/reports/STARBUCKS_WORKER_REPAIR_20261019.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md；doc/reports/STARBUCKS_REPAIR_PLAN.md；doc/references/JS_LOG_PROVENANCE.md；doc/references/HUAIBAO_CONTROLS.md（仅新增公开配置合同才改）；doc/references/MOLI_IMPROVEMENTS.md；PLAN/EXECUTION_PLAN.md；PLAN/S-starbucks-worker.md；PLAN/AGENTS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：A范围/调用者/有效行核查[进行中] -> B原生配置传递/参数化精度[依赖A，串行] -> C定向回归+quick构建[依赖B] -> D新SUT/原JS30与72/Codex对照[依赖C，oracle失效则该子步骤阻塞] -> E分项验收与文档[依赖实际证据]。

S152范围追加：scripts/starbucks-worker-regression.cjs、doc/evidence/STARBUCKS_WORKER_FIELDS_20261019.json、doc/evidence/WORKER_CODEX_ORACLE_FINAL_20261019.json、doc/evidence/WORKER_MEMBER_DIFF_20261019.json及WORKER_BUILD*/WORKER_FINGERPRINT_RETRY/WORKER_STARBUCKS_RUN证据。定向193断言已通过；原JS30长度匹配但SHA未匹配，进入精确字段追查，72全量差集不提前验收。

S152接收者合同追加源码：moli-renderer-v8/src/context_bootstrap/canvas.rs；moli-renderer-v8/src/context_bootstrap/media_file_template.rs；moli-renderer-v8/src/context_bootstrap/media_file_template/webgl/webgl_2_1.rs。Codex确认跨WebGL1/2互借为TypeError，单独绑定GL2精度回调；最新webgl.rs约1007有效行，为单一WebGL参数/扩展/精度内聚模块，低于1500，保留不拆。各向异性版本quick exit0/5m02s，最终receiver版构建中；文档/原JS完整验收仍待最终产物。

S152纠错记录追加：PLAN/ERRORS-20261018-STARBUCKS.md，合并本轮GL多类型错误、成员顺序和JSON对象顺序三类自检教训；整体Worker阶段尚未验收，不增加历史条目的未复发计数。

S152阶段性结果：最终品牌版quick exit0/5m19s；222断言/14组Worker通过，原样Worker字段差0、30最终SHA匹配Chrome。用户随后明确要求Worker脚本不公开huaibao并迁调用入口，新增S153实施；S152的72全量接口差集仍未关闭，不把30验收等同全部Worker验收。

# S153 Worker扩展入口收回与主页面控制迁移（20261019）
- 【阶段】：S153；【阶段目标】：按用户明确选择，所有Worker脚本不公开huaibao；迁移已有Dedicated Worker定时器调用到主页面huaibao.workers.controlTimers，纯Rust消息与原生Promise收尾，保留Window入口与Page时钟控制。
- 【前置依赖】：S152原生修复/222断言及原JS30已验证；用户“Worker脚本不公开huaibao，另迁调用入口”已明确；先完整调用者/生命周期核查再实现。
- 【是否可并行】：调用者/资料读取可独立，新增接口/Native消息/原生owner调度/文档及构建串行，主线程，无子代理或worktree。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：WORKER_PRIVATE_BUILD_FINAL_20261019.log quick exit0/3m41s；WORKER_PRIVATE_CONTROLS_FINAL_20261019.json 8组（含5秒超时迟到取消）；WORKER_PRIVATE_FINGERPRINT_FINAL_20261019.json 236断言/14组；WORKER_PRIVATE_CLOCK_FINAL_20261019.json 17组0失败；STARBUCKS_WORKER_PRIVATE_FINAL_FIELDS_20261019.json 原样30字段及SHA匹配；手册2例实跑与24方法/56例覆盖通过。
- 【超时时间】：90分钟；【步数上限】：160；单次构建30分钟，控制响应真实超时5秒。
- 【涉及文件】：moli-renderer-v8/src/context_bootstrap/huaibao.rs；moli-renderer-v8/src/context_bootstrap/huaibao/workers.rs；moli-renderer-v8/src/worker/global_scope/bootstrap.rs；moli-renderer-v8/src/worker/handle.rs；moli-renderer-v8/src/worker/mod.rs；moli-renderer-v8/src/worker/timer_control.rs；moli-renderer-v8/src/worker/thread/runtime_loop.rs；moli-renderer-v8/src/native_bridge/context_host/workers.rs；moli-renderer-v8/src/native_bridge/context_host/workers/control.rs；moli-renderer-v8/src/context_bootstrap/worker_host/constructor.rs；moli-renderer-v8/src/context_bootstrap/worker_host/mod.rs；moli-renderer-v8/src/host/timers.rs；moli-renderer-v8/src/document_runtime/events.rs；scripts/huaibao-clock-regression.mjs；scripts/worker-fingerprint-regression.mjs；scripts/worker-controls-regression.mjs；doc/references/HUAIBAO_CONTROLS.md；doc/references/HUAIBAO_CLOCK.md；doc/references/HUAIBAO_WORKERS.md；doc/references/MOLI_IMPROVEMENTS.md；doc/references/JS_LOG_PROVENANCE.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md；doc/reports/STARBUCKS_REPAIR_PLAN.md；doc/reports/STARBUCKS_WORKER_REPAIR_20261019.md；PLAN/EXECUTION_PLAN.md；PLAN/S-worker-controls.md；PLAN/S-starbucks-worker.md；PLAN/AGENTS.md及doc/evidence/WORKER_PRIVATE_*证据。
- 【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：A调用者/生命周期/有效行核查[已验收] -> B原生Worker请求与宿主入口[依赖A] -> C移除Worker安装/迁测试调用/更新文档[依赖B] -> Dquick+定向控制/clock/原始30回归[依赖B/C] -> E限定验收与72剩余清单[依赖D]。失败保留证据可重试，标准API不hook，Shared/Service不虚构单Page所有权。

S153文档完整性追加租约：scripts/huaibao-docs-check.mjs（原生容器新增workers组，24方法/双端示例覆盖），HUAIBAO_WORKERS.md已含签名、类型、错误、边界与迁移示例，当前标待验收。首次quick失败为模块可见性与动态字符串误用静态v8str，已改在受信绑定模块读Worker ID、宿主再做包装身份校验，并用V8动态字符串结算错误；重试构建中。

S153同步追加doc/references/HUAIBAO_TIMERS.md，明确Worker脚本不再直接调用timers入口，数字ID不能跨Realm当作权限；文档检查已通过24原生方法/56完整双端示例/0缺失，实际运行验收待新构建。

# S154 SharedArrayBuffer、CSS24与Navigator配置（20261019）
- 【阶段】：S154；【阶段目标】：原生按可信隔离策略控制SAB构造器；修正CSS真实成员声明与枚举；doNotTrack/maxTouchPoints按receiver Realm profile读取，缺字段保留原始回退。
- 【前置依赖】：S153最终构建、8组控制/236断言/17组clock/原样30已验收；用户本次追加授权。
- 【是否可并行】：资料读取可独立；源码/构建/行为验收必须串行。主线程，无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：PROFILE_SURFACE_VALIDATION_20261019.json锁定最终EXE/DLL/输入/50源码及证据SHA；ACCESSOR quick exit0/4m36；58定向、236 Worker/14组、8控制、17时钟、82旧profile均通过；原样两轮24/25/30/76 SHA等Chrome，轮间仅55；源码范围diff --check、报告链接、清单assert及纠错台账自查通过；限定验收。
- 【超时时间】：180分钟；【步数上限】：240；单次构建30分钟。
- 【涉及文件】：PLAN/EXECUTION_PLAN.md；PLAN/S-browser-profile-surface.md；PLAN/AGENTS.md；doc/references/MOLI_IMPROVEMENTS.md；doc/references/HUAIBAO_CONTROLS.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md；doc/reports/STARBUCKS_PROFILE_SURFACE_20261019.md；scripts/profile-surface-regression.mjs；moli-renderer-v8/src/context_bootstrap/navigator_runtime/navigator/accessors.rs；CSS/SAB共享安装器精确文件在调用者核查后补记。
- 【所属子代理】：主线程；【是否主线程完成】：是。
```text
A调用者/可信策略/真实CSS生产者核查[已验收]
  -> B Codex同场景oracle[依赖A，可失败后重试]
  -> C 原生修复及回归[依赖A/B]
  -> D quick构建[依赖C，失败修正重试]
  -> E SUT对照/原JS/回归[依赖D] -> F逐项限定验收[依赖E]
```
不改20/17/55；72全量接口缺口不属于这次三个明确目标的验收。

S154范围核查追加：vendor/v8-152.2.0/src/context_shared_buffer.rs、src/context_ext.cc、src/lib.rs；moli-renderer-v8/src/v8_platform.rs、src/script_vm/post_parse.rs、src/worker/global_scope/bootstrap.rs；src/detached_css_style.rs及其declarations/properties/install/storage/mutation/accessors/tests/chromium_names/named.rs；src/native_bridge/bindings.rs、src/native_bridge/element/styles/named.rs；src/context_bootstrap/shared_installers/css_style.rs、src/context_bootstrap/assets/prototype_bindings.rs、src/context_bootstrap/specs/registry.rs。原detached_css_style.rs约3009有效行，先按职责分片，入口10行、各片段小于1000；registry1411有效行为紧密构造声明表，保留。SAB使用V8 per-context flag+原生ConditionalFeatures，私有策略值不读公开crossOriginIsolated；Window/iframe/isolated world/各Worker统一覆盖。
用户20261019追问CSS是否Object.keys.join：已重新核对实际seed中VMP57为for-in，详细CSV第42733行CSSStyleDeclaration输入；简略日志750末9项为原型成员，拼接无分隔符10983。独立Object.keys当前Codex为741/join11628，二者均保留验证，禁止混用计数。oracle证据PROFILE_SURFACE_CODEX_20261019.json、PROFILE_CSS_KEYS_CODEX_20261019.json；版本155.0.8059.80、browser2/tab5、plain与COOP/COEP正例。修复进行中，尚未构建验收。

S154调用方夹具追加（仅cfg(test)，生产DLL不包含）：moli-renderer-v8/src/script_vm/context_scope.rs；moli-renderer-v8/src/script_vm/tests/webidl_fetch/webidl_and_transform_streams.rs；moli-renderer-v8/src/script_vm/tests/webidl_fetch/webidl_and_transform_streams_1.rs；moli-renderer-v8/src/script_vm/tests/webidl_fetch/webidl_and_transform_streams_2.rs；moli-renderer-v8/src/script_vm/tests/indexed_db.rs；moli-renderer-v8/src/script_vm/tests/indexed_db_1.rs；moli-renderer-v8/src/script_vm/tests/indexed_db_2.rs；moli-renderer-v8/src/script_vm/tests/indexed_db_3.rs；moli-renderer-v8/src/script_vm/tests/indexed_db_4.rs；moli-renderer-v8/src/script_vm/tests/indexed_db_5.rs；moli-renderer-v8/src/script_vm/tests/browser_api/crypto_subtle_other.rs；moli-renderer-v8/src/script_vm/tests/browser_api/crypto_subtle_other_1.rs；moli-renderer-v8/src/script_vm/tests/browser_api/crypto_subtle_other_2.rs；moli-renderer-v8/src/script_vm/tests/browser_api/crypto_subtle_other_3.rs；moli-renderer-v8/src/script_vm/tests/browser_api/crypto_subtle_other_4.rs；moli-renderer-v8/src/script_vm/tests/browser_api/crypto_misc.rs；moli-renderer-v8/src/script_vm/tests/browser_api/misc/extracted/window_surface.rs；moli-renderer-v8/src/script_vm/tests/browser_api/web_audio.rs；moli-renderer-v8/src/script_vm/tests/browser_api/structured_clone.rs；moli-renderer-v8/src/runtime/page_vm/tests/websocket/stream.rs；moli-renderer-v8/src/runtime/page_vm/tests/websocket/stream_1.rs；moli-renderer-v8/src/runtime/page_vm/tests/websocket/stream_2.rs；moli-renderer-v8/src/worker/thread/tests/lifecycle/worker_and_fetch_lifecycle/workers.rs；scripts/starbucks-worker-regression.cjs。SAB不再默认公开后，原消费者测试需显式提供原生SAB；不让其ReferenceError掩盖BufferSource/clone/IDB/Atomics实际断言。Worker夹具给可信HTTPS与cross_origin_isolated策略，主VM夹具只提供SAB原生构造器，不改变普通默认Realm。原超限4个测试文件先按完整test边界同目录分片，逐片拼回原文assert通过、最大1246有效行，include_str相对路径保持。未默认重编整套renderer unwind测试依赖图，最终行为以Core/SUT定向回归为证据。

S154策略提交追加：moli-renderer-v8/src/runtime/page_vm/construction.rs（801有效行）、src/script_vm/document_environment.rs、src/script_vm/context_scope.rs。主响应policy在bootstrap后apply_environment_config，已在提交后、doc-start前安装，同时覆盖既有main policy setter。23测试夹具文件已安装stable rustfmt纯解析通过（丢弃stdout、未格式化），未运行Cargo测试；原工具链缺rustfmt未安装组件。crypto测试分片无空行边界曾截在函数内，已按test属性边界重分、拼接文本assert相同且所有分片解析通过。

S154收尾构造合同：手写cssFloat访问器模板带有prototype，而同接口其它原生getter不可构造。已收回至CssStyleDeclarationPrototypeDeclaration共用声明（含原生data=float），无新hook或兼容分支；回归增加getter/setter自有键断言，ACCESSOR构建85431运行。

S154阶段验收20261019：A至F全部已验收，依赖/各阶段失败重试的历史仍保留；只覆盖SAB门槛、CSS24与Navigator两字段。对照生效纠错项完成自查，未复发计数已更新；58/236/8/17/82及原样双轮证据由清单锁定。S152总体仍进行中90%（72未闭合），S15195%不升级。

# S155 40/74同路径iframe核查（20261019）
- 【阶段】：S155；【阶段目标】：核实截图双层javascript URL路径与40/74的关系，采普通/JS URL/延后快照，确认chrome.app及具体成员差；补查用户所述12个Anchor/href的真实槽位与是否完成；本阶段只调查，不改运行时。
- 【前置依赖】：S151既有生产链、S154最终quick；用户提供Moli/Chrome截图并追问同路径关系。
- 【是否可并行】：历史/源码读取可独立；探针冻结后两端采集、差集及报告串行。主线程，无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：Codex155.0.8059.80与当前Moli六场景/三种出生导航路径完成；仅出生前src=JS URL的Chrome子Window无app，后导航保留；当前Anchor374名称序列一致。12a检测已绑定62，7字节SHA等Chrome及当前Moli；74只建1a。整理报告中。
- 【超时时间】：45分钟；【步数上限】：90。
- 【涉及文件】：scripts/iframe-path-probe.mjs；doc/evidence/IFRAME_PATH_CODEX_20261019.json；doc/evidence/IFRAME_PATH_MOLI_20261019.json；doc/evidence/IFRAME_PATH_DIFF_20261019.json；doc/reports/STARBUCKS_IFRAME_PATH_20261019.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md；doc/references/JS_LOG_PROVENANCE.md；PLAN/S-iframe-path.md；PLAN/EXECUTION_PLAN.md；PLAN/AGENTS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。
```text
A历史写入链/原生安装者[已验收]
 -> B同探针普通与双层JS URL采样[依赖A，进行中；失败可重试]
 -> C按Window/Anchor来源及名称逐项比较[依赖B]
 -> D记录确认/推测/未验证，回答用户[依赖C]
```

S155用户干预20261019：用户追问74是否12个a的href校验失败。读取旧注释101行（旧33）仅作线索；从当前同seed轨迹fn131324/frame22106确认12次createElement('a')及特殊字符href归一化，产物交observer ref5349，其槽位绑定62，7字节SHA匹配Chrome和S154最终Moli。74的fn124321/frame14364只创建1个a并push374个字符串成员，不含12a校验前置。新增证据IFRAME_74_PRODUCER_CALLS_20261019.json、IFRAME_74_VS_HREF12_20261019.json，三变体证据IFRAME_VARIANTS_CODEX_20261019.json/IFRAME_VARIANTS_MOLI_20261019.json；全部在doc/evidence。保留74原样回调覆盖/异步交付待查，不因最小fixture成员相同标74载荷通过。

S155已完成100%：IFRAME_PATH_VALIDATION_20261019.json锁定同探针/EXE/seed/轨迹及7份证据；六场景/三变体及12a->pair->observer->62自检通过；来源报告已写，待链接/文档校验限定验收。未修40/74、不升级原样载荷验收。

S151-G续证：S155已解除iframe执行阻塞并确认app出生路径规则/当前Anchor序列，G记80%；不将S155只读调查验收当作40/74产品通过。

S155用户干预 2026-10-19T13:22:55+08:00：继续追问74究竟在哪丢失，目标追加注册/覆盖/实际进入的直接证据及责任界限。阶段重开进行中95%；已定位VMP29真实属性赋值序列，补证后复核再验收。

S155追加根因核查已完成100%：IFRAME_74_CALLBACK_DELIVERY_20261019.json锁定282052注册74、400273覆盖、469179实际128873；原始VMP29源码及共享Window/key已核。清单已更新，已完成而未将40/74产品验收。

S155限定分析验收：A-D及追加回调根因核查已验收100%。同探针/源码opcode/引用链/载荷SHA自检、报告链接、证据哈希及纠错台账自查通过。产品40/74未修复，原样时序责任与恢复后的旧SHA残差保留；临时服务/页面已清理。

# S156 74同名回调的Chrome/Moli调度对照（20261019）
- 【阶段】：S156；【阶段目标】：核实同样xi在真实Chrome的注册/交付顺序，使用同探针对照0ms定时器、双层JS URL、iframe创建/回调链，区分直接碰撞与调度责任；只读调查，不先改原生调度或原seed。
- 【前置依赖】：S155直接覆盖证据；当前用户指出Chrome原样正常，要求解释是否Moli调度问题。
- 【是否可并行】：历史Chrome日志/源码读取可独立；同探针两端运行及按路径源码核对串行。主线程，无子代理。
- 【当前状态】：阻塞（用户要求暂缓74）；【覆盖进度】：70%；【证据】：Chrome详细日志同样有四次Window.xi赋值，排除“只在Moli名字重复”；同探针五模式各三轮完成，链式timer确认Moli交付延后；原Chrome74进入先于覆盖。尚未定位原生错误行，详见S-iframe-scheduling.md。
- 【超时时间】：60分钟；【步数上限】：120。
- 【涉及文件】：scripts/iframe-scheduling-probe.mjs；doc/evidence/IFRAME_SCHEDULING_CODEX_20261019.json；doc/evidence/IFRAME_SCHEDULING_MOLI_20261019.json；doc/evidence/IFRAME_SCHEDULING_DIFF_20261019.json；doc/reports/STARBUCKS_IFRAME_SCHEDULING_20261019.md；PLAN/EXECUTION_PLAN.md；PLAN/S-iframe-scheduling.md；PLAN/AGENTS.md；PLAN/ERRORS-20261018-STARBUCKS.md；doc/references/JS_LOG_PROVENANCE.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。
```text
A核原Chrome重名及原生JS URL排队路径[已验收]
 -> B同探针多轮任务顺序[依赖A，进行中；超时保留现场重试]
 -> C映射原生任务/Realm前置依赖[依赖B]
 -> D区分确定差异/责任边界并记录[依赖C]
```


# S157 40与1原生修复（20261019）

【阶段】：S157；【当前状态】：已验收；【覆盖进度】：100%；【所属子代理】：主线程；【是否主线程完成】：是。
【阶段目标】：按Realm出生路径安装chrome.app，补HTMLAnchorElement.hrefTranslate真实DOMString反射；验证原始40/1载荷及完整来源输入。74暂缓，不改原生调度。
【前置依赖】：S155来源与六路径oracle、S154最终quick；用户20261019要求先40/1。
【是否可并行】：读取可独立；实现、构建和验收必须串行；无子代理。
【超时时间】：150分钟；【步数上限】：240；单次构建30分钟。
【证据】：ANCHOR_CHROME_APP_VALIDATION_20261019.json锁定10产品源码/工具/EXE/DLL/seed/profile及全部证据；最终quick exit0/4m28，6组17路径/375输入/58旧回归/原样C-D双轮1与40 SHA全匹配，轮间仅55，S154以来稳定槽仅1/40变化。 当前Codex缺hrefTranslate，完整375目标以历史Chrome日志验收，直接实时功能对照限制单列。
【涉及文件】：moli-renderer-v8/src/context_bootstrap/chrome_runtime.rs；moli-renderer-v8/src/native_bridge/context_host/child_frames.rs；moli-renderer-v8/src/native_bridge/context_host/child_frames/registry.rs；moli-renderer-v8/src/native_bridge/context_host/child_frames/lookup.rs；moli-renderer-v8/src/native_bridge/context_host/child_documents/bootstrap_commit.rs；moli-renderer-v8/src/native_bridge/context_host/child_frame_navigation/commit.rs；moli-renderer-v8/src/native_bridge/element/resource_elements.rs；moli-renderer-v8/src/native_bridge/element/reflection.rs；scripts/anchor-chrome-app-regression.mjs；scripts/starbucks-worker-regression.cjs；PLAN/EXECUTION_PLAN.md；PLAN/AGENTS.md；PLAN/S-anchor-chrome-app.md；doc/reports/STARBUCKS_ANCHOR_CHROME_APP_20261019.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md；doc/references/MOLI_IMPROVEMENTS.md。超限resource_elements先核实并分片，具体新文件写前登记。

```text
A 调用方/Document与Realm生命周期/成员顺序核对[已验收]
 -> B 原生声明及出生状态修复、定向回归[依赖A]
 -> C quick构建[依赖B，失败可修正重试]
 -> D SUT/Codex路径对照、原样双轮1/40及旧回归[依赖C]
 -> E 证据/限制/维护记录验收[依赖D]
```

用户干预20261019：暂停74调度追踪，转40与1；S156已保留三轮顺序差异与原Chrome进入证据。本阶段不更改S156源码候选。

S157范围追加：resource_elements原2636有效行，按原文连续边界拆为resource_elements/urls.rs、resources.rs、declarations.rs，入口仅3行include；拼接文本assert相同，声明表约1260有效行为内聚元数据。状态重置统一放child_documents/commit.rs提交边界，不改bootstrap_commit/child_frame_navigation签名或调度。

S157 A已验收：确认HTMLAnchorElement实际走Composite声明，text_elements旧声明无调用；完整历史顺序要求toString后hrefTranslate。B原生实现已完成待行为验收：首次Realm冻结Cell，registry刷新保留，真实Navigation/Srcdoc在统一owner提交边界重置；hreftranslate走共用类型/反射/CEReactions。C quick构建83181进行中。整体进行中45%。

S157追加oracle边界：17场景确认app跟随LocalWindow保留/替换；不是每个新Document都重开。registry首次connected frame创建时捕获原生bool，避免延迟materialization前修改src误判；统一owner_transition=Replaced才重置资格（含后续JS字符串导航）。新增chrome属性configurable与Codex一致；源码待第二次quick收口。

C首轮quick exit0/5m08；oracle进一步确认绑定是Window级，在首轮编译期间已精化源码为原生bool及LocalWindow Replaced边界，正在第二轮quick，不能以首轮产物当最终源码验收。17场景oracle已固化。

S157 C已完成并验收：最终quick exit0/4m28s，EXE/DLL均成功；原始尾部ANCHOR_CHROME_APP_BUILD_20261019.log。D开始在最终SUT验证17边界、原始双轮载荷及CSS/Nav/SAB旧回归，当前总65%，无产品源码继续变动。

S157 B/D已验收：6组17路径/375完整串；原样C/D两轮1/40及24/25/30/76全等Chrome，轮间仅55、相对S154稳定槽仅1/40变化；58旧profile表面回归通过。E证据清单/文档核验进行中95%。工具采集A/B分别误取渐进短串/后续普通Window向量，已更正并保留失败证据，产品源码未再改。

S157 E已完成100%：ANCHOR_CHROME_APP_VALIDATION_20261019.json锁定10产品源码/工具/EXE/DLL/seed/profile及全部证据；最终quick exit0/4m28，6组17路径/375输入/58旧回归/原样C-D双轮1与40 SHA全匹配，轮间仅55，S154以来稳定槽仅1/40变化。 待最终链接/清单SHA/源码范围与纠错自查合格后限定验收。

用户干预20261019：询问72与5为何尚未修复、根因是否全部找到。核对现有直接证据：72生产链与差集已确认，最近同探针缺162、多StorageEstimate/onoffline/ononline；安装归属/常量/公开huaibao已修，完整接口缺口尚未逐项闭合。5的producer和输入字段已确认，第0位C3/M2仍未锁定触发条件；不能将来源确认写成根因已全找到。本次补记录不改40/1验收目标，不重新展开74或实施72/5。

S157限定验收100%：98本地文档链接、清单全部源码/二进制/输入/证据SHA、源码范围diff --check、自查与定向/原样回归通过；A-E已验收。自建SUT18615、fixture73813及IAB tab7已清理，用户原标签不动。1以用户启用特性的Chrome历史输入+最终SHA验收，当前Codex共同成员/反射合同与40全路径实时验收分开记录。release/全Cargo/真实外站未验，74及72/5保留未完成边界。

# S158 72与5具体差异来源追查（20261019）
- 【阶段】：S158；【阶段目标】：72闭合原样UA/各层成员输入到载荷的实际差异与每项原生声明/安装/暴露来源；5定位第0位的具体置位语句、参与值和Chrome/Moli差异，不止列API。只调查，不改生产运行时或seed。
- 【前置依赖】：S157最终EXE/DLL和原样C/D；S151 VM记录器、S154 Worker完整差集；用户本轮要求查清72/5。
- 【是否可并行】：72静态声明核查和5日志读取可独立；主线程串行执行，诊断/对照/汇总按依赖先后；无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：BAR_NAV_VALIDATION_20261019.json锁定17源码/工具与EXE/DLL、profile、seed及所有证据；最终quick exit0/3m34，Bar8组/Nav76/Worker236/表面58、popup隔离通过，原样双轮5 SHA匹配且Worker20/16；72只余143/144计数字节，完整API未实施；来源调查已全因果闭合。
- 【超时时间】：150分钟；【步数上限】：240；单个探针20分钟。
- 【涉及文件】：scripts/starbucks-72-5-provenance.cjs；scripts/starbucks-vm-trace.cjs（仅必要时复用或扩定向记录）；doc/evidence/STARBUCKS_72_5_PROVENANCE_20261019.json；doc/reports/STARBUCKS_72_5_PROVENANCE_20261019.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md；doc/references/JS_LOG_PROVENANCE.md；PLAN/EXECUTION_PLAN.md；PLAN/S-starbucks-72-5.md；PLAN/S-starbucks-worker.md；PLAN/AGENTS.md；PLAN/ERRORS-20261018-STARBUCKS.md。新采集证据实际文件名写前追加。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
A 同seed/既有producer/当前产物/记录器核查[进行中]
 -> B 5逐指令与寄存器值反追[依赖A，失败可缩小探针重试]
 -> C 72原样输入及每项声明/Worker安装/暴露链[依赖A，可与B独立，但主线程串行]
 -> D Codex同条件/原样因果核验[依赖B/C，失败保留证据后重试]
 -> E 确定来源/根因/修补边界报告[依赖D]
```

S158工具范围调整：实际新增scripts/starbucks-72-5-provenance.cjs，复用既有instrument而不改原记录器；定向记录VMP134解密后的真实属性名/返回值及VMP49直接写掩码的操作数和目标cell，避免仅查VMP37漏掉合并写入opcode。新证据写doc/evidence/STARBUCKS_72_5_VM_20261019.js、STARBUCKS_72_5_VM_EVENTS_20261019.jsonl、STARBUCKS_72_5_VM_META_20261019.json、STARBUCKS_72_5_WORKER_EVENTS_20261019.jsonl，另汇总完整差集和具体来源。

S158 A已验收/B进行中：当前诊断相对S157仅55/65变化，目标5/72未变；VMP134已确认toolbar/locationbar在Moli为undefined。Chrome原CSV有BarProp.visible和VMP49直接写入，不能只查VMP37。Oracle新IAB2/tab8，155.0.8059.80，六BarProp可见、Blob Worker349/3/30/5/12。新增私有VM单变量toolbar/locationbar/bars/count72实验，证据各用STARBUCKS_72_5_VM_{TOOLBAR,LOCATIONBAR,BARS,COUNT72}_20261019.js及对应_EVENTS/META、WORKER_*_EVENTS，全部doc/evidence；不改标准API或生产源码。

用户干预20261019：指出其他bar也应是BarProp，明确授权一起完善；新增S159原生BarProp完整Window入口修复，六入口toolbar/locationbar/menubar/personalbar/scrollbars/statusbar；前置依赖S158已确认BarProp来源与Codex六对象证据，S158继续72具体输入追查。禁止只改5固定结果。

# S159 六个BarProp Window入口原生补齐（20261019）
- 【阶段】：S159；【阶段目标】：统一补齐toolbar/locationbar/menubar/personalbar/scrollbars/statusbar原生对象、receiver/描述符/替换语义/Realm缓存及活跃/脱离/弹窗可见性；验证原样5。
- 【前置依赖】：S158已确认缺失BarProp两项足以让5全SHA匹配；用户明确授权全部bar一起完善。
- 【是否可并行】：构建可与S158的72静态核查独立；源码/构建/两端验收串行，主线程无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：BAR_NAV_VALIDATION_20261019.json锁定17源码/工具与EXE/DLL、profile、seed及所有证据；最终quick exit0/3m34，Bar8组/Nav76/Worker236/表面58、popup隔离通过，原样双轮5 SHA匹配且Worker20/16；72只余143/144计数字节，完整API未实施；来源调查已全因果闭合。
- 【超时时间】：120分钟；【步数上限】：200；单次构建30分钟。
- 【涉及文件】：moli-renderer-v8/src/context_bootstrap/window_accessors/bar_props.rs；moli-renderer-v8/src/context_bootstrap/window_accessors.rs；moli-renderer-v8/src/context_bootstrap/runtime_state/window_bindings.rs；moli-renderer-v8/src/context_bootstrap/bulk_surface/shell_declarations/shell_00.rs；moli-renderer-v8/src/runtime/browser_context_runtime/auxiliary_window.rs；moli-renderer-v8/src/context_bootstrap/window_runtime/dialogs.rs；moli-renderer-v8/src/native_bridge/context_host/popups/navigation.rs；scripts/bar-prop-regression.mjs；PLAN/EXECUTION_PLAN.md；PLAN/S-bar-props.md；PLAN/AGENTS.md；doc/references/MOLI_IMPROVEMENTS.md；doc/reports/BAR_PROP_REPAIR_20261019.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。
```text
A 全调用者/对象工厂/可见性owner核查[已验收]
 -> B 原生6入口及共享owner状态[依赖A，进行中]
 -> C quick构建[依赖B，失败可修正重试]
 -> D Codex完整合同/原样5双轮与旧回归[依赖C]
 -> E 文档/清单/限定验收[依赖D]
```

用户干预20261019：要求WorkerNavigator共有字段与Window采用同一份传入配置。新增S160共享Navigator profile数字字段修复，已核profile在Worker global scope之前安装，已有快照传递无需重造；当前两个背板分开实现导致Worker硬回退hardwareConcurrency=4、deviceMemory=8。Window与Worker身份/语言按现有BrowserIdentity优先级保持一致，禁止把Worker没有的doNotTrack/maxTouchPoints增加进去。

# S160 WorkerNavigator与Window配置读取一致（20261019）
- 【阶段】：S160；【阶段目标】：共有字段使用同一配置及优先级；提取Window已有数字profile读取供Worker复用，修HC/deviceMemory默认值泄漏；核身份/语言、缺失/非法回退及新建/异步/嵌套快照。
- 【前置依赖】：S158原样72闭合HC4→20与计数244→403；用户明确配置一致；S152已安装原生profile快照。
- 【是否可并行】：与S159源码文件无交集，但主线程串行编辑；同次quick可同时验收；无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：BAR_NAV_VALIDATION_20261019.json锁定17源码/工具与EXE/DLL、profile、seed及所有证据；最终quick exit0/3m34，Bar8组/Nav76/Worker236/表面58、popup隔离通过，原样双轮5 SHA匹配且Worker20/16；72只余143/144计数字节，完整API未实施；来源调查已全因果闭合。
- 【超时时间】：90分钟；【步数上限】：150；单次构建30分钟。
- 【涉及文件】：moli-renderer-v8/src/context_bootstrap/navigator_runtime/navigator/install.rs；scripts/worker-navigator-profile-regression.mjs；PLAN/EXECUTION_PLAN.md；PLAN/S-worker-navigator-profile.md；PLAN/AGENTS.md；doc/references/MOLI_IMPROVEMENTS.md；doc/reports/WORKER_NAVIGATOR_PROFILE_20261019.md；doc/reports/STARBUCKS_DIFFERENCE_STATUS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。
```text
A 共有字段/配置快照/身份优先级核查[已验收]
 -> B 复用同一数字字段读取与回归[依赖A，进行中]
 -> C quick构建[依赖B，与S159同一次构建，失败可重试]
 -> D 共有字段/快照/原样72剩余位差[依赖C]
 -> E 限定验收与剩余接口差集[依赖D]
```

S159 B实现完成，C首轮构建失败E0432/E0599（throw_error导入与未derive Default）；已按已有shared导入/derive修正，未进入行为验收。S160小改合入后重试同一次quick；原始首轮失败保留工具输出，暂无成功构建证据。

S158 B因果已闭合：只在私有VM提供toolbar/locationbar的Codex visible=true，5完整301字节SHA等Chrome；原掩码0→2，对照toolbar VMP49 true|0=1后→3。72只替换计数403时143/144字节已匹配，142字节仍差；新增root68859 opcode确认WorkerNavigator.hardwareConcurrency=4，配置/目标20；同时只替换HC20与计数403后72完整151字节SHA等Chrome，UA与platform无残差。WORKER72-FULL证据保存，原生实现不以固定计数修复。C逐项Native exposure来源映射进行中，整体70%。

S159/S160源码已合入最终quick重试20181：BarProps六入口/原生owner可见性及HC/deviceMemory共享配置读取。两个专项回归脚本已落盘、node --check通过，尚未运行新产物，不能标行为通过。

S159范围追加（弹窗验收阻塞解除）：Runtime.evaluate→window.open→new_related_initial_empty_in_scope→apply_environment_config→initialize_document_settings/ install_shared_buffer_policy再次借同一isolate，引发RefCell panic；尚未执行BarProp getter，独立open最小探针已复现。修复范围精确新增script_vm/document_settings.rs、script_vm/related_page.rs、runtime/page_vm/construction.rs：保留已传入scope安装profile/memory/SAB，Bootstrap纯native设置与普通入Realm设置共用。禁止跳过设置或放宽RefCell。Codex Replaceable setter面对不可配置自有属性静默保留原值；BarProp.visible取活跃LocalWindow，不以同步close请求立即替代frame退休。S159 D进行中，原样5尚未运行新二次源码。

S158来源清单产物追加：doc/evidence/STARBUCKS_72_NATIVE_SOURCES_20261019.json，146已注册构造接口逐项列出ConstructorSpec位置/类型及Worker template/exposure两道门槛；5个GPU常量namespace的Window Data占位、2个RTC缺声明、9个Worker成员缺安装，以及3额外/20移位逐项归类。当前72原样编码取的是层计数之和，不读名称拼接；不能用搬层或固定总数伪装修复。

新增复核断点：普通popup初始env使用DocumentSettings默认值，丢失创建Window私有profile/memory；精确新增租约native_bridge/context_host/popups/renderer_owned.rs，在构造初始env时从合法creator对象捕获快照/字节值。BarProp跨Page从opener直接读取popup内iframe的Window代理被现有SOP路径拒绝（父子origin文本相同、contentDocument可读），不放宽同源校验，单列窗口代理限制；以popup自身Realm执行嵌套bar探针另测实际对象行为。

最终源码补充构建32825进行中：related popup初始env捕获合法creator的profile/memory，不放宽SOP。55项Worker初版已过，扩展高熵身份优先级/同步popup后的76项待最终回归；BarProp主Window和普通iframe实测已有原生对象，popup嵌套测试在自身Realm执行，opener直接跨Page读取子iframe的旧Window代理错误独立记录。

S159最终合同复核：主/子Realm、跨Realm、描述符、替换、品牌、克隆、脱离均已匹配；BarProp原BULK表构造器Kind=Shell，new BarProp错误为NotSupportedError而Chrome为TypeError，须在同序BULK注册点声明Illegal，新增精确租约context_bootstrap/specs/bulk_specs.rs（不移动全局键顺序）。S160最终76断言全部通过，含身份高熵显式优先级、初始popup20/16及4类Worker配置回退；待与最后构建再验整合。

S159/S160原样验收工具租约追加：scripts/starbucks-worker-regression.cjs，增加5完整SHA与原页面/原Worker共有数字字段核验，保留72实际字节并记录剩余差异，不把完整72当通过。长期目标载荷doc/evidence/STARBUCKS_72_TARGET_BYTES_20261019.json从已绑定的Chrome简日志pair导出并校验旧SHA，不能硬改日志值。

S158-S160用户状态追问20261019：询问visible是否基本true及5/72是否已修。普通活动Window/iframe true，脱离/feature-popup false；完成后状态必须分开：5原样双轮已匹配，72配置HC/deviceMemory已修但成员计数244/403仍差，不能把因果实验或局部修复称72通过。最终Bar8组/Nav76/Worker236/表面58以及popup隔离正例均通过，证据已落doc/evidence。

保留路径差异证据追加：doc/evidence/BAR_PROP_POPUP_PROXY_CODEX_20261019.json与BAR_PROP_POPUP_PROXY_MOLI_20261019.json，同表达式对照opener直读popup子iframe属性和popup自身Realm读取。只记录SecurityError差异，根因未定位；不因origin文本相同而放宽SOP，不算BarProp本体8组的通过范围。

S158/S159/S160已完成100%，待最终清单/链接/纠错自查验收：来源两项全因果闭合；5原样双轮SHA等Chrome，Bar8/Nav76/Worker236/表面58及popup隔离继承通过；72仅配置已修、计数字节143/144仍不等，74不改。最终构建CONTRACT exit0/3m34，精确证据与源码清单正在写入BAR_NAV_VALIDATION_20261019.json。跨Page子iframe代理SecurityError有独立两端证据，根因未定位，保留未完成，不以测试路径调整冒充该代理修复。

S158工具在产品修复后更新默认比较基线为STARBUCKS_BAR_NAV_A_20261019.json，所有后续诊断输出加_POST_REPAIR，避免覆盖修复前因果证据。新增本轮计数单变量后验的STARBUCKS_72_5_VM_COUNT72_POST_REPAIR_20261019.js及_EVENTS/META和WORKER_COUNT72_POST_REPAIR_EVENTS，验证当前原生HC已修时仅剩计数。

S158-S160限定验收完成100%：统一清单79项源码/二进制/输入/证据SHA复核、251本地文档链接、17代码文件最大999有效行、定向源码diff --check与纠错台账自查通过；来源全闭合不等于72标准接口通过。S1595原样双轮匹配；S160配置读取76断言及原样20/16匹配。自建SUT37915/fixture54679已停止；IAB自建tab8已不在会话，inventory为空，未操作其它用户浏览器。未替换既有9223服务、未动release/原seed/profile；74/S152父阶段及另记的WindowProxy差异不升级。


## S161 可选Worker启动计数填充（20261019）

- 【阶段】：S161；【阶段目标】：Page传workerGlobalCount，原Worker代码前同步填充真实JS函数，仅数量兼容；不传不改。
- 【前置依赖】：S158/S160配置与计数因果闭合；用户本轮明确授权JS数量填充。
- 【是否可并行】：主线程串行，源码→quick→回归→限定验收；失败修正重试。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：创建/异步加载/嵌套调用方已核，五层计数与脚本新增4成员边界已说明。
- 【超时时间】：120分钟；【步数上限】：180；【涉及文件】：精确文件清单见[S161进度](S-worker-global-count.md)，覆盖PageOptions、DocumentSettings、Realm槽、Worker启动及SDK/协议/回归/手册。
- 【所属子代理】：主线程；【是否主线程完成】：是；无子代理/worktree。


S161源码传递与固定JS填充已落盘；Node/CDP、iframe/popup、同步/异步Dedicated及嵌套快照已接线。语法通过不代表V8行为验收，quick开始，定向回归待新产物。


S161首次quick exit101：E0275默认128层Send/Sync推导溢出，链为Inspector→任务队列→Stylo；按编译器建议在moli-renderer-v8/src/lib.rs增加recursion_limit=256，无unsafe或运行时行为变化，精确租约追加该文件和starbucks/moli-page.cjs。源码不重置，失败日志WORKER_GLOBAL_COUNT_BUILD_20261019.log保留，修正后重试。

S161静态自检：固定JS本体精确填充/既有vvv0保留/拒绝破坏性缩减通过；quick-page旧8断言通过；29个本轮代码文件最大1374有效行，无需拆分。Codex新建临时tab超时，实时oracle未取得，不冒用本机Chrome；当前为显式扩展合同，旧标准Worker oracle仅作历史参考。

S161构建第二次exit101：rustc 0xc0000409异常退出，未产生新源码诊断；峰值可见私有内存约12GB、可用内存约1GB，栈/资源原因未闭合。不清缓存，使用单任务CARGO_BUILD_JOBS=1及RUST_MIN_STACK=33554432沿原quick入口第三次重试，日志另存，不能把该失败当成功。

S161第三次quick exit0/15m45s，WORKER_GLOBAL_COUNT_BUILD_SERIAL_20261019.log；单任务/32MiB编译栈保留既有feature/profile图，EXE/DLL已生成，进入真实SUT回归，尚未标行为通过。

S161首次定向实际30断言已通过，Blob/HTTP/module/嵌套/iframe启动均403，原生成员/JS函数/描述符/huaibao隐藏通过；随后补充popup从opener读取Worker为不可构造，独立探针p.eval也非函数，尚未进入Worker初始化。该WindowProxy路径超出本轮标准Dedicated入口范围，不放宽SOP；原始失败WORKER_GLOBAL_COUNT_INITIAL_20261019.json保留，最终回归将显式记录popup限制，不把它算通过。popup配置捕获源码保留但运行未验。

S161第二次定向35断言通过后低目标负例超时：原安装失败通道只报告bootstrap completion，对即时Blob Worker未交付onerror。已将固定JS调用移到原脚本求值前，错误复用WorkerBootstrapStart::Failed及现有ErrorEvent派发，原代码不执行；不改变其他安装失败分支。阶段仍进行中，65%，进入最终quick重编，原失败证据保留，popup限制另记。

S161调用方租约补充starbucks/moli-st.js（189有效行）：先采未配置的原样对照，再在现有Page配置明确传399，复用真实创建参数验证；该399只属于当前seed夹具，不写入产品默认值，seed更新须复核新增4项。

S161最终错误交付修正版quick exit0/10m22s，WORKER_GLOBAL_COUNT_BUILD_FINAL_20261019.log；重新启动自有SUT26379，完整定向/原样结果待采。此前失败与SERIAL中间构建不替代FINAL验收。

S161 FINAL实测56断言通过，Node/CDP、data/Blob/HTTP/module/依赖/嵌套/iframe、三类低目标onerror、Page隔离/导航/参数拒绝原子性及null关闭均通过。原样DEFAULT已采集且未配置72仍差计数，现starbucks/moli-st.js显式传399，进入实际配置原样双轮验收。

S161已完成100%：FINAL quick exit0/10m22s，56定向/236Worker/58表面/8控制/参数转发8通过，原样DEFAULT/A/B/403四组重新采集；399双轮完整72 SHA匹配Chrome，DEFAULT→399只变72，A/B全77项无变化。实际证据见WORKER_GLOBAL_COUNT_20261019.json、STARBUCKS_COUNT_A/B_20261019.json与WORKER_GLOBAL_COUNT_BUILD_FINAL_20261019.log。源码/输入/二进制/链接清单待最后验收；S161-O实时oracle阻塞、popup/74/完整标准API/release不在本次通过范围。自有SUT26379已停止。

S161用户干预 2026-10-19T17:14:26.584682+08:00：明确不构建release；没有启动release任务。仅静态确认global_count模块及调用不受devtools/debug条件控制，include_str!内嵌JS。release尚无运行证据，不保证未经测试的全平台/全功能结果。

S161/S152调整后目标限定已验收100%：30代码文件最大1374有效行、258本地链接、源码/输入/产物SHA复核、git diff --check通过，实际56/236/58/8及原样双轮证据已锁定WORKER_GLOBAL_COUNT_VALIDATION_20261019.json。Starbucks六条生效纠错模式逐项复核未复发，计数+1；没有构建release，实时oracle/popup/74/完整标准API边界继续保留。由主线程完成，无子代理。


