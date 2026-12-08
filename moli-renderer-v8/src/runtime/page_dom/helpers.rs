fn script_truthy_sleep_for(
    ms_to_next: Option<u64>,
    remaining: std::time::Duration,
) -> std::time::Duration {
    ms_to_next
        .map(std::time::Duration::from_millis)
        .unwrap_or(remaining)
        .min(remaining)
}

const DOM_STABLE_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(120);
const COMMAND_WAIT_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(100);

fn inspector_whitespace_character(character: char) -> bool {
    // Blink's WTF::IsSpaceOrNewline uses ASCII whitespace plus Unicode bidi
    // White_Space_Neutral characters. Rust's Unicode White_Space property is
    // slightly broader for these separator characters.
    character.is_whitespace()
        && !matches!(character, '\u{0085}' | '\u{00a0}' | '\u{2029}' | '\u{202f}')
}

pub(crate) fn inspector_whitespace_text_value(value: &str) -> bool {
    value.chars().all(inspector_whitespace_character)
}

pub(crate) fn inspector_whitespace_text_node(dom_host: &DomHost, handle: DomHandle) -> bool {
    matches!(
        dom_host.node(handle).map(Node::kind),
        Some(NodeData::Text(text)) if inspector_whitespace_text_value(text.data())
    )
}

pub(crate) fn inspector_whitespace_text_snapshot(snapshot: &DocumentNodeSnapshot) -> bool {
    snapshot.node_type == NodeType::Text as u8
        && inspector_whitespace_text_value(&snapshot.node_value)
}

fn child_content_document_belongs_to_top_target(
    top_document_url: &url::Url,
    child_document_url: &url::Url,
    same_origin_with_top: bool,
    has_opaque_origin: bool,
) -> bool {
    if has_opaque_origin {
        return false;
    }
    if same_origin_with_top {
        return true;
    }
    let top_site = moli_storage_key::site_for_url(top_document_url);
    top_site != "null" && top_site == moli_storage_key::site_for_url(child_document_url)
}

#[cfg(feature = "devtools-protocol")]
fn renderer_inspector_response_succeeded(
    messages: &[RendererRuntimeInspectorMessage],
    call_id: u64,
) -> bool {
    messages.iter().any(|message| {
        let RendererRuntimeInspectorMessage::Protocol(message) = message else {
            return false;
        };
        message.get("id").and_then(Value::as_u64) == Some(call_id) && message.get("error").is_none()
    })
}
const DOM_STABLE_COMPLETE_BASE_WINDOW: std::time::Duration = std::time::Duration::from_millis(350);
const DOM_STABLE_COMPLETE_RUNTIME_WINDOW: std::time::Duration =
    std::time::Duration::from_millis(1200);
const DOM_STABLE_INTERACTIVE_WINDOW: std::time::Duration = std::time::Duration::from_millis(1200);

#[cfg(feature = "devtools-protocol")]
fn runtime_inspector_response_message(
    messages: &[RendererRuntimeInspectorMessage],
    response_id: u64,
) -> Option<&Value> {
    messages.iter().find_map(|message| {
        let RendererRuntimeInspectorMessage::Protocol(message) = message else {
            return None;
        };
        (message.get("id").and_then(Value::as_u64) == Some(response_id)).then_some(message.value())
    })
}

fn dom_stable_window_for_snapshot(
    snapshot: &str,
    saw_post_domcontentloaded_runtime_work: bool,
    has_long_pending_timeout: bool,
) -> Option<std::time::Duration> {
    match snapshot.split('|').next().unwrap_or_default().trim() {
        "complete" => Some(
            if saw_post_domcontentloaded_runtime_work || has_long_pending_timeout {
                DOM_STABLE_COMPLETE_RUNTIME_WINDOW
            } else {
                DOM_STABLE_COMPLETE_BASE_WINDOW
            },
        ),
        "interactive" => Some(DOM_STABLE_INTERACTIVE_WINDOW),
        _ => None,
    }
}

