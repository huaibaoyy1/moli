use super::*;

#[test]
fn containing_shadow_root_follows_light_and_shadow_tree_moves() {
    let mut host = DomHost::from_dom(NativeDom::new_html(Url::parse("https://shadow.test/").unwrap()));
    assert!(!host.has_shadow_roots());
    let light = host.create_element("main");
    assert!(host.append_child(host.document_handle(), light));
    let child = host.create_element("section");
    assert!(host.append_child(light, child));
    assert_eq!(host.containing_shadow_root(child), None);

    let shadow_host = host.create_element("div");
    assert!(host.append_child(light, shadow_host));
    let root = host.attach_shadow_root(shadow_host, "closed").unwrap();
    for _ in 0..2 {
        assert_eq!(host.containing_shadow_root(child), None);
        assert!(host.append_child(root, child));
        assert_eq!(host.containing_shadow_root(child), Some(root));
        assert!(host.remove_child(light, shadow_host));
        assert!(host.has_shadow_roots());
        assert_eq!(host.containing_shadow_root(child), Some(root));
        assert!(host.append_child(light, shadow_host));
        assert_eq!(host.containing_shadow_root(child), Some(root));
        assert!(host.append_child(light, child));
    }
    assert_eq!(host.containing_shadow_root(child), None);
}

#[test]
fn parser_shadow_root_handles_select_declarative_document_registries() {
    let mut host = DomHost::from_dom(NativeDom::new_html(Url::parse("https://shadow.test/").unwrap()));
    assert!(host.declarative_shadow_roots_with_document_registry().is_empty());

    let declarative_host = host.create_element("div");
    let mut declarative_init = ShadowRootInit::new("open");
    declarative_init.set_reference_target(Some("target-id".to_owned()));
    let declarative = host
        .attach_declarative_shadow_root_with_init(declarative_host, declarative_init)
        .unwrap();

    let null_host = host.create_element("div");
    let mut null_init = ShadowRootInit::new("open");
    null_init.set_null_custom_element_registry(true);
    let null = host.attach_declarative_shadow_root_with_init(null_host, null_init).unwrap();

    let imperative_host = host.create_element("div");
    let imperative = host.attach_shadow_root(imperative_host, "open").unwrap();

    assert_eq!(host.declarative_shadow_roots_with_document_registry(), vec![declarative]);
    let snapshots = host.snapshot_shadow_root_bindings();
    assert_eq!(snapshots.len(), 3);
    assert!(snapshots.iter().any(|binding| {
        binding.root == declarative && binding.init.reference_target() == Some("target-id")
    }));
    assert!(snapshots.iter().any(|binding| binding.root == null && binding.init.null_custom_element_registry()));
    assert!(snapshots.iter().any(|binding| binding.root == imperative && !binding.declarative));
}
