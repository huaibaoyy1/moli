use super::ScriptVm;
use moli_page_types::{
    DocumentActivity, DocumentSettings, EmulatedIdleOverride, EmulatedMediaOverrides,
    LayoutConfiguration, NavigatorOverrides, ViewportSurface,
};

/// 从当前 Realm 的私有 profile 快照读取一个顶层分区；没有 profile、分区或对象形状不符时返回 None。
pub(crate) fn huaibao_profile_section<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    section: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let profile = crate::fingerprint_profile::profile(scope)?;
    crate::fingerprint_profile::value(scope, profile.section(section)?)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocumentSettingsApplication {
    Bootstrap,
    Live,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocumentSettingEffect {
    /// Native values are installed; queued rendering updates publish later.
    Deferred,
    /// Geometry must be current before a live setting command is acknowledged.
    PublishLayout,
}

/// A single target setting. Borrowed values avoid cloning a whole snapshot
/// when a live command changes one property.
#[derive(Clone, Copy)]
pub(crate) enum DocumentSetting<'a> {
    ScriptExecutionDisabled(bool),
    ScrollbarsHidden(bool),
    BypassContentSecurityPolicy(bool),
    EmulatedMedia(&'a EmulatedMediaOverrides),
    IdleOverride(Option<EmulatedIdleOverride>),
    NavigatorOverrides(&'a NavigatorOverrides),
    ViewportSurface(Option<ViewportSurface>),
    DocumentActivity(DocumentActivity),
}

impl DocumentSetting<'_> {
    pub(crate) fn retain_in(self, settings: &mut DocumentSettings) {
        match self {
            Self::ScriptExecutionDisabled(value) => settings.script_execution_disabled = value,
            Self::ScrollbarsHidden(value) => settings.scrollbars_hidden = value,
            Self::BypassContentSecurityPolicy(value) => {
                settings.bypass_content_security_policy = value
            }
            Self::EmulatedMedia(value) => settings.emulated_media = value.clone(),
            Self::IdleOverride(value) => settings.idle_override = value,
            Self::NavigatorOverrides(value) => settings.navigator_overrides = value.clone(),
            Self::ViewportSurface(value) => settings.viewport_surface = value,
            Self::DocumentActivity(value) => settings.document_activity = value,
        }
    }
}

impl ScriptVm {
    /// 读取Page主Realm的具体后端；无参数，返回选择，作用域建立失败报错；导航快照须保存该值而非再次随机。
    pub(crate) fn selected_canvas_backend(&mut self) -> anyhow::Result<moli_browser_profile::CanvasBackend> {
        self.with_default_context_scope(|scope, _| { let global = scope.get_current_context().global(scope); Ok(crate::canvas_backend::for_object(scope, global)) })
    }

    /// Installs every setting before document-start scripts. Keep this
    /// destructure exhaustive so a new snapshot field must gain native setup.
    pub(crate) fn initialize_document_settings(
        &mut self,
        settings: &DocumentSettings,
        layout: LayoutConfiguration,
    ) -> anyhow::Result<()> {
        let zone = settings.country_environment.as_ref().and_then(|value| value.time_zone()).map(std::sync::Arc::<str>::from);
        let locale = settings.country_environment.as_ref().and_then(|value| value.locale()).map(std::sync::Arc::<str>::from);
        self.page_clock().set_timezone(zone.clone());
        self.page_clock().set_locale(locale.clone());
        self.with_default_context_scope(|scope, _| {
            crate::context_bootstrap::date_locale_runtime::install(scope, zone, locale)?;
            crate::fingerprint_profile::install(scope, settings.huaibao_fingerprint_profile.clone());
            crate::worker::global_count::install(scope, settings.worker_global_count);
            crate::context_bootstrap::huaibao::set_file_checksum_enabled(scope, settings.native_file_checksum, settings.file_checksum_observer.clone());
            crate::canvas_backend::install(scope, settings.canvas_backend)?;
            crate::audio_rendering::install(scope, settings.audio_rendering.unwrap_or(true));
            crate::page_rendering::install(scope, settings.rendering);
            crate::context_bootstrap::install_memory_heap_size_limit(scope, settings.memory_heap_size_limit);
            Ok(())
        })?;
        self.initialize_native_document_settings(settings, layout)
    }

    /// 安装无需进入V8的初始设置；settings/layout为完整快照和布局策略，成功返回空，设置失败透传；已持有scope的弹窗须先在该scope安装profile/memory/SAB。
    pub(crate) fn initialize_native_document_settings(&mut self, settings: &DocumentSettings, layout: LayoutConfiguration) -> anyhow::Result<()> {
        let DocumentSettings {
            script_execution_disabled,
            scrollbars_hidden,
            bypass_content_security_policy,
            emulated_media,
            idle_override,
            navigator_overrides,
            viewport_surface,
            document_activity,
            memory_heap_size_limit: _,
            worker_global_count: _,
            canvas_backend: _,
            audio_rendering: _,
            rendering,
            huaibao_fingerprint_profile: _,
            auto_advance_clock,
            native_file_checksum: _,
            file_checksum_observer: _,
            country_environment: _,
        } = settings;
        self._context_host.borrow_mut().set_rendering(*rendering);
        self.renderer_document_isolate.page_clock().set_auto_advance_enabled(*auto_advance_clock);
        for setting in [
            DocumentSetting::ScriptExecutionDisabled(*script_execution_disabled),
            DocumentSetting::BypassContentSecurityPolicy(*bypass_content_security_policy),
            DocumentSetting::EmulatedMedia(emulated_media),
            DocumentSetting::IdleOverride(*idle_override),
            DocumentSetting::NavigatorOverrides(navigator_overrides),
            DocumentSetting::ViewportSurface(*viewport_surface),
            DocumentSetting::DocumentActivity(*document_activity),
            DocumentSetting::ScrollbarsHidden(*scrollbars_hidden),
        ] {
            let application = DocumentSettingsApplication::Bootstrap;
            let effect = self.apply_document_setting(setting, layout, application)?;
            self.complete_document_settings_application(application, effect)?;
        }
        Ok(())
    }

    /// Bootstrap installs native inputs without environment events. Live
    /// updates keep each setting's event and geometry-publication boundary.
    pub(crate) fn apply_document_setting(
        &mut self,
        setting: DocumentSetting<'_>,
        layout: LayoutConfiguration,
        application: DocumentSettingsApplication,
    ) -> anyhow::Result<DocumentSettingEffect> {
        let live = application == DocumentSettingsApplication::Live;
        let mut effect = DocumentSettingEffect::Deferred;
        match setting {
            DocumentSetting::ScriptExecutionDisabled(value) => {
                self.set_script_execution_disabled(value)
            }
            DocumentSetting::BypassContentSecurityPolicy(value) => {
                self.set_bypass_content_security_policy(value)
            }
            DocumentSetting::EmulatedMedia(value) => {
                if live {
                    self.set_emulated_media(value);
                } else {
                    self.set_emulated_media_for_bootstrap(value);
                }
            }
            DocumentSetting::IdleOverride(value) => {
                if live {
                    self.set_idle_override_and_sync_surface(value)?;
                } else {
                    self.set_idle_override(value);
                }
            }
            DocumentSetting::NavigatorOverrides(value) => {
                if live {
                    self.set_navigator_overrides_and_sync_surface(value)?;
                } else {
                    self.set_navigator_overrides(value);
                }
            }
            DocumentSetting::ViewportSurface(value) => {
                if live {
                    self.set_viewport_surface(value)?;
                } else {
                    self.set_viewport_surface_for_bootstrap(value);
                }
            }
            DocumentSetting::DocumentActivity(value) => {
                if live {
                    self.set_document_activity(value)?;
                } else {
                    self.set_document_activity_for_bootstrap(value);
                }
            }
            DocumentSetting::ScrollbarsHidden(value) => {
                let hidden = layout.scrollbars_hidden_for(value);
                if self.set_scrollbars_hidden(hidden) {
                    effect = DocumentSettingEffect::PublishLayout;
                }
            }
        }
        Ok(effect)
    }

    /// Initialization never publishes layout or runs rendering notifications.
    /// Live commands publish only settings that require synchronous geometry.
    pub(crate) fn complete_document_settings_application(
        &mut self,
        application: DocumentSettingsApplication,
        effect: DocumentSettingEffect,
    ) -> anyhow::Result<()> {
        match (application, effect) {
            (DocumentSettingsApplication::Bootstrap, _)
            | (DocumentSettingsApplication::Live, DocumentSettingEffect::Deferred) => Ok(()),
            (DocumentSettingsApplication::Live, DocumentSettingEffect::PublishLayout) => {
                self.publish_layout()
            }
        }
    }
}
