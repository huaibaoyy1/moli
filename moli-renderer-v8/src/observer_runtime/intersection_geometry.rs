use super::*;

#[derive(Clone, Copy, Default)]
struct RootlessInlineStyleFacts {
    overflow_clips: bool,
    overflow_x_clips: bool,
    overflow_y_clips: bool,
    has_vertical_geometry_hint: bool,
}

struct CachedRootlessInlineStyleFacts {
    source: String,
    facts: RootlessInlineStyleFacts,
}

#[derive(Default)]
pub(super) struct RootlessIntersectionGeometryCache {
    inline_style_facts: HashMap<NativeNodeId, CachedRootlessInlineStyleFacts>,
    subtree_has_flow_content: HashMap<NativeNodeId, bool>,
    preceding_flow_counts: HashMap<NativeNodeId, usize>,
    prefix_cursors: HashMap<NativeNodeId, (Option<NativeNodeId>, usize)>,
    #[cfg(test)]
    inline_style_parse_count: usize,
}

impl RootlessIntersectionGeometryCache {
    pub(super) fn clear(&mut self) {
        self.inline_style_facts.clear();
        self.subtree_has_flow_content.clear();
        self.preceding_flow_counts.clear();
        self.prefix_cursors.clear();
    }

    fn inline_style_facts(
        &mut self,
        dom_host: &DomHost,
        handle: NativeNodeId,
    ) -> RootlessInlineStyleFacts {
        let Some(source) = dom_host
            .node(handle)
            .and_then(|node| node.as_element())
            .and_then(|element| {
                let name = element.normalized_attribute_name("style");
                element.attribute(&name)
            })
        else {
            self.inline_style_facts.remove(&handle);
            return RootlessInlineStyleFacts::default();
        };
        if let Some(cached) = self.inline_style_facts.get(&handle)
            && cached.source == source
        {
            return cached.facts;
        }

        let declarations = parse_css_declaration_list(source);
        #[cfg(test)]
        {
            self.inline_style_parse_count += 1;
        }
        let property_clips = |property: &str| {
            declarations
                .iter()
                .find_map(|entry| {
                    entry
                        .name
                        .trim()
                        .eq_ignore_ascii_case(property)
                        .then(|| entry.value.trim().to_ascii_lowercase())
                })
                .filter(|value| !value.is_empty())
                .as_deref()
                .is_some_and(overflow_value_clips)
        };
        let facts = RootlessInlineStyleFacts {
            overflow_clips: property_clips("overflow"),
            overflow_x_clips: property_clips("overflow-x"),
            overflow_y_clips: property_clips("overflow-y"),
            has_vertical_geometry_hint: declarations.iter().any(|entry| {
                ROOTLESS_IO_VERTICAL_GEOMETRY_PROPERTIES
                    .iter()
                    .any(|property| entry.name.trim().eq_ignore_ascii_case(property))
            }),
        };
        self.inline_style_facts.insert(
            handle,
            CachedRootlessInlineStyleFacts {
                source: source.to_owned(),
                facts,
            },
        );
        facts
    }
}


#[derive(Clone, Copy, Default)]
pub(super) struct IntersectionRectData {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

#[derive(Clone, Copy)]
pub(super) struct IntersectionEntryMetrics {
    pub(super) is_intersecting: bool,
    pub(super) ratio: f64,
    pub(super) target_rect: IntersectionRectData,
    pub(super) root_rect: IntersectionRectData,
    pub(super) intersection_rect: IntersectionRectData,
}

#[derive(Clone, Copy)]
pub(super) struct LastReportedIntersection {
    pub(super) is_intersecting: bool,
    pub(super) ratio: f64,
}

impl IntersectionRectData {
    pub(super) fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub(super) fn intersection(self, other: Self) -> Self {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);
        if right < left || bottom < top {
            Self::default()
        } else {
            Self::new(left, top, right - left, bottom - top)
        }
    }

