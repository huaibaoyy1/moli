use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::atomic::Ordering};
use moli_file_checksum::{Registry, SearchParams, SearchResult, SearchTask};
use moli_page_types::{NativeFileChecksumObserver, FileChecksumEventKind, FileChecksumFound, FileChecksumFoundNotice, FileChecksumUnsupported};
use tokio::sync::{oneshot, watch};
use crate::worker::{WorkerHandle, WorkerToParentMessage, WorkerSpawnOptions, WorkerScriptSource, WorkerScriptKind, WorkerGlobalKind};

pub(crate) struct NativePage { registry: Registry, retired: watch::Sender<bool>, batch: RefCell<Batch>, observer: Option<NativeFileChecksumObserver>, document: u64 }
#[derive(Default)]
struct Batch { targets: HashMap<String, Option<usize>>, pending: Vec<Pending> }
struct Pending { key: String, params: SearchParams, sender: oneshot::Sender<Result<(SearchTask, Metadata), String>> }
struct Metadata { target: String, width: String, start: i64, end: i64 }
impl Drop for NativePage {
    /// 默认Realm或构建失败释放状态时取消未完成任务和通知；无参数/返回，重复退休安全，不影响其他文档。
    fn drop(&mut self) { self.retired.send_replace(true);if let Some(observer)=&self.observer {observer.retire_document(self.document);} }
}

impl NativePage {
    /// 为新文档建立纯Rust状态；observer为可选宿主事件接收端，返回独立登记表，无错误或V8跨线程访问。
    fn new(observer: Option<NativeFileChecksumObserver>) -> Self {
        let (retired, _) = watch::channel(false);let document=observer.as_ref().map_or(0,NativeFileChecksumObserver::begin_document);
        Self { registry: Registry::default(), retired, batch: RefCell::new(Batch::default()), observer, document }
    }
    /// 先汇总同一轮的全局END；params已校验，首次返回接收端，重复只合并相同候选构造，无额外搜索或句柄。
    fn queue(&self, params: SearchParams) -> Option<oneshot::Receiver<Result<(SearchTask, Metadata), String>>> {
        let key=params.target.to_ascii_lowercase();let mut batch=self.batch.borrow_mut();
        if let Some(index)=batch.targets.get(&key).copied() {
            if let Some(index)=index {
                let current=&mut batch.pending[index].params;
                if current.hex_width==params.hex_width && current.first1==params.first1 && current.first2==params.first2 && current.ends==params.ends && current.temp==params.temp { current.end=current.end.max(params.end); }
            }
            return None;
        }
        let index=batch.pending.len();let (sender,receiver)=oneshot::channel();batch.targets.insert(key.clone(),Some(index));batch.pending.push(Pending { key, params, sender });Some(receiver)
    }
    /// 在任务和微任务结束后提交一次；无参数/返回，错误交首次接收端；先释放batch借用，再通知计算池及异步接收者。
    fn flush(&self) {
        let pending={ let mut batch=self.batch.borrow_mut();let pending=std::mem::take(&mut batch.pending);for job in &pending {batch.targets.insert(job.key.clone(),None);}pending };
        for job in pending {
            if job.sender.is_closed() {continue;}
            let metadata=Metadata {target:job.params.target.clone(),width:job.params.hex_width.clone(),start:0,end:job.params.end};
            let task=self.registry.submit(job.params).map_err(|error|error.to_string()).and_then(|task|task.ok_or_else(||"native task was already submitted".to_owned()));
            let _=job.sender.send(task.map(|task|(task,metadata)));
        }
    }
}

