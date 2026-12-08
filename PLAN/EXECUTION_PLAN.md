# 执行计划

## S351 Linux发布包运行崩溃（20261209）

- 【阶段】：S351；【阶段目标】：定位/修复远端Linux SDK smoke原生崩溃；【前置依赖】：S350发布及用户修复请求；【是否可并行】：必须串行；【当前状态】：进行中；【证据】：Linux构建成功，smoke139/135，具体调用栈待采；见S-ci-sdk-loader.md；【覆盖进度】：15%；【超时时间】：180分钟；【步数上限】：160；【涉及文件】：S-ci-sdk-loader.md；【所属子代理】：主线程；【是否主线程完成】：是。


## S350 提交推送用户公开仓库（20261209）

- 【阶段】：S350；【阶段目标】：审查并公开提交完整可构建源码，正常推送origin/main并验证远端SHA；【前置依赖】：用户明确公开提交授权；【是否可并行】：必须串行；【当前状态】：已验收（推送）；【证据】：源码提交c61dfd156已正常推送origin/main，ls-remote一致；18输入齐备，工作流48129173863已排队，未声明编译完成，见S-public-push.md；【覆盖进度】：100%；【超时时间】：60分钟；【步数上限】：100；【涉及文件】：S-public-push.md及实际暂存清单；【所属子代理】：主线程；【是否主线程完成】：是。


## S349 Node类型注释及GitHub输入（20261209）

- 【阶段】：S349；【阶段目标】：完整成员注释/维护规则及源码上传与CI缺文件检查；【前置依赖】：用户明确授权三项；【是否可并行】：必须串行；【当前状态】：已验收（本地）；【证据】：299/53注释覆盖及AST/裁剪等价、25ignore例、输入故障/YAML/包装检查通过；本地15未索引输入待用户提交，远端CI未跑，见S-node-docs-github.md；【覆盖进度】：100%；【超时时间】：90分钟；【步数上限】：100；【涉及文件】：S-node-docs-github.md；【所属子代理】：主线程；【是否主线程完成】：是。


## S348 独立布局样式字体开关（20261209）

- 【阶段】：S348；【阶段目标】：实现用户确认的三个独立开关及关闭合同；【前置依赖】：S347及默认/返回合同确认；【是否可并行】：必须串行；【当前状态】：已验收（Windows开发版）；【证据】：最终双产物、3x100、旧56/WPT14、SVG5、双后端、EXE/Codex IAB/示例通过；报告RENDERING_OPTIONS_20261209.md，release未编，见S-rendering-options.md；【覆盖进度】：100%；【超时时间】：180分钟；【步数上限】：200；【涉及文件】：S-rendering-options.md完整清单；【所属子代理】：主线程；【是否主线程完成】：是。


## S347 Canvas仅配置返回及音频默认停计算（20261208）

- 【阶段】S347；【阶段目标】原生profile-only输出、typed空值、音频关闭计算、宿主配置/继承及开发验证；【前置依赖】S346及用户确认；【是否可并行】必须串行；【当前状态】已验收（Windows开发版）；【证据】最终quick双产物、3轮各56项、14项定向WPT、双后端回归、Codex IAB形状及示例通过；报告PROFILE_RENDERING_20261208.md，release未编，见S-profile-rendering.md；【覆盖进度】100%；【超时时间】150分钟；【步数上限】160；【涉及文件】S-profile-rendering.md逐项列出；【所属子代理】主线程；【是否主线程完成】是。

## S346 指纹返回与执行后端边界（20261208）

- 【阶段】S346；【阶段目标】源码澄清配置覆盖/后端计算及可关闭入口；【前置依赖】S345和用户补充；【是否可并行】必须串行；【当前状态】已验收（源码澄清）；【证据】Canvas读/写、音频构造、WebGL模拟及DLL字段已核，见S-profile-backend-boundary.md；【覆盖进度】100%；【超时时间】10分钟；【步数上限】15；【涉及文件】S-profile-backend-boundary.md逐项列出；【所属子代理】主线程；【是否主线程完成】是。

## S345 DLL默认基础开关（20261208）

- 【阶段】S345；【阶段目标】layout/scrollbars/resource默认及CLI差异；【前置依赖】用户询问；【是否可并行】必须串行；【当前状态】已验收（源码核对）；【证据】嵌入入口/Config默认/严格PageOptions源码及S345 JSON，见S-dll-defaults.md；【覆盖进度】100%；【超时时间】5分钟；【步数上限】12；【涉及文件】S-dll-defaults.md逐项列出；【所属子代理】主线程；【是否主线程完成】是。

## S344 600KB脚本与VM缓存内存对照（20261208）

- 【阶段】S344；【阶段目标】同字节普通/实际脚本、同Context/新Context/新isolate实测；【前置依赖】S343及用户要求；【是否可并行】必须串行；【当前状态】已验收（受控对照；原生残余未分账）；【证据】同字节普通/真实脚本、冷/热及含直接DLL的12组OS对照完成，报告与证据已落盘；原生残余/30并发未逐项验证，见S-script-memory-compare.md；【覆盖进度】100%；【超时时间】90分钟；【步数上限】90；【涉及文件】S-script-memory-compare.md逐项列出；【所属子代理】主线程；【是否主线程完成】是。

## S343 跨Page独立命令调度（20261208）

- 【阶段】S343；【阶段目标】两层按Page保序、跨Page独立推进及生命周期验收；【前置依赖】S342及用户授权；【是否可并行】必须串行；【当前状态】已验收；【证据】quick双产物通过，新SDK/Core组合三轮各34项通过，Node Worker退出/isolate归零、示例及文档已完成；插件复用及release未编单列，见S-page-concurrency.md；【覆盖进度】100%；【超时时间】120分钟；【步数上限】120；【涉及文件】S-page-concurrency.md逐项列出；【所属子代理】主线程；【是否主线程完成】是。

## S342 单Browser多Page与iframe隔离单位（20261208）

- 【阶段】S342；【阶段目标】源码与当前DLL实测isolate计数；【前置依赖】S341及用户追问；【是否可并行】必须串行；【当前状态】已验收；【证据】当前DLL实测0→30→30（三iframe）→31（Worker）→0，exit0；追加核对Node/DLL同Browser两层命令串行，用户新性能差额未重测；追加800ms Promise跨Page排队探针六组exit0，已验收；见S-isolate-count.md；【覆盖进度】100%；【超时时间】10分钟；【步数上限】25；【涉及文件】S-isolate-count.md逐项列出；【所属子代理】主线程；【是否主线程完成】是。

## S341 最新clean入口CPU与内存来源（20261208）

- 【阶段】S341；【阶段目标】最新release/Walmart/ready即return实测与分配/存活/回收归因；【前置依赖】S340及用户追加；【是否可并行】必须串行；【当前状态】已验收（热点诊断及隔离粒度核对；跨VM差额未验证）；【证据】新入口直接DLL三轮CPU、release30路有效对照及同输入EXE三轮分配/两轮堆图完成，定位字符串解码/GC及闭包缓存；旧VM单isolate多Context与Moli每任务isolate已源码核对，跨VM差额未实测；见S-clean-cpu-memory.md；【覆盖进度】100%；【超时时间】90分钟；【步数上限】95；【涉及文件】S-clean-cpu-memory.md逐项列出；【所属子代理】主线程；【是否主线程完成】是。

## S340 EXE/DLL一致执行与CPU峰值定位（20261208）

- 【阶段】S340；【阶段目标】同配置/拦截/注入/预热位置对照EXE与DLL，定位CPU峰值线程与函数；【前置依赖】S339及用户追加要求；【是否可并行】必须串行；【当前状态】已验收；【证据】EXE/DLL30路正反序、V830目标、原生1107栈及30页冻结空闲对照完成，报告与机器证据已归档，见S-exe-cpu.md；【覆盖进度】100%；【超时时间】120分钟；【步数上限】100；【涉及文件】S-exe-cpu.md逐项列出；【所属子代理】主线程；【是否主线程完成】是。


## S339 实际输入补测与CSS写入优化（20261208）

- 【阶段】S339；【阶段目标】补测当前实际路径与完整脚本备份回放，完成CSS原生分项、最小优化及追加30并发耗时/CPU/内存核对；【前置依赖】S338及用户新要求；【是否可并行】必须串行；【当前状态】已验收；【证据】CSS分项/最终普通双产物与Node/定向及Codex回归/30并发对照与归档完成；未证整体CPU改善，见S-css-write.md；【覆盖进度】100%；【超时时间】120分钟；【步数上限】120；【涉及文件】S-css-write.md逐项列出；【所属子代理】主线程；【是否主线程完成】是。


## S338 稳定子文档读取试验（20261208）

- 【阶段】S338；【阶段目标】实现并验证第一批子文档读取复用，CSS不改；【前置依赖】S337及用户授权；【是否可并行】必须串行；【当前状态】已验收（初始化修复；整体CPU收益未证实）；【证据】扫描缓存已撤回，仅保留方法安装幂等；最终21项/就绪顺序/诊断15项/当前30并发60页及开发双产物与Node通过，见S-stable-child-document.md；【覆盖进度】100%；【超时时间】120分钟；【步数上限】120；【涉及文件】S-stable-child-document.md列出；【所属子代理】主线程；【是否主线程完成】是。

## S337 Web API优化方案（20261208，仅方案）

- 【阶段】S337；【阶段目标】源码核对并交付具体优化、风险和验收方案，不含实现；【前置依赖】S336；【是否可并行】主线程串行；【当前状态】已验收（方案静态复核，未实施）；【证据】doc/reports/WEB_API_OPTIMIZATION_PLAN_20261208.md，见S-api-optimization-plan.md；【覆盖进度】100%；【超时时间】20分钟；【步数上限】20；【涉及文件】S-api-optimization-plan.md列出；【所属子代理】主线程；【是否主线程完成】是。

## S336 简化auditor后的30并发剩余CPU（20261208）

- 【阶段】S336；【阶段目标】验证替换生效并定位残余CPU，修正单点归因；【前置依赖】S335和用户新证据；【是否可并行】必须串行；【当前状态】已验收（API热点定位，未实施性能修复）；【证据】当前auditor30字节/8DC8FE95…A6124，见S-cpu30-simple.md；【覆盖进度】100%；【超时时间】90分钟；【步数上限】100；【涉及文件】S-cpu30-simple.md列出；【所属子代理】主线程；【是否主线程完成】是。

## S335 15并发DLL峰值来源调查（20261208）

- 【阶段】S335；【阶段目标】在15并发实际峰值区分网站JS、Moli/API、GC/调度和网络等待；【前置依赖】S334；【是否可并行】必须串行；【当前状态】已验收（定位/等量对照，未实施CPU抑制）；【证据】等量180页、690成功预热任务、同窗口V8/原生与GC原因、普通产物恢复和15/6回归，见S-cpu15.md及doc/reports/DLL_CPU15_20261208.md；【覆盖进度】100%；【超时时间】150分钟；【步数上限】150；【涉及文件】S-cpu15.md列出；【所属子代理】主线程；【是否主线程完成】是。

## S334 同次 iframe 文档访问刷新去重（20261208）

- 【阶段】S334；【阶段目标】尝试同次contentDocument去重并按实际CPU决定保留或回退；【前置依赖】S333及用户授权；【是否可并行】必须串行；【当前状态】已验收（未证整体收益，已回退并重建）；【证据】104组断言、120页交叉、浏览器oracle、源码按字节恢复、开发EXE/DLL/Node构建和13/15断言回归，见S-frame-refresh.md及doc/reports/IFRAME_REFRESH_20261208.md；【覆盖进度】100%；【超时时间】90分钟；【步数上限】100；【涉及文件】S-frame-refresh.md逐项列出；【所属子代理】主线程；【是否主线程完成】是。

## S333 DLL峰值中的Moli成本（20261208）

- 【阶段】S333；【阶段目标】按用户最终澄清定位Moli额外CPU路径与可优化点，不深入页面JS或保留参数试验；【前置依赖】S332；【是否可并行】主线程串行；【当前状态】已验收（定位与候选评估，优化实现未开始）；【证据】同进程峰值，15页原生阶段计量，1001读取/3025刷新自检；临时源码恢复、普通开发构建和15/6回归通过，见doc/reports/DLL_CPU_PEAK_20261208.md；【覆盖进度】100%；【超时时间】90分钟；【步数上限】110；【涉及文件】S-dll-peak.md逐项记录；【所属子代理】主线程；【是否主线程完成】是。

## S332 DLL内部CPU采样（20261207）

- 【阶段】S332；【阶段目标】5并发直接采样DLL内部JS及原生CPU，判断可控热点；开发版长期提供采样，release剔除，恢复临时符号/feature；【前置依赖】S331与用户纠正；【是否可并行】主线程串行；【当前状态】阻塞（仅磁盘清理自动审批拒绝，功能/调查已验收）；【证据】直接DLL75个任务、三轮内部CPU无丢失、PDB原生取栈与开发双产物已完成，开发45项/release6项、最终构建与剔除已验收，回调关闭前置修正及局部对照通过；详见S-dll-cpu.md；【覆盖进度】95%；【超时时间】120分钟；【步数上限】150；【涉及文件】S-dll-cpu.md逐项列举；【所属子代理】主线程；【是否主线程完成】是。

## S331 五路并发 CPU 热点（20261207）

- 【阶段】S331；【阶段目标】核对临时诊断清理，当前release DLL五并发多轮采样定位CPU热点；【前置依赖】S330普通产物；【是否可并行】主线程串行；【当前状态】阻塞（仅磁盘清理自动审批拒绝，CPU调查已验收）；【证据】release65任务无错、15次native命中、10份EXE CPU profile、忙时窗口和二进制残留审计，见doc/reports/POOL_CPU_20261207.md及S-pool-cpu.md；【覆盖进度】95%；【超时时间】90分钟；【步数上限】100；【涉及文件】PLAN/S-pool-cpu.md列举；【所属子代理】主线程；【是否主线程完成】是。

## S330 并发内存增长定位（20261207）

- 【阶段】S330；【阶段目标】原场景并发复现、确定trace缺陷修正与可量化峰值优化，限定Windows开发版；【前置依赖】S329当前开发产物；【是否可并行】主线程串行测量；【当前状态】阻塞（仅临时文件清理自动审批拒绝，代码/性能已验收）；【证据】普通EXE/DLL/Node构建exit0，原/新各66任务，peak commit1255–1259→892–900MiB，平均-28.70%，CPU均值+1.8%，业务isolate每轮归零；完整验收与未覆盖见doc/reports/POOL_MEMORY_20261207.md；【覆盖进度】95%；【超时时间】150分钟；【步数上限】180；【涉及文件】完整清单见S-pool-memory.md；【所属子代理】主线程；【是否主线程完成】是。

## S329 旧计算核心与宿主通知接入（20261207）

- 【阶段】S329；【阶段目标】执行用户最终确认的Rust完整方案及两个宿主回调；【前置依赖】最终合同已批准；【是否可并行】主线程串行；【当前状态】已验收（Windows开发版及原预热段）；【证据】最终双产物/Node构建exit0，140项native、78项回调、16+1项Rust、14项WPT及20轮原预热段通过；见doc/reports/NATIVE_CHECKSUM_COMPLETE_20261207.md；【覆盖进度】100%；【超时时间】90分钟；【步数上限】100；【涉及文件】完整清单见S-native-checksum-complete.md；【所属子代理】主线程；【是否主线程完成】是。

## S328 旧版完整性核对（20261207）

- 【阶段】S328；【阶段目标】核对旧lib.rs链路及当前迁移范围；【前置依赖】用户指定旧文件；【是否可并行】必须串行；【当前状态】已验收（静态源码核对）；【证据】旧N-API到候选/SHA/Rayon/结果链路及8类迁移差异已写FILE_CHECKSUM_LEGACY_AUDIT_20261207.md；【覆盖进度】100%；【超时时间】10分钟；【步数上限】12；【涉及文件】`doc/reports/FILE_CHECKSUM_LEGACY_AUDIT_20261207.md`、`PLAN/S-legacy-checksum-audit.md`；【所属子代理】主线程；【是否主线程完成】是。

## S327 原生选择与剩余延迟（20261207）

- 【阶段】S327；【阶段目标】解释没有71次后备链却仍耗2.7/3.7秒的样本；【前置依赖】S325/S326最终20轮；【是否可并行】必须串行；【当前状态】已验收（S329承接修复，限定20轮原预热段）；【证据】S329已批准并修正整数识别；20轮前后均1个isolate、首段322–363ms；【覆盖进度】100%；【超时时间】20分钟；【步数上限】25；【涉及文件】`PLAN/S-native-selection-jitter.md`；【所属子代理】主线程；【是否主线程完成】是。

## S326 原生完整区间覆盖核查（20261207）

- 【阶段】S326；【阶段目标】采集真实0起点/END和扫描数量，继续解释native为何未命中；【前置依赖】S325消息分类及用户新增要求；【是否可并行】必须串行；【当前状态】已验收（固定查表及完整覆盖）；【证据】14项Rust和1项文档测试、100项native合同、17项时钟、EXE9项通过，最终DLL DF308C72；【覆盖进度】100%；【超时时间】25分钟；【步数上限】30；【涉及文件】`moli-renderer-v8/src/context_bootstrap/huaibao/checksum.rs`、`PLAN/S-native-range-audit.md`；【所属子代理】主线程；【是否主线程完成】是。

## S325 逐任务身份与线程耗时（20261207）

- 【阶段】S325；【阶段目标】从97次预算消耗定位重复timer及真实耗时来源；【前置依赖】S321/S324分项证据；【是否可并行】必须串行；【当前状态】已验收（未命中分类及72次后备链）；【证据】8轮逐任务、2轮CPU采样、最终100项native合同通过；20轮首段任务均26且0次超过5秒，剩余选择差异由S327核查；【覆盖进度】100%；【超时时间】45分钟；【步数上限】60；【涉及文件】`moli-renderer-v8/src/host/timers.rs`、`moli-renderer-v8/src/host/timers/probe.rs`、`moli-renderer-v8/src/host/timers/advance.rs`、`moli-renderer-v8/src/script_vm/dedicated_worker_client_event_body.rs`、`PLAN/S-timer-task-identity.md`；【所属子代理】主线程；【是否主线程完成】是。

## S324 主文档 Worker 回传与推进分段证据（20261207）

- 【阶段】S324；【前置依赖】主文档限定、S323已撤回；【是否可并行】实现后构建和文档可并行；【当前状态】已验收（仅多轮诊断与日志清理）；【证据】清理后开发EXE/DLL/Node构建exit0，4进程各模式40轮无失败，正常最大32.30ms，时钟17项通过；原始日志已清除，S321现场未修复；【覆盖进度】100%；【超时时间】35 分钟；【步数上限】40；【涉及文件】`moli-trace/src/lib.rs`、`moli-trace/src/runtime_profile.rs`、`moli-time/src/clock.rs`、`moli-renderer-v8/src/host/timers/advance.rs`、`moli-renderer-v8/src/runtime/page_vm/page_clock.rs`、`moli-renderer-v8/src/runtime/page_vm/selected_page_task.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/checksum.rs`、`moli-renderer-v8/src/script_vm/dedicated_worker_client_event_body.rs`、`walmart/moli-dll-fast.js`、`Huaibao/HUAIBAO_CLOCK.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/S-clock-runtime-profile.md`；【所属子代理】主线程；【是否主线程完成】是。

## S323 iframe 原生 Worker 后端继承（20261207）

- 【阶段】S323；【前置依赖】主文档/iframe匹配源码对照确认后端漏接；【是否可并行】实现后构建和文档可并行，运行验收依赖新产物；【当前状态】已撤销（用户限定主文档）；【证据】主文档新增0 isolate/1回传，iframe新增2 isolate/2回传；【覆盖进度】0%；【超时时间】30 分钟；【步数上限】35；【涉及文件】`moli-renderer-v8/src/script_vm/post_parse.rs`、`moli-renderer-v8/src/script_vm/lifecycle.rs`、`moli-renderer-v8/src/native_bridge/identity.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/checksum.rs`、`Huaibao/examples/worker-backends/dll.mjs`、`Huaibao/HUAIBAO_WORKERS.md`、`Huaibao/MOLI_CONFIGURATION.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/S-native-worker-iframe.md`；【所属子代理】主线程；【是否主线程完成】是。

## S322 Worker 时钟同步与 Page 消息互相等待（20261207）

- 【阶段】S322；【前置依赖】本地消息依赖已复现同步超时；【是否可并行】实现后构建和小包测试可并行，整体行为验收依赖新产物；【当前状态】已验收（Windows 开发版，本地消息依赖）；【证据】双产物构建exit0，本地互等6.10ms、串联原生结果6.99ms，时钟17项和Worker WPT14项通过，机器证据S322_WORKER_CLOCK_20261207.json；【覆盖进度】100%；【超时时间】45 分钟；【步数上限】60；【涉及文件】`moli-time/src/clock.rs`、`moli-time/src/clock/synchronization.rs`、`moli-time/src/lib.rs`、`moli-renderer-v8/src/runtime/page_vm/page_clock.rs`、`moli-renderer-v8/src/runtime/page_vm/state.rs`、`moli-renderer-v8/src/runtime/page_vm/construction.rs`、`moli-renderer-v8/src/runtime/page_vm/selected_page_task.rs`、`moli-renderer-v8/src/runtime/owner/scheduler.rs`、`scripts/worker-clock-barrier-regression.cjs`、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/S-worker-clock-barrier.md`；【所属子代理】主线程；【是否主线程完成】是。

## S321 DLL 输入耗时核查（20261207）

- 【阶段】S321；【前置依赖】核对脚本真实加载路径与计时；【是否可并行】产物核对后串行本地对照；【当前状态】已验收（仅导航至预热段，由S329承接）；【证据】截图首次advance(10)耗5932ms；普通Worker同步本地IO等待6秒可使同调用成功耗6025ms，97个timer加24个空闲Worker仅13.69ms，现场Worker具体阻塞内容未确认；【覆盖进度】100%；【超时时间】15 分钟；【步数上限】25；【涉及文件】`PLAN/S-dll-fast-timing.md`、`PLAN/EXECUTION_PLAN.md`、`doc/reports/DLL_FAST_TIMING_20261207.md`；【所属子代理】主线程；【是否主线程完成】是。

## S320 原生后台 Worker 完成通知（20261207）

- 【阶段】S320；【前置依赖】S315 时钟解耦，用户确认去掉结果轮询；【是否可并行】通知实现后构建，文档可并行；【当前状态】已验收（Windows 开发 EXE 与 DLL）；【证据】双产物构建退出 0，原生消息和错误、冻结收消息、导航和关闭取消通过，普通 Worker WPT 14 项通过；【覆盖进度】100%；【超时时间】35 分钟；【步数上限】45；【涉及文件】`moli-renderer-v8/src/context_bootstrap/huaibao/checksum.rs`、`moli-renderer-v8/src/context_bootstrap/worker_host/constructor.rs`、`moli-renderer-v8/src/context_bootstrap/worker_host/dispatch.rs`、`moli-renderer-v8/src/native_bridge/context_host/workers/registration.rs`、`moli-renderer-v8/src/worker/handle.rs`、`moli-renderer-v8/src/page_task_queue/dedicated_worker_client_event.rs`、`moli-renderer-v8/src/script_vm/dedicated_worker_client_event_body.rs`、`moli-renderer-v8/src/script_vm/worker_host_bridge_body.rs`、`moli-renderer-v8/src/service_worker_runtime/host.rs`、`moli-renderer-v8/src/shared_worker_runtime/events.rs`、`Huaibao/HUAIBAO_WORKERS.md`、`Huaibao/examples/worker-backends/dll.mjs`、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/S-native-worker-completion.md`；【所属子代理】主线程；【是否主线程完成】是。

## S319 清理输入分段日志（20261207）

- 【阶段】S319；【前置依赖】用户确认移除 S318 分段日志；【是否可并行】清理后构建、再运行回归；【当前状态】已验收（Windows 开发 EXE 与 DLL）；【证据】双产物构建退出 0，旧环境变量下按下/释放例 2/2，没有日志输出或二进制标记；【覆盖进度】100%；【超时时间】30 分钟；【步数上限】30；【涉及文件】`moli-renderer-v8/src/host.rs`、`moli-renderer-v8/src/host/timers.rs`、`moli-renderer-v8/src/host/timers/advance.rs`、`moli-renderer-v8/src/host/timers/input_diagnostics.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/input/pointer.rs`、`moli-renderer-v8/src/script_vm/element_click/actions.rs`、`.vscode/launch.json`、`Huaibao/HUAIBAO_INPUT.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/S-pointer-timeout-diagnostics.md`；【所属子代理】主线程；【是否主线程完成】是。

## S318 开发版原生输入超时分段诊断（20261207）

- 【阶段】S318；【前置依赖】用户确认当前开发 DLL 仍复现；【是否可并行】实现后构建，文档可并行；【当前状态】已验收（Windows 开发 EXE 与 DLL）；【证据】双产物构建退出 0，2 个正常用例通过；DLL 成功区分排队超时与按下回调阻塞，原错误文本保持；【覆盖进度】100%；【超时时间】30 分钟；【步数上限】35；【涉及文件】`moli-renderer-v8/src/host.rs`、`moli-renderer-v8/src/host/timers.rs`、`moli-renderer-v8/src/host/timers/advance.rs`、`moli-renderer-v8/src/host/timers/input_diagnostics.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/input/pointer.rs`、`moli-renderer-v8/src/script_vm/element_click/actions.rs`、`Huaibao/HUAIBAO_INPUT.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/S-pointer-timeout-diagnostics.md`；【所属子代理】主线程；【是否主线程完成】是。

## S317 布局以外的运行时开销和开发构建（20261207）

- 【阶段】S317；【前置依赖】S316 静态筛查；【是否可并行】独立代码和构建文档可并行，双产物回归依赖构建；【当前状态】已验收（Windows 开发双产物定向）；【证据】最终开发一键构建 exit 0，EXE Worker 回归通过，DLL 资产 21、网络 20 类、时钟 17 项及页面初始化和 WebIDL 通过；【覆盖进度】100%；【超时时间】90 分钟；【步数上限】120；【涉及文件】`AGENTS.md`、`build-windows.bat`、`Huaibao/RELEASE_RESOURCE_USAGE.md`、`bindings/node/index.js`、`moli-embed/src/owner.rs`、`moli-fetch/src/response.rs`、`moli-fetch/src/response_observer.rs`、`moli-fetch/src/request_timing.rs`、`moli-fetch/src/wreq_runtime.rs`、`moli-webapi-declare/src/debug.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/checksum.rs`、`moli-renderer-v8/src/host/timers/advance.rs`、`moli-renderer-v8/src/native_bridge/context_host/mod.rs`、`moli-renderer-v8/src/native_bridge/context_host/host_environment/configuration.rs`、`moli-renderer-v8/src/network/request_client.rs`、`moli-renderer-v8/src/network/response_approval.rs`、`moli-renderer-v8/src/runtime/page_dom/scripts.rs`、`moli-renderer-v8/src/runtime/page_vm/state.rs`、`moli-renderer-v8/src/runtime/page_vm/construction.rs`、`moli-renderer-v8/src/runtime/page_vm/followed_navigation.rs`、`moli-renderer-v8/src/runtime/page_vm/lifecycle.rs`、`moli-renderer-v8/src/script_vm/document_environment.rs`、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/S-runtime-performance.md`；【所属子代理】主线程；【是否主线程完成】是。

## S316 新增运行时路径静态性能筛查（20261207）

- 【阶段】S316；【前置依赖】确认用户指定静态筛查范围；【是否可并行】独立运行时模块可并行阅读，报告依赖核对；【当前状态】已验收（静态筛查）；【证据】当前源码覆盖 11 项路径，默认嵌入依赖图未发现 CDP 协议及服务，报告区分静态事实与性能推测；【覆盖进度】100%；【超时时间】25 分钟；【步数上限】35；【涉及文件】`PLAN/S-static-performance-screening.md`、`doc/reports/STATIC_PERFORMANCE_SCREENING_20261207.md`；【所属子代理】：主线程；【是否主线程完成】：是。

## S315 原生后台 Worker 与页面虚拟时钟解耦（20261207）

- 【阶段】S315；【前置依赖】核对原生任务登记、真实时间轮询及共享 relay；【是否可并行】改动后构建和文档同步可并行，运行依赖新产物；【当前状态】已验收（Windows 开发 EXE 定向）；【证据】旧 EXE 1s 首次推进同步超时，新 EXE 推进 10ms 后冻结期间正确收消息，时钟 34 项通过；【覆盖进度】100%；【超时时间】35 分钟；【步数上限】35；【涉及文件】`moli-renderer-v8/src/context_bootstrap/huaibao/checksum.rs`、`moli-renderer-v8/src/worker/handle.rs`、`moli-renderer-v8/src/native_bridge/context_host/workers/registration.rs`、`Huaibao/HUAIBAO_WORKERS.md`、`Huaibao/examples/worker-backends/cdp.mjs`、`Huaibao/examples/worker-backends/dll.mjs`、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/S-native-worker-clock.md`；【所属子代理】主线程；【是否主线程完成】是。

## S314 正式 DLL 页面 WebIDL 入口（20261206）

- 【阶段】S314；【前置依赖】核对 Window 初始化与现有 dev/release 绑定；【是否可并行】源码落地后构建和示例同步可并行，运行验收依赖两者；【当前状态】已验收（Windows DLL 定向）；【证据】旧 release 复现页面入口缺失，正式版构建 exit 0，新 release 和既有 dev 通过主页面、iframe、函数创建、重排及宿主回归，Core ABI 2；【覆盖进度】100%；【超时时间】35 分钟；【步数上限】35；【涉及文件】`moli-renderer-v8/src/context_bootstrap/huaibao.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug.rs`、`Huaibao/HUAIBAO_WEBIDL_DEBUG.md`、`Huaibao/examples/webidl-debug/host-node.mjs`、`Huaibao/examples/webidl-debug/probe.js`、`Huaibao/examples/README.md`、`Huaibao/README.md`、`Huaibao/AI_QUICKSTART.md`、`Huaibao/HUAIBAO_QUICKSTART.md`、`Huaibao/HUAIBAO_CONTROLS.md`、`Huaibao/MOLI_CONFIGURATION.md`、`doc/references/HUAIBAO_UPDATES.md`、`PLAN/S-release-page-webidl.md`；【所属子代理】主线程；【是否主线程完成】是。

## S313 统一 Huaibao 交付产物命名（20261206）

- 【阶段】S313-B Windows 正式版补验；【前置依赖】S313 命名已验收；【是否可并行】必须串行，先实际构建再加载；【当前状态】已验收；【证据】Windows 正式版一键构建退出 0，DLL 双路径 SHA 相同，ABI 2 和工作流 Windows 包冒烟通过；【覆盖进度】100%；【超时时间】30 分钟；【步数上限】20；【涉及文件】`target/release/huaibao.dll`、`bindings/node/release/build/huaibao.dll`、`bindings/node/release/build/huaibao.node`、`PLAN/S-huaibao-artifact-names.md`；【所属子代理】主线程；【是否主线程完成】是。

