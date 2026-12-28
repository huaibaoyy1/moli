fn define_legacy_unforgeable_document_property<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let cache_property = crate::util::private_key(scope, WINDOW_DOCUMENT_SLOT)
        .ok_or_else(|| anyhow!("failed to allocate Window.document cache key"))?;
    let getter_template = window_document_getter_template(scope, Some(cache_property));
    let getter = getter_template
        .get_function(scope)
        .ok_or_else(|| anyhow!("failed to build document getter"))?;
    getter.set_name(v8str(scope, "get document"));
    define_get_set_property(
        scope,
        object,
        v8str(scope, "document").into(),
        getter.into(),
        v8::undefined(scope).into(),
        v8::PropertyAttribute::DONT_DELETE,
        "document",
    )
}

/// 返回传入 Document receiver 的 `all` 兼容对象。
///
/// # 参数
/// - `scope`、`args`、`rv`：V8 getter 回调上下文、参数和返回槽。
///
/// # 返回
/// 通过返回槽写入集合对象；无法解析 receiver 时写入 `undefined`。
///
/// # 错误
/// 不主动抛错。
///
/// # 调用注意事项
/// 由 Document 原型模板调用并依赖 WebIDL receiver 校验。
pub(crate) fn document_all_runtime_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    match document_all_value_for_receiver(scope, args.this()) {
        Some(value) => rv.set(value),
        None => rv.set(v8::undefined(scope).into()),
    }
}

/// 沙盒或 `data:` 文档不能访问 Cookie；此时抛出 `SecurityError` 并返回 `true`。
fn throw_cookie_denial(scope: &mut v8::PinScope<'_, '_>) -> bool {
    let Some(denial) = crate::context_bootstrap::storage_buckets::current_storage_denial(scope) else { return false; };
    let message = denial.document_message("Cookies are disabled");
    crate::context_bootstrap::throw_dom_exception_value(scope, &message, "SecurityError");
    true
}

/// 读取当前 Document 的 cookie 字符串。
///
/// # 参数
/// - `scope`、`args`、`rv`：V8 getter 回调上下文、参数和返回槽。
///
/// # 返回
/// 通过返回槽写入 cookie 字符串，查询失败时写入空字符串。
///
/// # 错误
/// 不主动抛错。
///
/// # 调用注意事项
/// 由 Document 原型模板调用。
pub(crate) fn document_cookie_runtime_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if throw_cookie_denial(scope) { return; }
    let receiver = args.this();
    let cookie = document_cookie_for_receiver(scope, receiver).unwrap_or_default();
    let value = v8_string(scope, &cookie).unwrap_or_else(|| v8::String::empty(scope));
    rv.set(value.into());
}

/// 将字符串值交给当前 Document 的 cookie 写入逻辑。
///
/// # 参数
/// - `scope`、`args`、`_rv`：V8 setter 回调上下文、参数和未使用返回槽。
///
/// # 返回
/// 无返回值；通过 Document host 更新 cookie。
///
/// # 错误
/// 字符串转换或 host 更新失败时保持无副作用。
///
/// # 调用注意事项
/// 由 Document 原型模板调用。
pub(crate) fn document_cookie_runtime_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    let Some(value) = args.get(0).to_string(scope) else {
        return;
    };
    if throw_cookie_denial(scope) { return; }
    let _ = set_document_cookie_for_receiver(scope, receiver, &value.to_rust_string_lossy(scope));
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Document.parseHTMLUnsafe")]
struct DocumentParseHtmlUnsafeArgs {
    #[webidl(required, with = document_parse_html_unsafe_source_arg)]
    html: DocumentParseHtmlUnsafeSource,
}

enum DocumentParseHtmlUnsafeSource {
    TrustedHtml(String),
    String(String),
}

fn document_parse_html_unsafe_source_arg<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
) -> Result<DocumentParseHtmlUnsafeSource, webidl::WebIdlError> {
    if args.length() <= index {
        return Err(webidl::WebIdlError::custom_message(
            "Failed to execute 'parseHTMLUnsafe' on 'Document': 1 argument required, but only 0 present.",
        ));
    }
    let value = args.get(index);
    if let Some(value) = crate::context_bootstrap::trusted_html_value_string(scope, value) {
        return Ok(DocumentParseHtmlUnsafeSource::TrustedHtml(value));
    }
    webidl::convert::<webidl::DomString>(
        scope,
        value,
        webidl::Context::argument("Document.parseHTMLUnsafe", (index + 1) as usize),
    )
    .map(|value| DocumentParseHtmlUnsafeSource::String(value.0))
}

