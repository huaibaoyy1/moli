# 执行计划历史记录

原始阶段内容完整保留；当前阶段入口见 [执行计划](EXECUTION_PLAN.md)。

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

