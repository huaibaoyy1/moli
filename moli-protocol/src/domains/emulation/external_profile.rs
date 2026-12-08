//! 外部套件只在blocking准备；完成回协议actor后再核Context并原子设置未来文档默认值。

use std::{path::PathBuf, sync::Arc};
use moli_browser_profile::{CountryPolicy, EmulationSource, HuaibaoFingerprintProfile, PageEnvironmentOptions, PageFingerprintOptions, PageMemoryOptions, PageUserAgentData};
use serde::Deserialize;
use crate::conn::{CdpConnection, Cmd};
use crate::domains::command_output::CommandOutputPlan;
use super::{EmulationCommandTaskStep, PendingEmulationCommandDispatch, PendingEmulationRendererDispatch};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Params {
    browser_context_id: String,
    base_dir: Option<PathBuf>,
    country: Option<String>,
    locale: Option<String>,
    time_zone: Option<String>,
    #[serde(default)]
    country_policy: CountryPolicy,
    emulation: Option<EmulationSource>,
    user_agent: Option<String>,
    accept_language: Option<String>,
    user_agent_data: Option<PageUserAgentData>,
    memory: Option<PageMemoryOptions>,
    worker_global_count: Option<u32>,
    canvas_backend: Option<moli_browser_profile::CanvasBackend>,
    #[serde(default)]
    audio_rendering: bool,
    #[serde(default)]
    rendering: moli_browser_profile::PageRenderingOptions,
    #[serde(default)]
    auto_advance_clock: bool,
    #[serde(default)]
    worker_backends: moli_browser_profile::WorkerBackends,
    fingerprint: Option<PageFingerprintOptions>,
}

pub(super) struct PreparedPageOptions {
    browser_context_id: String,
    options: PageEnvironmentOptions,
    profile: Option<Arc<HuaibaoFingerprintProfile>>,
    fingerprint: Option<PageFingerprintOptions>,
    base_dir: PathBuf,
    viewport: Option<moli_core::page::ViewportSurface>,
}

/// 参数为严格反序列化输入；返回已校验内存配置及可选文件源，校验错误返回文本；不读盘、不修改Context。
fn prepare_params(params: Params) -> Result<(PreparedPageOptions, Option<EmulationSource>), String> {
    let (emulation, source) = match params.emulation {
        Some(EmulationSource::Builtin(profile)) => (Some(profile.into()), None),
        Some(source @ EmulationSource::File(_)) => (None, Some(source)),
        None => (None, None),
    };
    let options = PageEnvironmentOptions { country: params.country, locale: params.locale, time_zone: params.time_zone, country_policy: params.country_policy, emulation, user_agent: params.user_agent, accept_language: params.accept_language, user_agent_data: params.user_agent_data, memory: params.memory, worker_global_count: params.worker_global_count, canvas_backend: Some(params.canvas_backend.unwrap_or(moli_browser_profile::CanvasBackend::Profile)), audio_rendering: params.audio_rendering, rendering: params.rendering, auto_advance_clock: params.auto_advance_clock, worker_backends: params.worker_backends };
    options.validate().map_err(|error| error.to_string())?;
    let base_dir = params.base_dir.map_or_else(std::env::current_dir, Ok).map_err(|error| format!("cannot resolve baseDir: {error}"))?;
    Ok((PreparedPageOptions { browser_context_id: params.browser_context_id, options, profile: None, fingerprint: params.fingerprint, base_dir, viewport: None }, source))
}