/// `Document.parseHTML(html, {sanitizer})`：解析成独立文档并清洗，配置不能放行脚本。
pub(crate) fn document_parse_html_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(html) = args.get(0).to_string(scope).map(|html| html.to_rust_string_lossy(scope)) else { return };
    let Some(sanitizer) = crate::context_bootstrap::html_sanitizer_from_options(scope, args.get(1)) else { return };
    let url = url::Url::parse("about:blank").expect("static about:blank URL parses");
    if let Some(document) = crate::dom_parser::parse_detached_html_document_from_source_with_declarative_shadow_roots(scope, url, &html, Some(&sanitizer)) { rv.set(document.into()); }
}

/// 使用 Trusted Types 校验并解析 `parseHTMLUnsafe` 输入。
///
/// # 参数
/// - `scope`、`args`、`rv`：V8 回调上下文、参数和返回槽。
///
/// # 返回
/// 通过返回槽写入解析出的 Document；解析失败时写入 `null`。
///
/// # 错误
/// WebIDL 参数校验或 Trusted Types 校验失败时由回调抛出异常。
///
/// # 调用注意事项
/// 仅由 Document 构造器的静态方法模板调用。
pub(in crate::context_bootstrap) fn document_parse_html_unsafe_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<DocumentParseHtmlUnsafeArgs>(scope, &args) else {
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set(v8::null(scope).into());
        return;
    };
    let runtime = unsafe { &*host_ptr };
    let html = match parsed.html {
        DocumentParseHtmlUnsafeSource::TrustedHtml(html) => html,
        DocumentParseHtmlUnsafeSource::String(html) => {
            let Some(value) = v8_string(scope, &html) else {
                return;
            };
            let requirements = runtime.trusted_types_for_script_requirements(scope);
            let Some(html) = crate::context_bootstrap::trusted_html_string_or_throw(
                scope,
                value.into(),
                requirements,
                "Document parseHTMLUnsafe",
                "Failed to execute 'parseHTMLUnsafe' on 'Document'",
            ) else {
                return;
            };
            html
        }
    };
    let Some(sanitizer) = crate::context_bootstrap::html_sanitizer_from_unsafe_options(scope, args.get(1)) else {
        return;
    };
    let Some(document) =
        crate::dom_parser::parse_detached_html_document_from_source_with_declarative_shadow_roots(
            scope,
            url::Url::parse("about:blank").expect("static about:blank URL parses"),
            &html,
            sanitizer.as_ref(),
        )
    else {
        rv.set(v8::null(scope).into());
        return;
    };
    rv.set(document.into());
}

/// 同步当前 Realm 中 Document 的导航关联状态，不再补装原型成员。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `global`：当前 Realm 的全局对象。
///
/// # 返回
/// 无返回值。
///
/// # 错误
/// 不抛出错误；缺少 Document 时跳过同步。
///
/// # 调用注意事项
/// 仅在 Window Realm 的 Document 已建立后调用。
pub(in crate::context_bootstrap) fn sync_document_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) {
    if let Some(document) = global
        .get(scope, v8str(scope, "document").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        sync_document_location_runtime_state_from_window(scope, document, global);
    }
}

/// 判断类型字符串是否受 HTMLScriptElement 支持。
///
/// # 参数
/// - `scope`、`args`、`rv`：V8 回调上下文、参数和返回槽。
///
/// # 返回
/// 通过返回槽写入支持状态布尔值。
///
/// # 错误
/// WebIDL 参数校验失败时由回调抛出异常。
///
/// # 调用注意事项
/// 仅由 HTMLScriptElement 构造器的静态方法模板调用。
pub(in crate::context_bootstrap) fn html_script_element_supports_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<HtmlScriptElementSupportsArgs>(scope, &args) else {
        return;
    };
    rv.set(
        v8::Boolean::new(
            scope,
            html_script_element_supports_type(&parsed.script_type),
        )
        .into(),
    );
}
