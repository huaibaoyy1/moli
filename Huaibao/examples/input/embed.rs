//! 不生成DLL的嵌入路径验证；直接调用与DLL owner相同的EmbeddedPage，检查默认真实布局及原生输入。
use anyhow::{Context,Result,ensure};
use moli_core::runtime::EmbeddedPage;

/// 执行嵌入验证；无参数，返回完成结果，创建/脚本/关闭/断言错误传播；页面总是先关闭，不启动CDP或外站服务。
async fn run()->Result<()> {
    let mut page=EmbeddedPage::new(None,Default::default(),None,Default::default(),None).await?;
    let result=page.evaluate(r#"(async()=>{
        const host=document.createElement('div');document.body.appendChild(host);
        const root=host.attachShadow({mode:'closed'}),button=document.createElement('button');
        button.id='embedded-native-button';button.textContent='embedded';button.style.cssText='position:absolute;left:20px;top:20px;width:120px;height:45px';root.appendChild(button);
        const events=[];for(const type of ['pointerdown','pointerup','click'])button.addEventListener(type,event=>events.push([type,event.isTrusted]));
        const frozen=huaibao.clock.state().frozen;
        await huaibao.input.pointerDown(button);await huaibao.input.pointerUp();
        await huaibao.input.click('#embedded-native-button');
        const passed=events.map(row=>row[0]).join(',')==='pointerdown,pointerup,click,pointerdown,pointerup,click'&&events.every(row=>row[1])&&huaibao.dom.getShadowRoot(host)===root&&huaibao.clock.state().frozen===frozen;
        return JSON.stringify({passed,events,clockPreserved:huaibao.clock.state().frozen===frozen,closed:host.shadowRoot===null});
    })()"#).await;
    let closed=page.close().await;
    let remote=result?;closed?;
    let value:serde_json::Value=serde_json::from_str(remote.get("value").and_then(serde_json::Value::as_str).context(format!("embedded page returned no JSON string: {remote}"))?)?;
    ensure!(value.get("passed")==Some(&serde_json::Value::Bool(true)),"embedded native input failed: {value}");
    println!("{value}");Ok(())
}

/// 验证入口；无参数，返回进程结果，Tokio/计算Runtime初始化失败传播；只创建本EXE自己的owner，结束后释放全部原生资源。
fn main()->Result<()> {
    let _checksum=moli_file_checksum::Runtime::start()?;
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(tokio::task::LocalSet::new().run_until(run()))
}
