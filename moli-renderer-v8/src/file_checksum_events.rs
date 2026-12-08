//! Page独立控制通道的原生搜索通知；长等不占Page执行队列，关闭/换代唤醒等待者。
use std::{collections::{HashSet, VecDeque}, sync::{Arc, Mutex}};
use anyhow::{Result, bail, ensure, Context};
use serde_json::{Value, json};
use tokio::sync::Notify;
use moli_page_types::{FileChecksumEventKind as Kind, FileChecksumFound, FileChecksumUnsupported, NativeFileChecksumObserver, NativeFileChecksumSink};

#[derive(Default)]
struct State { next: u64, document: u64, documents: HashSet<u64>, closed: bool, subscriptions: [Option<Subscription>; 2] }
struct Subscription { id: u64, events: VecDeque<(u64, usize, Value)>, bytes: usize, overflow: bool }
#[derive(Default)]
struct Shared { state: Mutex<State>, changed: Notify }
#[derive(Clone, Default)]
pub struct FileChecksumController(Arc<Shared>);

impl FileChecksumController {
    /// 返回只含Rust能力的观察句柄；无参数，返回共享observer，无错误，不含V8对象。
    pub fn observer(&self) -> NativeFileChecksumObserver { NativeFileChecksumObserver::new(Arc::new(self.clone())) }
    /// 关闭本会话全部订阅；无参数/返回，幂等且唤醒长等，不执行宿主回调。
    pub fn close(&self) { let mut state=self.0.state.lock().unwrap();state.closed=true;state.documents.clear();state.subscriptions=[None,None];drop(state);self.0.changed.notify_waiters(); }
    /// 等待会话关闭；无参数，返回跨线程Future，无错误，不借Page，用于中断等待消息的宿主操作。
    pub fn wait_closed(&self) -> impl std::future::Future<Output=()> + Send + 'static + use<> {
        let this=self.clone();async move { loop { let changed=this.0.changed.notified();tokio::pin!(changed);changed.as_mut().enable();if this.0.state.lock().unwrap().closed {return;}changed.await; } }
    }
    /// 执行订阅变更；request为会话已校验JSON，返回订阅编号或空，错误不改变既有订阅。
    pub fn control(&self, request: &Value) -> Result<Value> {
        let action=request.get("action").and_then(Value::as_str).context("checksum action required")?;
        if action=="close" { self.close();return Ok(Value::Null); }
        let index=kind_index(request)?;
        let mut state=self.0.state.lock().unwrap();
        ensure!(!state.closed,"fileChecksum session is closed");
        match action {
            "start" => {
                ensure!(state.subscriptions[index].is_none(),"fileChecksum listener is already active");
                ensure!(state.next<9_007_199_254_740_991,"fileChecksum subscriptions exhausted");
                state.next+=1;let id=state.next;
                state.subscriptions[index]=Some(Subscription { id, events: VecDeque::new(), bytes:0, overflow:false });Ok(json!(id))
            }
            "stop" => {
                let id=subscription_id(request)?;
                if state.subscriptions[index].as_ref().is_some_and(|sub|sub.id==id) { state.subscriptions[index]=None; }
                drop(state);self.0.changed.notify_waiters();Ok(Value::Null)
            }
            _ => bail!("unknown fileChecksum control action"),
        }
    }
    /// 消费下一通知；request指定kind/subscription，返回可跨线程等待的Future；停止/关闭返回inactive，溢出明确报错，不阻断计算。
    pub fn next(&self, request: &Value) -> impl std::future::Future<Output=Result<Value>> + Send + 'static + use<> {
        let key=kind_index(request).and_then(|kind|Ok((kind,subscription_id(request)?)));let this=self.clone();
        async move {
            let (kind,id)=key?;
            loop {
                let changed=this.0.changed.notified();tokio::pin!(changed);changed.as_mut().enable();
                {
                    let mut state=this.0.state.lock().unwrap();
                    if state.closed { return Ok(json!({"active":false})); }
                    let Some(sub)=state.subscriptions[kind].as_mut().filter(|sub|sub.id==id) else { return Ok(json!({"active":false})); };
                    ensure!(!sub.overflow,"fileChecksum notification queue overflow");
                    if let Some((_,bytes,event))=sub.events.pop_front() { sub.bytes-=bytes;return Ok(json!({"active":true,"event":event})); }
                }
                changed.await;
            }
        }
    }
    /// 发布当前文档事件；参数为类型及纯JSON，无返回；最多256条积压，超限使订阅明确失败而非悄悄漏通知。
    fn publish(&self, document:u64, index:usize, event:Value) {
        let mut state=self.0.state.lock().unwrap();
        if state.closed || !state.documents.contains(&document) { return; }
        // 按真实字符串存储量限制积压，避免少量超长候选绕过256条的数量上限。
        let bytes=event.as_object().map_or(256,|fields|256+fields.iter().map(|(key,value)|key.len()+value.as_str().map_or(16,str::len)).sum::<usize>());
        if let Some(sub)=state.subscriptions[index].as_mut() {
            if sub.events.len()>=256 || sub.bytes.saturating_add(bytes)>16*1024*1024 { sub.events.clear();sub.bytes=0;sub.overflow=true; }
            else if !sub.overflow {sub.bytes+=bytes;sub.events.push_back((document,bytes,event));}
        }
        drop(state);self.0.changed.notify_waiters();
    }
}

impl NativeFileChecksumSink for FileChecksumController {
    /// 允许准备中的新文档与旧文档短暂共存；无参数，返回独立代号，避免失败导航误退休旧文档通知。
    fn begin_document(&self)->u64 { let mut state=self.0.state.lock().unwrap();state.document+=1;let document=state.document;state.documents.insert(document);document }
    /// 只移除指定旧文档及尚未交付通知；无返回/错误，不清理新文档或其他订阅。
    fn retire_document(&self, document:u64) { let mut state=self.0.state.lock().unwrap();state.documents.remove(&document);for sub in state.subscriptions.iter_mut().flatten(){sub.events.retain(|(owner,_,_)|*owner!=document);sub.bytes=sub.events.iter().map(|(_,bytes,_)|bytes).sum();} }
    fn is_listening(&self, kind:Kind)->bool { let state=self.0.state.lock().unwrap();!state.closed && state.subscriptions[match kind {Kind::Found=>0,Kind::UnsupportedWidth=>1}].is_some() }
    fn found(&self, document:u64, event:FileChecksumFound) { if let Ok(event)=serde_json::to_value(event){self.publish(document,0,event);} }
    fn unsupported(&self, document:u64, event:FileChecksumUnsupported) { if let Ok(event)=serde_json::to_value(event){self.publish(document,1,event);} }
}
/// 校验事件类型；request为控制JSON，返回固定索引，未知值报错，无状态变更。
fn kind_index(request:&Value)->Result<usize> { match request.get("kind").and_then(Value::as_str) {Some("found")=>Ok(0),Some("unsupportedWidth")=>Ok(1),_=>bail!("unknown fileChecksum event kind")} }
/// 校验订阅编号；request为控制JSON，返回安全整数，缺省/非法报错，不修改订阅。
fn subscription_id(request:&Value)->Result<u64> { request.get("subscription").and_then(Value::as_u64).filter(|id|(1..=9_007_199_254_740_991).contains(id)).context("invalid fileChecksum subscription") }
