use moli_layout::{LayoutQuery,LayoutQueryAnswer,LayoutDocumentMetrics,LayoutPoint,LayoutAnswers,LayoutQueryBatch,LayoutFlushReason};
use crate::document_runtime::DomHandle;
use moli_layout::{LayoutPassMetrics,LayoutViewport,LayoutSize};
/// 关闭布局时返回查询对应的零/空结构；query为已校验请求，不读取DOM/样式，无错误，不恢复Mock布局。
pub(super) fn query(query:&LayoutQuery<DomHandle>)->LayoutQueryAnswer<DomHandle>{
    match query {
        LayoutQuery::DocumentMetrics=>LayoutQueryAnswer::DocumentMetrics(LayoutDocumentMetrics{viewport:LayoutViewport::new(0,0,1.0),viewport_scroll:LayoutPoint::ZERO,content_size:LayoutSize::ZERO}),
        LayoutQuery::BoxModel{..}=>LayoutQueryAnswer::BoxModel(None),
        LayoutQuery::ClientRects{..}=>LayoutQueryAnswer::ClientRects(Vec::new()),
        LayoutQuery::ContentQuads{..}=>LayoutQueryAnswer::ContentQuads(Vec::new()),
        LayoutQuery::TextRangeRects{..}=>LayoutQueryAnswer::TextRangeRects(Vec::new()),
        LayoutQuery::ElementMetrics{..}=>LayoutQueryAnswer::ElementMetrics(None),
        LayoutQuery::UsedGridTracks{..}=>LayoutQueryAnswer::UsedGridTracks(None),
        LayoutQuery::ScrollIntoViewGeometry{..}=>LayoutQueryAnswer::ScrollIntoViewGeometry(None),
        LayoutQuery::IntersectionGeometry{..}=>LayoutQueryAnswer::IntersectionGeometry(None),
        LayoutQuery::HitTest{..}=>LayoutQueryAnswer::HitTest(None),
        LayoutQuery::HitTestAll{..}=>LayoutQueryAnswer::HitTestAll(Vec::new()),
        LayoutQuery::CaretPosition{..}=>LayoutQueryAnswer::CaretPosition(None),
        LayoutQuery::EventOffset{..}=>LayoutQueryAnswer::EventOffset(None),
    }
}
/// 为批量零查询保留完整答案顺序；batch为请求集合，返回零布局耗时和空几何，无状态变更或异常。
pub(super) fn batch(batch:&LayoutQueryBatch<DomHandle>)->LayoutAnswers<DomHandle>{
    LayoutAnswers{answers:batch.queries.iter().map(query).collect(),metrics:LayoutPassMetrics {
            reason: LayoutFlushReason::SynchronousGeometry,
            elapsed: std::time::Duration::ZERO,
            box_tree_elapsed: std::time::Duration::ZERO,
            list_marker_elapsed: std::time::Duration::ZERO,
            form_control_elapsed: std::time::Duration::ZERO,
            inline_preparation_elapsed: std::time::Duration::ZERO,
            numeric_layout_elapsed: std::time::Duration::ZERO,
            numeric_first_pass_elapsed: std::time::Duration::ZERO,
            numeric_followup_passes_elapsed: std::time::Duration::ZERO,
            overflow_detection_elapsed: std::time::Duration::ZERO,
            scrollbar_feedback_elapsed: std::time::Duration::ZERO,
            embedded_frame_elapsed: std::time::Duration::ZERO,
            projection_elapsed: std::time::Duration::ZERO,
            numeric_layout_pass_count: 0,
            numeric_feedback_invalidated_node_count: 0,
            numeric_feedback_overflow_recomputed_node_count: 0,
            box_count: 0,
            fragment_count: 0,
            paint_event_count: 0,
            paint_culled_event_count: 0,
            paint_text_line_count: 0,
            paint_culled_text_line_count: 0,
            paint_operation_count: 0,
            fallback_count: 0,
        }}
}
