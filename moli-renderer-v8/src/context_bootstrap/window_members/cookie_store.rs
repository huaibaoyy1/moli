//! `window.cookieStore`：以 Promise 形式读写当前文档可见的 Cookie，与 `document.cookie` 共用同一存储和策略。
//!
//! shortcut: 不派发 `change` 事件；页面依赖 Cookie 变更通知时再接入存储层的变更流。

use moli_cookie_jar::StoredCookieSameSite;
use moli_webapi_declare::{WebApiObject, v8};

use super::type_error;
use crate::native_bridge::document::{document_cookie_for_receiver, set_document_cookie_for_receiver};
use crate::util::{context_host_ptr_from_global_bridge, v8_string, v8str};
use crate::web_api_interfaces;

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct CookieListItemDeclaration<'s> {
    domain: v8::Local<'s, v8::Value>,
    expires: v8::Local<'s, v8::Value>,
    name: String,
    partitioned: bool,
    path: String,
    same_site: &'static str,
    secure: bool,
    value: String,
}

/// 操作失败的两种情况：页面代码已抛出异常，或需要以该消息的 TypeError 拒绝。
type Failure = Option<String>;

/// 按操作名执行并把结果写入 Promise；非法 receiver 与参数错误都以 TypeError 拒绝。
fn respond<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s, v8::Value>, operation: &str, run: impl FnOnce(&mut v8::PinScope<'s, '_>, Option<v8::Local<'s, v8::Object>>) -> Result<v8::Local<'s, v8::Value>, Failure>) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return; };
    rv.set(resolver.get_promise(scope).into());
    if crate::context_bootstrap::storage_buckets::current_storage_denial(scope).is_some() {
        let message = format!("Failed to execute '{operation}' on 'CookieStore': Access to the CookieStore API is denied in this context.");
        let error = crate::context_bootstrap::new_dom_exception_value(scope, &message, "SecurityError");
        let _ = resolver.reject(scope, error);
        return;
    }
    let result = if web_api_interfaces::CookieStore::is_instance(scope, args.this()) {
        let global = scope.get_current_context().global(scope);
        let key = v8str(scope, "document");
        match global.get(scope, key.into()).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) {
            Some(document) => run(scope, Some(document)),
            None if crate::worker::service_worker_cookie_source(scope).is_some() => run(scope, None),
            None => Err(Some("The document is not available.".to_owned())),
        }
    } else { Err(Some("Illegal invocation".to_owned())) };
    match result {
        Ok(value) => { let _ = resolver.resolve(scope, value); }
        Err(Some(message)) => { let error = type_error(scope, &format!("Failed to execute '{operation}' on 'CookieStore': {message}")); let _ = resolver.reject(scope, error); }
        Err(None) => {}
    }
}

/// 读取字典里的字符串成员；未提供返回 None，`null` 视为未提供。
fn text_member<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &'static str) -> Result<Option<String>, Failure> {
    let key = v8str(scope, name);
    let value = object.get(scope, key.into()).ok_or(None)?;
    if value.is_null_or_undefined() { return Ok(None); }
    Ok(Some(value.to_string(scope).ok_or(None)?.to_rust_string_lossy(scope)))
}

/// 解析查询参数，返回名称与是否给出了 `url`；`url` 只能指向当前文档。
fn query<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, document: Option<v8::Local<'s, v8::Object>>) -> Result<(Option<String>, bool), Failure> {
    if args.length() == 0 || args.get(0).is_null_or_undefined() { return Ok((None, false)); }
    let Ok(options) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        return Ok((Some(args.get(0).to_string(scope).ok_or(None)?.to_rust_string_lossy(scope)), false));
    };
    let name = text_member(scope, options, "name")?;
    let Some(url) = text_member(scope, options, "url")? else { return Ok((name, false)) };
    if let Some((host, handle)) = document.and_then(|document| crate::native_bridge::node_runtime_and_handle_from_object_or_detached(scope, document).ok()) {
        let mut current = unsafe { &*host }.document_url_for_handle(handle);
        let mut target = current.join(&url).ok();
        current.set_fragment(None);
        if let Some(target) = &mut target { target.set_fragment(None); }
        if target.as_ref() != Some(&current) { return Err(Some("URL must match the document URL".to_owned())); }
    }
    Ok((name, true))
}