    pub(super) fn intersection_bounds(self, other: Self) -> Self {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);
        if right < left || bottom < top {
            Self::default()
        } else {
            Self::new(left, top, right - left, bottom - top)
        }
    }

    pub(super) fn intersects_or_touches(self, other: Self) -> bool {
        self.x <= other.x + other.width
            && self.x + self.width >= other.x
            && self.y <= other.y + other.height
            && self.y + self.height >= other.y
    }

    pub(super) fn expand_by_margin(self, margins: [f64; 4]) -> Self {
        Self::new(
            self.x - margins[3],
            self.y - margins[0],
            (self.width + margins[1] + margins[3]).max(0.0),
            (self.height + margins[0] + margins[2]).max(0.0),
        )
    }

    pub(super) fn to_object<'s>(self, scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Object> {
        create_rect_object(scope, self.x, self.y, self.width, self.height)
    }

    pub(super) fn area(self) -> f64 {
        (self.width.max(0.0)) * (self.height.max(0.0))
    }
}

fn rect_from_intersection_geometry(
    runtime: &JsContextHost,
    handle: NativeNodeId,
) -> IntersectionRectData {
    let rect = compute_mock_intersection_client_rect(runtime, handle);
    IntersectionRectData::new(rect.left, rect.top, rect.width, rect.height)
}

// The helpers below belong exclusively to the legacy `LayoutPolicy::Mock`
// IntersectionObserver branch and read **only** the inline `style="..."`
// attribute. The default OnDemand branch batches real layout queries in
// `observer_runtime::intersection` and never calls them.
//
// The compatibility path intentionally does not consult the cascade: doing so
// on every ancestor of every IO target on every mutation previously produced
// an effective infinite loop on stylesheet-heavy pages (see
// docs/intersection-observer-no-layout-2026-05-12.md).
//
// The observer store keeps the exact inline facts as derived state until the
// next DOM mutation. The trade-off remains that stylesheet-driven `overflow`
// / geometry on ancestors and the IO root is not detected. This is documented
// as a known precision loss.
fn element_attribute_value(
    dom_host: &DomHost,
    handle: NativeNodeId,
    attribute: &str,
) -> Option<String> {
    dom_host
        .node(handle)
        .and_then(|node| node.as_element())
        .and_then(|element| {
            let name = element.normalized_attribute_name(attribute);
            element.attribute(&name).map(str::to_owned)
        })
        .filter(|value| !value.trim().is_empty())
}

fn class_has_token(class: &str, expected: &str) -> bool {
    class
        .split_ascii_whitespace()
        .any(|token| token.eq_ignore_ascii_case(expected))
}

fn rootless_target_has_hidden_class_hint(dom_host: &DomHost, target: NativeNodeId) -> bool {
    element_attribute_value(dom_host, target, "class")
        .as_deref()
        .is_some_and(|class| {
            class_has_token(class, "hidden")
                || class_has_token(class, "hide")
                || class_has_token(class, "invisible")
                || class_has_token(class, "collapsed")
                || class_has_token(class, "sr-only")
        })
}

fn scrollport_rect(runtime: &JsContextHost, handle: NativeNodeId) -> IntersectionRectData {
    let rect = compute_mock_intersection_scrollport_client_rect(runtime, handle);
    IntersectionRectData::new(rect.left, rect.top, rect.width, rect.height)
}

fn overflow_value_clips(value: &str) -> bool {
    matches!(value, "hidden" | "clip" | "scroll" | "auto" | "overlay")
}

fn node_establishes_scroll_clip(
    cache: &mut RootlessIntersectionGeometryCache,
    dom_host: &DomHost,
    handle: NativeNodeId,
) -> bool {
    let facts = cache.inline_style_facts(dom_host, handle);
    facts.overflow_clips || facts.overflow_x_clips || facts.overflow_y_clips
}

fn clip_intersection_by_scroll_ancestors(
    cache: &mut RootlessIntersectionGeometryCache,
    runtime: &JsContextHost,
    dom_host: &DomHost,
    target: NativeNodeId,
    stop_root: Option<NativeNodeId>,
    mut intersection_rect: IntersectionRectData,
    options: &IntersectionObserverOptions,
) -> IntersectionRectData {
    let mut current = dom_host.node(target).and_then(|node| node.parent_node());
    while let Some(ancestor) = current {
        if Some(ancestor) == stop_root {
            break;
        }
        if node_establishes_scroll_clip(cache, dom_host, ancestor) {
            let clip_rect = rect_from_intersection_geometry(runtime, ancestor);
            let clip_rect = clip_rect.expand_by_margin(root_margin_components(
                &options.scroll_margin,
                clip_rect.width,
            ));
            intersection_rect = intersection_rect.intersection(clip_rect);
        }
        current = dom_host.node(ancestor).and_then(|node| node.parent_node());
    }
    intersection_rect
}

