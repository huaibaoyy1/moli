//! 元素输入只保留原生节点与文档身份，不把V8引用放入待执行任务。
use super::{JsContextHost, huaibao_dom, node};
use crate::{document_runtime::DomHandle, frame_owner_model::FrameDocumentTaskOwner, runtime::RendererDocumentLifecycleIdentity, util::throw_type_error};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PointerAction { Click, Down, Up }

#[derive(Clone, Copy)]
pub(crate) struct ElementInputTarget {
    pub(crate) handle: DomHandle,
    document: DomHandle,
    owner: FrameDocumentTaskOwner,
    root: Option<RendererDocumentLifecycleIdentity>,
}

/// 读取目标所属的活动文档身份；host/handle为原生节点，返回文档和owner，不存在或退役返回None；不刷新布局、不产生事件。
fn document_owner(host: &JsContextHost, handle: DomHandle) -> Option<(DomHandle, FrameDocumentTaskOwner)> {
    let document=host.dom_host().owner_document_handle(handle)?;
    let owner=if document==host.document_handle() { host.current_main_document_task_owner()? } else {
        let frame=host.child_browsing_context_host_for_document_handle(document)?;
        if !host.child_browsing_context_is_live(frame) { return None; }
        host.current_child_document_task_owner(frame)?
    };
    Some((document,owner))
}

impl ElementInputTarget {
    /// 校验排队期间的节点与文档；host为当前Page宿主，返回是否仍连接且身份一致，无错误或状态变更；每次可观察输入前调用。
    pub(crate) fn is_current(self, host: &JsContextHost) -> bool {
        host.root_document_lifecycle_identity()==self.root && host.dom_host().is_connected(self.handle)
            && document_owner(host,self.handle)==Some((self.document,self.owner))
    }
}

/// 校验真实Element或深层CSS目标；scope/value为调用Realm和参数，返回不含V8引用的目标，非法参数/无匹配/离树节点抛TypeError，选择器错误沿用SyntaxError；纯校验先于输入队列。
pub(crate) fn target<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<ElementInputTarget> {
    let Some((host,document))=huaibao_dom::owner(scope) else { throw_type_error(scope,"native input requires a live Window owner");return None; };
    let handle=if value.is_string() {
        let selector=value.to_string(scope)?.to_rust_string_lossy(scope);
        match huaibao_dom::collect(unsafe { &*host },document,&selector) {
            Ok(handles)=>match handles.into_iter().next(){Some(handle)=>handle,None=>{throw_type_error(scope,"native input selector matched no element");return None;}},
            Err(error)=>{node::throw_native_selector_error_for_selector(scope,&selector,&error);return None;}
        }
    } else {
        let Ok(object)=v8::Local::<v8::Object>::try_from(value) else {throw_type_error(scope,"native input requires an Element or CSS selector");return None;};
        if !crate::web_api_interfaces::Element::is_instance(scope,object) {throw_type_error(scope,"native input requires an Element or CSS selector");return None;}
        let Ok((object_host,handle))=node::node_runtime_and_handle_from_object_or_detached(scope,object) else {throw_type_error(scope,"native input requires a native Element");return None;};
        if object_host!=host {throw_type_error(scope,"native input target belongs to another Page");return None;}
        handle
    };
    let runtime=unsafe { &*host };
    let Some((document,owner))=document_owner(runtime,handle) else {throw_type_error(scope,"native input target document is unavailable");return None;};
    if !runtime.dom_host().is_connected(handle) {throw_type_error(scope,"native input target is detached");return None;}
    Some(ElementInputTarget {handle,document,owner,root:runtime.root_document_lifecycle_identity()})
}
