use super::{
    DOM_STABLE_COMPLETE_BASE_WINDOW, DOM_STABLE_COMPLETE_RUNTIME_WINDOW,
    DOM_STABLE_INTERACTIVE_WINDOW, NodeType, child_content_document_belongs_to_top_target,
    dom_stable_window_for_snapshot, inspector_whitespace_text_value, live_document_node_snapshot,
    live_inspector_document_node_snapshot, script_truthy_sleep_for,
};
use crate::dom::native::{DomHost, NativeDom};

#[test]
fn inspector_whitespace_classification_matches_chromium() {
    assert!(inspector_whitespace_text_value(
        "\t\n\r \u{1680}\u{2003}\u{2028}\u{3000}"
    ));
    assert!(inspector_whitespace_text_value(""));
    for visible_separator in ['\u{0085}', '\u{00a0}', '\u{2029}', '\u{202f}'] {
        assert!(
            !inspector_whitespace_text_value(&visible_separator.to_string()),
            "Chromium keeps U+{:04X} in the default DOM projection",
            visible_separator as u32
        );
    }
}

#[test]
fn document_type_snapshot_preserves_native_name_case() {
    let mut host = DomHost::from_dom(NativeDom::new_html(
        url::Url::parse("https://doctype-snapshot.test/").expect("test URL"),
    ));
    let document = host.document_handle();
    let doctype = host.create_document_type("html", "", "");
    assert!(host.append_child(document, doctype));

    let snapshot =
        live_document_node_snapshot(&host, document, -1, None, true).expect("document snapshot");
    let doctype_snapshot = snapshot
        .children
        .iter()
        .find(|node| node.node_type == 10)
        .expect("doctype snapshot");

    assert_eq!(doctype_snapshot.node_name, "html");
    assert_eq!(doctype_snapshot.document_type_name.as_deref(), Some("html"));
}

#[test]
fn inspector_depth_boundary_forces_an_only_text_child_like_chromium() {
    let mut host = DomHost::from_dom(NativeDom::new_html(
        url::Url::parse("https://single-text-child.test/").expect("test URL"),
    ));
    let title = host.create_element("title");
    let title_text = host.create_text_node("Example Domain");
    assert!(host.append_child(title, title_text));

    let generic_snapshot = live_document_node_snapshot(&host, title, 0, None, false)
        .expect("generic shallow snapshot");
    assert!(generic_snapshot.children.is_empty());

    let inspector_snapshot =
        live_inspector_document_node_snapshot(&host, title, 0, None, false, false)
            .expect("inspector shallow snapshot");
    assert_eq!(inspector_snapshot.child_count, 1);
    assert_eq!(inspector_snapshot.children.len(), 1);
    assert_eq!(
        inspector_snapshot.children[0].node_type,
        NodeType::Text as u8
    );
    assert_eq!(inspector_snapshot.children[0].node_value, "Example Domain");

    let second_text = host.create_text_node("second");
    assert!(host.append_child(title, second_text));
    let multiple_children =
        live_inspector_document_node_snapshot(&host, title, 0, None, false, false)
            .expect("multiple-child inspector snapshot");
    assert_eq!(multiple_children.child_count, 2);
    assert!(multiple_children.children.is_empty());
}

#[test]
fn template_snapshot_exposes_shallow_content_fragment() {
    let mut host = DomHost::from_dom(NativeDom::new_html(
        url::Url::parse("https://template-snapshot.test/").expect("test URL"),
    ));
    let document = host.document_handle();
    let template = host.create_element("template");
    let template_content = host
        .parser_template_contents_handle(template)
        .expect("template content fragment");
    let article = host.create_element("article");
    assert!(host.append_child(template_content, article));
    assert!(host.append_child(document, template));

    let snapshot =
        live_document_node_snapshot(&host, document, -1, None, false).expect("document snapshot");
    let template_snapshot = snapshot
        .children
        .iter()
        .find(|node| node.node_id == template)
        .expect("template snapshot");
    let content_snapshot = template_snapshot
        .template_content()
        .expect("template content snapshot");

    assert_eq!(template_snapshot.child_count, 0);
    assert_eq!(content_snapshot.node_id, template_content);
    assert_eq!(content_snapshot.node_type, NodeType::DocumentFragment as u8);
    assert_eq!(content_snapshot.parent_id, None);
    assert_eq!(content_snapshot.child_count, 1);
    assert!(
        content_snapshot.children.is_empty(),
        "a template host only projects the shallow content fragment"
    );

    let direct_content_snapshot =
        live_document_node_snapshot(&host, template_content, -1, None, false)
            .expect("direct template content snapshot");
    assert_eq!(direct_content_snapshot.children.len(), 1);
    assert_eq!(direct_content_snapshot.children[0].node_id, article);
    assert_eq!(direct_content_snapshot.children[0].local_name, "article");
}

#[test]
fn inspector_content_document_stays_on_the_top_target_for_same_site_frames() {
    let top = url::Url::parse("https://app.example.test:8443/page").expect("top URL");
    let child = url::Url::parse("https://cdn.example.test/frame").expect("child URL");

    assert!(child_content_document_belongs_to_top_target(
        &top, &child, false, false
    ));
}

#[test]
fn inspector_content_document_omits_cross_site_and_opaque_frames() {
    let top = url::Url::parse("http://127.0.0.1:8000/page").expect("top URL");
    let cross_site = url::Url::parse("http://localhost:8000/frame").expect("cross-site child URL");
    let inherited = url::Url::parse("about:srcdoc").expect("srcdoc URL");

    assert!(!child_content_document_belongs_to_top_target(
        &top,
        &cross_site,
        false,
        false,
    ));
    assert!(!child_content_document_belongs_to_top_target(
        &top, &inherited, true, true,
    ));
    assert!(child_content_document_belongs_to_top_target(
        &top, &inherited, true, false,
    ));
}

#[test]
fn script_truthy_sleep_for_uses_remaining_when_no_runtime_timeout_is_pending() {
    let sleep_for = script_truthy_sleep_for(None, std::time::Duration::from_millis(180));
    assert_eq!(sleep_for, std::time::Duration::from_millis(180));
}

#[test]
fn script_truthy_sleep_for_respects_next_runtime_timeout() {
    let sleep_for = script_truthy_sleep_for(Some(40), std::time::Duration::from_millis(180));
    assert_eq!(sleep_for, std::time::Duration::from_millis(40));
}

#[test]
fn dom_stable_complete_window_stays_short_without_runtime_backlog() {
    let window =
        dom_stable_window_for_snapshot("complete|https://example.test/", false, false).unwrap();
    assert_eq!(window, DOM_STABLE_COMPLETE_BASE_WINDOW);
}

#[test]
fn dom_stable_complete_window_expands_after_runtime_backlog_is_seen() {
    let window =
        dom_stable_window_for_snapshot("complete|https://example.test/", true, false).unwrap();
    assert_eq!(window, DOM_STABLE_COMPLETE_RUNTIME_WINDOW);
}

#[test]
fn dom_stable_interactive_window_is_always_extended() {
    let window =
        dom_stable_window_for_snapshot("interactive|https://example.test/", false, false).unwrap();
    assert_eq!(window, DOM_STABLE_INTERACTIVE_WINDOW);
}

#[test]
fn dom_stable_complete_window_expands_for_long_pending_timeout() {
    let window =
        dom_stable_window_for_snapshot("complete|https://example.test/", false, true).unwrap();
    assert_eq!(window, DOM_STABLE_COMPLETE_RUNTIME_WINDOW);
}
