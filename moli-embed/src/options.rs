use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use moli_browser_profile::{HuaibaoFingerprintProfile, PageEnvironmentOptions, PageFingerprintOptions, PageMemoryOptions, PageUserAgentData};
use moli_core::runtime::{PageHttpPolicy, PageResourceOptions};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PageOptions {
    base_dir: Option<PathBuf>,
    pub proxy: Option<String>,
    emulation: Option<moli_browser_profile::EmulationSource>,
    resources: Option<Value>,
    network: Option<NetworkOptions>,
    fingerprint: Option<PageFingerprintOptions>,
    user_agent: Option<String>,
    accept_language: Option<String>,
    user_agent_data: Option<PageUserAgentData>,
    country: Option<String>,
    locale: Option<String>,
    time_zone: Option<String>,
    country_policy: moli_browser_profile::CountryPolicy,
    memory: Option<PageMemoryOptions>,
    worker_global_count: Option<u32>,
    worker_backends: moli_browser_profile::WorkerBackends,
    canvas_backend: Option<moli_browser_profile::CanvasBackend>,
    audio_rendering: bool,
    rendering: moli_browser_profile::PageRenderingOptions,
    auto_advance_clock: bool,
}

pub(crate) struct PreparedOptions {
    pub proxy: Option<String>,
    pub resources: PageResourceOptions,
    pub fingerprint: Option<Arc<HuaibaoFingerprintProfile>>,
    pub environment: PageEnvironmentOptions,
    pub viewport: Option<moli_core::page::ViewportSurface>,
    pub network: Option<PageHttpPolicy>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct NetworkOptions { timeout_ms: Option<u64>, max_retries: Option<u32>, rules: Vec<NetworkRule> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NetworkRule { url_pattern: String, timeout_ms: Option<u64>, max_retries: Option<u32> }

impl PageOptions {
    /// 参数 self 为严格校验的配置；返回原生资源/profile；文件或 JSON 错误向外传递，调用方必须放入 blocking 池避免阻塞 owner。
    pub(crate) fn prepare(self) -> Result<PreparedOptions> {
        let mut environment = PageEnvironmentOptions { country: self.country, locale: self.locale, time_zone: self.time_zone, country_policy: self.country_policy, emulation: None, user_agent: self.user_agent, accept_language: self.accept_language, user_agent_data: self.user_agent_data, memory: self.memory, worker_global_count: self.worker_global_count, canvas_backend: Some(self.canvas_backend.unwrap_or(moli_browser_profile::CanvasBackend::Profile)), audio_rendering: self.audio_rendering, rendering: self.rendering, auto_advance_clock: self.auto_advance_clock, worker_backends: self.worker_backends };
        environment.validate()?;
        let base = match self.base_dir { Some(base) => base, None => std::env::current_dir().context("cannot resolve baseDir")? };
        let assets = moli_file_api::assets::current();
        environment.emulation = self.emulation.map(|source| source.resolve(&assets, &base)).transpose()?;
        let resources = PageResourceOptions::from_json_in(&self.resources.unwrap_or_else(|| json!({})), &base, assets.clone())?;
        let (fingerprint, viewport) = match self.fingerprint { Some(options) => { let (profile, viewport) = options.prepare(&assets, &base)?; (Some(profile), viewport.map(Into::into)) }, None => (None, None) };
        let network = self.network.map(|network| PageHttpPolicy::new(network.timeout_ms, network.max_retries, network.rules.into_iter().map(|rule| (rule.url_pattern, rule.timeout_ms, rule.max_retries)).collect())).transpose()?;
        Ok(PreparedOptions { proxy: self.proxy, resources, fingerprint, environment, viewport, network })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 无参数；断言配置语义与文件/profile 边界；错误触发断言，不读写本地 fixture，资源细节由 Core 回归覆盖。
    #[test]
    fn page_options_validate_fingerprint_and_resources() {
        let options: PageOptions = serde_json::from_value(json!({"baseDir":".","resources":{"blockTypes":["Image"]},"fingerprint":{"name":"inline","cap":"shape","profile":{"navigator":{"deviceMemory":32}}}})).unwrap();
        let prepared = options.prepare().unwrap();
        assert_eq!(prepared.fingerprint.unwrap().section("navigator").unwrap()["deviceMemory"], 32);
        assert_eq!(prepared.resources.blocked_resource_types.len(), 1);
        let invalid: PageOptions = serde_json::from_value(json!({"fingerprint":{"name":"bad","cap":"shape","file":"x","profile":{}}})).unwrap();
        assert!(invalid.prepare().is_err());
        assert!(serde_json::from_value::<PageOptions>(json!({"resoruces":{}})).is_err());
    }
}
