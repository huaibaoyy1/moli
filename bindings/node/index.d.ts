/**
 * Node宿主SDK声明。普通配置只传有限JSON；可选成员请省略，不传undefined。
 * 普通Page操作同Page FIFO，网络/搜索通知为独立控制通道；try/await/catch同时处理同步参数错误和Promise拒绝。
 * 默认值/作用域以当前Rust消费者为准；开发诊断由打包器编译期移除，不能把dev方法当正式包能力。
 */
/**
 * 可跨宿主 JSON 配置边界传递的普通值；实际数字须有限，数组不可有空洞，不能含函数、BigInt、undefined、循环或自定义序列化器。evaluate 的根级特殊返回另见 Page.evaluate。
 */
export type JsonValue = null | boolean | number | string | JsonValue[] | {
  /**
   * 动态对象成员；键为字符串，值递归遵守有限 JSON 规则；不接受 Symbol 键或带自定义原型的配置。
   */
  [key: string]: JsonValue;
};
/**
 * 按完整 URL 提供本地响应；file/body 严格二选一，创建时准备配置，命中时绕过实际网络。读文件或字节/URL配置错误使创建或读取拒绝。
 */
export type LocalResource = {
  /**
   * 匹配资源的完整 URL 字符串；不是 urlPattern 正则，须替换为实际请求地址。
   */
  url: string;
  /**
   * 可选响应 Content-Type；省略时由原生资源规则推断；不是正文压缩格式开关。
   */
  contentType?: string;
} & ({
  /**
   * 文件来源，相对 PageOptions.baseDir；与 body 互斥，读取失败拒绝；never 分支禁止同时传入。
   */
  file: string;
  /**
   * 内联正文：字符串按 UTF-8 编码，数字数组须为合法字节；与 file 互斥，never 分支禁止同时传入。
   */
  body?: never;
} | {
  /**
   * 内联正文：字符串按 UTF-8 编码，数字数组须为合法字节；与 file 互斥，never 分支禁止同时传入。
   */
  body: string | number[];
  /**
   * 文件来源，相对 PageOptions.baseDir；与 body 互斥，读取失败拒绝；never 分支禁止同时传入。
   */
  file?: never;
});
/**
 * Page 资源策略；创建/reset应用，路径相对baseDir；不等于关闭布局或解码。优先级：显式blockUrls先拒绝，本地/有效缓存命中可豁免网络allowUrls/blockTypes；缺缓存才按剩余策略联网。
 */
export interface ResourceOptions {
  /**
   * URL 通配模式数组；省略/[]不增设白名单，非空只收窄联网子资源，不约束主导航，也不覆盖显式拒绝。
   */
  allowUrls?: string[];
  /**
   * 显式拒绝的URL通配模式数组；省略[]；优先于本地、缓存和allowUrls，匹配项不继续加载。
   */
  blockUrls?: string[];
  /**
   * 禁止联网的类型名数组，区分大小写；Script/Stylesheet/Image/Font/Audio/Video/Media/TextTrack/Fetch/EventSource/XHR/Ping/CSPViolationReport/Dictionary/Manifest/WebSocket；省略[]，本地/有效缓存例外见类型总注释。
   */
  blockTypes?: string[];
  /**
   * 本地响应目录，相对baseDir；按现有URL文件名索引按需读取，目录错误拒绝；不预读目录中全部正文。
   */
  localDir?: string;
  /**
   * 显式本地响应数组；每项URL、可选contentType及file/body互斥，省略[]；真实命中后才适用本地优先级。
   */
  local?: LocalResource[];
  /**
   * 网络响应持久缓存目录，相对baseDir；可在创建时建立目录，省略不启用该缓存；仅提供目录不会自动缓存所有URL。
   */
  cacheDir?: string;
  /**
   * 允许复用网络缓存的URL模式数组；省略[]；非空须同时配置cacheDir，缓存过期/缺正文时仍须通过联网策略。
   */
  reuseUrls?: string[];
}
/**
 * CDP/DLL共用的指纹快照；name/cap必填，file/profile二选一；创建/reset时准备，已有Realm不因文件变化自动更新。JSON/文件/模式错误使操作拒绝。
 */
export type FingerprintOptions = {
  /**
   * 非空快照名称，用于选择/标识当前指纹；不是URL匹配规则。
   */
  name: string;
  /**
   * 当前采集分区名，例如shape；按该分区读取Canvas等配置，不能把任意字段当作已实现覆盖。
   */
  cap: string;
  /**
   * 省略full；full使用已实现完整消费点，emulation-only仅采用基础语言/平台/视口等环境，不带入Canvas/WebGL/音频覆盖。
   */
  mode?: "full" | "emulation-only";
} & ({
  /**
   * JSON文件来源，相对baseDir；必须与profile互斥；never分支禁止同时传入。
   */
  file: string;
  /**
   * 内联JSON对象来源，须与file互斥，never分支禁止同时传入；字段消费和动态键见Huaibao/PAGE_FINGERPRINT.md。
   */
  profile?: never;
} | {
  /**
   * 内联JSON对象来源，须与file互斥，never分支禁止同时传入；字段消费和动态键见Huaibao/PAGE_FINGERPRINT.md。
   */
  profile: {
    /**
     * 具体指纹分区或已实现字段；值为JSON，不保证任意动态键都会影响浏览器API。
     */
    [key: string]: JsonValue;
  };
  /**
   * JSON文件来源，相对baseDir；必须与profile互斥；never分支禁止同时传入。
   */
  file?: never;
});
/**
 * UA/Client Hints品牌条目；由原生校验字符串合法性，非法HTTP字节使Page创建拒绝。
 */
export interface PageUserAgentBrand {
  /**
   * 品牌名称，例如Chromium；与version成对提供，列表顺序由输入保留。
   */
  brand: string;
  /**
   * 该品牌的版本字符串；brands通常填主版本，fullVersionList可填完整版本。
   */
  version: string;
}
/**
 * 顶层独立UAData；brands/mobile/platform必填，必须同时提供非空PageOptions.userAgent。与Navigator和Client Hints共用，发头仍受网络策略限制；非法字段拒绝创建。
 */
export interface PageUserAgentData {
  /**
   * 必填品牌列表，元素包含brand/version；不从旧profile.userAgent补齐。
   */
  brands: PageUserAgentBrand[];
  /**
   * 必填移动设备标志；布尔值，不接受数字或字符串替代。
   */
  mobile: boolean;
  /**
   * 必填平台字符串，例如Windows；与navigator.platform不是同一字段。
   */
  platform: string;
  /**
   * 可选浏览器完整版本字符串；省略沿原生身份准备器，不能仅凭此字段改变TLS/H2。
   */
  uaFullVersion?: string;
  /**
   * 可选完整品牌版本列表；元素仍为brand/version，省略使用原生准备结果。
   */
  fullVersionList?: PageUserAgentBrand[];
  /**
   * 可选平台版本字符串，用于已实现高熵UAData/提示；省略不覆盖原准备值。
   */
  platformVersion?: string;
  /**
   * 可选CPU架构字符串，例如x86/arm；只影响声明/提示，不更换实际运行架构。
   */
  architecture?: string;
  /**
   * 可选设备型号字符串；省略不覆盖原准备值。
   */
  model?: string;
  /**
   * 可选位数字符串，例如64；不改变实际进程位数。
   */
  bitness?: string;
  /**
   * 可选WOW64声明；布尔值，省略使用原准备值，不改变进程模式。
   */
  wow64?: boolean;
  /**
   * 可选设备形态字符串列表；供已实现UAData消费，不启用额外硬件。
   */
  formFactors?: string[];
}
/**
 * 只覆盖浏览器可见堆上限，不调整真实V8堆或内存分配额度；非法数值使创建/reset拒绝。
 */
export interface PageMemoryOptions {
  /**
   * 必填字节数，正JS安全整数；影响performance.memory/console.memory的limit，used/total仍为真实值；0/null/负数/小数拒绝。
   */
  jsHeapSizeLimit: number;
}
/**
 * 当前Rust支持的封闭Chrome传输套件名；省略套件时默认chrome_154（155至162的TLS/H2与它相同，默认UA为156）。只控制TLS/H2，不随UA版本自动选择；未知名称拒绝创建。
 */
export type ChromeEmulation = `chrome_${100 | 101 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 114 | 116 | 117 | 118 | 119 | 120 | 123 | 124 | 126 | 127 | 128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144 | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154}`;
/**
 * 内置套件名或外部套件文件；仅文件分支支持file，相对baseDir。格式/读取错误拒绝；资产刷新影响后续创建，不修改已有Page。
 */
export type PageEmulation = ChromeEmulation | {
  /**
   * 外部传输套件文件，相对baseDir；不是指纹profile文件。必须符合Rust套件解析结构，读取/校验失败拒绝。
   */
  file: string;
};
/**
 * 控制country推导哪些独立环境字段；默认locale/timeZone/acceptLanguage为true，navigatorLanguage为false。每项均为boolean，创建/reset应用。
 */
