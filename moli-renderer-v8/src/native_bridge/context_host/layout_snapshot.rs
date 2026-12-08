use moli_layout::{FrozenLayoutTree, LayoutError, LayoutViewport};

use crate::{document_runtime::DomHandle, style_engine::{StyleViewport, StyloStyleEnvironment}};

/// 几何快照的原生输入代际；只存标量和样式代际，不持有DOM/JS对象或paint数据。
#[derive(Clone, Debug, PartialEq)]
pub(super) struct LayoutInputKey {
    pub(super) dom: u64,
    pub(super) fallback: u64,
    pub(super) documents: Vec<DocumentLayoutInput>,
    pub(super) interaction: u64,
    pub(super) resource: u64,
    pub(super) viewport: LayoutViewport,
    pub(super) style_viewport: StyleViewport,
    pub(super) environment: StyloStyleEnvironment,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct DocumentLayoutInput {
    pub(super) document: DomHandle,
    pub(super) owner: Option<(DomHandle, DomHandle)>,
    pub(super) mutations: u64,
    pub(super) style: (u64, u64),
    pub(super) scripting: bool,
    pub(super) scrolling_disabled: bool,
}

impl LayoutInputKey {
    /// 比较局部布局前后的输入。目标文档可在同步计算期间消费已排队的样式失效。
    /// DOM、资源、视口或其他文档输入改变时返回 false，避免发布不完整快照。
    pub(super) fn matches_after_child_layout(&self, after: &Self, document: DomHandle) -> bool {
        self.dom == after.dom && self.same_global_inputs(after)
            && self.documents.iter().zip(&after.documents).all(|(before, after)| {
                before.document == after.document && before.owner == after.owner && before.mutations == after.mutations
                    && before.scripting == after.scripting && before.scrolling_disabled == after.scrolling_disabled
                    && (before.document == document || before.style == after.style)
            })
    }

    fn same_global_inputs(&self, other: &Self) -> bool {
        self.fallback == other.fallback && self.interaction == other.interaction && self.resource == other.resource
            && self.viewport == other.viewport && self.style_viewport == other.style_viewport
            && self.environment == other.environment && self.documents.len() == other.documents.len()
    }

    /// 对比可影响构造的共享代际；允许主文档内联写入引起局部样式更新，具体样式另行核对。
    pub(super) fn same_box_tree_environment(&self, old: &Self, main: DomHandle) -> bool {
        self.same_global_inputs(old) && self.documents.iter().zip(&old.documents).all(|(current, prior)| {
            if current.document == main {
                prior.document == main && current.owner == prior.owner && current.style.0 == prior.style.0
                    && current.scripting == prior.scripting && current.scrolling_disabled == prior.scrolling_disabled
            } else { current == prior }
        })
    }

    /// 返回唯一发生变更的子文档和其嵌入节点。父文档、其他文档或全局约束变化时返回 None。
    fn changed_child(&self, previous: &Self) -> Option<(DomHandle, DomHandle)> {
        if !self.same_global_inputs(previous) { return None; }
        let mut changed = None;
        for (before, after) in previous.documents.iter().zip(&self.documents) {
            if before.document != after.document || before.owner != after.owner { return None; }
            if before == after { continue; }
            let (frame, _) = after.owner?;
            if changed.replace((after.document, frame)).is_some() { return None; }
        }
        let (document, frame) = changed?;
        if self.documents.iter().any(|input| input.owner.is_some_and(|(_, parent)| parent == document)) { return None; }
        Some((document, frame))
    }
}

struct LatestFrozenLayout {
    document: DomHandle,
    tree: Box<FrozenLayoutTree<DomHandle>>,
    input: LayoutInputKey,
    from_geometry: bool,
}

/// Single-slot storage for the latest successful frozen layout tree.
///
/// This owns exactly one recursively frozen snapshot. It has no separately
/// keyed child tree, working layout world, source index, hit-test index, Taffy
/// cache, style borrow, pass diagnostics, paint snapshot, timer, or invalidation
/// policy. Geometry demand refreshes the affected member or replaces this
/// single tree. Screen captures can also publish it; print projections do not.
#[derive(Default)]
pub(super) struct LatestLayoutTreeCache {
    latest: Option<LatestFrozenLayout>,
}

impl LatestLayoutTreeCache {
    pub(super) fn get(&self, document: DomHandle) -> Option<&FrozenLayoutTree<DomHandle>> {
        self.latest
            .as_ref()
            .filter(|snapshot| snapshot.document == document)
            .map(|snapshot| snapshot.tree.as_ref())
    }

