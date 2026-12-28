//! `setHTML()` 的清洗：按 Sanitizer 配置在插入页面之前裁剪片段。
//!
//! 只处理尚未暴露给页面的片段树，因此不产生 MutationObserver 记录，也不触发自定义元素反应。

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::document_runtime::DomHandle;
use crate::dom::native::{DomHost, NodeType};

const HTML_NAMESPACE: &str = "http://www.w3.org/1999/xhtml";
const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";
const MATHML_NAMESPACE: &str = "http://www.w3.org/1998/Math/MathML";
const XLINK_NAMESPACE: &str = "http://www.w3.org/1999/xlink";

/// 命名空间与本地名；没有命名空间时为空串。
type Name = (String, String);

fn names(list: Option<&Value>) -> HashSet<Name> {
    list.and_then(Value::as_array).into_iter().flatten().map(name).collect()
}

fn name(item: &Value) -> Name {
    let text = |key: &str| item.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    (text("namespace"), text("name"))
}

#[derive(Default)]
struct ElementRule {
    allowed_attributes: Option<HashSet<Name>>,
    removed_attributes: HashSet<Name>,
}

/// 由规整后的 `SanitizerConfig` 建立的规则；安全底线始终生效，配置不能放行脚本。
pub(crate) struct HtmlSanitizer {
    elements: Option<HashMap<Name, ElementRule>>,
    removed_elements: HashSet<Name>,
    unwrapped_elements: HashSet<Name>,
    attributes: Option<HashSet<Name>>,
    removed_attributes: HashSet<Name>,
    comments: bool,
    data_attributes: bool,
    instructions: Option<HashSet<String>>,
    removed_instructions: HashSet<String>,
    /// 是否强制去掉脚本类内容；`setHTMLUnsafe()` 等只按配置裁剪。
    safe: bool,
}

impl HtmlSanitizer {
    /// `config` 必须是 `Sanitizer.get()` 形态的配置；`safe` 为真时配置不能放行脚本。
    pub(crate) fn new(config: &Value, safe: bool) -> Self {
        let targets = |key: &str| config.get(key).and_then(Value::as_array).map(|list| list.iter().filter_map(|item| item.get("target")?.as_str().map(str::to_owned)).collect::<HashSet<_>>());
        let flag = |key: &str| config.get(key).and_then(Value::as_bool).unwrap_or(false);
        Self {
            elements: config.get("elements").and_then(Value::as_array).map(|list| {
                list.iter()
                    .map(|item| (name(item), ElementRule { allowed_attributes: item.get("attributes").map(|list| names(Some(list))), removed_attributes: names(item.get("removeAttributes")) }))
                    .collect()
            }),
            removed_elements: names(config.get("removeElements")),
            unwrapped_elements: names(config.get("replaceWithChildrenElements")),
            attributes: config.get("attributes").map(|list| names(Some(list))),
            removed_attributes: names(config.get("removeAttributes")),
            comments: flag("comments"),
            data_attributes: flag("dataAttributes"),
            instructions: targets("processingInstructions"),
            removed_instructions: targets("removeProcessingInstructions").unwrap_or_default(),
            safe,
        }
    }

    /// 清洗 `parent` 的全部后代；`parent` 自身不检查。
    pub(crate) fn sanitize_children(&self, host: &mut DomHost, parent: DomHandle) {
        // 用显式栈代替递归，深层嵌套的输入不会耗尽原生栈。
        let mut pending = host.child_handles(parent).map(|child| (parent, child)).collect::<Vec<_>>();
        while let Some((parent, node)) = pending.pop() {
            match self.keep(host, node) {
                Decision::Keep => {
                    self.sanitize_attributes(host, node);
                    let contents = host.node(node).and_then(|node| node.as_element()).and_then(|element| element.template_contents());
                    for owner in [Some(node), contents, host.shadow_root_handle(node)].into_iter().flatten() {
                        pending.extend(host.child_handles(owner).map(|child| (owner, child)));
                    }
                }
                Decision::Unwrap => {
                    let children = host.child_handles(node).collect::<Vec<_>>();
                    for child in children {
                        host.remove_child_without_mutation_effects(node, child);
                        host.insert_before_without_mutation_effects(parent, child, Some(node));
                        pending.push((parent, child));
                    }
                    host.remove_child_without_mutation_effects(parent, node);
                }
                Decision::Remove => {
                    host.remove_child_without_mutation_effects(parent, node);
                }
            }
        }
    }

    fn keep(&self, host: &DomHost, handle: DomHandle) -> Decision {
        let Some(node) = host.node(handle) else { return Decision::Remove; };
        let Some(element) = node.as_element() else {
            let kept = match node.node_type() {
                NodeType::Comment => self.comments,
                NodeType::ProcessingInstruction => {
                    let target = node.node_name();
                    self.instructions.as_ref().map_or(!self.removed_instructions.contains(&target), |allowed| allowed.contains(&target))
                }
                _ => true,
            };
            return if kept { Decision::Keep } else { Decision::Remove };
        };
        let key = (element.namespace().to_owned(), element.local_name().to_owned());
        if self.safe && is_unsafe_element(&key.0, &key.1) { return Decision::Remove; }
        if self.unwrapped_elements.contains(&key) { return Decision::Unwrap; }
        let allowed = self.elements.as_ref().map_or(!self.removed_elements.contains(&key), |elements| elements.contains_key(&key));
        if allowed { Decision::Keep } else { Decision::Remove }
    }