export interface CountryPolicy {
  /**
   * 省略true：允许country推导Intl locale；显式PageOptions.locale仍优先。
   */
  locale?: boolean;
  /**
   * 省略true：允许country推导IANA时区；显式timeZone优先，Page之间独立。
   */
  timeZone?: boolean;
  /**
   * 省略true：允许country推导请求语言；显式acceptLanguage优先。
   */
  acceptLanguage?: boolean;
  /**
   * 省略false：不因country隐式改Navigator语言；true时启用该映射，独立于请求头语言。
   */
  navigatorLanguage?: boolean;
}
/**
 * 创建独立Page的配置；省略使用各字段默认，未知字段/非法JSON/原生配置错误拒绝。必须是普通有限JSON，不跨ABI传闭包。newPage/reset应用，导航及子Realm按对应字段继承；reset多数顶层对象整项替换，rendering成员单独合并。
 */
export interface PageOptions {
  /**
   * 每个HTTP请求的尝试超时/额外重试规则；省略/null沿原行为，reset传null关闭策略；不是所有请求共用总时限。
   */
  network?: PageNetworkPolicy | null;
  /**
   * 本地资源、指纹和套件相对路径的共同基准；省略取Node进程cwd，新建时转绝对路径；reset省略保留原值。
   */
  baseDir?: string;
  /**
   * Page独立代理字符串；省略/null不设Page代理；与fingerprint无关，不修改其他Page。
   */
  proxy?: string | null;
  /**
   * 两字母国家/地区码；去首尾空格并按ASCII大写，非法码拒绝；按countryPolicy推导默认环境。
   */
  country?: string;
  /**
   * 显式BCP47 locale（如ja-JP），优先于country推导；非法标签使newPage/reset拒绝。设为本Page全部Intl服务及toLocaleString/localeCompare/toLocaleUpperCase等省略locales时的默认值，页面显式传入的受支持locale优先；可单独使用，不更改时区和navigator.language，iframe/Dedicated Worker继承，Page之间独立。
   */
  locale?: string;
  /**
   * 显式IANA时区，例如Asia/Shanghai；创建/reset校验并设置Page独立的Date、Intl默认时区、Temporal.Now与document.lastModified，iframe及Dedicated Worker继承，非法时区拒绝。
   */
  timeZone?: string;
  /**
   * country各映射的独立布尔开关；省略使用CountryPolicy默认，不把请求语言和Navigator语言混为一项。
   */
  countryPolicy?: CountryPolicy;
  /**
   * 内置TLS/H2套件或受校验文件；省略/null为chrome_154，未知/坏文件拒绝，不自动改userAgent。
   */
  emulation?: PageEmulation | null;
  /**
   * 独立非空UA字符串，同时影响请求与Navigator；禁止非法HTTP头字节，不能靠旧profile身份补齐。
   */
  userAgent?: string;
  /**
   * 独立请求语言字符串；显式值优先，省略由指纹/国家/原生身份规则准备；禁止NUL/CR/LF，不等于navigator.languages。
   */
  acceptLanguage?: string;
  /**
   * 独立UAData；须同时给非空userAgent；省略沿原生准备值，高熵字段不改变实际硬件。
   */
  userAgentData?: PageUserAgentData;
  /**
   * 可见堆上限对象；省略保留V8可见上限，不增加实际堆容量，详见PageMemoryOptions。
   */
  memory?: PageMemoryOptions;
  /**
   * Dedicated Worker执行用户脚本前的五层own字符串成员目标，整数1..100000；省略/null关闭填充，低于原生基数会启动报错，不是Worker并发数。
   */
  workerGlobalCount?: number | null;
  /**
   * 自有Worker任务后端；省略/{}默认JS，未知字段/null拒绝；不是通用Worker线程池配置。
   */
  workerBackends?: {
    /**
     * js创建原JS Worker；native用Rust提取/分块/计算并按原消息返回；省略js。未知HEX_WIDTH不创建执行资源；宿主通知见workers.fileChecksum。
     */
    fileChecksum?: 'js' | 'native';
  };
  /**
   * 省略/null为profile：只读配置、缺值typed空，不绘制或分配整画布后备；original/tiny-skia显式计算，tiny未编入拒绝；Page/iframe/Dedicated Worker继承。
   */
  canvasBackend?: "profile" | "original" | "tiny-skia" | null;
  /**
   * 省略false：保留音频接口/配置输出，缺值零，不运行合成/分析；true恢复现有计算，null拒绝；iframe继承，Worker不因此新增WebAudio。
   */
  audioRendering?: boolean;
  /**
   * 独立layout/styles/fonts开关，省略/{}全开且保留宿主原策略，null/未知键拒绝；reset部分成员覆盖，空对象不覆盖旧成员。
   */
  rendering?: {
    /**
     * 省略true保留宿主布局策略；false返回零/空几何，不建布局；DLL默认OnDemand，EXE真实布局仍需--layout，关闭会影响定位/截图。
     */
    layout?: boolean;
    /**
     * 省略true；false保留CSSOM读写，仅自身内联/静态初值及固定HTML display，不匹配选择器、不继承、不解var/calc；需要CSS计算时保持true。
     */
    styles?: boolean;
    /**
     * 省略true；false不请求/解析字体或做整形，文字尺寸为零，SVG用空字体库保留图形；Canvas配置命中仍优先，Dedicated Worker继承。
     */
    fonts?: boolean;
  };
  /**
   * 省略false；true自动快进到可运行timer期限，虚拟读数正常，无真实sleep；CPU/网络仍需实际完成，不等于丢弃回调。
   */
  autoAdvanceClock?: boolean;
  /**
   * 本地响应/资源请求与缓存策略；省略原策略，路径相对baseDir；阻止Stylesheet/Font下载不等于关闭内部计算。
   */
  resources?: ResourceOptions;
  /**
   * name/cap及file/profile二选一，mode默认full；创建时准备快照，已实现字段和作用域见FingerprintOptions及指纹手册。
   */
  fingerprint?: FingerprintOptions;
}
/**
 * 原生请求拦截配置，不是PageNetworkPolicy超时重试；调用enable后仅处理新匹配请求，网络控制独立于Page evaluate队列。
 */
export interface NetworkOptions {
  /**
   * 省略pause：暂停发送直到continue/abort/fulfill；capture交付快照时终止原请求，不能再作发送决策。
   */
  mode?: 'capture' | 'pause';
  /**
   * 完整URL通配模式数组；省略/[]匹配全部，*匹配任意字节序列、?单字节、反斜杠转义；不是Rust正则。
   */
  urls?: string[];
  /**
   * 请求决策的真实超时，整数1..3600000毫秒，省略30000；独立于nextRequest等待和页面虚拟时钟。
   */
  timeoutMs?: number;
}
/**
 * 按原始HTTP URL（含query）匹配的覆盖规则；Rust正则按数组顺序首条命中，非法表达式拒绝创建。未覆盖成员继承Page默认。
 */
export interface PageNetworkRule {
  /**
   * 必填Rust正则字符串，不是resources的通配符；在首次尝试选择规则，重试/重定向沿用。
   */
  urlPattern: string;
  /**
   * 该规则每次尝试的真实超时毫秒，整数1..4294967295；省略/null继承Page默认，不是本规则全部重试总时限。
   */
  timeoutMs?: number | null;
  /**
   * 首次以外的额外尝试，整数0..4294967294；省略/null继承Page默认，0不额外重试。
   */
  maxRetries?: number | null;
}
/**
 * 每请求独立的HTTP策略；无配置沿原页面网络行为，不给整页设总时限。只对可重试GET/HEAD且未交付响应的传输错误重试，不重试HTTP状态码、POST/取消或已交付流；WebSocket独立。
 */
export interface PageNetworkPolicy {
  /**
   * 每次尝试的真实毫秒上限，整数1..4294967295；省略/null沿现有超时，覆盖连接/头/正文，不由clock快进代替等待。
   */
  timeoutMs?: number | null;
  /**
   * 额外重试次数，0..4294967294，省略/null为0；总尝试最多1+maxRetries，仍受请求资格和页面取消限制。
   */
  maxRetries?: number | null;
  /**
   * 省略[]；依序选择第一条命中的urlPattern，未覆盖成员继承全局值；非法正则/字段/值使newPage/reset拒绝。
   */
  rules?: PageNetworkRule[];
}
/**
 * 策略耗尽后的最终HTTP失败通知；经独立宿主通道交付，不是每次重试事件，也不把普通HTTP错误状态当传输失败。
 */
export interface NetworkRequestFailure {
  /**
   * 最终失败请求URL，包含该请求原有query；不是全页导航URL。
   */
  url: string;
  /**
   * HTTP方法；GET/HEAD以外的方法通常不会由此策略自动重试。
   */
  method: string;
  /**
   * 原生识别的资源类型名，不按文件扩展名猜测。
   */
  resourceType: string;
  /**
   * 实际已执行尝试总数，包含首次，不保证一定达到配置最大值。
   */
  attempts: number;
  /**
   * 实际额外尝试数，不包含首次；通常为attempts-1。
   */
  retries: number;
  /**
   * 该请求策略执行的真实毫秒耗时，不是Page虚拟时长。
   */
  elapsedMs: number;
  /**
   * 最后失败所在阶段：dns/connect/tls/headers/body。
   */
  stage: 'dns' | 'connect' | 'tls' | 'headers' | 'body';
  /**
   * 最终分类：timeout/dns_error/connection_error/tls_error/transport_error/decode_error；回调可据此终止本轮业务。
   */
  reason: 'timeout' | 'dns_error' | 'connection_error' | 'tls_error' | 'transport_error' | 'decode_error';
}
/**
 * fulfill的完整响应输入；正文为已解码应用字节，不是压缩wire数据/流。status必填，字节/头/字段错误不消费请求完成权。
 */
