mod box_tree_reuse;
mod inline_svg;
mod source_view;
mod uncomputed;
pub(crate) use uncomputed::UncomputedStyleCache;
mod style_resolver;

use std::collections::HashMap;

use moli_layout::{
    DocumentLayoutServices, EmbeddedFrameRenderer, FrozenLayoutTree, LayoutPassRequest, LayoutPassResult,
    LayoutViewport, build_layout_pass_with_template,
};

pub(crate) use box_tree_reuse::BoxTreeReuse;

use crate::{document_runtime::DomHandle, native_bridge::JsContextHost};

pub(crate) fn current_native_stylesheet_resources(
    runtime: &JsContextHost,
    root: DomHandle,
) -> Option<crate::style_engine::StylesheetResourceSnapshot> {
    let mut reads = crate::native_bridge::element::StyleObservation::new(runtime);
    reads.read(root).stylesheet_resource_snapshot()
}

/// 生成原生布局。候选子文档由调用方核对代际；尺寸不符重新计算，布局错误向上传递。
pub(crate) fn build_native_layout_pass(
    runtime: &JsContextHost,
    root: DomHandle,
    services: &mut DocumentLayoutServices,
    embedded_document_services: &mut HashMap<DomHandle, DocumentLayoutServices>,
    request: LayoutPassRequest,
    reusable_frames: &[(DomHandle, &FrozenLayoutTree<DomHandle>)],
    box_tree: Option<(&mut BoxTreeReuse, Option<DomHandle>)>,
) -> Result<LayoutPassResult<DomHandle>, moli_layout::LayoutError> {
    let mut document_stack = Vec::new();
    build_native_layout_pass_recursive(
        runtime,
        root,
        services,
        embedded_document_services,
        request,
        &mut document_stack,
        reusable_frames,
        box_tree,
    )
}

fn build_native_layout_pass_recursive(
    runtime: &JsContextHost,
    root: DomHandle,
    services: &mut DocumentLayoutServices,
    embedded_document_services: &mut HashMap<DomHandle, DocumentLayoutServices>,
    request: LayoutPassRequest,
    document_stack: &mut Vec<DomHandle>,
    reusable_frames: &[(DomHandle, &FrozenLayoutTree<DomHandle>)],
    box_tree: Option<(&mut BoxTreeReuse, Option<DomHandle>)>,
) -> Result<LayoutPassResult<DomHandle>, moli_layout::LayoutError> {
    services.set_fonts_enabled(runtime.rendering().fonts);
    let document = runtime
        .dom_host()
        .owner_document_handle(root)
        .unwrap_or_else(|| runtime.document_handle());
    let request = request.with_environment(moli_layout::LayoutEnvironment {
        scrollbars_hidden: runtime.scrollbars_hidden(),
    });
    document_stack.push(document);
    let source = source_view::NativeLayoutSourceView::with_paint_resources(
        runtime,
        root,
        request.requests_paint(),
    );
    let mut styles =
        style_resolver::NativeLayoutStyleResolver::new(runtime, root, document, request.viewport);
    let result = {
        let mut frames = NativeEmbeddedFrameRenderer {
            runtime,
            reason: request.reason,
            capture_paint: request.requests_paint(),
            include_backgrounds: request.includes_backgrounds(),
            document_stack,
            embedded_document_services,
            reusable_frames,
            reused_count: 0,
        };
        let result = if let Some((cache, changed)) = box_tree {
            let started = std::time::Instant::now();
            let reusable = changed.is_some();
            let proof = changed.ok_or("mutation").and_then(|changed| cache.update(changed, &mut styles));
            let reuse = proof.is_ok();
            let validation_us = started.elapsed().as_micros();
            styles.recorded_styles = (reusable && !reuse).then(Vec::new);
            let result = build_layout_pass_with_template(&source, &mut styles, services, request, &mut frames, reusable.then_some(&mut cache.template), reuse);
            if !reuse {
                if let Some(recorded) = styles.recorded_styles.take() && cache.template.is_some() {
                    cache.styles = recorded;
                } else {
                    *cache = BoxTreeReuse::default();
                }
            }
            if moli_trace::cpu_profile_enabled() {
                tracing::info!(target: "moli_cpu_profile", stage = "layout_box_template", reused = reuse, attempted = reusable, miss = proof.err().unwrap_or(""), validation_us);
            }
            result
        } else {
            build_layout_pass_with_template(&source, &mut styles, services, request, &mut frames, None, false)
        };
        if frames.reused_count > 0 && moli_trace::cpu_profile_enabled() {
            tracing::info!(target: "moli_cpu_profile", stage = "layout_embedded_reuse", count = frames.reused_count);
        }
        result
    };
    if document_stack.len() > 1 && moli_trace::cpu_profile_enabled() && let Ok(pass) = &result {
        let metrics = pass.metrics;
        // 嵌入阶段的父耗时包含子布局，这条记录提供可扣除的子阶段并保留单独分类的能力。
        tracing::info!(target: "moli_cpu_profile", stage = "layout_embedded_pass", depth = document_stack.len() - 1,
            total_us = metrics.elapsed.as_micros(), box_tree_us = metrics.box_tree_elapsed.as_micros(),
            inline_preparation_us = metrics.inline_preparation_elapsed.as_micros(), numeric_layout_us = metrics.numeric_layout_elapsed.as_micros(),
            embedded_frame_us = metrics.embedded_frame_elapsed.as_micros());
    }
    styles.trace_profile(document);
    document_stack.pop();
    result
}

