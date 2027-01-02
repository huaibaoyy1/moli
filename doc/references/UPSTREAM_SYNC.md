# 官方上游同步手册

本文件是Moli二开与官方`lexmount/moli`同步的长期入口。它记录如何建立可恢复基线、筛选适合本项目的修复、迁移内部实现并留下可复核证据。它不替代[Moli当前使用手册](../../Huaibao/MOLI_CONFIGURATION.md)、[Moli更新记录](MOLI_IMPROVEMENTS.md)或`PLAN/`阶段文档。

## 当前快照

| 字段 | 当前值 | 说明 |
| --- | --- | --- |
| 官方仓库 | `https://github.com/lexmount/moli` | 只读比较来源；本地`origin`仍是二开仓库 |
| 当前共同基点 | 官方`v1.1.15`之后的本地`b21b4f05` | 以Git SHA为准，不以Cargo版本号为准 |
| 已调查目标 | 官方`v1.1.19` / `bd0ddc3f` | 相对当前基点435个提交 |
| 最近调查 | 2026-10-27 / S181 | 完整差集1553路径，本地重叠353路径 |
| 当前接入状态 | S183-S196已完成可安全迁移实现并完成S197限定统一验收；网络Bytes/timing、部分取消/redirect及若干跨crate layout候选明确DEFER | 证据见`doc/evidence/UPSTREAM_UNIFIED_VALIDATION_20261028.json`和`doc/reports/UPSTREAM_UNIFIED_VALIDATION_20261028.md` |
| 当前本地集成点 | 尚未创建本地集成commit；当前工作区有723个tracked/staged变更和383个未跟踪项，不能把本轮改动与既有二开安全混合提交 | 工作区快照状态见`doc/evidence/UPSTREAM_SYNC_WORKTREE_20261028.json`；固化checkpoint后再填写commit |

本表每次实际同步后更新。若目标从发布tag改为官方`main`，必须新建一条调查记录，不能覆盖旧目标。

## 2026-11-28 新增调查（S216）

| 对照目标 | 固定 SHA | 相对上一个目标 | 状态 |
| --- | --- | --- | --- |
| 正式 `v1.1.28` | `95948200df1bfa269c2f60a7c570bef1b8b247ab` | 相对 `v1.1.19` 新增 2157 个提交、4729 个净变化路径 | 已盘点，待按逻辑批次接入 |
| 官方 `main` | `857a5c3e6b780528e4404dbdca285b017b28462b` | 相对 `v1.1.28` 新增 103 个提交、387 个净变化路径 | 已盘点，保留独立候选 |

共同祖先和二开 `origin/main` 仍为 `b21b4f05`。上轮的工作区迁移依然无集成 commit。最新工作区计数、逐版本概要、可新增能力、首批修复、依赖和未验证边界见 [2026-11-28 盘点](../reports/UPSTREAM_SYNC_20261128.md) 与 [PLAN S216](../../PLAN/S-upstream-update-audit.md)。本轮验收范围为静态盘点。

后续接入以用户在 S217 收紧的范围为准，聚焦当前工具链的运行时优化。CDP、导出及新增功能已从实施候选中排除。按域清单、拟接入顺序以及 2,260 条完整 Git 提交索引见 [S217 运行时优化详细盘点](../reports/UPSTREAM_RUNTIME_AUDIT_20261128.md)。

S218 已移植并完成 S217 首批 10 组改动的开发版限定验收。正式 tag 内候选分域移植，`main` 只回移独立的 Shadow DOM 事件修复。已保留预改动与应用后源码快照，留在当前工作区。`build-windows.bat quick exe` 成功，Codex 浏览器和同源性能仍待验。 [S218 阶段记录](../../PLAN/S-upstream-runtime-implementation.md)

S219 已对布局投影与颜色滤镜、Worker 模块图、DOM registry、XMLSerializer、字体缓冲区、流闭合反馈和 Fetch 手动重定向完成开发版限定验收。源码通过快照隔离保留在本地工作区。`090d32171` 等需要新增能力或跨域依赖的补丁，以及其余 S217 候选继续留在台账。 [S219 阶段记录](../../PLAN/S-upstream-runtime-followup.md)

S220 完成文件读取、MessagePort 单锁轮询和附件回收、表单 `pattern` 的开发版限定验收。文件读取用本地原生任务队列适配，关闭端口转移身份和 Blob.stream 分块留待后续。源码存入当前工作区和可恢复快照。 [S220 阶段记录](../../PLAN/S-upstream-runtime-resources.md)

