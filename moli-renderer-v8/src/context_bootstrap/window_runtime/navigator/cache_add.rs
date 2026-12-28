// `Cache.add()` 与 `Cache.addAll()`：逐个抓取请求，全部成功后才写入缓存。

const CACHE_ADD_RESOLVER_SLOT: &str = "__moliCacheAddResolver";
const CACHE_ADD_CACHE_SLOT: &str = "__moliCacheAddCache";
const CACHE_ADD_REQUESTS_SLOT: &str = "__moliCacheAddRequests";
const CACHE_ADD_RESPONSES_SLOT: &str = "__moliCacheAddResponses";
const CACHE_ADD_REMAINING_SLOT: &str = "__moliCacheAddRemaining";
const CACHE_ADD_METHOD_SLOT: &str = "__moliCacheAddMethod";
const CACHE_ADD_JOB_SLOT: &str = "__moliCacheAddJob";
const CACHE_ADD_INDEX_SLOT: &str = "__moliCacheAddIndex";

/// 一次 `add()`/`addAll()` 的状态；随 V8 对象存活，页面读不到。
#[derive(WebApiObject)]
#[webapi(plain)]
struct CacheAddJobDeclaration<'scope> {
    #[webapi(slot = CACHE_ADD_RESOLVER_SLOT)]
    resolver: v8::Local<'scope, v8::PromiseResolver>,
    #[webapi(slot = CACHE_ADD_CACHE_SLOT)]
    cache: v8::Local<'scope, v8::Object>,
    #[webapi(slot = CACHE_ADD_REQUESTS_SLOT)]
    requests: v8::Local<'scope, v8::Array>,
    #[webapi(slot = CACHE_ADD_RESPONSES_SLOT)]
    responses: v8::Local<'scope, v8::Array>,
    #[webapi(slot = CACHE_ADD_REMAINING_SLOT)]
    remaining: f64,
    #[webapi(slot = CACHE_ADD_METHOD_SLOT)]
    method: String,
}

/// 单个请求的回调数据：所属任务与它在请求列表中的下标。
#[derive(WebApiObject)]
#[webapi(plain)]
struct CacheAddItemDeclaration<'scope> {
    #[webapi(slot = CACHE_ADD_JOB_SLOT)]
    job: v8::Local<'scope, v8::Object>,
    #[webapi(slot = CACHE_ADD_INDEX_SLOT)]
    index: f64,
}

fn storage_bucket_cache_add_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(resolver) = storage_bucket_cache_resolver(scope, &args, &mut rv, "add") else { return };
    start_cache_add(scope, args.this(), resolver, "add", vec![args.get(0)]);
}

fn storage_bucket_cache_add_all_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(resolver) = storage_bucket_cache_resolver(scope, &args, &mut rv, "addAll") else { return };
    let Some(values) = crate::context_bootstrap::constructors::data_objects::iterable_values(scope, args.get(0), "") else { return };
    start_cache_add(scope, args.this(), resolver, "addAll", values);
}