fn dom_stable_sleep_for(
    ms_to_next: Option<u64>,
    stable_remaining: std::time::Duration,
    remaining: std::time::Duration,
) -> std::time::Duration {
    ms_to_next
        .map(std::time::Duration::from_millis)
        .unwrap_or(remaining)
        .min(DOM_STABLE_POLL_INTERVAL)
        .min(stable_remaining)
        .min(remaining)
}

pub(crate) fn live_document_node_snapshot(
    dom_host: &DomHost,
    node_id: DomHandle,
    depth: i32,
    parent_id: Option<DomHandle>,
    pierce: bool,
) -> Option<DocumentNodeSnapshot> {
    live_document_node_snapshot_with_budget(
        dom_host,
        node_id,
        depth,
        parent_id,
        pierce,
        true,
        false,
        MAX_DOM_OUTPUT_TREE_DEPTH,
    )
}

pub(crate) fn live_inspector_document_node_snapshot(
    dom_host: &DomHost,
    node_id: DomHandle,
    depth: i32,
    parent_id: Option<DomHandle>,
    pierce: bool,
    include_whitespace: bool,
) -> Option<DocumentNodeSnapshot> {
    live_document_node_snapshot_with_budget(
        dom_host,
        node_id,
        depth,
        parent_id,
        pierce,
        include_whitespace,
        true,
        MAX_DOM_OUTPUT_TREE_DEPTH,
    )
}