### S220 后续差异复核（2026-11-28）

远端正式版仍是 `v1.1.28`。官方 `main` 从 S216 的 `857a5c3e` 前进到 `8339eac2d8ef183fe30d8a5c48238e16a2d058bc`，无分叉，新增 13 个提交、38 个净变化路径，相对正式版累计 116 个提交。本地 `HEAD` 仍是 `b21b4f05`。证据命令为 `git ls-remote --symref https://github.com/lexmount/moli.git HEAD refs/heads/main 'refs/tags/v1.1.*'`、`git rev-list --left-right --count 857a5c3e...8339eac2`、`git log --format='%h %s' 857a5c3e..8339eac2` 和 `git diff --name-only 857a5c3e..8339eac2`。本次仅做静态复核。

| 范围 | 上游提交 | 本地下一步 |
| --- | --- | --- |
| Shadow DOM | `c3b291d7d`、`f9387b0ba` | 本地 slot fallback 仍遍历所有子节点，且命名与手动分配使用不同节点类型检查。优先统一分配、反查和展开前的过滤。另用双 Shadow Root 复现 `<style>` 移除后旧作用域的失效，再适配本地样式事件链。 |
| HTML 内容属性反射 | `e090d29b1`、`d08c8694c`、`7fc4c540a`、`8339eac2d` | 成组核对 DOMTokenList、Canvas 尺寸和 Offscreen 初始化、img/iframe loading、track kind。只调整存在差异的调用方，保留通用 `getAttribute` 行为、默认值及本地 Canvas 后端。 |
| 焦点选择器和 CSSOM | `dde97222b`、`3f03a0c12`、`1e75af7ff` | 核现有 dialog/popover 的 top-layer 先后顺序及 `:focus-within` 失效。`CSSCounterStyleRule` 先核本地已有属性、无效值和 detached / live 行为，再判断单独迁移。 |
| 辅助维护 | `e96b8a67a`、`1f7a377bf`、`0ee38da78` | UTF-16 scope 签名调整等实际调用需要时再做。后两条仅补继承字典和子 Realm JSON 模块回归。 |
| 范围外 | `2e9a7762b` | 全部落在 CDP 协议导航层，本轮排除。 |

按 [S217 候选表](../reports/UPSTREAM_RUNTIME_AUDIT_20261128.md) 的组统计，10 组 A 已完成开发版限定验收。24 组 B 中，4 组已验收、6 组部分接入、14 组仍待核对和接入。部分接入的余项分别是内联布局 owner 分配、依赖 legacy `clip: rect()` 的裁剪链、字体增量注册和 CSS 源共享、Blob.stream 分块/背压、MessagePort 关闭端口转移身份及独立的发送源 Window 生命周期、Fetch 响应与 abort 竞态及传输 timing。7 组 C 按原依赖与合同边界延期。新 `main` 的 13 个提交独立计数。

建议顺序为现有 Web API 正确性小批次 → 内联格式化状态、表格准备和字体注册分别移植并实测 → 核 OnDemand 滚动快照与样式失效依赖 → 按 XHR 完成、Fetch 缓存、Body/abort/timing、Cookie、Service Worker 逐组推进。沿用开发版 `build-windows.bat quick exe`，后续以对应行为回归和同源性能样本验收。本文复核未改运行时代码或运行构建、WPT 和浏览器对照。

S221 已对 `c3b291d7d`、`f9387b0ba` 和四条内容属性反射补丁完成开发版限定验收。源码留在工作区和恢复快照，本地集成 commit 尚未创建。18 项 CLI、四个已移植 WPT fixture 37 条断言均通过。Codex Chrome 158 独立记录 16 项一致，img/iframe `loading` 缺省值与本地保留行为不同。内联布局 `b0c702db0` 先拆分两个超限文件，顶层焦点、CSSCounterStyleRule 及其它待办继续按本节跟进。 [S221 阶段记录](../../PLAN/S-upstream-runtime-correctness.md) · [验收证据](../evidence/S221_DEV_EXE_20261128.json)

