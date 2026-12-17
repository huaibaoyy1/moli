use crate::document_runtime::DomHandle;
use moli_dom::native::DomHost;

use super::{
    JsContextHost, collections,
    identity::{CollectionKind, LiveCollectionQueryKind},
};

const WINDOW_NAME_ELEMENTS: &[&str] = &["img", "form", "embed", "object"];
const DOCUMENT_ALL_NAME_ELEMENTS: &[&str] = &[
    "a", "button", "embed", "form", "frame", "frameset", "iframe", "img", "input", "map", "meta",
    "object", "select", "textarea",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LegacyNamedAccessKind {
    Window,
    DocumentAll,
}

pub(crate) fn html_element_name_attribute_is_exposed(
    local_name: &str,
    kind: LegacyNamedAccessKind,
) -> bool {
    name_elements(kind).contains(&local_name)
}

pub(crate) fn dom_element_name_attribute_is_exposed(
    dom: &DomHost,
    handle: DomHandle,
    kind: LegacyNamedAccessKind,
) -> bool {
    name_elements(kind)
        .iter()
        .any(|local_name| dom.is_html_element_named(handle, local_name))
}

pub(crate) fn window_named_item_handles(
    dom: &DomHost,
    root: DomHandle,
    name: &str,
) -> Vec<DomHandle> {
    dom.element_handles_by_id_or_name_matching_in_subtree(root, name, |handle| {
        dom_element_name_attribute_is_exposed(dom, handle, LegacyNamedAccessKind::Window)
    })
}

pub(crate) fn document_all_named_item_handles(dom: &DomHost, name: &str) -> Vec<DomHandle> {
    dom.element_handles_by_id_or_name_matching(name, |handle| {
        dom_element_name_attribute_is_exposed(dom, handle, LegacyNamedAccessKind::DocumentAll)
    })
}

pub(crate) fn build_window_named_items_collection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    root: DomHandle,
    name: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    Some(collections::build_live_collection_for_node(
        scope,
        runtime_ptr,
        root,
        CollectionKind::HtmlCollection,
        LiveCollectionQueryKind::WindowNamedItems,
        Some(name.to_owned()),
        false,
    ))
}

/// Document 命名属性中按 name 暴露的元素（HTML “Document named properties”）。
const DOCUMENT_NAME_ELEMENTS: &[&str] = &["embed", "form", "iframe", "img", "object"];

/// 判断元素在 document 命名属性中是否以当前键暴露。
/// 规则：embed/form/iframe/img/object 按非空 name；object 另按 id；img 仅在带非空 name 时另按 id。
/// shortcut: 未实现规范中 “exposed” 的 object/embed 嵌套过滤（被外层带回退内容的 object 包住时不应暴露），遇到真实页面需要时再补。
fn document_named_element_matches(
    dom: &DomHost,
    handle: DomHandle,
    by_id: bool,
    by_name: bool,
    has_name: bool,
) -> bool {
    (by_name
        && DOCUMENT_NAME_ELEMENTS
            .iter()
            .any(|local_name| dom.is_html_element_named(handle, local_name)))
        || (by_id
            && (dom.is_html_element_named(handle, "object")
                || (has_name && dom.is_html_element_named(handle, "img"))))
}

/// `document[name]` 命中的元素，按文档顺序；`document` 为该文档节点句柄（主文档或同一 DomHost 内的子文档）。
pub(crate) fn document_named_item_handles(
    dom: &DomHost,
    document: DomHandle,
    name: &str,
) -> Vec<DomHandle> {
    dom.element_handles_by_id_or_name_in_document(document, name, |handle, by_id, by_name, has_name| {
        document_named_element_matches(dom, handle, by_id, by_name, has_name)
    })
}

/// document 支持的命名属性名（枚举顺序为贡献元素的文档顺序，去重）；只用于枚举，会遍历整棵文档树。
pub(crate) fn document_named_property_names(dom: &DomHost, document: DomHandle) -> Vec<String> {
    dom.element_id_or_name_keys_in_document(document, |handle, by_id, by_name, has_name| {
        document_named_element_matches(dom, handle, by_id, by_name, has_name)
    })
}

/// 同名多个元素时 `document[name]` 返回的实时 HTMLCollection（以文档为根）。
pub(crate) fn build_document_named_items_collection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    document: DomHandle,
    name: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    Some(collections::build_live_collection_for_node(
        scope,
        runtime_ptr,
        document,
        CollectionKind::HtmlCollection,
        LiveCollectionQueryKind::DocumentNamedItems,
        Some(name.to_owned()),
        false,
    ))
}

fn name_elements(kind: LegacyNamedAccessKind) -> &'static [&'static str] {
    match kind {
        LegacyNamedAccessKind::Window => WINDOW_NAME_ELEMENTS,
        LegacyNamedAccessKind::DocumentAll => DOCUMENT_ALL_NAME_ELEMENTS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_name_attribute_candidates_are_scoped_by_consumer() {
        for local_name in ["img", "form", "embed", "object"] {
            assert!(html_element_name_attribute_is_exposed(
                local_name,
                LegacyNamedAccessKind::Window
            ));
        }
        for local_name in ["a", "button", "iframe", "input", "meta", "applet", "div"] {
            assert!(!html_element_name_attribute_is_exposed(
                local_name,
                LegacyNamedAccessKind::Window
            ));
        }
        for local_name in [
            "a", "button", "embed", "form", "frame", "frameset", "iframe", "img", "input", "map",
            "meta", "object", "select", "textarea",
        ] {
            assert!(html_element_name_attribute_is_exposed(
                local_name,
                LegacyNamedAccessKind::DocumentAll
            ));
        }
        for local_name in ["applet", "div", "svg"] {
            assert!(!html_element_name_attribute_is_exposed(
                local_name,
                LegacyNamedAccessKind::DocumentAll
            ));
        }
    }
}