    fn sanitize_attributes(&self, host: &mut DomHost, handle: DomHandle) {
        let Some(element) = host.node(handle).and_then(|node| node.as_element()) else { return; };
        let owner = (element.namespace().to_owned(), element.local_name().to_owned());
        let rule = self.elements.as_ref().and_then(|elements| elements.get(&owner));
        let removed = element
            .attributes()
            .iter()
            .filter(|attribute| {
                let key = (attribute.namespace().to_owned(), attribute.local_name().to_owned());
                !self.keeps_attribute(rule, &key) || self.safe && is_unsafe_attribute(&owner, &key, attribute.value())
            })
            .map(|attribute| (attribute.namespace().to_owned(), attribute.local_name().to_owned()))
            .collect::<Vec<_>>();
        for (namespace, local_name) in removed {
            host.remove_attribute_ns(handle, (!namespace.is_empty()).then_some(namespace.as_str()), &local_name);
        }
    }

    fn keeps_attribute(&self, rule: Option<&ElementRule>, key: &Name) -> bool {
        if self.removed_attributes.contains(key) || rule.is_some_and(|rule| rule.removed_attributes.contains(key)) { return false; }
        let allowed_on_element = rule.and_then(|rule| rule.allowed_attributes.as_ref());
        match &self.attributes {
            Some(global) => {
                global.contains(key)
                    || allowed_on_element.is_some_and(|allowed| allowed.contains(key))
                    || (self.data_attributes && key.0.is_empty() && key.1.starts_with("data-"))
            }
            None => allowed_on_element.is_none_or(|allowed| allowed.contains(key)),
        }
    }
}

enum Decision {
    Keep,
    Unwrap,
    Remove,
}

/// 任何配置都不能保留的元素：会执行脚本或载入其他文档。
fn is_unsafe_element(namespace: &str, local_name: &str) -> bool {
    match namespace {
        HTML_NAMESPACE => matches!(local_name, "script" | "frame" | "iframe" | "object" | "embed"),
        SVG_NAMESPACE => matches!(local_name, "script" | "use"),
        _ => false,
    }
}

/// 任何配置都不能保留的属性：事件处理属性和指向 `javascript:` 的链接。
fn is_unsafe_attribute(owner: &Name, key: &Name, value: &str) -> bool {
    if key.0.is_empty() && key.1.get(..2).is_some_and(|prefix| prefix.eq_ignore_ascii_case("on")) { return true; }
    let link = match (owner.0.as_str(), owner.1.as_str(), key.0.as_str(), key.1.as_str()) {
        (HTML_NAMESPACE, "a" | "area" | "base", "", "href") => true,
        (HTML_NAMESPACE, "button" | "input", "", "formaction") | (HTML_NAMESPACE, "form", "", "action") => true,
        (SVG_NAMESPACE, "a", "" | XLINK_NAMESPACE, "href") | (MATHML_NAMESPACE, _, "" | XLINK_NAMESPACE, "href") => true,
        // SVG 动画可以把链接改写成脚本地址，属性名本身就要去掉。
        (SVG_NAMESPACE, "animate" | "animateTransform" | "set", "", "attributeName") => return matches!(value, "href" | "xlink:href"),
        _ => false,
    };
    // URL 解析会忽略首尾空白与中间的制表、换行。
    link && value.chars().filter(|ch| !matches!(ch, '\t' | '\n' | '\r')).collect::<String>().trim_start_matches(|ch: char| ch <= ' ').get(..11).is_some_and(|scheme| scheme.eq_ignore_ascii_case("javascript:"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(namespace: &str, name: &str) -> Name { (namespace.to_owned(), name.to_owned()) }

    #[test]
    fn scripts_are_never_kept() {
        assert!(is_unsafe_element(HTML_NAMESPACE, "script") && is_unsafe_element(SVG_NAMESPACE, "script"));
        assert!(!is_unsafe_element(HTML_NAMESPACE, "b"));
        let link = key(HTML_NAMESPACE, "a");
        assert!(is_unsafe_attribute(&link, &key("", "onclick"), "x"));
        assert!(is_unsafe_attribute(&link, &key("", "href"), " \u{1}java\nscript:alert(1)"));
        assert!(!is_unsafe_attribute(&link, &key("", "href"), "https://example.test/javascript:"));
        assert!(!is_unsafe_attribute(&link, &key("", "href"), "é"));
    }

    #[test]
    fn attribute_rules_combine_global_and_element_lists() {
        let config = serde_json::json!({
            "attributes": [{"name": "title", "namespace": null}],
            "dataAttributes": true,
            "elements": [{"name": "a", "namespace": HTML_NAMESPACE, "attributes": [{"name": "href", "namespace": null}]}]
        });
        let sanitizer = HtmlSanitizer::new(&config, true);
        let rule = sanitizer.elements.as_ref().and_then(|elements| elements.get(&key(HTML_NAMESPACE, "a")));
        for (name, kept) in [("title", true), ("href", true), ("data-id", true), ("id", false)] {
            assert_eq!(sanitizer.keeps_attribute(rule, &key("", name)), kept, "{name}");
        }
        let blocklist = HtmlSanitizer::new(&serde_json::json!({"removeAttributes": [{"name": "id", "namespace": null}], "removeElements": []}), true);
        assert!(!blocklist.keeps_attribute(None, &key("", "id")) && blocklist.keeps_attribute(None, &key("", "title")));
    }
}