- 【阶段】S313；【前置依赖】S312 三平台 Core 与 Node 工作流；【是否可并行】命名同步后并行验证；【当前状态】已验收（本地命名与加载验证）；【证据】Cargo 产物元数据、15 项打包测试、actionlint、Windows 新 addon 默认加载并返回 42，GitHub 实际运行待验证；【覆盖进度】100%；【超时时间】20 分钟；【步数上限】30；【涉及文件】`moli-embed/Cargo.toml`、`.github/workflows/build-core.yml`、`build-windows.bat`、`build-node-windows.bat`、`bindings/node/index.js`、`bindings/node/package.json`、`bindings/node/build-windows.bat`、`bindings/node/build-posix.sh`、`bindings/node/build-package.mjs`、`scripts/release.py`、`scripts/test_release.py`、`Huaibao/RELEASE_RESOURCE_USAGE.md` 及下游示例、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/S-huaibao-artifact-names.md`；【所属子代理】主线程；【是否主线程完成】是。

## S312 停用 GitHub 上游 EXE 与其它旧工作流（20261206）

- 【阶段】S312；【前置依赖】用户要求 GitHub 只构建三平台 Core 和 Node；【是否可并行】归档后验证；【当前状态】已验收（本地校验）；【证据】已原样归档 7 份；只有 build-core 活动，三平台矩阵、actionlint 及 Windows DLL dry-run 均通过；【覆盖进度】100%；【超时时间】12 分钟；【步数上限】25；【涉及文件】.github/workflows 下 7 份旧工作流及对应 .github/disabled-workflows 路径、README.md、Huaibao/RELEASE_RESOURCE_USAGE.md、doc/references/MOLI_IMPROVEMENTS.md、PLAN/S-github-core-only.md、PLAN/EXECUTION_PLAN.md、doc/evidence/S312_GITHUB_CORE_ONLY_20261206.json；【所属子代理】主线程；【是否主线程完成】是。执行路径见阶段记录。

## S311 首批上游运行时修复（20261206）

- 【阶段】S311；【前置依赖】用户批准 S310 首批、可恢复工作区基线；【是否可并行】源域可独立核对，编译需两组完成；【当前状态】已验收（开发版定向，Codex 对照阻塞）；【证据】最终 quick exe、15 项首批、18 项既有、WPT 33 和 registry 7 验证通过；Codex 浏览器阶段阻塞，CSSStyleProperties 历史失败已基线对照；【覆盖进度】100%；【超时时间】40 分钟；【步数上限】95；【涉及文件】PLAN/EXECUTION_PLAN.md、PLAN/S-upstream-first-runtime-20261206.md、doc/references/UPSTREAM_SYNC.md、doc/references/MOLI_IMPROVEMENTS.md、doc/evidence/S311_UPSTREAM_FIRST_RUNTIME_20261206.json；【所属子代理】主线程；【是否主线程完成】是。源文件清单在落点核对后记录。

## S310 官方上游 2026-12-06 增量盘点

- 【阶段】S310；【前置依赖】用户要求盘点供决策，S221/S222 上次对照点；【是否可并行】官方提交和本地检查可独立采集，候选归类依赖两边；【当前状态】已验收（只读盘点）；【证据】592 提交逐条索引，1723 净变化路径、355 与本地变更重叠；当前开发 DLL 复现 Worker 消息顺序与两项命名空间差异；详细盘点见 doc/reports/UPSTREAM_SYNC_20261206.md；【覆盖进度】100%；【超时时间】30 分钟；【步数上限】60；【涉及文件】PLAN/EXECUTION_PLAN.md、PLAN/S-upstream-audit-20261206.md、doc/references/UPSTREAM_SYNC.md、doc/reports/UPSTREAM_SYNC_20261206.md、doc/evidence/UPSTREAM_SYNC_20261206.json、doc/evidence/UPSTREAM_INDEX_20261206.jsonl；【所属子代理】主线程；【是否主线程完成】是。执行路径见阶段记录。

## S309 GitHub 三平台 Core 与 Node 构建（20261206）

- 【阶段】S309；【前置依赖】用户指定 Windows x64、Linux x64、Linux arm64 与 Node 包；【是否可并行】三平台 runner 并行；每个平台编译后打包、实跑和上传；【当前状态】已验收（本地）；【证据】工作流 lint 与 YAML、Git 路径及 Windows 新 Node addon 加载旧有 release Core 实测通过，GitHub 端待首次运行，见 doc/evidence/S309_GITHUB_CORE_NODE_20261206.json；【覆盖进度】100%（交付本地工作流）；【超时时间】25 分钟；【步数上限】50；【涉及文件】.github/workflows/build-core.yml、.gitignore、bindings/node/build-package.mjs、README.md、Huaibao/RELEASE_RESOURCE_USAGE.md、doc/references/MOLI_IMPROVEMENTS.md、doc/evidence/S309_GITHUB_CORE_NODE_20261206.json、PLAN/S-github-core-node-builds.md、PLAN/EXECUTION_PLAN.md；【所属子代理】主线程；【是否主线程完成】是。执行路径见阶段记录。

## S308 开发 DLL 重编和过期编译缓存清理（20261206）

- 【阶段】S308；【前置依赖】用户授权重编和清理旧构建缓存；【是否可并行】只读盘点可与构建并行，删除必须等待构建；【当前状态】已验收；【证据】quick dll exit 0，成功写默认产物，回归通过；清理旧增量 16 个，实增 28.30 GiB，见 doc/evidence/S308_QUICK_DLL_REBUILD_CLEANUP_20261206.json；【覆盖进度】100%；【超时时间】25 分钟；【步数上限】37；【涉及文件】PLAN/EXECUTION_PLAN.md、PLAN/S-quick-dll-rebuild-cleanup.md、doc/evidence/S308_QUICK_DLL_REBUILD_CLEANUP_20261206.json；【所属子代理】主线程；【是否主线程完成】是。执行路径见阶段记录。

## S307 单次 click 和分离按压的事件时间戳（20261206）

- 【阶段】S307；【前置依赖】现有 DLL 与本地测试页，新 DLL 对照依赖 S306；【是否可并行】现有 DLL 试验和 S306 构建可独立；【当前状态】已验收；【证据】现有 release DLL 与新 EXE/DLL 的丢间隔现象复现；新 DLL 分离按压 42.5 ms，见 doc/evidence/S307_HUAIBAO_INPUT_TIMESTAMPS_20261206.json；【覆盖进度】100%；【超时时间】15 分钟；【步数上限】26；【涉及文件】PLAN/S-input-click-timestamps.md、PLAN/EXECUTION_PLAN.md、doc/evidence/S307_HUAIBAO_INPUT_TIMESTAMPS_20261206.json；【所属子代理】主线程；【是否主线程完成】是。执行路径见阶段文档。

## S306 Huaibao WebIDL 分组与原生函数创建（20261206）

- 【阶段】S306；【前置依赖】用户确认分组及文档调整；【是否可并行】实现后可独立检查文档与构建，运行依赖构建；【当前状态】已验收；【证据】quick exe 与新链接 DLL 完成实际验证，原默认 DLL 被正在运行的 Node 占用，新 DLL 提供于 s306 子目录，见 doc/evidence/S306_HUAIBAO_WEBIDL_FUNCTIONS_20261206.json；【覆盖进度】100%；【超时时间】30 分钟；【步数上限】55；【涉及文件】moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug.rs、moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug/create_function.rs、moli-renderer-v8/tests/fixtures/huaibao-webidl-debug.js、scripts/webidl-scope-regression.mjs、Huaibao/HUAIBAO_WEBIDL_DEBUG.md、Huaibao/HUAIBAO_CONTROLS.md、Huaibao/HUAIBAO_QUICKSTART.md、Huaibao/MOLI_CONFIGURATION.md、Huaibao/examples/README.md、Huaibao/examples/webidl-debug/probe.js、Huaibao/examples/webidl-debug/reorder.js、Huaibao/examples/webidl-debug/host-node.mjs、Huaibao/examples/webidl-debug/create-function.js、doc/references/HUAIBAO_UPDATES.md、PLAN/S-huaibao-webidl-functions.md、PLAN/EXECUTION_PLAN.md、doc/evidence/S306_HUAIBAO_WEBIDL_FUNCTIONS_20261206.json；【所属子代理】主线程；【是否主线程完成】是。执行路径见阶段文档。

## S305 本地 JS 响应正文跨 Page 复用核对（20261205）

- 【阶段】S305；【前置依赖】现有 DLL 和本地资源配置；【是否可并行】定位后串行验证；【当前状态】已验收；【证据】现有 release DLL 在两个 Browser 间复用 local.file/localDir 正文，refreshAssets 后读新文件；cacheDir 在最后持有者关闭后重新读取，证据见 doc/evidence/S305_LOCAL_ASSET_REUSE_20261205.json；【覆盖进度】100%；【超时时间】12 分钟；【步数上限】20；【涉及文件】PLAN/EXECUTION_PLAN.md、PLAN/S-local-asset-reuse.md、doc/evidence/S305_LOCAL_ASSET_REUSE_20261205.json；【所属子代理】主线程；【是否主线程完成】是。执行路径见阶段记录。

## S304 原始 JS 文件的 V8 编译缓存试验（20261205）

- 【阶段】S304；【前置依赖】用户指定文件与 S303 现有发布档 V8 库；【是否可并行】编译和计时串行；【当前状态】已验收；【证据】608365 字节输入、200 个样本、前后 SHA256 一致；默认编译 7.21 ms，跨 Isolate 命中 0.36 ms，证据见 doc/evidence/S304_V8_ORIGINAL_SOURCE_CACHE_20261205.json；【覆盖进度】100%；【超时时间】12 分钟；【步数上限】20；【涉及文件】PLAN/EXECUTION_PLAN.md、PLAN/S-v8-original-code-cache.md、doc/evidence/S304_V8_ORIGINAL_SOURCE_CACHE_20261205.json；【所属子代理】主线程；【是否主线程完成】是。执行路径见阶段文档。

## S303 混淆 JS 的 V8 代码缓存验收（20261205）

- 【阶段】S303；【前置依赖】S302 探针与现有发布档 V8 库；【是否可并行】夹具和构建可并行，计时串行；【当前状态】已验收；【证据】两份混淆后约 600 KiB 的约 300 ms 脚本，共 200 个样本，执行后跨 Isolate 缓存省 23.19 ms 和 16.46 ms，证据见 doc/evidence/S303_V8_OBFUSCATED_CACHE_20261205.json；【覆盖进度】100%；【超时时间】20 分钟；【步数上限】35；【涉及文件】PLAN/EXECUTION_PLAN.md、PLAN/S-v8-obfuscated-code-cache.md、doc/evidence/S303_V8_OBFUSCATED_CACHE_20261205.json；【所属子代理】主线程；【是否主线程完成】是。本轮不接入，执行路径见阶段文档。

## S302 600 KiB V8 跨 Isolate 代码缓存试验（20261205）

- 【阶段】S302；【前置依赖】现有发布档 V8 库与编译接口；【是否可并行】采样必须串行，汇总依赖样本通过；【当前状态】已验收；【证据】单进程两份 600 KiB 夹具、192 个样本，执行后缓存命中约省 12.7–13.0 ms，原始 CSV 和复现命令见 doc/evidence/S302_V8_CODE_CACHE_20261205.json；【覆盖进度】100%；【超时时间】15 分钟；【步数上限】25；【涉及文件】PLAN/EXECUTION_PLAN.md、PLAN/S-v8-code-cache-benchmark.md、doc/evidence/S302_V8_CODE_CACHE_20261205.json；【所属子代理】主线程；【是否主线程完成】是。执行路径见阶段文档。


## S301 已启用自动推进的脚本晚发对照（20261205）

- 【阶段】S301；【前置依赖】S300 正式 DLL 与用户提供的三条网络时间；【是否可并行】源码核对与本地探针可并行，汇总依赖两项完成；【当前状态】已验收；【证据】本地 300ms 定时器的请求登记从 348.54ms 降至 7.21ms，有限 CPU 循环开启时仍约 187.90ms；【覆盖进度】100%；【超时时间】10 分钟；【步数上限】12；【涉及文件】`PLAN/EXECUTION_PLAN.md`、`PLAN/S-goto-timing-breakdown.md`；【所属子代理】主线程；【是否主线程完成】是。

## S300 Node DLL 导航耗时拆解（20261205）

- 【阶段】S300；【前置依赖】现有正式 DLL、Node SDK 与本地 HTTP 夹具；【是否可并行】调用链核对与本地探针可并行，汇总依赖两项完成；【当前状态】已验收；【证据】三次取中位：空白导航 6.9ms，延迟响应头、正文、defer、宿主回调及页面脚本分别复现约 308–334ms 导航；【覆盖进度】100%；【超时时间】10 分钟；【步数上限】12；【涉及文件】`PLAN/EXECUTION_PLAN.md`、`PLAN/S-goto-timing-breakdown.md`；【所属子代理】主线程；【是否主线程完成】是。

## S299 trace采集还原规则固化（20261203）

- 【阶段】S299；【阶段目标】将用户确认的八条trace采集还原规则写入根AGENTS.md；【前置依赖】用户明确确认及现有规则核对；【是否可并行】必须串行；【当前状态】已验收；【证据】AGENTS.md:33新增唯一章节，八条规则及关键合同静态断言通过；仅文档，未运行构建或浏览器；【覆盖进度】100%；【超时时间】5分钟；【步数上限】10；【涉及文件】`AGENTS.md`、`PLAN/EXECUTION_PLAN.md`、`PLAN/S-trace-extraction-rules.md`；【所属子代理】主线程；【是否主线程完成】是。执行路径见S-trace-extraction-rules.md。

## S298 新日志独立 collect 脚本（20261203）

- 【阶段】S298；【阶段目标】新建 `webidl-log-1796245496357/operations.js`，保持独立 collectXxx 和 result.xxx 结构；【前置依赖】新日志及 S297 结构；【是否可并行】读取可独立，写入/检查串行；【当前状态】阻塞（部分原输入未记录）；【证据】491行、41独立函数及result字段；语法、采样数量、Node原生消息/流、隔离和JSON断言退出0；旧脚本哈希保持，未运行浏览器；【覆盖进度】67.5%（27/40函数无显式输入缺口）；【超时时间】15 分钟；【步数上限】20；【涉及文件】`Huaibao/examples/webidl-log-1796245496357/operations.js`、`Huaibao/examples/README.md`、`PLAN/S-webidl-5496357.md`、`PLAN/EXECUTION_PLAN.md`、`PLAN/AGENTS.md`；【所属子代理】主线程；【是否主线程完成】是。流程见 S-webidl-5496357.md；不改旧采集文件。

- 用户纠正：原WebGL2代表场景不等价，撤销该项验收；按用户原函数修复，其他缺失原输入的场景不得伪造。

- 最新输入复核：原完整验收撤销；96/215字体配对、10次高熵、42次WebGL和32次WebGL2已做输入回归；13函数仍缺输入。状态保持阻塞，当前脚本restoration.complete=false；证据doc/reports/TRACE_COLLECTOR_REAUDIT_20261203.md，回归scripts/webidl-collector-trace-regression.mjs。

## S297 WebIDL 日志独立 JS（20261203）

- 【阶段】S297；【阶段目标】按用户最终要求交付可在浏览器运行并输出 JSON 的单文件 JS；【前置依赖】用户日志及现有探针函数；【是否可并行】必须串行；【当前状态】阻塞（原trace缺失，按用户指示本轮不再处理）；【证据】`operations.js` 完整性断言 539 操作/555 回调组合，`node --check` 退出 0；【覆盖进度】100%；【超时时间】40 分钟；【步数上限】70；【涉及文件】`Huaibao/examples/webidl-log-1796242050288/operations.js`、`Huaibao/examples/README.md`、`PLAN/S-webidl-log-probe.md`、`PLAN/EXECUTION_PLAN.md`、`PLAN/AGENTS.md`；【所属子代理】主线程；【是否主线程完成】是。
- 用户已明确停止额外页面与对照流程，本地测试服务已停止；独立 JS 未追加浏览器实跑。历史 HTML 实跑不替代该脚本独立运行验收，细节见 S-webidl-log-probe.md。

- 20261203 用户纠正：最终脚本直接调用 API；移除全部日志数据和历史值比较。仅执行静态自检，不重启浏览器流程。

- 当前纯采集版本：语法检查退出 0、12 项自检通过；不内嵌日志、历史值、来源或比较器。未追加浏览器实跑。

- 20261203 用户指定独立 collectXxx 函数和显式 result.xxx 聚合；移除通用测试行格式。

- 当前最终结构：29 个 collectXxx 独立函数，29 个 result.xxx 显式汇总；语法与函数/数据结构/隔离自检通过。未启动浏览器。

## S296 手写 WebIDL trace 补齐（20261203）

- 【阶段】S296；【前置依赖】S295 已确认四项手写绑定缺口；【是否可并行】源码、基线与夹具可独立，新 EXE 完成后运行验收；【当前状态】已验收；【证据】quick exe 退出 0，trace 开关双模式回归退出 0，四项已知缺口有正确的成功及异常记录；【覆盖进度】100%；【超时时间】35 分钟；【步数上限】45；【涉及文件】`moli-webapi-declare/src/callback.rs`、`moli-webapi-declare/src/lib.rs`、`moli-webapi-declare/src/__private.rs`、`moli-webapi-declare/src/trace.rs`、`moli-renderer-v8/src/context_bootstrap/assets/constructor_templates.rs`、`moli-renderer-v8/src/context_bootstrap/events/base.rs`、`moli-renderer-v8/src/context_bootstrap/events/subclasses/constructor.rs`、`scripts/offscreen-canvas-trace-regression.mjs`、`Huaibao/MOLI_CONFIGURATION.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/EXECUTION_PLAN.md`、`PLAN/S-manual-webidl-trace.md`、`PLAN/DEBT.md`；【所属子代理】主线程；【是否主线程完成】是。

## S295 OffscreenCanvas 构造调用 trace（20261203）

- 【阶段】S295；【前置依赖】S294 开发 EXE trace；【是否可并行】源码检查与基线可独立，构建后再测试；【当前状态】已验收；【证据】quick exe 及双 Realm 构造 trace 回归退出 0，另确认四类手写绑定缺口并登记；【覆盖进度】100%；【超时时间】35 分钟；【步数上限】45；【涉及文件】`moli-webapi-declare/src/callback.rs`、`moli-webapi-declare/src/lib.rs`、`moli-webapi-declare/src/trace.rs`、`scripts/offscreen-canvas-trace-regression.mjs`、`PLAN/S-offscreen-canvas-trace.md`、`PLAN/EXECUTION_PLAN.md`、`PLAN/DEBT.md`、`Huaibao/MOLI_CONFIGURATION.md`、`doc/references/MOLI_IMPROVEMENTS.md`；【所属子代理】主线程；【是否主线程完成】是。

## S294 Worker 原生 trace 与 console 核对（20261203）

- 【阶段】S294；【前置依赖】S293 开发 EXE；【是否可并行】源码核对与同进程两类日志验证可独立；【当前状态】已验收；【证据】真实 Blob Worker 的 `TextEncoder.encode`、`setTimeout`、`postMessage` 均写入 WebIDL 日志，console 内容按 Worker CDP session 正常交付；【覆盖进度】100%；【超时时间】10 分钟；【步数上限】12；【涉及文件】`PLAN/EXECUTION_PLAN.md`、`PLAN/S-worker-trace.md`；【所属子代理】主线程；【是否主线程完成】是。

## S293 JS 递归栈溢出恢复（20261202）

- 【阶段】S293；【前置依赖】S292 的 Worker 崩溃线索与开发构建；【是否可并行】源码和回归准备可并行，构建完成后才能验收；【当前状态】已验收；【证据】quick exe 退出 0，主 Window、经典和模块 Blob Worker 均捕获 RangeError 后继续执行，时钟跳读 12 项、iframe 就绪两项通过；【覆盖进度】100%；【超时时间】35 分钟；【步数上限】50；【涉及文件】`moli-renderer-v8/src/v8_platform.rs`、`moli-renderer-v8/src/render_runtime.rs`、`moli-renderer-v8/src/worker/thread/state.rs`、`scripts/js-stack-overflow-regression.mjs`、`PLAN/S-js-stack-recovery.md`、`PLAN/EXECUTION_PLAN.md`、`doc/references/MOLI_IMPROVEMENTS.md`；【所属子代理】主线程；【是否主线程完成】是。

## S292 Blob Worker 原生栈溢出复测（20261202）

- 【阶段】S292；【阶段目标】用现有开发 EXE 验证用户脚本是否回传及触发原生栈溢出；【前置依赖】本地开发 EXE 和本地 Blob Worker；【是否可并行】先验证基本回传，再对比完整脚本和独立递归；【当前状态】进行中；【证据】已核对待测 EXE 路径及 SHA-256；【覆盖进度】20%；【超时时间】5 分钟；【步数上限】12；【涉及文件】`PLAN/EXECUTION_PLAN.md`、`PLAN/S-worker-stack-repro.md`、`doc/evidence/20261202-worker-stack-repro.md`；【所属子代理】主线程；【是否主线程完成】是。

## S291 注册页响应交付定位（20261202）

- 【阶段】S291；【阶段目标】验证点击后的响应体交付和界面变化，定位首个有证据的差异；【前置依赖】现有 Moli 注册页可操作；【是否可并行】先挂监听再触发，现场证据不足时独立运行本地双端对照；【当前状态】阻塞；【证据】现场复点后仍停在邮箱页，未匹配可用性请求；本地跨产物对照输出相同，独立 Moli CLI 未进入原表单，监听窗口内原注册目标未再次出现；【覆盖进度】100%；【超时时间】20 分钟；【步数上限】25；【涉及文件】`PLAN/EXECUTION_PLAN.md`、`PLAN/S-signup-response.md`、`doc/evidence/20261202-signup-response.md`；【所属子代理】主线程；【是否主线程完成】是。

## S290 iframe 子文档就绪状态修复（20261202）

- 阶段 S290。前置依赖为本地 iframe 基线和 HTML 解析规范。先修初始状态，再构建和验收。当前已验收（Moli 本地回归），覆盖进度 100%。旧 EXE 回归退出 1，新开发 EXE 构建及 HTTP iframe、srcdoc 回归均退出 0。Codex 浏览器对照因连接超时阻塞。超时 25 分钟，步数上限 30。涉及 `child_documents/commit.rs`、`scripts/iframe-ready-state-regression.mjs`、`PLAN/S-iframe-ready-state.md`、`PLAN/EXECUTION_PLAN.md` 和 `doc/references/MOLI_IMPROVEMENTS.md`。主线程完成。

## S289 常驻 EXE 与 Node DLL 调用成本估算（20261202）

- 【阶段】：S289；【阶段目标】：以现有 DLL 池数据和本机微基准估算常驻 Rust EXE 的收益；【前置依赖】：S285/S286 已验收产物；【是否可并行】：源码核对与微基准可并行；【当前状态】：已验收；【证据】：两轮各 800 次，命名管道往返 P50 0.040/0.041 ms，正式 DLL 空值求值 P50 0.081/0.079 ms；无 EXE 端到端实测；【覆盖进度】：100%；【超时时间】：10 分钟；【步数上限】：12；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-resident-exe-overhead.md`；【所属子代理】：主线程；【是否主线程完成】：是。

## S288 正式 DLL 宿主 WebIDL 控制（20261202）

- 【阶段】：S288；【阶段目标】：正式 DLL 通过宿主原生命令为当前 Window 配置 WebIDL，开发页面用法照常；【前置依赖】：S224/S266/S281、用户指定源码接入且不编译；【是否可并行】：原生绑定、宿主调用及文档有接口依赖，串行；【当前状态】：已验收（源码与静态范围）；【证据】：18 个 Rust 文件语法、Node 宿主替代传输、示例语法及文档检查通过；依用户指示未编译或运行新 DLL；【覆盖进度】：100%；【超时时间】：30 分钟；【步数上限】：75；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-host-webidl.md`、`moli-webapi-declare/src/{lib.rs,__private.rs,debug.rs}`、`moli-webapi-declare-derive/src/expand/callbacks.rs`、`moli-renderer-v8/src/context_bootstrap/{huaibao.rs,exposed_interfaces/materialize.rs,exposed_interfaces/template_registry.rs,exposed_interfaces/mod.rs,huaibao/webidl_debug.rs,huaibao/webidl_debug/reorder.rs}`、`moli-renderer-v8/src/runtime/{page_surface/commands.rs,page_state.rs,page_commands.rs,page_vm/page_callback_task_completion.rs}`、`moli-renderer-v8/src/devtools/command/nested.rs`、`moli-renderer-v8/src/script_vm/context_scope.rs`、`moli-core/src/runtime/embed_support.rs`、`moli-embed/src/owner.rs`、`bindings/node/index.js`、`bindings/node/index.d.ts`、`scripts/huaibao-host-sdk-regression.cjs`、`Huaibao/HUAIBAO_WEBIDL_DEBUG.md`、`Huaibao/HUAIBAO_CONTROLS.md`、`Huaibao/README.md`、`Huaibao/examples/README.md`、`Huaibao/examples/webidl-debug/host-node.mjs`、`doc/references/HUAIBAO_UPDATES.md`；【所属子代理】：主线程；【是否主线程完成】：是。

## S287 正式 DLL 裁剪与导出审计（20261202）

- 【阶段】：S287；【阶段目标】：核对 S285 正式 DLL 对外协议、PE 导出和主要链接体积；【前置依赖】：S285 release DLL；【是否可并行】：产物、依赖图、ABI 与运行监听探针可并行；【当前状态】：已验收；【证据】：ABI 303 项通过，无监听；实际 517 项导出含 14 Inspector 和 7 CRDTP，独立 MSVC 白名单回归失败；【覆盖进度】：100%；【超时时间】：15 分钟；【步数上限】：30；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-release-cut-audit.md`、`PLAN/DEBT.md`、`doc/evidence/S287_RELEASE_CUT_AUDIT_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。

## S286 Browser 池 CPU 峰值与并行度对照（20261202）

- 【阶段】：S286；【阶段目标】：复用 S285 负载并测量进程/整机 CPU，增加 20/24 槽及限定 8 个逻辑处理器的对照；【前置依赖】：S285 双 DLL 和池负载；【是否可并行】：源码/拓扑核对可与夹具准备并行，各性能进程串行；【当前状态】：已验收；【证据】：52 个进程与 24,800 轮通过；正式重建 16→32 槽约 194→194 任务每秒，进程峰值 27%→56%，整机峰值 41%→87%；16 槽限 8 逻辑处理器吞吐约 139；【覆盖进度】：100%；【超时时间】：15 分钟；【步数上限】：35；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-dll-pool-cpu.md`、`scripts/bench-embed-pool.cjs`、`scripts/bench-embed-pool.py`、`doc/evidence/S286_DLL_POOL_CPU_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。

## S285 DLL Browser 池与 Page 重用实测（20261202）

- 【阶段】：S285；【阶段目标】：同进程每槽一个 Browser/一个工作 Page，测开发/正式 DLL 的并发、内存峰值与 `reset`/重建，拆分 Page 创建成本；【前置依赖】：S284 计时、用户授权正式构建；【是否可并行】：基准夹具和发布构建可并行，吞吐和峰值按进程串行采样；【当前状态】：已验收；【证据】：release DLL 构建退出 0，40 组进程、7,320 轮通过；正式版 32 槽峰值提交量重建 1183 / reset 1289 MiB，热建空白 Page 10.101 → 6.592 ms，详见 S285_DLL_POOLED_PAGE_20261202.json；【覆盖进度】：100%；【超时时间】：90 分钟；【步数上限】：130；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-dll-pooled-page.md`、`scripts/bench-embed-pool.cjs`、`scripts/bench-embed-pool.py`、`doc/evidence/S285_DLL_POOLED_PAGE_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。

## S284 DLL 浏览器和页面创建计时（20261202）

- 【阶段】：S284；【阶段目标】：区分 DLL 装载、宿主 Browser 创建及 Page 冷热耗时；【前置依赖】：S283 开发 DLL 和 S278 历史测量；【是否可并行】：源码和产物核对可并行，子进程基准串行；【当前状态】：已验收；【证据】：24 个独立进程，开发 DLL 0.12 ms 热建 Browser、16.15 ms 首建 Page、10.13 ms 热建 Page，独立测得一次 DLL 加载 516 ms 及其后建立 Browser 0.695 ms；【覆盖进度】：100%；【超时时间】：15 分钟；【步数上限】：30；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-dll-browser-page-timing.md`、`doc/evidence/S284_DLL_CREATE_TIMING_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。

## S283 自动推进分批与调度优化（20261202）

- 【阶段】：S283；【阶段目标】：修复自动推进预算耗尽停滞并减少 Window 期限切换成本，构建与验证开发 EXE 和 DLL；【前置依赖】：S282 基线、用户授权；【是否可并行】：必须串行实施、联编，双入口验收可分别执行；【当前状态】：已验收；【证据】：quick all 退出 0，EXE/DLL 均通过 10,010 回调跨批验证，Rust 7/7，时钟跳读 12/12；DLL 8,000 个错开期限 912.7 → 583.0 ms，链式 953.7 → 529.65 ms，见 S283_AUTO_CLOCK_20261202.json；【覆盖进度】：100%；【超时时间】：60 分钟；【步数上限】：95；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-auto-clock-repair.md`、`moli-time/src/clock.rs`、`moli-time/src/lib.rs`、`moli-renderer-v8/src/runtime/page_vm/page_clock.rs`、`Huaibao/HUAIBAO_CLOCK.md`、`scripts/auto-clock-regression.mjs`、`doc/references/MOLI_IMPROVEMENTS.md`、`doc/evidence/S283_AUTO_CLOCK_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。

## S282 自动推进定时器吞吐核查（20261202）

- 【阶段】：S282；【阶段目标】：用当前开发 DLL 建立大量 `setTimeout` 的基线，核对任务预算边界和优化落点；【前置依赖】：S281 开发 DLL；【是否可并行】：源码核对与基线采样可并行，预算复测和收尾依赖基线；【当前状态】：已验收；【证据】：[S282 样本与诊断](S-auto-clock-throughput.md)，27 批顺序断言通过，10,010 个回调停在 9,999 个且超过 5 秒仍冻结；【覆盖进度】：100%；【超时时间】：20 分钟；【步数上限】：30；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-auto-clock-throughput.md`；【所属子代理】：主线程；【是否主线程完成】：是。

## S281 宿主 Cookie、独立时区及 WebIDL 原型编辑（20261202）

- 【阶段】：S281；【阶段目标】：从宿主字符串批量写 Cookie、恢复逐 Page 时区、提供开发版 WebIDL 原型编辑，并构建 quick EXE 和 DLL；【前置依赖】：S280、S276-T 调查、用户明确确认；【是否可并行】：三条源码边界可分别核查，联编与共用测试串行；【当前状态】：已验收；【证据】：quick all 双产物、DLL 首请求 Cookie、并行 Page/iframe/Worker 时区和 EXE/DLL WebIDL 顺序、描述符与原生外观均通过；【覆盖进度】：100%；【超时时间】：90 分钟；【步数上限】：160；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-embed-cookie-timezone-webidl.md`、`moli-core/src/runtime/embed_support.rs`、`moli-embed/src/owner.rs`、`bindings/node/index.js`、`bindings/node/index.d.ts`、`moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug.rs`、`moli-renderer-v8/src/script_vm/document_settings.rs`、`Cargo.lock`、`moli-time/Cargo.toml`、`moli-time/src/lib.rs`、`moli-time/src/clock.rs`、`moli-time/src/page_timezone.rs`、`moli-core/Cargo.toml`、`moli-browser-profile/src/page_options.rs`、`moli-renderer-v8/src/context_bootstrap.rs`、`moli-renderer-v8/src/context_bootstrap/date_locale_runtime.rs`、`moli-renderer-v8/src/context_bootstrap/date_locale_runtime/bindings.rs`、`moli-renderer-v8/src/context_bootstrap/date_locale_runtime/date.rs`、`moli-renderer-v8/src/context_bootstrap/date_locale_runtime/date/constructor.rs`、`moli-renderer-v8/src/context_bootstrap/date_locale_runtime/date/parse_input.rs`、`moli-renderer-v8/src/context_bootstrap/date_locale_runtime/date/prototype.rs`、`moli-renderer-v8/src/context_bootstrap/date_locale_runtime/intl.rs`、`moli-renderer-v8/src/context_bootstrap/date_locale_runtime/intl/locales.rs`、`moli-renderer-v8/src/context_bootstrap/date_locale_runtime/overrides.rs`、`moli-renderer-v8/src/context_bootstrap/exposed_interfaces/mod.rs`、`moli-renderer-v8/src/context_bootstrap/exposed_interfaces/materialize.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug/reorder.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug/reorder/bindings.rs`、`moli-renderer-v8/src/script_vm/post_parse.rs`、`moli-renderer-v8/src/script_vm/related_page.rs`、`moli-renderer-v8/src/worker/thread/bootstrap.rs`、`Huaibao/HUAIBAO_CONTROLS.md`、`Huaibao/MOLI_CONFIGURATION.md`、`Huaibao/HUAIBAO_WEBIDL_DEBUG.md`、`Huaibao/examples/README.md`、`Huaibao/examples/webidl-debug/reorder.js`、`Huaibao/examples/host-controls/cookie-timezone-node.mjs`、`doc/references/HUAIBAO_UPDATES.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`doc/evidence/S281_EMBED_SURFACES_20261202.json`、`PLAN/DEBT.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：Cookie jar 和逐 Page 环境 → WebIDL 原生函数与描述符 → 文档与验收夹具 → 开发 EXE 和 DLL → 本地回环、Realm 与对象表面验收。失败可重试。

## S280 Page HTTP 超时、重试和最终失败通知（20261202）

- 【阶段】：S280；【阶段目标】：逐请求的正则配置、原生真实时间超时、安全重试和宿主最终失败通知；【前置依赖】：用户确认最终合同、S276 的控制通道、S277 开发验证；【是否可并行】：实现、SDK 和回归按接口串行；【当前状态】：已验收；【证据】：标准路径 quick EXE 成功，真实回环两次通过，CDP/BiDi、SDK、74 示例静态及宿主类型检查通过，见 S280_PAGE_HTTP_POLICY_20261202.json。DLL 未重建或运行；【覆盖进度】：100%；【超时时间】：60 分钟；【步数上限】：120；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-http-request-policy.md`、`moli-fetch/src/client.rs`、`moli-fetch/src/interception.rs`、`moli-fetch/src/wreq_transport.rs`、`moli-fetch/src/wreq_runtime.rs`、`moli-fetch/src/runtime/wreq_integration.rs`、`moli-embed/src/options.rs`、`moli-embed/src/control.rs`、`moli-embed/src/owner.rs`、`bindings/node/index.js`、`bindings/node/index.d.ts`、`Cargo.lock`、`moli-fetch/Cargo.toml`、`moli-fetch/src/lib.rs`、`moli-fetch/src/page_http.rs`、`moli-fetch/src/request.rs`、`moli-fetch/src/runtime.rs`、`moli-core/src/runtime/mod.rs`、`moli-renderer-v8/src/network/interception.rs`、`moli-renderer-v8/src/network/resource_reuse.rs`、`Huaibao/HUAIBAO_NETWORK.md`、`Huaibao/HUAIBAO_CONTROLS.md`、`Huaibao/MOLI_CONFIGURATION.md`、`Huaibao/examples/README.md`、`Huaibao/examples/host-controls/embed.rs`、`Huaibao/examples/host-controls/http_policy.rs`、`Huaibao/examples/host-controls/network-policy-node.mjs`、`scripts/huaibao-docs-check.mjs`、`scripts/huaibao-host-sdk-regression.cjs`、`doc/references/HUAIBAO_UPDATES.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`doc/evidence/S280_PAGE_HTTP_POLICY_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：追踪 native 调用 → 配置和按次计时 → SDK 通知 → 开发 EXE、真实回环与类型检查。定向失败可重试。

## S279 DLL 重置与重建内存对照（20261202）

- 【阶段】：S279；【阶段目标】：用同一开发 DLL 测量两种 Page 回收方式的内存走势、进程峰值与隔离实例回收；【前置依赖】：S277/S278；【是否可并行】：源码核对与夹具准备独立，基准进程串行；【当前状态】：已验收；【证据】：同一开发 DLL 的 640 热轮加 800 延长热轮通过，进程峰值中位 66.567/61.326 MiB，最终 isolate 均为 0；【覆盖进度】：100%；【超时时间】：15 分钟；【步数上限】：25；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-dll-reset-memory.md`、`doc/evidence/S279_DLL_RESET_MEMORY_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：确认 DLL 和生命周期 → 同夹具有界循环、进程内存采样、实例计数 → 区分瞬时峰值、长期残留和实际未覆盖项。采样或夹具失败可重试。

## S278 DLL 热创建耗时口径复核（20261202）

- 【阶段】：S278；【阶段目标】：拆分 S277 的重建耗时，并用 S275 同口径复测新 DLL 的首次与热轮；【前置依赖】：S275、S277；【是否可并行】：旧证据核对和复测准备可并行，采样按独立进程串行；【当前状态】：已验收；【证据】：S278 同口径四组 16 个进程复测，空配置和文件指纹的热创建为 7.988/8.035 ms，首建为 14.217/14.248 ms，证据哈希与 S277 一致；【覆盖进度】：100%；【超时时间】：10 分钟；【步数上限】：15；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-dll-create-recheck.md`、`doc/evidence/S278_DLL_CREATE_RECHECK_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：核对上一轮分项 → 重跑同配置的首轮/热轮 → 核对 DLL 哈希并比较。失败可重试。

## S277 开发 DLL 重置与销毁重建耗时对照（20261202）

- 【阶段】：S277；【阶段目标】：使用本轮构建的 DLL 测量 `reset()` 与 `close() + newPage()` 在同一配置的热轮差别；【前置依赖】：S276 和用户明确要求编译 DLL；【是否可并行】：准备基准与构建可并行，运行依赖新 DLL；【当前状态】：已验收；【证据】：quick DLL 与实际 Node 冒烟通过，4 进程、200 组热轮三路径对照。空白 9.568/9.740 ms，已使用 10.065/10.808 ms，见 S277_DLL_RESET_BENCHMARK_20261202.json；【覆盖进度】：100%；【超时时间】：40 分钟；【步数上限】：40；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-dll-reset-benchmark.md`、`doc/evidence/S277_DLL_RESET_BENCHMARK_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：构建 quick DLL（同时准备本地夹具） → 真 DLL 功能冒烟 → 空白及已运行页面同配置配对计时 → 鉴别差额及量级。构建或回环失败可分别重试。

## S276 Page 会话重置与主文档事前批准（20261202）

- 【阶段】：S276；【阶段目标】：保留 Page 句柄完成隔离重置、支持确定性的主文档事前批准、按导航控制 Referer；原生独立时区另见 S276-T；【前置依赖】：S273/S274/S275 及用户确认重置合并、仅 true 放行；【是否可并行】：重置和导航审批内部可独立，公开 SDK 与回归需等原生合同；【当前状态】：已验收；【证据】：开发 EXE、真实回环、既有功能回归、SDK 严格判断、文档与宿主包类型检查通过，见 S276_RESET_AND_APPROVAL_20261202.json。正式 DLL 未编译或运行；【覆盖进度】：100%；【超时时间】：120 分钟；【步数上限】：145；【涉及文件】：`moli-embed/src/owner.rs`、`moli-embed/src/control.rs`、`moli-core/src/runtime/embed_support.rs`、`bindings/node/index.js`、`bindings/node/index.d.ts`、`PLAN/EXECUTION_PLAN.md`、`PLAN/S-page-reset-and-approval.md`、`moli-fetch/src/navigation_approval.rs`、`moli-fetch/src/lib.rs`、`moli-fetch/src/client.rs`、`moli-fetch/src/interception.rs`、`moli-renderer-v8/src/network/response_approval.rs`、`moli-renderer-v8/src/network/request_client.rs`、`moli-renderer-v8/src/network/interception.rs`、`moli-renderer-v8/src/network/mod.rs`、`moli-renderer-v8/src/runtime/page_vm/followed_navigation.rs`、`moli-renderer-v8/src/runtime/page_vm/followed_navigation/tests.rs`、`moli-renderer-v8/src/runtime/page_surface/commands.rs`、`moli-renderer-v8/src/runtime/owner.rs`、`moli-renderer-v8/src/runtime/page_commands.rs`、`moli-renderer-v8/src/devtools/command/nested.rs`、`moli-renderer-v8/src/native_bridge/context_host/navigation.rs`、`moli-renderer-v8/src/context_bootstrap.rs`、`moli-renderer-v8/src/context_bootstrap/navigation_restore.rs`、`moli-renderer-v8/src/script_vm/child_frame_runtime.rs`、`Huaibao/HUAIBAO_NETWORK.md`、`Huaibao/HUAIBAO_CONTROLS.md`、`Huaibao/MOLI_CONFIGURATION.md`、`Huaibao/examples/README.md`、`Huaibao/examples/host-controls/embed.rs`、`Huaibao/examples/host-controls/reset_approval.rs`、`Huaibao/examples/host-controls/reset-node.mjs`、`scripts/huaibao-host-sdk-regression.cjs`、`doc/references/HUAIBAO_UPDATES.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`doc/evidence/S276_RESET_AND_APPROVAL_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S276-T 原生独立时区；【阶段目标】：并发 Page 与 Worker 独立 Date/Intl 默认时区；【前置依赖】：S273 时区缺陷证据；【是否可并行】：独立于会话隔离与正文批准；【当前状态】：已验收；【证据】：S281 使用历史逐 Page 实现，EXE/DLL 构建和实际 DLL 的 Date/Intl、iframe 与 Dedicated Worker 读回通过；【覆盖进度】：100%；【超时时间】：待选择 V8 实施路径；【步数上限】：待选择 V8 实施路径；【涉及文件】：`PLAN/S-page-reset-and-approval.md`、`PLAN/EXECUTION_PLAN.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：核对用户确认与原生生命周期 → 配置准备及 Page 会话替换 / 原生主文档延期提交 → SDK → 回环、开发 EXE 和宿主接口验收。并行部分共享文件串行编辑，失败可在本地重试。

## S275 DLL Page 创建基线与 reset 成本核查（20261202）

- 【阶段】：S275；【阶段目标】：区分 DLL 首次创建、连续创建、指纹配置及资产缓存的成本，明确干净 reset 可节省的部分；【前置依赖】：S274 与现有开发 DLL；【是否可并行】：源码核查可与基准并行，基准子进程串行；【当前状态】：已验收；【证据】：四组 16 个独立进程共 336 轮。首建中位约 13.75–15.30 ms，重复创建约 7.89–8.24 ms，见 S275_DLL_PAGE_CREATE_BASELINE_20261202.json；【覆盖进度】：100%；【超时时间】：15 分钟；【步数上限】：25；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-dll-page-create-baseline.md`、`doc/evidence/S275_DLL_PAGE_CREATE_BASELINE_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：确认已有 DLL 能运行 → 独立进程对照首次/重复创建及 profile 缓存 → 按隔离合同解释 reset 与 newPage 的成本。基准失败可在独立进程重试。

## S274 正文决策与 Page 清理核查（20261202）

- 【阶段】：S274；【阶段目标】：确认现有正文回调顺序、拒绝时本地/网络副作用与 Page 清理接口的可用范围；【前置依赖】：S271 与 S273；【是否可并行】：接口扫描与两段响应夹具独立；【当前状态】：已验收；【证据】：回环证实完整正文前已有脚本请求与已写 Cookie，现有 SDK 无同句柄的整页清理接口，见 S274_RESPONSE_APPROVAL_AUDIT_20261202.json；【覆盖进度】：100%；【超时时间】：10 分钟；【步数上限】：20；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-response-approval-audit.md`、`doc/evidence/S274_RESPONSE_APPROVAL_AUDIT_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：读取现有宿主合同与网络提交顺序（可并行） → 回环实测两段响应在 EOF 前的动作 → 核对建议的原生正文放行与会话清理边界。本轮只做核查，试验失败可重试。

## S273 复用 Page 的换文档边界核查（20261202）

- 【阶段】：S273；【阶段目标】：核实旧文档任务的停止边界、存储独立性与时区配置可行性，再确定下一次导航接口的范围；【前置依赖】：S272；【是否可并行】：配置/生命周期源码与本地用例可独立验证；【当前状态】：已验收；【证据】：回环核实提交前 Worker 仍可发包、提交后停止、普通 Fetch 连接关闭及 Referer 携带范围，宿主两套显式时区仍为系统值，详见 S273_NEXT_NAVIGATION_AUDIT_20261202.json；【覆盖进度】：100%；【超时时间】：20 分钟；【步数上限】：35；【涉及文件】：`Huaibao/examples/host-controls/embed.rs`、`Huaibao/examples/host-controls/navigation_audit.rs`、`PLAN/S-next-navigation-audit.md`、`PLAN/EXECUTION_PLAN.md`、`PLAN/DEBT.md`、`doc/evidence/S273_NEXT_NAVIGATION_AUDIT_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：核查现有接口和资源 owner（可与本地试验并行） → 测量旧请求在新响应提交前后行为及不同宿主时区请求的可见性 → 汇总接口范围及保留状态。运行错误可重试，按用户要求本轮先答复。