fn clip_bounds_by_scroll_ancestors(
    cache: &mut RootlessIntersectionGeometryCache,
    runtime: &JsContextHost,
    dom_host: &DomHost,
    target: NativeNodeId,
    stop_root: Option<NativeNodeId>,
    mut clip_rect: IntersectionRectData,
    options: &IntersectionObserverOptions,
) -> IntersectionRectData {
    let mut current = dom_host.node(target).and_then(|node| node.parent_node());
    while let Some(ancestor) = current {
        if Some(ancestor) == stop_root {
            break;
        }
        if node_establishes_scroll_clip(cache, dom_host, ancestor) {
            let ancestor_rect = rect_from_intersection_geometry(runtime, ancestor);
            let ancestor_rect = ancestor_rect.expand_by_margin(root_margin_components(
                &options.scroll_margin,
                ancestor_rect.width,
            ));
            clip_rect = clip_rect.intersection_bounds(ancestor_rect);
        }
        current = dom_host.node(ancestor).and_then(|node| node.parent_node());
    }
    clip_rect
}

pub(super) fn is_ancestor_or_self(dom_host: &DomHost, ancestor: NativeNodeId, node: NativeNodeId) -> bool {
    let mut current = Some(node);
    while let Some(handle) = current {
        if handle == ancestor {
            return true;
        }
        current = dom_host
            .node(handle)
            .and_then(|candidate| candidate.parent_node());
    }
    false
}

fn target_has_parent(dom_host: &DomHost, target: NativeNodeId) -> bool {
    dom_host
        .node(target)
        .and_then(|node| node.parent_node())
        .is_some()
}

fn root_is_observable(dom_host: &DomHost, root: NativeNodeId, target: NativeNodeId) -> bool {
    dom_host.is_connected(root)
        || target_has_parent(dom_host, root)
        || target == root
        || target_has_parent(dom_host, target)
}

pub(super) fn node_is_intersection_root(dom_host: &DomHost, node: NativeNodeId) -> bool {
    dom_host
        .node(node)
        .is_some_and(|node| node.is_element() || node.is_document())
}

pub(super) fn node_is_intersection_target(dom_host: &DomHost, node: NativeNodeId) -> bool {
    dom_host.node(node).is_some_and(|node| node.is_element())
}

pub(super) fn target_is_intersection_observable(
    dom_host: &DomHost,
    target: NativeNodeId,
    options: &IntersectionObserverOptions,
) -> bool {
    if let Some(root) = options.root {
        return is_ancestor_or_self(dom_host, root, target)
            && root_is_observable(dom_host, root, target);
    }
    dom_host.is_connected(target) || target_has_parent(dom_host, target)
}

fn rootless_target_has_inline_vertical_geometry_hint(
    cache: &mut RootlessIntersectionGeometryCache,
    dom_host: &DomHost,
    target: NativeNodeId,
) -> bool {
    cache
        .inline_style_facts(dom_host, target)
        .has_vertical_geometry_hint
}

fn rootless_node_is_viewport_boundary(dom_host: &DomHost, handle: NativeNodeId) -> bool {
    dom_host.node(handle).is_some_and(|node| {
        node.is_document()
            || matches!(
                node.local_name(),
                Some("html" | "body" | "frameset" | "main")
            )
    })
}

fn rootless_node_is_rendered_element(dom_host: &DomHost, handle: NativeNodeId) -> bool {
    dom_host.node(handle).is_some_and(|node| {
        node.is_element()
            && !matches!(
                node.local_name(),
                Some("head" | "title" | "meta" | "link" | "style" | "script" | "template")
            )
    })
}