/// 校验全部请求并开始抓取；`values` 是页面传入的 `RequestInfo`，`method` 用于报错文字。
///
/// 参数错误直接抛出，由返回 Promise 的声明转换为拒绝；网络结果在回调中处理。
fn start_cache_add<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cache: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &'static str,
    values: Vec<v8::Local<'s, v8::Value>>,
) {
    let mut inputs = Vec::with_capacity(values.len());
    for value in values {
        let info = match cache_request_info(scope, value) {
            Ok(Some(info)) => info,
            Ok(None) => return,
            Err(error) => {
                throw_cache_request_error(scope, &error);
                return;
            }
        };
        // `Request` 对象原样交给抓取；字符串换成已解析的地址，避免再次执行页面的 `toString`。
        let is_request = v8::Local::<v8::Object>::try_from(value).is_ok_and(|object| crate::network_host::is_branded_request_object(scope, object));
        let input = if is_request {
            value
        } else {
            if let Err(message) = crate::network_host::reject_url_credentials(&info.url) {
                throw_type_error(scope, &message);
                return;
            }
            v8_string(scope, &info.url).unwrap_or_else(|| v8::String::empty(scope)).into()
        };
        if let Err(message) = validate_cache_request(&info) {
            throw_type_error(scope, &message);
            return;
        }
        inputs.push(input);
    }
    if storage_bucket_cache_live_handle(scope, cache, resolver, method).is_none() {
        return;
    }
    if inputs.is_empty() {
        let _ = resolver.resolve(scope, v8::undefined(scope).into());
        return;
    }
    let fetch = if context_host_ptr_from_global_bridge(scope).is_some() {
        v8::Function::builder(crate::network_host::window_fetch_callback).build(scope)
    } else {
        v8::Function::builder(crate::worker::worker_fetch_callback).build(scope)
    };
    let Some(fetch) = fetch else {
        reject_storage_internal_error(scope, resolver);
        return;
    };
    let requests = v8::Array::new_with_elements(scope, &inputs);
    let pending: Vec<v8::Local<'s, v8::Value>> = vec![v8::undefined(scope).into(); inputs.len()];
    let responses = v8::Array::new_with_elements(scope, &pending);
    let job = CacheAddJobDeclaration { resolver, cache, requests, responses, remaining: inputs.len() as f64, method: method.to_owned() }
        .bind(scope)
        .expect("Cache.add job should bind");
    let global = scope.get_current_context().global(scope);
    for (index, input) in inputs.into_iter().enumerate() {
        let item = CacheAddItemDeclaration { job, index: index as f64 }.bind(scope).expect("Cache.add item should bind");
        let promise = fetch.call(scope, global.into(), &[input]).and_then(|value| v8::Local::<v8::Promise>::try_from(value).ok());
        let Some(promise) = promise else { return };
        if !attach_cache_add_reactions(scope, promise, item, cache_add_fetched_callback) {
            reject_storage_internal_error(scope, resolver);
            return;
        }
    }
}

/// 给 `promise` 挂上成功与失败回调；失败原因原样传给 `add()` 的 Promise。
fn attach_cache_add_reactions<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    promise: v8::Local<'s, v8::Promise>,
    item: v8::Local<'s, v8::Object>,
    fulfilled: impl v8::MapFnTo<v8::FunctionCallback>,
) -> bool {
    let Some(fulfilled) = v8::Function::builder(fulfilled).data(item.into()).build(scope) else { return false };
    let Some(rejected) = v8::Function::builder(cache_add_rejected_callback).data(item.into()).build(scope) else { return false };
    promise.then2(scope, fulfilled, rejected).is_some()
}

/// 从回调数据取回任务对象、下标与结果 Promise。
fn cache_add_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    data: v8::Local<'s, v8::Value>,
) -> Option<(v8::Local<'s, v8::Object>, u32, v8::Local<'s, v8::PromiseResolver>)> {
    let item = v8::Local::<v8::Object>::try_from(data).ok()?;
    let job = v8::Local::<v8::Object>::try_from(get_private_value(scope, item, CACHE_ADD_JOB_SLOT)?).ok()?;
    let index = get_private_value(scope, item, CACHE_ADD_INDEX_SLOT)?.uint32_value(scope)?;
    let resolver = v8::Local::<v8::Object>::try_from(get_private_value(scope, job, CACHE_ADD_RESOLVER_SLOT)?).ok()?;
    // SAFETY: 该槽只由 `CacheAddJobDeclaration` 写入，值一定是 `PromiseResolver`。
    let resolver = unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(resolver) };
    Some((job, index, resolver))
}

fn cache_add_rejected_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if let Some((_, _, resolver)) = cache_add_item(scope, args.data()) {
        let _ = resolver.reject(scope, args.get(0));
    }
}

