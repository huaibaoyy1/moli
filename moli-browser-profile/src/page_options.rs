use anyhow::{Result, ensure};
use serde::{Deserialize, Deserializer, Serialize};

use crate::{BrowserBrandVersion, BrowserIdentityProfile, BrowserUserAgentMetadataOverride, CountryEnvironment, PageEnvironmentSnapshot, UserAgentOverride};

/// 国家环境的独立应用开关；locale/timezone/请求语言默认跟随国家，navigator语言默认保留。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CountryPolicy {
    pub locale: bool,
    pub time_zone: bool,
    pub accept_language: bool,
    pub navigator_language: bool,
}

impl Default for CountryPolicy {
    fn default() -> Self { Self { locale: true, time_zone: true, accept_language: true, navigator_language: false } }
}

/// Page独立环境输入；与proxy同级传递，不读取指纹profile，也不改变真实V8堆限制。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct PageEnvironmentOptions {
    /// ISO两字母国家码；匹配时去空格并按ASCII大写处理。
    pub country: Option<String>,
    /// 显式Intl locale覆盖；省略时由country推导。
    pub locale: Option<String>,
    /// 显式IANA时区覆盖；省略时由country推导。
    pub time_zone: Option<String>,
    pub country_policy: CountryPolicy,
    pub emulation: Option<crate::TransportEmulation>,
    pub user_agent: Option<String>,
    pub accept_language: Option<String>,
    pub user_agent_data: Option<PageUserAgentData>,
    pub memory: Option<PageMemoryOptions>,
    /// Dedicated Worker原脚本前的五层成员目标；None关闭填充，合法范围1到100000，不删除原生成员。
    pub worker_global_count: Option<u32>,
    /// Page图形后端；统一宿主把省略值解析为Profile，底层直接调用select(None)才随机，显式名称必须已编入。
    pub canvas_backend: Option<crate::CanvasBackend>,
    /// 统一宿主是否运行音频计算；省略false，接口与profile返回仍保留。
    pub audio_rendering: bool,
    /// 独立布局、样式及字体计算开关；省略成员保持开启。
    pub rendering: crate::PageRenderingOptions,
    /// 创建Document后自动推进逻辑时钟；已登记未完成网络资源时不跨过网络边界。
    pub auto_advance_clock: bool,
    /// 自有文件校验的 Page 后端。缺省为 JS。
    pub worker_backends: WorkerBackends,
}

/// 固定自有 Worker 后端配置，拒绝未声明的任务名。
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkerBackends {
    pub file_checksum: WorkerBackend,
}

/// 自有任务的执行方式，省略时创建原 JS Worker。
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkerBackend {
    #[default]
    Js,
    Native,
}

/// JS可见堆上限；单位为字节，缺省由外层Option表示，不接受空对象或其他memory字段。
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PageMemoryOptions {
    #[serde(deserialize_with = "deserialize_heap_limit")]
    pub js_heap_size_limit: u64,
}

/// UAData采用JS字段名；低熵三项必填，高熵省略项沿现原生identity合并规则处理。
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PageUserAgentData {
    pub brands: Vec<BrowserBrandVersion>,
    pub mobile: bool,
    pub platform: String,
    #[serde(default)]
    pub platform_version: String,
    #[serde(default)]
    pub architecture: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub ua_full_version: Option<String>,
    #[serde(default)]
    pub full_version_list: Option<Vec<BrowserBrandVersion>>,
    #[serde(default)]
    pub bitness: Option<String>,
    #[serde(default)]
    pub wow64: Option<bool>,
    #[serde(default)]
    pub form_factors: Option<Vec<String>>,
}

impl PageUserAgentData {
    /// 把JS形状转成既有原生metadata；无额外参数，返回独立小快照，无错误；校验由环境入口统一执行。
    fn metadata(&self) -> BrowserUserAgentMetadataOverride {
        BrowserUserAgentMetadataOverride {
            brands: Some(self.brands.clone()), full_version_list: self.full_version_list.clone(), full_version: self.ua_full_version.clone(),
            platform: self.platform.clone(), platform_version: self.platform_version.clone(), architecture: self.architecture.clone(), model: self.model.clone(),
            mobile: self.mobile, bitness: self.bitness.clone(), wow64: self.wow64, form_factors: self.form_factors.clone(),
        }
    }
}