    pub(super) fn get_for_root(&self, root: DomHandle) -> Option<&FrozenLayoutTree<DomHandle>> {
        self.latest.as_ref()?.tree.tree_for_root(root)
    }

    /// 比较快照输入；参数为Document和精确代际，返回是否可复用，无错误；不把计算缓存读者当作输入变化。
    pub(super) fn inputs_match(&self, document: DomHandle, input: &LayoutInputKey) -> bool {
        self.latest.as_ref().is_some_and(|snapshot| snapshot.document == document && snapshot.input == *input)
    }

    /// 返回已有快照中可独立刷新的子文档。父视口有效性由调用方核对。
    pub(super) fn changed_child(&self, document: DomHandle, input: &LayoutInputKey) -> Option<(DomHandle, DomHandle)> {
        let snapshot = self.latest.as_ref().filter(|snapshot| snapshot.document == document)?;
        input.changed_child(&snapshot.input)
    }

    /// 筛选输入未变的直属子文档；嵌套分支只有整组子文档身份和输入未变才可复用。
    /// 参数为父文档和当前代际，无错误，实际外层视口在父布局完成后核对。
    pub(super) fn reusable_frames(&self, document: DomHandle, input: &LayoutInputKey) -> Vec<(DomHandle, &FrozenLayoutTree<DomHandle>)> {
        let Some(snapshot) = self.latest.as_ref().filter(|snapshot| snapshot.from_geometry && snapshot.document == document && snapshot.input.same_global_inputs(input)) else { return Vec::new(); };
        let children_unchanged = snapshot.input.documents.iter().zip(&input.documents)
            .all(|(previous, current)| previous == current || (previous.document == document && current.document == document));
        snapshot.input.documents.iter().zip(&input.documents).filter_map(|(previous, current)| {
            let (frame, parent) = current.owner?;
            if parent != document || previous != current { return None; }
            let tree = snapshot.tree.embedded_frame_tree(frame)?;
            (children_unchanged || (tree.embedded_frames().len() == 0
                && !input.documents.iter().any(|entry| entry.owner.is_some_and(|(_, owner)| owner == current.document)))).then_some((frame, tree))
        }).collect()
    }

    /// 提交已计算的叶子文档与输入。替换失败时原快照及输入均保留。
    pub(super) fn publish_child(&mut self, frame: DomHandle, tree: FrozenLayoutTree<DomHandle>, input: LayoutInputKey) -> Result<bool, LayoutError> {
        let Some(snapshot) = self.latest.as_mut() else { return Ok(false); };
        if !snapshot.tree.replace_embedded_leaf(frame, tree)? { return Ok(false); }
        snapshot.input = input;
        Ok(true)
    }

    /// 发布唯一递归树；参数为Document/树/本次输入代际，无返回值或错误，旧树在替换时释放。
    pub(super) fn publish(&mut self, document: DomHandle, tree: FrozenLayoutTree<DomHandle>, input: LayoutInputKey, from_geometry: bool) {
        self.latest = Some(LatestFrozenLayout {
            document,
            tree: Box::new(tree),
            input,
            from_geometry,
        });
    }

    pub(super) fn clear(&mut self) {
        self.latest = None;
    }

    #[cfg(test)]
    pub(super) fn observability(
        &self,
    ) -> Option<(DomHandle, moli_layout::LayoutTreeRetentionMetrics)> {
        self.latest
            .as_ref()
            .map(|snapshot| (snapshot.document, snapshot.tree.retention_metrics()))
    }
}