## S272 拒绝首页后换 Page 回归（20261202）

- 【阶段】：S272；【阶段目标】：验证首页正文命中后的新建和复用两条路径，核对 Cookie、存储及下次导航配置边界；【前置依赖】：S271；【是否可并行】：原生回环和 Node 包装回归可并行；【当前状态】：已验收；【证据】：真实原生回环和 SDK 回归均通过，核实同一 Page 新文档、旧存储保留、配置延续，DLL 入口暂无下次导航配置，见 S272_HOME_PAGE_REPLACEMENT_20261202.json；【覆盖进度】：100%；【超时时间】：15 分钟；【步数上限】：25；【涉及文件】：`Huaibao/examples/host-controls/embed.rs`、`scripts/huaibao-host-sdk-regression.cjs`、`PLAN/S-host-page-replacement.md`、`PLAN/EXECUTION_PLAN.md`、`doc/evidence/S272_HOME_PAGE_REPLACEMENT_20261202.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：本地首页返回拒绝标记 → 核对同站点新建与同一 Page 继续导航 → 比较请求头、响应订阅、存储与环境。源码配置入口可独立核查，断言失败后可重试。

## S271 Huaibao 宿主会话控制（20261202）

- 【阶段】：S271；【阶段目标】：补齐 Cookie、Page 暂停和响应正文通知三个宿主能力，首页导航后可决定关闭；【前置依赖】：S270 的开发版及用户确认三项范围，已满足；【是否可并行】：原生能力依赖各自现有 owner，SDK 和回归须待原生接口确定；【当前状态】：已验收；【证据】：quick EXE、真实原生回环、SDK 时序模拟、宿主包类型检查、文档及 CDP/BiDi 回归通过，见 S271_HUAIBAO_HOST_CONTROLS_20261202.json。正式 DLL 未构建或运行；【覆盖进度】：100%；【超时时间】：90 分钟；【步数上限】：130；【涉及文件】：`moli-fetch/src/response_observer.rs`、`moli-fetch/src/lib.rs`、`moli-fetch/src/interception.rs`、`moli-fetch/src/wreq_runtime.rs`、`moli-fetch/src/wreq_transport.rs`、`moli-renderer-v8/src/network/interception.rs`、`moli-renderer-v8/src/runtime/page_surface/commands.rs`、`moli-renderer-v8/src/runtime/page_commands.rs`、`moli-renderer-v8/src/devtools/command/nested.rs`、`moli-renderer-v8/src/runtime/page_vm/page_clock.rs`、`moli-renderer-v8/src/runtime/owner_local_store/bound.rs`、`moli-renderer-v8/src/runtime/owner_local_store/state.rs`、`moli-renderer-v8/src/worker/thread/runtime_loop.rs`、`moli-time/src/clock.rs`、`moli-core/src/runtime/embed_support.rs`、`moli-embed/src/owner.rs`、`moli-embed/src/control.rs`、`bindings/node/index.js`、`bindings/node/index.d.ts`、`Huaibao/HUAIBAO_CONTROLS.md`、`Huaibao/HUAIBAO_NETWORK.md`、`Huaibao/examples/README.md`、`Huaibao/examples/host-controls/node.mjs`、`Huaibao/examples/host-controls/embed.rs`、`moli/Cargo.toml`、`scripts/huaibao-host-sdk-regression.cjs`、`scripts/huaibao-docs-check.mjs`、`doc/evidence/S271_HUAIBAO_HOST_CONTROLS_20261202.json`、`doc/references/HUAIBAO_UPDATES.md`、`PLAN/S-huaibao-host-controls.md`、`PLAN/EXECUTION_PLAN.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：确认宿主用法 → Cookie 原生只读查询、Page/Worker 调度控制、HTTP 正文监听（各自开发后汇合） → Node 与 ABI → 开发 EXE、真实回环与 SDK 时序验证 → 文档及证据。任一构建或定向回归失败时修复后可重试。

## S270 Window 内部入口暴露排查（20261201）

- 【阶段】：S270-A 排查；【阶段目标】：定位两处入口的用途及实际暴露范围；【前置依赖】：S269 开发 EXE；【是否可并行】：源码调用方扫描与本地运行探针可并行；【当前状态】：已验收；【证据】：源码扫描找到两处声明，开发 EXE 反射验证顶层和同源 iframe 均存在两项、Dedicated Worker 无同前缀自有属性，详见 `PLAN/S-window-internal-bindings.md`；【覆盖进度】：100%；【超时时间】：15 分钟；【步数上限】：20；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-window-internal-bindings.md`、`PLAN/DEBT.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S270-B 收回入口；【阶段目标】：页面不可读取这两个内部函数，保留 CDP 节点解析、样式编辑和 BiDi Window 返回值；【前置依赖】：S270-A 及用户确认，已满足；【是否可并行】：原生迁移后构建，静态检查和基线验证可并行；【当前状态】：已验收；【证据】：quick EXE 退出 0。顶层、同源 iframe、隔离 Realm 及 Dedicated Worker 扫描为 0，CDP 节点 Realm 身份和样式写入通过，BiDi 顶层、子窗口及普通对象回归通过，见 S270_WINDOW_GLOBALS_20261201.json。DLL 未构建或验证；【覆盖进度】：100%；【超时时间】：45 分钟；【步数上限】：65；【涉及文件】：moli-renderer-v8/src/host_bindings.rs、moli-renderer-v8/src/lib.rs、moli-renderer-v8/src/script_vm/post_parse.rs、moli-renderer-v8/src/script_vm/lifecycle.rs、moli-renderer-v8/src/script_vm/protocol_dispatch.rs、moli-renderer-v8/src/script_vm/dom_inspector.rs、moli-renderer-v8/src/native_bridge/context_host/mod.rs、moli-renderer-v8/src/native_bridge/context_host/core/bootstrap.rs、moli-renderer-v8/src/native_bridge/context_host/internal_node_refs.rs、moli-renderer-v8/src/runtime/page_css.rs、moli-renderer-v8/src/runtime/page_dom/objects.rs、moli-renderer-v8/src/runtime/page_dom/evaluation.rs、moli-renderer-v8/src/runtime/page_commands.rs、moli-renderer-v8/src/runtime/page_surface/commands.rs、moli-renderer-v8/src/runtime/page_surface/dom.rs、moli-core/src/page/renderer_command_support/devtools.rs、moli-protocol/src/conn/runtime_eval/inspector_routing.rs、moli-protocol/src/domains/runtime/dispatcher.rs、moli-protocol/src/domains/runtime/dispatcher/bidi_script_values.rs、moli-protocol/src/domains/runtime/dispatcher/remote_values.rs、scripts/internal-global-regression.mjs、scripts/node-embed-regression.mjs、doc/evidence/S270_WINDOW_GLOBALS_20261201.json、doc/references/MOLI_IMPROVEMENTS.md、PLAN/S-window-internal-bindings.md、PLAN/EXECUTION_PLAN.md、PLAN/DEBT.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：调用方追踪与开发版检查（可并行，失败可重试） → 确认移除页面入口 → 迁移原生调用 → 回归 Window、CDP 与 BiDi。迁移和验收依次执行。

## S269 Huaibao 原生网络耗时采集（20261201）

- 【阶段】：S269；【阶段目标】：实现 startTiming/getTimings，采集真实阶段、限制内存和读权限、支持宿主导出；【前置依赖】：S267 计时口径、S268 通过的 EXE；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：quick exe 退出 0，22 条包级断言、Fetch/XHR 回环探针及手册检查通过，见 S269_NETWORK_TIMING_20261201.json；DLL 与 Node 宿主运行未验；【覆盖进度】：100%；【超时时间】：45 分钟；【步数上限】：75；【涉及文件】：moli-fetch/src/lib.rs、moli-fetch/src/interception.rs、moli-fetch/src/request.rs、moli-fetch/src/wreq_runtime.rs、moli-fetch/src/wreq_transport.rs、moli-fetch/src/blocking/cache/lookup.rs、moli-renderer-v8/src/network/interception.rs、moli-renderer-v8/src/network/request_client.rs、moli-renderer-v8/src/network/local_directory.rs、moli-renderer-v8/src/network/resource_reuse.rs、moli-renderer-v8/src/context_bootstrap/huaibao/network.rs、bindings/node/index.js、bindings/node/index.d.ts、Huaibao/HUAIBAO_NETWORK.md、Huaibao/HUAIBAO_CONTROLS.md、Huaibao/examples/README.md、moli-fetch/src/request_timing.rs、Huaibao/examples/network-timing/fixture.mjs、Huaibao/examples/network-timing/probe.js、Huaibao/examples/network-timing/node.mjs、PLAN/EXECUTION_PLAN.md、PLAN/S-network-timing-implementation.md、doc/references/HUAIBAO_UPDATES.md、doc/evidence/S269_SOURCE_BEFORE_20261201.zip、doc/evidence/S269_NETWORK_TIMING_20261201.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：确认采集层和跨 Realm 边界 → Rust 状态与时间点 → 页面/宿主入口和用例 → 开发 EXE、冻结时钟和失败回归。各步依赖前一步，失败可重试。

## S268 统一 Accept-Encoding 发送与请求观察（20261201）

- 【阶段】：S268；【阶段目标】：定位压缩协商和观察差异，统一 HTTP wire、请求记录和 Vary 的 Accept-Encoding，并按用户给出的顺序生成默认值；【前置依赖】：S266 开发 EXE 和当前 wreq 版本；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：新 EXE 本地 HTTP/HTTPS 默认精确 gzip, deflate, br, zstd，CDP ExtraInfo/接管快照一致；四种解压、Range 和 Vary 通过，见 doc/evidence/S268_ACCEPT_ENCODING_20261201.json；【覆盖进度】：100%；【超时时间】：30 分钟；【步数上限】：50；【涉及文件】：moli-fetch/src/blocking/mod.rs、moli-fetch/src/blocking/cache/vary.rs、moli-fetch/src/tests/range_encoding.rs、moli-fetch/src/tests/header_bytes.rs、Huaibao/HUAIBAO_NETWORK.md、PLAN/EXECUTION_PLAN.md、PLAN/S-accept-encoding.md、doc/references/MOLI_IMPROVEMENTS.md、doc/evidence/S268_SOURCE_BEFORE_20261201.zip、doc/evidence/S268_ACCEPT_ENCODING_20261201.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：采集当前 EXE 的 wire/记录/解码 → 核对并统一生成源 → 定向 Rust 与开发 EXE → 复测普通、显式及 Range 请求。依次执行，失败可重试。

## S267 Huaibao 网络请求耗时口径核查（20261201）

- 【阶段】：S267；【阶段目标】：核实现有资源计时、请求接管与协议时间戳，确定可供 Huaibao 查询的真实耗时采样边界；【前置依赖】：当前开发 EXE 和网络/时钟实现；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：冻结后本地 XHR 资源条目的 duration、requestStart、responseStart、responseEnd 为 0；本地 fetch CDP 起止跨度约 150.5ms，responseReceived 与 loadingFinished 同戳；【覆盖进度】：100%；【超时时间】：10 分钟；【步数上限】：18；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-network-timing-design.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：检查真实时钟和已有数据 → 冻结页面验证本地请求与阶段时间 → 定义采样层、存储及读取边界。依次执行，单独的本地探针可重试。

## S266 WebIDL 接管的原实现调用（20261201）

- 【阶段】：S266；【阶段目标】：复现七类原生入口递归并新增 token 作用域的 WebIDL 原实现转发；【前置依赖】：现有调试注册与原生适配器、开发 EXE；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：开发 EXE 构建退出 0；旧版 7/7 递归，新版显式转发 7/7 单次接管并生效；嵌套事件、原生错误、异步 Promise、跨 Realm/撤销 token 和 9 项官方示例均通过。见 doc/evidence/S266_WEBIDL_FORWARD_20261201.json；【覆盖进度】：100%；【超时时间】：35 分钟；【步数上限】：55；【涉及文件】：moli-webapi-declare/src/debug.rs、moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug.rs、Huaibao/HUAIBAO_WEBIDL_DEBUG.md、Huaibao/HUAIBAO_CONTROLS.md、Huaibao/MOLI_CONFIGURATION.md、Huaibao/examples/webidl-debug/probe.js、Huaibao/examples/README.md、PLAN/EXECUTION_PLAN.md、PLAN/S-webidl-original-forward.md、doc/references/HUAIBAO_UPDATES.md、doc/evidence/S266_WEBIDL_FORWARD_20261201.json、doc/evidence/S266_SOURCE_BEFORE_20261201.zip；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：本地复现 → 实现一次原生转发并补手册 → 构建开发 EXE → 定向副作用、非法 receiver、嵌套、跨 Realm、Promise 和撤销回归。各步依赖前一步，失败可重试。

## S265 清理过期增量编译缓存（20261201）

- 【阶段】：S265；【阶段目标】：删除过期的 quick-dev 渲染器增量缓存，保留近期缓存和现有产物；【前置依赖】：核对最晚写入时间、路径、进程及产物哈希；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：删除 7 份旧增量缓存，实际释放 30.17 GiB，D 盘可用由 0.36 增至 30.53 GiB，4 个 EXE/DLL 的哈希一致，moli --version 退出 0；【覆盖进度】：100%；【超时时间】：10 分钟；【步数上限】：16；【涉及文件】：target/quick-dev/incremental 下列明的 7 个目录、PLAN/EXECUTION_PLAN.md、PLAN/S-build-cache-cleanup.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：盘点 → 精确校验 → 删除旧目录 → 核对可用空间与现有产物哈希。依次执行，失败可复查后重试。

## S264 advance 调度热路径优化（20261201）

- 【阶段】：S264；【阶段目标】：减少每次定时器处理的重复时钟采样、空 Worker 同步及 V8 作用域开销，保留调度合同；【前置依赖】：S263 实测及当前开发 EXE；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：开发版构建退出 0。五轮交替对照同期限 53.28→52.83ms，链式 68.55→65.66ms，回调与任务数一致；CDP 19、时钟包 33、shift 12、原生输入 19 项通过。见 doc/evidence/S264_CLOCK_DISPATCH_20261201.json；【覆盖进度】：100%；【超时时间】：35 分钟；【步数上限】：55；【涉及文件】：moli-time/src/clock.rs、moli-renderer-v8/src/host.rs、moli-renderer-v8/src/host/timers.rs、moli-renderer-v8/src/host/timers/advance.rs、moli-renderer-v8/src/runtime/page_vm/page_clock.rs、moli-renderer-v8/src/script_vm/document_isolate.rs、moli-renderer-v8/src/script_vm/page_task_enqueue.rs、PLAN/EXECUTION_PLAN.md、PLAN/S-clock-dispatch-tuning.md、doc/evidence/S264_SOURCE_BEFORE_20261201.zip、doc/evidence/S264_CLOCK_DISPATCH_20261201.json、doc/references/MOLI_IMPROVEMENTS.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：备份当前产物 → 合并单次选择的读取及同步 → 开发 EXE → 压测原样顺序及超限、Worker、输入 → 判定保留。各步依赖前一步，构建或对照失败可重试。

## S263 advance 调度成本只读核查（20261201）

- 【阶段】：S263；【阶段目标】：区分 V8 微任务与 Window timer 的推进开销，判断原生调度批处理边界；【前置依赖】：当前 quick-dev EXE；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：隔离空白 Page 的 8 秒推进，每例三次；2000 Promise 微任务 1.47ms、2000 queueMicrotask 12.47ms、同期限 2000 timer 54.94ms、2000 次 4ms timer 链 69.74ms；同期限 A 的微任务成功取消 B，结果 A→micro→C；【覆盖进度】：100%；【超时时间】：10 分钟；【步数上限】：12；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-clock-dispatch-cost.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：读时钟与 dispatcher 入口 → 复用当前 EXE 执行隔离对照 → 核对任务计数、微任务顺序与收益边界。各步骤依赖前一步；执行失败可重试。

## S262 布局推进开销分项采样（20261201）

- 【阶段】：S262；【阶段目标】：同一推进窗口拆分构树、数值、文本和文档边界，提供仅汇总数字的现场运行器；【前置依赖】：S261 产物及原样复刻页；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：诊断副本已独立验收。8 秒参考页同轮 845.5ms，构树/校验 70.5ms、数值 186.6ms、文本 104.9ms、文档边界 9.8ms；两层 iframe 的 80 次子布局排他计时校验通过。现场未提供，汇总待现场采样。见 doc/evidence/S262_LAYOUT_PROFILE_20261201.json；【覆盖进度】：100%；【超时时间】：40 分钟；【步数上限】：55；【涉及文件】：moli-renderer-v8/src/native_bridge/context_host/layout.rs、moli-renderer-v8/src/layout_renderer/mod.rs、Huaibao/examples/layout-profile/run.mjs、Huaibao/examples/layout-profile/README.md、Huaibao/examples/README.md、PLAN/EXECUTION_PLAN.md、PLAN/S-layout-profile.md、doc/evidence/S262_LAYOUT_PROFILE_20261201.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：统一旧证据统计窗口 → 增加原生分项与汇总器 → 构建开发 EXE → 原样、嵌套及汇总自检 → 交付现场运行器。各步依赖前一步，失败可重试。实际现场不可访问时，现场数值保留待采。

## S261 布局树构造复用与多结构验证（20261201）

- 【阶段】：S261；【阶段目标】：普通块叶子单次改宽时验证通用构造输入复用，验证混合布局、影子和 iframe 的边界及几何；【前置依赖】：S260 已验收开发 EXE 和逐次几何脚本；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：两组独立负载结果一致：混合结构 300 次中位 119.9 → 79.7ms；原样 8 秒中位 790.3 → 672.9ms，396/400 构造复用；400 条逐次几何、截图和异源视口对照一致，布局/DOM/输入 140+1+7 项通过。见 doc/evidence/S261_BOX_TREE_REUSE_20261201.json；【覆盖进度】：100%；【超时时间】：50 分钟；【步数上限】：75；【涉及文件】：moli-dom/src/native/host/types.rs、moli-dom/src/native/host/document/document_state.rs、moli-dom/src/native/host/mutation/attributes.rs、moli-dom/tests/layout_revision.rs、moli-layout/src/lib.rs、moli-layout/src/pass.rs、moli-layout/src/world.rs、moli-renderer-v8/src/layout_renderer/mod.rs、moli-renderer-v8/src/layout_renderer/source_view.rs、moli-renderer-v8/src/layout_renderer/style_resolver.rs、moli-renderer-v8/src/native_bridge/context_host/layout.rs、moli-renderer-v8/src/native_bridge/context_host/layout_snapshot.rs、moli-renderer-v8/src/native_bridge/context_host/layout_state.rs、moli-renderer-v8/src/script_vm/layout.rs、moli-renderer-v8/src/layout_renderer/box_tree_reuse.rs、PLAN/EXECUTION_PLAN.md、PLAN/S-box-tree-reuse.md、doc/evidence/S261_SOURCE_BEFORE_20261201.zip、doc/evidence/S261_BOX_TREE_REUSE_20261201.json、doc/references/MOLI_IMPROVEMENTS.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：保存基线 → 证明可复用输入并实现构造模板 → 构建开发 EXE → 失效、逐次几何、耗时对照 → 保留或回退。各步依赖前一步，失败可重试。

## S260 主文档简单文本排版复用（20261201）

- 【阶段】：S260；【阶段目标】：实测主文档单样式纯文本字形复用，明确布局树后续优化所需边界，按本轮可用宽度重新折行；【前置依赖】：S259 已验收开发 EXE 和原样样例；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：配对原样 8 秒推进中位数 877.6 → 788.4ms，行内准备 158.5 → 91.2ms。逐次几何 400 条及截图一致，布局包 140 项、输入 7 项通过。见 doc/evidence/S260_INLINE_SHAPING_20261201.json；【覆盖进度】：100%；【超时时间】：45 分钟；【步数上限】：60；【涉及文件】：moli-layout/src/inline.rs、moli-layout/src/inline/model.rs、moli-layout/src/inline/lines.rs、moli-layout/src/inline/preparation.rs、moli-layout/src/inline/tests.rs、moli-layout/src/text.rs、moli-layout/src/text/shaped_inline.rs、PLAN/EXECUTION_PLAN.md、PLAN/S-inline-shaping-reuse.md、doc/evidence/S260_SOURCE_BEFORE_20261201.zip、doc/evidence/S260_INLINE_SHAPING_20261201.json、doc/references/MOLI_IMPROVEMENTS.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：备份基线 → 实施段落级字形复用 → 定向测试和开发 EXE → 原样 HTML 实测与几何、截图差分 → 判定保留或回退。各步依赖前一步，失败可重试。

## S259 首轮静态 iframe 几何复用（20261201）

- 【阶段】：S259；【阶段目标】：静态叶子 iframe 几何复用、实测效果和行为回归，并按用户要求重建发布到 quick-dev 默认路径；【前置依赖】：S258 实测和当前工件备份；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：配对 8 秒推进中位数 1359.7 → 1020.1ms；最终 quick exe 退出 0，默认 EXE 同页复测中位 866.2ms，400 tick / 899 个任务，终态 100% / 231px，截图和失效对照一致，输入几何 7/7；证据见 doc/evidence/S259_STATIC_FRAME_GEOMETRY_20261201.json；【覆盖进度】：100%；【超时时间】：45 分钟；【步数上限】：55；【涉及文件】：moli-layout/src/layout_tree/tree.rs、moli-renderer-v8/src/layout_renderer/mod.rs、moli-renderer-v8/src/layout_renderer/source_view.rs、moli-renderer-v8/src/native_bridge/context_host/layout.rs、moli-renderer-v8/src/native_bridge/context_host/layout_snapshot.rs、moli-renderer-v8/src/native_bridge/context_host/layout_state.rs、moli-renderer-v8/src/script_vm/layout.rs、PLAN/EXECUTION_PLAN.md、PLAN/S-static-frame-geometry.md、doc/evidence/S259_STATIC_FRAME_GEOMETRY_20261201.json、doc/references/MOLI_IMPROVEMENTS.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：备份 → 实施 → 开发 EXE 构建 → 同页对比和失效回归 → 保留或回退。各步依赖前一步，构建和实测可重试。

## S258 repro-main 主文档推进实测（20261201）

- 【阶段】：S258；【阶段目标】：按用户更正，实测原样 repro-main.html 主文档进度条推进耗时及布局范围，映射配套字体；【前置依赖】：用户指定页面、开发 EXE、配套本地字体；【是否可并行】：必须串行；【当前状态】：已验收（本地实测限定）；【证据】：页面、字体与 EXE SHA 一致；五轮推进通过，4秒中位 594.4ms、8秒 1212.0ms，profile 202整页/0叶子，见 doc/evidence/S258_REPRO_MAIN_20261201.json；【覆盖进度】：100%；【超时时间】：20分钟；【步数上限】：24；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-repro-main-layout.md、PLAN/AGENTS.md、doc/evidence/S258_REPRO_MAIN_20261201.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：核对样例和 EXE → 使用自建本地 Moli 会话映射 HTML/字体 → 固定时长跑推进与独立 profile → 核对终态、记录结果。依次执行，失败可重试。

## S257 repro-page 推进成本核查（20261201）

- 【阶段】：S257；【阶段目标】：用用户复现页固定 tick 验证顺序、布局范围和耗时，给出因实测而异的优化方案；【前置依赖】：repro-page.html 与当前开发 EXE；【是否可并行】：必须串行；【当前状态】：已验收（复现与诊断限定）；【证据】：源和两份 EXE SHA 校验通过；200 tick 同样例，S253 完整 788ms、200 次整页，当前完整 186ms、1 次整页及 197 次叶子；见 S257 报告；【覆盖进度】：100%；【超时时间】：20分钟；【步数上限】：26；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-repro-page-layout.md、PLAN/AGENTS.md、doc/evidence/S257_REPRO_PAGE_20261201.json、doc/evidence/S257_REPRO_PAGE_S253_20261201.json、doc/reports/S257_REPRO_PAGE_LAYOUT_20261201.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：读取样例和当前布局入口 → 原样和缩小变体固定时长实测 → 统计推进区间布局范围 → 证据和实施建议。按顺序依赖前一步，测量失败可重试。当前阶段范围为诊断与方案。

## S256 恢复用户确认的 20:37 构建（20261130）

- 【阶段】：S256；【阶段目标】：恢复用户确认可用的原始 20:37 S254 构建和对应源码，按用户指令用恢复后的源码重新编译开发 EXE；【前置依赖】：用户确认的时间、当次构建日志、S255 保存的源码和EXE；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：20:37:43 原始 EXE SHA 一致，恢复 9 个源码和 1 个测试后重编退出码 0，新产物哈希 e492e94f0850，嵌套几何和 19 项输入通过，见 S256_RESTORE_20261130.json；【覆盖进度】：100%；【超时时间】：20分钟；【步数上限】：25；【涉及文件】：moli-dom/src/native/document.rs、moli-dom/src/native/host/types.rs、moli-dom/src/native/host/document/document_state.rs、moli-dom/src/native/host/mutation/attributes.rs、moli-dom/src/native/host/mutation/tree.rs、moli-layout/src/layout_tree/tree.rs、moli-renderer-v8/src/native_bridge/context_host/layout_snapshot.rs、moli-renderer-v8/src/native_bridge/context_host/layout_state.rs、moli-renderer-v8/src/native_bridge/context_host/layout.rs、moli-dom/tests/layout_revision.rs、target/quick-dev/moli.exe、target/quick-dev/moli.S255-rebuild.exe、PLAN/EXECUTION_PLAN.md、PLAN/S-frame-layout-rollback.md、PLAN/S-frame-layout-refresh.md、PLAN/AGENTS.md、PLAN/ERRORS-LAYOUT-CLOCK.md、doc/references/MOLI_IMPROVEMENTS.md、doc/reports/S254_FRAME_LAYOUT_REFRESH_20261130.md、doc/evidence/S256_RESTORE_20261130.json、doc/evidence/S256_GEOMETRY_20261130.json、doc/evidence/S256_REBUILD_20261130.json、doc/evidence/S256_REBUILD_GEOMETRY_20261130.json、doc/evidence/S256_REBUILD_INPUT_20261130.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：核对用户确认的时间与原产物 → 校验并切换 EXE → 恢复对应源码 → 按用户指令重编 EXE → 本地回归及计划验收。依次执行，失败可从保留产物恢复。

## S255 撤回 S254 iframe 局部布局（20261130）

- 【阶段】：S255；【阶段目标】：按用户要求将源码和开发 EXE 恢复到 S253，并从恢复后的源码重新编译开发 EXE；【前置依赖】：S254 前源码快照及 S253 已验收产物；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：九个源码 SHA 与 S254 前快照逐字节一致，初次复用 S253 EXE，后按用户补充从恢复后的源码重新编译，退出码 0，生成新 SHA 的 EXE，嵌套几何及19项输入通过，见doc/evidence/S255_ROLLBACK_20261130.json；【覆盖进度】：100%；【超时时间】：20分钟；【步数上限】：25；【涉及文件】：moli-dom/src/native/document.rs、moli-dom/src/native/host/types.rs、moli-dom/src/native/host/document/document_state.rs、moli-dom/src/native/host/mutation/attributes.rs、moli-dom/src/native/host/mutation/tree.rs、moli-layout/src/layout_tree/tree.rs、moli-renderer-v8/src/native_bridge/context_host/layout_snapshot.rs、moli-renderer-v8/src/native_bridge/context_host/layout_state.rs、moli-renderer-v8/src/native_bridge/context_host/layout.rs、moli-dom/tests/layout_revision.rs、PLAN/EXECUTION_PLAN.md、PLAN/S-frame-layout-rollback.md、PLAN/S-frame-layout-refresh.md、PLAN/AGENTS.md、PLAN/ERRORS-LAYOUT-CLOCK.md、doc/references/MOLI_IMPROVEMENTS.md、doc/reports/S254_FRAME_LAYOUT_REFRESH_20261130.md、doc/evidence/S255_S254_SOURCE_BACKUP_20261130.zip、doc/evidence/S255_ROLLBACK_20261130.json、doc/evidence/S255_GEOMETRY_20261130.json、doc/evidence/S255_INPUT_20261130.json、doc/evidence/S255_REBUILD_20261130.json、doc/evidence/S255_REBUILD_GEOMETRY_20261130.json、doc/evidence/S255_REBUILD_INPUT_20261130.json、target/quick-dev/moli.exe、target/quick-dev/moli.S254-reverted.exe；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：核对差异与双方 SHA → 备份并恢复源码 → 预置已验证旧 EXE 后切换 → 校验 SHA → 从回退源码重新编译 → 使用新产物回归 → 文档验收。各步依赖前一步，文件切换失败可用备份复原。

## S254 叶子iframe文档的几何增量刷新（20261130）

- 【阶段】：S254；【阶段目标】：按已核对的Blink文档边界减少未变父文档及旁支iframe重算；保留唯一完成递归几何快照，只替换受影响叶子Document，保留完整同步几何/任务语义；【前置依赖】：S253已验收且完整推进仍59.5秒，S252证据iframe递归占约81%；【是否可并行】：必须串行；【当前状态】：已验收（S256 已恢复用户确认的原版本）；【证据】：doc/evidence/S254_BEFORE_20261130.zip；未验证5文件草稿已恢复，S253已验证修正保持；局部刷新已接入，首轮几何与旧EXE和Chromium参考一致，但未命中优化。包级140项通过，已依据准确父视口与目标样式的同步消费修正，最终 EXE 通过，7 状态与浏览器一致，200ms 负载 1028.1→318.3ms，10秒嵌套 59.46→18.46s，输入/时钟 31 项及包级测试通过；【覆盖进度】：100%；【超时时间】：180分钟；【步数上限】：220；【涉及文件】：moli-dom/src/native/document.rs、moli-dom/src/native/host/types.rs、moli-dom/src/native/host/document/document_state.rs、moli-dom/src/native/host/mutation/attributes.rs、moli-dom/src/native/host/mutation/tree.rs、moli-layout/src/layout_tree/tree.rs、moli-renderer-v8/src/native_bridge/context_host/layout_snapshot.rs、moli-renderer-v8/src/native_bridge/context_host/layout_state.rs、moli-renderer-v8/src/native_bridge/context_host/layout.rs、moli-dom/tests/layout_revision.rs、PLAN/EXECUTION_PLAN.md、PLAN/S-frame-layout-refresh.md、PLAN/AGENTS.md、doc/evidence/S254_BEFORE_20261130.zip、doc/reports/S254_FRAME_LAYOUT_REFRESH_20261130.md、doc/evidence/S254_BUILD_20261130.json、doc/evidence/S254_RUST_TESTS_20261130.json、doc/evidence/S254_FINAL_LAYOUT_TEST_20261130.json、doc/evidence/S254_GEOMETRY_20261130.json、doc/evidence/S254_ADVANCE_20261130.json、doc/evidence/S254_PROFILE_20261130.json、doc/evidence/S254_INPUT_20261130.json、doc/evidence/S254_SHIFT_20261130.json、doc/evidence/S254_BROWSER_ORACLE_20261130.json、doc/evidence/S254_BUILD_INITIAL_20261130.json、doc/evidence/S254_GEOMETRY_INITIAL_20261130.json、doc/evidence/S254_PROFILE_INITIAL_20261130.json、doc/evidence/S254_PROFILE_SUMMARY_20261130.json、PLAN/ERRORS-LAYOUT-CLOCK.md、doc/references/MOLI_IMPROVEMENTS.md、doc/references/BLINK_LAYOUT_REFERENCE.md、doc/references/S254_BLINK_SOURCE_20261130.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：文档变更版本及叶子替换设计 -> NativeDom/快照纯数据实现与小测试 -> renderer接入 -> quick EXE -> 几何差分/导航与输入/同负载profile -> 证据；各步骤依赖前一步，串行，失败可恢复原快照并重试；不编译DLL。

## S253 几何布局重复刷新与失效范围修正（20261130）

- 【阶段】：S253；【阶段目标】：依据S252实测优化原生几何布局，先确认同一回调内重复刷新来源并修正，保持完整任务/微任务及同步几何；不恢复被撤回的广域索引实现；【前置依赖】：S252 144次推进布局/720文档样式记录及用户明确要求优化几何布局；【是否可并行】：必须串行；【当前状态】：已验收（同值失效修正限定，整体性能目标继续）；【证据】：S252 matched profile布局占推进约93%；apply_preparsed_pdb_property存在先删再追加声明的候选失效来源，SUT/Oracle已核对，同值4/6条多余MO记录，Chrome0条；最小修正已写入，3项harness/quick EXE/Oracle/19输入/12shift/30页面例已通过；本批短profile144→79次布局，完整10秒82.9→59.5秒，整体性能目标由S254继续；【覆盖进度】：100%；【超时时间】：180分钟；【步数上限】：200；【涉及文件】：moli-renderer-v8/src/native_bridge/element/styles/declaration/parse/preparsed_update.rs、moli-renderer-v8/src/native_bridge/element/styles/declaration/parse.rs、moli-css-parse/tests/preparsed_geometry.rs、moli-renderer-v8/src/native_bridge/element/styles/declaration/parse/pdb_compat.rs、moli-renderer-v8/src/native_bridge/element/styles/declaration/parse/inline_state.rs、moli-renderer-v8/src/native_bridge/element/styles/declaration/parse/cssom_mutation.rs、PLAN/EXECUTION_PLAN.md、PLAN/S-geometry-refresh-fix.md、PLAN/AGENTS.md、doc/evidence/S253_GEOMETRY_PROBE_20261130.json、doc/evidence/S253_PREPARSED_TESTS_20261130.json、doc/reports/S253_GEOMETRY_REFRESH_20261130.md、moli-wpt-compat/fixtures/wpt/ported/cssom/cssstyledeclaration-basic.html、moli-wpt-compat/fixtures/wpt/manifest.toml、doc/evidence/S253_GEOMETRY_AFTER_20261130.json、doc/evidence/S253_BUILD_20261130.json、doc/evidence/S253_EXE_ROTATION_20261130.json、doc/evidence/S253_PROFILE_AFTER_20261130.json、doc/evidence/S253_PROFILE_SUMMARY_20261130.json、doc/evidence/S253_ADVANCE_AFTER_20261130.json、doc/evidence/S253_WPT_CSSOM_20261130.json、doc/evidence/S253_WPT_CSSOM_INITIAL_20261130.json、doc/evidence/S253_INPUT_20261130.json、doc/evidence/S253_SHIFT_20261130.json、doc/evidence/S253_MANUAL_PAGE_20261130.json、doc/references/MOLI_IMPROVEMENTS.md、PLAN/ERRORS-LAYOUT-CLOCK.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：最小失效probe/Oracle确认 -> 最小共享原生修正及回归 -> quick exe（不编译DLL）-> 同负载短profile/定向几何与输入 -> 证据及文档；串行依赖前一步，失败记录后修复重试。若需扩大至frame布局生命周期，先补具体设计/文件边界再实施。

## S252 复杂布局及嵌套Shadow/iframe推进验证（20261130）

- 【阶段】：S252；【阶段目标】：按用户补充构建复杂布局，目标放入closed Shadow DOM和两层iframe，实测3.33/6.66ms周期推进10秒的宿主耗时、完整回调/RAF及最终几何；用短profile区分构树/文本/嵌套布局成本；不改生产模块；【前置依赖】：S251与用户明确复杂化测试要求；【是否可并行】：必须串行；【当前状态】：已验收（复现及定位限定）；【证据】：60ms嵌套小样退出0，20次tick+3次RAF，5个Document/10卡片/145元素，宿主235.2318ms；simple正式10秒6230.7509ms；120卡片flat耗尽240秒预算失败，证据保留；30卡片完整矩阵及独立profile待验收；【覆盖进度】：100%；【超时时间】：45分钟；【步数上限】：90；【涉及文件】：Huaibao/examples/repro-frame-complex/app.js、Huaibao/examples/repro-frame-complex/probe.js、Huaibao/examples/repro-frame-complex/run.mjs、Huaibao/examples/repro-frame-complex/README.md、Huaibao/examples/README.md、PLAN/EXECUTION_PLAN.md、PLAN/S-complex-layout-bench.md、PLAN/AGENTS.md、doc/evidence/S252_COMPLEX_SMOKE_20261130.json、doc/evidence/S252_COMPLEX_SMOKE_FINAL_20261130.json、doc/evidence/S252_COMPLEX_INITIAL_20261130.json、doc/evidence/S252_COMPLEX_HEAVY_20261130.json、doc/evidence/S252_COMPLEX_ADVANCE_20261130.json、doc/evidence/S252_COMPLEX_PROFILE_20261130.json、doc/evidence/S252_COMPLEX_PROFILE_INITIAL_20261130.json、doc/evidence/S252_COMPLEX_PROFILE_SUMMARY_20261130.json、doc/evidence/S252_USER_CPU_PROFILE_20261130.md、doc/reports/S252_COMPLEX_LAYOUT_ADVANCE_20261130.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：复杂fixture与小样 -> 10秒平面/嵌套同卡片量对照 -> 独立短profile -> 成本/正确性及证据收尾；串行依赖前一步，失败保存输出后修复重试。仅被测Moli，未进行浏览器oracle、不编译DLL或生产EXE。

