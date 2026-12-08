use moli_dom::native::{DomHost, NativeDom};

/// 验证子文档常用写入只推进自己的布局版本，跨文档移动提升为全局失效。
/// 无参数。出现漏记或错误归属时断言失败。
#[test]
fn layout_revision_tracks_document_and_adoption() {
    let url = url::Url::parse("https://example.test/").unwrap();
    let mut host = DomHost::from_dom(NativeDom::new_html(url));
    let parent = host.document_handle();
    let child = host.create_detached_html_document();
    let element = host.create_parser_element_without_attributes_for_document(
        child, "main".to_owned(), "http://www.w3.org/1999/xhtml".to_owned(), None,
    );
    assert!(host.append_child(child, element));
    host.mark_subtree_connected_preserving_owner_document(child);
    let (parent_version, child_version, fallback) = (
        host.document_layout_version(parent), host.document_layout_version(child), host.layout_fallback_version(),
    );
    let dom_version = host.dom_version();
    assert_eq!(host.single_inline_style_mutation_since(dom_version), None);
    assert!(host.set_attribute(element, "style", "width: 40px"));
    assert_eq!(host.single_inline_style_mutation_since(dom_version), Some(element));
    let style_version = host.dom_version();
    assert!(host.set_text_content(element, "first"));
    assert_eq!(host.single_inline_style_mutation_since(dom_version), None);
    assert_eq!(host.single_inline_style_mutation_since(style_version), None);
    assert!(host.set_text_content(element, "second"));
    assert!(host.document_layout_version(child) > child_version);
    assert!(host.dom_version() > dom_version);
    assert_eq!(host.document_layout_version(parent), parent_version);
    assert_eq!(host.layout_fallback_version(), fallback);
    assert!(host.append_child(parent, element));
    assert!(host.layout_fallback_version() > fallback);
    assert_eq!(host.owner_document_handle(element), Some(parent));
}