export interface NetworkResponse {
  /**
   * 必填整数HTTP状态码100..599；无默认，非法值拒绝。
   */
  status: number;
  /**
   * 省略[]；[名称,值]字符串对，保留重复头；名称须合法HTTP token，值须可表示合法头字节，不要把编码正文误标为压缩wire。
   */
  headers?: [
    string,
    string
  ][];
  /**
   * 省略空字节；只支持Buffer或Uint8Array，最多16MiB，不接受字符串/ArrayBuffer/数字数组。JS SDK中null按空正文处理，TS建议省略。
   */
  body?: Uint8Array;
}
/**
 * 独占请求快照；body为Node自有Buffer，disable后仍可读。id只属于当前Page会话，pause只允许一次决策，capture交付即终止，不得再决定。
 */
export interface NetworkRequest {
  /**
   * 当前Page会话请求ID；不要跨Page/跨reset复用，迟到或重复完成拒绝。
   */
  readonly id: number;
  /**
   * 完整请求URL，快照不因后续页面变化自动更新。
   */
  readonly url: string;
  /**
   * HTTP方法快照；continue不支持改写方法。
   */
  readonly method: string;
  /**
   * 产生快照时的pause/capture模式；capture不具有可继续发送的完成权。
   */
  readonly mode: 'capture' | 'pause';
  /**
   * 原请求头字符串对数组，保留重复项；读回不代表允许通过修改此数组改写在途请求。
   */
  readonly headers: [
    string,
    string
  ][];
  /**
   * Node独立Buffer中的请求应用字节；可能为空，修改快照不改写原请求。
   */
  readonly body: Buffer;
  /**
   * 继续发送本快照对应的原请求。
   * @returns 发送决策完成后resolve(undefined)。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   * @remarks 仅pause有效；不修改URL/头/正文，完成权只能消费一次。
   */
  continue(): Promise<void>;
  /**
   * 终止本快照对应的原请求。
   * @returns 终止决策完成后resolve(undefined)。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   * @remarks 仅pause有效，不能撤销已经交付的页面副作用。
   */
  abort(): Promise<void>;
  /**
   * 用完整应用响应完成暂停的请求。
   * @param response status、可选重复头及Buffer/Uint8Array正文，最多16MiB。
   * @returns 回填完成后resolve(undefined)。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   * @remarks 仅pause；参数错误不消耗完成权，修正参数后可重新提交一次。
   */
  fulfill(response: NetworkResponse): Promise<void>;
}
/**
 * 当前Page原生网络真实单调时间记录；ms均非虚拟时间。阶段不可用/未到达/不适用为null，id与其他API编号不应未经验证混用。
 */
export interface NetworkTimingEntry {
  /**
   * 当前计时会话中的请求记录编号，用于关联同一份导出。
   */
  id: number;
  /**
   * 该记录的请求URL。
   */
  url: string;
  /**
   * HTTP方法字符串。
   */
  method: string;
  /**
   * network真实传输、local本地响应、cache缓存返回或intercepted宿主回填。
   */
  source: 'network' | 'local' | 'cache' | 'intercepted';
  /**
   * pending未结束、finished完成、failed失败或cancelled取消；未结束阶段可为空。
   */
  state: 'pending' | 'finished' | 'failed' | 'cancelled';
  /**
   * HTTP状态码；没有可用响应时为null。
   */
  status: number | null;
  /**
   * 已解码应用正文字节数；未可用时null，不是压缩线上字节数。
   */
  bodyBytes: number | null;
  /**
   * 相对本次原生计时起点的真实单调毫秒。
   */
  startMs: number;
  /**
   * 原生排队阶段耗时毫秒；来源或阶段不适用时null。
   */
  queueMs: number | null;
  /**
   * 响应头阶段真实耗时毫秒；未到达/不适用时null。
   */
  headersMs: number | null;
  /**
   * 正文阶段真实耗时毫秒；未结束/不适用时null。
   */
  bodyMs: number | null;
  /**
   * 该请求记录的真实总耗时毫秒；未可用时null，不等同于goto全部页面工作。
   */
  totalMs: number | null;
}
/**
 * 原生计时快照；getTimings只读，不清空记录，记录受原生预算限制。
 */
export interface NetworkTimings {
  /**
   * 当前Page是否已启用网络计时，默认关闭。
   */
  enabled: boolean;
  /**
   * 因原生记录预算而未保留的记录数量，非失败请求数。
   */
  dropped: number;
  /**
   * 当前保留记录数组；不是历史无限日志，不保证计时开启前的请求会补录。
   */
  entries: NetworkTimingEntry[];
}
/**
 * 响应体可用后的宿主文本快照；只交付订阅期间的新响应，不回放历史。observe通知时页面可能已解析；beforeParse主文档模式另有前置决策合同。
 */
export interface NetworkObservedResponse {
  /**
   * 当前响应订阅中的原生记录ID，用于交付顺序；不要当成暂停请求的决策ID。
   */
  id: number;
  /**
   * 该响应的完整URL，含query/fragment处理须由业务自行决定。
   */
  url: string;
  /**
   * HTTP状态码，HTTP错误状态也可作为正常响应交付。
   */
  status: number;
  /**
   * 响应头字符串对数组，保留重复项；读取快照不改写原响应。
   */
  headers: [
    string,
    string
  ][];
  /**
   * 完整可用正文按原生文本路径解码的字符串；不是原始wire字节，不适合据此无损恢复任意二进制。
   */
  text: string;
}
/**
 * 当前Page独立jar中的有效Cookie；宿主可读取HttpOnly/第三方域，返回快照不赋予document.cookie同等权限。
 */
export interface HuaibaoCookie {
  /**
   * Cookie名称。
   */
  name: string;
  /**
   * Cookie值字符串，不包含name=前缀。
   */
  value: string;
  /**
   * 存储域；过滤采用规范化后的精确域匹配，不是任意后缀通配。
   */
  domain: string;
  /**
   * Cookie路径约束；不是本地文件路径。
   */
  path: string;
  /**
   * Unix秒级到期时间；会话Cookie为null，不能按毫秒时间戳读取。
   */
  expires: number | null;
  /**
   * 是否限制页面JS读取；宿主cookies仍可读取这类记录。
   */
  httpOnly: boolean;
  /**
   * 是否仅允许安全传输发送。
   */
  secure: boolean;
  /**
   * Strict/Lax/None；未显式设置时null，不应与字符串None混淆。
   */
  sameSite: 'Strict' | 'Lax' | 'None' | null;
}
/**
 * 当前Page会话的原生网络控制；请求决策/订阅用独立通道，不占Page evaluate队列。reset退休旧对象，之后须重新取page.huaibao.network；后台错误见lastError。
 */