## S251 原样页面与混合任务实际推进（20261130）

- 【阶段】：S251；【阶段目标】：实际推进repro-frame原样页面，分别记录用户UI和额外后台timer/微任务的受控负载，使用宿主计时明确执行成本；不改运行时；【前置依赖】：用户追问及S250只读边界；【是否可并行】：必须串行；【当前状态】：已验收（开发EXE及受控负载限定）；【证据】：5个独立Page退出0，原样中位210.3917ms、受控4000回调/12000微任务377.9359ms、已知后台timer暂停192.6778ms；HTML/EXE SHA及不补跑断言通过，见doc/reports/S251_REPRO_ADVANCE_20261130.md；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：40；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-repro-frame-runtime.md、PLAN/AGENTS.md、PLAN/ERRORS-LAYOUT-CLOCK.md、doc/evidence/S251_REPRO_ADVANCE_20261130.json、doc/reports/S251_REPRO_ADVANCE_20261130.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：锁HTML/EXE SHA -> 本地HTTP原样页面/原生按下 -> 宿主标记包围advance/释放 -> 独立受控后台负载 -> 核对终态与计数/记录证据；串行依赖前一步，进程结束清理；只测Moli，不作浏览器oracle对照、不编译。

## S250 repro-frame长延时UI推进方案（20261130）

- 【阶段】：S250；【阶段目标】：只读核查用户原样HTML和现有时钟/样式/几何链路，区分透明提速与业务终态捷径；先思考，不实施优化；【前置依赖】：用户本轮HTML路径和S249回退状态；【是否可并行】：必须串行；【当前状态】：已验收（只读方案限定）；【证据】：doc/reports/S250_REPRO_FRAME_ADVANCE_DESIGN_20261130.md，原HTML SHA与源代码引用；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：35；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-repro-frame-design.md、PLAN/AGENTS.md、doc/reports/S250_REPRO_FRAME_ADVANCE_DESIGN_20261130.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：原样HTML核查 -> 原生链路只读核对 -> 事实/推测/方案与边界 -> 文档验收；串行依赖前一步，读取失败可重试。没有运行页面、没有修改代码、没有构建。

## S249 撤回布局优化与interval合并（20261130）

- 【阶段】：S249；【阶段目标】：按用户明确要求撤回S247布局工作树/样式/缓存键优化和S248进度条合并，保留S245及此前功能；【前置依赖】：用户回退指令、原始修改记录与撤回前快照；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：32文件精确恢复、34新增文件撤回、quick EXE退出0；31+1时间/138布局单元、7页面、12shift和19输入通过，30页面例通过；见doc/evidence/S249_LAYOUT_CLOCK_ROLLBACK_20261130.md；【覆盖进度】：100%；【超时时间】：120分钟；【步数上限】：160；【涉及文件】：Huaibao/HUAIBAO_CLOCK.md、Huaibao/HUAIBAO_CONTROLS.md、Huaibao/HUAIBAO_QUICKSTART.md、Huaibao/MOLI_CONFIGURATION.md、Huaibao/examples/README.md、Huaibao/examples/clock-coalesced/embed.rs、Huaibao/examples/clock-coalesced/probe.js、Huaibao/examples/clock-coalesced/run.mjs、Huaibao/examples/layout-reuse/oracle.html、Huaibao/examples/layout-reuse/probe.js、Huaibao/examples/layout-reuse/run.mjs、Huaibao/examples/layout-reuse/validation.js、PLAN/AGENTS.md、PLAN/DEBT.md、PLAN/ERRORS-DOCUMENTATION.md、PLAN/ERRORS-LAYOUT-CLOCK.md、PLAN/EXECUTION_PLAN.md、PLAN/S-clock-ui-advance.md、PLAN/S-layout-read-cost.md、bindings/node/index.d.ts、doc/evidence/S247_LAYOUT_ORACLE_20261130.json、doc/evidence/S247_LAYOUT_REUSE_20261130.md、doc/evidence/S247_LAYOUT_REUSE_AFTER_20261130.json、doc/evidence/S247_LAYOUT_REUSE_BEFORE_20261130.json、doc/evidence/S247_LAYOUT_RUST_TESTS_20261130.json、doc/evidence/S247_LAYOUT_VALIDATION_20261130.json、doc/evidence/S247_POINTER_REGRESSION_20261130.json、doc/evidence/S247_SHIFT_REGRESSION_20261130.json、doc/evidence/S248_BUILD_20261130.json、doc/evidence/S248_CLOCK_COALESCED_20261130.json、doc/evidence/S248_CLOCK_COALESCED_20261130.md、doc/evidence/S248_CORE_BENCH_20261130.json、doc/evidence/S248_MANUAL_COALESCED_20261130.json、doc/evidence/S248_MANUAL_PAGE_20261130.json、doc/evidence/S248_TIME_TESTS_20261130.json、doc/references/HUAIBAO_UPDATES.md、doc/references/MOLI_IMPROVEMENTS.md、moli-layout/src/inline.rs、moli-layout/src/inline/collect.rs、moli-layout/src/inline/fragments.rs、moli-layout/src/inline/imports.rs、moli-layout/src/inline/lines.rs、moli-layout/src/inline/model.rs、moli-layout/src/inline/prepare.rs、moli-layout/src/inline/tests.rs、moli-layout/src/layout_tree/pass_result.rs、moli-layout/src/layout_tree/source_query.rs、moli-layout/src/lib.rs、moli-layout/src/pass.rs、moli-layout/src/projection.rs、moli-layout/src/retained.rs、moli-layout/src/retained/inputs.rs、moli-layout/src/retained/styles.rs、moli-layout/src/retained/tests.rs、moli-layout/src/source.rs、moli-layout/src/style.rs、moli-layout/src/style/helpers.rs、moli-layout/src/style/imports.rs、moli-layout/src/style/resolved.rs、moli-layout/src/style/reuse.rs、moli-layout/src/style/tests.rs、moli-layout/src/style/types.rs、moli-layout/src/taffy_tree.rs、moli-layout/src/taffy_tree/cache_keys.rs、moli-layout/src/taffy_tree/inline_measurement.rs、moli-layout/src/taffy_tree/post_layout.rs、moli-layout/src/taffy_tree/preparation.rs、moli-layout/src/taffy_tree/rounding_tests.rs、moli-layout/src/taffy_tree/tree_traits.rs、moli-layout/src/taffy_tree/world_layout.rs、moli-layout/src/text.rs、moli-layout/src/world.rs、moli-renderer-v8/src/context_bootstrap/huaibao/clock.rs、moli-renderer-v8/src/document_runtime/events.rs、moli-renderer-v8/src/host/timers.rs、moli-renderer-v8/src/host/timers/advance.rs、moli-renderer-v8/src/host/timers/control.rs、moli-renderer-v8/src/layout_renderer/mod.rs、moli-renderer-v8/src/layout_renderer/style_resolver.rs、moli-renderer-v8/src/native_bridge/context_host/host_environment/computed_style.rs、moli-renderer-v8/src/native_bridge/context_host/image_resources/mod.rs、moli-renderer-v8/src/native_bridge/context_host/image_resources/state.rs、moli-renderer-v8/src/native_bridge/context_host/layout.rs、moli-renderer-v8/src/native_bridge/context_host/layout_snapshot.rs、moli-renderer-v8/src/native_bridge/context_host/layout_state.rs、moli-renderer-v8/src/native_bridge/element/geometry/mock/queries.rs、moli-renderer-v8/src/native_bridge/element/styles/declaration/observation.rs、moli-renderer-v8/src/script_vm/layout.rs、moli-renderer-v8/src/style_engine/computed.rs、moli-renderer-v8/src/style_engine/computed/layout_batch.rs、moli-renderer-v8/src/style_engine/mod.rs、moli-time/src/lib.rs、moli-time/src/timers.rs、moli-time/src/timers/coalesce.rs、moli-time/src/timers/coalesce_tests.rs、moli/Cargo.toml、PLAN/S-layout-clock-rollback.md、doc/evidence/S249_LAYOUT_CLOCK_ROLLBACK_20261130.md、doc/evidence/S249_ROLLBACK_BEFORE_20261130.zip、doc/evidence/S249_MUTATION_HISTORY_20261130.json、doc/evidence/S249_RESTORED_FILES_20261130.json、doc/evidence/S249_BUILD_20261130.json、doc/evidence/S249_RUST_TESTS_20261130.json、doc/evidence/S249_EXE_ROTATION_20261130.json、doc/evidence/S249_RUNTIME_20261130.json、doc/evidence/S249_SHIFT_20261130.json、doc/evidence/S249_INPUT_20261130.json、doc/evidence/S249_MANUAL_PAGE_20261130.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S249-1核对原修改/保存快照 -> S249-2撤回源码和当前手册/示例 -> S249-3 quick exe与原时钟/输入定向回归 -> S249-4证据/状态收尾；每步依赖上一步，串行，构建或断言失败可修复重试。只编译EXE，不编译DLL；不整目录恢复HEAD。

## S248 长延时UI推进语义与验证（20261130）

- 【阶段】：S248；【阶段目标】：显式终点interval合并，真实终态width/offsetWidth；默认完整推进保留固定增量，timeout链/Worker/input不合并；【前置依赖】：用户本轮澄清与S247共享布局；【是否可并行】：必须串行；与S247共用最终EXE验证；【当前状态】：已验收（历史定向证据；实现已按用户要求撤回）；【证据】：最终quick EXE exit0，36+1时间底层、15专项、30页面例及共享Core通过；6秒/2.3ms一次回调2.1383ms、100%/300px/offset300；见doc/evidence/S248_CLOCK_COALESCED_20261130.md，未构建DLL/release；【覆盖进度】：100%；【超时时间】：120分钟；【步数上限】：120；【涉及文件】：moli-time/src/lib.rs、moli-time/src/timers.rs、moli-time/src/timers/coalesce.rs、moli-time/src/timers/coalesce_tests.rs、moli-renderer-v8/src/host/timers.rs、moli-renderer-v8/src/host/timers/control.rs、moli-renderer-v8/src/host/timers/advance.rs、moli-renderer-v8/src/document_runtime/events.rs、moli-renderer-v8/src/context_bootstrap/huaibao/clock.rs、bindings/node/index.d.ts、moli/Cargo.toml、Huaibao/examples/clock-coalesced/embed.rs、Huaibao/examples/clock-coalesced/probe.js、Huaibao/examples/clock-coalesced/run.mjs、Huaibao/HUAIBAO_CLOCK.md、Huaibao/HUAIBAO_CONTROLS.md、Huaibao/HUAIBAO_QUICKSTART.md、Huaibao/MOLI_CONFIGURATION.md、Huaibao/examples/README.md、doc/references/HUAIBAO_UPDATES.md、doc/references/MOLI_IMPROVEMENTS.md、doc/evidence/S248_BUILD_20261130.json、doc/evidence/S248_CLOCK_COALESCED_20261130.json、doc/evidence/S248_CLOCK_COALESCED_20261130.md、doc/evidence/S248_CORE_BENCH_20261130.json、doc/evidence/S248_MANUAL_COALESCED_20261130.json、doc/evidence/S248_MANUAL_PAGE_20261130.json、doc/evidence/S248_TIME_TESTS_20261130.json、PLAN/ERRORS-LAYOUT-CLOCK.md、PLAN/ERRORS-DOCUMENTATION.md、PLAN/DEBT.md、PLAN/EXECUTION_PLAN.md、PLAN/S-clock-ui-advance.md、PLAN/AGENTS.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：时间语义确认 -> 完整UI/计数/时间探针 -> 必要原生优化 -> 共享Core/EXE验收 -> 文档；每步依赖前一步，串行，可修复重试；不构建DLL；显式合并减少interval次数，默认完整次数另列，性能不混报。

## S247 原生布局工作状态复用（20261130）

- 【阶段】：S247；【阶段目标】：复用Document所属工作树/数值/文本测量，按实际输入与依赖更新，保持同步几何与生命周期；用同一151轮/113父级变化测前后耗时；【前置依赖】：用户明确批准S246方案及基线；【是否可并行】：必须串行；【当前状态】：已验收（历史定向证据；实现已按用户要求撤回）；【证据】：最终quick EXE、146布局单元、14页面差分、19输入、12shift通过；同probe/fixture前后中位self1555.1→432.1ms、parent-class1590.9→449.1ms、parent-113 1621.4→593.4ms；Codex IAB固定几何一致，字体绝对度量未对齐；见doc/evidence/S247_LAYOUT_REUSE_20261130.md；【覆盖进度】：100%；【超时时间】：240分钟；【步数上限】：300；【涉及文件】：moli-layout/src/lib.rs、moli-layout/src/source.rs、moli-layout/src/layout_tree/source_query.rs、moli-renderer-v8/src/native_bridge/element/geometry/mock/queries.rs、moli-layout/src/inline.rs、moli-layout/src/inline/imports.rs、moli-layout/src/inline/model.rs、moli-layout/src/inline/fragments.rs、moli-layout/src/inline/lines.rs、moli-layout/src/inline/prepare.rs、moli-layout/src/inline/collect.rs、moli-layout/src/inline/tests.rs、moli-layout/src/style.rs、moli-layout/src/style/imports.rs、moli-layout/src/style/types.rs、moli-layout/src/style/resolved.rs、moli-layout/src/style/helpers.rs、moli-layout/src/style/reuse.rs、moli-layout/src/style/tests.rs、moli-layout/src/pass.rs、moli-layout/src/retained.rs、moli-layout/src/retained/inputs.rs、moli-layout/src/retained/styles.rs、moli-layout/src/retained/tests.rs、moli-layout/src/taffy_tree.rs、moli-layout/src/taffy_tree/preparation.rs、moli-layout/src/taffy_tree/cache_keys.rs、moli-layout/src/taffy_tree/post_layout.rs、moli-layout/src/taffy_tree/tree_traits.rs、moli-layout/src/taffy_tree/world_layout.rs、moli-layout/src/taffy_tree/inline_measurement.rs、moli-layout/src/taffy_tree/rounding_tests.rs、moli-layout/src/text.rs、moli-layout/src/layout_tree/pass_result.rs、moli-layout/src/projection.rs、moli-renderer-v8/src/layout_renderer/mod.rs、moli-renderer-v8/src/layout_renderer/style_resolver.rs、moli-renderer-v8/src/style_engine/computed.rs、moli-renderer-v8/src/style_engine/computed/layout_batch.rs、moli-renderer-v8/src/style_engine/mod.rs、moli-renderer-v8/src/native_bridge/context_host/host_environment/computed_style.rs、moli-renderer-v8/src/native_bridge/element/styles/declaration/observation.rs、moli-renderer-v8/src/native_bridge/context_host/image_resources/state.rs、moli-renderer-v8/src/native_bridge/context_host/image_resources/mod.rs、moli-renderer-v8/src/native_bridge/context_host/layout_snapshot.rs、moli-renderer-v8/src/native_bridge/context_host/layout_state.rs、moli-renderer-v8/src/native_bridge/context_host/layout.rs、moli-renderer-v8/src/script_vm/layout.rs、Huaibao/examples/layout-reuse/run.mjs、Huaibao/examples/layout-reuse/probe.js、Huaibao/examples/layout-reuse/validation.js、Huaibao/examples/layout-reuse/oracle.html、doc/evidence/S247_LAYOUT_ORACLE_20261130.json、Huaibao/examples/README.md、doc/references/MOLI_IMPROVEMENTS.md、doc/evidence/S247_LAYOUT_REUSE_BEFORE_20261130.json、doc/evidence/S247_LAYOUT_REUSE_AFTER_20261130.json、doc/evidence/S247_LAYOUT_REUSE_20261130.md、doc/evidence/S247_LAYOUT_VALIDATION_20261130.json、doc/evidence/S247_LAYOUT_RUST_TESTS_20261130.json、doc/evidence/S247_POINTER_REGRESSION_20261130.json、doc/evidence/S247_SHIFT_REGRESSION_20261130.json、PLAN/DEBT.md、PLAN/EXECUTION_PLAN.md、PLAN/S-layout-read-cost.md、PLAN/AGENTS.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S247-1 生命周期/失效设计和同脚本基线 -> S247-2 共享原生实现与对照断言 -> S247-3 quick EXE与定向测试 -> S247-4 性能/页面回归/证据验收；每步依赖前一步，串行，失败修复后重试。Codex浏览器oracle为独立正确性证据，缺失时该分项阻塞，不回退本机浏览器。无子代理，不构建DLL。

## S246 按需布局几何读取成本核查（20261130）

- 【阶段】：S246；【阶段目标】：区分clean/自身width/父尺寸或class变化，核对113次真实变化对应的失效，提供依赖范围更新方案；【前置依赖】：用户性能报告与当前源码/EXE；【是否可并行】：必须串行；【当前状态】：已验收（定位与方案限定）；【证据】：10基础/4父级场景及flex依赖反例均exit0；113次父尺寸变化新增113pass，clean新增0pass；见[报告](../doc/reports/S246_LAYOUT_READ_COST_20261130.md)与原始JSON；【覆盖进度】：100%；【超时时间】：30分钟；【步数上限】：35；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-layout-read-cost.md、PLAN/AGENTS.md、doc/reports/S246_LAYOUT_READ_COST_20261130.md、doc/evidence/S246_LAYOUT_READ_COST_20261130.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：源码/图核查 -> 分场景Moli EXE测量 -> 方案与证据验收；每步依赖前一步，必须串行，命令失败可重试；本阶段不重构生产布局、不构建DLL。

## S245 默认语音与clock.shift（20261130）

- 【阶段】：S245；【阶段目标】：未传voices默认Huihui/Kangkang/Yaoyao；实现clock.shift(deltaMs)仅批量跳过到期Window setTimeout/setInterval、保持Worker/input任务、冻结及互斥，显式再advance一个周期；【前置依赖】：用户本轮明确要求与S242时钟/输入；【是否可并行】：原生实现串行，文档/fixture可与EXE构建并行；【当前状态】：已验收（开发EXE及Core嵌入限定）；【证据】：最终quick EXE exit0，31+1 leaf、12专项、7配置及30页面例通过，文档30方法/68标记例/23读取点，Core性能及原始证据见[验收](../doc/evidence/S245_SHIFT_VOICES_20261130.md)；【覆盖进度】：100%；【超时时间】：90分钟；【步数上限】：120；【涉及文件】：moli-time/src/clock.rs、moli-time/src/timers.rs、moli-time/src/timers/shift_tests.rs、moli-time/tests/clock_shift.rs、moli/Cargo.toml、moli-renderer-v8/src/host/timers/control.rs、moli-renderer-v8/src/document_runtime/events.rs、moli-renderer-v8/src/context_bootstrap/huaibao/clock.rs、moli-renderer-v8/src/context_bootstrap/huaibao/clock/shift.rs、moli-renderer-v8/src/context_bootstrap/speech_synthesis.rs、moli-renderer-v8/src/script_vm/tests/browser_api/speech_synthesis.rs、bindings/node/index.js、bindings/node/index.d.ts、Huaibao/HUAIBAO_CLOCK.md、Huaibao/HUAIBAO_CONTROLS.md、Huaibao/PAGE_FINGERPRINT.md、Huaibao/MOLI_CONFIGURATION.md、Huaibao/AI_QUICKSTART.md、Huaibao/HUAIBAO_QUICKSTART.md、Huaibao/examples/README.md、Huaibao/examples/page-fingerprint/probe.mjs、Huaibao/examples/clock-shift/probe.js、Huaibao/examples/clock-shift/run.mjs、Huaibao/examples/clock-shift/embed.rs、doc/references/HUAIBAO_UPDATES.md、doc/references/MOLI_IMPROVEMENTS.md、doc/evidence/S245_SHIFT_VOICES_20261130.md、doc/evidence/S245_SHIFT_VOICES_20261130.json、PLAN/EXECUTION_PLAN.md、PLAN/S-clock-shift.md、PLAN/AGENTS.md、PLAN/ERRORS.md、PLAN/ERRORS-DOCUMENTATION.md、PLAN/ERRORS-20261129-SCOPE.md、doc/evidence/S245_TIME_TESTS_20261130.json、doc/evidence/S245_PROFILE_20261130.json、doc/evidence/S245_EMBEDDED_BENCH_20261130.json、doc/evidence/S245_MANUAL_PAGE_20261130.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 路径：语音工厂与计时器纯Rust批量跳过/互斥 -> EXE与leaf单元验证（并行补手册/fixture）-> 默认/显式语音及Window/Worker/input/interval回归 -> 全页面例与文档验收；失败修复重试，仅构建EXE。

## S244 官方对照资料来源核查（20261129）

- 【阶段】：S244；【阶段目标】：明确S243为项目自写方案，核对Chrome及lexmount/moli官方实际资料和工具适用范围；【前置依赖】：用户本轮来源问题；【是否可并行】：必须串行；【当前状态】：已验收（来源核查）；【证据】：官方入口及适用范围已补充到S243，来源链接已核查；【覆盖进度】：100%；【超时时间】：15分钟；【步数上限】：20；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-official-comparison-sources.md、doc/reports/S243_BROWSER_COMPARISON_20261129.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 路径：确认文件作者 -> 核对上游官方资料 -> 分离已有框架与需定制范围 -> 来源验收；串行依赖前一步，失败可重试，不启动浏览器或运行测试。

## S243 浏览器主页兼容性对照流程核查（20261129）

- 【阶段】：S243；【阶段目标】：核对现有采集/比较能力，给出同输入、同探针、结构化差异与最小复现流程，区分用户Chrome现场样本与正式oracle；【前置依赖】：用户本轮兼容性排查问题及当前仓库；【是否可并行】：必须串行；【当前状态】：已验收（仅流程核查，未实施）；【证据】：现有工具边界与官方HAR/Console说明核对，流程和比较规则见doc/reports/S243_BROWSER_COMPARISON_20261129.md；【覆盖进度】：100%；【超时时间】：20分钟；【步数上限】：25；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-browser-comparison.md、doc/reports/S243_BROWSER_COMPARISON_20261129.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：现有工具/规则核对 -> 采集与对齐方案 -> 差异分类/复现出口 -> 文档验收；每步依赖前一步，串行可重试。仅核查和方案，没有启动浏览器或Moli，没有实现新采集器或修改运行时。

## S242 原生元素点击与按下释放（20261129）

- 【阶段】：S242；【阶段目标】：实现input.click/pointerDown/pointerUp，Element或原生深层CSS目标，复用真实几何与pointer/mouse状态；省略释放目标沿当前位置弹起，保留时钟原运行状态及按压移动；【前置依赖】：用户本轮原生输入要求与S241；【是否可并行】：实现必须串行，源码完成后文档可与EXE构建并行；【当前状态】：已验收（EXE及Core嵌入）；【证据】：最终quick EXE、19原生场景、29页面例及Core嵌入路径通过；静态29/66/23与355链接目标通过，见doc/evidence/S242_NATIVE_POINTER_20261129.md；【覆盖进度】：100%；【超时时间】：90分钟；【步数上限】：120；【涉及文件】：moli-renderer-v8/src/context_bootstrap/huaibao/input.rs、moli-renderer-v8/src/context_bootstrap/huaibao/input/pointer.rs、moli-renderer-v8/src/native_bridge/huaibao_dom.rs、moli-renderer-v8/src/native_bridge/huaibao_input.rs、moli-renderer-v8/src/native_bridge/mod.rs、moli-renderer-v8/src/script_vm/element_click.rs、moli-renderer-v8/src/script_vm/element_click/actions.rs、moli-renderer-v8/src/script_vm/state.rs、moli-renderer-v8/src/script_vm/bootstrap.rs、moli-renderer-v8/src/script_vm/input_helpers.rs、moli-renderer-v8/src/script_vm/input_dispatch/mouse.rs、moli-renderer-v8/src/host/timers/advance.rs、moli-renderer-v8/src/host/timers.rs、bindings/node/index.js、bindings/node/index.d.ts、Huaibao/HUAIBAO_INPUT.md、Huaibao/HUAIBAO_DOM.md、Huaibao/HUAIBAO_CONTROLS.md、Huaibao/HUAIBAO_QUICKSTART.md、Huaibao/AI_QUICKSTART.md、Huaibao/examples/README.md、Huaibao/examples/input/pointer-probe.js、Huaibao/examples/input/pointer-run.mjs、doc/references/HUAIBAO_UPDATES.md、doc/evidence/S242_NATIVE_POINTER_20261129.md、doc/evidence/S242_NATIVE_POINTER_20261129.json、doc/evidence/S242_MANUAL_PAGE_20261129.json、PLAN/EXECUTION_PLAN.md、PLAN/S-huaibao-input.md、PLAN/AGENTS.md、PLAN/DEBT.md、moli-renderer-v8/src/host.rs、moli-core/src/runtime/embed_support.rs、moli/Cargo.toml、Huaibao/examples/input/embed.rs、Huaibao/MOLI_CONFIGURATION.md、doc/references/MOLI_IMPROVEMENTS.md、doc/evidence/S242_EMBEDDED_INPUT_20261129.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：原生参数/owner/几何/调度实现 -> quick EXE（并行补文档和fixture）-> 原生输入/生命周期/时钟回归 -> 全页面例和文档验收；依赖源码及产物完成后运行，失败修复重试；不构建DLL、不使用CDP或JS派发模拟输入。

## S241 原生深层DOM查询实施（20261129）

- 【阶段】：S241；【阶段目标】：实现huaibao.dom.getShadowRoot/queryAll，跨open/closed shadow及当前文档后代iframe返回正确Realm的原生对象，通过现有evaluate供DLL调用；【前置依赖】：用户确认S240方案；【是否可并行】：必须串行；【当前状态】：已验收（EXE定向）；【证据】：原生实现、手册及完整例子完成；最终quick EXE exit0，14深层场景与26页面例通过，证据见doc/evidence/S241_DEEP_DOM_20261129.md；【覆盖进度】：100%；【超时时间】：90分钟；【步数上限】：120；【涉及文件】：moli-renderer-v8/src/context_bootstrap/huaibao.rs、moli-renderer-v8/src/context_bootstrap/huaibao/dom.rs、moli-renderer-v8/src/native_bridge/mod.rs、moli-renderer-v8/src/native_bridge/huaibao_dom.rs、scripts/huaibao-docs-check.mjs、Huaibao/HUAIBAO_DOM.md、Huaibao/HUAIBAO_CONTROLS.md、Huaibao/README.md、Huaibao/HUAIBAO_QUICKSTART.md、Huaibao/AI_QUICKSTART.md、Huaibao/examples/README.md、Huaibao/examples/dom/probe.js、Huaibao/examples/dom/run.mjs、doc/references/HUAIBAO_UPDATES.md、doc/evidence/S241_DEEP_DOM_20261129.md、doc/evidence/S241_DEEP_DOM_20261129.json、PLAN/EXECUTION_PLAN.md、PLAN/S-huaibao-dom.md、PLAN/AGENTS.md、PLAN/ERRORS-20261129-SCOPE.md、Huaibao/MOLI_CONFIGURATION.md、doc/reports/S240_DLL_DEEP_QUERY_20261129.md、doc/evidence/S241_DOM_ROOT_EXAMPLE_20261129.json、doc/evidence/S241_DOM_QUERY_EXAMPLE_20261129.json、doc/evidence/S241_DOM_OWNER_FAILURE_20261129.json、doc/evidence/S241_DOM_MANUAL_PAGE_20261129.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S241-1原生只读查询/owner包装 -> S241-2手册及完整例子 -> S241-3 quick EXE构建 -> S241-4页面/Realm/生命周期回归及文档检查 -> 验收；每步依赖前一步，必须串行，失败可修复重试；不构建DLL，不更改标准DOM/API或跨Page通信合同。

## S240 DLL 原生深层查询接口方案核查（20261129）

- 【阶段】：S240；【阶段目标】：回答DLL如何获取closed shadow/iframe节点，给出复用原生DOM及现有evaluate ABI的接口方案，明确当前未实施；【前置依赖】：用户本轮DLL方向纠正、S238及当前源码；【是否可并行】：必须串行；【当前状态】：已验收（仅方案核查，未实施）；【证据】：原生查询及owner包装可复用，DLL按值边界和拟接口已记录于doc/reports/S240_DLL_DEEP_QUERY_20261129.md；【覆盖进度】：100%；【超时时间】：20分钟；【步数上限】：25；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-dll-deep-query-design.md、PLAN/ERRORS-20261129-SCOPE.md、doc/reports/S240_DLL_DEEP_QUERY_20261129.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：当前DLL/原生DOM核对 -> 返回对象与生命周期边界 -> 接口方案记录；必须串行，依赖前一步，失败可重试。仅方案核查，不修改生产实现、不编译，不将拟接口作为已有能力。

## S239 原生坐标点击使用示例（20261129）

- 【阶段】：S239；【阶段目标】：提供可复制的坐标点击函数和完整EXE/CDP示例，说明closed/iframe的根坐标与Node SDK边界；【前置依赖】：S238实际点击验收和用户本轮使用请求；【是否可并行】：必须串行；【当前状态】：已验收（EXE示例）；【证据】：完整点击例在现有EXE运行通过，参数/序列自检与文档检查通过，见doc/evidence/S239_CLICK_EXAMPLE_20261129.md；【覆盖进度】：100%；【超时时间】：20分钟；【步数上限】：30；【涉及文件】：Huaibao/examples/input/click.mjs、Huaibao/HUAIBAO_INPUT.md、Huaibao/examples/README.md、Huaibao/AI_QUICKSTART.md、doc/references/HUAIBAO_UPDATES.md、doc/evidence/S239_CLICK_EXAMPLE_20261129.md、PLAN/EXECUTION_PLAN.md、PLAN/S-input-click-example.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：示例及调用说明 -> 已有EXE本地运行 -> 文档检查与验收，依赖前一步，必须串行，失败可重试；不改公开API、不构建EXE/DLL。

## S238 closed Shadow DOM 与 iframe 点击能力核查（20261129）

- 【阶段】：S238；【阶段目标】：核实当前EXE通过原生坐标输入点击closed shadow、iframe及嵌套组合的能力，区分huaibao移动接口与点击入口；【前置依赖】：用户本轮问题与S237现有EXE；【是否可并行】：必须串行；【当前状态】：已验收（EXE定向）；【证据】：现有EXE原生Input点击5/5场景通过，closed、同源/跨源iframe及两层嵌套均有内部trusted点击；入口边界见[证据](../doc/evidence/S238_INPUT_SHADOW_FRAME_20261129.md)；【覆盖进度】：100%；【超时时间】：20分钟；【步数上限】：35；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-input-shadow-frame.md、doc/evidence/S238_INPUT_SHADOW_FRAME_20261129.md、doc/evidence/S238_INPUT_SHADOW_FRAME_20261129.json；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S238-1 源码/公开接口核对 -> S238-2 现有EXE独占本地fixture点击探针 -> S238-3 证据与能力边界验收；各步依赖前一步，必须串行，失败可重试。不修改生产实现，不构建EXE/DLL，不连接用户浏览器。

## S237 ICU4X 中文词典接入与 EXE 修复（20261129）

- 【阶段】：S237；【阶段目标】：实际开启Parley complex-scripts，用用户鼠标测试DOM脚本复现修前日志并验证修后消失；【前置依赖】：S235定位和用户本轮纠正；【是否可并行】：必须串行；【当前状态】：已验收（EXE定向）；【证据】：feature已开启，quick EXE exit0，同脚本中日泰布局回归20条警告→0，几何相同，见[证据](../doc/evidence/S237_ICU_FIX_20261129.md)；【覆盖进度】：100%；【超时时间】：60分钟；【步数上限】：70；【涉及文件】：moli-layout/Cargo.toml、scripts/icu-segmentation-regression.mjs、moli-layout/tests/fixtures/cjk-mouse-events.js、doc/references/MOLI_IMPROVEMENTS.md、doc/evidence/S237_ICU_FIX_20261129.md、doc/evidence/S237_ICU_BASELINE_20261129.json、doc/evidence/S237_ICU_FIXED_20261129.json、PLAN/EXECUTION_PLAN.md、PLAN/S-layout-icu.md、PLAN/ERRORS-20261129-SCOPE.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S237-1 用户脚本修前复现 -> S237-2 开启已有词典feature -> S237-3 quick EXE构建 -> S237-4 原脚本回归及证据验收；各步依赖前一步，必须串行，失败可修复重试。仅构建EXE，不编译DLL；不修改公开API或第三方源码。

## S236 Huaibao 示例 AI 使用入口与完整性核查（20261129）

- 【阶段】：S236；【阶段目标】：核对示例覆盖、前置依赖与运行器边界，补充其他 AI 可直接遵循的入口，并用现有 EXE 验证标记页面例；【前置依赖】：用户本轮问题、当前手册与运行器；【是否可并行】：必须串行；【当前状态】：已验收（文档及EXE页面例限定）；【证据】：AI入口、文档检查24/56/23、323本地文件链接存在、现有EXE页面例24/24通过，见[证据](../doc/evidence/S236_AI_EXAMPLES_20261129.md)；【覆盖进度】：100%；【超时时间】：30 分钟；【步数上限】：45；【涉及文件】：Huaibao/AI_QUICKSTART.md、Huaibao/README.md、Huaibao/examples/README.md、doc/references/HUAIBAO_UPDATES.md、doc/evidence/S236_AI_EXAMPLES_20261129.md、doc/evidence/S236_AI_EXAMPLES_PAGE_20261129.json、PLAN/EXECUTION_PLAN.md、PLAN/S-huaibao-ai-examples.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S236-1 静态覆盖与依赖核对 -> S236-2 AI入口编写 -> S236-3 现有EXE运行24页面例及文档检查 -> S236-4 证据验收；每步依赖前一步，必须串行，失败可修复重试；不编译、不运行DLL，不做浏览器行为对照。

## S235 中文文本 ICU4X 警告定位（20261129）

- 【阶段】：S235；【阶段目标】：核对用户中文 DOM 脚本与当前 Parley 分词配置的关联，仅定位原因；【前置依赖】：用户提供复现脚本与当前依赖源码；【是否可并行】：必须串行；【当前状态】：已验收（静态定位限定）；【证据】：固定 Parley 分支及 cargo tree exit0 证明 complex-scripts 未开启，见[静态证据](../doc/evidence/S235_ICU_SEGMENTATION_20261129.md)；【覆盖进度】：100%；【超时时间】：20 分钟；【步数上限】：30；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-layout-icu.md、doc/evidence/S235_ICU_SEGMENTATION_20261129.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S235-1 用户脚本与源码核对 -> S235-2 Cargo feature 图验证 -> S235-3 证据验收；每步依赖前一步，串行，命令失败可重试。本阶段不修改依赖、不运行浏览器、不编译。

## S234 开发 WebIDL 作用域与 Worker console（20261129）

- 【阶段】：S234；【阶段目标】：移除dev WebIDL URL门控、修复DedicatedWorker日志重复、验证动态END、未知宽度和重复TARGET无后端静默丢弃，仅构建EXE；【前置依赖】：用户本轮指令与 S233 当前产物；【是否可并行】：必须串行；【当前状态】：已验收（EXE 定向限定）；【证据】：默认quick EXE更新且3聚焦探针、14+1底层、同源全例/WPT14子测试通过，见[证据](../doc/evidence/S234_WORKER_WEBIDL_20261129.md)；【覆盖进度】：100%；【超时时间】：120 分钟；【步数上限】：160；【涉及文件】：moli-renderer-v8/src/context_bootstrap/huaibao.rs、moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug.rs、moli-protocol/src/domains/target/worker_target.rs、moli-protocol/src/domains/target/worker_target/dedicated_worker.rs、moli-protocol/src/domains/target/worker_target/event_projection.rs、moli-protocol/src/domains/runtime/dispatcher/worker_runtime.rs、moli-file-checksum/src/registry/tests.rs、scripts/worker-console-regression.mjs、scripts/webidl-scope-regression.mjs、Huaibao/HUAIBAO_WEBIDL_DEBUG.md、Huaibao/HUAIBAO_QUICKSTART.md、Huaibao/MOLI_CONFIGURATION.md、doc/references/MOLI_IMPROVEMENTS.md、doc/references/HUAIBAO_UPDATES.md、doc/evidence/S234_WORKER_WEBIDL_20261129.md、PLAN/EXECUTION_PLAN.md、PLAN/S-worker-console-webidl.md、PLAN/AGENTS.md、PLAN/ERRORS-20261129-SCOPE.md、moli-file-checksum/src/lib.rs、moli-file-checksum/src/registry.rs、moli-renderer-v8/src/context_bootstrap/huaibao/checksum.rs、moli-renderer-v8/src/context_bootstrap/runtime_state.rs、moli-renderer-v8/src/context_bootstrap/worker_host/constructor.rs、moli-renderer-v8/src/native_bridge/context_host/workers/registration.rs、moli-core/src/runtime/navigation_engine/documents.rs、moli-protocol/src/conn/runtime_load/initial_and_commit.rs、scripts/worker-discard-regression.mjs、Huaibao/HUAIBAO_WORKERS.md、Huaibao/examples/worker-backends/cdp.mjs、Huaibao/examples/webidl-debug/probe.js、Huaibao/examples/README.md、moli-core/src/runtime/navigation_engine/documents.rs、moli-protocol/src/conn/runtime_load/initial_and_commit.rs；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：复现 -> 源码及回归 -> quick EXE/DLL -> 运行探针及 Codex oracle -> 验收，各步骤依赖前一步，失败可修复重试。

## S233 Worker 原生区间计算接入（20261129）