fn rootless_element_has_intrinsic_box_hint(dom_host: &DomHost, handle: NativeNodeId) -> bool {
    dom_host.node(handle).is_some_and(|node| {
        matches!(
            node.local_name(),
            Some(
                "audio"
                    | "button"
                    | "canvas"
                    | "embed"
                    | "frame"
                    | "iframe"
                    | "img"
                    | "input"
                    | "object"
                    | "select"
                    | "svg"
                    | "textarea"
                    | "video"
            )
        )
    })
}

fn rootless_subtree_has_flow_content(
    cache: &mut RootlessIntersectionGeometryCache,
    dom_host: &DomHost,
    root: NativeNodeId,
) -> bool {
    if let Some(has_content) = cache.subtree_has_flow_content.get(&root).copied() {
        return has_content;
    }
    let mut stack = vec![root];
    let mut visited = 0;
    let has_content = 'scan: {
        while let Some(handle) = stack.pop() {
            visited += 1;
            if visited > ROOTLESS_IO_SUBTREE_SCAN_LIMIT {
                break 'scan true;
            }
            let Some(node) = dom_host.node(handle) else {
                continue;
            };
            if node
                .as_text()
                .is_some_and(|text| !text.data().trim().is_empty())
            {
                break 'scan true;
            }
            if !node.is_element() {
                continue;
            }
            if rootless_target_has_hidden_class_hint(dom_host, handle) {
                continue;
            }
            if rootless_target_has_inline_vertical_geometry_hint(cache, dom_host, handle)
                || rootless_element_has_intrinsic_box_hint(dom_host, handle)
            {
                break 'scan true;
            }
            stack.extend(node.child_ids(dom_host.dom()));
        }
        false
    };
    cache.subtree_has_flow_content.insert(root, has_content);
    has_content
}

fn rootless_previous_flow_unit_count(
    cache: &mut RootlessIntersectionGeometryCache,
    dom_host: &DomHost,
    handle: NativeNodeId,
    count_limit: usize,
) -> usize {
    if let Some(count) = cache.preceding_flow_counts.get(&handle).copied() {
        return count.min(count_limit);
    }
    let Some(parent) = dom_host.node(handle).and_then(|node| node.parent_node()) else {
        return 0;
    };
    let Some(parent_node) = dom_host.node(parent) else {
        return 0;
    };
    let first_child = parent_node.child_ids(dom_host.dom()).next();
    let (mut sibling, mut count) = cache
        .prefix_cursors
        .get(&parent)
        .copied()
        .unwrap_or((first_child, 0));
    while let Some(current) = sibling {
        cache.preceding_flow_counts.insert(current, count);
        if current == handle {
            break;
        }
        if count < ROOTLESS_IO_FLOW_COUNT_LIMIT
            && rootless_subtree_has_flow_content(cache, dom_host, current)
        {
            count += 1;
        }
        sibling = dom_host.next_sibling(current);
    }
    cache.prefix_cursors.insert(parent, (sibling, count));
    cache
        .preceding_flow_counts
        .get(&handle)
        .copied()
        .unwrap_or(count)
        .min(count_limit)
}

fn rootless_content_flow_top(
    cache: &mut RootlessIntersectionGeometryCache,
    dom_host: &DomHost,
    target: NativeNodeId,
) -> Option<f64> {
    let mut path = Vec::new();
    let mut current = Some(target);
    while let Some(handle) = current {
        if rootless_node_is_viewport_boundary(dom_host, handle) {
            break;
        }
        if !rootless_node_is_rendered_element(dom_host, handle) {
            return None;
        }
        path.push(handle);
        current = dom_host.node(handle).and_then(|node| node.parent_node());
    }

    let mut count = 0;
    for handle in path.into_iter().rev() {
        let remaining = ROOTLESS_IO_FLOW_COUNT_LIMIT.saturating_sub(count);
        if remaining == 0 {
            break;
        }
        count += rootless_previous_flow_unit_count(cache, dom_host, handle, remaining);
    }
    Some((count as f64) * ROOTLESS_IO_CONTENT_FLOW_STEP_PX)
}