fn live_document_node_snapshot_with_budget(
    dom_host: &DomHost,
    node_id: DomHandle,
    depth: i32,
    parent_id: Option<DomHandle>,
    pierce: bool,
    include_whitespace: bool,
    force_single_text_child_at_depth_boundary: bool,
    remaining_tree_depth: usize,
) -> Option<DocumentNodeSnapshot> {
    let node = dom_host.node(node_id)?;
    let mut child_ids = dom_host.child_handles(node_id).collect::<Vec<_>>();
    let forced_single_text_child_id = if force_single_text_child_at_depth_boundary
        && depth == 0
        && let [only_child_id] = child_ids.as_slice()
        && matches!(dom_host.node(*only_child_id)?.kind(), NodeData::Text(_))
    {
        Some(*only_child_id)
    } else {
        None
    };
    child_ids
        .retain(|child| include_whitespace || !inspector_whitespace_text_node(dom_host, *child));
    let template_content_id = node
        .as_element()
        .and_then(|element| element.template_contents());
    let owner_document = dom_host
        .owner_document_handle(node_id)
        .unwrap_or_else(|| dom_host.document_handle());
    let document_url = dom_host
        .document_url_for_handle(owner_document)
        .map(url::Url::as_str)
        .unwrap_or("about:blank")
        .to_owned();
    let base_url = dom_host
        .document_base_url_for_handle(owner_document)
        .map(|url| url.as_str().to_owned())
        .unwrap_or_else(|| document_url.clone());

    let (
        node_type,
        node_name,
        local_name,
        node_value,
        namespace_uri,
        attributes,
        document_type_name,
        public_id,
        system_id,
        is_element,
        has_geometry,
    ) = match node.kind() {
        NodeData::Document(_) => (
            NodeType::Document as u8,
            "#document".to_owned(),
            String::new(),
            String::new(),
            None,
            Vec::new(),
            None,
            None,
            None,
            false,
            true,
        ),
        NodeData::DocumentType(document_type) => (
            NodeType::DocumentType as u8,
            document_type.name().to_owned(),
            String::new(),
            String::new(),
            None,
            Vec::new(),
            Some(document_type.name().to_owned()),
            Some(document_type.public_id().to_owned()),
            Some(document_type.system_id().to_owned()),
            false,
            false,
        ),
        NodeData::Element(element) => (
            NodeType::Element as u8,
            element.node_name(),
            element.local_name().to_owned(),
            String::new(),
            Some(element.namespace().to_owned()),
            element
                .attributes()
                .iter()
                .map(|attribute| DocumentNodeAttributeSnapshot {
                    local_name: attribute.name(),
                    value: attribute.value().to_owned(),
                })
                .collect(),
            None,
            None,
            None,
            true,
            true,
        ),
        NodeData::Text(text) => (
            NodeType::Text as u8,
            "#text".to_owned(),
            String::new(),
            text.data().to_owned(),
            None,
            Vec::new(),
            None,
            None,
            None,
            false,
            false,
        ),
        NodeData::CDataSection(cdata) => (
            NodeType::CDataSection as u8,
            "#cdata-section".to_owned(),
            String::new(),
            cdata.data().to_owned(),
            None,
            Vec::new(),
            None,
            None,
            None,
            false,
            false,
        ),
        NodeData::Comment(comment) => (
            NodeType::Comment as u8,
            "#comment".to_owned(),
            String::new(),
            comment.data().to_owned(),
            None,
            Vec::new(),
            None,
            None,
            None,
            false,
            false,
        ),
        NodeData::ProcessingInstruction(processing_instruction) => (
            NodeType::ProcessingInstruction as u8,
            "#processing-instruction".to_owned(),
            String::new(),
            processing_instruction.data().to_owned(),
            None,
            Vec::new(),
            None,
            None,
            None,
            false,
            false,
        ),
        NodeData::DocumentFragment(_) => (
            NodeType::DocumentFragment as u8,
            "#document-fragment".to_owned(),
            String::new(),
            String::new(),
            None,
            Vec::new(),
            None,
            None,
            None,
            false,
            false,
        ),
    };

    let next_depth = if depth > 0 { depth - 1 } else { depth };
    let next_tree_depth = remaining_tree_depth.checked_sub(1);
    let children = if depth != 0 {
        child_ids
            .iter()
            .copied()
            .filter_map(|child_id| {
                let next_tree_depth = next_tree_depth?;
                live_document_node_snapshot_with_budget(
                    dom_host,
                    child_id,
                    next_depth,
                    Some(node_id),
                    pierce,
                    include_whitespace,
                    force_single_text_child_at_depth_boundary,
                    next_tree_depth,
                )
            })
            .collect()
    } else if let Some(only_child_id) = forced_single_text_child_id
        && let Some(next_tree_depth) = next_tree_depth
    {
        live_document_node_snapshot_with_budget(
            dom_host,
            only_child_id,
            0,
            Some(node_id),
            pierce,
            include_whitespace,
            force_single_text_child_at_depth_boundary,
            next_tree_depth,
        )
        .into_iter()
        .collect()
    } else {
        Vec::new()
    };

    let shadow_root_type = dom_host.shadow_root_mode(node_id);
    let parent_id = parent_id.or_else(|| live_shadow_root_host_for_handle(dom_host, node_id));
    let shadow_roots = if pierce && depth != 0 {
        dom_host
            .shadow_root_handle(node_id)
            .and_then(|shadow_root_id| {
                live_document_node_snapshot_with_budget(
                    dom_host,
                    shadow_root_id,
                    next_depth,
                    Some(node_id),
                    pierce,
                    include_whitespace,
                    force_single_text_child_at_depth_boundary,
                    next_tree_depth?,
                )
            })
            .into_iter()
            .collect()
    } else {
        Vec::new()
    };
    let associated = template_content_id.and_then(|template_content_id| {
        Some(Box::new(DocumentNodeAssociatedSnapshot::TemplateContent(
            live_document_node_snapshot_with_budget(
                dom_host,
                template_content_id,
                0,
                None,
                pierce,
                include_whitespace,
                force_single_text_child_at_depth_boundary,
                next_tree_depth?,
            )?,
        )))
    });

    Some(DocumentNodeSnapshot {
        node_id,
        parent_id,
        inspector_identity: None,
        inspector_parent_identity: None,
        frontend_node_id: None,
        parent_frontend_node_id: None,
        backend_node_id: None,
        frame_id: None,
        node_type,
        node_name,
        local_name,
        node_value,
        child_count: child_ids.len(),
        document_url,
        base_url,
        namespace_uri,
        attributes,
        document_type_name,
        public_id,
        system_id,
        is_element,
        has_geometry,
        shadow_root_type,
        shadow_roots,
        pseudo_type: None,
        pseudo_elements: Vec::new(),
        associated,
        children,
    })
}