export interface HuaibaoNetwork {
  /**
   * 启用或更新请求拦截。
   * @param options 省略{}，默认pause/全部URL/30000ms真实决策超时，规则见NetworkOptions。
   * @returns 原生配置生效后resolve(undefined)。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   * @remarks 先await enable，再导航/请求；安装handler不等于enable。
   */
  enable(options?: NetworkOptions): Promise<void>;
  /**
   * 关闭拦截并终止原生未决请求。
   * @returns 关闭完成后resolve(undefined)，重复调用按原生状态处理。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   * @remarks 不会销毁已经交付给Node的快照Buffer。
   */
  disable(): Promise<void>;
  /**
   * 读取原生拦截开启状态。
   * @returns enabled状态快照；不是网络空闲判定。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   */
  state(): Promise<{
    /**
     * 原生拦截是否开启；不表示是否存在onResponse/onRequestFailed监听。
     */
    enabled: boolean;
  }>;
  /**
   * 开启或重新开始本Page原生网络计时。
   * @returns 计时控制完成后resolve(undefined)。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   * @remarks 默认不记录；建议在goto前await，真实时间不随clock快进。
   */
  startTiming(): Promise<void>;
  /**
   * 读取当前原生网络计时快照。
   * @returns NetworkTimings快照，不清空记录。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   */
  getTimings(): Promise<NetworkTimings>;
  /**
   * 独立等待一条匹配请求快照。
   * @param timeoutMs 真实等待毫秒，整数1..3600000，省略30000。
   * @returns 含独立Buffer和完成方法的NetworkRequest。
   * @throws 未enable、轮询超时、关闭或旧会话使Promise拒绝。
   * @remarks 此等待超时独立于enable的决策超时；不与onRequest争抢同一队列。
   */
  nextRequest(timeoutMs?: number): Promise<NetworkRequest>;
  /**
   * 订阅最终HTTP失败，非每次重试。
   * @param handler Node函数，可返回Promise；回调按通知串行，返回值不控制请求重试。
   * @returns 可重复await的stop函数，仅停止此订阅。
   * @throws handler非法、会话失效或已有同类监听会同步抛错；异步订阅/回调错误存lastError。
   * @remarks 只观察安装后的失败；Page关闭/reset退休，正在执行的回调可结束。
   */
  onRequestFailed(handler: (event: NetworkRequestFailure) => void | Promise<void>): () => Promise<void>;
  /**
   * 安装请求快照处理器。
   * @param handler Node本地回调，可返回Promise；pause模式须显式continue/abort/fulfill。
   * @returns 异步解除函数；解除会disable拦截并终止未决请求。
   * @throws 非函数同步TypeError；异步poll/handler异常存lastError并禁用拦截。
   * @remarks 先enable。不同请求handler的Promise可交错并发（不是多JS线程）；不替handler自动回填，不能假定onRequest序列化所有业务。
   */
  onRequest(handler: (request: NetworkRequest) => void | Promise<void>): () => Promise<void>;
  /**
   * 订阅可用响应体，或在主文档解析前作一次审查。
   * @param handler observe返回false只摘监听；beforeParse仅严格true放行，false/undefined/异常都拒绝本次导航。可返回Promise。
   * @param options 默认observe、mainDocument:false；beforeParse始终只审查主文档，决策前不解析/执行后续资源。
   * @returns 幂等异步stop函数；stop只结束本订阅/待决审查，不回放历史。
   * @throws 重复监听/非法参数同步抛错；后台错误存lastError，拒绝审查使goto拒绝。
   * @remarks observe不能阻止已开始的解析。回调不要await同Page的goto/evaluate/reset以免等待自己的导航；先返回决定，再在外部继续。
   */
  onResponse(handler: (response: NetworkObservedResponse) => boolean | void | Promise<boolean | void>, options?: {
    /**
     * observe模式省略false观察全部响应，true仅顶层主文档；beforeParse无论此项如何都只审查主文档。
     */
    mainDocument?: boolean;
    /**
     * 省略observe：通知正文、不拦解析；beforeParse：一次主文档正文审查，handler必须严格返回true才放行，其他结果拒绝导航。
     */
    mode?: 'observe' | 'beforeParse';
  }): () => Promise<void>;
  /**
   * 按当前Page会话ID继续原请求。
   * @param id 同会话pause请求的安全整数ID。
   * @returns 决策完成后resolve(undefined)。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   * @remarks 仅一次完成权；不能给capture/旧会话/已完成请求补决定。
   */
  continue(id: number): Promise<void>;
  /**
   * 按当前Page会话ID取消原请求。
   * @param id 同会话pause请求ID。
   * @returns 取消决策完成后resolve(undefined)。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   */
  abort(id: number): Promise<void>;
  /**
   * 按当前Page会话ID回填完整响应。
   * @param id 同会话pause请求ID。
   * @param response 完整状态码、可选头和已解码字节正文。
   * @returns 回填完成后resolve(undefined)。
   * @throws 参数校验可能同步抛TypeError；原生错误、Page关闭或旧会话退休使Promise拒绝。
   * @remarks 参数校验失败不消耗完成权；不得用字符串或压缩wire包冒充body。
   */
  fulfill(id: number, response: NetworkResponse): Promise<void>;
  /**
   * 最近的后台订阅/poll/handler错误，无错误为null；诊断读取不会替代正常命令的Promise拒绝。
   */
  readonly lastError: Error | null;
}
/**
 * 当前Page逻辑时钟快照；控制入口在主Window，时钟与timer控制的Realm范围不同。
 */
export interface ClockState {
  /**
   * 是否冻结逻辑读数；冻结不等于暂停全部网络/事件，自动推进或显式事务另有状态。
   */
  frozen: boolean;
  /**
   * 逻辑Date.now读数，Unix纪元毫秒，不是宿主真实耗时。
   */
  now: number;
  /**
   * 逻辑performance.now读数，当前Page时间源起点后的毫秒，可含小数。
   */
  performanceNow: number;
}
/**
 * Rust命中后的宿主详情；与网页Worker收到的candidate字符串消息独立，宿主事件在网页消息派发后交付；仅native后端有此类通知。
 */
export interface FileChecksumFound {
  /**
   * 用于同任务去重和匹配的TARGET字符串。
   */
  target: string;
  /**
   * 提取到的HEX_WIDTH，例如0000；来自受支持查表项。
   */
  hexWidth: string;
  /**
   * 真正命中的候选字符串；也是原网页Worker消息中的结果，不改为该详情对象。
   */
  candidate: string;
  /**
   * 命中时的数值搜索序号，由原生算法报告，字符串结果另见candidate。
   */
  z: number;
  /**
   * 实际提交的搜索起点，当前固定从0开始，不使用源码分片起点。
   */
  start: number;
  /**
   * 实际搜索上界，取同任务源码END与HEX_WIDTH查表上限的较大值，再由Rust分块。
   */
  end: number;
  /**
   * 原生报告的实际遍历候选计数，不是END理论值、JS回调数或消息任务数。
   */
  candidatesSearched: number;
  /**
   * 原生计算报告的真实毫秒，不包含完整导航/全部消息交付耗时。
   */
  durationMs: number;
}
/**
 * 源码匹配但HEX_WIDTH不在支持查表中的宿主通知；不会启动计算或执行原Worker，也不给网页补发error/消息。
 */
export interface FileChecksumUnsupportedWidth {
  /**
   * 该任务的TARGET字符串，可用于业务关联。
   */
  target: string;
  /**
   * 未被支持的原始宽度字符串，不能据此猜测应搜索的范围。
   */
  hexWidth: string;
}
/**
 * 当前Page会话的原生搜索宿主订阅；网页onmessage仍接收原字符串结果。stop只取消监听，不取消计算或网页消息；关闭/reset退休订阅。
 */
export interface HuaibaoFileChecksum {
  /**
   * 订阅命中详情。
   * @param handler Node本地函数，可返回Promise；严格false停止本订阅，其他值继续。
   * @returns 幂等异步stop函数。
   * @throws 非函数、关闭/重置中或已有同类型监听同步抛错；异步注册/回调错误存lastError并停止订阅。
   * @remarks 先安装再触发任务；事件在网页Worker消息派发后交付，不回放旧命中。
   */
  onFound(handler: (event: FileChecksumFound) => boolean | void | Promise<boolean | void>): () => Promise<void>;
  /**
   * 订阅未支持的HEX_WIDTH。
   * @param handler Node本地函数，可返回Promise；false自动停止订阅，可据事件结束本轮业务。
   * @returns 仅取消该通知的异步stop函数。
   * @throws 非函数、失效会话或同类型重复订阅同步抛错，异步错误存lastError。
   * @remarks 这不是网页Worker的onerror，不启动原JS计算兜底。
   */
  onUnsupportedWidth(handler: (event: FileChecksumUnsupportedWidth) => boolean | void | Promise<boolean | void>): () => Promise<void>;
  /**
   * 最近宿主通知通道/handler错误；默认null，不改写网页Worker消息合同。
   */
  readonly lastError: Error | null;
}
/**
 * 只拨逻辑时间的结果；到期Window timer历史任务已丢弃，后续advance不会补跑；Worker/input队列不丢弃。
 */
export interface ClockShiftResult {
  /**
   * 拨动后的逻辑Unix毫秒。
   */
  now: number;
  /**
   * 拨动后的performance相对毫秒。
   */
  performanceNow: number;
  /**
   * 本次被丢弃的到期Window timer任务数，不含Worker、input或内部Blob任务。
   */
  dropped: number;
  /**
   * 成功结束固定为true，与advance一致；不是整页pause状态。
   */
  frozen: true;
}
/**
 * 单次advance的原生执行预算；不是页面HTTP超时。原生预算成员须为1..10000000整数，超限拒绝。
 */
export interface ClockAdvanceOptions {
  /**
   * 默认10000；同Page推进任务预算，含timer/输入/参与者任务，不是只数interval。
   */
  maxTasks?: number;
  /**
   * 默认5000真实毫秒；与待推进虚拟时长独立，超过期限拒绝，不代表会sleep这么久。
   */
  timeoutMs?: number;
}
/**
 * 当前调用Window用户timer快照，按ID升序；不扫描iframe/Worker或内部任务。
 */
export interface TimerState {
  /**
   * 当前Window的timer ID，不具有跨Realm权限。
   */
  id: number;
  /**
   * true为setInterval，false为setTimeout。
   */
  interval: boolean;
  /**
   * 是否由timer控制器暂停；不是整个Page或逻辑时钟冻结。
   */
  paused: boolean;
  /**
   * 快照时距下一次到期的剩余逻辑毫秒；暂停期间保留，不补跑暂停期间历史轮次。
   */
  remainingMs: number;
}
/**
 * 根视口CSS坐标；x/y须为有限数，轨迹生成保留负坐标，不自动换成屏幕像素。
 */
export interface MousePosition {
  /**
   * 相对根视口左边的CSS横坐标，可为负数/小数。
   */
  x: number;
  /**
   * 相对根视口顶边的CSS纵坐标，可为负数/小数。
   */
  y: number;
}
/**
 * 原生轨迹生成参数；省略自动计算，null/未知字段/非法数值拒绝。不保证与第三方ghost-cursor实现逐点一致。
 */
/**
 * 正态分布参数。
 */