/// 参数为连接和CDP命令；返回立即或pending结果，参数/文件错误拒绝；文件任务只持资产代际与参数，不能等待actor进展。
pub(super) fn start(conn: &mut CdpConnection, cmd: &Cmd<'_>) -> EmulationCommandTaskStep {
    let params = match cmd.get_params::<Params>() {
        Ok(Some(params)) => params,
        Ok(None) => return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32602, "InvalidParams")),
        Err(error) => return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32602, error.to_string())),
    };
    let (mut prepared, source) = match prepare_params(params) {
        Ok(prepared) => prepared,
        Err(error) => return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32602, error)),
    };
    if conn.browser_context_by_id(&prepared.browser_context_id).is_none() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32000, "NoSuchBrowserContext"));
    }
    if source.is_none() && prepared.fingerprint.is_none() { return EmulationCommandTaskStep::Complete(complete(conn, Ok(prepared))); }
    let assets = moli_file_api::assets::current();
    let pending = tokio::task::spawn_blocking(move || {
        if let Some(source) = source { prepared.options.emulation = Some(source.resolve(&assets, &prepared.base_dir).map_err(|error| format!("{error:#}"))?); }
        if let Some(fingerprint) = prepared.fingerprint.take() {
            let (profile, viewport) = fingerprint.prepare(&assets, &prepared.base_dir).map_err(|error| format!("{error:#}"))?;
            prepared.profile = Some(profile); prepared.viewport = viewport.map(Into::into);
        }
        Ok(prepared)
    });
    EmulationCommandTaskStep::Pending(PendingEmulationCommandDispatch { command_id: cmd.id, session_id: cmd.session_id.map(str::to_owned), pending: PendingEmulationRendererDispatch::HuaibaoPageOptions(pending) })
}

/// 参数为当前连接与纯准备结果；返回成功或CDP错误，Context销毁/校验失败不写状态；仅更新未来文档默认值。
pub(super) fn complete(conn: &mut CdpConnection, completed: Result<PreparedPageOptions, (i32, String)>) -> CommandOutputPlan {
    let prepared = match completed { Ok(prepared) => prepared, Err((code, error)) => return CommandOutputPlan::error(code, error) };
    let fallback = conn.base_browser_identity().clone();
    let Some(context) = conn.browser_context_by_id_mut(&prepared.browser_context_id) else { return CommandOutputPlan::error(-32000, "NoSuchBrowserContext"); };
    match context.set_default_page_options(&prepared.options, prepared.profile, &fallback, prepared.viewport) {
        Ok(()) => CommandOutputPlan::success(),
        Err(error) => CommandOutputPlan::error(-32602, error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// 无参数；断言内置/null立即准备、文件只保留引用及严格输入；失败panic，不读文件或启动renderer。
    #[test]
    fn sources_preserve_builtin_and_defer_files() {
        let params = serde_json::from_value(json!({"browserContextId":"CTX","emulation":"chrome_154"})).unwrap();
        let (prepared, source) = prepare_params(params).unwrap();
        assert_eq!(prepared.options.emulation.unwrap().base(), moli_browser_profile::ChromeEmulation::Chrome154);
        assert!(source.is_none());
        let params = serde_json::from_value(json!({"browserContextId":"CTX","emulation":null})).unwrap();
        let (prepared, source) = prepare_params(params).unwrap();
        assert!(prepared.options.emulation.is_none() && source.is_none());
        let params = serde_json::from_value(json!({"browserContextId":"CTX","emulation":{"file":"missing-suite.json"}})).unwrap();
        let (prepared, source) = prepare_params(params).unwrap();
        assert!(prepared.options.emulation.is_none() && matches!(source, Some(EmulationSource::File(_))));
        assert!(serde_json::from_value::<Params>(json!({"browserContextId":"CTX","emulation":{"file":"suite.json","other":true}})).is_err());
    }

    /// 无参数；断言无效UA在blocking文件准备前被拒绝；失败panic，不依赖缺文件错误替代参数验证。
    #[test]
    fn invalid_user_agent_fails_before_file_preparation() {
        for user_agent in ["", "bad\r\nheader"] {
            let params = serde_json::from_value(json!({"browserContextId":"CTX","emulation":{"file":"missing-suite.json"},"userAgent":user_agent})).unwrap();
            assert!(prepare_params(params).is_err());
        }
    }
}
