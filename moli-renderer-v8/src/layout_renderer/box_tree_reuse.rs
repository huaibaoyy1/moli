use moli_layout::{LayoutWorld, ResolvedLayoutStyle};
use style::{properties::ComputedValues, servo_arc::Arc};

use super::style_resolver::NativeLayoutStyleResolver;
use crate::document_runtime::DomHandle;

pub(super) type StyleIdentity = (Arc<ComputedValues>, Option<Arc<ComputedValues>>, Option<Arc<ComputedValues>>);
pub(super) type RecordedStyles = Vec<(DomHandle, Option<StyleIdentity>)>;

#[derive(Default)]
pub(crate) struct BoxTreeReuse {
    pub(super) template: Option<LayoutWorld<DomHandle>>,
    pub(super) styles: RecordedStyles,
}

impl BoxTreeReuse {
    /// 核对这次写入对已参与构树的样式有无旁路影响。只接受普通叶子的宽度变化；拒绝时不修改模板。
    pub(super) fn update(&mut self, changed: DomHandle, current: &mut NativeLayoutStyleResolver<'_>) -> Result<(), &'static str> {
        let template = self.template.as_mut().ok_or("cold")?;
        let updated = current.style_identity(changed).ok_or("target_style")?;
        let mut target_index = None;
        for (index, (node, previous)) in self.styles.iter().enumerate() {
            if *node == changed {
                let previous = previous.as_ref().ok_or("old_target_style")?;
                if target_index.is_some() || !same_optional(&previous.1, &updated.1) || !same_optional(&previous.2, &updated.2)
                    || !only_width_changed(&previous.0, &updated.0) {
                    return Err("target_computed");
                }
                target_index = Some(index);
            } else {
                match (previous, current.style_identity(*node)) {
                    (None, None) => {},
                    (Some(before), Some(after)) if same_style(&before.0, &after.0) && same_optional(&before.1, &after.1) && same_optional(&before.2, &after.2) => {},
                    _ => return Err("other_style"),
                }
            }
        }
        let index = target_index.ok_or("target_missing")?;
        let previous = self.styles[index].1.as_ref().expect("target style was checked");
        // 原生的 hidden/noscript 覆盖在 Stylo 身份之外，先验证本次写入的叶子不受这些策略影响。
        if !current.accepts_width_template(changed) || !template.update_width_template_leaf(changed,
            &ResolvedLayoutStyle::from_stylo(previous.0.clone()), ResolvedLayoutStyle::from_stylo(updated.0.clone())) {
            return Err("leaf_structure");
        }
        self.styles[index].1 = Some(updated);
        Ok(())
    }
}

fn same_optional(before: &Option<Arc<ComputedValues>>, after: &Option<Arc<ComputedValues>>) -> bool {
    match (before, after) {
        (None, None) => true,
        (Some(before), Some(after)) => same_style(before, after),
        _ => false,
    }
}

fn same_style(before: &Arc<ComputedValues>, after: &Arc<ComputedValues>) -> bool {
    Arc::ptr_eq(before, after) || (before.get_position() == after.get_position() && same_non_position(before, after))
}

/// 核对宽度以外的 Stylo 样式结构。以共享地址快速通过，再比较实际值。
fn same_non_position(before: &ComputedValues, after: &ComputedValues) -> bool {
    if before.flags != after.flags || before.writing_mode != after.writing_mode || before.effective_zoom != after.effective_zoom
        || before.custom_properties() != after.custom_properties() || before.visited_style().is_some() || after.visited_style().is_some()
        || before.pseudo() != after.pseudo() {
        return false;
    }
    macro_rules! unchanged { ($($get:ident),+ $(,)?) => { $(if !std::ptr::eq(before.$get(), after.$get()) && before.$get() != after.$get() { return false; })+ }; }
    unchanged!(get_background, get_border, get_box, get_column, get_counters, get_effects, get_font, get_inherited_box, get_inherited_svg, get_inherited_table, get_inherited_text, get_inherited_ui, get_list, get_margin, get_outline, get_padding, get_page, get_svg, get_table, get_text, get_ui);
    true
}

/// 比较完整的 Stylo 样式结构，只允许物理 width 不同。伪元素另行比较。
fn only_width_changed(before: &ComputedValues, after: &ComputedValues) -> bool {
    if before.get_position().width == after.get_position().width || !same_non_position(before, after) { return false; }
    let mut position = before.get_position().clone();
    position.width = after.get_position().width.clone();
    position == *after.get_position()
}
