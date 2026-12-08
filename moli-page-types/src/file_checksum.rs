//! 原生文件校验的纯数据通知；不包含V8句柄，宿主事件在页面消息完成后交付。
use std::sync::Arc;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileChecksumEventKind { Found, UnsupportedWidth }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileChecksumFound { pub target: String, pub hex_width: String, pub candidate: String, pub z: i64, pub start: i64, pub end: i64, pub candidates_searched: u64, pub duration_ms: f64 }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileChecksumUnsupported { pub target: String, pub hex_width: String }

/// Page拥有的通知接收端；实现必须非阻塞，不进入V8，不同步调用宿主函数。
pub trait NativeFileChecksumSink: Send + Sync {
    /// 开始文档；无参数，返回唯一代号，无业务错误，不退休仍有效的其他文档。
    fn begin_document(&self) -> u64;
    /// 退休document及其未交付通知；无返回/错误，不同步调用宿主。
    fn retire_document(&self, document: u64);
    /// 只读检查kind是否有订阅；返回布尔，无状态修改或错误。
    fn is_listening(&self, kind: FileChecksumEventKind) -> bool;
    /// 发布document的命中详情；无返回/错误，调用点须在网页消息事件之后，不阻塞等待handler。
    fn found(&self, document: u64, event: FileChecksumFound);
    /// 发布document的不支持宽度事件；无返回/错误，不占用合法任务登记。
    fn unsupported(&self, document: u64, event: FileChecksumUnsupported);
}

#[derive(Clone)]
pub struct NativeFileChecksumObserver(Arc<dyn NativeFileChecksumSink>);
impl NativeFileChecksumObserver {
    /// 包装宿主接收端；sink须线程安全，返回共享句柄，无错误，禁止暴露原生指针。
    pub fn new(sink: Arc<dyn NativeFileChecksumSink>) -> Self { Self(sink) }
    /// 开始新文档；无参数，返回代号，无业务错误，旧文档迟到通知须被实现拒绝。
    pub fn begin_document(&self) -> u64 { self.0.begin_document() }
    /// 退休指定文档；document为创建时的代号，无返回和错误，不影响后继文档。
    pub fn retire_document(&self, document: u64) { self.0.retire_document(document); }
    /// 只读判断订阅；kind为事件类型，返回布尔，无状态修改或错误。
    pub fn is_listening(&self, kind: FileChecksumEventKind) -> bool { self.0.is_listening(kind) }
    /// 发布不支持宽度；参数是文档及纯数据，无返回/错误，不运行页面或宿主JS。
    pub fn unsupported(&self, document: u64, event: FileChecksumUnsupported) { self.0.unsupported(document, event); }
}
impl std::fmt::Debug for NativeFileChecksumObserver { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("NativeFileChecksumObserver") } }
impl PartialEq for NativeFileChecksumObserver { fn eq(&self, other: &Self) -> bool { Arc::ptr_eq(&self.0, &other.0) } }

#[derive(Clone, Debug)]
pub struct FileChecksumFoundNotice { observer: NativeFileChecksumObserver, document: u64, event: FileChecksumFound }
impl FileChecksumFoundNotice {
    /// 保存命中详情；参数均为纯Rust值，返回待交付通知，无错误；只能在原Worker消息派发后deliver。
    pub fn new(observer: NativeFileChecksumObserver, document: u64, event: FileChecksumFound) -> Self { Self { observer, document, event } }
    /// 消费并发布一次通知；无参数/返回，不等待宿主，退休文档由接收端丢弃。
    pub fn deliver(self) { self.observer.0.found(self.document, self.event); }
}
