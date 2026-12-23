impl BrowserContext {
    pub(crate) fn active_target_id(&self) -> Option<&str> {
        self.page_targets.active_target_id()
    }

    pub(crate) fn active_target_id_owned(&self) -> Option<String> {
        self.active_target_id().map(str::to_owned)
    }

    pub(crate) fn effective_active_browser_identity_override_owned(
        &self,
    ) -> Option<moli_browser_profile::BrowserIdentityProfile> {
        self.page_targets
            .active()
            .and_then(|host| host.effective_policy().browser_identity_override().cloned())
            .or_else(|| self.default_browser_identity.profile_owned())
    }

    pub(crate) fn effective_active_user_agent_override(&self) -> Option<&str> {
        self.page_targets
            .active()
            .and_then(PageTargetHost::effective_user_agent_override)
            .or_else(|| {
                self.default_browser_identity
                    .profile()
                    .map(moli_browser_profile::BrowserIdentityProfile::user_agent)
            })
    }

    pub(crate) fn effective_active_renderer_browser_identity_override_owned(
        &self,
    ) -> Option<moli_browser_profile::BrowserIdentityProfile> {
        self.page_targets
            .active()
            .and_then(|host| host.effective_renderer_browser_identity_override_owned())
            .or_else(|| self.default_browser_identity.profile_owned())
    }

    pub(crate) fn default_browser_identity_override(
        &self,
    ) -> Option<&moli_browser_profile::BrowserIdentityProfile> {
        self.default_browser_identity.profile()
    }

    pub(crate) fn default_browser_identity_override_owned(
        &self,
    ) -> Option<moli_browser_profile::BrowserIdentityProfile> {
        self.default_browser_identity.profile_owned()
    }

    /// 原子设置未来文档的独立身份、堆上限和指纹；参数为已解析配置、可选profile、默认身份及基础视口，返回校验结果；失败不改变状态，已有Realm不热更新。
    pub(crate) fn set_default_page_options(
        &mut self,
        options: &moli_browser_profile::PageEnvironmentOptions,
        profile: Option<Arc<moli_browser_profile::HuaibaoFingerprintProfile>>,
        fallback: &moli_browser_profile::BrowserIdentityProfile,
        viewport: Option<moli_page_types::ViewportSurface>,
    ) -> anyhow::Result<()> {
        let preferences = moli_browser_profile::UserAgentOverride { user_agent: String::new(), accept_language: profile.as_ref().and_then(|profile| profile.navigator_accept_language()), platform: profile.as_ref().and_then(|profile| profile.navigator_platform()), user_agent_metadata: None };
        preferences.validate().map_err(anyhow::Error::msg)?;
        let base = moli_browser_profile::BrowserIdentityProfile::from_devtools_override(
            fallback,
            preferences.user_agent,
            preferences.accept_language,
            preferences.platform,
            None,
        );
        let identity = options.identity(&base)?.with_do_not_track(profile.as_ref().is_some_and(|profile| profile.navigator_do_not_track()));
        self.default_browser_identity.replace_profile(identity);
        self.default_memory_heap_size_limit = options.memory.as_ref().map(|memory| memory.js_heap_size_limit);
        self.default_worker_global_count = options.worker_global_count;
        self.default_canvas_backend = options.canvas_backend.or(Some(moli_browser_profile::CanvasBackend::Profile));
        self.default_audio_rendering = options.audio_rendering;
        self.default_rendering = options.rendering;
        self.default_auto_advance_clock = options.auto_advance_clock;
        self.default_native_file_checksum = options.worker_backends.file_checksum == moli_browser_profile::WorkerBackend::Native;
        self.default_country_environment = options.resolved_page_environment()?.map(std::sync::Arc::new);
        if let Some(v) = viewport {
            self.default_emulated_device_metrics = Some(EmulatedDeviceMetrics { width: v.inner_width, height: v.inner_height, view: v.emulated_view, outer_width: v.outer_width, outer_height: v.outer_height, device_scale_factor: v.device_pixel_ratio, screen_width: v.screen_width, screen_height: v.screen_height, screen_avail_height: v.screen_avail_height, window_x: v.window_x, window_y: v.window_y, screen_orientation: v.screen_orientation });
        }
        self.default_huaibao_fingerprint_profile = profile;
        Ok(())
    }

    /// 读取未来文档的Dedicated Worker计数目标；无参数，返回可选数量，无错误；不热更新已有Realm。
    pub(crate) fn default_worker_global_count(&self) -> Option<u32> { self.default_worker_global_count }

    /// 返回未来Page的后端选择；无参数/错误，None留给renderer随机，不能在Context级别提前随机。
    pub(crate) fn default_canvas_backend(&self) -> Option<moli_browser_profile::CanvasBackend> { self.default_canvas_backend.or(Some(moli_browser_profile::CanvasBackend::Profile)) }

    pub(crate) fn default_auto_advance_clock(&self) -> bool { self.default_auto_advance_clock }

    /// 返回未来文档的计算策略；无参数/错误，不改变既有Page状态。
    pub(crate) fn default_rendering(&self)->moli_browser_profile::PageRenderingOptions { self.default_rendering }
    pub(crate) fn default_audio_rendering(&self) -> bool { self.default_audio_rendering }

    pub(crate) fn default_country_environment_owned(&self) -> Option<std::sync::Arc<moli_browser_profile::PageEnvironmentSnapshot>> { self.default_country_environment.clone() }

    /// 读取未来导航的独立堆上限；无参数，返回可选字节数；不读取profile或修改已有Realm。
    pub(crate) fn default_memory_heap_size_limit(&self) -> Option<u64> {
        self.default_memory_heap_size_limit
    }

    pub(crate) fn default_huaibao_fingerprint_profile_owned(
        &self,
    ) -> Option<Arc<moli_browser_profile::HuaibaoFingerprintProfile>> {
        self.default_huaibao_fingerprint_profile.clone()
    }

    pub(crate) fn set_default_user_agent_override(
        &mut self,
        user_agent: Option<String>,
        fallback: &moli_browser_profile::BrowserIdentityProfile,
    ) {
        self.default_browser_identity
            .set_user_agent(user_agent, fallback);
    }

    pub(crate) fn set_default_locale_override(
        &mut self,
        locale: Option<String>,
        fallback: &moli_browser_profile::BrowserIdentityProfile,
    ) -> Result<(), &'static str> {
        self.environment_owner.set_locale(locale.as_deref())?;
        self.default_browser_identity
            .set_accept_language(locale, fallback);
        Ok(())
    }

    pub(crate) fn set_default_timezone_override(
        &mut self,
        timezone: Option<String>,
    ) -> Result<(), &'static str> {
        self.environment_owner.set_timezone(timezone.as_deref())
    }

    #[cfg(test)]
    pub(crate) fn replace_default_browser_identity_override_for_test(
        &mut self,
        identity: moli_browser_profile::BrowserIdentityProfile,
    ) {
        self.default_browser_identity.replace_profile(identity);
    }

    pub(crate) fn effective_active_network_conditions(&self) -> Option<EmulatedNetworkConditions> {
        self.page_targets
            .active()
            .and_then(|host| host.effective_emulation_state.network_conditions)
            .or(self.default_network_conditions)
            .or(self.global_network_conditions)
    }

    pub(crate) fn effective_active_http_proxy_override_owned(&self) -> Option<String> {
        self.page_targets
            .active()
            .and_then(|host| host.http_proxy_override.clone())
            .or_else(|| self.default_http_proxy_override.clone())
    }

    pub(crate) fn effective_active_http_no_proxy_override_owned(&self) -> Option<String> {
        self.page_targets
            .active()
            .and_then(|host| host.http_no_proxy_override.clone())
            .or_else(|| self.default_http_no_proxy_override.clone())
    }

    pub(crate) fn effective_active_tls_verify_host_override(&self) -> Option<bool> {
        self.page_targets
            .active()
            .and_then(|host| host.tls_verify_host_override)
            .or(self.default_tls_verify_host_override)
    }

    pub(crate) fn effective_active_geolocation_override(
        &self,
    ) -> Option<EmulatedGeolocationOverrideState> {
        self.page_targets
            .active()
            .and_then(|host| host.effective_emulation_state.geolocation_override.clone())
            .or_else(|| self.default_geolocation_override.clone())
            .or_else(|| self.global_geolocation_override.clone())
    }

    pub(crate) fn effective_active_network_offline(&self) -> bool {
        self.effective_active_network_conditions()
            .is_some_and(|conditions| !conditions.navigator_online())
    }

    pub(crate) fn effective_network_conditions_for_target(
        &self,
        target_id: &str,
    ) -> Option<EmulatedNetworkConditions> {
        self.page_target(target_id)
            .and_then(|state| state.effective_emulation_state.network_conditions)
            .or(self.default_network_conditions)
            .or(self.global_network_conditions)
    }

    pub(crate) fn effective_network_offline_for_target(&self, target_id: &str) -> bool {
        self.effective_network_conditions_for_target(target_id)
            .is_some_and(|conditions| !conditions.navigator_online())
    }

}
