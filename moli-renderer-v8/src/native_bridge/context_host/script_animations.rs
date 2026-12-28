use super::JsContextHost;
use crate::{document_runtime::DomHandle, web_animations::AnimatedStyle};

impl JsContextHost {
    /// 登记或移除（`style` 为 `None`）一个脚本动画对 `handle` 样式的影响；`animation` 为动画编号。
    pub(crate) fn set_script_animation_style(&mut self, handle: DomHandle, animation: u64, style: Option<AnimatedStyle>) {
        let Some(style) = style else {
            if let Some(styles) = self.script_animation_styles.get_mut(&handle) {
                styles.retain(|style| style.animation != animation);
                if styles.is_empty() {
                    self.script_animation_styles.remove(&handle);
                }
            }
            return;
        };
        let styles = self.script_animation_styles.entry(handle).or_default();
        match styles.binary_search_by_key(&animation, |style| style.animation) {
            Ok(index) => styles[index] = style,
            Err(index) => styles.insert(index, style),
        }
    }

    /// 脚本动画此刻给出的属性值；没有动画影响该属性时返回 `None`。`resolve` 的约定见 [`crate::web_animations::sample`]。
    pub(crate) fn script_animation_value(&self, handle: DomHandle, property: &str, resolve: &dyn Fn(Option<&str>) -> String) -> Option<String> {
        let styles = self.script_animation_styles.get(&handle)?;
        let now = crate::window_host::current_time_ms();
        styles.iter().rev().find_map(|style| style.value(property, now, resolve))
    }
}