struct NativeEmbeddedFrameRenderer<'a> {
    runtime: &'a JsContextHost,
    reason: moli_layout::LayoutFlushReason,
    capture_paint: bool,
    include_backgrounds: bool,
    document_stack: &'a mut Vec<DomHandle>,
    embedded_document_services: &'a mut HashMap<DomHandle, DocumentLayoutServices>,
    reusable_frames: &'a [(DomHandle, &'a FrozenLayoutTree<DomHandle>)],
    reused_count: usize,
}

impl EmbeddedFrameRenderer<DomHandle> for NativeEmbeddedFrameRenderer<'_> {
    fn render_embedded_frame(
        &mut self,
        frame: DomHandle,
        viewport: LayoutViewport,
    ) -> Result<Option<moli_layout::EmbeddedFrameSnapshot<DomHandle>>, moli_layout::LayoutError>
    {
        const MAX_EMBEDDED_DOCUMENT_DEPTH: usize = 32;

        let Some(document) = self.runtime.child_browsing_context_document_handle(frame) else {
            return Ok(None);
        };
        if self.document_stack.len() >= MAX_EMBEDDED_DOCUMENT_DEPTH
            || self.document_stack.contains(&document)
        {
            return Ok(None);
        }
        let Some(root) = self
            .runtime
            .dom_host()
            .dom()
            .document_element_handle_for_document(document)
        else {
            return Ok(None);
        };
        // 这里的视口来自本轮父级布局，父级仍会重建嵌入位置与裁剪。
        if !self.capture_paint && let Some((_, tree)) = self.reusable_frames.iter().find(|(owner, tree)| {
            *owner == frame && tree.source_root() == root && tree.viewport == viewport
        }) {
            self.reused_count += 1;
            return Ok(Some(moli_layout::EmbeddedFrameSnapshot::new((*tree).clone(), None, Vec::new())));
        }
        let mut services = self
            .embedded_document_services
            .remove(&document)
            .unwrap_or_default();
        let request = if self.capture_paint {
            let mut capture = moli_layout::PaintCaptureRequest::viewport();
            capture.include_backgrounds = self.include_backgrounds;
            capture.base_background_color = moli_layout::PaintColor::TRANSPARENT;
            LayoutPassRequest::with_capture(viewport, self.reason, capture)
        } else {
            LayoutPassRequest::new(viewport, self.reason)
        };
        let result = build_native_layout_pass_recursive(
            self.runtime,
            root,
            &mut services,
            self.embedded_document_services,
            request,
            self.document_stack,
            &[],
            None,
        );
        self.embedded_document_services.insert(document, services);
        let output = result?;
        let (tree, paint, css_image_references) = output.into_embedded_parts();
        Ok(Some(moli_layout::EmbeddedFrameSnapshot::new(
            tree,
            paint,
            css_image_references,
        )))
    }
}

#[cfg(test)]
pub(crate) fn build_normalized_native_box_tree_for_test(
    runtime: &JsContextHost,
    root: DomHandle,
) -> Result<moli_layout::NormalizedBoxTree, moli_layout::LayoutError> {
    let document = runtime
        .dom_host()
        .owner_document_handle(root)
        .unwrap_or_else(|| runtime.document_handle());
    let viewport = runtime.layout_viewport_for_document(document);
    let source = source_view::NativeLayoutSourceView::new(runtime, root);
    let mut styles =
        style_resolver::NativeLayoutStyleResolver::new(runtime, root, document, viewport);
    moli_layout::build_layout_world(&source, &mut styles).map(|world| world.normalized_tree())
}
