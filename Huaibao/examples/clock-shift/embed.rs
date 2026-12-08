//! 使用与DLL相同的Core EmbeddedPage测量advance/shift；计时来自宿主Instant，不用已拨动的页面performance.now冒充性能耗时。
use anyhow::{Context,Result,ensure};
use moli_core::runtime::EmbeddedPage;
use serde_json::{Value,json};
use std::time::Instant;

/// 解码已知JSON字符串表达式；参数为Core原始按值结果，返回JSON，脚本异常或格式错误传播；不解释用户DOM对象。
fn decode(remote:Value)->Result<Value>{serde_json::from_str(remote.get("value").and_then(Value::as_str).context(format!("expected JSON result: {remote}"))?).map_err(Into::into)}

/// 测量一个隔离Page；mode为advance或shift，返回宿主耗时和真实回调计数，创建/调度/断言失败传播；始终关闭Page，不创建DLL/CDP/外网连接。
async fn sample(mode:&str)->Result<Value>{
    let mut page=EmbeddedPage::new(None,Default::default(),None,Default::default(),None).await?;
    let result=async{
        page.evaluate("huaibao.clock.freeze();globalThis.ticks=0;globalThis.ids=[setInterval(()=>ticks++,1),setInterval(()=>ticks++,1)];JSON.stringify(true)").await?;
        let expression=if mode=="shift" {"huaibao.clock.shift(9000).then(value=>JSON.stringify(value))"}else{"huaibao.clock.advance(9000,{maxTasks:30000,timeoutMs:20000}).then(value=>JSON.stringify(value))"};
        let start=Instant::now();let operation=decode(page.evaluate(expression).await?)?;let wall_ms=start.elapsed().as_secs_f64()*1000.0;
        let before=decode(page.evaluate("JSON.stringify(ticks)").await?)?;
        if mode=="shift" {
            ensure!(before==json!(0)&&operation["dropped"]==json!(18000),"shift ran or lost callbacks: {before}, {operation}");
            page.evaluate("huaibao.clock.advance(1).then(value=>JSON.stringify(value))").await?;
        }else{ensure!(before==json!(18000),"advance callback count: {before}");}
        let after=decode(page.evaluate("ids.forEach(clearInterval);JSON.stringify(ticks)").await?)?;
        if mode=="shift"{ensure!(after==json!(2),"shift history replayed: {after}");}
        Ok::<_,anyhow::Error>(json!({"mode":mode,"logicalMs":9000,"wallMs":wall_ms,"callbacksBeforeCycle":before,"callbacksAfterCycle":after,"result":operation}))
    }.await;
    let closed=page.close().await;let value=result?;closed?;Ok(value)
}

/// 运行两个Core实例；无参数，返回进程结果，初始化/测试失败传播；使用现有quick生产图，不构建DLL或renderer测试图。
fn main()->Result<()>{
    let _checksum=moli_file_checksum::Runtime::start()?;
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(tokio::task::LocalSet::new().run_until(async{
        let advance=sample("advance").await?;let shift=sample("shift").await?;
        println!("{}",json!({"passed":true,"samples":[advance,shift]}));Ok(())
    }))
}