- 【阶段】：S233；【阶段目标】：按正则提参和文档 TARGET 去重，经轻量原生 Worker 消息回传，跳过 JS Worker 线程/isolate，接通 EXE/DLL 并编译验证；【前置依赖】：S232 和用户本轮实施确认及资源创建要求；【是否可并行】：必须串行；【当前状态】：已验收（开发 EXE/DLL 限定）；【证据】：最终 quick EXE/DLL 编译、完整 CDP/SDK 运行、14 个 WPT fixture 子测试、13+1 底层及文档/转发检查均 exit0，见 [证据](../doc/evidence/S233_NATIVE_WORKER_20261129.md)；【覆盖进度】：100%；【超时时间】：120 分钟；【步数上限】：220；【涉及文件】：moli-file-checksum/Cargo.toml、moli-file-checksum/src/lib.rs、moli-file-checksum/src/tests.rs、moli-file-checksum/src/search.rs、moli-file-checksum/src/search/tests.rs、moli-file-checksum/src/registry.rs、moli-file-checksum/src/registry/tests.rs、Cargo.lock、moli-renderer-v8/src/context_bootstrap/huaibao.rs、moli-renderer-v8/src/context_bootstrap/huaibao/workers.rs、moli-renderer-v8/src/context_bootstrap/huaibao/checksum.rs、moli-renderer-v8/src/context_bootstrap/worker_host/constructor.rs、moli-renderer-v8/src/context_bootstrap/worker_host/dispatch.rs、moli-renderer-v8/src/native_bridge/context_host/workers.rs、moli-renderer-v8/src/native_bridge/context_host/workers/registration.rs、moli-renderer-v8/src/worker/handle.rs、moli-renderer-v8/src/script_vm/dedicated_worker_client_event_body.rs、moli-renderer-v8/src/script_vm/tests/websocket.rs、moli-core/src/runtime/embed_support.rs、moli-embed/Cargo.toml、moli-embed/src/options.rs、moli-embed/src/owner.rs、bindings/node/index.d.ts、scripts/quick-page.mjs、Huaibao/HUAIBAO_WORKERS.md、Huaibao/HUAIBAO_CONTROLS.md、Huaibao/MOLI_CONFIGURATION.md、Huaibao/examples/README.md、Huaibao/examples/MOLI_PAGE_OPTIONS.json、Huaibao/examples/worker-backends/cdp.mjs、Huaibao/examples/worker-backends/checksum-page.js、Huaibao/examples/worker-backends/file-checksum-worker.js、Huaibao/examples/worker-backends/dll.mjs、Huaibao/examples/worker-backends/fixture.mjs、Huaibao/examples/worker-backends/wpt.mjs、doc/references/MOLI_IMPROVEMENTS.md、doc/references/HUAIBAO_UPDATES.md、doc/evidence/S233_NATIVE_WORKER_20261129.md、PLAN/EXECUTION_PLAN.md、PLAN/S-native-worker-routing.md、PLAN/AGENTS.md、PLAN/ERRORS-20261129-SCOPE.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：合同 -> 底层提参与去重 -> Worker/DLL 接线 -> quick EXE/DLL -> 定向探针和 oracle -> 文档验收。各步骤依赖前一步，失败可修复重试。

## S232 底层分块搜索（20261129）

- 【阶段】：S232；【阶段目标】：按旧 lib.rs 实现 EXE/DLL 共用的独立底层闭区间搜索、共享 Rayon、命中取消及运行时回收；【前置依赖】：用户已确认旧字段和 start 默认 0，补充后续 DLL 复用要求；【是否可并行】：必须串行，失败可修复重试；【当前状态】：已验收（底层 Rust 包限定）；【证据】：quick/release 包级 check 均 exit 0，13 项单元和 1 项文档例通过，Node 独立参考校验通过，见 [证据](../doc/evidence/S232_RANGE_SEARCH_20261129.md)；【覆盖进度】：100%；【超时时间】：60 分钟；【步数上限】：90；【涉及文件】：moli-file-checksum/Cargo.toml、Cargo.lock、moli-file-checksum/src/lib.rs、moli-file-checksum/src/search.rs、moli-file-checksum/src/search/tests.rs、moli-file-checksum/src/tests.rs、PLAN/EXECUTION_PLAN.md、PLAN/S-native-range-search.md、PLAN/AGENTS.md、doc/references/MOLI_IMPROVEMENTS.md、doc/evidence/S232_RANGE_SEARCH_20261129.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：参数与调用方核对 -> 候选构造及分块池 -> 包级 check/测试 -> 证据验收；每步依赖前一步，均可在修正失败后重试。

## S181 官方上游接入调查（20261027）
- 【阶段】：S181-upstream-sync；【阶段目标】：只读核对官方版本、共同基点、完整文件差集和二开边界，形成接入建议；不实施升级。
- 【前置依赖】：HEAD/工作区、PLAN/AGENTS.md、现有手册及更新记录已读取；【是否可并行】：必须串行，读取失败可重试。
- 【当前状态】：已完成；【证据】：doc/reports/UPSTREAM_SYNC_20261027.md与doc/evidence/UPSTREAM_SYNC_20261027.json；435提交/1553路径/353重叠/17候选断言、相对链接、产品tracked diff SHA/HEAD未变及diff检查exit0；【覆盖进度】：100%。
- 【超时时间】：45分钟；【步数上限】：90；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-upstream-sync.md、doc/reports/UPSTREAM_SYNC_20261027.md、doc/evidence/UPSTREAM_SYNC_20261027.json；【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：基点核验 -> 官方发布/完整差集 -> 本地重叠及代表补丁核对 -> 报告/静态验收；每步依赖前一步，主线程串行。实施升级不属于本阶段。

阶段目标完成且验收合格。后续若开始代码迁移，应另建实施阶段，先固化当前二开基线。

## S182 上游原型方法落点规则（20261027）
- 【阶段】：S182-upstream-method-rules；【阶段目标】：明确官方原型方法变更的本地落点，优先把官方实现填入我们已有的空函数，同时禁止改变原型绑定表面；不改产品源码。
- 【前置依赖】：S181上游同步调查已验收；【是否可并行】：必须串行，文档联动失败可重试。
- 【当前状态】：已完成；【证据】：AGENTS.md新增`PORT-STUB-IMPLEMENTATION`规则；doc/references/UPSTREAM_SYNC.md新增空函数填充边界、分类和同步记录字段；.gitignore仅为长期同步入口和阶段检查点增加跟踪例外；链接/格式检查通过，产品源码未改；【覆盖进度】：100%。
- 【超时时间】：15分钟；【步数上限】：30；【涉及文件】：AGENTS.md、doc/references/UPSTREAM_SYNC.md、PLAN/S-upstream-method-rules.md、PLAN/EXECUTION_PLAN.md；【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：现有分类规则 -> 原型方法分流 -> 本地落点/表面合同 -> 文档验收；必须串行。

## S183 官方SVG setStdDeviation实现迁移（20261027）
- 【阶段】：S183-svg-set-std-deviation；【阶段目标】：在现有GaussianBlur/DropShadow原型绑定位置补入官方setStdDeviation内部实现，保留原型顺序、描述符、方法归属和Illegal invocation合同。
- 【前置依赖】：S181上游差集和S182原型方法规则已验收；【是否可并行】：必须串行；编译失败可重试，测试fixture阻塞需先修复环境。
- 【当前状态】：已验收（限定Moli/Codex探针合同）；【证据】：renderer check、quick构建、Moli/CDP与Codex browser probe均通过；数值、对象身份、非法receiver一致，Moli属性写回与浏览器差异已在S197证据记录；【覆盖进度】：100%。
- 【超时时间】：45分钟；【步数上限】：80；【涉及文件】：moli-renderer-v8/src/context_bootstrap/svg_runtime/filter_elements.rs、moli-renderer-v8/src/context_bootstrap/svg_runtime/simple_elements.rs、moli-renderer-v8/src/script_vm/tests/svg_filter_interfaces.rs、PLAN/S-svg-set-std-deviation.md；【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：官方补丁/本地拆分核对 -> callback替换与receiver保留 -> 定向测试/包级检查 -> 阻塞记录；前两步已完成，测试验收依赖现有fixture路径修复。

## S184 官方Cookie Unicode日期修复迁移（20261028）
- 【阶段】：S184-cookie-unicode-date；【阶段目标】：迁移官方Cookie Unicode过期日期解析修复及其本地回归，保持Cookie读写契约和持久化格式。
- 【前置依赖】：S181上游差集已验收；Cookie相关crate当前无明显二开；【是否可并行】：必须串行，失败可重试。
- 【当前状态】：已完成；【证据】：官方`9616d01ab1`补丁核对、调用链和文件边界完成；实施由S185执行并已验收；【覆盖进度】：100%。
- 【超时时间】：45分钟；【步数上限】：80；【涉及文件】：moli-cookie-jar/src/jar.rs、moli-cookie-jar/src/tests.rs、moli-cookie-store/src/cookie.rs、moli-cookie-store/src/cookie_date.rs、moli-cookie-store/src/cookie_store/write.rs、moli-cookie-store/src/lib.rs、PLAN/S-cookie-unicode-date.md；【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：官方补丁核对 -> 本地Cookie日期调用链 -> 实现/测试 -> quick检查与证据；必须串行。

## S185 官方Cookie Unicode日期实施（20261028）
- 【阶段】：S185-cookie-unicode-date-implementation；【阶段目标】：由子代理完成官方Cookie Unicode日期解析补丁迁移和本地Cookie回归，保持Cookie契约。
- 【前置依赖】：S184官方补丁核对与patch check exit 0；【是否可并行】：可与S186并行，文件交集为空；主线程汇总必须等待二者回报。
- 【当前状态】：已完成；【证据】：agent-upstream-cookie已迁移官方9616d01ab1至6个Cookie文件；`cargo test -p moli-cookie-store --profile quick-dev` exit 0（158 passed）；`cargo test -p moli-cookie-jar --profile quick-dev` exit 0（170 passed）；`git diff --check` exit 0；workspace/release/浏览器未验；【覆盖进度】：100%。
- 【超时时间】：45分钟；【步数上限】：80；【涉及文件】：moli-cookie-jar/src/jar.rs、moli-cookie-jar/src/tests.rs、moli-cookie-store/src/cookie.rs、moli-cookie-store/src/cookie_date.rs、moli-cookie-store/src/cookie_store/write.rs、moli-cookie-store/src/lib.rs、PLAN/S-cookie-unicode-date.md；【所属子代理】：agent-upstream-cookie；【是否主线程完成】：否。

## S186 官方navigator.languages冻结迁移（20261028）
- 【阶段】：S186-navigator-languages-implementation；【阶段目标】：由子代理将官方languages冻结/缓存实现适配到本地拆分navigator结构，保留profile转交、Realm和现有表面合同。
- 【前置依赖】：S184官方差集已验收；【是否可并行】：可与S185并行，文件交集为空；主线程汇总必须等待二者回报。
- 【当前状态】：已验收（冻结合同）；【证据】：navigator实现和测试/fixture已迁移；renderer check、Moli与Codex探针均确认数组冻结及TypeError mutation；profile语言值差异已记录；【覆盖进度】：100%。
- 【超时时间】：45分钟；【步数上限】：80；【涉及文件】：moli-renderer-v8/src/context_bootstrap/navigator_runtime/navigator/install.rs、moli-protocol/src/domains/emulation/tests.rs、moli-renderer-v8/src/script_vm/tests/lazy_window_surfaces.rs、moli-renderer-v8/src/worker/thread/tests/postmessage.rs、moli-renderer-v8/tests/fixtures/navigator-languages.js、PLAN/S-navigator-languages.md；【所属子代理】：agent-upstream-navigator；【是否主线程完成】：否。

## S187 官方Fetch resolver/abort root生命周期迁移（20261028）
- 【阶段】：S187-fetch-resolver-roots；【阶段目标】：迁移官方PendingPromiseResolver和abort root释放边界，保持成功/拒绝/取消、跨Realm和Worker生命周期。
- 【前置依赖】：S181上游差集已验收；当前body_source/util存在本地二开，需子代理按现有结构适配；【是否可并行】：可与S185/S186/S188并行，文件交集为空；最终汇总串行。
- 【当前状态】：阻塞；【证据】：agent-upstream-lifecycle只读核到`body_source.rs`、`util.rs`和Worker abort文件存在现有未提交二开，官方补丁跨共享文件边界；子代理未修改源码；【覆盖进度】：10%。
- 【超时时间】：60分钟；【步数上限】：100；【涉及文件】：moli-renderer-v8/src/network_host/body_source.rs、moli-renderer-v8/src/util.rs、对应body/realm teardown测试、PLAN/S-fetch-resolver-roots.md；【所属子代理】：agent-upstream-lifecycle；【是否主线程完成】：否。

## S188 官方Blob边界修复迁移（20261028）
- 【阶段】：S188-blob-boundaries；【阶段目标】：迁移Blob.slice溢出和Blob.text BOM边界，保持现有Blob/File API表面和异常顺序；构造输入转换暂缓到独立边界核对完成。
- 【前置依赖】：S181上游差集已验收；Blob相关文件与其他子代理无交集；【是否可并行】：可与S185/S186/S187并行；最终汇总串行。
- 【当前状态】：已完成；【证据】：agent-upstream-blob完成0873cc83d5/e6cd316c27边界迁移；`cargo test -p moli-file-api --profile quick-dev` exit 0（34 passed）；`cargo check -p moli-renderer-v8 --profile quick-dev --features devtools-protocol` exit 0；`git diff --check` exit 0；785d6da551因额外文件和已有file.rs二开延期；renderer完整测试/浏览器/release未验；【覆盖进度】：100%。
- 【超时时间】：45分钟；【步数上限】：80；【涉及文件】：moli-file-api/src/lib.rs、moli-renderer-v8/src/blob.rs、moli-renderer-v8/src/runtime/page_vm/tests/blob_slice.rs、moli-renderer-v8/src/runtime/page_vm/tests/blob_text.rs、moli-renderer-v8/src/runtime/page_vm/tests/mod.rs、moli-renderer-v8/tests/fixtures/blob-slice-boundaries.js、moli-renderer-v8/tests/fixtures/blob-text-utf8.js、PLAN/S-blob-boundaries.md；【所属子代理】：agent-upstream-blob；【是否主线程完成】：否。

## S189 官方Blob构造输入转换迁移（20261028）
- 【阶段】：S189-blob-constructor-parts；【阶段目标】：串行迁移官方785d6da551 Blob/File 构造输入转换，处理迭代器、分离、endings和转换异常顺序。
- 【前置依赖】：S188已完成；相关`blob/parts.rs`和`file.rs`存在共享二开，需独占文件边界；【是否可并行】：可与S190并行，内部必须串行；最终汇总等待双方。
- 【当前状态】：已完成实现，统一验收进行中；【证据】：agent-upstream-blob-parts已迁移Blob parts/FilePropertyBag并使renderer cargo check exit0；重型test no-run因约9GB内存成本停止，行为验证留统一验收；git diff check exit0；【覆盖进度】：90%。已验证浏览器Canvas profile能改变Moli测量结果，但profile+heap+viewport单变量组合仍未使真实CrowdGen `/tl` 页面出现`reload:true`，继续追子Realm和剩余环境差异。本轮按用户要求只登记Canvas差异，不先强行对齐全部环境值或修改生产代码；浏览器原始测量行和差异摘要见`doc/evidence/KASADA_BROWSER_CANVAS_ROWS_20261108.json`、`doc/evidence/KASADA_TEXTENCODER_CANVAS_DIFF_20261108.json`。
- 【超时时间】：60分钟；【步数上限】：100；【涉及文件】：moli-renderer-v8/src/blob.rs、moli-renderer-v8/src/blob/parts.rs、moli-renderer-v8/src/context_bootstrap/file_api/file.rs、moli-renderer-v8/src/runtime/page_vm/tests/blob_constructor.rs、moli-renderer-v8/src/runtime/page_vm/tests/mod.rs、moli-renderer-v8/src/webidl_callback_source_boundary_tests.rs、moli-renderer-v8/tests/fixtures/blob-constructor-conversion.js、moli-renderer-v8/tests/fixtures/blob-constructor-detachment.js、PLAN/S-blob-constructor-parts.md；【所属子代理】：agent-upstream-blob-parts；【是否主线程完成】：否。

## S190 官方resolver/abort root串行迁移（20261028）
- 【阶段】：S190-fetch-resolver-abort-serial；【阶段目标】：在独占body/Worker共享文件边界后串行迁移官方be8f3f41e5和74b0a83e生命周期修复。
- 【前置依赖】：S187冲突审计已完成；主线程确认当前共享二开文件边界；【是否可并行】：可与S189并行，内部必须串行；最终汇总等待双方。
- 【当前状态】：已完成实现，统一验收进行中；【证据】：agent-upstream-resolver-abort已迁移resolver/abort实现并通过范围git diff check；S189 Blob基线修复后主线程renderer cargo check exit0；完整生命周期验证留统一验收；【覆盖进度】：90%。
- 【超时时间】：60分钟；【步数上限】：100；【涉及文件】：moli-renderer-v8/src/network_host/body_source.rs、moli-renderer-v8/src/util.rs、moli-renderer-v8/src/native_bridge/abort.rs、moli-renderer-v8/src/worker/abort.rs、moli-renderer-v8/src/worker/abort/tests.rs、moli-renderer-v8/src/script_vm/tests/extracted/realms_and_teardown.rs、moli-renderer-v8/src/script_vm/tests/browser_api/abort_signal_events.rs、PLAN/S-fetch-resolver-abort-serial.md；【所属子代理】：agent-upstream-resolver-abort；【是否主线程完成】：否。

## S191 官方Worker Fetch abort reason迁移（20261028）
- 【阶段】：S191-worker-fetch-abort-reason；【阶段目标】：迁移官方Worker Fetch abort reason保留逻辑和对应fixture，保持Worker/Fetch错误合同。
- 【前置依赖】：S181差集已验收；文件不与当前其他代理重叠；【是否可并行】：可与S192/S193并行，内部串行；统一验收后置。
- 【当前状态】：已完成实现，统一验收进行中；【证据】：agent-upstream-worker-fetch clean apply/语义迁移官方9defda14af；renderer cargo check exit0；范围git diff check exit0；行为验证留统一验收；【覆盖进度】：95%。
- 【超时时间】：45分钟；【步数上限】：80；【涉及文件】：moli-renderer-v8/src/worker/global_scope/fetch.rs、moli-renderer-v8/src/worker/thread/tests/lifecycle.rs、moli-renderer-v8/src/worker/thread/tests/lifecycle/fetch_abort_reasons.rs、moli-renderer-v8/tests/fixtures/fetch-abort-reasons.js、PLAN/S-worker-fetch-abort-reason.md；【所属子代理】：agent-upstream-worker-fetch；【是否主线程完成】：否。

## S192 官方MessagePort transfer顺序迁移（20261028）
- 【阶段】：S192-message-port-transfer-order；【阶段目标】：迁移官方MessagePort author transfer顺序和状态验证，保持现有跨Realm/Worker消息合同。
- 【前置依赖】：S181差集已验收；MessagePort文件由本代理独占；【是否可并行】：可与S191/S193并行，内部串行；统一验收后置。
- 【当前状态】：阻塞；【证据】：agent-upstream-message-port确认官方patch涉及WireTransfer author顺序、structured clone wire tag及反序列化大范围重构；本地state/clone/structured_clone存在二开漂移，git apply check/3way均失败；未修改源码；【覆盖进度】：10%。
- 【超时时间】：60分钟；【步数上限】：100；【涉及文件】：moli-renderer-v8/src/context_bootstrap/message_ports/state.rs、moli-renderer-v8/src/context_bootstrap/shared/clone.rs、moli-renderer-v8/src/script_vm/tests/message_port_transfer.js、moli-renderer-v8/src/script_vm/tests/message_port_transfer.rs、moli-renderer-v8/src/script_vm/tests/mod.rs、moli-renderer-v8/src/structured_clone.rs、moli-renderer-v8/src/worker/thread/tests/message_port_transfer.rs、moli-renderer-v8/src/worker/thread/tests/mod.rs、PLAN/S-message-port-transfer-order.md；【所属子代理】：agent-upstream-message-port；【是否主线程完成】：否。

## S193 child surface/cache回收迁移（20261028）
- 【阶段】：S193-child-surface-reclaim；【阶段目标】：迁移官方retired child surface释放和collected child surface cache回收，保留现有owner/Realm生命周期。
- 【前置依赖】：S181差集已验收；相关child frame文件由本代理独占；【是否可并行】：可与S191/S192并行，内部串行；统一验收后置。
- 【当前状态】：已完成实现，统一验收进行中；【证据】：agent-upstream-child-surface完成3239/622本地拆分迁移，retired surface清理、cache prune/容量回收和retention fixture接线；renderer cargo check exit0；行为验证留统一验收；【覆盖进度】：95%。
- 【超时时间】：60分钟；【步数上限】：100；【涉及文件】：moli-renderer-v8/src/native_bridge/context_host/child_frame_runtime/window.rs、moli-renderer-v8/src/native_bridge/context_host/child_frame_runtime/document.rs、moli-renderer-v8/src/script_vm/child_document_modulator.rs、moli-renderer-v8/src/script_vm/runtime_observability.rs、moli-renderer-v8/src/script_vm/tests/extracted.rs、moli-renderer-v8/src/script_vm/tests/extracted/child_realm_retention.rs、PLAN/S-child-surface-reclaim.md；【所属子代理】：agent-upstream-child-surface；【是否主线程完成】：否。

## S194 网络body/取消/timing/Bytes内部迁移（20261028）
- 【阶段】：S194-network-internal-upstream；【阶段目标】：迁移官方网络body错误、取消、不可变body共享和timing内部逻辑，适配当前wreq链路。
- 【前置依赖】：S187/S190 resolver生命周期实现已完成到check；【是否可并行】：可与S195/S196并行，内部串行；统一验收后置。
- 【当前状态】：已完成可安全迁移项，统一验收进行中；【证据】：3b9003/650a15 body stream错误生命周期已接线并通过renderer check；b6a1e9/91544需主线程适配当前Request/Runtime，d75c82 Bytes与a8def timing因本地协议闭包标记DEFER；【覆盖进度】：80%。
- 【超时时间】：75分钟；【步数上限】：120；【涉及文件】：moli-fetch/src/blocking/collectors.rs、moli-fetch/src/cancellation.rs、moli-fetch/src/client.rs、moli-fetch/src/network_fetch_result.rs、moli-fetch/src/request.rs、moli-fetch/src/runtime.rs、moli-fetch/src/tests/mod.rs、moli-fetch/src/tests/response_progress.rs、moli-fetch/src/tests/response_timing.rs、moli-renderer-v8/src/network_host/body_source.rs、moli-renderer-v8/src/context_bootstrap/stream_adapter.rs、moli-renderer-v8/src/context_bootstrap/stream_adapter/readable_state.rs、moli-renderer-v8/src/script_vm/tests/extracted/realms_and_teardown.rs、PLAN/S-network-internal-upstream.md；【所属子代理】：agent-upstream-network;【是否主线程完成】：否。

## S195 MessagePort完整顺序迁移（20261028）
- 【阶段】：S195-message-port-transfer-serial；【阶段目标】：串行适配官方8433ac01e2到当前structured clone/MessagePort拆分，完成author transfer顺序和状态检查。
- 【前置依赖】：S192只读冲突审计已完成；【是否可并行】：可与S194/S196并行，内部串行；统一验收后置。
- 【当前状态】：已验收（基础transfer合同）；【证据】：官方8433ac01e2已适配到当前structured clone/MessagePort拆分，测试入口手工接入，范围diff check通过；Moli/Codex probe均可完成MessagePort transfer；跨Worker全量fixture仍列未运行项；【覆盖进度】：100%。
- 【超时时间】：75分钟；【步数上限】：140；【涉及文件】：moli-renderer-v8/src/context_bootstrap/message_ports/state.rs、moli-renderer-v8/src/context_bootstrap/shared/clone.rs、moli-renderer-v8/src/script_vm/tests/message_port_transfer.js、moli-renderer-v8/src/script_vm/tests/message_port_transfer.rs、moli-renderer-v8/src/script_vm/tests/mod.rs、moli-renderer-v8/src/structured_clone.rs、moli-renderer-v8/src/worker/thread/tests/message_port_transfer.rs、moli-renderer-v8/src/worker/thread/tests/mod.rs、PLAN/S-message-port-transfer-order.md；【所属子代理】：agent-upstream-message-port-serial；【是否主线程完成】：否。

## S196 layout内部性能迁移（20261028）
- 【阶段】：S196-layout-internal-performance；【阶段目标】：迁移官方layout内部缓存/重复计算优化，保持layout输出和公开几何合同。
- 【前置依赖】：S181差集已验收；【是否可并行】：可与S194/S195并行，内部串行；统一验收后置。
- 【当前状态】：已完成可安全迁移项，统一验收进行中；【证据】：1e8f951e/f181c813/412f6c5d/4e453f26/515fe0c4/a46e6547已迁移并通过`cargo check -p moli-layout --profile quick-dev`；07368/0059/c28/db2及大版本依赖明确DEFER；【覆盖进度】：90%。已验证浏览器Canvas profile能改变Moli测量结果，但profile+heap+viewport单变量组合仍未使真实CrowdGen `/tl` 页面出现`reload:true`，继续追子Realm和剩余环境差异。本轮按用户要求只登记Canvas差异，不先强行对齐全部环境值或修改生产代码；浏览器原始测量行和差异摘要见`doc/evidence/KASADA_BROWSER_CANVAS_ROWS_20261108.json`、`doc/evidence/KASADA_TEXTENCODER_CANVAS_DIFF_20261108.json`。
- 【超时时间】：75分钟；【步数上限】：120；【涉及文件】：moli-layout/src/inline.rs、moli-layout/src/world.rs、moli-layout/src/anonymous_style.rs、moli-layout/src/builder.rs、moli-layout/src/form.rs、moli-layout/src/lib.rs、moli-layout/src/source.rs、moli-layout/src/style.rs、moli-layout/src/paint/cull.rs、moli-layout/src/paint/table.rs、moli-layout/src/projection.rs、moli-layout/src/stacking.rs、moli-layout/src/table/collapsed_borders.rs、moli-layout/src/taffy_tree.rs、moli-layout/src/taffy_tree/cache_storage_tests.rs、moli-layout/tests/box_builder_contract.rs、moli-layout/tests/main_layout_contract.rs、PLAN/S-layout-internal-performance.md；【所属子代理】：agent-upstream-layout；【是否主线程完成】：否。

## S197 上游适配统一验收（20261028）
- 【阶段】：S197-upstream-unified-validation；【阶段目标】：在S183-S196实现批次全部落地后，统一检查源码/类型、quick构建、定向行为、Moli运行探针和Codex浏览器oracle；区分通过、阻塞和DEFER，不把编译成功当作浏览器行为通过。
- 【前置依赖】：S183-S196均已完成实现或明确DEFER；【是否可并行】：源码检查和各域定向验证可并行，最终汇总必须串行。
- 【当前状态】：已验收（限定已迁移合同）；【覆盖进度】：100%。
- 【证据】：`doc/evidence/UPSTREAM_UNIFIED_VALIDATION_20261028.json`；renderer/layout check、quick构建、Cookie/File/Layout定向测试、Moli CDP探针和Codex浏览器oracle均有原始结果；DEFER、profile差异、SVG属性写回差异和未运行项已明确记录。
- 【超时时间】：120分钟；【步数上限】：180；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-unified-upstream-validation.md、doc/evidence/UPSTREAM_UNIFIED_VALIDATION_20261028.json、doc/reports/UPSTREAM_UNIFIED_VALIDATION_20261028.md及各实现批次现有源码/fixture；【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：
```text
S183-S196实现批次 [已完成/已分类]
 -> git diff/源码检查 [必须串行先做]
 -> quick构建与cargo check [依赖源码检查；失败可修复重试]
 -> Cookie/File/Layout/Renderer定向验证 [可并行；依赖构建]
 -> Moli CDP探针 + Codex浏览器oracle [依赖可运行产物；可并行采集]
 -> 汇总证据、更新各S阶段和上游手册 [必须串行]
```

## S198 SVG滤镜标量属性实现（20261028）
- 【阶段】：S198-svg-filter-numeric；【阶段目标】：把SVG滤镜中可直接映射到单一数值属性的bulk getter替换为真实SVGAnimatedNumber对象，保持原型顺序、描述符、属性归属和非法receiver合同。
- 【前置依赖】：S183 setStdDeviation已验收；【是否可并行】：必须串行，共享SVG filter/advanced/simple安装文件；【当前状态】：已完成实现，限定运行时验收通过；【覆盖进度】：90%。
- 【证据】：`doc/evidence/SVG_FILTER_NUMERIC_20261028.json`和`doc/reports/SVG_FILTER_NUMERIC_20261028.md`；renderer check、moli-dom映射测试、quick构建、Moli CDP与Codex浏览器均有结果；renderer专用Rust测试和其余SVG类型仍未验收。
- 【超时时间】：90分钟；【步数上限】：120；【涉及文件】：moli-renderer-v8/src/context_bootstrap/svg_runtime/filter_elements.rs、moli-renderer-v8/src/context_bootstrap/svg_runtime/simple_elements.rs、moli-renderer-v8/src/context_bootstrap/svg_runtime/advanced_elements.rs、moli-renderer-v8/src/script_vm/tests/svg_filter_interfaces.rs、PLAN/S-svg-filter-numeric.md、PLAN/DEBT.md；【所属子代理】：主线程；【是否主线程完成】：是。

## S199 renderer测试图按需编译（20261028）
- 【阶段】：S199-renderer-test-graph；【阶段目标】：把高成本ScriptVm/DOM/Worker、网络、页面生命周期和事件测试树改为显式feature启用，降低默认测试编译图；不改变生产renderer行为。
- 【前置依赖】：S197统一验收已完成；【是否可并行】：必须串行，涉及renderer测试模块注册和Cargo feature；【当前状态】：已完成第二阶段实现，默认与完整显式特性类型检查均通过；完整测试待统一验收；【覆盖进度】：95%。
- 【证据】：`doc/evidence/RENDERER_TEST_GRAPH_20261028.json`、`doc/reports/RENDERER_TEST_GRAPH_20261028.md`；生产check exit0；默认`cargo check --tests --profile quick-dev --features devtools-protocol` exit0约3分24秒；完整`cargo check --tests --profile quick-dev --features "devtools-protocol renderer-heavy-tests"` exit0约4分06秒；没有把完整cargo test运行当作本阶段证据。
- 【超时时间】：60分钟；【步数上限】：100；【涉及文件】：moli-renderer-v8/Cargo.toml、moli-renderer-v8/src/script_vm/declarations.rs、moli-renderer-v8/src/worker/thread/mod.rs、moli-renderer-v8/src/runtime/mod.rs、moli-renderer-v8/src/runtime/phase_one/mod.rs、moli-renderer-v8/src/network/request_client.rs、moli-renderer-v8/src/network_host/async_fetch.rs、moli-renderer-v8/src/runtime/page_vm/followed_navigation.rs、moli-renderer-v8/src/runtime/page_vm/teardown.rs、moli-renderer-v8/src/runtime/page_vm/dom_mutations.rs、moli-renderer-v8/src/runtime/page_dom.rs、moli-renderer-v8/src/page_task_queue/owner_sources.rs、moli-renderer-v8/src/runtime/browser_context_runtime.rs、moli-renderer-v8/src/host/scripts.rs、moli-renderer-v8/src/worker/abort.rs、moli-renderer-v8/src/context_bootstrap/worker_host/mod.rs、moli-renderer-v8/src/service_worker_runtime/service.rs、moli-renderer-v8/src/service_worker_runtime/service/fetch_settlement.rs、PLAN/S-renderer-test-graph.md、PLAN/EXECUTION_PLAN.md；【所属子代理】：主线程；【是否主线程完成】：是。

## S200 renderer测试辅助独立化（20261028）
- 【阶段】：S200-renderer-test-support；【阶段目标】：把不依赖V8、Realm、页面任务队列和renderer私有owner的HTTP测试夹具移到独立crate，保留生产网络客户端适配在renderer测试桥中。
- 【前置依赖】：S199测试feature隔离已完成；【是否可并行】：必须串行，新增crate与renderer dev-dependency及测试fixture桥接有顺序依赖；【当前状态】：已完成；显式重型测试类型检查通过；完整测试运行待统一验收；【覆盖进度】：100%。
- 【证据】：`PLAN/S200-renderer-test-support.md`、`doc/evidence/RENDERER_BOUNDARY_20261028.json`、`doc/reports/RENDERER_BOUNDARY_20261028.md`；新crate check exit0约6秒，默认renderer test check exit0约2分14秒，renderer heavy check exit0约3分43秒，diff check exit0。
- 【超时时间】：45分钟；【步数上限】：70；【涉及文件】：Cargo.toml、moli-renderer-v8/Cargo.toml、moli-renderer-v8-test-support/Cargo.toml、moli-renderer-v8-test-support/src/lib.rs、moli-renderer-v8/src/script_vm/tests/http_fixture.rs、PLAN/S200-renderer-test-support.md、PLAN/EXECUTION_PLAN.md；【所属子代理】：主线程；【是否主线程完成】：是。

## S201 API参数与纯算法边界（20261028）
- 【阶段】：S201-api-support-boundary；【阶段目标】：以后新增API优先复用已有独立crate承载参数转换、schema和纯算法，不重复创建平行support层；原型安装和receiver合同继续由renderer持有。
- 【前置依赖】：S182原型方法落点规则、S199测试边界已完成；【是否可并行】：必须串行，先核现有crate归属再决定是否迁移；【当前状态】：已完成静态核对；【覆盖进度】：100%。
- 【证据】：`PLAN/S201-api-support-boundary.md`、`doc/evidence/RENDERER_BOUNDARY_20261028.json`；源码引用`moli-webapi-declare`、`moli-webidl`、`moli-svg`、`moli-file-api`、`moli-webmcp`，未发现同功能纯算法副本需要重复抽取。
- 【超时时间】：25分钟；【步数上限】：45；【涉及文件】：PLAN/S201-api-support-boundary.md、doc/evidence/RENDERER_BOUNDARY_20261028.json、doc/reports/RENDERER_BOUNDARY_20261028.md；【所属子代理】：主线程；【是否主线程完成】：是。

## S202 网络与文件纯逻辑边界（20261028）
- 【阶段】：S202-network-file-boundary；【阶段目标】：确认网络和文件纯逻辑已由`moli-fetch`/`moli-file-api`承载，renderer仅保留V8/Realm/owner桥接，禁止为相同职责新建重复crate。
- 【前置依赖】：S201边界核对已完成；【是否可并行】：必须串行，需先核现有调用方和生命周期所有权；【当前状态】：已完成静态核对；【覆盖进度】：100%。
- 【证据】：`PLAN/S202-network-file-boundary.md`、`doc/evidence/RENDERER_BOUNDARY_20261028.json`；`blob.rs`已调用`moli-file-api`，FileReader已调用`moli-file-api`，network/CORS/referrer基础已调用`moli-fetch`，未机械移动依赖Realm的body桥接。
- 【超时时间】：25分钟；【步数上限】：45；【涉及文件】：PLAN/S202-network-file-boundary.md、doc/evidence/RENDERER_BOUNDARY_20261028.json、doc/reports/RENDERER_BOUNDARY_20261028.md；【所属子代理】：主线程；【是否主线程完成】：是。

## S203 定向 API 与 WPT 验证规则（20261028）
- 【阶段】：S203-targeted-wpt-policy；【阶段目标】：新增/修改标准API时先做编译和定向API测试，再运行对应WPT case；完整renderer/WPT只作为阶段收尾、上游同步验收或发布门槛；明确WPT合规断言不等于Chrome内部实现一致。
- 【前置依赖】：S199测试feature隔离、S200测试support边界已完成；【是否可并行】：必须串行，仅修改项目规则和浏览器oracle入口；【当前状态】：已完成；【覆盖进度】：100%。
- 【证据】：`AGENTS.md`新增分层测试、package范围、feature门控、产物复用和WPT规则；`moli-renderer-v8/Cargo.toml`新增`renderer-api-tests`；`doc/references/BROWSER_ORACLE_POLICY.md`新增WPT定位；`PLAN/S203-targeted-wpt-policy.md`记录命令模板和未运行边界；未启动WPT或浏览器。
- 【超时时间】：20分钟；【步数上限】：35；【涉及文件】：AGENTS.md、doc/references/BROWSER_ORACLE_POLICY.md、PLAN/S203-targeted-wpt-policy.md、PLAN/EXECUTION_PLAN.md；【所属子代理】：主线程；【是否主线程完成】：是。

## S150 外部fingerprint未转交（20261018）
- 【阶段】：S150-fingerprint-forwarding；【阶段目标】：共享原生页面配置helper补file/profile/mode转交，并修复池版和单次版两入口。
- 【前置依赖】：丢字段根因与现有CDP schema已核；【是否可并行】：必须串行，失败可重试。
- 【当前状态】：已验收（外部适配与当前Moli限定范围）；【证据】：指纹7/池7/资源7组exit0，原文件full真实hc20/dm16/zh-CN/1920x1080，inline/partial及错误/cache通过；四脚本语法/三源SHA/diff/文档链接通过；【覆盖进度】：100%。
- 【超时时间】：40分钟；【步数上限】：80；【涉及文件】：S-fingerprint-forwarding.md精确清单；【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：根因[已验收] -> 共享helper/调用方[已验收] -> mock/真实Moli读值[已验收] -> 资源/池回归及文档[已验收，依赖读值]。全量Canvas/WebGL及release产物未验。