export interface MouseMeanSd {
  /** 均值；合法范围由所在字段注明。 */
  mean: number;
  /** 标准差，非负；上限由所在字段注明。 */
  sd: number;
}
/**
 * 对数正态分布参数：样本 = exp(mu + sigma·N(0,1))，单位为毫秒（或次数）取自然对数后的值。
 */
export interface MouseLogNormal {
  /** 对数均值，有限数 -10..15；例如 Math.log(180) 表示中位数 180ms。 */
  mu: number;
  /** 对数标准差，0..3。 */
  sigma: number;
}
/**
 * 个人鼠标 profile（schemaVersion 1），由 scripts/mouse-calibration/fit.mjs 从录制数据拟合；也可手写。
 * 传给 generatePath/mouseMoveTo 的 `profile` 选项后，轨迹按其中参数合成；不传时行为不变。未知字段、缺必填段、越界均抛 TypeError。
 */
export interface MouseProfile {
  /** 固定为 1。 */
  schemaVersion: 1;
  /** Fitts 时长：MT = a + b·log2(弧长/W + 1)，再乘 exp(residualSd·N(0,1))。 */
  fitts: {
    /** 截距 ms，0..10000。 */
    a: number;
    /** 斜率 ms/bit，(0, 10000]。 */
    b: number;
    /** 时长对数残差标准差，0..2。 */
    residualSd: number;
    /** 未给 targetWidth 时使用的目标宽度 W（px），(0, 10000]。 */
    defaultWidth: number;
  };
  /** 主运动的归一化速度曲线：21 个非负数（0..1e6），首尾必须为 0 且至少一个为正；运行时积分成进度曲线。 */
  velocityShape: number[];
  /** 没有过冲时主运动走到全程的比例：mean 0.5..1.2，sd 0..0.5；运行时夹到 0.6..1，小于 1 时由修正子运动补完。 */
  primaryReach: MouseMeanSd;
  /** 修正子运动。 */
  submovement: {
    /** 按距离的发生概率表 [[距离px, 概率0..1], ...]，1..32 项，距离严格递增，区间内线性插值、两端取端点值；每次修正独立判定。 */
    probability: [number, number][];
    /** 最多修正次数，整数 0..3；有过冲时至少 1 次。 */
    maxCount: number;
    /** 每次修正的时长（未给 moveSpeed 时使用）。 */
    durationMs: MouseLogNormal;
  };
  /** 过冲。 */
  overshoot: {
    /** 按距离的过冲概率表，格式同 submovement.probability。 */
    probability: [number, number][];
    /** 过冲幅度占距离的比例：mean 0..1，sd 0..1（取绝对值）。 */
    ratio: MouseMeanSd;
    /** 过冲最大像素，0..10000。 */
    maxPx: number;
  };
  /** 弯曲：按运动方向分 8 档（0° 向右、顺时针，每 45° 一档，索引 0..7）。 */
  curvature: {
    /** 恰好 8 项。 */
    bins: {
      /** 向左弯（沿运动方向看）的概率，0..1。 */
      leftProbability: number;
      /** 最大侧偏占距离的比例：mean 0..1，sd 0..1（取绝对值）。 */
      ratio: MouseMeanSd;
    }[];
  };
  /** 低频手抖（法向，两端衰减为 0）。 */
  tremor: {
    /** 主频 Hz，0..50。 */
    frequencyHz: number;
    /** 幅度 px，0..10；0 关闭。 */
    amplitudePx: number;
  };
  /** 事件采样。 */
  sampling: {
    /** 帧距 ms，1..1000（60Hz 约 16.67）；总时长超过 9000 帧时自动放大。 */
    frameMs: number;
    /** 每帧帧距的相对抖动幅度，0..0.5。 */
    jitterRatio: number;
  };
  /** 点击时序（轨迹生成不使用，供 scripts/mouse-calibration/human.mjs 的 sampleClick；可省略或为 null）。 */
  click?: {
    /** 到达目标后到按下的停顿。 */
    dwellMs: MouseLogNormal;
    /** 按住时长。 */
    pressMs: MouseLogNormal;
    /** 落点散布。 */
    landing: {
      /** 落点相对目标中心的标准差占目标宽/高的比例，0..2。 */
      sdRatio: number;
    };
  } | null;
  /** 滚轮习惯（轨迹生成不使用，供 human.mjs 的 wheelSteps；可省略或为 null）。 */
  wheel?: {
    /** 每格滚动量（px，对应 WheelEvent.deltaY），0.001..10000。 */
    notchDelta: number;
    /** 同一段内相邻两格的间隔。 */
    intervalMs: MouseLogNormal;
    /** 每段连续滚动的格数。 */
    burstNotches: MouseLogNormal;
    /** 段与段之间的停顿。 */
    pauseMs: MouseLogNormal;
    /** 结尾多滚一格再回滚一格的概率，0..1。 */
    reverseProbability: number;
  } | null;
  /** 拟合来源元数据，任意 JSON，不校验、不使用。 */
  source?: unknown;
}
/**
 * 回放库（schemaVersion 1），由 scripts/mouse-calibration/build-library.mjs 生成，交给 input.loadTraceLibrary 注册。
 */
export interface TraceLibrary {
  /** 固定为 1。 */
  schemaVersion: 1;
  /** 1..10000 条，总点数不超过 2000000。 */
  traces: {
    /** [t, x, y]：毫秒与像素，相对运动起点；首点必须是 [0,0,0]，t 单调不减，末点为点击位置且距起点 ≥1px；2..10000 点。 */
    points: [number, number, number][];
    /** 元数据（试次 id），不参与计算。 */
    id?: unknown;
    /** 元数据（录制时的目标宽度），不参与计算。 */
    w?: unknown;
    /** 元数据（录制时的移动时间），不参与计算。 */
    mt?: unknown;
  }[];
  /** 建库来源元数据，任意 JSON，不校验、不使用。 */
  source?: unknown;
}
/**
 * 回放选项：从已注册的库里挑一条距离（±25%）与方向（±30°）相近的真人轨迹，按新起止点变换后输出。
 */
export interface MouseReplayOptions {
  /** input.loadTraceLibrary 返回的库 id；未知或已被淘汰抛 TypeError（零距离时也校验）。 */
  library: string;
  /** 没有相近轨迹时的处理：'synthetic'（缺省，退回 profile 或缺省算法，结果与不带 replay 相同）或 'error'（抛 TypeError）。 */
  fallback?: 'synthetic' | 'error';
}
export interface MousePathOptions {
  /**
   * uint32整数0..4294967295；省略从安全随机源取一次；种子经fmix32打散后驱动局部LCG，固定输入/seed可复现。
   */
  seed?: number;
  /**
   * 控制点法向最大偏移，非负有限CSS像素；0为直线（仍有亚像素抖动），省略min(120,max(2,端点距离×0.25))。
   */
  spreadOverride?: number;
  /**
   * 平均速度px/ms，正有限数；总时长=弧长/moveSpeed（过冲修正段按一半速度）；省略按Fitts定律随距离计算；自然时长超过86400000000ms拒绝。
   */
  moveSpeed?: number;
  /**
   * 总逻辑时长毫秒，有限0..86400000000；省略用自然时长。显式值决定总时长，帧距仍约16.7ms（超过9000帧时按比例放大），末点时间精确等于它；不能掩盖自然时长超限。
   */
  durationMs?: number;
  /**
   * Fitts 公式中的目标宽度 W（px），(0, 10000]；省略用 profile.fitts.defaultWidth，没有 profile 时 32。只影响 profile 合成与回放的时长缩放。
   */
  targetWidth?: number;
  /**
   * 个人鼠标参数；给出后按 profile 合成（与 spreadOverride 互斥，可与 moveSpeed/durationMs/targetWidth 同用）。显式 null 拒绝。
   */
  profile?: MouseProfile;
  /**
   * 回放真人轨迹；与 spreadOverride、moveSpeed 互斥，可与 profile（时间缩放与兜底）、durationMs、seed 同用。显式 null 拒绝。
   * 生成的点列与合成轨迹一样按虚拟时钟推进，不真实等待。
   */
  replay?: MouseReplayOptions;
}
/**
 * 轨迹点；继承根视口x/y，时间偏移非负单调。screenX/screenY仅供显式mouseMove成对提供，generatePath不生成它们。
 */
/**
 * input.wheel的一格滚轮输入。
 */
export interface WheelStep {
  /**
   * 横向滚动量，CSS像素（deltaMode=0），正值向右；省略为0；必须是有限数。
   */
  deltaX?: number;
  /**
   * 纵向滚动量，CSS像素（deltaMode=0），正值向下；省略为0；Windows Chrome滚一格通常为100。
   */
  deltaY?: number;
  /**
   * 相对本次调用开始的逻辑毫秒偏移，必须非负且沿数组单调不减，不是Unix时间。
   */
  timeOffsetMs: number;
}
export interface MousePathPoint extends MousePosition {
  /**
   * 相对此轨迹起点的逻辑毫秒偏移，必须非负且沿数组单调，不是Unix时间。
   */
  timeOffsetMs: number;
  /**
   * 可选屏幕横坐标，必须与screenY成对；不由轨迹生成器自动推断。
   */
  screenX?: number;
  /**
   * 可选屏幕纵坐标，必须与screenX成对。
   */
  screenY?: number;
}
/**
 * Node宿主的Page原生控制入口；普通操作沿本Page FIFO，不阻塞其他Page独立推进。不是页面huaibao所有方法的逐项镜像；只使用此处声明的宿主签名。
 */
