//! 宿主文件入口；同一资产代际共享已校验快照，失败不缓存，不在请求线程读取文件。
use std::{fs, io::Read, path::{Path, PathBuf}};
use anyhow::{Context, Result, ensure};
use moli_file_api::assets::AssetStore;
use serde::Deserialize;
use super::{EmulationConfig, TransportEmulation};
use crate::ChromeEmulation;

/// Page输入只允许规范内置名字或文件引用；文件由Rust准备，不由页面/Node包装模拟TLS。
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum EmulationSource { Builtin(ChromeEmulation), File(EmulationFile) }

/// 外部套件文件引用；拒未知字段，路径相对宿主baseDir。
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmulationFile { pub file: PathBuf }

impl EmulationSource {
    /// 参数assets为固定代际、base为宿主基目录；返回共享不可变配置或路径/大小/JSON/校验错误，必须在blocking线程执行首次文件读取。
    pub fn resolve(&self, assets: &AssetStore, base: &Path) -> Result<TransportEmulation> {
        match self {
            Self::Builtin(profile) => Ok((*profile).into()),
            Self::File(source) => {
                ensure!(!source.file.as_os_str().is_empty(), "emulation.file must not be empty");
                let path = std::path::absolute(if source.file.is_absolute() { source.file.clone() } else { base.join(&source.file) })?;
                let value = assets.get(path.clone(), "emulation-v1", || {
                    let metadata = fs::metadata(&path).with_context(|| format!("cannot read emulation file `{}`", path.display()))?;
                    ensure!(metadata.is_file() && metadata.len() <= 1024 * 1024, "emulation file must be a regular file of at most 1MiB");
                    let mut bytes = Vec::with_capacity(metadata.len() as usize);
                    // 读取也限长，防止metadata检查后文件增长导致大内存分配。
                    fs::File::open(&path)?.take(1024 * 1024 + 1).read_to_end(&mut bytes)?;
                    ensure!(bytes.len() <= 1024 * 1024, "emulation file exceeds 1MiB");
                    let data: EmulationConfig = serde_json::from_slice(&bytes).with_context(|| format!("invalid emulation file `{}`", path.display()))?;
                    TransportEmulation::new(data)
                })?;
                Ok((*value).clone())
            }
        }
    }
}