/// 列出脚本可见的 Cookie；可见性以 `document.cookie` 为准，属性从存储中取回。
fn visible_cookies<'s>(scope: &mut v8::PinScope<'s, '_>, document: Option<v8::Local<'s, v8::Object>>, name: Option<&str>) -> Vec<v8::Local<'s, v8::Value>> {
    let (text, stored) = match document {
        Some(document) => {
            let stored = context_host_ptr_from_global_bridge(scope).and_then(|host| unsafe { &*host }.host_document().cookie_store.as_ref().map(|store| store.lock().cookies()));
            (document_cookie_for_receiver(scope, document).unwrap_or_default(), stored.unwrap_or_default())
        }
        None => match crate::worker::service_worker_cookie_source(scope) {
            Some((store, url)) => { let mut store = store.lock(); (store.document_cookie_with_context(&url, &Default::default()), store.cookies()) }
            None => Default::default(),
        },
    };
    let mut items = Vec::new();
    for pair in text.split("; ").filter(|pair| !pair.is_empty()) {
        let (cookie_name, value) = pair.split_once('=').unwrap_or(("", pair));
        if name.is_some_and(|name| name != cookie_name) { continue; }
        let record = stored.iter().find(|cookie| !cookie.http_only && cookie.name == cookie_name && cookie.value == value);
        let null = v8::null(scope).into();
        let domain = record.filter(|cookie| !cookie.host_only).and_then(|cookie| v8_string(scope, cookie.domain.trim_start_matches('.'))).map_or(null, Into::into);
        let expires = record.and_then(|cookie| cookie.expires).map_or(null, |time| v8::Number::new(scope, (time.unix_timestamp_nanos() / 1_000_000) as f64).into());
        let same_site = match record.map(|cookie| &cookie.same_site) { Some(StoredCookieSameSite::Strict) => "strict", Some(StoredCookieSameSite::None) => "none", _ => "lax" };
        let item = CookieListItemDeclaration::new(domain, expires, cookie_name.to_owned(), record.is_some_and(|cookie| cookie.partition_key.is_some()), record.map_or_else(|| "/".to_owned(), |cookie| cookie.path.clone()), same_site, record.is_some_and(|cookie| cookie.secure), value.to_owned());
        if let Ok(item) = item.bind(scope) { items.push(item.into()); }
    }
    items
}

/// 写入一条脚本 Cookie；`document` 为 None 时写到 ServiceWorker 作用域对应的存储。
fn store_cookie<'s>(scope: &mut v8::PinScope<'s, '_>, document: Option<v8::Local<'s, v8::Object>>, cookie: &str) {
    if let Some(document) = document { set_document_cookie_for_receiver(scope, document, cookie); return; }
    if let Some((store, url)) = crate::worker::service_worker_cookie_source(scope) { let _ = store.lock().set_document_cookie_with_context_report(&url, cookie, &Default::default()); }
}

/// `CookieStore.get`：返回首个同名 Cookie，没有时为 null。
pub(in crate::context_bootstrap) fn get_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    respond(scope, &args, &mut rv, "get", |scope, document| {
        let (name, has_url) = query(scope, &args, document)?;
        if name.is_none() && !has_url { return Err(Some("CookieStoreGetOptions must not be empty".to_owned())); }
        Ok(visible_cookies(scope, document, name.as_deref()).into_iter().next().unwrap_or_else(|| v8::null(scope).into()))
    });
}

/// `CookieStore.getAll`：返回全部匹配的 Cookie；不传参数时返回所有可见项。
pub(in crate::context_bootstrap) fn get_all_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    respond(scope, &args, &mut rv, "getAll", |scope, document| {
        let (name, _) = query(scope, &args, document)?;
        let items = visible_cookies(scope, document, name.as_deref());
        Ok(v8::Array::new_with_elements(scope, &items).into())
    });
}

/// 校验 Cookie 文本片段，拒绝会破坏属性边界的分号与控制字符。
fn checked(text: String) -> Result<String, Failure> {
    if text.chars().any(|ch| ch == ';' || ch.is_control()) { return Err(Some("Cookie was malformed and could not be stored, due to problem(s) while parsing.".to_owned())); }
    Ok(text)
}

fn domain_value(domain: String) -> Result<String, Failure> {
    if domain.starts_with('.') { return Err(Some("Cookie domain cannot start with \".\"".to_owned())); }
    Ok(domain)
}

fn path_value(path: String) -> Result<String, Failure> {
    if !path.starts_with('/') { return Err(Some("Cookie path must start with \"/\"".to_owned())); }
    Ok(path)
}

