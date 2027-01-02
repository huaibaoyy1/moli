use super::JsContextHost;
use crate::document_runtime::DomHandle;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_bridge::element) enum TrustedHtmlSink {
    ElementInnerHtml,
    ShadowRootInnerHtml,
    ElementOuterHtml,
    ElementSetHtmlUnsafe,
    ShadowRootSetHtmlUnsafe,
    ElementInsertAdjacentHtml,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_bridge::element) enum TrustedScriptElementSink {
    InnerText,
    TextContent,
    Text,
}

impl TrustedScriptElementSink {
    fn name(self) -> &'static str {
        match self {
            Self::InnerText => "HTMLScriptElement innerText",
            Self::TextContent => "HTMLScriptElement textContent",
            Self::Text => "HTMLScriptElement text",
        }
    }

    pub(super) fn api_name(self) -> &'static str {
        match self {
            Self::InnerText => "innerText",
            Self::TextContent => "textContent",
            Self::Text => "text",
        }
    }

    fn null_is_empty(self) -> bool {
        !matches!(self, Self::Text)
    }
}

impl TrustedHtmlSink {
    fn name(self) -> &'static str {
        match self {
            Self::ElementInnerHtml => "Element innerHTML",
            Self::ShadowRootInnerHtml => "ShadowRoot innerHTML",
            Self::ElementOuterHtml => "Element outerHTML",
            Self::ElementSetHtmlUnsafe => "Element setHTMLUnsafe",
            Self::ShadowRootSetHtmlUnsafe => "ShadowRoot setHTMLUnsafe",
            Self::ElementInsertAdjacentHtml => "Element insertAdjacentHTML",
        }
    }

    /// 报错前缀，与 Chrome 逐字一致。
    fn error_prefix(self) -> &'static str {
        match self {
            Self::ElementInnerHtml => "Failed to set the 'innerHTML' property on 'Element'",
            Self::ShadowRootInnerHtml => "Failed to set the 'innerHTML' property on 'ShadowRoot'",
            Self::ElementOuterHtml => "Failed to set the 'outerHTML' property on 'Element'",
            Self::ElementSetHtmlUnsafe => "Failed to execute 'setHTMLUnsafe' on 'Element'",
            Self::ShadowRootSetHtmlUnsafe => "Failed to execute 'setHTMLUnsafe' on 'ShadowRoot'",
            Self::ElementInsertAdjacentHtml => "Failed to execute 'insertAdjacentHTML' on 'Element'",
        }
    }

    fn uses_legacy_null_to_empty_string(self) -> bool {
        matches!(
            self,
            Self::ElementInnerHtml | Self::ShadowRootInnerHtml | Self::ElementOuterHtml
        )
    }
}

pub(in crate::native_bridge::element) fn trusted_html_sink_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
    value: v8::Local<'s, v8::Value>,
    sink: TrustedHtmlSink,
) -> Option<String> {
    let value = if sink.uses_legacy_null_to_empty_string() && value.is_null() {
        v8::String::empty(scope).into()
    } else {
        value
    };
    let requirements = unsafe { &*runtime_ptr }.trusted_types_requirements_for_node(scope, handle);
    crate::context_bootstrap::trusted_html_string_or_throw(
        scope,
        value,
        requirements,
        sink.name(),
        sink.error_prefix(),
    )
}

pub(in crate::native_bridge::element) fn trusted_script_element_sink_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
    value: v8::Local<'s, v8::Value>,
    sink: TrustedScriptElementSink,
) -> Option<String> {
    let value = if sink.null_is_empty() && value.is_null_or_undefined() {
        v8::String::empty(scope).into()
    } else {
        value
    };
    let requirements = unsafe { &*runtime_ptr }.trusted_types_requirements_for_node(scope, handle);
    crate::context_bootstrap::trusted_script_string_or_type_error(
        scope,
        value,
        requirements,
        sink.name(),
        &format!("Failed to set the '{}' property on 'HTMLScriptElement'", sink.api_name()),
    )
}