fn rootless_intersection_target_rect(
    cache: &mut RootlessIntersectionGeometryCache,
    runtime: &JsContextHost,
    dom_host: &DomHost,
    target: NativeNodeId,
    root_rect: IntersectionRectData,
) -> IntersectionRectData {
    let mut target_rect = rect_from_intersection_geometry(runtime, target);
    if rootless_target_has_hidden_class_hint(dom_host, target) {
        return IntersectionRectData::new(
            root_rect.x + root_rect.width + 1.0,
            target_rect.y,
            0.0,
            0.0,
        );
    }
    if target_rect.y >= root_rect.y + root_rect.height
        && !rootless_target_has_inline_vertical_geometry_hint(cache, dom_host, target)
        && let Some(content_flow_top) = rootless_content_flow_top(cache, dom_host, target)
        && content_flow_top < target_rect.y
    {
        // Mock geometry counts every preceding element as a fixed-height
        // flow box. Chromium GUI gives empty wrapper trees zero height, and
        // Ctrip's lazy chunks observe exactly those wrapper/sentinel nodes. For
        // rootless IO only, re-estimate vertical flow from preceding sibling
        // subtrees that have text, intrinsic boxes, or inline geometry hints.
        // This stays cascade-free while avoiding the "all empty wrappers are
        // 24px tall" false negative.
        target_rect.y = content_flow_top;
    }
    target_rect
}

pub(super) fn threshold_adjusted_is_intersecting(
    raw_is_intersecting: bool,
    ratio: f64,
    thresholds: &[f64],
) -> bool {
    if !raw_is_intersecting {
        return false;
    }
    thresholds
        .iter()
        .copied()
        .filter(|threshold| *threshold > 0.0)
        .min_by(|left, right| left.partial_cmp(right).unwrap_or(Ordering::Equal))
        .is_none_or(|threshold| ratio >= threshold)
}

pub(super) fn queue_intersection_entry(
    state: &mut IntersectionObserverState,
    target: NativeNodeId,
    metrics: IntersectionEntryMetrics,
) {
    state.queued_entries.push(QueuedIntersectionEntry {
        target,
        metrics,
        time: timestamp_millis(),
    });
    state.last_reported_entries.insert(
        target,
        LastReportedIntersection {
            is_intersecting: metrics.is_intersecting,
            ratio: metrics.ratio,
        },
    );
}

