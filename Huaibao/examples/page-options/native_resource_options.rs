use std::path::Path;

use anyhow::{Context, Result, ensure};
use moli_core::runtime::{Browser, BrowserConfig, PageResourceOptions};

/// 使用不含CDP的公开Core入口打开Page；参数为URL、包含resources对象的JSON文件及可选代理，返回进程结果；文件、配置、导航或脚本错误向调用方报告。
/// 文件配置在启动时读取，LocalSet为Core的本地任务提供调度，真实规则均由请求层执行。
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    ensure!(args.len() >= 3, "usage: native_resource_options <url> <quick-options.json> [proxy]");
    let path = Path::new(&args[2]);
    let config: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let resources = PageResourceOptions::from_json(config.get("resources").context("resources object required")?, path.parent().unwrap_or(Path::new(".")))?;
    tokio::task::LocalSet::new().run_until(async {
        let browser = Browser::new(BrowserConfig::default())?;
        let session = browser.session();
        let mut page = session.open_with_options(&args[1], args.get(3).cloned(), resources).await?;
        println!("{}", page.evaluate_runtime_expression_async("JSON.stringify({url:location.href,title:document.title,ready:document.readyState,fixed:globalThis.fixedValue??null,dir:globalThis.dirValue??null,network:globalThis.networkOnly??false})").await?);
        Ok(())
    }).await
}