export interface HuaibaoControls {
  /**
   * 当前会话网络控制对象；reset替换，旧引用退休后不可继续用于新会话。
   */
  network: HuaibaoNetwork;
  /**
   * 自有Worker后端的宿主通知集合；不是通用Worker构造器。
   */
  workers: {
    /**
     * 命中/未知宽度通知；需workerBackends.fileChecksum为native，不改变网页原消息格式。
     */
    fileChecksum: HuaibaoFileChecksum;
  };
  /**
   * 读取本Page jar全部有效Cookie，包含第三方域和HttpOnly。
   * @param options 省略或domain:null返回全量；domain按规范化后精确域匹配，忽略开头点，不是后缀通配。
   * @returns Cookie快照数组，无匹配为[]。
   * @throws 非法域名/关闭Page使Promise拒绝；不授予网页读取HttpOnly的权限。
   */
  cookies(options?: {
    /**
     * 可省略/null为全量；否则域名或IP，规范化后精确匹配存储域，不跨其他Page的jar。
     */
    domain?: string | null;
  }): Promise<HuaibaoCookie[]>;
  /**
   * 批量写入简洁Cookie字符串。
   * @param cookie 例如a=1; b=2；分号分隔普通当前主机会话Cookie，不是Set-Cookie属性行。
   * @returns 原生成功接收的Cookie条目数。
   * @throws 非字符串、非法批次/域策略或关闭Page拒绝，整批校验失败不部分写入。
   * @remarks 已在HTTP(S)页则立即写当前主机，Path=/；空白页暂存并在首次HTTP(S)goto发送前绑定，之后cookies可读回。
   */
  setCookie(cookie: string): Promise<number>;
  /**
   * 读取当前主文档HTML。
   * @returns HTML字符串，可在pause期间读取；不是包含所有iframe内容的合并快照。
   * @throws 关闭或原生读取错误使Promise拒绝。
   */
  dom(): Promise<string>;
  /**
   * 在任务边界暂停本Page而不销毁。
   * @returns {paused:true}，重复暂停幂等。
   * @throws 活动时钟事务或Worker不能到达边界时拒绝并保留/恢复原状态。
   * @remarks 暂停timer/事件交付及新HTTP发送，已发HTTP可完成传输但延后交付；保留DOM/Cookie可读，不中断正在执行的JS。
   */
  pause(): Promise<{
    /**
     * 暂停完成后固定true；区别于clock.frozen。
     */
    paused: true;
  }>;
  /**
   * 恢复由Page pause暂停的活动。
   * @returns {paused:false}，重复恢复幂等。
   * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
   * @remarks 保留暂停前时钟速率及剩余timer延迟，不是推进虚拟时钟；普通goto/evaluate恢复可用。
   */
  resume(): Promise<{
    /**
     * 恢复完成后固定false，不说明逻辑时钟是否仍冻结。
     */
    paused: false;
  }>;
  /**
   * 宿主WebIDL配置入口；调用主Window原生实现，不通过注入JS重写标准原型模拟核心能力。
   */
  webidl: {
    /**
     * 在当前主Window运行同步WebIDL配置函数体。
     * @param source JS函数体字符串，体内可使用webidl参数访问huaibao.webidl；闭包不跨ABI。
     * @returns 同步配置完成后resolve(undefined)。
     * @throws 非字符串、执行异常、关闭/暂停Page使Promise拒绝。
     * @remarks 导航更换Realm后需重新安装；需要导航前各Window配置应使用已注册addInitScript。
     */
    run(source: string): Promise<void>;
  };
  /**
   * 逻辑时钟控制；范围是本Page参与者，与主Window的timers列表范围不同；不加速真实IO或JS本身。
   */
  clock: {
    /**
     * 冻结本Page逻辑读数。
     * @returns ClockState快照。
     * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
     * @remarks 不等同pause；不把freeze当作取消正在执行的advance，也不代表禁用了自动推进。
     */
    freeze(): Promise<ClockState>;
    /**
     * 恢复逻辑时钟按真实时间运行。
     * @returns 恢复后的ClockState。
     * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
     * @remarks 先await推进事务结束再调用；不补跑shift已丢弃任务。
     */
    resume(): Promise<ClockState>;
    /**
     * 只读查询逻辑时钟状态。
     * @returns ClockState快照，不推进或恢复时间。
     * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
     */
    state(): Promise<ClockState>;
    /**
     * 快速推进虚拟时长并执行到期任务和微任务。
     * @param ms 有限0..86400000000逻辑毫秒，可为小数；建议number，不是真实等待时长。
     * @param options 任务/真实期限预算，省略10000任务和5000ms。
     * @returns 实际逻辑now、advancedMs、原生任务数tasks及frozen:true。
     * @throws 时长/预算错误、与shift/advance/输入事务冲突、预算或真实超时使Promise拒绝。
     * @remarks 不合并/丢弃回调；成功保持冻结；网络/CPU仍需实际完成。时钟推进事务每Page互斥。
     */
    advance(ms: number, options?: ClockAdvanceOptions): Promise<{
      /**
       * 推进结束的逻辑Unix毫秒。
       */
      now: number;
      /**
       * 本次实际推进的逻辑毫秒量，不是宿主耗时。
       */
      advancedMs: number;
      /**
       * 推进时执行的原生任务数量，非仅JS timer/微任务或Worker ACK数量。
       */
      tasks: number;
      /**
       * 成功结束固定true，不自动恢复真实时间。
       */
      frozen: true;
    }>;
    /**
     * 只向前拨逻辑读数，并丢弃到期Window timer历史轮次。
     * @param ms 有限0..86400000000逻辑毫秒，可为小数。
     * @returns ClockShiftResult，成功后冻结。
     * @throws 非法时长、计数/期限错误或与advance/shift事务冲突使Promise拒绝。
     * @remarks 不执行跳过的回调且不补跑；Worker/input/RAF/idle等队列不丢，后续需要执行的周期仍须显式advance。
     */
    shift(ms: number): Promise<ClockShiftResult>;
  };
  /**
   * 当前主Window用户setTimeout/setInterval控制；不自动操作iframe/Worker，也不包含内部生命周期任务。
   */
  timers: {
    /**
     * 列出主Window用户timer。
     * @returns 按ID升序的TimerState数组，空时[]。
     * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
     */
    list(): Promise<TimerState[]>;
    /**
     * 暂停一个用户timer并保留剩余延迟。
     * @param id 主Window timer有限整数ID，1..4294967295。
     * @returns 原生是否暂停了匹配记录的boolean。
     * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
     * @remarks 不抢占正在执行的回调，暂停期间轮次不补跑。
     */
    pause(id: number): Promise<boolean>;
    /**
     * 恢复一个已暂停timer。
     * @param id 同一主Window timer ID。
     * @returns 原生是否恢复了匹配记录的boolean。
     * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
     * @remarks 先等待保存的剩余延迟，interval再按原周期继续。
     */
    resume(id: number): Promise<boolean>;
    /**
     * 清除一个主Window用户timer。
     * @param id 同Realm的timer ID。
     * @returns 是否清除了匹配记录；无匹配false。
     * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
     * @remarks 不能撤销已执行回调的副作用。
     */
    clear(id: number): Promise<boolean>;
    /**
     * 暂停主Window全部用户timer。
     * @returns 原生报告的本次处理数量，不代表页面只有这些任务。
     * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
     */
    pauseAll(): Promise<number>;
    /**
     * 恢复主Window全部已暂停用户timer。
     * @returns 原生报告的本次处理数量。
     * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
     */
    resumeAll(): Promise<number>;
    /**
     * 清除主Window全部用户timer。
     * @returns 本次清除数量；不删除Worker/内部任务。
     * @throws 非法JSON可能同步抛TypeError；原生执行异常、Page关闭/暂停/重置状态使Promise拒绝。
     */
    clearAll(): Promise<number>;
  };
  /**
   * 原生输入与轨迹；Node宿主此声明使用CSS selector字符串，不等同页面入口可传Element的签名。依赖几何的定位需可用布局。
   */
  input: {
    /**
     * 按给定轨迹进行原生鼠标移动。
     * @param points 根视口坐标及单调timeOffsetMs数组，可成对给screen坐标。
     * @returns 原生执行结果JSON，不承诺Node侧DOM对象身份。
     * @throws 非法点/期限、时钟事务冲突、布局或执行超时等使调用抛错/Promise拒绝。
     * @remarks 真实派发输入并推进逻辑时间，不只是返回轨迹；与advance共用Page时钟事务。
     */
    mouseMove(points: MousePathPoint[]): Promise<JsonValue>;
    /**
     * 只生成原生鼠标轨迹，不派发事件。
     * @param from 有限根视口CSS起点，可负。
     * @param to 有限根视口CSS终点，可负。
     * @param options 可省略；seed/速度/偏移/时长规则见MousePathOptions。
     * @returns MousePathPoint数组，生成器不附screen字段。
     * @throws 非法形状、自然时长超限、非有限数或未知选项拒绝。
     * @remarks 无输入/时钟副作用，固定输入和seed可复现。拟人特征：Fitts时长、钟形速度、约16.7ms帧采样、中间点整数像素且不重复、长距离约35%概率过冲再修正。
     */
    generatePath(from: MousePosition, to: MousePosition, options?: MousePathOptions): Promise<MousePathPoint[]>;
    /**
     * 生成轨迹后按原生移动流程执行。
     * @param from 根视口CSS起点。
     * @param to 根视口CSS终点。
     * @param options 可复现轨迹参数，省略自动生成。
     * @returns 原生移动结果JSON。
     * @throws 参数/布局/预算错误及活动时钟事务冲突使调用失败。
     */
    mouseMoveTo(from: MousePosition, to: MousePosition, options?: MousePathOptions): Promise<JsonValue>;
    /**
     * 按CSS选择器定位元素并执行原生点击输入。
     * @param selector 当前Page原生查询可解析的CSS selector；宿主不接受直接传Node/Element。
     * @returns 原生点击结果JSON。
     * @throws 未匹配、不可定位、关闭布局或执行异常使调用拒绝。
     * @remarks 依赖原生几何和输入流程，不等于Element.click或JS dispatchEvent；不自行合并pointerdown/up/click为同一脚本事件。定位规则：鼠标当前位置已命中目标时原地点击（不滚动、不补mousemove）；否则按最小距离滚入视口（已可见不滚），移到可见矩形中心再点击。
     */
    click(selector: string): Promise<JsonValue>;
    /**
     * 按选择器定位并按下原生指针。
     * @param selector 用于定位目标的CSS selector。
     * @returns 原生按下结果JSON；之后需pointerUp完成释放。
     * @throws 非法选择器、无目标/几何、当前输入状态或执行错误拒绝。
     * @remarks 定位规则同click：鼠标已在目标上则原地按下；否则按最小距离滚入视口后移到中心按下。先用mouseMoveTo移入元素可避免瞬移。
     */
    pointerDown(selector: string): Promise<JsonValue>;
    /**
     * 释放当前按下的原生指针。
     * @param selector 可选目标CSS selector；省略沿原生当前输入/命中状态，不用空字符串代替省略。
     * @returns 原生释放结果JSON。
     * @throws 目标/输入状态、时钟事务或执行错误拒绝。
     * @remarks 不会撤销此前按下事件；按住时间可用clock推进，但需await事务结束后再释放。给出目标时定位规则同click：鼠标已在目标上则原地释放，否则保持按压移到目标中心再释放。
     */
    pointerUp(selector?: string): Promise<JsonValue>;
    /**
     * 在原生鼠标当前位置按逻辑时间派发滚轮。
     * @param steps 1..10000项有序滚轮步；位置取上一次原生鼠标输入的终点，从未输入过为根视口(0,0)，不移动鼠标。
     * @returns 原生推进结果JSON（now/advancedMs/tasks/frozen），完成后保持冻结，需要时clock.resume。
     * @throws 非数组、项数越界、缺timeOffsetMs、未知字段、非有限数或偏移倒序抛错；推进事务冲突、布局或执行失败使Promise拒绝，已发生的滚动不回滚。
     * @remarks 派发trusted WheelEvent（deltaMode=0）；未被preventDefault时由引擎瞬时滚动最近可滚容器并派生scroll事件，无平滑动画、不派发旧式mousewheel。
     */
    wheel(steps: WheelStep[]): Promise<JsonValue>;
    /**
     * 注册回放库，供 generatePath/mouseMoveTo 的 replay.library 使用。
     * @param library build-library.mjs 生成的库对象（不要传文件路径；先读文件再 JSON.parse）。
     * @returns 库 id（`trace-library-<序号>`）。
     * @throws 结构或数值不合法使 Promise 拒绝（TypeError）。
     * @remarks 注册表为进程级：同一 Core 进程内所有 Page 共用，加载一次即可在其它 Page 使用；最多保留 8 个，超出淘汰最久未使用的。不派发事件、不推进时钟。
     */
    loadTraceLibrary(library: TraceLibrary): Promise<string>;
  };
}
/**
 * 独立Page宿主句柄；同Page操作FIFO，不同Page独立推进。evaluate不把Node闭包或DOM身份传入V8；使用完先close本Page，共享Browser由池外层统一关闭。
 */