S222 完成本地反射写入修复。共同祖先和官方 `8339eac2` 的 Canvas setter 仍走限定名匹配，`d08c8694c` 修的是读取。已核上游 `4b3c62637`、`3b8ab487f` 的局部命名空间写入方式，本地用共享反射入口覆盖同类写入与读取，并保留已有变更事务。官方状态为静态查证。开发版和 Codex Chrome 同源 20/20，八个本地 WPT 移植 fixture 78/78。 [S222 阶段记录](../../PLAN/S-dom-reflection-setter.md) · [验收证据](../evidence/S222_DEV_EXE_20261128.json)

## 2026-12-06 新增盘点（S310）

| 对照区间 | 固定目标 | 新增提交 | 净变化路径 |
| --- | --- | ---: | ---: |
| 上轮 `8339eac2` → `v1.1.29` | `31f6a0a2` | 243 | 928 |
| `v1.1.29` → `v1.1.30` | `683a6faa` | 144 | 683 |
| `v1.1.30` → 官方 `main` | `bdc114a0` | 205 | 648 |

累计 592 个提交、1,723 条净变化路径，355 条与当前二开变更路径重合。本轮为只读盘点。已在当前开发 DLL 用回环夹具复现 slot 与 inline style 的命名空间差异和 Worker MessagePort 微任务时序差异；OPFS、旧 XHR 完成和布局候选的核查边界见 [详细报告](../reports/UPSTREAM_SYNC_20261206.md)。本地集成点和上次实际移植批次仍以 S221/S222 为准。 [完整索引](../evidence/UPSTREAM_INDEX_20261206.jsonl) · [证据](../evidence/UPSTREAM_SYNC_20261206.json)

### S311 首批已移植（2026-12-06）

在 12 月 6 日盘点后，选取并本地适配 `8325f3fd6`、`2cc6a762d`、`572c8e802` 及端口任务的三个后续修复 `641644647`、`c5a50aa87`、`ee81fbf3d`。Shadow DOM 槽和 CSSOM 内联样式按空命名空间读写。Worker 每条消息独立交付并跑 checkpoint，过期唤醒按端口附件及入队边界丢弃，延迟启动保持顺序，复用本地 Window 仲裁和关闭积压语义。

最终 `build-windows.bat quick exe` 成功。首批 15 项、上轮功能 18 项、MessagePort 的 11 个 WPT/ported 页面内 33 项和端口 registry 的 7 项单元测试均通过。另有既有 CSSStyleProperties 七项失败，在未改动 DLL 与新 EXE 结果一致；Codex 浏览器对照遇 URL 策略阻塞。只做开发 EXE 的定向验证，源码仍在二开工作区并已保存独立基线与应用后文件快照。 [阶段记录](../../PLAN/S-upstream-first-runtime-20261206.md) · [测试证据](../evidence/S311_UPSTREAM_FIRST_RUNTIME_20261206.json)

## 2026-12-16 新增盘点（S372）

| 对照区间 | 固定目标 | 新增提交 | 净变化路径 |
| --- | --- | ---: | ---: |
| 上轮 `bdc114a0` → `v1.1.31` | `0c8e2237` | 111 | 490 |
| `v1.1.31` → `v1.1.32` | `c2d9196d` | 425 | 1,462 |
| `v1.1.32` → 官方 `main` | `23132df7` | 288 | 634 |

累计 824 个提交、2,009 条净变化路径，线性推进；共同祖先仍为 `b21b4f05`，本地 HEAD `78cf8e2d07`、工作区干净。本轮只读：逐条阅读全部提交并用现有 SDK 探针确认，本地存在 5 处页面可检测的差异（可信点击后 `navigator.userActivation` 恒为 false、无定时器嵌套限制、`CanvasRenderingContext2D` 可构造、`element.style` 与 Worker 全局带大量自有属性、鼠标偏移取整），上游均有对应修复。候选分 A 一致性、B CPU 并发、C 内存网络、D 小修复四组，等用户逐项决定；SVG 重写、存储迁 SQLite、molio/CDP、performance 时钟、TLS/DoH 不建议引入。上游未改内存压力维护，S371 不冲突。见 [S372 详细报告](../reports/UPSTREAM_SYNC_20261216.md) 与 [全量索引](../reports/UPSTREAM_SYNC_20261216_INDEX.md)。

## 为什么需要本地提交

“提交”在本手册中指本地可恢复的Git checkpoint，不代表发布、推送或部署。没有它也可以做只读调查，但不能可靠进行实际同步，原因是：

1. `git diff`无法稳定区分本次同步改动和之前未完成的二开；
2. 三方合并没有不可变的本地父提交，冲突和回滚边界不清楚；
3. 无法准确记录“官方补丁已迁移到哪个本地状态”；
4. 发生错误时只能依赖临时patch、stash或工作区备份，恢复成本和遗漏风险更高。

