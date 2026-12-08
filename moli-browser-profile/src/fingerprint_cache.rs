use std::{path::Path, sync::Arc};
use anyhow::{Context, Result};
use moli_file_api::assets::AssetStore;
use crate::{HuaibaoFingerprintCap, HuaibaoFingerprintProfile};

impl HuaibaoFingerprintProfile {
    /// 参数assets为代际、name/cap为配置身份、value为内联JSON；返回共享profile或序列化/校验错误。同值复用解析结果，不跨页面共享可变JS对象。
    pub fn shared_from_value(assets: &AssetStore, name: String, cap: HuaibaoFingerprintCap, value: serde_json::Value) -> Result<Arc<Self>> {
        let key = serde_json::to_string(&(&name, cap, &value))?;
        assets.get(std::path::PathBuf::new(), &key, || Self::from_value(name, cap, value))
    }

    /// 参数assets为固定代际，name/cap为指纹选择、path为文件；返回共享已解析profile，读取/UTF8/校验错误向上传递。须在blocking线程调用，旧Page持有原值，刷新不原地修改。
    pub fn shared_from_path(assets: &AssetStore, name: String, cap: HuaibaoFingerprintCap, path: impl AsRef<Path>) -> Result<Arc<Self>> {
        let path = std::path::absolute(path).context("cannot resolve fingerprint path")?;
        let variant = format!("{}:{name}", cap.as_str());
        assets.get(path.clone(), &variant, || {
            let bytes = assets.file(&path).with_context(|| format!("failed to read Huaibao fingerprint `{}`", path.display()))?;
            let result = std::str::from_utf8(&bytes).context("fingerprint is not UTF-8").and_then(|json| Self::from_json(name, cap, json));
            if result.is_err() { assets.forget_file(&path, &bytes)?; }
            result
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// 无参数；验证相同内联值共享、名称/cap/内容各自隔离；错误触发断言，不读取文件或创建V8对象。
    #[test]
    fn inline_profiles_share_only_matching_inputs() {
        let assets = AssetStore::default();
        let input = json!({"navigator":{"userAgent":"Shared/1"}});
        let a = HuaibaoFingerprintProfile::shared_from_value(&assets, "same".into(), HuaibaoFingerprintCap::Shape, input.clone()).unwrap();
        let b = HuaibaoFingerprintProfile::shared_from_value(&assets, "same".into(), HuaibaoFingerprintCap::Shape, input.clone()).unwrap();
        assert!(Arc::ptr_eq(&a, &b));
        let cap = HuaibaoFingerprintProfile::shared_from_value(&assets, "same".into(), HuaibaoFingerprintCap::Perimeterx, input.clone()).unwrap();
        let name = HuaibaoFingerprintProfile::shared_from_value(&assets, "other".into(), HuaibaoFingerprintCap::Shape, input).unwrap();
        assert!(!Arc::ptr_eq(&a, &cap));
        assert!(!Arc::ptr_eq(&a, &name));
        let changed = HuaibaoFingerprintProfile::shared_from_value(&assets, "same".into(), HuaibaoFingerprintCap::Shape, json!({"navigator":{"userAgent":"Shared/2"}})).unwrap();
        assert!(!Arc::ptr_eq(&a, &changed));
        assert_eq!(a.section("navigator").unwrap()["userAgent"], "Shared/1");
        assert_eq!(changed.section("navigator").unwrap()["userAgent"], "Shared/2");
    }
}