impl PageEnvironmentOptions {
    /// 校验独立输入；无额外参数，成功返回空，UA注入字符/缺UA的UAData/非法上限返回错误；只在宿主初始化执行。
    pub fn validate(&self) -> Result<()> {
        if let Some(country) = &self.country { CountryEnvironment::resolve(country)?; }
        if let Some(locale) = &self.locale { ensure!(!locale.trim().is_empty() && !locale.contains('\0'), "locale must not be empty or contain NUL"); }
        if let Some(time_zone) = &self.time_zone { ensure!(!time_zone.trim().is_empty() && !time_zone.contains('\0'), "timeZone must not be empty or contain NUL"); }
        if let Some(backend) = self.canvas_backend { backend.validate()?; }
        if let Some(ua) = &self.user_agent { ensure!(!ua.is_empty(), "userAgent must not be empty"); }
        let value = UserAgentOverride { user_agent: self.user_agent.clone().unwrap_or_default(), accept_language: self.accept_language.clone(), platform: None, user_agent_metadata: self.user_agent_data.as_ref().map(PageUserAgentData::metadata) };
        value.validate().map_err(anyhow::Error::msg)?;
        if let Some(memory) = &self.memory { ensure!((1..=9_007_199_254_740_991).contains(&memory.js_heap_size_limit), "memory.jsHeapSizeLimit must be a positive safe integer"); }
        if let Some(count) = self.worker_global_count { ensure!((1..=100_000).contains(&count), "workerGlobalCount must be an integer between 1 and 100000"); }
        Ok(())
    }

    /// 基于宿主偏好构造独立身份；参数base不含指纹UA，返回含独立套件的共享快照，非法输入报错；套件不推导或覆盖UA。
    pub fn identity(&self, base: &BrowserIdentityProfile) -> Result<BrowserIdentityProfile> {
        self.validate()?;
        let emulation = self.emulation.clone().unwrap_or_default();
        let country = self.resolved_country_environment()?;
        let country_language = country.as_ref().filter(|_| self.country_policy.accept_language).map(|value| value.accept_language().to_owned());
        let accept_language = self.accept_language.clone().or(country_language);
        let apply_language = |identity: BrowserIdentityProfile| {
            accept_language.as_ref().map_or(identity.clone(), |value| if self.country_policy.navigator_language { identity.with_accept_language(value) } else { identity.with_network_accept_language(value) })
        };
        let Some(ua) = &self.user_agent else { return Ok(apply_language(base.clone()).with_emulation(emulation)); };
        let selected = BrowserIdentityProfile::new(ua, base.accept_language());
        // 空UA仅用于现helper保留selected身份；显式UAData才覆盖提示，UA-only保留从所选UA派生的品牌。
        let override_ua = self.user_agent_data.as_ref().map(|_| ua.clone()).unwrap_or_default();
        let identity = BrowserIdentityProfile::from_devtools_override(&selected, override_ua, None, Some(base.navigator_platform().to_owned()), self.user_agent_data.as_ref().map(PageUserAgentData::metadata));
        Ok(apply_language(identity).with_emulation(emulation))
    }

    /// 返回国家、显式locale和显式时区合并后的Page快照；省略country且没有覆盖时返回None。
    pub fn resolved_country_environment(&self) -> Result<Option<CountryEnvironment>> {
        self.country.as_deref().map(CountryEnvironment::resolve).transpose().map(|value| value.map(|value| value.with_overrides(self.locale.as_deref(), self.time_zone.as_deref())))
    }