因此，实际同步前应先创建本地checkpoint，例如`sync/baseline-YYYYMMDD`提交或等价完整patch。不能把包含密钥、运行数据、产物的工作区整体提交；先清点并排除这些内容。若暂时不能提交，必须保存完整patch和工作区状态清单，并将同步阶段标为“阻塞”，不得假定已经建立可靠基线。

## 同步分类

| 分类 | 接入条件 | 例子 |
| --- | --- | --- |
| `PORT-STUB-IMPLEMENTATION` | 本地已有原型方法/绑定位置，但函数体为空、占位或TODO；只补实现，不动绑定表面 | 用官方函数体补齐本地空callback、补必要native状态 |
| `PORT-INTERNAL` | 不改变公开属性、原型、错误合同，只改善生命周期、资源或执行成本 | resolver root释放、child surface回收、请求体共享 |
| `PORT-CORRECTNESS` | 标准行为修复，且已确认不破坏本地Huaibao、指纹、owner和Realm合同 | Cookie日期、Blob边界、Worker上传body |
| `DEFER` | 需要大依赖升级、完整调用链、真实站点、release或性能证据 | Stylo/Taffy大升级、完整transport替换 |
| `REJECT-LOCAL-CONTRACT` | 会改变我们明确保留的本地合同 | 原型顺序、属性归属、非法receiver、错误文本、Huaibao公开入口 |

官方commit标题只是候选线索，不是接入授权。一个提交若同时包含多个分类，必须拆成逻辑批次，或整体标记为`DEFER`。对已有空函数，`PORT-STUB-IMPLEMENTATION`优先于`REJECT-LOCAL-CONTRACT`：实现可以跟，绑定表面不能跟。

## 原型方法和绑定落点

官方把方法放在某个prototype上，不代表我们必须照搬它的安装器、顺序或描述符；同样，也不代表这个方法的内部修复应该被全部跳过。同步时先按下面的路径判断：

```text
官方原型方法变更
  -> 是已有本地方法的实现/生命周期修复？
       -> 是：定位声明/元数据 -> 原型安装器 -> native callback/bridge -> 内部状态 -> 测试
       -> 否：是本次明确要增加的标准公开方法？
              -> 是：按公开API变更接入并同步手册/示例/更新记录/回归
              -> 否：标记DEFER，不因追版本自动新增
  -> 两条路径都必须复核本地表面合同和跨Realm行为
```

“已有方法的实现修复”允许迁移，例如请求取消、缓存回收、body释放、解析或算法优化；其中本地已有但为空、占位或TODO的原型方法，直接按`PORT-STUB-IMPLEMENTATION`补齐函数体或native callback。迁移目标是本地对应的实现文件，即使本地已经拆成`declarations.rs`、`accessors.rs`、`install.rs`或其他模块。不能用整文件覆盖解决路径不同。

补空函数时按这条边界执行：先用WebIDL名称、绑定元数据和callback引用找到本地现有位置；再移植官方实现需要的内部状态和调用链；最后保留原有安装顺序、描述符、原型归属、非法receiver检查、错误类型/文本和返回值包装。如果官方实现依赖本地不存在的基础能力，只补完成该方法所需的最小内部能力；如果必须新增或改变公开绑定，改标`DEFER`，另立公开API变更批次。

“新增公开方法”必须单独记录本地落点、标准位置、是否属于`huaibao`扩展、构建feature、调用方、示例和能力边界。标准API仍放规范规定的位置；非标准公开方法仍只能放`huaibao`。没有明确需求或完整验收条件时标记`DEFER`。

无论是哪一类，以下内容属于本地合同，默认保留：原型顺序、属性描述符、方法归属、构造/不可构造语义、合法与非法receiver、错误类型和错误文本、返回值类型、Realm/owner/线程归属。若官方内部实现需要这些表面变化才能工作，必须拆开提交并把表面部分标记为`REJECT-LOCAL-CONTRACT`，不能隐式带入。

### 生成器与callback的非法receiver边界