export interface Page {
  /**
   * 当前Page原生扩展控制集合；reset保持Page句柄但替换network/fileChecksum会话对象，旧订阅须退休。
   */
  readonly huaibao: HuaibaoControls;
  /**
   * 登记初始化脚本；target包含页面时立即在当前主页面和已加载的iframe执行一次。
   * @param source 完整JavaScript源码字符串；函数须自行调用，闭包不能从Node捕获。
   * @param options.target 执行范围，默认`page`：
   * - `page`：主页面和iframe；window.open弹窗共用打开者的原型，原型hook直接有效，不重复执行；
   * - `worker`：Dedicated（含blob、module、嵌套）和首次启动的Shared Worker，登记时只检查语法；
   * - `all`：以上全部。Worker中没有window/document，共用脚本请用self并自行判断。
   * @returns 登记和当前文档执行完成后resolve(undefined)。
   * @throws 参数、语法或当前主页面执行错误使Promise拒绝；关闭/暂停/重置状态可能拒绝。
   * @remarks 须在goto前await；之后在页面或Worker自己的脚本之前执行同步部分，异步后续不构成屏障。Service Worker不执行；reset后需重新登记。
   */
  addInitScript(source: string, options?: { target?: 'page' | 'worker' | 'all' }): Promise<void>;
  /**
   * 以浏览器身份导航当前Page，等同在地址栏输入网址。
   * @param url 目标URL字符串，只接受HTTP/HTTPS或about:blank；本地响应请用resources.local等配置。
   * @param options 可省略；仅接受referrerPolicy:no-referrer，其余选项拒绝。
   * @returns 原生导航JSON结果（最终地址），不保证业务应用全部timer/异步工作已完成。
   * @throws 非法参数、网络错误、beforeParse拒绝及关闭/暂停状态使Promise拒绝；文档已提交后超过本Page超时（默认60000毫秒，见setDefaultTimeout）未complete时拒绝，Page仍可用；主文档响应迟迟不到时在超时+5秒硬截止关闭本Page，错误以“; Page closed”结尾。
   * @remarks 请求不发Referer，Sec-Fetch-Site为none并带Sec-Fetch-User:?1，新文档document.referrer为空；目标与当前文档URL相同时替换当前历史条目，history.length不增长。要模拟“从当前页跳转”，在page.evaluate里执行location.href赋值。等待此前登记的必要订阅屏障；observe回调可见正文不等于解析前拦截。独立Page不互相串行等待。
   */
  goto(url: string, options?: {
    /**
     * 只接受no-referrer。goto已一律不发Referer，该选项与省略等价，不再改变行为。
     */
    referrerPolicy?: 'no-referrer';
  }): Promise<JsonValue>;
  /**
   * 保留宿主Page句柄，替换为干净会话。
   * @param options 省略沿最近成功配置；显式顶层字段覆盖，rendering仅合并给定成员，其他对象按原有顶层规则替换。
   * @returns 新会话建立且旧订阅退休后resolve(undefined)。
   * @throws 配置校验失败保留旧会话；若旧会话释放阶段失败，句柄可能失效，须关闭后重新创建；关闭/重置中拒绝。
   * @remarks 清旧DOM/Cookie/存储、任务、初始化脚本和缓存分区；完成后再使用，重新取network/fileChecksum，重新登记初始化脚本及订阅；不承诺比销毁重建更快或清空进程共享资产缓存。
   */
  reset(options?: Partial<PageOptions>): Promise<void>;
  /**
   * 在当前主Window运行源码并等待可序列化结果。
   * @param script JavaScript源码字符串；可写立即调用函数/Promise表达式，不传Node闭包。
   * @returns 普通JSON快照，或根级undefined/BigInt/NaN/Infinity/-0等特值；不跨引擎保留DOM/函数身份。
   * @throws 非字符串、脚本异常/序列化失败及关闭/暂停状态拒绝；返回的Promise超过本Page超时未完成时拒绝，Page仍可用。
   * @remarks 同Page FIFO；长JS占用本Page，虚拟时钟不能免除真实CPU；需DOM对象时在页面内继续操作后再转普通值。同步脚本卡住超过“超时+5秒”时只关闭本Page（错误信息以“; Page closed”结尾），同Browser其他Page不受影响。
   */
  evaluate(script: string): Promise<JsonValue | undefined | bigint>;
  /**
   * 设置本Page之后提交的操作超时。
   * @param ms 整数毫秒，范围1..86400000；省略调用时默认60000。
   * @returns 无返回值，立即生效于之后提交的goto/evaluate/addInitScript/reset/huaibao等操作，已提交的操作沿用提交时的值。
   * @throws ms不是范围内整数时同步抛TypeError，原设置不变。
   * @remarks 软超时：evaluate/huaibao返回的Promise、goto在文档提交后等待complete超过ms时拒绝本次调用，Page仍可继续使用。硬截止：renderer被同步脚本卡住或goto主文档迟迟不到，超过ms+5000毫秒仍未完成时，只关闭本Page并拒绝其排队操作，错误以“; Page closed”结尾，之后close()直接resolve；同Browser其他Page与engine不受影响。不影响network.nextRequest等独立控制通道自己的timeoutMs。
   */
  setDefaultTimeout(ms: number): void;
  /**
   * 幂等取消并关闭本Page，释放所属会话资源。
   * @returns 关闭完成后resolve(undefined)，重复返回同一关闭过程。
   * @throws 原生取消/销毁失败使Promise拒绝。
   * @remarks 等待已有reset收尾，旧网络/搜索监听退休；不关闭共享Browser其他Page，不保证OS RSS立即归零。
   */
  close(): Promise<void>;
}
/** @moli-dev-start */
/**
 * 仅开发包提供的当前Core库进程级计数，不是本Browser专属，也不是完整OS内存统计。release声明/入口均移除。
 */