/// Worker后端选择；丢弃分支不建立后端执行资源，普通Worker保持原有JS行为。
pub(crate) enum NativeWorker { Js, Discard, Ready(WorkerHandle) }
/// 安装新文档状态；scope为默认Realm，enabled来自PageOptions，observer为纯Rust句柄，无返回和业务错误。
pub(crate) fn set_enabled(scope: &mut v8::PinScope<'_, '_>, enabled: bool, observer: Option<NativeFileChecksumObserver>) {
    let context=scope.get_current_context();if enabled { if context.get_slot::<NativePage>().is_none() {context.set_slot(Rc::new(NativePage::new(observer)));} } else {retire(scope);}
}
/// 退休文档并取消等待；scope属于旧Realm，无返回，不投递旧结果或旧宿主通知。
pub(crate) fn retire(scope: &mut v8::PinScope<'_, '_>) {
    if let Some(page)=scope.get_current_context().remove_slot::<NativePage>() {page.retired.send_replace(true);if let Some(observer)=&page.observer {observer.retire_document(page.document);}}
}
/// 读取当前Realm状态；返回可选共享所有者，无副作用或错误。
pub(crate) fn page(scope: &mut v8::PinScope<'_, '_>) -> Option<Rc<NativePage>> {scope.get_current_context().get_slot::<NativePage>()}
/// 提交本轮参数汇总；scope为任务末尾Realm，无返回，退休文档不计算。
pub(crate) fn flush(scope: &mut v8::PinScope<'_, '_>) {if let Some(page)=page(scope) && !*page.retired.borrow() {page.flush();}}

/// 选择经典Dedicated后端；返回普通/丢弃/原生句柄；未知宽度只通知宿主，合法任务错误通过原error通道交付。
pub(crate) fn try_spawn(options: &WorkerSpawnOptions, page: Option<Rc<NativePage>>) -> NativeWorker {
    let Some(page)=page else {return NativeWorker::Js;};if *page.retired.borrow() {return NativeWorker::Discard;}
    if options.script_kind!=WorkerScriptKind::Classic || !matches!(options.global_kind,WorkerGlobalKind::Dedicated {..}) {return NativeWorker::Js;}
    let WorkerScriptSource::Text(source)=&options.script_source else {return NativeWorker::Js;};
    let params=match moli_file_checksum::parse_source(source) {
        Ok(None)=>return NativeWorker::Js,
        Ok(Some(params))=>Ok(params),
        Err(moli_file_checksum::Error::UnsupportedWidth {hex_width,target})=>{
            if let Some(observer)=&page.observer && observer.is_listening(FileChecksumEventKind::UnsupportedWidth) {observer.unsupported(page.document,FileChecksumUnsupported {target,hex_width});}
            return NativeWorker::Discard;
        }
        Err(error)=>Err(error.to_string()),
    };
    let task=match params.map(|params|page.queue(params)) {Ok(None)=>return NativeWorker::Discard,Ok(Some(task))=>Ok(task),Err(error)=>Err(error)};
    let (mut handle,sender,terminated)=WorkerHandle::new_native();let mut retired=page.retired.subscribe();let filename=options.script_url.clone();let observer=page.observer.clone();let document=page.document;
    let completion=tokio::spawn(async move {
        // 只等待Rust任务；终止或文档退役会释放接收端，SearchTask自行协作取消，不同步等待宿主回调。
        let result:Result<(SearchResult,Metadata),String>=tokio::select! {biased;_ = retired.changed()=>return,result=async {
            match task {Ok(receiver)=>match receiver.await {Ok(Ok((task,metadata)))=>task.result().await.map(|result|(result,metadata)).map_err(|error|error.to_string()),Ok(Err(error))=>Err(error),Err(_)=>Err("native task was cancelled before submission".to_owned())},Err(error)=>Err(error)}
        }=>result};
        if terminated.load(Ordering::Acquire)||*retired.borrow() {return;}
        let message=match result {
            Ok((result,metadata))=>{
                let notification=match (&result.candidate,result.z,observer) {
                    (Some(candidate),Some(z),Some(observer)) if observer.is_listening(FileChecksumEventKind::Found)=>Some(FileChecksumFoundNotice::new(observer,document,FileChecksumFound {target:metadata.target,hex_width:metadata.width,candidate:candidate.clone(),z,start:metadata.start,end:metadata.end,candidates_searched:result.candidates_searched,duration_ms:result.duration_ns as f64/1_000_000.0})),
                    _=>None,
                };
                WorkerToParentMessage::NativeResult {candidate:result.candidate,filename,notification}
            }
            Err(message)=>WorkerToParentMessage::native_completion_error(message,filename),
        };
        let _=sender.send(message);
    });handle.set_native_completion(completion.abort_handle());NativeWorker::Ready(handle)
}