WebIDL声明明确带有`receiver`元数据时，生成器会在callback前完成receiver/品牌校验；callback只处理参数、内部状态和目标操作，不再重复抛同一非法调用错误。声明没有`receiver`时，callback必须复用现有`implements_interface`或等价品牌检查，并保持当前错误类型/文本。`node_runtime_and_handle_from_object_or_detached`、参数转换、内部槽读取属于后续实现步骤，不能把它们误报成第二次非法receiver检查。迁移官方代码时，先确认本地声明是否带`receiver`，再决定保留哪一个检查。

## 标准流程

```text
S0 固化基线
   -> S1 只读获取官方tag/commit并记录共同祖先
      -> S2 计算提交/路径差集，按四类筛选
         -> S3 核候选提交的依赖闭包和本地调用方
            -> S4 只迁移一个逻辑批次
               -> S5 定向构建/回归/行为与性能证据
                  -> S6 写入集成commit、更新本手册和PLAN
```

- `S0`必须先于任何源码改动；失败时停在“阻塞”。
- `S1`和`S2`可以只读重试；不得修改主工作区。
- `S3`必须先于`S4`；不能因为补丁很小就跳过依赖核对。
- `S4`、`S5`、`S6`必须串行；测试失败只回退当前批次，不把失败补丁留在工作区继续叠加。
- 子代理阶段只做实现、范围内静态检查和必要的最小`cargo check`；不要在每个子域重复启动renderer全库`cargo test`或浏览器/Moli验收。主线程等待文件并集完成后，统一运行quick/check、定向harness、Codex浏览器oracle和最终验收。
- 默认先检查源码能否编译；运行时探针、完整测试和浏览器对照属于主线程按阶段门槛决定的后置步骤。若测试目标会重编整个renderer、占用大量内存或被工作区基线错误阻塞，子代理应停止并记录命令/错误，不把未执行断言写成通过。

每次同步记录以下字段：

```text
日期 / 阶段：
本地基线commit：
官方仓库与目标tag/commit：
共同祖先：
官方提交数 / 路径差集：
本批分类：PORT-STUB-IMPLEMENTATION | PORT-INTERNAL | PORT-CORRECTNESS | DEFER | REJECT-LOCAL-CONTRACT
实际改动文件：
本地集成commit：
构建命令与exit code：
定向回归与原始证据路径：
Codex浏览器证据：不适用 | 已验收 | 阻塞
原型方法状态：不涉及 | 已有空函数填充 | 既有方法实现更新 | 新增标准方法 | DEFER
本地落点：声明/元数据、安装器、callback/bridge、内部状态、测试、文档
未验证项和恢复条件：
```

## 2026-12-17 第一批移植（S373）

按 S372 报告接入 A1（最小版）、A2、A3、B1，未编译。分类如下：

| 项 | 官方提交 | 分类 | 本地落点与差异 |
| --- | --- | --- | --- |
| A1 user activation | `66f05cde89`、`19bafcc899` | PORT-CORRECTNESS（部分） | 状态放在 `JsContextHost`，写入点是三个原生输入派发入口；getter 拆成两个 callback，声明、描述符、receiver 错误不变。未接官方的按 Window 记录、frame 传播与门控 API 消费。 |
| A2 定时器嵌套与节拍 | `f9cef34b27`、`a681343163`、`36102da772` | PORT-CORRECTNESS | `html_timer.rs` 同官方；期限改用本地页面逻辑时钟并接入 `moli-time` 双域调度（官方用 `Instant::now()`）；Worker 侧接在本地 `worker/thread/timers.rs` 与 `WorkerIsolateTimerQueues::finish`。 |
| A3 上下文构造器 | `1e3a5f0e86` | PORT-CORRECTNESS | registry 改为 `ConstructorKind::Illegal`，工厂对象改由 `canvas/objects.rs::build_branded_object` 创建；错误文本保持本地 `Illegal constructor`。 |
| B1 fetch 队列公平 | `eddaf627ad`、`e9178fef09` 的思路 | PORT-INTERNAL | 官方改的是 curl 运行时；本地 wreq 的 `drain_commands`/`drain_wreq_completions` 每轮各限 64 个。 |


## 2026-12-17 小优化批次（S374）

| 项 | 官方提交 | 分类 | 本地落点与差异 |
| --- | --- | --- | --- |
| B2 receiver 免哈希 | `a6e0fb0c8e` | PORT-INTERNAL | 原样套用 `moli-webapi-declare/src/brand.rs` 及上游单测 |
| B3 集合 length | `3cb1ffea5c` | 拒绝（本地无对应收益） | 本地生成器不默认校验 receiver，callback 是唯一的品牌检查，照搬会丢校验 |
| C1 缓存命中减拷贝 | `51bc69048d` | PORT-INTERNAL | `request_client.rs` 用 `into_parts` 移入正文；本地返回错误而非 `expect` |
| C6 缓存读块 64KiB | `0bb1411f6d` | PORT-INTERNAL（部分） | 本地是独立线程加无界 channel，只接读块大小；共享 worker 和有界队列未接，见 DEBT |