## S149 常驻池closed恢复（20261018）
- 【阶段】：S149-pool-recovery；【阶段目标】：closed池不再被误当预热，记录首次原因、在新任务开始前重建已失效池。
- 【前置依赖】：现场及源码已核；【是否可并行】：必须串行，失败可重试。
- 【当前状态】：阻塞（用户手动恢复现场后转向业务就绪咨询，自动修复未实施）；【证据】：原13852关闭且HTTP存活，ensureService遗漏closed分支；本轮只读新池7888 ready=true/slots50，未修改产品；【覆盖进度】：20%。
- 【超时时间】：45分钟；【步数上限】：80；【涉及文件】：S-pool-recovery.md精确清单；【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：现场[已验收] -> 关闭原因/恢复修复[阻塞，断点S149-B，未实施] -> 隔离回归[依赖修复] -> 现场恢复[用户已手动完成，新池7888] -> 文档验收[代码未实施，不标已验收]。

## S148 dev/CDP 50路导航并发核验（20261018）
- 【阶段】：S148-dev-concurrency；【阶段目标】：以本地50请求屏障区分网络并发和串行，不把DLL队列套用dev。
- 【前置依赖】：源码已核；【是否可并行】：必须串行，失败保留证据。
- 【当前状态】：已验收（dev网络/导航并发）；【证据】：DEV_CONCURRENCY_20261018.json，独立Moli/50请求屏障exit0，第一条响应前收到50个请求、最大HTTP在途50、50导航成功；原始断言/当前源码SHA/diff通过；【覆盖进度】：100%。
- 【超时时间】：10分钟；【步数上限】：30；【涉及文件】：S-dev-concurrency.md精确清单；【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：源码[已验收] -> 独立Moli/50请求屏障[已验收，依赖源码] -> 证据与结论[已验收，依赖屏障]。仅证明网络/导航并发，不证明50 OS线程或50路CPU同时执行。

## S147 外部moli.js Browser连接池（20261018）
- 【阶段】：S147-browser-pool；【阶段目标】：同Moli服务共享Browser、任务槽容量动态调整、独立Context/Page与失败清理，修复任务Promise入口，保留用户最新50默认容量。
- 【前置依赖】：最新外部脚本和S146调用方已核；【是否可并行】：必须串行，失败可重试。
- 【当前状态】：已验收（当前Windows外部脚本与限定fixture）；【证据】：最终常驻7组+原生资源7组exit0；两个客户端同后台与slotId、真实50会话预热和3->50->2、Cookie/Storage及认证/失败/stop回归；用户池只读1连接/50空闲已保存；三脚本语法/双报告源码SHA/diff/链接通过；【覆盖进度】：100%。
- 【超时时间】：60分钟；【步数上限】：100；【涉及文件】：S-browser-pool.md精确清单；【所属子代理】：主线程；【是否主线程完成】：是。
执行路径：原进程内限定回归[已验收，旧证据单列] -> 用户确认单Moli常驻50隔离会话[已验收] -> 受认证常驻池/客户端[已验收] -> 两个独立客户端/50原生会话/隔离/扩缩容[已验收] -> 文档验收[已验收，依赖证据]。明确1Browser连接+50Context/Page，不称50Browser；真实站点50并发性能未验。

## S123 指纹与本地资产一次加载（20261015）
- 【阶段】：S123-shared-assets
- 【阶段目标】：Rust复用不可变指纹/本地文件/目录、并发首次加载去重、显式刷新；不修改Page隔离/几何/渲染。
- 【前置依赖】：S122已验收，用户明确优化；独立域子代理授权有效。
- 【是否可并行】：Rust与Node域互斥可并行；集成、quick/release构建及真实回归串行，失败可重试。
- 【当前状态】：已验收
- 【证据】：最终quick/release正常构建，两版各共享21/0和原有Node73/0；底层4/0、指纹5/0、默认包加载通过；合成8进程64页0失败，报告SHARED_ASSETS_20261015.md及原始JSON齐全。
- 【覆盖进度】：100%（Rust100%、Node100%，按70/30加权；临时清理单列阻塞）
- 【超时时间】：120分钟；Node45分钟。
- 【步数上限】：主线程150；Node65。
- 【涉及文件】：精确清单见S-shared-assets.md和S-node-assets.md。
- 【所属子代理】：主线程、agent-node-binding。
- 【是否主线程完成】：否
执行路径：S122→资产/刷新合同→Rust与Node并行→并集核对→quick→release→真实复用/刷新/隔离/并发回归→报告验收。

S123状态变更：已完成，100%；产物、实际共享/刷新/旧Page、错误重试、跨Worker以及速度/CPU/内存证据已落笔；合成输入不冒充真实站点收益。当前仅临时基准清理受自动审核限制，单列如下。

S123状态变更：功能/产物已验收，100%；两版成套包哈希/默认加载、实际21/0与73/0、9项Rust测试、64页合成数据及文档检查通过；清理子项仍阻塞0%，未谎称删除完成。

### S123-Cleanup 临时基准清理
- 【阶段目标】：删除本轮已封存的4个临时文件及空运行目录。
- 【前置依赖】：源/输入/身份已封存核对完成。
- 【是否可并行】：必须串行；功能验收独立，不重复绕过被拒动作。
- 【当前状态】：阻塞
- 【证据】：删除命令被自动审批拒绝，工具仅返回blocked by policy，未提供具体原因；四文件保留，无基准进程存活。
- 【覆盖进度】：0%
- 【超时时间】：5分钟
- 【步数上限】：3
- 【涉及文件】：.codex_artifacts/20261015_164439/data/baseline.dll、profile.json、local.js、bench.mjs及空目录。
- 【所属子代理】：主线程
- 【是否主线程完成】：否

## S122 Page 启动与加载内存代码归因（20261015）
- 【阶段】：S122-page-memory-code-audit
- 【阶段目标】：只读追踪空白 Page 的 Core/分区/isolate/API 初始化及加载后脚本/响应保留，定位具体重复开销与量化缺口；不改源码、不构建、不运行新基准。
- 【前置依赖】：S120/S121 已验收，用户要求继续分析。
- 【是否可并行】：必须串行；创建链 → 加载链 → 候选排序 → 文档核验，失败可修正重试。
- 【当前状态】：已验收
- 【证据】：PAGE_MEMORY_CODE_AUDIT_20261015.md；S120增量复算、129项/128接口名统计、8项当前源码断言与5文档行数/围栏及diff检查通过；无源码改动或新压测，不给虚构分项占比。
- 【覆盖进度】：100%
- 【超时时间】：30 分钟
- 【步数上限】：60
- 【涉及文件】：PLAN/EXECUTION_PLAN.md；PLAN/S-core-trim-audit.md；PLAN/AGENTS.md；PLAN/ERRORS.md；doc/reports/PAGE_MEMORY_CODE_AUDIT_20261015.md。
- 【所属子代理】：主线程
- 【是否主线程完成】：是
执行路径：S120/S121 → Core/分区/isolate 初始化 → Realm/API 初始化 → 加载响应/脚本保留 → 事实/推测/测量缺口 → 报告验收。

S122状态变更：已完成，100%；确认独立运行时、eager wrapper、配置重复准备、网络报告body和缓存持有链；区分已有懒构造器、缓存上限及Arc共享，精确字节归因仍未测。

S122状态变更：已验收，100%；对照相关纠错模式自查，当前源码事实与既有实测分开，源码候选不冒充最大瓶颈或泄漏证据；下一步分项采样/优化均未实施。

S122用户纠正20261015：相同指纹/本地文件应一次加载并共享，不随每个newPage重复读取；明确刷新才重载。分析已区分不可变资产与Page可变状态，刷新/并发去重仅为设计方向，未开始实现。

## S121 Core 无画面输出裁剪审查（20261015）
- 【阶段】：S121-core-trim-audit
- 【阶段目标】：按用户确认的“保留 CSS 和当前几何行为，去掉画面输出”分析默认布局、页面绘制与 CSS/Canvas 的依赖和收益边界；用户随后明确先分析，本阶段不实施。
- 【前置依赖】：S120 已验收、当前源码可读取。
- 【是否可并行】：必须串行；调用链 → 候选/风险 → 文档核验，失败可修正重试。
- 【当前状态】：已验收
- 【证据】：CORE_TRIM_AUDIT_20261015.md；7 项源码/配置断言、文档行数/围栏和 diff 检查通过；本轮无产品改动或裁剪后性能数字。
- 【覆盖进度】：100%
- 【超时时间】：25 分钟
- 【步数上限】：45
- 【涉及文件】：精确文档清单见 S-core-trim-audit.md；无产品源码。
- 【所属子代理】：主线程
- 【是否主线程完成】：是
执行路径：S120 → 默认布局/截图 → CSS/Canvas 共用边界 → 候选与收益限制 → 文档验收。

S121 状态变更：已完成后已验收，100%；报告及当前源码核对齐全，未实施产品裁剪，不宣称已测节省量。

S121 用户干预20261015：CSS 与当前几何保留、画面输出为候选裁剪对象；先分析，未启动产品改动或构建，后续阶段不提前实施。

S121 分析补充20261015：解释同进程 DLL/.node 的 CPU/RSS 归属 Node、Node heapUsed 与页面独立 V8 堆的区别；使用既有 S120 证据，不新增性能结论，仍只分析。

S121 宿主形态补充20261015：分析常驻 EXE + 精简 HTTP 自有 API，与旧 CDP 服务拓扑相似但协议不同；不自动减少整机资源，不开始实施或变更现有 release 交付。

历史全文按原顺序移入同目录分卷，原状态与证据保留；下列近期阶段及新增阶段继续在本文件维护。

- [EXECUTION_PLAN_HISTORY_20261015_01.md](EXECUTION_PLAN_HISTORY_20261015_01.md)
- [EXECUTION_PLAN_HISTORY_20261015_02.md](EXECUTION_PLAN_HISTORY_20261015_02.md)
- [EXECUTION_PLAN_HISTORY_20261015_03.md](EXECUTION_PLAN_HISTORY_20261015_03.md)
- [EXECUTION_PLAN_HISTORY_20261015_04.md](EXECUTION_PLAN_HISTORY_20261015_04.md)

## S118 release并发内存实测（2026-10-15）
- 【阶段】：S118-release-memory
- 【阶段目标】：使用已构建release与当前dev串行20/50并发，保存页同配置，每页独立运行10秒关闭，关闭后观察30秒；测RSS/private/CPU，并追加release50/UV4及纯Node线程池成本对照；不重新编译或修改桥接。
- 【前置依赖】：S117已验收，新DLL及配置和可用资源核对完成。
- 【是否可并行】：必须串行；后组依赖前组进程自然退出，失败停止本轮自建进程后可重试。
- 【当前状态】：已验收
- 【证据】：190任务加载/关闭成功，错误0；5组原始日志及纯Node线程池控制，报告RELEASE_MEMORY_20261015.md；13输入/产物哈希未变、JSON/文档行数/diff检查通过、7自建进程退出、4临时脚本封存清理；未做长期压力。
- 【覆盖进度】：100%
- 【超时时间】：40分钟，每子进程180秒。
- 【步数上限】：90
- 【涉及文件】：精确清单见PLAN/S-release-memory.md。
- 【所属子代理】：主线程
- 【是否主线程完成】：是

执行路径：S117新DLL/输入核对 -> 临时控制器复用concurrent.run -> release20 -> release50 -> dev20 -> dev50 -> 结果核验/文档（全程串行；失败可重试）。旧release已覆盖，本轮不能冒充严格裁剪前后A/B。

S118用户干预20261015 13:28：说明当前Node async_work等待同步ABI的线程池门槛；追加release50/UV4对照（依赖四组完成后串行）。四组主测即将汇总，目标增加入口并发与Page驻留的区分，不改变产品桥接。


S118状态变更：已完成，覆盖100%；主证据RELEASE_MEMORY_20261015.json及报告可复核，当前dev/release不是严格裁剪前后A/B；S106异步桥接仍未开始。

S118状态变更：已验收，覆盖100%；主证据RELEASE_MEMORY_20261015.json及报告可复核，当前dev/release不是严格裁剪前后A/B；S106异步桥接仍未开始。

## S119 Node异步完成通知方案（2026-10-15）
- 【阶段】：S119-node-async-design
- 【阶段目标】：说明性能成本及现有代码的落地修改边界；仅方案，不实施ABI迁移。
- 【前置依赖】：S118实测已验收，实际同步ABI/owner/Node生命周期及官方合同已核对。
- 【是否可并行】：必须串行，S106实现依赖合同确认与本方案。
- 【当前状态】：已验收
- 【证据】：doc/references/NODE_ASYNC_BRIDGE_DESIGN.md，含ABI2草案、完成权/背压/超时、创建及关闭/Node退出边界；已复核13输入/库哈希未变及生命周期清单；未实施、未构建、未报告新性能数字。
- 【覆盖进度】：100%
- 【超时时间】：25分钟
- 【步数上限】：40
- 【涉及文件】：PLAN/S-node-async-design.md登记的5个具体文档文件。
- 【所属子代理】：主线程
- 【是否主线程完成】：是

执行路径：S118 -> 当前源码/Node合同核对 -> 性能与ABI/生命周期设计 -> S106计划回写 -> 方案验收；S106产品实现仍未开始，失败修正后可重试。

S119状态变更：已完成，覆盖100%；方案文档可复核，S106实际迁移仍未开始0%。

S119状态变更：已验收，覆盖100%；方案文档可复核，S106实际迁移仍未开始0%。

## S106 异步ABI2与Node完成通知实施（20261015）
- 【阶段】：S106-async-implementation
- 【阶段目标】：按S119迁移ABI2与Node TSFN，真实创建/关闭/退出，构建后重测并发。
- 【前置依赖】：S119已验收，用户明确实施，独立域子代理已开启。
- 【是否可并行】：三域文件独立可并行；集成/构建/压测必须串行。
- 【当前状态】：已验收
- 【证据】：真实quick/release构建、两包各73/0、专用dev47/0 release39/0、直接ABI dev362/0 release303/0；656页0失败、六档速度/CPU/内存、三轮50及最终包16/50复测通过；见NODE_ASYNC_BRIDGE_20261015.json及综合报告。
- 【覆盖进度】：100%（Rust45%/Node35%/合同20%权重均100%；含用户新增速度/CPU六档与最终Worker补充）
- 【超时时间】：主线程180分钟，Node90分钟，合同60分钟。
- 【步数上限】：主线程240，Node120，合同90。
- 【涉及文件】：PLAN/S-embed-async.md、S-node-binding-async.md、S-async-contracts.md登记的具体清单。
- 【所属子代理】：主线程、agent-node-binding、agent-async-contracts
- 【是否主线程完成】：否
执行路径：S119 -> 三域并行 -> 合同/文件并集 -> quick -> release -> 回归 -> UV4/50及多轮 -> 验收。

用户干预20261015 14:17：综合速度/CPU/内存评估20逻辑线程的并发档位，新增性能曲线及旧20/50公平对照，具体文件与指标见S-embed-async.md；前置仍是功能回归完成且无竞争构建，串行执行。

S106最终审计追加：原Node/合同已验收子域重开补only-Worker addon卸载边界，当前整体保持进行中；Node/合同子域暂95%，Rust验证95%，总95%。Native性能主矩阵已完成590任务0错误，不以它替代新增Worker生命周期回归。

S106状态变更：已完成，覆盖100%；实际新DLL及最终addon全部回归通过，相关三层进度已同步；不将未验收的长期稳定/其他平台/独立后续功能标完成。

S106状态变更：已验收，覆盖100%；实际新DLL及最终addon全部回归通过，相关三层进度已同步；不将未验收的长期稳定/其他平台/独立后续功能标完成。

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


## S162 Starbucks 56/74根因调查（20261019）
- 【阶段】：S162；【阶段目标】：确认56回调/ICE缺口与74任务延后具体原生路径；只分析不修补。
- 【前置依赖】：S151/S156断点及S161最新quick；用户纠正54为74，恢复调查。
- 【是否可并行】：证据阅读可独立，56主线程与74子代理可并行；各自探针依赖源码，汇总必须串行。
- 【当前状态】：已验收；【证据】：旧生产链和源实现已恢复；【覆盖进度】：100%（两个分析子域各100%，权重各50%）。
- 【超时时间】：120分钟；【步数上限】：180；【涉及文件】：scripts/starbucks-56-74-probe.mjs、PLAN/S-starbucks-56-74.md、PLAN/S-iframe-scheduling.md及精确文档清单见该S文件。
- 【所属子代理】：主线程56、agent-iframe-scheduling 74；【是否主线程完成】：否。

S156用户恢复：状态进行中70%，依赖S162新任务记录；原S156“暂缓”仅为历史，现恢复原生任务轨迹追踪，不实施修复。

用户提示20261019：56旧注释强调RTCPeerConnection.close相关setTimeout附加参数；已在旧chrome.txt:170核对原文，不能只凭ICE后端缺口认定56必须完整传输。当前原生最小探针显示定时器传参正确，但PC/channel handler未保存、close未派事件；需继续绑定原脚本回退结束条件。新增精确工具租约scripts/starbucks-56-vm.cjs及其生成的STARBUCKS_56_VM诊断证据；不改生产JS/原字节码或Rust。

用户干预 2026-10-19T18:00:20.212870+08:00：明确要求56和74并行追查，本轮开启独立iframe-scheduling子代理；主线程负责56，子代理负责74，均为完整调查/自检/记录，不实施生产修复。子代理实例仅本会话，复用既有iframe-scheduling职责与S156断点。

S162-74租约：PLAN/S-iframe-scheduling.md、scripts/starbucks-74-task-probe.mjs、doc/reports/STARBUCKS_74_TASK_CAUSE_20261019.md；证据STARBUCKS_74_TASK_*；agent-iframe-scheduling，45分钟90步；前置S156旧证据/新阶段标记及唯一名74完整SHA已满足，状态进行中60%。主线程独立56，源码/记录无交集，禁止改Rust及构建；加权各50%。

S162-56分析阶段已完成100%，证据STARBUCKS_56_VM_CHAIN_20261019.json含Chrome原日志SHA/null分支及原回调正负例；自检通过后限定已验收100%。具体补法见STARBUCKS_56_74_CAUSES_20261019.md，Rust/JS产品修复均未实施，实时oracle阻塞。S162整体仍进行中80%，等待74域。

S162分析已完成100%：56结束通知正负例及74三轮12例48回调/13源码/DLL SHA、三个工具语法exit0；联合报告与台账同步。子代理四文件与主线程租约交集为空，未改产品/构建；待最终证据清单与纠错自查验收。

S162-C用户追问新增核对：主线程进行中，依赖74已有报告，复核Chromium官方源码及Codex新采集；可与静态整理独立，主线程串行15分钟/35步。具体新增报告/证据文件见S-starbucks-56-74.md；初步根因不升级为补丁充分性。

S162最终分析限定已验收100%：17产物/13本地源码/3 Chromium155来源已锁STARBUCKS_56_74_VALIDATION_20261019.json，正负例/槽位/链接/语法/diff复核通过；相关纠错自查与域登记已同步。用户最新说明真实名称唯一，74调度修补后置，未来夹具采用确定且各次唯一标识仅为建议，未改任何产品或夹具。S162-C静态源码已验收100%，Codex新oracle阻塞，不作通过；当前根因分析不等于规范违规或真实站点阻断。自有27074及子代理资源已清理。

## S163 WebRTC候选结束与56修复
- 【阶段】：S163；【阶段目标】：修复原生handler保存及有限空候选收集轮次，原样56完整SHA匹配；74继续后置。
- 【前置依赖】：S162已验收生产链；用户明确要求开始修复，不沿用分析只读限制。
- 【是否可并行】：共享WebRTC状态/事件/生命周期必须串行；本轮主线程执行，不启动子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：S162 null原回调正例及close负例。
- 【超时时间】：120分钟；【步数上限】：180；单次构建45分钟，失败保留后重试。
- 【涉及文件】：moli-renderer-v8/src/context_bootstrap/webrtc.rs、moli-renderer-v8/src/context_bootstrap/webrtc/events.rs、moli-renderer-v8/src/context_bootstrap/webrtc/gathering.rs、scripts/webrtc-gathering-regression.mjs、PLAN/S-webrtc-gathering.md、doc/reports/WEBRTC_GATHERING_20261019.md、doc/references/MOLI_IMPROVEMENTS.md、doc/reports/STARBUCKS_DIFFERENCE_STATUS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
A 核全调用方/品牌/Realm/事件与原生队列 [进行中]
 -> B 原生handler/空候选轮次/取消与受信事件 [依赖A，串行]
 -> C quick构建 [依赖B，失败保留可重试]
 -> D DLL定向边界 + 未插桩原样双轮56/其余槽 [依赖C，可独立但主线程串行]
 -> E 文档/证据与限定验收 [依赖D；新Codex若不可用单列阻塞]
```

边界：不启用/伪造UDP/STUN/DTLS地址或可连接传输；当前无候选网络源，有限轮次返回实际空集合并结束。不是完整ICE后端。通过私有实例轮次及所属Realm原生任务交付，不注入JS、不覆盖标准API、不改timer、seed/profile或Worker计数。close/导航取消不得交付旧事件；无媒体offer不启动；重复相同描述不重复结束。

用户干预 2026-10-19T18:19:49.267016+08:00：要求从56分析进入实现，74后置。记录上一阶段只分析为历史限制，本轮已授权实施。

S163用户明确禁止真实候选源：无网卡/IP采集，空候选生命周期为本轮授权边界；见S-webrtc-gathering.md。

S163目标更新：用户要求保留候选结构但数据合成；原生合成UUID.local host候选再结束，禁真实源；新增ice_candidate.rs共享解析器触点，见域文档。

S163实现/探针已写，quick构建进行中；最新合成候选修改须在首次构建后再次quick确认。无行为验收前不标完成。

S163首次quick因LLVM内存不足exit101，证据保留；原入口单任务重试最新源码，不改profile/清缓存，状态进行中45%。

S163 quick exit0/12m05s、原生DLL定向45检查exit0；原样双轮待采，当前80%。

S163已完成100%（隐私合成与原样56），45检查/双轮SHA及其余稳定槽通过，待最后证据清单验收；oracle阻塞独立保留。

S163最终限定已验收100%：WEBRTC_GATHERING_VALIDATION_20261019.json，45原生/2原样/全77槽门槛及代码/输入/产物SHA通过；无真实源、74/release未改、新oracle阻塞。后续renderer拆分评估归S164。

## S164 Renderer编译边界评估
- 【阶段】：S164；【阶段目标】：按实际编译输入、模块依赖/循环、消费者与稳定边界，给出Cargo workspace分批拆分方案及验收方法；先评估，不在边界未确认前迁移生产代码。
- 【前置依赖】：S163修复验收/构建及资源证据，用户明确持续修改renderer导致编译等待，要求讨论拆成小crate。
- 【是否可并行】：模块统计与依赖读取可独立，结论依赖双方；主线程批量读取串行整合，不启动子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：现有workspace、renderer直接消费者只有moli-core、3100源码文件的粗统计（含测试，不能当实际编译量）。
- 【超时时间】：30分钟；【步数上限】：60。
- 【涉及文件】：PLAN/S-renderer-split.md、PLAN/EXECUTION_PLAN.md、PLAN/AGENTS.md、doc/reports/RENDERER_CRATE_SPLIT_20261019.md、doc/evidence/RENDERER_CRATE_BOUNDARY_20261019.json
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
A 现有Cargo依赖/模块与编译证据 [已读取]
 +-> B1 剔除cfg(test)/测试夹具与数据，统计生产规模 [依赖A]
 +-> B2 模块跨边界引用/SCC与现有可复用crate [依赖A，可独立]
 B1/B2 -> C 可实施分批边界/循环解除与收益不确定性 [依赖双方]
 C -> D 文档/依赖图/验收门槛 [依赖C；实施另按核定范围推进]
```

用户干预 2026-10-19T18:43:42.182105+08:00：明确每次修改renderer后等待10分钟不可持续，询问能否拆小及管理工具。现有Cargo workspace可管理，不先引入新构建框架；不能把.rs拆分等同crate隔离，也不能按含测试LOC保证提速。保留全部S163已验收代码与旧dirty，不清缓存、不构建release。

S164只读评估已完成100%：现有workspace/双向依赖/固有impl约束、B0-B4目标依赖与行为/性能门槛已写报告；没有实施或宣称提速，待文档证据自检。

S164仅评估限定已验收100%：12源码SHA/metadata/链接/diff及S163产物未变自检通过。用户已追问并明确告知尚未开始拆分，不能把该评估状态当实施完成；未改Cargo或迁移源码，没有提速实测。

## S165 上游Actions编译历史核查
- 【阶段】：S165；【阶段目标】：读取官方上游历史CI/发布job和步骤，给出真实耗时与环境/缓存边界；不触发远端或本地构建。
- 【前置依赖】：git remote/README确认fork，GitHub确认上游lexmount/moli；S164拆分评估保持不变。
- 【是否可并行】：独立run的job读取可并行，统计依赖原数据；主线程整合，无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：fork Actions total_count=0，上游历史可读，最新列表多为report而非build。
- 【超时时间】：20分钟；【步数上限】：50。
- 【涉及文件】：PLAN/S-ci-build-history.md、PLAN/EXECUTION_PLAN.md、PLAN/AGENTS.md、doc/reports/UPSTREAM_BUILD_HISTORY_20261019.md、doc/evidence/UPSTREAM_BUILD_HISTORY_20261019.json。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
仓库身份/本地workflow线索 [已确认，只读]
 -> 筛官方成功CI/Release运行 [进行中，排除report/取消/未完成]
 -> job/step时间、执行命令/runner/缓存 [依赖运行，可并行读]
 -> 相同口径统计/来源链接/局限 [依赖上述，失败保留可重试]
```

用户要求查询官方GitHub历史构建而非触发构建。当地日期20261019，显示样本时间用Asia/Shanghai。GitHub connector的workflow专用collection被工具路由拒绝，改用已允许的repo actions/runs过滤；没有新增凭据、修改workflow或rerun。

S165只读历史核查已完成并验收100%：6个成功样本原始jobs/日志/workflow与统计自检，见UPSTREAM_BUILD_HISTORY_20261019报告/证据。用户明确取消编译优化和crate拆分后续实施，S164提案停止推进；转回剩余差异状态核对，没有触发构建或修改代码。

## S166 最新剩余差异核对
- 【阶段】：S166；【阶段目标】：依据56修复后S163原样双轮重新统计全部77项，明确来源/根因/方案状态及用户保留范围，不实施新修补。
- 【前置依赖】：S163原样A/B与冻结Chrome输入；用户停止编译优化并转回差异状态。
- 【是否可并行】：两轮读取可独立，归纳依赖双方；主线程串行完成，无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：STARBUCKS_REMAINING_20261019.json，10匹配/9剩余/6继续；三输入SHA和计数自检通过。
- 【超时时间】：15分钟；【步数上限】：30。
- 【涉及文件】：PLAN/S-starbucks-remaining.md、PLAN/EXECUTION_PLAN.md、PLAN/AGENTS.md、doc/reports/STARBUCKS_REMAINING_20261019.md、doc/evidence/STARBUCKS_REMAINING_20261019.json、doc/reports/STARBUCKS_DIFFERENCE_STATUS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
S163 A/B与Chrome原输入 [依赖已满足]
 -> 全77 SHA/两轮差集 [已完成]
 -> 旧19来源/根因/补法台账逐条核对 [依赖差集，已完成]
 -> 修正57状态/保留17、55、74/列继续6项 [依赖双方，已完成]
 -> 输入SHA/计数/报告链接自检 [已通过]
```

用户干预 2026-10-19T19:01:32.228396+08:00：明确不做编译优化及crate拆分，停止相关后续实施；回到尚未统一项及来源闭合状态。本轮没有新运行页面、构建或改生产代码。

事实：当前剩余0/3/17/20/43/55/59/61/74共9项，来源9/9已定；17/55暂缓、74后置，继续6项0/3/20/43/59/61。3/20修补明确，0/43/59/61仍有内部根因或当前成员/暴露合同缺口；61旧基线差集不是当前全量结果。57在S161及S163都已匹配，旧行状态未同步，本轮纠正，不归功于56修复。

验收：三输入SHA、完整77对照、两轮差集相同、10+9=19、继续6与保留3不相交、报告本地链接及行数通过；来源不等于所有差异字节已解释。自检合格后限定已验收，仅状态核对，不是新增修复。

## S167 Canvas原生能力核查
- 【阶段】：S167；【阶段目标】：核用户100字节纯黑样本与原生fill/drawImage/emoji能力，区分实际绘制和profile像素覆盖；只读及既有DLL探针，不修代码或构建。
- 【前置依赖】：用户提供像素值；S163现有quick DLL；S166/slot0配置缺口。
- 【是否可并行】：源码与SUT检查可独立，结论依赖双方；主线程串行，无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：draw_text仅font8x8 BASIC_FONTS，drawImage有真实blit；首次探针未进入页面，data URL导航不受支持，失败证据保留。
- 【超时时间】：15分钟；【步数上限】：35。
- 【涉及文件】：PLAN/S-canvas-capability.md、PLAN/EXECUTION_PLAN.md、PLAN/AGENTS.md、doc/reports/CANVAS_NATIVE_CAPABILITY_20261019.md、doc/evidence/CANVAS_NATIVE_CAPABILITY_20261019.json、doc/evidence/CANVAS_NATIVE_CAPABILITY_ATTEMPT_20261019.json。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
样本字节校验 + 源码填充/blit/字形路径 [已读取]
 -> 无profile现有DLL最小探针 [首次导航失败，改HTTP fixture重试]
 -> 对比用户黑色100字节、普通A及emoji非透明像素 [依赖SUT]
 -> 能力/限制与0根因边界记录 [依赖双方]
```

本次用户询问现有能力，未授权本轮修Canvas或补指纹。初次data导航失败属于探针设置问题，不当成绘制失败；改用项目既有本地HTTP fixture，不使用用户本机浏览器。纯黑结果即使可画，也不证明slot0完整场景已一致。

S167能力核查已完成并限定验收：三种纯黑绘制逐字节通过、ASCII非空/emoji无字形与源码一致，4源码/DLL SHA及报告链接自检通过。初次data导航失败保留；未修原0、profile或Canvas，未构建。

## S168 Canvas配置方案核对
- 【阶段】：S168；【阶段目标】：核对用户更新的emoji配置，原样双轮验证3；说明5×5纯黑如何接现有配置。本轮先不写共享profile，不改Rust/站点JS或构建。
- 【前置依赖】：S167纯黑原生能力验证、当前_main155.json67条ImageData记录；用户提供纯黑100字节并说明emoji已补齐。
- 【是否可并行】：配置与源码可独立读取；原样运行依赖当前SUT，双轮串行；主线程执行，无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：两个🪎+ZWJ键已补且值正确，5×5键仍无；原生已有0,0,5,5通用回退。
- 【超时时间】：15分钟；【步数上限】：35。
- 【涉及文件】：PLAN/S-canvas-profile-review.md、PLAN/EXECUTION_PLAN.md、PLAN/AGENTS.md、doc/reports/CANVAS_PROFILE_REVIEW_20261019.md、doc/evidence/STARBUCKS_EMOJI_A_20261019.json、doc/evidence/STARBUCKS_EMOJI_B_20261019.json、doc/reports/STARBUCKS_REMAINING_20261019.md、doc/reports/STARBUCKS_DIFFERENCE_STATUS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
当前配置与5×5查表源码 [已核]
 -> 自有SUT原样A/B [进行中，串行，失败留证重试]
 -> 3全SHA/全77变化门槛 [依赖双轮]
 -> 5×5配置具体方案/当前状态 [依赖上述；不自动改共享文件]
```

用户说55结合像素上下文按5×5理解，不变更编号55的XHR暂缓决定；用户询问怎么做，本轮先给出已验证方案，未获实施确认前不写共享profile。文件含67条记录、两缺键已补；读取值验证不替代3原样通过。

S168用户自行更新配置后已完成并限定验收100%：4轮原样、最终0/3全SHA等Chrome，A/B全77相同；4输入/profile SHA/链接/diff复核通过。仅助手核验，未写profile或改代码/构建；剩余17/20/43/55/59/61/74，继续20/43/59/61，旧快照保留。服务已清理。


## S169 74的xi异常核查
- 【阶段】：S169；【阶段目标】：将用户早已出现的xi非函数错误与已有注册/覆盖/包装器删除链对应，区分错误函数交付及非函数调用；不实施调度修复。
- 【前置依赖】：S156/S162原样及唯一名证据；用户提供20261019T11:59:12Z异常；原seed未变。
- 【是否可并行】：源码与已有轨迹读取可独立，归因串行整合；主线程，无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：VM6546入口VMP117对Window/xi执行delete，随后进入128873；没有进入124321，原样存在TypeError。
- 【超时时间】：15分钟；【步数上限】：30。
- 【涉及文件】：PLAN/S-iframe-error.md、PLAN/EXECUTION_PLAN.md、PLAN/AGENTS.md、PLAN/S-iframe-scheduling.md、doc/reports/STARBUCKS_74_ERROR_CHAIN_20261019.md、doc/evidence/STARBUCKS_74_ERROR_CHAIN_20261019.json、doc/reports/STARBUCKS_DIFFERENCE_STATUS.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
用户错误时间/原始错误含义 [已有；缺精确frame绑定]
 +-> seed VMP117 delete语义 [已核]
 +-> 原轨迹注册/覆盖/6546删除/目标enter [已核]
 -> 两种失败模式与具体log归属限制 [依赖双方]
 -> 文档/源SHA/事件顺序自检 [依赖归因，不改Rust或构建]
```

用户干预 2026-10-19T20:20:23.056732+08:00：指出xi is not a function其实早已报错；本轮明确补记此前可见错误，不以真实名称唯一的假设抹掉脱敏样本中的异常。该条日志无frame/owner，不能仅凭时间将其等同74首次交付。

S169异常链只读补证已完成并限定验收100%：wrapper先delete再进producer的顺序、源/轨迹SHA/链接通过；用户具体时间缺Frame不能强绑74，唯一名输出恢复不等于所有异常消失。未改Rust/seed/profile或构建，剩余计数不变。

## S170 Canvas后端核查
- 【阶段】：S170；【阶段目标】：确认17的Canvas读取与绘制后端，并区分当前源码事实和跨电脑一致性推断；只读，不恢复17修复。
- 【前置依赖】：冻结17调用与当前profile、S167绘制能力；用户询问后端和换电脑是否不同。
- 【是否可并行】：调用路径与依赖默认设置可独立读取，主线程串行整合，无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：17 getImageData(0,0,254,257)未配置覆盖；fill/stroke进入moli-paint/AnyRender Vello CPU，基础像素和文字走moli-canvas。
- 【超时时间】：15分钟；【步数上限】：30。
- 【涉及文件】：PLAN/S-canvas-backend.md、PLAN/EXECUTION_PLAN.md、PLAN/AGENTS.md、doc/reports/CANVAS_BACKEND_20261019.md、doc/evidence/CANVAS_BACKEND_20261019.json、doc/references/JS_LOG_PROVENANCE.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
17冻结getImageData调用/当前profile [已核]
 -> 基础填充/文字/路径fill-stroke实际调用 [已核]
 -> moli-paint/AnyRender/Vello默认CPU设置 [已核]
 -> 机器/版本/输入变量与未做跨机验收 [归纳中]
```

本轮没有第二台机器的像素证据；不能把软件CPU渲染自动说成跨架构逐字节保证，也不能把17与Chrome不同直接归因显卡/驱动。

S170只读后端核查已完成并限定验收100%：10源码SHA/引擎链/链接通过，无跨机运行或修复。后续Skia库比较保持只读，不启动后端替换。

## S171 Canvas引擎选项比较
- 【阶段】：S171；【阶段目标】：按官方资料区分Node Canvas封装、2D引擎与字体链，回答napi/skia-canvas差异及主流替代；不安装/替换/构建。
- 【前置依赖】：S170当前Moli后端源码；用户提供两个require并追问其他主流引擎。
- 【是否可并行】：独立官方资料可并行读取，结论依赖资料；主线程整合，无子代理。
- 【当前状态】：已验收；【覆盖进度】：100%；【证据】：doc/reports/CANVAS_ENGINE_OPTIONS_20261019.md；区分Node封装/底层引擎/字体，补tiny-skia与Blend2D的接入成本及保留现有Vello CPU的替代方案；仅资料验收。
- 【超时时间】：15分钟；【步数上限】：35。
- 【涉及文件】：PLAN/S-canvas-engine-options.md、PLAN/EXECUTION_PLAN.md、PLAN/AGENTS.md、doc/reports/CANVAS_ENGINE_OPTIONS_20261019.md。
- 【所属子代理】：主线程；【是否主线程完成】：是。

```text
现有Moli调用链/S170 [已验收]
 +-> 本地已安装两Node库版本/官方包资料 [已读]
 +-> 主流跨平台/系统2D引擎官方资料 [已读]
 -> 适用边界/字体/跨机及未实测项 [已核，限定资料评估验收]
```

本地D:/Chrome_forAI已装@napi-rs/canvas0.1.82、skia-canvas3.0.8；官方当前main/文档能力不能无条件当已装旧包全部特性。没有执行两个库的绘制、GPU初始化或跨机比较；不恢复17或编译优化。

S171用户追加轻量双候选及接入成本问题，详见S-canvas-engine-options.md；只读报告完成100%并限定验收，无后端实现、构建或性能/跨机证据，后续阶段未启动。

S171后续用户明确仅要求后端可切换、不要求像素一致；报告补核Rust绑定与创建Page选择边界，更新后续目标而不启动实现。文档范围另含PLAN/ERRORS-20261018-STARBUCKS.md，纠正将一致性设为默认门槛的模式；资料核查仍为已验收100%。

S171补充三引擎关系及成本口径已核：tiny-skia独立Rust移植、Cairo文字边界、CLI/embed各自Core依赖；报告区分产物和分发包体积、代码驻留与surface/缓存，未提供未测增量。状态维持已验收100%，仍无实现或构建。