    /// 返回应用CountryPolicy后的Page快照；country、locale、timeZone都未提供时返回None，避免把显式空配置误当系统覆盖。
    /// 省略country时只采用显式locale/timeZone，各自独立生效。
    pub fn resolved_page_environment(&self) -> Result<Option<PageEnvironmentSnapshot>> {
        let Some(environment) = self.resolved_country_environment()? else {
            return Ok((self.time_zone.is_some() || self.locale.is_some()).then(|| PageEnvironmentSnapshot {
                country: String::new(), locale: self.locale.clone(), time_zone: self.time_zone.clone(),
                accept_language: self.accept_language.clone(), navigator_languages: None,
            }));
        };
        let locale = self.country_policy.locale.then(|| environment.locale().to_owned());
        let time_zone = self.country_policy.time_zone.then(|| environment.time_zone().to_owned());
        let accept_language = if self.country_policy.accept_language { Some(self.accept_language.clone().unwrap_or_else(|| environment.accept_language().to_owned())) } else { self.accept_language.clone() };
        let navigator_languages = self.country_policy.navigator_language.then(|| {
            let language = locale.as_deref().unwrap_or(environment.locale()).to_owned();
            let base = language.split('-').next().unwrap_or(language.as_str()).to_owned();
            vec![language, base]
        });
        Ok(Some(PageEnvironmentSnapshot { country: environment.code().to_owned(), locale, time_zone, accept_language, navigator_languages }))
    }
}

/// 解析JS安全整数字节；参数为serde输入，返回正上限，类型/范围错误使用统一消息；不把null或省略误当0。
fn deserialize_heap_limit<'de, D: Deserializer<'de>>(deserializer: D) -> std::result::Result<u64, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    value.as_f64().filter(|value| value.is_finite() && *value >= 1.0 && *value <= 9_007_199_254_740_991.0 && value.fract() == 0.0).map(|value| value as u64).ok_or_else(|| serde::de::Error::custom("memory.jsHeapSizeLimit must be a positive safe integer"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 无参数；校验独立UAData与内存边界，返回空，错误值或来源串用会断言失败；不启动V8或网络。
    #[test]
    fn independent_page_inputs_preserve_metadata_and_validate_limits() {
        let options: PageEnvironmentOptions = serde_json::from_value(serde_json::json!({"userAgent":"Mozilla/5.0 Chrome/150.0.0.0","userAgentData":{"brands":[{"brand":"Chromium","version":"150"}],"mobile":false,"platform":"Windows","uaFullVersion":"150.0.1.2"},"memory":{"jsHeapSizeLimit":4395630592u64}})).unwrap();
        let identity = options.identity(&BrowserIdentityProfile::default()).unwrap();
        assert!(identity.user_agent().contains("Chrome/150"));
        assert_eq!(identity.brands()[0].version, "150");
        assert_eq!(identity.full_version(), "150.0.1.2");
        let language_only: PageEnvironmentOptions = serde_json::from_value(serde_json::json!({"acceptLanguage":"zh-CN,zh;q=0.9"})).unwrap();
        let language_identity = language_only.identity(&BrowserIdentityProfile::default()).unwrap();
        assert_eq!(language_identity.accept_language(), "zh-CN,zh;q=0.9");
        assert_eq!(language_identity.languages(), ["en-US", "en"]);
        let navigator_language: PageEnvironmentOptions = serde_json::from_value(serde_json::json!({"country":"CN","countryPolicy":{"navigatorLanguage":true}})).unwrap();
        let navigator_identity = navigator_language.identity(&BrowserIdentityProfile::default()).unwrap();
        assert_eq!(navigator_identity.languages(), ["zh-CN", "zh"]);
        for value in [serde_json::json!(0), serde_json::json!(-1), serde_json::json!(1.5), serde_json::json!("4"), serde_json::Value::Null, serde_json::json!(9007199254740992u64)] { assert!(serde_json::from_value::<PageMemoryOptions>(serde_json::json!({"jsHeapSizeLimit":value})).is_err()); }
        assert!(PageEnvironmentOptions { user_agent_data: options.user_agent_data, ..Default::default() }.validate().is_err());
    }

    #[test]
    fn country_environment_uses_full_table_case_insensitively_and_applies_independent_overrides() {
        let options: PageEnvironmentOptions = serde_json::from_value(serde_json::json!({
            "country": "  cN ",
            "locale": "en-US",
            "timeZone": "America/Los_Angeles"
        })).unwrap();
        let environment = options.resolved_country_environment().unwrap().unwrap();
        assert_eq!(environment.code(), "CN");
        assert_eq!(environment.locale(), "en-US");
        assert_eq!(environment.time_zone(), "America/Los_Angeles");
        assert_eq!(environment.accept_language(), "en-US,en;q=0.9");
        for country in ["us", "GB", " hk ", "mo", "IO", "pn"] {
            assert!(CountryEnvironment::resolve(country).is_ok(), "country mapping missing: {country}");
        }
    }
}