## 2026-12-17 未接提交第一批（S378）

S377 盘点出 `b21b4f05..bdc114a0` 中 Codex 从未接入的提交，用户按反检测用途选定第一批。

| 项 | 官方提交 | 本地落点与差异 |
| --- | --- | --- |
| 方法 length | `63473feb30` | 按上游 `23132df7` 的最终数值，对比整个 renderer 的声明，同类修正 23 处；`Element.animate` 不跟上游 |
| Streams 内部拒绝 | `8b08758bd1` | 另在 Window/Worker 宿主派发前过滤 `has_handler()`，修上游照搬会出现的误派发 |
| onerror 返回值 | `e577ded2d9` | 原样 |
| 描述符 null 原型 | `d9928760ed` | 原样套用（含 `moli-webapi-declare/tests`） |
| iframe/弹窗初始文档 | `815554cedf`、`06aae76199` | `popups/renderer_owned.rs` 按上游至今保留 doctype |
| Worker Fetch Metadata | `59b0aa9754` | 本地 `blocking/mod.rs` 结构不同，按语义迁移；`network/policy.rs` 把 Worker/SharedWorker 映射为 Script |
| WorkerNavigator | `d8073b72a2` | 只删声明，后端数据下标不动 |
| statusText | `cfc97efe51` | 只接 H2/H3 空串；HTTP/1 自定义 reason 和缓存持久化记入 DEBT |
| 动画扫描 | `458f3c9951` | 原样套用（含测试） |
| 布局深度 | `87f875c8f7`、`3897c904bd` | 改为截断子树，上限 256，保持 8 MiB 栈；SVG 解码深度部分未接 |
| iframe 泄漏 | `3239d00706`、`622beac089` | 本地拆分到 `window/proxy_state.rs` 与 `document.rs` |
| XHR 流式失败 | `645af59622` | 两处失败路径都改为先校验当前请求 |
| location.hash | `536fa76aee`→`7d13c04262` | 不接：本地停在引入回归之前 |

## 2026-12-17 审查修复（S376）

S375 审查（`doc/reports/UPSTREAM_PORT_REVIEW_20261217.md`，仅本地）发现 Codex 此前的移植有接错或只接一半的情况，第 1–6 项修复如下：

| 项 | 官方提交 | 本地落点与差异 |
| --- | --- | --- |
| Blob/File 构造 | `38d1425b89`、`785d6da551` | 本地没有上游的 `AllowSharedBufferSource`，所以在 `moli-webidl/src/non_shared_buffer.rs` 自写最小 `NonSharedBufferSource`；`lastModified` 用 `unsigned_long_long` 按补码解释，不新增 derive 转换器 |
| 流错误值 | `650a15fa7e` | 同时修了 stream 模块里同类的 tee 返回值、tee 组合原因和 PipeOwner 登记；其余模块的同类写法记入 DEBT |
| pattern 隔离 | `a0617d37b5`、`3946a7aa59` | 去掉 S220 的 Realm 缓存；vendor 新增 `regexp_ext.cc`，刷新 vendor 时必须保留 |
| 重定向 error 模式 | `c053c08137`（error 部分） | 只改 `async_fetch.rs` 两处；follow 模式过滤问题记入 DEBT |
| XMLSerializer | `0a5568eb3e` | 只套用源码部分，上游测试文件在本地不存在 |
| 媒体反射读取 | `3b8ab487fa`（读取部分） | `media/attributes.rs` 新增空命名空间读取辅助函数 |

S194 中“`650a15fa7e` 已接”的记录不实，以本节为准。

## 2026-12-27 增量盘点与移植（S392）

官方 `main` 盘点到 `c85ba0b56b`。选取 8 处实测可复现的通用浏览器差异手工移植，全部重写到本地结构，没有整体合并：

