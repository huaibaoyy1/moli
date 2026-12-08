# 开发版 DLL 性能诊断

返回[接口总手册](HUAIBAO_CONTROLS.md)。本分册的入口只存在于开发版 Node 包和开发版 Core DLL，不安装到页面 `window`、`huaibao` 或原型上，不依赖 CDP。正式 release 通过编译期边界删除实现，发布版 Node 包同时删除对应入口和类型。

## CPU 采样

入口是 `browser.huaibao.diagnostics.cpu.start()` 和 `stop()`。两者无参数、均返回 Promise；必须先 await start，再运行任务，最后在 finally 中 stop。进程内同一份 Core 库共享一次采样，包含其他 Browser 的已注册 V8 isolate，也包含开始后新注册的 isolate；不是单 Page 过滤器。

```text
createBrowser [依赖开发DLL]
 -> cpu.start [依赖Browser，等待既有owner开始采样]
 -> 业务操作 [依赖start成功；多个Browser/Page可并行]
 -> cpu.stop [依赖业务结束；等待owner停止并序列化]
 -> 导出普通JSON [依赖stop成功；不再持有原生采样句柄]
 -> Page.close -> Browser.close [依赖stop完成]
```

可以额外创建一个不含Page的控制Browser，用其start/stop包住整个池批次，无需修改各Page内部代码。它与池中Browser必须加载同一份开发Core库。

标准用法及本地可执行示例：从仓库根目录运行 `node Huaibao/examples/diagnostics/cpu.mjs`，依赖已构建的 `target/quick-dev/huaibao.dll` 和 `bindings/node/build/huaibao.node`。先用 `build-node-windows.bat quick D:\node-22.20.0` 构建。示例不访问外站，输出采样文件路径、isolate份数及dataLoss；可传第一个参数指定输出JSON路径。默认写入 `.codex_artifacts/<当前时间>/data/cpu-profile.json`，采样文件由调用者保管或用仓库清理脚本移除。

```js
const browser = await createBrowser({ libraryPath: "D:/moli/target/quick-dev/huaibao.dll" });
let recording = false;
try {
  await browser.huaibao.diagnostics.cpu.start();
  recording = true;
  // 在这里执行需要分析的业务，多个Page也可以并行。
  const result = await browser.huaibao.diagnostics.cpu.stop();
  recording = false;
  await writeFile("cpu-profile.json", JSON.stringify(result));
} finally {
  try { if (recording) await browser.huaibao.diagnostics.cpu.stop(); }
  finally { await browser.close(); }
}
```

上面代码假设已从 `bindings/node/index.js` 导入 `createBrowser`，从 `node:fs/promises` 导入 `writeFile`；完整初始化、任务和清理见[可执行示例](examples/diagnostics/cpu.mjs)。

### 参数、结果和边界

两方法不消费多余的JS实参，不接受预算配置；传null也不表示关闭。原生ABI请求只允许op字段。

start 返回 `{ started: true }`；已经在采样时再次 start 会拒绝，不会暗中重启或覆盖已有样本。未开启时 stop 会拒绝；成功 stop 会消费本轮数据，后续 start 是新一轮，不补发历史。

stop 返回对象：

| 字段 | 类型 | 含义 |
| --- | --- | --- |
| profiles | 数组 | 当前采样会话的各 isolate 结果；没有注册过isolate时可为空 |
| profiles[].isolateId | number | 当前Core库内的isolate注册代次编号，不是Page编号或OS线程号 |
| profiles[].samples | number | V8记录的样本数 |
| profiles[].profile | 对象 | V8原生CPU profile JSON，包含nodes/startTime/endTime/samples/timeDeltas；节点包含函数名、脚本URL和行列，不包含函数实参、Cookie或响应正文 |
| dataLoss | boolean | 触及预算、采样失败或owner退役异常等导致数据不完整；true时不能当完整分布 |

profile内层字段：

| 字段 | 类型与含义 |
| --- | --- |
| nodes | 节点数组；每项id为number、hitCount为自身命中次数 |
| nodes[].callFrame | functionName/url为字符串；scriptId为isolate内数字编号，不是CDP会话的字符串ID；lineNumber/columnNumber从0开始，-1表示没有源码位置 |
| nodes[].children | 可省略的子节点ID数组，叶子节点可无此字段 |
| nodes[].positionTicks | 可省略的行采样数组，每项为{line:number,ticks:number}，由V8原样提供 |
| startTime/endTime | V8真实单调采样时基的微秒值，不是Date.now的epoch毫秒 |
| samples | 每个样本对应的nodes[].id，number数组 |
| timeDeltas | 与samples等长的number数组，逐样本真实时间间隔，单位微秒；不是该函数消耗的线程CPU时间 |

CPU profile使用V8真实采样时基，不是Page逻辑时钟，advance不会让CPU计算凭空完成。采样请求间隔为100微秒，实际精度由V8与系统调度决定，不能当成100微秒精确计时。内置预算：累计最多256个注册代次、每isolate最多100000样本/4MiB输出、整轮输出最多16MiB；超限通过dataLoss报告，不截断或跳过页面业务任务。长流程宜只采集关注的短窗口。

默认不采样、不开文件、不启动采样线程。开启会增加CPU和内存开销，stop/文档退役时序列化也有成本；应另跑关闭采样的基线，不能把开启采样后的耗时当正常性能。CPU profile的活动采样权重不是进程/线程CPU时间；后台编译、后台GC、Rust、Rayon和网络运行时的完整开销还需系统线程采样及匹配PDB，不能用JS占比排除原生开销。

iframe与主文档共享isolate时包含在同一份profile；独立JS Worker注册到同一平台时单独返回。原生fileChecksum后端没有JS isolate，不能靠这份profile量化其Rayon线程CPU。WebIDL trace是另一种开发诊断，和本方法没有启用依赖。

start等待既有owner启动，stop等待其停止，分别有20秒真实超时。长同步JS占住owner可能延迟完成；建议在任务前开启。操作在专用诊断线程串行化，不持Page可变状态或在Node线程直接操作V8。不要并发调用start/stop来表达执行顺序，应逐个await；CDP Tracing的V8 CPU类别与本接口共享协调器，重复开始会拒绝；不支持叠加使用其他CDP Profiler会话，未验收这种组合。

导航、reset或Page关闭会停止其旧isolate的采样并收集已取得的结果，不会结束整个进程会话；新isolate继续加入。关闭某个Browser也不是全局stop，必须显式停止采样；可从同库内另一个仍打开的Browser停止。Browser关闭后的宿主方法沿用已有closed拒绝行为。样本JSON在stop之后由宿主独立持有。

### 原生宿主与正式版

其他语言可用开发DLL的ABI2 `moli_engine_submit` 提交 `{"op":"diagnosticCpuStart"}` / `{"op":"diagnosticCpuStop"}`；只允许op字段，额外字段报错。返回沿用ABI2状态与JSON完成回调，buffer只能释放一次。Node包装只负责这两条请求与结果交付，核心采样在Rust/V8。

正式release没有这两个原生命令、采样模块或运行时环境开关；release Node包没有 `browser.huaibao` 诊断属性和CpuProfileResult类型。用开发包装加载release DLL时，包装属性可能仍存在，但调用必须由Core拒绝，不能据属性存在认定DLL支持。请使用匹配的SDK和DLL。

本接口只诊断开发DLL。开发版优化等级与正式版不一定相同，比例和耗时不能直接套用到正式版；分析正式版需专用、明确标记的优化诊断构建，不能把临时构建当正式交付产物。
