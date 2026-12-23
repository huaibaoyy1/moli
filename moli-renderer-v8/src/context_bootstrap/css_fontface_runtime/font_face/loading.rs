//! `FontFace` 的加载：`local()` 按已安装字体判断，内嵌数据按字体签名判断。
//!
//! shortcut: 外部 `url()` 字体不发请求，异步视为加载成功；页面依赖真实失败或服务器需要看到字体请求时再接入网络层。
use super::super::installed::is_installed;
use super::super::query::network_error_value;
use super::*;

/// `loaded` Promise 的 resolver；加载结束时取用一次。
const RESOLVER_SLOT: &str = "__moliFontFaceResolver";

enum Outcome { Loaded, Pending, Failed }

/// 建立未决的 `loaded` Promise 并保存 resolver；拒绝时不触发 unhandledrejection，与浏览器一致。
pub(super) fn pending_loaded_promise<'s>(scope: &mut v8::PinScope<'s, '_>, face: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Promise>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    set_private_value(scope, face, RESOLVER_SLOT, resolver.into());
    let promise = resolver.get_promise(scope);
    promise.mark_as_handled();
    Some(promise)
}

/// 开始加载；已经开始或结束的字体不重复处理。返回加载后的状态文本。
pub(in crate::context_bootstrap::css_fontface_runtime) fn start<'s>(scope: &mut v8::PinScope<'s, '_>, face: v8::Local<'s, v8::Object>) -> String {
    let status = text_slot(scope, face, FONT_FACE_STATUS_SLOT);
    if status != "unloaded" { return status; }
    let source = text_slot(scope, face, FONT_FACE_SOURCE_SLOT);
    match resolve_source(scope, &source) {
        Outcome::Loaded => settle(scope, face, true),
        Outcome::Failed => settle(scope, face, false),
        Outcome::Pending => {
            let loading = v8str(scope, "loading").into();
            set_private_value(scope, face, FONT_FACE_STATUS_SLOT, loading);
            if let Some(task) = v8::Function::builder(finish_pending).data(face.into()).build(scope) {
                crate::context_bootstrap::file_api::queue_file_reading_task(scope, crate::page_task_queue::RendererPageFileReadingTaskKind::BlobRead, task);
            }
        }
    }
    text_slot(scope, face, FONT_FACE_STATUS_SLOT)
}

pub(in crate::context_bootstrap::css_fontface_runtime) fn text_slot<'s>(scope: &mut v8::PinScope<'s, '_>, face: v8::Local<'s, v8::Object>, slot: &str) -> String {
    get_private_value(scope, face, slot).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default()
}

fn finish_pending<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if let Ok(face) = v8::Local::<v8::Object>::try_from(args.data()) { settle(scope, face, true); }
}

/// 写入最终状态并兑现或拒绝 `loaded`。
fn settle<'s>(scope: &mut v8::PinScope<'s, '_>, face: v8::Local<'s, v8::Object>, loaded: bool) {
    let status = v8str(scope, if loaded { "loaded" } else { "error" }).into();
    set_private_value(scope, face, FONT_FACE_STATUS_SLOT, status);
    let Some(resolver) = get_private_value(scope, face, RESOLVER_SLOT).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) else { return; };
    // 该私有槽只由本文件写入 PromiseResolver。
    let resolver = unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(resolver) };
    if loaded { let _ = resolver.resolve(scope, face.into()); } else { let error = network_error_value(scope); let _ = resolver.reject(scope, error); }
}

/// 依次尝试 `src` 中的来源，返回第一个可用来源的结果。
fn resolve_source(scope: &mut v8::PinScope<'_, '_>, source: &str) -> Outcome {
    for item in split_sources(source) {
        let item = item.trim();
        let lower = item.to_ascii_lowercase();
        let argument = |prefix: usize| item[prefix..].split(')').next().unwrap_or_default().trim().trim_matches(|ch| matches!(ch, '"' | '\'')).to_owned();
        if lower.starts_with("local(") {
            if is_installed(scope, &argument(6)) { return Outcome::Loaded; }
        } else if lower.starts_with("url(") {
            let url = argument(4);
            if !url.get(..5).is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:")) { return Outcome::Pending; }
            let valid = data_url::DataUrl::process(&url).ok().and_then(|url| url.decode_to_vec().ok()).is_some_and(|(bytes, _)| moli_web_mime::sniff_font_mime_type(&bytes).is_some());
            if valid { return Outcome::Loaded; }
        }
    }
    Outcome::Failed
}

/// 按不在括号或引号内的逗号拆分 `src`。
fn split_sources(source: &str) -> Vec<&str> {
    let (mut depth, mut quote, mut start, mut parts) = (0usize, None, 0, Vec::new());
    for (index, ch) in source.char_indices() {
        match (quote, ch) {
            (Some(open), _) if ch == open => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(ch),
            (None, '(') => depth += 1,
            (None, ')') => depth = depth.saturating_sub(1),
            (None, ',') if depth == 0 => { parts.push(&source[start..index]); start = index + 1; }
            _ => {}
        }
    }
    parts.push(&source[start..]);
    parts
}

#[cfg(test)]
mod tests {
    use super::split_sources;

    #[test]
    fn source_list_splits_outside_functions_and_quotes() {
        assert_eq!(split_sources("local(\"A, B\"), url(data:font/woff2;base64,AA==) format('x'), local(c)").len(), 3);
        assert_eq!(split_sources("local(x)"), ["local(x)"]);
    }
}
