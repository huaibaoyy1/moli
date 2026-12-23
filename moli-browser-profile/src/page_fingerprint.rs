use std::{path::{Path, PathBuf}, sync::Arc};
use anyhow::{Result, bail, ensure};
use moli_file_api::assets::AssetStore;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use crate::{HuaibaoFingerprintCap, HuaibaoFingerprintProfile};

/// 两入口共用的指纹模式；省略为full，emulation-only只保留基础环境，不安装图形或音频覆盖。
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FingerprintMode { #[default] Full, EmulationOnly }

/// 原生Page指纹输入；file/profile必须二选一，路径相对Page的baseDir，非法配置在创建前拒绝。
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageFingerprintOptions {
    pub name: String,
    pub cap: HuaibaoFingerprintCap,
    #[serde(default)]
    pub mode: FingerprintMode,
    pub file: Option<PathBuf>,
    pub profile: Option<Value>,
}

/// emulation-only已校验的基础几何；供两个原生入口转换为同一ViewportSurface，不暴露新的JSON参数。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FingerprintViewport { pub width: u32, pub height: u32, pub dpr: f64, pub screen_width: u32, pub screen_height: u32 }

impl PageFingerprintOptions {
    /// 用固定资产代际准备配置；assets/base为共享缓存和路径基准，返回profile及基础几何，读取/格式/范围错误透传；须在blocking线程调用，不在Node读文件。
    pub fn prepare(self, assets: &AssetStore, base: &Path) -> Result<(Arc<HuaibaoFingerprintProfile>, Option<FingerprintViewport>)> {
        let profile = match (self.file, self.profile) {
            (Some(path), None) => HuaibaoFingerprintProfile::shared_from_path(assets, self.name, self.cap, if path.is_absolute() { path } else { base.join(path) })?,
            (None, Some(value)) => HuaibaoFingerprintProfile::shared_from_value(assets, self.name, self.cap, value)?,
            _ => bail!("fingerprint requires exactly one of file or profile"),
        };
        // full 模式历来不因几何字段报错，非法几何只是不参与布局；合法时布局与 innerWidth/innerHeight 保持一致。
        if self.mode == FingerprintMode::Full { let viewport = viewport_from(&profile).ok().flatten(); return Ok((profile, viewport)); }
        let mut navigator = Map::new();
        if let Some(nav) = profile.section("navigator") {
            for key in ["language", "languages", "platform", "hardwareConcurrency", "maxTouchPoints"] {
                if let Some(value) = nav.get(key) { navigator.insert(key.into(), value.clone()); }
            }
        }
        if let Some(value) = navigator.get("hardwareConcurrency") { ensure!(value.as_u64().is_some_and(|n| (1..=u32::MAX as u64).contains(&n)), "fingerprint.navigator.hardwareConcurrency must be a positive uint32"); }
        if let Some(value) = navigator.get("maxTouchPoints") { ensure!(value.as_u64().is_some_and(|n| n <= 16), "fingerprint.navigator.maxTouchPoints must be between 0 and 16"); }
        let viewport = viewport_from(&profile)?;
        let selected = HuaibaoFingerprintProfile::shared_from_value(assets, profile.name().into(), profile.cap(), serde_json::json!({"navigator": navigator}))?;
        Ok((selected, viewport))
    }
}

/// 从画像的 `screen` 取出布局视口；缺少 innerWidth/innerHeight 或为 0 时返回 None，数值越界返回错误。
fn viewport_from(profile: &HuaibaoFingerprintProfile) -> Result<Option<FingerprintViewport>> {
    Ok(profile.section("screen").filter(|s| s.get("innerWidth").is_some() && s.get("innerHeight").is_some()).map(|screen| {
        let size = |key: &str, fallback: u32| -> Result<u32> { screen.get(key).map_or(Ok(fallback), |v| v.as_u64().filter(|n| *n <= 10_000_000).map(|n| n as u32).ok_or_else(|| anyhow::anyhow!("fingerprint.screen.{key} must be an integer between 0 and 10000000"))) };
        let width = size("innerWidth", 0)?; let height = size("innerHeight", 0)?;
        if width == 0 || height == 0 { return Ok(None); }
        let dpr = match screen.get("devicePixelRatio") { None => 1.0, Some(v) => v.as_f64().filter(|n| n.is_finite() && *n >= 0.0).ok_or_else(|| anyhow::anyhow!("fingerprint.screen.devicePixelRatio must be nonnegative"))? };
        let defaults = crate::DEFAULT_WINDOW_SURFACE_PROFILE;
        let mut screen_width = size("width", 0)?; let mut screen_height = size("height", 0)?;
        if screen_width == 0 || screen_height == 0 { screen_width = defaults.screen_width as u32; screen_height = defaults.screen_height as u32; }
        Ok::<_, anyhow::Error>(Some(FingerprintViewport { width, height, dpr: if dpr == 0.0 { defaults.device_pixel_ratio } else { dpr }, screen_width, screen_height }))
    }).transpose()?.flatten())
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 无参数；断言模式隔离、严格输入和缓存保持，失败panic；只用内联数据，不读文件或启动V8。
    #[test]
    fn modes_share_preparation_without_graphics_leaks() {
        let assets = AssetStore::default();
        for (mode, full) in [("full", true), ("emulation-only", false)] {
            let input: PageFingerprintOptions = serde_json::from_value(serde_json::json!({"name":"fixture","cap":"shape","mode":mode,"profile":{"navigator":{"language":"zh-CN","hardwareConcurrency":6,"maxTouchPoints":2,"deviceMemory":32},"screen":{"innerWidth":800,"innerHeight":600,"devicePixelRatio":2},"canvas":{"dataurl":{"shape":{"5":"override"}}}}})).unwrap();
            let (profile, viewport) = input.prepare(&assets, Path::new(".")).unwrap();
            assert_eq!(profile.section("canvas").is_some(), full);
            assert_eq!(profile.section("navigator").unwrap().get("deviceMemory").is_some(), full);
            assert_eq!(profile.section("navigator").unwrap()["hardwareConcurrency"], 6);
            assert_eq!(viewport.map(|v| (v.width, v.height, v.dpr)), Some((800,600,2.0)));
        }
        assert!(serde_json::from_value::<PageFingerprintOptions>(serde_json::json!({"name":"bad","cap":"shape","mode":"unknown","profile":{}})).is_err());
        let bad: PageFingerprintOptions = serde_json::from_value(serde_json::json!({"name":"bad","cap":"shape","file":"x","profile":{}})).unwrap();
        assert!(bad.prepare(&assets, Path::new(".")).is_err());
    }
}