/// 剩余数减一，归零时返回 `true`。
fn finish_cache_add_step<'s>(scope: &mut v8::PinScope<'s, '_>, job: v8::Local<'s, v8::Object>) -> bool {
    let remaining = get_private_value(scope, job, CACHE_ADD_REMAINING_SLOT).and_then(|value| value.number_value(scope)).unwrap_or(1.0) - 1.0;
    let value = v8::Number::new(scope, remaining);
    set_private_value(scope, job, CACHE_ADD_REMAINING_SLOT, value.into());
    remaining <= 0.0
}

/// 一个响应到达：检查能否缓存并暂存，全部到齐后统一写入。
fn cache_add_fetched_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let Some((job, index, resolver)) = cache_add_item(scope, args.data()) else { return };
    let (Some(requests), Some(responses), Ok(response)) = (
        cache_add_list(scope, job, CACHE_ADD_REQUESTS_SLOT),
        cache_add_list(scope, job, CACHE_ADD_RESPONSES_SLOT),
        v8::Local::<v8::Object>::try_from(args.get(0)),
    ) else {
        return;
    };
    let method = data_private_string(scope, job, CACHE_ADD_METHOD_SLOT).unwrap_or_default();
    let rejection = if crate::network_host::response_is_ok(scope, response) {
        crate::network_host::response_cache_rejection(scope, response)
    } else {
        Some("Request failed")
    };
    if let Some(reason) = rejection {
        reject_type_error(scope, resolver, &format!("Failed to execute '{method}' on 'Cache': {reason}"));
        return;
    }
    let _ = responses.set_own_index(scope, index, response.into());
    if finish_cache_add_step(scope, job) {
        store_cache_add_responses(scope, job, resolver, requests, responses);
    }
}

fn cache_add_list<'s>(scope: &mut v8::PinScope<'s, '_>, job: v8::Local<'s, v8::Object>, slot: &'static str) -> Option<v8::Local<'s, v8::Array>> {
    v8::Local::<v8::Array>::try_from(get_private_value(scope, job, slot)?).ok()
}

/// 全部响应到齐后写入；重复请求整批失败，写入结果全部完成才兑现 Promise。
fn store_cache_add_responses<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    job: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    requests: v8::Local<'s, v8::Array>,
    responses: v8::Local<'s, v8::Array>,
) {
    let mut entries: Vec<(CacheRequestInfo, v8::Local<'s, v8::Value>)> = Vec::new();
    for index in 0..requests.length() {
        let Some(input) = requests.get_index(scope, index) else { return };
        let Ok(Some(info)) = cache_request_info(scope, input) else { return };
        if entries.iter().any(|(other, _)| other.url == info.url) {
            let message = format!("Failed to execute 'addAll' on 'Cache': Cache.addAll(): duplicate requests ({})", info.url);
            reject_dom_exception(scope, resolver, &message, "InvalidStateError");
            return;
        }
        let Some(response) = responses.get_index(scope, index) else { return };
        entries.push((info, response));
    }
    let Some(cache) = get_private_value(scope, job, CACHE_ADD_CACHE_SLOT).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) else { return };
    let remaining = v8::Number::new(scope, entries.len() as f64);
    set_private_value(scope, job, CACHE_ADD_REMAINING_SLOT, remaining.into());
    for (info, response) in entries {
        let Some(stored) = v8::PromiseResolver::new(scope) else { return };
        let item = CacheAddItemDeclaration { job, index: 0.0 }.bind(scope).expect("Cache.add item should bind");
        let promise = stored.get_promise(scope);
        if !attach_cache_add_reactions(scope, promise, item, cache_add_stored_callback) { return }
        let Some(handle) = storage_bucket_cache_live_handle(scope, cache, stored, "put") else { continue };
        put_cache_response(scope, stored, handle, info, response);
    }
}

fn cache_add_stored_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let Some((job, _, resolver)) = cache_add_item(scope, args.data()) else { return };
    if finish_cache_add_step(scope, job) {
        let _ = resolver.resolve(scope, v8::undefined(scope).into());
    }
}