fn marker_pseudo_element_snapshot(
    originating_element: &DocumentNodeSnapshot,
) -> DocumentNodeSnapshot {
    DocumentNodeSnapshot {
        // Inspector-only pseudo elements use the originating element handle as
        // their renderer identity input. Backend/frontend ids are allocated
        // from the distinct pseudo-element registry key below.
        node_id: originating_element.node_id,
        parent_id: None,
        inspector_identity: Some(DocumentNodeInspectorIdentity::MarkerPseudoElement),
        inspector_parent_identity: None,
        frontend_node_id: None,
        parent_frontend_node_id: None,
        backend_node_id: None,
        frame_id: None,
        node_type: NodeType::Element as u8,
        node_name: "::marker".to_owned(),
        local_name: "::marker".to_owned(),
        node_value: String::new(),
        child_count: 0,
        document_url: originating_element.document_url.clone(),
        base_url: originating_element.base_url.clone(),
        namespace_uri: None,
        attributes: Vec::new(),
        document_type_name: None,
        public_id: None,
        system_id: None,
        is_element: true,
        has_geometry: false,
        shadow_root_type: None,
        shadow_roots: Vec::new(),
        pseudo_type: Some("marker".to_owned()),
        pseudo_elements: Vec::new(),
        associated: None,
        children: Vec::new(),
    }
}

fn live_shadow_root_host_for_handle(dom_host: &DomHost, root: DomHandle) -> Option<DomHandle> {
    dom_host.shadow_root_host(root).or_else(|| {
        let owner_document = dom_host
            .owner_document_handle(root)
            .unwrap_or_else(|| dom_host.document_handle());
        let mut stack = vec![owner_document];
        while let Some(candidate) = stack.pop() {
            if dom_host.shadow_root_handle(candidate) == Some(root) {
                return Some(candidate);
            }
            stack.extend(dom_host.child_handles(candidate));
        }
        None
    })
}

fn live_document_node_path_for_handle(dom_host: &DomHost, handle: DomHandle) -> Option<Vec<usize>> {
    let owner_document = dom_host.owner_document_handle(handle)?;
    let mut current = handle;
    let mut path = Vec::new();
    while current != owner_document {
        let parent = dom_host.dom().parent_node(current)?;
        let child_index = dom_host.child_index(parent, current)?;
        path.push(child_index);
        current = parent;
    }
    path.reverse();
    Some(path)
}

fn renderer_geometry_quad(quad: moli_layout::LayoutQuad) -> RendererGeometryQuad {
    let [top_left, top_right, bottom_right, bottom_left] = quad.points;
    RendererGeometryQuad {
        points: [
            f64::from(top_left.x),
            f64::from(top_left.y),
            f64::from(top_right.x),
            f64::from(top_right.y),
            f64::from(bottom_right.x),
            f64::from(bottom_right.y),
            f64::from(bottom_left.x),
            f64::from(bottom_left.y),
        ],
    }
}

fn rounded_css_integer(value: f32) -> i32 {
    value.round().clamp(i32::MIN as f32, i32::MAX as f32) as i32
}

fn script_truthy_predicate_expression(expression: &str) -> String {
    format!("((value) => typeof value === 'function' ? value() : value)(\n(\n{expression}\n)\n)")
}

fn evaluation_payload_is_truthy(payload: &Value) -> bool {
    if payload.get("exception").is_some() {
        return false;
    }

    match payload.get("type").and_then(Value::as_str) {
        Some("undefined") => false,
        Some("boolean") => payload
            .get("value")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        Some("number") => payload
            .get("value")
            .and_then(Value::as_f64)
            .is_some_and(|number| number != 0.0),
        Some("string") => payload
            .get("value")
            .and_then(Value::as_str)
            .is_some_and(|text| !text.is_empty()),
        Some("bigint") => payload
            .get("unserializableValue")
            .and_then(Value::as_str)
            .is_some_and(|value| value != "0"),
        Some("object") if payload.get("subtype").and_then(Value::as_str) == Some("null") => false,
        Some(_) => true,
        None => payload
            .get("value")
            .map_or(!payload.is_null(), |value| !value.is_null()),
    }
}
