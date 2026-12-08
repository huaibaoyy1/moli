use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

/// Page选定的Canvas模式；Profile只读配置，其他值为显式绘制后端，不作为JS可见字段。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CanvasBackend { Profile, Original, TinySkia }

impl CanvasBackend {
    /// 校验后端已编入；self为显式选择，成功返回空，缺少feature返回错误；解析输入时调用，不静默换后端。
    pub fn validate(self) -> Result<()> {
        if self == Self::TinySkia && !cfg!(feature = "canvas-tiny-skia") { bail!("canvasBackend tiny-skia is not compiled in"); }
        Ok(())
    }

    /// 解析一次Page选择；requested为显式值或省略，返回具体后端，非法选择/系统随机失败报错；导航和子Realm应复制结果而非重选。
    pub fn select(requested: Option<Self>) -> Result<Self> {
        if let Some(value) = requested { value.validate()?; return Ok(value); }
        #[cfg(feature = "canvas-tiny-skia")]
        { let mut byte = [0]; getrandom::fill(&mut byte).map_err(|e| anyhow::anyhow!("cannot select Canvas backend: {e}"))?; Ok(if byte[0] & 1 == 0 { Self::Original } else { Self::TinySkia }) }
        #[cfg(not(feature = "canvas-tiny-skia"))]
        { Ok(Self::Original) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 无参数；验证显式选择、严格名称及关闭feature行为，失败panic；不依赖有限随机轮次必须抽齐。
    #[test]
    fn selection_contract() {
        assert_eq!(CanvasBackend::select(Some(CanvasBackend::Original)).unwrap(), CanvasBackend::Original);
        assert_eq!(serde_json::from_str::<CanvasBackend>("\"profile\"").unwrap(), CanvasBackend::Profile);
        assert!(serde_json::from_str::<CanvasBackend>("\"invalid\"").is_err());
        assert_eq!(CanvasBackend::TinySkia.validate().is_ok(), cfg!(feature = "canvas-tiny-skia"));
        let selected = CanvasBackend::select(None).unwrap();
        selected.validate().unwrap();
        if !cfg!(feature = "canvas-tiny-skia") { assert_eq!(selected, CanvasBackend::Original); }
    }
}