S171按用户追问回到17：历史CSV确认几何路径/矩形/圆弧/渐变描边用途，tiny-skia能力判断可作候选，未接入或实际回放17。资料验收状态不变，不能记行为通过。

S171随机选择方案补充：建议Page创建时原生选择现有后端/tiny-skia一次，绘制与读回保持该选择；矩形/路径/文字/图片当前分路已核，不能只换路径入口宣称全Canvas完成。仅评估，未新增配置或代码，资料验收状态不变。

S171用户确认Page显式/省略随机及可拆卸需求，报告补配置链和Canvas/截图共享入口；计划独立可选模块/feature、保留original、Page保存选择和撤回回归，运行时参数与构建排除分别说明。只读评估仍已验收100%，生产实现/构建/行为验收未开始。

## S172 可拆卸Canvas后端实施
- 【阶段】：S172；【阶段目标】：实现Page选定original/tiny-skia及缺省随机，独立可选模块、原路径保留、验证17；用户已授权开始。
- 【前置依赖】：S171已验收；【是否可并行】：主线程串行，无子代理；【当前状态】：已验收；【覆盖进度】：100%。
- 【证据】：E构建和Native/CLI创建/连续导航/隔离/跨Realm通过；原样17两后端生成，仅17/55变化；独立关闭feature的Core构建/运行通过（27m29s，原像素/17保持）；最终默认Core/EXE/SDK及popup复测通过，总清单锁定61个源码/fixture，见[S172](S-canvas-backends.md)。
- 【超时时间】：210分钟（含用户新增统一输入和popup修正重验）；【步数上限】：180；【涉及文件】：以S-canvas-backends.md精确清单为准；【所属子代理】：主线程；【是否主线程完成】：是。

```text
1 配置/隔离边界 -> 2 独立适配及小测试 -> 3 Page/子Realm/Worker集成 -> 4 quick/17/原路径/关闭feature验证 -> 5 文档与验收
```

## S173 CDP与DLL创建配置统一
- 【阶段】：S173；【阶段目标】：当前createConfiguredPage的options可以原样传给DLL newPage，含fingerprint.mode及文件路径；两入口共用原生准备，不要求调用者转换。
- 【前置依赖】：S172参数链已实现，用户20261019明确要求统一；【是否可并行】：主线程串行，共享配置模块；【当前状态】：已验收；【覆盖进度】：100%。
- 【证据】：quick重试exit0/17m51s，SDK默认DLL已同步；同一对象5正例/8负例与资源/视口/Worker/像素及清理通过，最终后端/原样77及popup复测全部通过，Native/CDP tiny只55不同。
- 【超时时间】：90分钟；【步数上限】：100；【涉及文件】：以S-page-options-unified.md清单为准；【所属子代理】：主线程；【是否主线程完成】：是。
```text
S173.1 共享输入/影响范围 [已验收；前置用户授权]
 -> S173.2 Native及CDP/helper接入 [已验收；前置1；新DLL/EXE实测通过]
 -> S173.3 同一对象双入口与错误回归 [已验收；前置2；5正例/8负例和无遗留]
 -> S173.4 接口文档与验收 [已验收；前置3；61哈希/18链接/SDK核对通过]
```

S172/S173已完成/100%：总清单CANVAS_BACKENDS_20261019.json、默认SDK/CLI ACCEPTANCE complete=true含popup verified，统一配置5正例/8负例及旧Worker回归全部通过；原样后端只17/55，Native/CDP tiny只55。最终文档与边界已回写，验收前做链接/源码哈希与开发包一致性核对。

S172/S173最终限定已验收100%：先完成并写证据，再通过61源码哈希/18报告链接/SDK产物一致性核对；相关ERRORS自查更新，主线程域置闲置。未构建release；最终关闭图未重复构建，旧74/完整Canvas/跨机边界不变。

## S174 配置使用手册与更新记录分工
- 【阶段】：S174；【阶段目标】：Moli/Huaibao各自使用手册和更新日志四入口固定分工，AGENTS规定后续配置变更同步参数/示例与独立更新记录。
- 【前置依赖】：S172/S173已验收及用户新增要求；【是否可并行】：主线程串行；【当前状态】：已验收；【覆盖进度】：100%。
- 【证据】：静态证据MOLI_CONFIGURATION_DOCS_20261019.json：11字段/固定JSON、18代码块语法、14原示例保留、Huaibao24方法56分册示例无缺项，255本地路径/37锚点通过；对照61个已验收源码文件无变化。本轮仅文档，未构建/运行示例或浏览器。见[S174](S-maintenance-docs-config.md)。
- 【超时时间】：30分钟；【步数上限】：45；【涉及文件】：以S-maintenance-docs-config.md精确清单为准；【所属子代理】：主线程；【是否主线程完成】：是。
```text
范围确认 -> 手册/日志分工及入口 -> 字段/示例/链接静态核对 -> 文档验收
全部串行，各步骤依赖前一步；校验失败修正文档后重试。
```

S174已完成100%：四入口与规则/示例同步，历史分流保留；字段、语法、方法覆盖、路径/锚点及61源码未改核对通过，证据已落盘，等待最终文档验收。

S174最终已验收100%：四个固定入口及规则/README/报告互链，使用与更新职责分开；11参数字段/固定JSON、18代码块、14原示例保留、24方法56例、257本地路径/37锚点及61源码未变化全部核对通过。纠错新生项保持0，未作无依据归档；本轮未构建、未执行示例/浏览器或真实站点。

## S175 嵌套配置逐层说明与分支示例
- 【阶段】：S175；【阶段目标】：resources和其他固定嵌套PageOptions逐层说明，递归示例覆盖写入规则，避免外层参数表代替实际用法。
- 【前置依赖】：S174和用户补充纠正；【是否可并行】：主线程串行；【当前状态】：已验收；【覆盖进度】：100%。
- 【证据】：MOLI_NESTED_CONFIGURATION_DOCS_20261019.json：7实际schema字段及合法分支覆盖；13资源+7其他嵌套案例、19代码块/JSON语法、7文件/目录依赖、170本地路径/11锚点、Huaibao24方法56例静态通过，61源码无变化；未构建/执行浏览器或网络场景。见[S175](S-maintenance-docs-nested.md)。
- 【超时时间】：30分钟；【步数上限】：60；【涉及文件】：以S-maintenance-docs-nested.md为准；【所属子代理】：主线程；【是否主线程完成】：是。
```text
schema/调用链确认 -> 递归规则与嵌套例子 -> 子字段/分支/路径/链接静态核对 -> 文档验收
全部串行，各步依赖前一步，校验失败修正文档后重试。
```

S175已完成100%：递归规则、子字段/分支/依赖/优先级说明和20案例已交付，静态核对通过，独立日志已补，等待最后文档验收。

S175最终已验收100%：规则明确递归到子字段、逐合法分支举例，13资源+7其他嵌套配置案例覆盖7个实际输入结构；19代码块/7文件依赖/172本地路径/11锚点通过，旧61源码未改。Huaibao24方法/56例静态保持；品牌元素额外键按实际解析器注明忽略，与父对象拒绝未知字段区分。只做文档静态验收，无新增运行证明；日期文件名按本任务启动日保留，完成时间2026-10-20T00:10:05.851394+08:00。

## S176 Page启动脚本与Window数量兼容方案核对
- 【阶段】：S176；【阶段目标】：评估用户Page初始化脚本及窗口计数配置，明确四槽来源、已有能力、旧实现问题与实施门槛；本轮仅方案。
- 【前置依赖】：用户20261020提案；【是否可并行】：主线程串行资料核对；【当前状态】：已验收（方案资料）；【覆盖进度】：100%。
- 【证据】：[方案](../doc/reports/PAGE_INIT_WINDOW_COUNTS_PLAN_20261020.md)、[阶段](S-page-init-window-counts-plan.md)：现有Core注册/原生atob声明/旧减数错误/计数口径已核；未重采、构建或实施。
- 【超时时间】：30分钟；【步数上限】：40；【涉及文件】：以S-page-init-window-counts-plan.md精确清单为准；【所属子代理】：主线程；【是否主线程完成】：是。
```text
只读核对来源/接口 -> 方案与执行依赖 -> 文档边界验收；全部串行，链接失败可修正重试。
后续：新采样口径与宿主API设计可独立，产品实施需另按明确边界推进，本轮未开始。
```

S176资料限定已验收100%：48个相对文件链接和行数/未实施边界核对通过。只交付方案，现有四槽未因本轮讨论变成已修复；新接口/数量配置、构建/运行/新版采样均未开始。

## S177 固定Window裁减候选核查
- 【阶段】：S177；【阶段目标】：按用户新取舍固定具名裁减候选，现有DLL隔离页验证实际描述符、删除及native引用补数；本轮不改Rust/Worker/公开PageOptions。
- 【前置依赖】：S176及用户补充；【是否可并行】：必须串行；【当前状态】：已验收；【覆盖进度】：100%。
- 【证据】：[S177](S-window-count-candidates.md)及[机器证据](../doc/evidence/WINDOW_COUNT_CANDIDATES_20261020.json)：38/13固定候选、隔离计数/删除/native引用断言、既有CDP时机、155链接/6语法/61源码SHA；【超时时间】：30分钟；【步数上限】：45；【涉及文件】：以S177精确清单为准；【所属子代理】：主线程；【是否主线程完成】：是。
```text
入口与描述符核查 -> 固定名单与隔离页验证 -> 方案/证据边界验收；各步依赖前一步，采集失败新页重试。
```

S177已完成100%：名单/入口核查已交付，等待限定验收；无Rust/Worker/生产配置修改。

S177最终限定已验收100%：固定名单及既有JS入口核查由主线程完成；旧目标演示/前置脚本时机证据与155链接/6语法/61源码SHA一致。未生产接线或跑四槽/整站，DLL缺入口及普通iframe同步首访问限制明确保留。

## S178 DLL持久初始化与子Realm同步可见性
- 【阶段】：S178；【阶段目标】：新增DLL/Node/CDP helper一致的addInitScript，修空iframe同步首次暴露及重复执行；Worker不变。
- 【前置依赖】：S177及用户新增授权；【是否可并行】：必须串行；【当前状态】：已验收；【覆盖进度】：100%。
- 【证据】：见[S178](S-page-init-scripts.md)；【超时时间】：150分钟；【步数上限】：220；【涉及文件】：以S178精确清单为准；【所属子代理】：主线程；【是否主线程完成】：是。
```text
调用链/合同 -> 原生与绑定实现 -> quick与多路径回归 -> 文档/产物验收 -> S179四槽JS修复/77项对照
每步依赖前一步；失败修正后重试，不启用子代理。
```

## S179 前置JS修复20/43/59/61
- 【阶段】：S179；【阶段目标】：Math顺序、归组Window计数与原样77逐槽核对；Worker不变，不伪造反射/native源码。
- 【前置依赖】：资料依赖S177；实现依赖S178.2；运行依赖S178.3；【是否可并行】：资料/JS实现可独立于S178构建，运行必须串行；【当前状态】：已验收；【覆盖进度】：100%。
- 【证据】：[S179](S-page-init-compat.md)；【超时时间】：150分钟；【步数上限】：220；【涉及文件】：以S179精确清单为准；【所属子代理】：主线程；【是否主线程完成】：是。
```text
原始口径/Math/名单 -> JS实现/自检 -> [S178运行验收后] 双端原样77 -> 文档/证据
失败按输入/Realm/时点定位并重试；未通过槽保持未验收。
```

S178/S179已完成100%：见各S文档与PAGE_INIT_STARBUCKS_20261020.json.finalChecks。入口八组、四槽6份原样验收及moli-st实际入口、默认DLL同步、293链接/13锚点/7 JS/17 JSON/14源码SHA均有证据；等待最后限定验收。自建服务已清理；短期构建目录删除自动审批拒绝，日志已归档而原目录保留，单独记清理阻塞。

S178/S179最终限定已验收100%：新Core入口/时机、八组回归、JS19自检、原样四槽6样本及实际入口、默认DLL同步、源码/文档校验通过，主线程完成无子代理。当前剩17/55/74；release/完整接口/真实业务未验。仅本轮临时目录清理自动审批拒绝，标为独立收尾阻塞，日志已永久归档而临时原件保留，不影响本阶段功能验收。

## S180 Dev原生WebIDL调用日志
- 【阶段】：S180；【阶段目标】：命令行启用的dev WebIDL日志、来源栈、当前目录自动分片与规则/手册同步；release不编译。
- 【前置依赖】：现有moli-trace与WebIDL集中入口、用户明确CLI/分片/手册/AGENTS要求；【是否可并行】：必须串行；【当前状态】：已验收；【覆盖进度】：100%。
- 【证据】：`cargo check -p moli-renderer-v8 --profile quick-dev` exit 0；默认quick-dev被运行实例锁定后，使用独立`target/trace-quick`成功生成quick-dev EXE；`node scripts/webidl-trace-regression.mjs` exit 0，17条单事件验证WebIDL method/getter/setter非法receiver、具体参数/数组/对象结果、fetch/matchMedia、捕获异常、控制台匿名来源、非法receiver/source栈/无ANSI。见`doc/evidence/WEBIDL_GLOBAL_TRACE_20261020.json`与[S180](S-webidl-global-trace.md)；【超时时间】：120分钟；【步数上限】：160；【涉及文件】：以S180精确清单为准；【所属子代理】：主线程；【是否主线程完成】：是。
```text
日志合同/开关/栈 -> CLI与分片writer -> WebIDL/异常/跨Realm回归 -> 文档与AGENTS固化
每步依赖前一步；构建失败修正后重试。
```

## S204 dev layout 卡顿定位（20261031）
- 【阶段】：S204-dev-layout-lag；【阶段目标】：复现 dev `serve --layout` 打开 Starbucks gift 页面后的卡顿，区分布局计算、样式解析、绘制/编码、CDP/任务队列和网页自身脚本开销，形成可复现根因与是否需要改码的结论。
- 【前置依赖】：项目状态已确认未上线；当前工作区状态、S196/S197 layout 迁移记录、现有 CPU profile 入口已读取；【是否可并行】：必须串行。
- 【当前状态】：已验收；【证据】：`doc/evidence/LAYOUT_LAG_20261031.json`、`doc/reports/LAYOUT_LAG_20261031.md`；quick-dev构建exit0，Moli 9222 layout/9223无layout对照完成；真实页面layout 32次pass累计757651us、最高59626us；Codex in-app browser观察超时已单独记录；根因定位为共享visual resource generation导致geometry快照失配和重复同步layout，未改源码；【覆盖进度】：100%。
- 【超时时间】：120分钟；【步数上限】：180；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-layout-lag.md、PLAN/DEBT.md、doc/evidence/LAYOUT_LAG_20261031.json、doc/reports/LAYOUT_LAG_20261031.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S1 工作区/计划核验（已完成） -> S2 quick-dev构建与SHA固化（已完成） -> S3 Moli `serve --layout`/无layout与Codex浏览器复现（已完成，Codex读取阻塞） -> S4 CPU profile采集和阶段归因（已完成） -> S5 无layout对照、根因判断和最小修复评估（已完成） -> S6 证据/报告落盘和阶段验收（已验收）。
- 【后续边界】：分离geometry资源代际与paint资源代际会触及可观测几何缓存合同，按安全刹车未直接修改；另有 `Date.parse` 标准API缺口待独立确认。

## S205 Starbucks gift 正常资源入口与 3 秒超时归因（20261031）
- 【阶段】：S205-starbucks-normal-entry；【阶段目标】：在不使用 `blockUrls`、不使用 `resources.local` 的前提下，重新进入 Starbucks gift 页面，采集 dev layout 性能，并确认 3000ms timeout 的来源。
- 【前置依赖】：S204已验收；用户明确要求正常资源入口；【是否可并行】：必须串行。
- 【当前状态】：已验收；【证据】：`doc/evidence/STARBUCKS_NORMAL_ENTRY_20261031.json`、`doc/reports/STARBUCKS_NORMAL_ENTRY_20261031.md`；`resources:{}` 无block/local入口成功，DCL约2755ms、31次layout pass累计797465us、最高50809us；正常入口未出现3000ms rejection；源码定位确认`starbucks/index.html:190`默认`3e3`、`190`抛错、`192-194`等待SoDoSans三种字体；【覆盖进度】：100%。
- 【超时时间】：90分钟；【步数上限】：140；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-starbucks-normal-entry.md、doc/evidence/STARBUCKS_NORMAL_ENTRY_20261031.json、doc/reports/STARBUCKS_NORMAL_ENTRY_20261031.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S1 用户约束/AGENTS/S204证据核验（已完成） -> S2 3000ms timeout 源码定位（已完成） -> S3 无block/local正常CDP入口（已完成） -> S4 layout正常入口性能采集（已完成） -> S5 汇总与边界（已验收）。
- 【后续边界】：3秒timeout属于页面字体等待，不修改Moli协议默认超时；layout重复同步仍按S204的资源代际缓存合同边界处理，未在本阶段改码。

## S206 Starbucks gift 连续滚动卡顿归因（20261031）
- 【阶段】：S206-starbucks-scroll-jank；【阶段目标】：在无 block/local 的正常 Starbucks 入口上发送连续 CDP wheel，确认每个滚动批次是否触发完整layout pass，并区分输入命中、滚动observable effects、页面wheel监听和资源加载影响。
- 【前置依赖】：S205正常入口已验收；S204 layout重复同步证据已验收；【是否可并行】：必须串行。
- 【当前状态】：已验收；【证据】：`doc/evidence/STARBUCKS_SCROLL_JANK_20261031.json`、`doc/reports/STARBUCKS_SCROLL_JANK_20261031.md`；正常入口10次wheel使scrollY从0到5000，单步132–279ms；49次layout pass累计1319687us、最高54539us；调用链已闭合到`queue_wheel_event -> mouse_input_surface_hit -> ensure_current_geometry -> perform_wheel_scroll_default_action -> apply_scroll_observable_effects -> invalidate_layout_after_interaction_state_change`；源码侧滚动后interaction generation失效是主因，页面动态DOM/样式变更为放大因素；未改源码；【覆盖进度】：100%。
- 【超时时间】：90分钟；【步数上限】：140；【涉及文件】：PLAN/EXECUTION_PLAN.md、PLAN/S-starbucks-scroll-jank.md、doc/evidence/STARBUCKS_SCROLL_JANK_20261031.json、doc/reports/STARBUCKS_SCROLL_JANK_20261031.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S1 S204/S205证据和滚动调用链核验（已完成） -> S2 正常资源入口启动（已完成） -> S3 连续CDP wheel与scrollY/延迟采集（已完成） -> S4 profile按wheel批次归因（已完成） -> S5 结论与修复边界（已验收）。
- 【后续边界】：修复需要重新定义scroll offset与geometry snapshot缓存边界，可能改变滚动期间几何刷新合同；按安全刹车未直接修改，需另建修复阶段。

## S207 Page创建时自动推进虚拟时钟（20261031）
- 【阶段】：S207-page-auto-clock；【阶段目标】：新增Page创建时的自动虚拟时钟策略：页面从首个Document脚本开始使用原生clock；无阻塞外部资源等待时自动推进到下一个timer deadline；保留任务、microtask、事件顺序；真实网络/宿主超时不被虚拟时间伪造完成。
- 【前置依赖】：用户已确认目标语义；S204-S206性能/滚动证据已验收；【是否可并行】：必须串行，共享PageOptions/Clock/调度合同。
- 【当前状态】：已验收；【证据】：[PAGE_AUTO_CLOCK_20261031报告](../doc/reports/PAGE_AUTO_CLOCK_20261031.md)、[机器证据](../doc/evidence/PAGE_AUTO_CLOCK_20261031.json)；renderer quick-dev check与`build-windows.bat quick exe`均exit0；3秒/5秒timer探针按原顺序完成，网络探针保留真实响应与独立任务仲裁；【覆盖进度】：100%。
- 【超时时间】：150分钟；【步数上限】：220；【涉及文件】：以`PLAN/S-page-auto-clock.md`及机器证据为准；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S1 调用链核验（已验收） -> S2 auto-advance设计（已验收） -> S3 创建前Clock配置贯通（已验收） -> S4 调度器自动推进（已验收） -> S5包装/文档/定向回归（已验收） -> S6 quick与验收（已验收）。

## S208 自动时钟网站兼容性修复（20261031）
- 【阶段】：S208-auto-clock-compat；【阶段目标】：修复自动推进后Page时钟长期冻结导致的网站兼容问题；【前置依赖】：S207已验收及用户反馈；【是否可并行】：必须串行。
- 【当前状态】：已验收；【证据】：[PAGE_AUTO_CLOCK_COMPAT_20261031报告](../doc/reports/PAGE_AUTO_CLOCK_COMPAT_20261031.md)、[机器证据](../doc/evidence/PAGE_AUTO_CLOCK_COMPAT_20261031.json)；自动timer后Page时钟恢复`frozen:false`并继续增长；【覆盖进度】：100%。
- 【超时时间】：90分钟；【步数上限】：120；【涉及文件】：以`PLAN/S-auto-clock-compat.md`为准；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S1 冻结状态复现（已完成） -> S2 自动事务收尾恢复墙钟（已验收） -> S3 quick/回归（已验收） -> S4 网络边界与兼容报告（已验收；e-food另列S209）。

## S209 e-food Trusted Types错误定位与修复（20261031）
- 【阶段】：S209-efood-trusted-types；【阶段目标】：复现e-food并定位Trusted Types prototype缺失，修复lazy绑定并验证API探针；【前置依赖】：用户给定网址与proxy启动命令；【是否可并行】：必须串行。
- 【当前状态】：已完成；【证据】：[EFOOD_CLOUDFLARE_XHR_20261031报告](../doc/reports/EFOOD_CLOUDFLARE_XHR_20261031.md)、[机器证据](../doc/evidence/EFOOD_CLOUDFLARE_XHR_20261031.json)；原始日志确认missing prototype，修复后Trusted Types探针通过；完整e-food导航验收待补；【覆盖进度】：100%。
- 【超时时间】：90分钟；【步数上限】：120；【涉及文件】：以`PLAN/S-efood-cloudflare-xhr.md`为准；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S1 最小proxy复现（已完成） -> S2 WebIDL/DevTools异常传播对齐（已完成） -> S3 Trusted Types lazy prototype修复（已完成） -> S4 修复后e-food完整导航验收（未开始）。

## S210 NamedNodeMap attributes.length receiver修复（20261031）
- 【阶段】：S210-attributes-receiver；【阶段目标】：修复`Element.attributes.length`的Illegal invocation，补齐NamedNodeMap wrapper brand并回归同类receiver；【前置依赖】：用户要求暂不展开lazy接口总审计，S209日志已闭合当前错误；【是否可并行】：必须串行。
- 【当前状态】：已验收；【证据】：[ATTRIBUTES_RECEIVER_20261031报告](../doc/reports/ATTRIBUTES_RECEIVER_20261031.md)、[机器证据](../doc/evidence/ATTRIBUTES_RECEIVER_20261031.json)；实例`length/item/getNamedItem`通过，非法普通对象仍抛`Illegal invocation`；【覆盖进度】：100%。
- 【超时时间】：60分钟；【步数上限】：90；【涉及文件】：以`PLAN/S-attributes-receiver.md`为准；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S1 日志/调用链（已完成） -> S2 brand初始化（已验收） -> S3 定向回归（已验收） -> S4 证据验收（已验收）。

- 【阶段】：S211-country-environment；【阶段目标】：Page创建时传入country，原生推导locale/timezone/Accept-Language，默认不改navigator语言，支持显式开关及Page派生环境继承；【前置依赖】：用户确认最终语义及现状核验；【是否可并行】：必须串行。
- 【当前状态】：进行中；【证据】：国家表覆盖附件中的232个国家/地区码；完成country大小写归一化、显式locale/timeZone覆盖、countryPolicy及PageEnvironmentSnapshot接线；两组quick check和`build-windows.bat quick exe`均exit 0；新增报告与机器证据见`doc/reports/PAGE_COUNTRY_ENVIRONMENT_20261103.md`、`doc/evidence/PAGE_COUNTRY_ENVIRONMENT_20261103.json`；browser-profile全套有3个既有Client Hint品牌顺序失败；原生Page/Realm Date/Intl隔离仍未完成；【覆盖进度】：35%。
- 【超时时间】：180分钟；【步数上限】：240；【涉及文件】：以`PLAN/S-country-environment.md`为准；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S1 合同核验（未开始） -> S2 Page快照（未开始） -> S3 原生继承（未开始） -> S4 Date/Intl/Navigator/请求头回归（未开始） -> S5 验收（未开始）。

## S212 Walmart PX 请求头与重放差异
- 【阶段】：S212-walmart-px-replay；【阶段目标】：核对 px_auto 拦截/赋值链路，修复确定性的 PX 请求头键值错位，并把导航 responseStart/responseEnd 从真实响应边界传入 Moli Performance，完成同轮浏览器包与 VM 重放验证。
- 【前置依赖】：已读取 D:\Chrome_forAI\PLAN\S-WALMART-1.md 及相关脚本；【是否可并行】：必须串行。
- 【当前状态】：进行中；【证据】：`D:\moli\PLAN\S-WALMART-PX-1.md`、`doc/evidence/WALMART_PX_MOLI_CHROME_DIFF_20261108.json`、`doc/reports/WALMART_PX_MOLI_CHROME_DIFF_20261108.md`；新 Chrome CDP 与 Moli 同轮首包均为19字段，第二包均为237字段；`styleMedia`、窗口/连接 profile、22条语音、CSS反调试、console探针和main.min.js Server-Timing description均已对齐。剩余为1个动态键缺失、1个动态键额外及会话动态值。【覆盖进度】：99%。
- 【超时时间】：45分钟；【步数上限】：80；【涉及文件】：`D:\Chrome_forAI\script\js\perimeterx\px_temp.js`、`D:\Chrome_forAI\script\js\perimeterx\px_temp_xrhsend.js`、`D:\Chrome_forAI\PLAN\S-WALMART-1.md`、`D:\moli\PLAN\S-WALMART-PX-1.md`、`D:\moli\doc\evidence\WALMART_PX_MOLI_CHROME_DIFF_20261108.json`、`D:\moli\doc\reports\WALMART_PX_MOLI_CHROME_DIFF_20261108.md`及S4源码清单；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：日志/调用链核验（已完成） -> 请求头修复（已完成） -> 新 Chrome/Moli 同轮包差分（已完成） -> profile A/B（已完成） -> 导航性能时间传递源码修复（已完成） -> 首包验收（已完成） -> 第二包环境/语音/CSS/console 修复（已完成） -> Server-Timing profile 投影（已完成） -> 动态键最终归因（已验收：`zy -> zA -> zN -> nv/nw -> nf/wU`，详见动态键堆栈证据）。

- 【阶段】：S212-S5-动态混淆键堆栈归因；【阶段目标】：沿 AST 与同轮 payload 前置值重算剩余动态 key/value，区分原生 API 差异与 PX 会话/时间动态输入；【前置依赖】：S212 同轮 Chrome/Moli 第二包已采集；【是否可并行】：依赖 S212 同轮包差分完成后才可开始。
- 【当前状态】：已验收；【证据】：`doc/evidence/WALMART_PX_DYNAMIC_KEY_STACK_20261108.json`、`doc/evidence/WALMART_PX_VM_MOLI_SESSION_DIFF_20261108.json`；VM 使用 Chrome 第二包原始响应时，`Bzh/Fmk/T3A` 与 Chrome payload 及动态 key 完全匹配，确认差异来自 Moli 的 `mL/mM`、`ny()` 及同轮 session/cookie/响应序列，而非 WebIDL getter；【覆盖进度】：100%。
- 【超时时间】：30分钟；【步数上限】：35；【涉及文件】：`D:\moli\doc\evidence\WALMART_PX_DYNAMIC_KEY_STACK_20261108.json`、`D:\moli\doc\reports\WALMART_PX_MOLI_CHROME_DIFF_20261108.md`；【所属子代理】：主线程；【是否主线程完成】：是。

## S213 Moli CDP Kasada `/tl` 对照
- 【阶段】：S213-moli-cdp-kasada-tl；【阶段目标】：使用带 WebIDL trace 的 Moli dev CDP 实例打开 CrowdGen Kasada，确认 `/tl` 响应、页面异常和关键 API 调用；【前置依赖】：Moli quick-dev 产物、CDP 9335、代理和 trace 已可用；【是否可并行】：必须串行。
- 【当前状态】：进行中（主站业务 `reload:true` 尚未验收）；CompressionStream 写入缺口另列技术负债；【证据】：`PLAN/S-kasada-cdp.md`、`doc/evidence/KASADA_MAIN_IFRAME_REALM_20261108.json`、`.codex_artifacts/20261108_140800/data/kasada-main-callback-fix.json`；主站根入口已确认创建 `/fp` iframe并加载`ips.js`，已确认 child script job 有 `FrameRealmId + child_handle`，并补了 child dispatch、Window accessor、timer 和 callback residence 候选修复；修复后主站仍出现 `Bind must be called on a function`、无`/tl`，因此 `reload:true` 仍未验收。直接`/fp`仅作API对照，不当最终验收。【覆盖进度】：90%。继续沿主站有效会话、Kasada iframe/Worker Realm和WebIDL trace推进，直到页面业务对象实际出现`reload:true`。
- 【超时时间】：120分钟；【步数上限】：160；【涉及文件】：`scripts/kasada-moli-st.mjs`、`scripts/kasada-cdp-diff.mjs`、`moli-renderer-v8/src/context_bootstrap/stream_adapter/writable.rs`（临时尝试已恢复）、`PLAN/S-kasada-cdp.md`、`PLAN/DEBT.md`、`PLAN/EXECUTION_PLAN.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：Moli trace/CDP启动（已完成） -> `/json/version`验证（已完成） -> CrowdGen导航与`/tl`响应采集（已验收） -> WebIDL trace/页面异常对照（已验收） -> Streams独立缺口登记（已完成）。

## S214 Walmart TimerCallback watchdog 卡顿
- 【阶段】：S214-walmart-timer-watchdog；【阶段目标】：复现 Walmart 阻断页在无 profile 配置下的 `V8 execution watchdog deadline elapsed kind=TimerCallback`，区分配置缺失、字体资源解析警告和网页定时器回调超时，并补齐可定位来源的诊断证据；【前置依赖】：Moli quick-dev 产物、9223 端口、HTTP 代理；【是否可并行】：必须串行。
- 【当前状态】：进行中；【证据】：`PLAN/S-WALMART-WATCHDOG-1.md`、`doc/evidence/WALMART_TIMER_WATCHDOG_20261108.json`；当前受控复现确认无 profile 时页面可完成加载，20秒后 CDP 仍可执行，只有无效字体响应警告，watchdog 尚未稳定复现；【覆盖进度】：35%。
- 【超时时间】：90分钟；【步数上限】：100；【涉及文件】：`moli-renderer-v8/src/host/timers.rs`、`moli-renderer-v8/src/v8_execution_watchdog.rs`、`PLAN/S-WALMART-WATCHDOG-1.md`、`doc/evidence/WALMART_TIMER_WATCHDOG_20261108.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S1 现场复现与配置边界（已完成） -> S2 watchdog 来源增强（未开始） -> S3 现场重放与最小修复（未开始） -> S4 quick-dev/CDP 验收（未开始）。

## S215 Walmart DevTools 第二包缺失
- 【阶段】：S215-walmart-second-bundle；【阶段目标】：确认 DevTools 打开时第二个 `/assets/js/bundle` 是否真的未发送，区分导航前监听、导航后打开导致的 Network 历史缺失，以及首包响应/定时器推进失败；【前置依赖】：Moli quick-dev 产物、HTTP 代理、CDP 监听脚本；【是否可并行】：必须串行。
- 【当前状态】：进行中；【证据】：`PLAN/S-WALMART-SECOND-BUNDLE-1.md`、`doc/evidence/WALMART_PX_SECOND_BUNDLE_DEVTOOLS_20261108.json`；导航前启用 Network 时首包2230B、第二包11757B均实际发送，第二包请求在导航后3.639秒出现；【覆盖进度】：40%。
- 【超时时间】：90分钟；【步数上限】：100；【涉及文件】：`D:\moli\moli-renderer-v8\src\host\timers.rs`、`D:\moli\moli-renderer-v8\src\context_bootstrap\performance_runtime\entries.rs`、`PLAN/S-WALMART-SECOND-BUNDLE-1.md`、`doc/evidence/WALMART_PX_SECOND_BUNDLE_DEVTOOLS_20261108.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S1 导航前监听对照（已完成） -> S2 真实现场缺包归因（未开始） -> S3 最小修复与同轮回归（未开始）。

## S216 官方上游更新盘点（2026-11-28）

- 【阶段】：S216-upstream-update-audit；【阶段目标】：按用户确认，只列出可以新增或修改的上游能力与后续接入顺序，核对 `v1.1.19`、`v1.1.28`、官方 main 和二开工作区；【前置依赖】：S181 调查和 S197 限定验收记录；【是否可并行】：历史记录与远端取证可并行，候选审查和结论落盘依赖前两项。
- 【当前状态】：已验收（静态盘点）；【证据】：`doc/reports/UPSTREAM_SYNC_20261128.md` 记录逐版本概要、路径差集、候选分类、依赖和验收边界；共同祖先 `b21b4f05`，正式 tag 增量2157个提交，main 额外103个提交；Inspector 与 Shadow DOM 两批补丁检查 exit 0；报告 commit 链接和本地引用已核对；【覆盖进度】：100%。
- 【超时时间】：45分钟；【步数上限】：80；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-upstream-update-audit.md`、`doc/references/UPSTREAM_SYNC.md`、`doc/reports/UPSTREAM_SYNC_20261128.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：历史基线核对 + 官方引用获取（可并行，获取失败可重试） -> Git 祖先/净差集 -> 本地语义核对 -> 盘点验收。实际接入依赖本地 checkpoint，另立阶段。

## S217 运行时上游优化详细清单（2026-11-28）

- 【阶段】：S217-upstream-runtime-audit；【阶段目标】：按用户收紧后的范围，逐域盘点现有运行时的性能、资源和稳定性改动，排除 CDP、导出和新增功能，登记依赖与可接入性；【前置依赖】：S216 静态盘点和现有工作区；【是否可并行】：上游差集枚举与本地落点查找可并行，分类和证据验收串行。
- 【当前状态】：已验收（静态盘点）；【证据】：四卷索引包含 2260 个不同 SHA，其中正式 tag 2157、main 103；详细报告包含 41 组、93 个上游提交链接，已核对其对象、祖先关系和相对链接；代表性候选已经静态核对并干跑；【覆盖进度】：100%。
- 【超时时间】：45分钟；【步数上限】：90；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-upstream-runtime-audit.md`、`doc/references/UPSTREAM_SYNC.md`、`doc/reports/UPSTREAM_RUNTIME_AUDIT_20261128.md`、`doc/evidence/UPSTREAM_RUNTIME_INDEX_20261128_1.jsonl`、`doc/evidence/UPSTREAM_RUNTIME_INDEX_20261128_2.jsonl`、`doc/evidence/UPSTREAM_RUNTIME_INDEX_20261128_3.jsonl`、`doc/evidence/UPSTREAM_RUNTIME_INDEX_20261128_4.jsonl`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：范围确认 + 固定上游引用（引用获取可重试） -> 同时枚举上游差集、查找本地落点（可并行） -> 核对代表性 diff 和依赖 -> 验收清单；实际接入另立阶段并依赖工作区 checkpoint。

## S218 官方运行时首批实现（2026-11-28）

