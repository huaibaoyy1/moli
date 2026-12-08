//! 无级联盒值只依赖自身内联与固定HTML默认，不让每次几何读取重复解析整个文档。
use std::collections::HashMap;
use moli_layout::ResolvedLayoutStyle;
use crate::{document_runtime::DomHandle,native_bridge::{JsContextHost,element::StyleObservation},dom::native::Node};
const LIMIT:usize=1024;
const RAW_LIMIT:usize=4096;
struct Entry { raw:String, tag:String, style:ResolvedLayoutStyle }
#[derive(Default)]
pub(crate) struct UncomputedStyleCache { entries:HashMap<DomHandle,Entry> }
impl UncomputedStyleCache {
    /// 准备单元素盒值；runtime/node为所属owner和元素，返回独立样式副本，无外部副作用/异常；比对自身内联，容量有界且移除断开节点。
    pub(crate) fn prepare(&mut self,runtime:&JsContextHost,node:DomHandle)->ResolvedLayoutStyle {
        let dom=runtime.dom_host();let raw=dom.get_attribute(node,"style").unwrap_or_default();let tag=dom.node(node).and_then(Node::as_element).map(|v|v.local_name()).unwrap_or_default();
        if let Some(entry)=self.entries.get(&node) { if entry.raw==raw&&entry.tag==tag { return entry.style.clone(); } }
        if self.entries.len()>=LIMIT { self.entries.retain(|node,_|dom.is_connected(*node));if self.entries.len()>=LIMIT { self.entries.clear(); } }
        let read=StyleObservation::new(runtime).read(node);let style=moli_layout::uncomputed_layout_style(|name|read.property(name));
        if raw.len()<=RAW_LIMIT { self.entries.insert(node,Entry{raw:raw.to_owned(),tag:tag.to_owned(),style:style.clone()}); }else{self.entries.remove(&node);}style
    }
}