pub(super) fn mock_intersection_entry_metrics(
    runtime: &JsContextHost,
    dom_host: &DomHost,
    target: NativeNodeId,
    options: &IntersectionObserverOptions,
    rootless_geometry_cache: &mut RootlessIntersectionGeometryCache,
) -> IntersectionEntryMetrics {
    if let Some(root) = options.root {
        let target_rect = rect_from_intersection_geometry(runtime, target);
        let root_clips = node_establishes_scroll_clip(rootless_geometry_cache, dom_host, root);
        let root_rect = if root_clips {
            scrollport_rect(runtime, root)
        } else {
            rect_from_intersection_geometry(runtime, root)
        };
        let root_rect = root_rect.expand_by_margin(root_margin_components(
            &options.root_margin,
            root_rect.width,
        ));
        let root_rect = if root_clips {
            root_rect.expand_by_margin(root_margin_components(
                &options.scroll_margin,
                root_rect.width,
            ))
        } else {
            root_rect
        };
        if !target_is_intersection_observable(dom_host, target, options) {
            return IntersectionEntryMetrics {
                is_intersecting: false,
                ratio: 0.0,
                target_rect,
                root_rect,
                intersection_rect: IntersectionRectData::default(),
            };
        }
        let clip_bounds = clip_bounds_by_scroll_ancestors(
            rootless_geometry_cache,
            runtime,
            dom_host,
            target,
            options.root,
            root_rect,
            options,
        );
        let intersection_rect = clip_intersection_by_scroll_ancestors(
            rootless_geometry_cache,
            runtime,
            dom_host,
            target,
            options.root,
            target_rect.intersection(root_rect),
            options,
        );
        let raw_is_intersecting = target_rect.intersects_or_touches(clip_bounds);
        let ratio = if target_rect.area() > 0.0 {
            (intersection_rect.area() / target_rect.area()).clamp(0.0, 1.0)
        } else if raw_is_intersecting {
            1.0
        } else {
            0.0
        };
        let is_intersecting =
            threshold_adjusted_is_intersecting(raw_is_intersecting, ratio, &options.thresholds);
        return IntersectionEntryMetrics {
            is_intersecting,
            ratio,
            target_rect,
            root_rect,
            intersection_rect,
        };
    }
    let is_intersecting = dom_host.is_connected(target)
        || dom_host
            .node(target)
            .and_then(|node| node.parent_node())
            .is_some();
    let root_rect = IntersectionRectData::new(0.0, 0.0, 1920.0, 1080.0)
        .expand_by_margin(root_margin_components(&options.root_margin, 1920.0));
    let target_rect = if dom_host.is_connected(target) {
        // Rootless IO is part of the lazy-load surface. Use bounded mock
        // geometry for connected targets, but avoid trusting deep DOM flow
        // counts when there is no inline vertical geometry hint. Real SPA
        // pages often observe plain wrapper/sentinel nodes that Chromium lays
        // out in the first screen; a false negative prevents lazy chunks from
        // ever loading.
        rootless_intersection_target_rect(
            rootless_geometry_cache,
            runtime,
            dom_host,
            target,
            root_rect,
        )
    } else if is_intersecting {
        IntersectionRectData::new(125.0, 125.0, 5.0, 5.0)
    } else {
        IntersectionRectData::default()
    };
    let clip_bounds = clip_bounds_by_scroll_ancestors(
        rootless_geometry_cache,
        runtime,
        dom_host,
        target,
        None,
        root_rect,
        options,
    );
    let intersection_rect = clip_intersection_by_scroll_ancestors(
        rootless_geometry_cache,
        runtime,
        dom_host,
        target,
        None,
        target_rect.intersection(root_rect),
        options,
    );
    let raw_is_intersecting = is_intersecting && target_rect.intersects_or_touches(clip_bounds);
    let ratio = if target_rect.area() > 0.0 {
        (intersection_rect.area() / target_rect.area()).clamp(0.0, 1.0)
    } else if raw_is_intersecting {
        1.0
    } else {
        0.0
    };
    let is_intersecting =
        threshold_adjusted_is_intersecting(raw_is_intersecting, ratio, &options.thresholds);
    IntersectionEntryMetrics {
        is_intersecting,
        ratio,
        target_rect,
        root_rect,
        intersection_rect,
    }
}

pub(super) fn thresholds_crossed(
    previous: LastReportedIntersection,
    current: LastReportedIntersection,
    thresholds: &[f64],
) -> bool {
    if previous.is_intersecting != current.is_intersecting {
        return true;
    }
    intersection_threshold_index(previous.ratio, thresholds)
        != intersection_threshold_index(current.ratio, thresholds)
}

fn intersection_threshold_index(ratio: f64, thresholds: &[f64]) -> usize {
    thresholds
        .iter()
        .position(|threshold| *threshold > ratio)
        .unwrap_or(thresholds.len())
}


#[cfg(test)]
mod tests {
    use super::{
        LastReportedIntersection, RootlessIntersectionGeometryCache, intersection_threshold_index,
        rootless_previous_flow_unit_count, thresholds_crossed,
    };
    use crate::dom::native::{DomHost, NativeDom};
    use moli_css_parse::{normalize_root_margin, root_margin_components};

    fn test_host() -> DomHost {
        DomHost::from_dom(NativeDom::new_html(
            url::Url::parse("https://observer-derived-state.test/").expect("valid test URL"),
        ))
    }

    #[test]
    fn root_margin_helpers_are_available_to_observer_runtime() {
        assert_eq!(
            normalize_root_margin("10px /*comment*/ 5% 0 -2.5px").as_deref(),
            Some("10px 5% 0px -2.5px")
        );
        assert_eq!(
            root_margin_components("10px 5% 0px -2.5px", 200.0),
            [10.0, 10.0, 0.0, -2.5]
        );
    }

