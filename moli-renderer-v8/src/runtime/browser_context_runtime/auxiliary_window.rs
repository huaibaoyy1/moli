use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// Identity and lifetime of a script-created top-level browsing context.
/// Both its opener's reference and its own Page retain this handle.
#[derive(Clone, Debug)]
pub struct RendererAuxiliaryWindow(Arc<AuxiliaryWindowState>);

#[derive(Debug)]
struct AuxiliaryWindowState {
    id: u64,
    closed: AtomicBool,
    is_popup: AtomicBool,
    frame_sandbox: crate::document_runtime::DocumentSandboxPolicy,
}

impl RendererAuxiliaryWindow {
    pub(super) fn new(
        id: u64,
        frame_sandbox: crate::document_runtime::DocumentSandboxPolicy,
    ) -> Self {
        Self(Arc::new(AuxiliaryWindowState {
            id,
            closed: AtomicBool::new(false),
            is_popup: AtomicBool::new(false),
            frame_sandbox,
        }))
    }

    pub fn id(&self) -> u64 {
        self.0.id
    }

    pub fn is_closed(&self) -> bool {
        self.0.closed.load(Ordering::Acquire)
    }

    /// 记录创建时解析的popup状态；is_popup为原生window.open结果，返回空，无错误；仅新建上下文调用，命名窗口复用不改UI。
    pub(crate) fn set_is_popup(&self, is_popup: bool) { self.0.is_popup.store(is_popup, Ordering::Release); }

    /// 无参数；返回共享浏览上下文的popup状态，无错误；子Realm与opener观察同一原生记录。
    pub(crate) fn is_popup(&self) -> bool { self.0.is_popup.load(Ordering::Acquire) }

    pub(crate) fn frame_sandbox(&self) -> crate::document_runtime::DocumentSandboxPolicy {
        self.0.frame_sandbox
    }

    /// Returns true only for the first accepted close request.
    pub fn close(&self) -> bool {
        !self.0.closed.swap(true, Ordering::AcqRel)
    }
}

impl PartialEq for RendererAuxiliaryWindow {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for RendererAuxiliaryWindow {}

/// The Location operation accepted for an existing auxiliary context.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RendererAuxiliaryNavigationKind {
    Assign,
    Replace,
    Reload,
}