pub(in crate::native_bridge::element) fn trusted_script_url_sink_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
    value: v8::Local<'s, v8::Value>,
) -> Option<String> {
    let requirements = unsafe { &*runtime_ptr }.trusted_types_requirements_for_node(scope, handle);
    crate::context_bootstrap::trusted_script_url_string_or_throw(
        scope,
        value,
        requirements,
        "HTMLScriptElement src",
        "Failed to set the 'src' property on 'HTMLScriptElement'",
    )
}

/// 检查对元素 attribute 的一次写入，返回应写入的文字；被拦下时已抛出异常，返回 None。
///
/// `raw` 为网页传入的原值，`text` 为它转换后的字符串，`api` 为报错前缀。
/// `setAttribute` 是热点，因此先按名字排除普通属性，再读元素与页面策略。
pub(in crate::native_bridge) fn check_attribute_write<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
    namespace: Option<&str>,
    name: &str,
    raw: v8::Local<'s, v8::Value>,
    text: String,
    api: &str,
) -> Option<String> {
    let may_be_trusted = name.get(..2).is_some_and(|prefix| prefix.eq_ignore_ascii_case("on"))
        || ["src", "srcdoc", "data", "codebase", "href"].iter().any(|known| name.eq_ignore_ascii_case(known));
    if !may_be_trusted {
        return Some(text);
    }
    let runtime = unsafe { &*runtime_ptr };
    let Some(element) = runtime.dom_host().node(handle).and_then(|node| node.as_element()) else {
        return Some(text);
    };
    // 不带命名空间的写入按元素规则归一化名称，HTML 元素会转成小写。
    let name = if namespace.is_none() { runtime.dom_host().normalized_attribute_name(handle, name).unwrap_or_else(|| name.to_owned()) } else { name.to_owned() };
    let Some(attribute) = crate::context_bootstrap::trusted_attribute(element.namespace(), element.local_name(), namespace, &name) else {
        return Some(text);
    };
    // 先确认是受管属性再查策略，`img.src` 这类写入不必付出查询代价。
    let requirements = runtime.trusted_types_requirements_for_node(scope, handle);
    if !requirements.requires_conversion() {
        return Some(text);
    }
    crate::context_bootstrap::trusted_attribute_text_or_throw(scope, attribute, &name, raw, &text, requirements, api)
}

/// 与 [`check_attribute_write`] 相同，按元素对象定位；对象不是可识别的元素时原样放行。
pub(crate) fn check_attribute_write_on_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    element: v8::Local<'s, v8::Object>,
    namespace: Option<&str>,
    name: &str,
    raw: v8::Local<'s, v8::Value>,
    text: String,
    api: &str,
) -> Option<String> {
    let Ok((runtime_ptr, handle)) = crate::native_bridge::node_runtime_and_handle_from_object_or_detached(scope, element) else {
        return Some(text);
    };
    check_attribute_write(scope, runtime_ptr, handle, namespace, name, raw, text, api)
}

pub(crate) fn trusted_script_source_for_execution(
    scope: &mut v8::PinScope<'_, '_>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
    source: &str,
) -> Option<String> {
    let runtime = unsafe { &*runtime_ptr };
    let requirements = runtime.trusted_types_for_script_requirements(scope);
    if !requirements.requires_conversion() {
        return Some(source.to_owned());
    }
    let (trusted_source, sink) = runtime
        .dom_host()
        .node(handle)
        .and_then(|node| node.as_element())
        .filter(|element| element.is_script_element())
        .map(|element| {
            let sink = if element.namespace() == "http://www.w3.org/2000/svg" {
                "SVGScriptElement text"
            } else {
                "HTMLScriptElement text"
            };
            (element.script_text_internal_slot().to_owned(), sink)
        })?;
    if source == trusted_source {
        return Some(source.to_owned());
    }
    // 仅报告的策略只派发违规事件，脚本照常执行。
    crate::context_bootstrap::trusted_script_string_for_script_element_execution(scope, source, sink)
        .or_else(|| (!requirements.is_enforced()).then(|| source.to_owned()))
}