- 【阶段】：S218-总验收；【阶段目标】：按用户明确授权启动子代理实施 S217 A 级运行时优化，保留既有 ABI、WebIDL 和二开边界。用户要求统一构建和运行验证只使用开发版 EXE；【前置依赖】：S217 已验收，S218 基线快照已验收；【是否可并行】：三个子域和主线程共享同一路径树但文件互不重叠；汇总和构建必须串行于实现。
- 【当前状态】：已验收（开发版限定）；【证据】：首批 10 组源码已落盘，40 个源码和测试文件均在范围内。build-windows.bat quick exe 8分12秒 exit 0，字体 22 条、布局 62 条筛选测试通过。CLI 定向行为与复核通过，源码集成快照已校验。Codex oracle 和性能单列 S218-H；【覆盖进度】：100%。
- 【超时时间】：90分钟；【步数上限】：150；【涉及文件】：`AGENTS.md`、`PLAN/EXECUTION_PLAN.md`、`PLAN/AGENTS.md`、`PLAN/ERRORS.md`、`PLAN/DEBT.md`、`PLAN/S-upstream-runtime-implementation.md`、`doc/references/UPSTREAM_SYNC.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`doc/evidence/S218_RUNTIME_FILE_SCOPE_20261128.json`、`doc/evidence/S218_DEV_EXE_PROBE_20261128.json`、`doc/evidence/S218_DEV_EXE_BUILD_20261128.json`、`doc/evidence/S218_DEV_EXE_WORKER_PROBE_20261128.json`、`doc/evidence/S218_DEV_EXE_SCOPED_PROBE_20261128.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S218-A 原生槽和集合；【前置依赖】：本地 checkpoint；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：NodeList 静态与动态长度、非法 receiver、跨 Realm 和覆盖均通过，内部 V8 专门测试未运行；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：35；【涉及文件】：`moli-v8-util/src/symbols.rs`、`moli-renderer-v8/src/native_bridge/collections/builders.rs`、`moli-renderer-v8/src/script_vm/tests/dom_elements/dom_surface/extracted/document_and_tree_mutations.rs`、`PLAN/S-upstream-native-slots.md`；【所属子代理】：agent-upstream-native-slots；【是否主线程完成】：否。
- 【阶段】：S218-B Shadow DOM 事件；【前置依赖】：本地 checkpoint；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：原始 Shadow Root 终止和文档根目标经过嵌套 slot 两组通过；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：40；【涉及文件】：`moli-renderer-v8/src/native_bridge/context_host/user_interaction_tasks.rs`、`moli-renderer-v8/src/native_bridge/element/forms/text_control/events.rs`、`moli-renderer-v8/src/document_runtime/events.rs`、`moli-renderer-v8/src/script_vm/tests/dom_elements/text_controls.rs`、`moli-renderer-v8/src/script_vm/tests/dom_elements/text_controls/validation.rs`、`moli-renderer-v8/src/script_vm/tests/dom_elements/text_controls/selection.rs`、`PLAN/S-upstream-shadow-events.md`；【所属子代理】：agent-upstream-shadow-events；【是否主线程完成】：否。
- 【阶段】：S218-C 可转移流清理；【前置依赖】：本地 checkpoint；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：五组可转移流 CLI 回归通过，native registry 计数未执行；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：35；【涉及文件】：`moli-renderer-v8/src/context_bootstrap/streams/transferable/sender.rs`、`moli-renderer-v8/src/script_vm/tests/browser_api/transferable_streams.rs`、`moli-renderer-v8/src/script_vm/tests/browser_api/transferable_streams/cancellation.rs`、`moli-renderer-v8/src/script_vm/tests/browser_api/transferable_streams/cancellation.js`、`PLAN/S-upstream-streams.md`；【所属子代理】：agent-upstream-streams；【是否主线程完成】：否。
- 【阶段】：S218-D Worker 模块 Promise；【前置依赖】：本地 checkpoint、子代理 A 退出首次任务；【是否可并行】：与其他独立子域可并行；【当前状态】：已验收（开发版限定）；【证据】：Worker 启动分支与动态导入捕获通过，六组额外进程验证中事件 505–506 ms 到达，公开 Promise 身份一致；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：40；【涉及文件】：`moli-renderer-v8/src/worker/module_runtime.rs`、`moli-renderer-v8/src/worker/module_runtime/bootstrap.rs`、`moli-renderer-v8/src/worker/module_runtime/dynamic_import.rs`、`moli-renderer-v8/src/worker/module_runtime/module_graph.rs`、`moli-renderer-v8/src/worker/module_runtime/v8_modules.rs`、`moli-renderer-v8/src/worker/thread/tests/modules/source_phase.rs`、`PLAN/S-upstream-worker-module-promises.md`；【所属子代理】：agent-upstream-native-slots；【是否主线程完成】：否。
- 【阶段】：S218-E Shadow DOM 查询与解析；【前置依赖】：本地 checkpoint、子代理 B 退出首次任务；【是否可并行】：与其他独立子域可并行；【当前状态】：已验收（开发版限定）；【证据】：普通文档、closed Root 移入移出和 detached 路径通过，parser 声明式 Root 与默认 registry 升级通过；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：45；【涉及文件】：`moli-dom/src/native/host/document.rs`、`moli-dom/src/native/host/document/document_nodes.rs`、`moli-dom/src/native/host/document/document_state.rs`、`moli-dom/src/native/host/document/shadow_tree.rs`、`moli-dom/src/native/host/document/tests.rs`、`moli-renderer-v8/src/custom_elements/registry_retarget.rs`、`PLAN/S-upstream-shadow-dom.md`；【所属子代理】：agent-upstream-shadow-events；【是否主线程完成】：否。
- 【阶段】：S218-F CSSOM 解析复用；【前置依赖】：本地 checkpoint、子代理 C 退出首次任务；【是否可并行】：与其他独立子域可并行；【当前状态】：已验收（开发版限定）；【证据】：开发版 CLI 验证重要级别、shorthand 重置、CustomElement 同步读取和 MutationObserver；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：45；【涉及文件】：`moli-renderer-v8/src/css_style.rs`、`moli-renderer-v8/src/css_style/declarations.rs`、`moli-renderer-v8/src/css_style/shorthand_serialization.rs`、`moli-renderer-v8/src/css_style/tests.rs`、`moli-renderer-v8/src/native_bridge/element/styles/declaration/parse/cssom_mutation.rs`、`moli-renderer-v8/src/native_bridge/element/styles/declaration/parse/pdb_compat.rs`、`moli-renderer-v8/src/native_bridge/element/styles/declaration/properties.rs`、`moli-renderer-v8/src/script_vm/tests/dom_xhr/cssom/extracted/css_text_and_detached.rs`、`moli-renderer-v8/src/script_vm/tests/dom_xhr/cssom/extracted/cssom_preparsed_write.js`、`PLAN/S-upstream-cssom-reuse.md`；【所属子代理】：agent-upstream-streams；【是否主线程完成】：否。
- 【阶段】：S218-G 字体和表格布局；【前置依赖】：本地 checkpoint；【是否可并行】：与 renderer 子域可并行；【当前状态】：已验收（包级）；【证据】：WOFF1/WOFF2 22 条通过，表格筛选 62 条通过，原 caller 与排列不变，耗时未实测；【覆盖进度】：100%；【超时时间】：30分钟；【步数上限】：40；【涉及文件】：`moli-layout/src/text.rs`、`moli-layout/src/table.rs`、`moli-layout/src/table/context.rs`、`moli-layout/src/table/structure.rs`、`moli-layout/src/table/tests.rs`、`moli-layout/src/table/collapsed_borders.rs`、`PLAN/S-upstream-font-table.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：审查调用方和固化 checkpoint（已验收） -> 子域 A/B/C + 主线程 WOFF1（可并行） -> 检查工作区增量并一次构建 -> 定向回归 / 可用的浏览器 oracle -> 证据收尾；失败只修正该批，允许重试。
- 【阶段】：S218-H 浏览器和同源性能对照；【前置依赖】：S218 首批实现和开发版 CLI 验证；【是否可并行】：两个独立证据可以并行；【当前状态】：阻塞；【证据】：Codex IAB 拒绝 `data:` fixture，未采集浏览器结果。当前缺同源预改动开发产物的性能证据；【覆盖进度】：0%；【超时时间】：30分钟；【步数上限】：30；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-upstream-runtime-implementation.md`；【所属子代理】：主线程；【是否主线程完成】：是。

## S231 自有文件校验的共享池实现（2026-11-29）

- 【阶段】：S231-A 共享池；【阶段目标】：EXE 共用惰性创建的文件校验线程池，关闭任务会取消，运行时停机有序收尾；【前置依赖】：S230 方案及用户开始指令；【是否可并行】：必须串行，定向构建可重试；【当前状态】：已验收（Rust 定向）；【证据】：cargo test -p moli-file-checksum --profile quick-dev --offline 退出 0，4 项通过；EXE 构建随 S231-B 验证；【覆盖进度】：100%；【超时时间】：35 分钟；【步数上限】：55；【涉及文件】：Cargo.toml、Cargo.lock、moli/Cargo.toml、moli/src/main.rs、moli-file-checksum/Cargo.toml、moli-file-checksum/src/lib.rs、moli-file-checksum/src/tests.rs、PLAN/EXECUTION_PLAN.md、PLAN/S-native-page-tasks.md；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S231-B Page 入口与本地验收；【阶段目标】：开发 EXE 收到独立 Page 配置后，通过固定脚本检查和标准 JS 回退完成自有文件校验；【前置依赖】：S231-A 定向验收；【是否可并行】：配置和接线必须串行，构建或探针失败可重试；【当前状态】：已验收（开发 EXE/CDP）；【证据】：最终 quick EXE、池定向 4 项、双页及文档检查均退出 0。见 [S231 证据](../doc/evidence/S231_FILE_CHECKSUM_20261129.md)；【覆盖进度】：100%；【超时时间】：60 分钟；【步数上限】：65；【涉及文件】：Cargo.lock、moli-file-checksum/src/lib.rs、moli-file-checksum/src/tests.rs、moli-browser-profile/src/page_options.rs、moli-browser-profile/src/lib.rs、moli-embed/src/options.rs、moli-page-types/src/document_settings.rs、moli-protocol/src/domains/emulation/external_profile.rs、moli-protocol/src/conn/state/browser_context/types.rs、moli-protocol/src/conn/state/browser_context/targets.rs、moli-protocol/src/conn/state/browser_context/environment.rs、moli-protocol/src/conn/state/page_target_host.rs、moli-protocol/src/conn/page_state/fetch_state.rs、moli-protocol/src/conn/browser_context/target_session_owner/inputs.rs、moli-renderer-v8/Cargo.toml、moli-renderer-v8/src/script_vm/document_settings.rs、moli-renderer-v8/src/script_vm/lifecycle.rs、moli-renderer-v8/src/context_bootstrap/huaibao/workers.rs、moli-renderer-v8/src/context_bootstrap/huaibao/checksum.rs、moli-renderer-v8/src/context_bootstrap/huaibao.rs、Huaibao/examples/worker-backends/file-checksum-worker.js、Huaibao/examples/worker-backends/checksum-page.js、Huaibao/examples/worker-backends/cdp.mjs、Huaibao/MOLI_CONFIGURATION.md、Huaibao/HUAIBAO_CONTROLS.md、Huaibao/HUAIBAO_WORKERS.md、Huaibao/examples/README.md、doc/references/MOLI_IMPROVEMENTS.md、doc/references/HUAIBAO_UPDATES.md、doc/evidence/S231_FILE_CHECKSUM_20261129.md、PLAN/EXECUTION_PLAN.md、PLAN/S-native-page-tasks.md；【所属子代理】：主线程；【是否主线程完成】：是。

## S230 Page 原生计算与共享线程池方案（2026-11-29）

- 【阶段】：S230-方案核对；【阶段目标】：按 Page 为已知自有任务选择 JS Worker 或 Rust 后端；【前置依赖】：用户要求先讨论方案；【是否可并行】：源码核对可并行，方案定稿必须串行；【当前状态】：已验收；【证据】：仅设计稿静态验收。按用户纠正收敛为同一业务入口、一个固定的自有原生实现和入队前的 Worker 脚本校验；方案见 [S230 设计稿](S-native-page-tasks.md)；【覆盖进度】：100%；【超时时间】：20 分钟；【步数上限】：25；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-native-page-tasks.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 当前已静态验收设计稿，实施尚未开始。首段必须串行：确认 EXE 的运行时所有者和停机位置 → 共享池复用与停机检查 → 接通按 Page 选择的自有文件校验入口及脚本检查 → 双页和资源验收。失败修复后可重试。DLL 停机评审依赖 EXE 验收。

## S229 示例源码与资产集中到 Huaibao（2026-11-29）

- 【阶段】：S229-迁移；【前置依赖】：S225 手册迁移与 S226 示例入口；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：已迁移脚本、配置、fixture、预览页和首页重复例子，更新索引及调用路径；【覆盖进度】：100%；【超时时间】：25 分钟；【步数上限】：35；【涉及文件】：见 [文件与依赖明细](S-huaibao-example-location.md)；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S229-验收；【前置依赖】：S229-迁移；【是否可并行】：命令、文档与配置检查可并行；【当前状态】：已验收；【证据】：56/56，EXE 本地导航、Node 完整入参/资源读取、资产静态复核及发布文档定向检查通过；【覆盖进度】：100%；【超时时间】：15 分钟；【步数上限】：25；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-huaibao-example-location.md`、`doc/references/HUAIBAO_UPDATES.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：核对示例本体和引用 → 迁移单份源码与资产 → 更新调用方、相对路径及索引 → 用旧 EXE 验证示例命令（失败后修正重试）。

## S228 指纹配置复核与维护检查（2026-11-29）

- 【阶段】：S228；【前置依赖】：S227 指纹清单及开发版示例；【是否可并行】：消费点复核完成后可并行编写手册和静态检查；【当前状态】：已验收；【证据】：原生消费说明复核，23 项字面量读取、2 个漏登记反例和开发版 EXE 示例 5 项通过；【覆盖进度】：100%；【超时时间】：40 分钟；【步数上限】：55；【涉及文件】：见 [S228 验证记录](S-fingerprint-coverage.md)；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：Rust 读取点反查 -> 补字段边界及维护检查 -> 正反静态验证及本地 EXE 回归。

## S227 指纹配置手册与可运行示例（2026-11-29）

- 【阶段】：S227；【前置依赖】：S226 手册入口与现有开发版 EXE；【是否可并行】：盘点和编写必须串行，随后静态校验与运行可并行；【当前状态】：已验收；【证据】：26 个链接、6 份 JSON 输入静态核对通过，复用现有开发版 EXE 的本地示例 5 项通过，见 [S227 验证记录](S-fingerprint-configuration.md)；【覆盖进度】：100%；【超时时间】：35 分钟；【步数上限】：60；【涉及文件】：见 [S227 验证记录](S-fingerprint-configuration.md)；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：源码盘点 → 编写手册、维护规则及示例 → 静态校验和本地 EXE 展示（失败可重试）。

## S226 全套配置手册与可运行示例（2026-11-29）

- 【阶段】：S226-补齐文档；【前置依赖】：S224 接管与 S225 手册迁移；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：已补全示例索引、EXE 默认入口、配置与 trace 分册，原例由真实文件替代；【覆盖进度】：100%；【超时时间】：20 分钟；【步数上限】：35；【涉及文件】：`AGENTS.md`、`Huaibao/README.md`、`Huaibao/HUAIBAO_QUICKSTART.md`、`Huaibao/PAGE_START_OPTIONS.md`、`Huaibao/QUICK_PAGE_EXAMPLE.md`、`Huaibao/examples/README.md`、`Huaibao/examples/cli-config/index.html`、`Huaibao/examples/cli-config/document-start.js`、`Huaibao/examples/cli-config/check.js`、`scripts/huaibao-examples.mjs`、`Huaibao/MOLI_CONFIGURATION.md`、`Huaibao/HUAIBAO_CONTROLS.md`、`Huaibao/HUAIBAO_WEBIDL_DEBUG.md`、`Huaibao/examples/webidl-debug/index.html`、`Huaibao/examples/webidl-debug/probe.js`、`PLAN/ERRORS.md`、`PLAN/S-huaibao-webidl-manual.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S226-示例验收；【前置依赖】：S226-补齐文档及已有 S224 开发版 EXE；【是否可并行】：静态链接、EXE 示例和 trace 可并行；【当前状态】：已验收；【证据】：现有 EXE 页面 24/24，Node 32/32，独立 WebIDL 8/8、CLI 正反路径、240 链接及 22 配置案例核对通过；【覆盖进度】：100%；【超时时间】：15 分钟；【步数上限】：25；【涉及文件】：`doc/evidence/S226_WEBIDL_MANUAL_20261129.json`、`doc/evidence/S226_HUAIBAO_EXAMPLES_20261129.json`、`doc/evidence/S226_HUAIBAO_EXE_20261129.json`、`doc/evidence/S226_CLI_CONFIG_20261129.json`、`doc/references/HUAIBAO_UPDATES.md`、`PLAN/S-huaibao-webidl-manual.md`、`PLAN/EXECUTION_PLAN.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：核对真实入口和配置 → 补手册与示例文件 → 用开发版执行示例及 trace，失败后修正重试 → 更新规则与验收记录。

## S225 使用手册迁入 Huaibao（2026-11-28）

- 【阶段】：S225-迁移；【前置依赖】：盘点手册、示例和引用；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：16 份手册和 7 个示例完成搬迁，新增索引与路径同步；【覆盖进度】：100%；【超时时间】：25 分钟；【步数上限】：35；【涉及文件】：见 [S225 迁移明细](S-huaibao-manual-location.md)；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S225-验收；【前置依赖】：S225-迁移；【是否可并行】：链接、示例静态检查可并行；【当前状态】：已验收；【证据】：202 个手册内链接和 91 个入站链接无失效，4 个 JSON 可解析，24 个原生方法与 56 个示例静态检查通过，发布文档定向测试通过；【覆盖进度】：100%；【超时时间】：15 分钟；【步数上限】：20；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/S-huaibao-manual-location.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：盘点范围与旧链接 → 迁手册和示例 → 同步入口与脚本路径 → 校验链接与示例（失败后修正重跑）。

## S224 Huaibao WebIDL 通用注册（2026-11-28）

- 【阶段】：S224-实现；【前置依赖】：S223；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：生成器自动登记模板和默认短入口已通过既有及新增目标行为验证；【覆盖进度】：100%；【超时时间】：35 分钟；【步数上限】：55；【涉及文件】：`moli-webapi-declare/src/debug.rs`、`moli-webapi-declare/src/lib.rs`、`moli-webapi-declare/src/__private.rs`、`moli-webapi-declare-derive/src/expand/callbacks.rs`、`moli-webapi-declare-derive/src/expand/objects.rs`、`moli-webapi-declare-derive/src/expand/templates.rs`、`moli-renderer-v8/src/context_bootstrap/exposed_interfaces/template_registry.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug.rs`、`moli-renderer-v8/src/context_bootstrap/bulk_surface.rs`、`moli-renderer-v8/src/context_bootstrap/css_stylesheet_runtime/types.rs`、`moli-renderer-v8/src/context_bootstrap/svg_runtime/simple_elements.rs`、`PLAN/S-huaibao-webidl-general.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S224-验证；【前置依赖】：实现完成；【是否可并行】：构建之后可分开跑本地探针；【当前状态】：已验收；【证据】：仅开发版 EXE，quick exe exit 0，无环境变量 37/37，Chrome 158 原生形状匹配，非回环入口隔离；【覆盖进度】：100%；【超时时间】：35 分钟；【步数上限】：40；【涉及文件】：`moli-renderer-v8/tests/fixtures/huaibao-webidl-debug.js`、`doc/evidence/S224_DEV_EXE_20261128.json`、`doc/references/HUAIBAO_WEBIDL_DEBUG.md`、`doc/references/HUAIBAO_CONTROLS.md`、`doc/references/HUAIBAO_UPDATES.md`、`PLAN/S-huaibao-webidl-general.md`、`PLAN/EXECUTION_PLAN.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：统一模板元数据及恢复注册 → 建立开发版回环入口 → quick exe → 新成员、原型保持、非法 receiver、Realm 回归（失败可修正重试） → 文档证据。

## S223 Huaibao WebIDL 占位实现调试接管（2026-11-28）

- 【阶段】：S223-实现；【前置依赖】：已确认只接 getter/setter/实例方法，保留现有原生模板和品牌校验；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：回环 Window 启用、目标身份固定、品牌检查后分派、按 token 撤销已通过行为验证；【覆盖进度】：100%；【超时时间】：30 分钟；【步数上限】：48；【涉及文件】：`moli-renderer-v8/src/context_bootstrap/huaibao.rs`、`moli-renderer-v8/src/context_bootstrap/huaibao/webidl_debug.rs`、`moli-renderer-v8/src/context_bootstrap/runtime_state.rs`、`moli-renderer-v8/src/context_bootstrap/bulk_surface.rs`、`moli-renderer-v8/src/context_bootstrap/css_stylesheet_runtime/types.rs`、`moli-renderer-v8/src/context_bootstrap/svg_runtime/simple_elements.rs`、`PLAN/S-huaibao-webidl-debug.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S223-验证；【前置依赖】：S223-实现、开发版构建；【是否可并行】：源码限定和浏览器原有行为可并行，运行后对照须待 EXE；【当前状态】：已验收；【证据】：开发版 quick exe exit 0，25/25，注册前后及 Codex Chrome 158 三份原生形状一致，禁用与导航隔离已实测；【覆盖进度】：100%；【超时时间】：30 分钟；【步数上限】：48；【涉及文件】：`moli-renderer-v8/tests/fixtures/huaibao-webidl-debug.js`、`doc/references/HUAIBAO_CONTROLS.md`、`doc/references/HUAIBAO_WEBIDL_DEBUG.md`、`doc/references/HUAIBAO_UPDATES.md`、`doc/evidence/S223_DEV_EXE_20261128.json`、`PLAN/EXECUTION_PLAN.md`、`PLAN/DEBT.md`、`PLAN/S-huaibao-webidl-debug.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：确定现有占位成员与原型合同 → Realm 私有注册表及品牌校验后的分派 → quick exe（失败后修正重试） → 本地接管行为与 Codex 浏览器原生函数形状分别验收 → 更新手册和记录。

## S222 DOM 反射 setter 空命名空间写入（2026-11-28）

- 【阶段】：S222-实现；【前置依赖】：S221 已验收，核对现有反射和普通 DOM 写入的差异；【是否可并行】：必须串行，源码由主线程独占；【当前状态】：已验收；【证据】：四个文件复用原 mutation 事务，统一共享反射读取、写入和移除的空命名空间规则，范围及快照验证通过；【覆盖进度】：100%；【超时时间】：25 分钟；【步数上限】：35；【涉及文件】：`moli-renderer-v8/src/native_bridge/element/reflection.rs`、`moli-renderer-v8/src/native_bridge/element.rs`、`moli-renderer-v8/src/document_runtime/mutation_commands/attributes.rs`、`moli-dom/src/native/host/mutation/attributes.rs`、`PLAN/S-dom-reflection-setter.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S222-验证；【前置依赖】：S222-实现；【是否可并行】：旧版和 Codex 浏览器可独立采集，最终开发版断言须待 quick exe；【当前状态】：已验收；【证据】：开发版限定。quick exe exit 0，旧 EXE 7/20，新 EXE 和 Codex Chrome 20/20，八个已移植 WPT fixture 78/78，既有 DLL 哈希不变，见 S222_DEV_EXE_20261128.json；【覆盖进度】：100%；【超时时间】：30 分钟；【步数上限】：35；【涉及文件】：`moli-renderer-v8/tests/fixtures/reflected-attribute-write.js`、`doc/evidence/S222_DEV_EXE_20261128.json`、`doc/references/MOLI_IMPROVEMENTS.md`、`doc/references/UPSTREAM_SYNC.md`、`PLAN/ERRORS.md`、`PLAN/EXECUTION_PLAN.md`、`PLAN/DEBT.md`、`PLAN/S-dom-reflection-setter.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：确认属性匹配规则 → 固化原文件和旧 EXE → 复用现有属性变更事务，仅更换反射写入匹配 → quick exe → 原序 / 逆序、通知和后置行为探针（失败时修正后重试） → 更新台账。旧版与 Codex 浏览器可并行采集。

## S221 官方 Shadow DOM 与现有属性反射（2026-11-28）

- 【阶段】：S221-基线；【前置依赖】：S220 开发版验收；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：HEAD `b21b4f05`，官方 `8339eac2`，共同祖先 `b21b4f05`，2708 个提交和 5178 个净变化路径，恢复 ZIP CRC 和 EXE SHA 已检查；【覆盖进度】：100%；【超时时间】：10 分钟；【步数上限】：12；【涉及文件】：`PLAN/S-upstream-runtime-correctness.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S221-A Shadow 样式；【前置依赖】：S221-基线；【是否可并行】：与 B 并行，主线程与 C 串行；【当前状态】：已验收；【证据】：CLI 与 Codex 浏览器双 Shadow Root 移除、重接及普通文档样式移除回归通过；【覆盖进度】：100%；【超时时间】：25 分钟；【步数上限】：35；【涉及文件】：`moli-renderer-v8/src/style_engine/source/mod.rs`、`moli-renderer-v8/src/style_engine/source/style_element.rs`、`moli-renderer-v8/src/style_engine/source_scope_plan.rs`、`PLAN/S-upstream-shadow-styles.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S221-B 属性反射；【前置依赖】：S221-基线；【是否可并行】：与 A/C 并行；【当前状态】：已验收；【证据】：CLI 属性、原型、receiver 与跨 Realm 通过，4 个 WPT 移植 fixture 实际执行 37/37；【覆盖进度】：100%；【超时时间】：25 分钟；【步数上限】：40；【涉及文件】：`moli-renderer-v8/src/native_bridge/element/class_list.rs`、`moli-renderer-v8/src/native_bridge/element/class_list/methods.rs`、`moli-renderer-v8/src/native_bridge/element/class_list/properties.rs`、`moli-renderer-v8/src/native_bridge/element/class_list/tokens.rs`、`moli-renderer-v8/src/native_bridge/element/canvas.rs`、`moli-renderer-v8/src/native_bridge/element/resource_elements/urls.rs`、`moli-renderer-v8/src/native_bridge/element/html_elements/track.rs`、`PLAN/S-upstream-native-attributes.md`；【所属子代理】：agent-upstream-native-slots；【是否主线程完成】：否。
- 【阶段】：S221-C slot 分配；【前置依赖】：S221-基线与主线程完成 A 的源码核查；【是否可并行】：与 B 并行；【当前状态】：已验收；【证据】：注释、CDATA、嵌套 fallback、手动分配和 slotchange 通过 CLI 与 Codex 浏览器验证；【覆盖进度】：100%；【超时时间】：25 分钟；【步数上限】：35；【涉及文件】：`moli-dom/src/native/node/mod.rs`、`moli-dom/src/native/host/document/shadow_tree.rs`、`moli-renderer-v8/src/native_bridge/element/shadow_dom/slots.rs`、`PLAN/S-upstream-slot-assignment.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S221-验收；【前置依赖】：A/B/C；【是否可并行】：必须串行；【当前状态】：已验收；【证据】：开发版限定。quick exe exit 0，CLI 18/18，WPT 移植 fixture 37/37，Codex 浏览器 16 项一致及 2 项 loading 缺省差异，源码快照 14 文件，详见 S221_DEV_EXE_20261128.json；【覆盖进度】：100%；【超时时间】：40 分钟；【步数上限】：55；【涉及文件】：`moli-renderer-v8/tests/fixtures/upstream-native-correctness.js`、`doc/evidence/S221_DEV_EXE_20261128.json`、`doc/references/UPSTREAM_SYNC.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`PLAN/ERRORS.md`、`PLAN/DEBT.md`、`PLAN/AGENTS.md`、`PLAN/S-upstream-runtime-correctness.md`、`PLAN/EXECUTION_PLAN.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：固化工作区和旧 EXE（必先） → A/B/C 分域适配与同源旧版对照可并行 → 文件范围检查 → `build-windows.bat quick exe` → 新版定向行为验证（失败后修正并重测） → 证据与台账。内联布局状态单独阶段处理，两个必改源码文件现已超过 1500 实际行。

## S220 上游文件读取、消息端口及表单（2026-11-28）

- 【阶段】：S220；【阶段目标】：复用原生文件读取队列、优化端口交付与清理、缓存现有表单 pattern 校验；【前置依赖】：S219 已验收，S220 恢复快照及开发版基线已验收；【是否可并行】：A/B/C 独立，开发版统一构建须待实现完成；【当前状态】：已验收（开发版限定）；【证据】：quick exe 4分34秒 exit 0，12条包级回归通过，所有 CLI 定向回归通过。32 文件和应用后快照校验通过。完整 WPT 和独立浏览器仍待验证；【覆盖进度】：100%；【超时时间】：90分钟；【步数上限】：140；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/AGENTS.md`、`PLAN/S-upstream-runtime-resources.md`、`doc/references/UPSTREAM_SYNC.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`doc/evidence/S220_DEV_EXE_20261128.json`、`doc/evidence/S220_SOURCE_SCOPE_20261128.json`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S220-A Blob/FileReader；【前置依赖】：S220 快照；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：Blob 和 FileReader 14 项及空 Blob、移除 iframe、Worker FIFO 通过，WebIDL receiver 6条包级测试通过。Blob.stream 分块与主动分配失败注入未验；【覆盖进度】：100%；【超时时间】：30分钟；【步数上限】：55；【涉及文件】：`moli-renderer-v8/src/blob.rs`、`moli-renderer-v8/src/blob/read.rs`、`moli-renderer-v8/src/context_bootstrap.rs`、`moli-renderer-v8/src/context_bootstrap/file_api.rs`、`moli-renderer-v8/src/context_bootstrap/file_api/file_reader.rs`、`moli-renderer-v8/src/context_bootstrap/file_api/file_reader/task.rs`、`moli-renderer-v8/src/context_bootstrap/file_api/file_reader/state.rs`、`moli-renderer-v8/src/context_bootstrap/file_api/file_reader/read.rs`、`moli-renderer-v8/src/context_bootstrap/file_api/file_reading.rs`、`moli-renderer-v8/src/context_bootstrap/file_api/install.rs`、`moli-renderer-v8/src/context_bootstrap/shared/slots.rs`、`moli-renderer-v8/src/native_bridge/context_host/file_reading_tasks.rs`、`moli-renderer-v8/src/native_bridge/context_host/directory_reader_callbacks.rs`、`moli-renderer-v8/src/script_vm/directory_reader_callback.rs`、`moli-renderer-v8/src/page_task_queue/file_reading.rs`、`moli-renderer-v8/src/runtime/page_vm/page_file_reading.rs`、`moli-renderer-v8/src/worker/file_reading_tasks.rs`、`moli-renderer-v8/src/worker/file_reader_tasks.rs`、`moli-renderer-v8/src/worker/global_scope/state.rs`、`moli-renderer-v8/src/worker/mod.rs`、`moli-renderer-v8/src/worker/thread/mod.rs`、`moli-renderer-v8/src/worker/thread/runtime_loop.rs`、`moli-renderer-v8/src/worker/thread/bootstrap.rs`、`moli-renderer-v8/src/worker/thread/dispatch/worker_messages.rs`、`moli-renderer-v8/src/script_vm/tests/browser_api/misc/extracted/blob_file_reader.rs`、`moli-renderer-v8/tests/fixtures/blob-read-scheduling.js`、`moli-webapi-declare-derive/src/expand/callbacks.rs`、`PLAN/S-upstream-file-reading.md`；【所属子代理】：agent-upstream-streams；【是否主线程完成】：否。
- 【阶段】：S220-B MessagePort；【前置依赖】：S220 快照；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：6 项 CLI 和 6 条包级用例通过，旧版两处附件回收缺口闭合，关闭端口 transfer 身份涉及 wire 契约仍待确认；【覆盖进度】：100%；【超时时间】：30分钟；【步数上限】：50；【涉及文件】：`moli-message-port/src/lib.rs`、`moli-message-port/src/registry.rs`、`moli-renderer-v8/src/message_port_runtime.rs`、`moli-renderer-v8/src/context_bootstrap/message_ports/delivery.rs`、`moli-renderer-v8/src/context_bootstrap/message_ports/state.rs`、`moli-renderer-v8/src/context_bootstrap/message_ports/methods.rs`、`moli-renderer-v8/src/structured_clone.rs`、`moli-renderer-v8/src/script_vm/tests/browser_api/message_port_lifecycle.rs`、`PLAN/S-upstream-message-port-resources.md`；【所属子代理】：agent-upstream-native-slots；【是否主线程完成】：否。
- 【阶段】：S220-C 表单 pattern；【前置依赖】：S220 快照；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：14项 CLI 行为同源一致，重复模式交错采样每版36批，中位 59.45 → 55.80 ms；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：40；【涉及文件】：`moli-renderer-v8/src/native_bridge/element/forms/validation.rs`、`moli-renderer-v8/src/native_bridge/element/forms/validation/pattern.rs`、`moli-renderer-v8/tests/fixtures/form-pattern-cache.js`、`PLAN/S-upstream-form-pattern.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 执行路径：S219 基线和 S220 快照（已验收） -> A/B/C 并行核依赖和适配 -> 范围交集检查 -> quick exe -> 包级和本地 CLI 定向回归（失败可修正重试） -> 总验收和余项判断。

## S219 官方运行时后续适配（2026-11-28）

- 【阶段】：S219-总验收；【阶段目标】：继续实施 S217 内部优化和标准行为修复，对其他候选明确依赖、重复或破坏性边界；【前置依赖】：S218 开发版验收、新工作区快照和同源开发版基线；【是否可并行】：按精确文件边界并行，整体验收串行。
- 【当前状态】：已验收（开发版限定）；【证据】：开发版 quick exe 最终 exit 0。A–G 通过同源定向回归，包级 28 条。29 个源码路径和无暂存均复核，快照与运行证据见 S219 总记录。WPT 和独立浏览器未跑，余项继续留在 S217 台账；【覆盖进度】：100%。
- 【超时时间】：100分钟；【步数上限】：180；【涉及文件】：`PLAN/EXECUTION_PLAN.md`、`PLAN/AGENTS.md`、`PLAN/S-upstream-runtime-followup.md`、`doc/references/UPSTREAM_SYNC.md`、`doc/references/MOLI_IMPROVEMENTS.md`、`doc/evidence/S219_DEV_EXE_20261128.json`、`doc/evidence/S219_SOURCE_SCOPE_20261128.json`、`doc/evidence/S219_WORKER_EXE_20261128.json`、`PLAN/DEBT.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S219-A 布局投影与滤镜；【前置依赖】：S219 checkpoint；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：两个 layout 定向 case exit 0，几何与 PNG 跨版本一致，布局交错 6 组，090d32171 待 legacy clip 能力；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：45；【涉及文件】：`moli-layout/src/projection.rs`、`moli-layout/src/stacking.rs`、`moli-layout/src/paint/filters.rs`、`moli-layout/src/paint/mod.rs`、`moli-layout/tests/projection_optimizations.rs`、`PLAN/S-upstream-layout-followup.md`；【所属子代理】：agent-upstream-layout；【是否主线程完成】：否。
- 【阶段】：S219-B Worker 生命周期；【前置依赖】：S219 checkpoint；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：最终开发版四组 Worker 回归 exit 0，HTTP 404 后可重试、JSON 先解析、在途兄弟模块去重、终止窗口无迟到错误；【覆盖进度】：100%；【超时时间】：30分钟；【步数上限】：55；【涉及文件】：`moli-renderer-v8/src/worker/module_runtime/bootstrap.rs`、`moli-renderer-v8/src/worker/module_runtime/dynamic_import.rs`、`moli-renderer-v8/src/worker/module_runtime/module_graph.rs`、`moli-renderer-v8/src/worker/module_runtime/v8_modules.rs`、`moli-renderer-v8/src/worker/thread/bootstrap.rs`、`moli-renderer-v8/src/worker/thread/dispatch/event_core.rs`、`moli-renderer-v8/src/worker/thread/dispatch/worker_messages.rs`、`moli-renderer-v8/src/worker/thread/module_loading.rs`、`moli-renderer-v8/src/worker/thread/runtime_loop.rs`、`moli-renderer-v8/src/worker/thread/runtime_execution.rs`、`moli-renderer-v8/src/worker/thread/tests/modules/source_phase.rs`、`moli-renderer-v8/src/worker/thread/tests/modules/response_mime.rs`、`PLAN/S-upstream-worker-followup.md`；【所属子代理】：agent-upstream-native-slots；【是否主线程完成】：否。
- 【阶段】：S219-C DOM registry；【前置依赖】：S219 checkpoint，S218-E 保留两阶段提交；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：开发版 DOM registry 与旧样本同输出，两条 subtree 加一条 document 测试通过；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：45；【涉及文件】：`moli-dom/src/native/host.rs`、`moli-dom/src/native/host/subtree.rs`、`moli-dom/src/native/host/document/shadow_tree.rs`、`moli-dom/src/native/host/document/tests.rs`、`moli-renderer-v8/src/custom_elements/registry_retarget.rs`、`moli-renderer-v8/src/custom_elements/traversal.rs`、`moli-renderer-v8/src/custom_elements/attribute_lifecycle.rs`、`PLAN/S-upstream-dom-followup.md`；【所属子代理】：agent-upstream-shadow-events；【是否主线程完成】：否。
- 【阶段】：S219-D XMLSerializer；【前置依赖】：S219 checkpoint；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：开发版 XML 三组结果相同，7 批序列化中位 92.3 → 23.4 ms；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：35；【涉及文件】：`moli-renderer-v8/src/xml_serializer.rs`、`PLAN/S-upstream-xml-followup.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S219-E 字体数据共享；【前置依赖】：S219 checkpoint、S218-G WOFF1 校验；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：布局字体 23 条通过，含原缓冲区地址复用。CLI 有效 TTF/WOFF1 注册，坏 WOFF 拒绝；【覆盖进度】：100%；【超时时间】：20分钟；【步数上限】：25；【涉及文件】：`moli-layout/src/text.rs`、`PLAN/S-upstream-font-sharing.md`；【所属子代理】：主线程；【是否主线程完成】：是。
- 【阶段】：S219-F 可转移流反序列化反馈；【前置依赖】：S218-C、S219 checkpoint 和空闲子代理槽；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：开发版双向流均收对端 DataCloneError，原 sink/source 只结算一次。内部 owner 计数未跑；【覆盖进度】：100%；【超时时间】：20分钟；【步数上限】：35；【涉及文件】：`moli-renderer-v8/src/context_bootstrap/streams/transferable/receiver.rs`、`moli-renderer-v8/src/context_bootstrap/streams/transferable/writable.rs`、`moli-renderer-v8/src/script_vm/tests/browser_api/transferable_streams.rs`、`moli-renderer-v8/src/script_vm/tests/browser_api/transferable_streams/deserialization_feedback.rs`、`PLAN/S-upstream-stream-feedback.md`；【所属子代理】：agent-upstream-streams；【是否主线程完成】：否。
- 执行路径：S218 验收 -> S219 快照及同源基线（已完成，失败可重试） -> 各域按调用方及补丁依赖并行、同模块串行 -> 主线程审核 diff 并构建 `quick exe` -> 开发版定向探针和同源性能对比 -> 记录未闭合的后续候选。
- 【阶段】：S219-G Fetch 手动重定向；【前置依赖】：S219 checkpoint，普通与预检调用方审查；【是否可并行】：可并行；【当前状态】：已验收（开发版限定）；【证据】：本地真实预检的五分支探针 exit 0，CORS 仍前置、手动非法和缺 Location 返回 opaqueredirect；【覆盖进度】：100%；【超时时间】：25分钟；【步数上限】：35；【涉及文件】：`moli-fetch/src/blocking/cache.rs`、`moli-renderer-v8/src/network_host/async_fetch.rs`、`moli-renderer-v8/src/network_host/async_fetch/tests.rs`、`PLAN/S-upstream-redirect-followup.md`；【所属子代理】：主线程；【是否主线程完成】：是。