| 修复 | 上游提交 | 与上游的差别 |
| --- | --- | --- |
| 高编号描述符 | `ba6ad896eb` | 只定义 `HAVE_POLL`，不升级 curl；S398 移除 curl 后不再需要 |
| `document.all` | `ff6afc3893` | 按本地集合结构重写 |
| `location` 提交前的地址 | `f8e10f2479` | 只有顶层导航重采历史条目 |
| Worker 的 CSP 检查 | `e6a74d0b4b` | 复用 SharedWorker 的策略种类；AudioWorklet 不检查 |
| `supportedEntryTypes` | `5f2527326d` | 无 |
| `atob` 填充 | `9f0ef333e9` | 无 |
| 媒体 `Range` | `46bc4429eb` | 无 |
| 字体 `Referer` | `e6b3083726` | 来源地址保存在本地 `css_resource_urls.rs` |

懒加载图片用户决定不做。

同日接入 V8 158（S393）：以 `6c16bfbed6` 的 vendor 目录与核心适配为准，保留本地的时钟平台、异常上下文、ICU 与 SharedArrayBuffer 桥接，以及拆分后的 `moli_build/`。没有接：上游后来改用的 `moli_v8` 包、`context_disposed_notification` 调用、iOS/Android/OHOS 的 CDP 与脚本改动（构建脚本里的分支随目录带入，本地不构建这些平台）。

## 必须守住的本地合同

- 不因接上游而改变原型顺序、属性描述符、属性所属层、构造语义、合法/非法receiver、错误类型或错误文本。
- 不因内部优化绕过owner、Realm、线程归属、Page/iframe/Worker隔离、Promise取消和退休清理。
- 不把官方curl、TLS或默认浏览器身份配置直接覆盖到本地wreq/指纹实现；先拆出与传输无关的语义修复。
- 不把官方测试通过当作本地通过；本地fixture、quick构建、Codex浏览器、真实站点、release和性能证据分别记录。
- 不把“路径重叠”当作“冲突”，也不把“编译成功”当作“行为等价”。
- S355本地补丁（改动了官方模块，同步时必须保留）：会话历史上限`MAX_SESSION_HISTORY_ENTRIES=50`（`moli-session-history`的`JointSessionHistory::new/push`、`moli-history`的`WindowHistory::push`、`moli-page-types`的`cross_document_navigation_seed`、`moli-protocol`的CDP历史`push_entry`四处同一上限、同一前移编号规则）；`location_navigation.rs`中同URL且同源的assign按HTML navigate规则转replace。官方若改这些函数，先合入官方逻辑再重放上限与编号前移，并重跑各crate的上限单测。
- S371本地补丁（改动了官方模块，同步时必须保留）：`moli-renderer-v8/src/runtime/owner_maintenance.rs`的`ACTIVE_PAGE_MODERATE_MEMORY_PRESSURE_PERIOD`由官方1秒改为3秒，moderate/critical判定保持官方逻辑（官方1秒周期让空闲Page频繁整堆回收，10页各约65MB堆空闲约225%单核）。官方若改该周期或`notify_renderer_document_isolate_memory_pressure`，先合入官方逻辑再重放3秒周期，并用`scripts/gc-bench/`复测空闲CPU与超阈值保护。

## 证据和状态

长期证据放`doc/evidence/`，分析报告放`doc/reports/`，本次运行临时日志放`.codex_artifacts/`。`PLAN/EXECUTION_PLAN.md`是阶段状态唯一依据：只有在证据、未验证边界和回滚条件都写清后，才能从“已完成”改为“已验收”。

只改内部实现且公开用法不变时，在[Moli更新记录](MOLI_IMPROVEMENTS.md)中写明：旧行为、内部新行为、影响范围、构建/回归证据、未验边界，以及“使用手册无需改动”的原因。公开配置、扩展、ABI或绑定变化必须同步当前手册、示例和独立更新记录。

## 当前待办

- [ ] 创建第一次同步前的本地checkpoint，并清点未跟踪/忽略但构建必需的文件。
- [ ] 按`PORT-INTERNAL`优先核对resolver root、abort root、child surface/cache和不可变body共享。
- [ ] 为每个实际迁移批次建立独立S阶段和本地集成commit。
- [ ] 第一次批次完成后回填“当前本地集成点”，并保留未迁移官方提交列表。
- [ ] 建立固定周期的官方tag检查；周期任务只报告差异，不自动修改主工作区。

本手册最后更新：2026-12-27。S392 记录增量盘点与移植。S310、S372 记录增量盘点，S311、S373 记录运行时移植，S371 记录内存压力维护周期本地补丁。
