use std::sync::Arc;

use crate::{
    DocumentActivity, EmulatedIdleOverride, EmulatedMediaOverrides, NavigatorOverrides,
    ViewportSurface,
};

/// Target settings installed before a Document starts executing scripts.
///
/// HTML creation, streaming creation and prepared-document commit carry the
/// same snapshot. Live Page commands update these values independently of
/// immutable browser startup configuration and document response metadata.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DocumentSettings {
    pub script_execution_disabled: bool,
    /// Target emulation contribution; startup scrollbar hiding remains separate.
    pub scrollbars_hidden: bool,
    pub bypass_content_security_policy: bool,
    pub emulated_media: EmulatedMediaOverrides,
    pub idle_override: Option<EmulatedIdleOverride>,
    pub navigator_overrides: NavigatorOverrides,
    pub viewport_surface: Option<ViewportSurface>,
    pub document_activity: DocumentActivity,
    /// 所属 Realm 的浏览器可见堆上限；仅改可见值，不扩大 V8 实际堆，None 使用真实上限。
    pub memory_heap_size_limit: Option<u64>,
    /// 当前Page创建Dedicated Worker时的可选计数目标；缺省不填充，保留原生API。
    pub worker_global_count: Option<u32>,
    /// 已解析的Page后端；初始None由renderer选择并保存，后续文档继承具体值。
    pub canvas_backend: Option<moli_browser_profile::CanvasBackend>,
    /// 统一宿主显式设置音频计算开关；None留给基础原生Rust调用，默认原生。
    pub audio_rendering: Option<bool>,
    /// Page计算策略；子文档复制，默认保留所有原生计算。
    pub rendering: moli_browser_profile::PageRenderingOptions,
    /// 创建Document后自动推进逻辑时钟；已登记未完成网络资源时不跨过网络边界。
    pub auto_advance_clock: bool,
    /// 当前顶层文档是否允许提交固定的自有文件校验任务。
    pub native_file_checksum: bool,
    /// 可选的纯Rust宿主通知；页面上下文不暴露此句柄，克隆设置时保持同一Page订阅。
    pub file_checksum_observer: Option<crate::NativeFileChecksumObserver>,
    /// Page创建时冻结的国家环境；子Realm、popup和Worker从所属Page复制，不在脚本层注入。
    pub country_environment: Option<std::sync::Arc<moli_browser_profile::PageEnvironmentSnapshot>>,
    /// Optional immutable Huaibao profile carried into the document Realm.
    pub huaibao_fingerprint_profile: Option<Arc<moli_browser_profile::HuaibaoFingerprintProfile>>,
}

impl DocumentSettings {
    /// 设置当前文档创建快照使用的 Huaibao profile；参数为不可变 profile 快照，后续 Realm 只能读取该值；不会修改既有 Navigator/Window 配置。
    pub fn set_huaibao_fingerprint_profile(
        &mut self,
        profile: Option<Arc<moli_browser_profile::HuaibaoFingerprintProfile>>,
    ) {
        self.huaibao_fingerprint_profile = profile;
    }
}
