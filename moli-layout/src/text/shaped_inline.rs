use std::collections::HashMap;

use parley::{Layout, TextStyle};

use crate::stylo_to_parley::TextBrush;

use super::ParleyDocumentServices;

const MAX_PARAGRAPHS: usize = 64;
const MAX_TEXT_BYTES: usize = 1024;

#[derive(Default)]
pub(super) struct ShapedInlineCache {
    entries: HashMap<String, ShapedParagraph>,
}

struct ShapedParagraph {
    style: TextStyle<'static, 'static, TextBrush>,
    layout: Layout<TextBrush>,
}

impl ParleyDocumentServices {
    /// 用已解析的 `style` 为纯文本 `text` 生成未折行的字形布局，无额外错误。
    /// 每次返回独立结果，后续测量可修改；切换字体集合时所属 Parley 服务随之重建。
    pub(crate) fn shape_single_style(&mut self, text: &str, style: &TextStyle<'static, 'static, TextBrush>) -> Layout<TextBrush> {
        let cache = &mut self.shaped_inline.entries;
        let prior = cache.get_mut(text);
        if let Some(entry) = prior.as_ref() && entry.style == *style {
            return entry.layout.clone();
        }
        let mut builder = self.layout_context.style_run_builder(&mut self.font_context, text, 1.0, true);
        let index = builder.push_style(style.clone());
        builder.push_style_run(index, 0..text.len());
        let layout = builder.build(text);
        if let Some(entry) = prior {
            *entry = ShapedParagraph { style: style.clone(), layout: layout.clone() };
        } else if text.len() <= MAX_TEXT_BYTES && cache.len() < MAX_PARAGRAPHS {
            cache.insert(text.to_owned(), ShapedParagraph { style: style.clone(), layout: layout.clone() });
        }
        layout
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::DocumentLayoutServices;

    #[test]
    fn shaped_paragraph_is_pristine_and_distinguishes_style_and_text() {
        let mut services = DocumentLayoutServices::default();
        let parley = services.parley_mut();
        let style = TextStyle { font_size: 14.0, ..Default::default() };
        let text = "one two three four";
        let mut layout = parley.shape_single_style(text, &style);
        assert_eq!(parley.shaped_inline.entries.len(), 1);
        layout.break_all_lines(Some(25.0));
        assert!(layout.lines().count() > 1);
        let same = parley.shape_single_style(text, &style);
        assert_eq!(same.lines().count(), 0);
        let larger_style = TextStyle { font_size: 28.0, ..style.clone() };
        let mut larger = parley.shape_single_style(text, &larger_style);
        assert_eq!(parley.shaped_inline.entries[text].style.font_size, 28.0);
        let mut same = same;
        same.break_all_lines(None);
        larger.break_all_lines(None);
        assert!(larger.full_width() > same.full_width());
        let shorter = parley.shape_single_style("one", &style);
        assert_eq!(shorter.lines().count(), 0);
        assert_eq!(parley.shaped_inline.entries.len(), 2);
    }
}