/// `CookieStore.set`：默认路径为根、SameSite 为 Strict，并总是带 Secure，与 Chrome 一致。
pub(in crate::context_bootstrap) fn set_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    respond(scope, &args, &mut rv, "set", |scope, document| {
        if args.length() == 0 { return Err(Some("1 argument required, but only 0 present.".to_owned())); }
        let mut attributes = String::new();
        let (name, value) = match v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|_| args.length() == 1) {
            Some(options) => {
                if let Some(domain) = text_member(scope, options, "domain")? { attributes += &format!("; Domain={}", checked(domain_value(domain)?)?); }
                let key = v8str(scope, "expires");
                let expires = options.get(scope, key.into()).ok_or(None)?;
                if !expires.is_null_or_undefined() {
                    let expires = expires.number_value(scope).ok_or(None)?;
                    let now = moli_v8_platform::current_clock().map_or_else(moli_time::unix_epoch_millis, |clock| clock.now_epoch_millis());
                    attributes += &format!("; Max-Age={}", ((expires - now) / 1000.0).ceil().max(0.0) as i64);
                }
                let name = text_member(scope, options, "name")?.ok_or_else(|| Some("Failed to read the 'name' property from 'CookieInit': Required member is undefined.".to_owned()))?;
                let key = v8str(scope, "partitioned");
                if options.get(scope, key.into()).ok_or(None)?.boolean_value(scope) { attributes += "; Partitioned"; }
                attributes += &format!("; Path={}", checked(path_value(text_member(scope, options, "path")?.unwrap_or_else(|| "/".to_owned()))?)?);
                let same_site = text_member(scope, options, "sameSite")?.unwrap_or_else(|| "strict".to_owned());
                if !matches!(same_site.as_str(), "strict" | "lax" | "none") { return Err(Some(format!("Failed to read the 'sameSite' property from 'CookieInit': The provided value '{same_site}' is not a valid enum value of type CookieSameSite."))); }
                attributes += &format!("; SameSite={same_site}");
                let value = text_member(scope, options, "value")?.ok_or_else(|| Some("Failed to read the 'value' property from 'CookieInit': Required member is undefined.".to_owned()))?;
                (name, value)
            }
            None => {
                if args.length() < 2 { return Err(Some("The provided value is not of type 'CookieInit'.".to_owned())); }
                attributes += "; Path=/; SameSite=strict";
                (args.get(0).to_string(scope).ok_or(None)?.to_rust_string_lossy(scope), args.get(1).to_string(scope).ok_or(None)?.to_rust_string_lossy(scope))
            }
        };
        let (name, value) = (checked(name)?, checked(value)?);
        if name.is_empty() && value.is_empty() { return Err(Some("Cookie name and value both cannot be empty".to_owned())); }
        if name.contains('=') { return Err(Some("Cookie name cannot contain '='".to_owned())); }
        store_cookie(scope, document, &format!("{name}={value}{attributes}; Secure"));
        Ok(v8::undefined(scope).into())
    });
}

/// `CookieStore.delete`：以立即过期的同名 Cookie 覆盖，不存在时也正常完成。
pub(in crate::context_bootstrap) fn delete_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    respond(scope, &args, &mut rv, "delete", |scope, document| {
        if args.length() == 0 { return Err(Some("1 argument required, but only 0 present.".to_owned())); }
        if args.get(0).is_null_or_undefined() { return Err(Some("The provided value is not of type 'CookieStoreDeleteOptions'.".to_owned())); }
        let (mut domain, mut path) = (String::new(), "/".to_owned());
        if let Ok(options) = v8::Local::<v8::Object>::try_from(args.get(0)) {
            if let Some(value) = text_member(scope, options, "domain")? { domain = format!("; Domain={}", checked(domain_value(value)?)?); }
            if let Some(value) = text_member(scope, options, "path")? { path = checked(path_value(value)?)?; }
        }
        let name = match v8::Local::<v8::Object>::try_from(args.get(0)) {
            Ok(options) => text_member(scope, options, "name")?,
            Err(_) => Some(args.get(0).to_string(scope).ok_or(None)?.to_rust_string_lossy(scope)),
        };
        let name = checked(name.ok_or_else(|| Some("Failed to read the 'name' property from 'CookieStoreDeleteOptions': Required member is undefined.".to_owned()))?)?;
        store_cookie(scope, document, &format!("{name}=; Max-Age=0; Path={path}{domain}; Secure"));
        Ok(v8::undefined(scope).into())
    });
}