    #[test]
    fn intersection_threshold_index_uses_first_threshold_greater_than_ratio() {
        let thresholds = [0.0, 0.25, 0.5, 0.75, 1.0];
        assert_eq!(intersection_threshold_index(0.0, &thresholds), 1);
        assert_eq!(intersection_threshold_index(0.24, &thresholds), 1);
        assert_eq!(intersection_threshold_index(0.25, &thresholds), 2);
        assert_eq!(intersection_threshold_index(0.5, &thresholds), 3);
        assert_eq!(intersection_threshold_index(1.0, &thresholds), 5);
    }

    #[test]
    fn threshold_zero_queues_on_intersection_state_change_not_ratio_growth() {
        let edge_adjacent = LastReportedIntersection {
            is_intersecting: true,
            ratio: 0.0,
        };
        let partially_visible = LastReportedIntersection {
            is_intersecting: true,
            ratio: 0.1,
        };
        assert!(
            !thresholds_crossed(edge_adjacent, partially_visible, &[0.0]),
            "threshold 0 should not report again when only the positive ratio changes",
        );

        let outside = LastReportedIntersection {
            is_intersecting: false,
            ratio: 0.0,
        };
        assert!(
            thresholds_crossed(outside, edge_adjacent, &[0.0]),
            "isIntersecting changes must still report even when the ratio stays zero",
        );
    }

    #[test]
    fn nonzero_threshold_reports_only_when_threshold_index_changes() {
        assert!(thresholds_crossed(
            LastReportedIntersection {
                is_intersecting: true,
                ratio: 0.49,
            },
            LastReportedIntersection {
                is_intersecting: true,
                ratio: 0.5,
            },
            &[0.5],
        ));
        assert!(!thresholds_crossed(
            LastReportedIntersection {
                is_intersecting: true,
                ratio: 0.5,
            },
            LastReportedIntersection {
                is_intersecting: true,
                ratio: 0.75,
            },
            &[0.5],
        ));
    }

    #[test]
    fn rootless_inline_style_facts_parse_once_and_track_source_changes() {
        let mut host = test_host();
        let target = host.create_element("div");
        assert!(host.set_attribute(target, "style", "overflow: hidden; top: 10px; color: red",));
        let mut cache = RootlessIntersectionGeometryCache::default();

        let first = cache.inline_style_facts(&host, target);
        let second = cache.inline_style_facts(&host, target);
        assert!(first.overflow_clips);
        assert!(first.has_vertical_geometry_hint);
        assert_eq!(cache.inline_style_facts.len(), 1);
        assert_eq!(cache.inline_style_parse_count, 1);
        assert_eq!(first.overflow_clips, second.overflow_clips);

        assert!(host.set_attribute(target, "style", "overflow: visible; color: blue"));
        let changed = cache.inline_style_facts(&host, target);
        assert!(!changed.overflow_clips);
        assert!(!changed.has_vertical_geometry_hint);
        assert_eq!(cache.inline_style_facts.len(), 1);
        assert_eq!(cache.inline_style_parse_count, 2);
    }

    #[test]
    fn rootless_flow_prefix_state_reuses_sibling_scans_and_clears_on_mutation() {
        let mut host = test_host();
        let parent = host.create_element("section");
        let mut children = Vec::new();
        for index in 0..64 {
            let child = host.create_element("div");
            if index % 2 == 0 {
                let text = host.create_text_node("content");
                assert!(host.append_child(child, text));
            }
            assert!(host.append_child(parent, child));
            children.push(child);
        }
        let mut cache = RootlessIntersectionGeometryCache::default();

        assert_eq!(
            rootless_previous_flow_unit_count(&mut cache, &host, children[63], 4096),
            32,
        );
        let cached_subtrees = cache.subtree_has_flow_content.len();
        assert_eq!(
            rootless_previous_flow_unit_count(&mut cache, &host, children[31], 4096),
            16,
        );
        assert_eq!(cache.subtree_has_flow_content.len(), cached_subtrees);

        let inserted = host.create_element("img");
        assert!(host.insert_before(parent, inserted, Some(children[0])));
        cache.clear();
        assert_eq!(
            rootless_previous_flow_unit_count(&mut cache, &host, children[63], 4096),
            33,
        );
    }
}