export interface RuntimeStats {
  /**
   * 当前Core库存活engine句柄数，包含调用者和其他Browser。
   */
  liveEngineHandles: number;
  /**
   * 当前Core库登记的V8 isolate数，包含Page/JS Worker等登记对象；不是线程数。
   */
  registeredIsolates: number;
  /**
   * 可选Rust分配追踪的快照；tracking为false时其他计数字段可省略，不代表没有原生分配。
   */
  rustAllocations: {
    /**
     * 当前产物是否提供分配追踪；false时不可按缺字段当0解释。
     */
    tracking: boolean;
    /**
     * 追踪器记录的当前请求存活字节，不含所有V8/系统/GPU内存，不是RSS。
     */
    requestedLiveBytes?: number;
    /**
     * 追踪器历史请求峰值字节，不等于当前存活量或OS进程峰值。
     */
    requestedPeakBytes?: number;
    /**
     * 追踪范围累计分配字节，不是当前未释放字节。
     */
    allocatedBytes?: number;
    /**
     * 追踪范围累计释放字节；不证明分配器已把全部页面交还OS。
     */
    freedBytes?: number;
  };
}
/**
 * 开发V8 CPU采样节点；id只在该profile中唯一，跨isolate合并必须保留isolateId。
 */
export interface CpuProfileNode {
  /**
   * 当前profile中的节点编号。
   */
  id: number;
  /**
   * 该节点自身被采中的次数，不含子树汇总，也不直接等于CPU百分比。
   */
  hitCount: number;
  /**
   * V8提供的函数/源码定位，不是CDP会话对象。
   */
  callFrame: {
    /**
     * 函数名；匿名或原生帧可能为空/特殊名称。
     */
    functionName: string;
    /**
     * 当前isolate中的数值脚本编号，不是CDP session或全进程唯一脚本ID。
     */
    scriptId: number;
    /**
     * 脚本URL/来源名，可为空；不保证磁盘上存在同名文件。
     */
    url: string;
    /**
     * 从0开始的源码行号，-1表示没有源码位置。
     */
    lineNumber: number;
    /**
     * 从0开始的源码列号，-1表示没有源码位置。
     */
    columnNumber: number;
  };
  /**
   * 可选子节点ID数组；缺省/空表示没有记录子节点，不跨其他profile索引。
   */
  children?: number[];
  /**
   * 可选源码行采样分布；没有源码/采样位置时可能缺省，不等于按行精确计时。
   */
  positionTicks?: {
    /**
     * V8报告的源码行号原值；不要未经转换与callFrame的0起点混用。
     */
    line: number;
    /**
     * 该行关联的采样计数，非毫秒。
     */
    ticks: number;
  }[];
}
/**
 * 开发V8原始CPU profile数据；时间均微秒，样本权重不是OS线程CPU耗时，不包含全部原生热点归因。
 */
export interface CpuProfileData {
  /**
   * 当前profile的节点列表，按id解析children/samples引用。
   */
  nodes: CpuProfileNode[];
  /**
   * V8采样开始单调时间，单位微秒，不是Unix毫秒。
   */
  startTime: number;
  /**
   * V8采样结束单调时间，单位微秒。
   */
  endTime: number;
  /**
   * 逐样本节点ID，须在本profile nodes内解析。
   */
  samples: number[];
  /**
   * 逐样本时间间隔，单位微秒；不当作每个函数独立CPU时间。
   */
  timeDeltas: number[];
}
/**
 * 开发CPU采样按isolate分组的结果；配合dataLoss判断完整性，不与WPR/WPA的原生线程热点证据混为一项。
 */
export interface CpuProfileResult {
  /**
   * 各登记isolate采样数组；生命周期结束/预算限制可能使结果不完整。
   */
  profiles: {
    /**
     * Core登记的isolate标识，不等于Page句柄或Worker数字ID。
     */
    isolateId: number;
    /**
     * 该isolate记录的采样数量；不是timer/task执行数量。
     */
    samples: number;
    /**
     * 该isolate的CpuProfileData数据。
     */
    profile: CpuProfileData;
  }[];
  /**
   * 是否因采样预算/生命周期出现缺失；true时不能声称完整覆盖。
   */
  dataLoss: boolean;
}
/** @moli-dev-end */
/**
 * 已加载Core库的宿主engine控制器；可拥有多个独立Page/isolate和各自FIFO。业务池可共享Browser，任务finally只关自己的Page，池结束才统一close。
 */
export interface Browser {
  /**
   * 按配置创建独立Page。
   * @param options 普通有限JSON，省略各字段默认；路径以baseDir为基准，身份/堆上限只取顶层字段。
   * @returns 可导航/执行的Page句柄。
   * @throws 非法JSON/路径/指纹/套件/原生配置或已关闭Browser使Promise拒绝。
   * @remarks 每Page有独立cookie/会话及运行队列；共享Browser不等于共享一个JS isolate。新配置应在newPage/reset给出。
   */
  newPage(options?: PageOptions): Promise<Page>;
  /**
   * 切换当前Core库共享本地资产的读取代际。
   * @returns 切换完成后resolve(undefined)。
   * @throws 关闭Browser或原生资产错误使Promise拒绝。
   * @remarks 后续创建/reset按需使用新代；不主动遍历所有文件、不热改已有Page、不清空网络缓存目录。
   */
  refreshAssets(): Promise<void>;
  /** @moli-dev-start */
  /**
   * 开发包读取当前Core库全局运行计数。
   * @returns RuntimeStats快照，含调用者自身及其他Browser。
   * @throws release包没有此方法；关闭或原生诊断错误拒绝。
   * @remarks 不是当前Page堆/OS RSS；不可将isolate减少直接当全部native内存回收。
   */
  runtimeStats(): Promise<RuntimeStats>;
  /**
   * 仅开发Browser暴露的宿主诊断入口；release包在生成时移除此属性，不依赖CDP。
   */
  readonly huaibao: {
    /**
     * 开发诊断集合；不自动开启采样，不是页面内huaibao的镜像。
     */
    diagnostics: {
      /**
       * 开发DLL的V8 CPU采样控制；同一Core库在进程内共享一次会话，先start再运行业务，最后stop。
       */
      cpu: {
        /**
         * 开启当前Core库一次开发V8 CPU采样。
         * @returns {started:true}；成功后再执行被测业务。
         * @throws 已有采样/原生预算或生命周期错误拒绝，release没有此入口。
         * @remarks 默认关闭，测量结束须stop；不代表已采集所有Rust/系统线程热点。
         */
        start(): Promise<{
          /**
           * 成功开始采样固定true；不是完成采样或后台CPU利用率。
           */
          started: true;
        }>;
        /**
         * 停止开发CPU采样并取回结果。
         * @returns 按isolate分组的CpuProfileResult；须检查dataLoss。
         * @throws 未启动、关闭/失效或原生采样错误拒绝，release不提供。
         * @remarks 先stop再关闭Browser；可将profile保存供分析，但不是原生CPU完整栈采样。
         */
        stop(): Promise<CpuProfileResult>;
      };
    };
  };
  /** @moli-dev-end */
  /**
   * 幂等关闭Browser及其全部所属Page。
   * @returns 所属操作取消/收尾和engine销毁后resolve(undefined)。
   * @throws 原生控制/关闭错误使Promise拒绝。
   * @remarks 此操作会影响共享Browser中的其他任务，勿放入每个业务Page的finally；新操作在开始关闭后拒绝。
   */
  close(): Promise<void>;
}
/**
 * 加载指定Core动态库并创建Node宿主Browser。
 * @param options 省略{}；仅支持libraryPath。需要匹配的huaibao.node和Core ABI，Node >=22。
 * @returns Browser控制句柄。
 * @throws 非法配置、库缺失/加载失败/ABI不匹配/engine初始化失败使返回Promise拒绝。
 * @remarks 只管理原生Core，不启动Chrome/CDP。库路径优先显式参数、MOLI_EMBED_LIBRARY、包内build库；开发版缺包内库可回退工作区release再quick-dev，正式包不回退工作区。使用后await browser.close。
 */
export function createBrowser(options?: {
  /**
   * 可选DLL/so/dylib路径；相对Node进程cwd解析。优先于MOLI_EMBED_LIBRARY；省略时按当前构建包策略寻找huaibao.dll/libhuaibao.so/libhuaibao.dylib。
   */
  libraryPath?: string;
}): Promise<Browser>;
