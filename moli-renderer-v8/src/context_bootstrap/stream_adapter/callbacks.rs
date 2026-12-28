//! Web IDL callback values embedded in page-supplied Streams dictionaries.
//!
//! Streams own the algorithms that call these callbacks: the stream/controller
//! still chooses when to call, supplies the underlying object as `this`,
//! normalizes Promise results, and applies queue/backpressure state. This
//! module owns only the one-time Web IDL dictionary conversion, a V8-traced
//! callback residence, and relevant/incumbent-context entry for one call.
//!
//! Browser-created stream algorithms are deliberately not represented by
//! these types. They remain ordinary V8 functions in the existing controller
//! state and are selected by `invoke_stored_stream_algorithm`.

use moli_webidl_callback::invoke_webidl_callback_function;

use super::{call_function_result, *};
use crate::{
    util::context_host_ptr_from_global_bridge,
    v8_traced_webidl_callback::V8TracedWebIdlCallbackFunction,
    webidl,
    window_webidl_callback::{
        PreparedWindowWebIdlCallbackFunctionOutcome, V8TracedWindowWebIdlCallbackFunction,
    },
};

/// 字节流的底层源按字典读取，成员按名称顺序转换；普通流由 [`stream_member`] 逐个读取。
#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "UnderlyingSource")]
struct UnderlyingByteSourceMembers {
    #[webidl(name = "autoAllocateChunkSize", converter = "enforce_range_unsigned_long_long")]
    auto_allocate_chunk_size: Option<u64>,
    #[webidl(converter = "callback_function")]
    cancel: Option<webidl::WebIdlCallbackFunction>,
    #[webidl(converter = "callback_function")]
    pull: Option<webidl::WebIdlCallbackFunction>,
    #[webidl(converter = "callback_function")]
    start: Option<webidl::WebIdlCallbackFunction>,
}

/// 已读取但尚未校验的排队策略；Chrome 先读两个成员，再读底层对象的类型，最后才校验。
pub(in crate::context_bootstrap) struct QueuingStrategyValues<'s> {
    size: Option<v8::Local<'s, v8::Value>>,
    high_water_mark: Option<v8::Local<'s, v8::Value>>,
}

/// 流构造已抛出异常时使用的占位错误。
fn stream_exception_pending() -> webidl::WebIdlError {
    webidl::WebIdlError::pending_exception(webidl::Context::argument("ReadableStream", 1))
}

/// 读取底层对象或策略的一个成员；缺省与 `undefined` 都返回 `None`。
fn stream_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &'static str,
) -> Result<Option<v8::Local<'s, v8::Value>>, webidl::WebIdlError> {
    let key = v8str(scope, name);
    let value = object.get(scope, key.into()).ok_or_else(stream_exception_pending)?;
    Ok((!value.is_undefined()).then_some(value))
}

/// 读取一个回调成员；不是函数时按 Chrome 的措辞抛 TypeError，`null` 同样不接受。
fn stream_callback_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    owner: &'static str,
    name: &'static str,
) -> Result<Option<webidl::WebIdlCallbackFunction>, webidl::WebIdlError> {
    let Some(value) = stream_member(scope, object, name)? else { return Ok(None) };
    if !value.is_function() {
        return Err(webidl::WebIdlError::custom(format!("{owner}.{name} must be a function or undefined")));
    }
    stream_callback(scope, value).map(Some)
}

fn stream_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<webidl::WebIdlCallbackFunction, webidl::WebIdlError> {
    <webidl::WebIdlCallbackFunction as webidl::WebIdlConverter>::convert(scope, value, webidl::Context::argument("ReadableStream", 1), &Default::default())
}

/// 把流构造参数转成对象：缺省为 `None`，原始值装箱，`null` 抛 TypeError。
pub(in crate::context_bootstrap) fn stream_argument_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<Option<v8::Local<'s, v8::Object>>, webidl::WebIdlError> {
    if value.is_undefined() { return Ok(None) }
    if value.is_null() {
        return Err(webidl::WebIdlError::custom_message("Cannot convert undefined or null to object"));
    }
    value.to_object(scope).map(Some).ok_or_else(stream_exception_pending)
}

pub(in crate::context_bootstrap) struct WebIdlReadableStreamSource<'s> {
    pub(in crate::context_bootstrap) object: v8::Local<'s, v8::Object>,
    pub(in crate::context_bootstrap) start: Option<webidl::WebIdlCallbackFunction>,
    pub(in crate::context_bootstrap) pull: Option<webidl::WebIdlCallbackFunction>,
    pub(in crate::context_bootstrap) cancel: Option<webidl::WebIdlCallbackFunction>,
    pub(in crate::context_bootstrap) auto_allocate_chunk_size: Option<u64>,
    pub(in crate::context_bootstrap) byte_stream: bool,
}

pub(in crate::context_bootstrap) struct WebIdlWritableStreamSink<'s> {
    pub(in crate::context_bootstrap) object: v8::Local<'s, v8::Object>,
    pub(in crate::context_bootstrap) start: Option<webidl::WebIdlCallbackFunction>,
    pub(in crate::context_bootstrap) write: Option<webidl::WebIdlCallbackFunction>,
    pub(in crate::context_bootstrap) close: Option<webidl::WebIdlCallbackFunction>,
    pub(in crate::context_bootstrap) abort: Option<webidl::WebIdlCallbackFunction>,
}

pub(in crate::context_bootstrap) struct WebIdlTransformStreamTransformer<'s> {
    pub(in crate::context_bootstrap) object: v8::Local<'s, v8::Object>,
    pub(in crate::context_bootstrap) start: Option<webidl::WebIdlCallbackFunction>,
    pub(in crate::context_bootstrap) transform: Option<webidl::WebIdlCallbackFunction>,
    pub(in crate::context_bootstrap) flush: Option<webidl::WebIdlCallbackFunction>,
    pub(in crate::context_bootstrap) cancel: Option<webidl::WebIdlCallbackFunction>,
}

pub(in crate::context_bootstrap) struct StreamQueuingStrategy {
    pub(in crate::context_bootstrap) high_water_mark: f64,
    pub(in crate::context_bootstrap) size: Option<webidl::WebIdlCallbackFunction>,
}

#[derive(Clone, Copy)]
pub(in crate::context_bootstrap) struct StreamWebIdlCallbackCarrier<'s> {
    object: v8::Local<'s, v8::Object>,
}

impl<'s> StreamWebIdlCallbackCarrier<'s> {
    pub(in crate::context_bootstrap) fn new(
        scope: &mut v8::PinScope<'s, '_>,
        callback: webidl::WebIdlCallbackFunction,
    ) -> Self {
        Self {
            object: V8TracedWebIdlCallbackFunction::new(scope, callback).into_object(),
        }
    }

    pub(in crate::context_bootstrap) const fn from_object(
        object: v8::Local<'s, v8::Object>,
    ) -> Self {
        Self { object }
    }

    pub(in crate::context_bootstrap) fn into_value(self) -> v8::Local<'s, v8::Value> {
        self.object.into()
    }
}

pub(in crate::context_bootstrap) fn callback_carrier_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback: Option<webidl::WebIdlCallbackFunction>,
) -> v8::Local<'s, v8::Value> {
    callback
        .map(|callback| StreamWebIdlCallbackCarrier::new(scope, callback).into_value())
        .unwrap_or_else(|| v8::undefined(scope).into())
}

/// 读取可读流的 `type`；`bytes` 返回真，其余非缺省值抛 RangeError。
pub(in crate::context_bootstrap) fn read_readable_stream_type<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Result<bool, webidl::WebIdlError> {
    let Some(value) = stream_member(scope, object, "type")? else { return Ok(false) };
    let kind = value.to_string(scope).ok_or_else(stream_exception_pending)?.to_rust_string_lossy(scope);
    if kind == "bytes" { return Ok(true) }
    crate::util::throw_range_error(scope, "Invalid type is specified");
    Err(stream_exception_pending())
}

pub(in crate::context_bootstrap) fn parse_readable_stream_source_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    byte_stream: bool,
) -> Result<WebIdlReadableStreamSource<'s>, webidl::WebIdlError> {
    if byte_stream {
        let members = webidl::parse_dictionary_object::<UnderlyingByteSourceMembers>(scope, object)?;
        return Ok(WebIdlReadableStreamSource {
            object,
            start: members.start,
            pull: members.pull,
            cancel: members.cancel,
            auto_allocate_chunk_size: members.auto_allocate_chunk_size,
            byte_stream,
        });
    }
    let pull = stream_callback_member(scope, object, "underlyingSource", "pull")?;
    let cancel = stream_callback_member(scope, object, "underlyingSource", "cancel")?;
    let start = stream_callback_member(scope, object, "underlyingSource", "start")?;
    Ok(WebIdlReadableStreamSource { object, start, pull, cancel, auto_allocate_chunk_size: None, byte_stream })
}

/// 流类型成员是保留字段，只要给出就抛 RangeError。
pub(in crate::context_bootstrap) fn reject_reserved_stream_type<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &'static str,
) -> Result<(), webidl::WebIdlError> {
    if stream_member(scope, object, name)?.is_none() { return Ok(()) }
    let message = if name == "type" { "Invalid type is specified".to_owned() } else { format!("Invalid {name} was specified") };
    crate::util::throw_range_error(scope, &message);
    Err(stream_exception_pending())
}

pub(in crate::context_bootstrap) fn parse_writable_stream_sink_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Result<WebIdlWritableStreamSink<'s>, webidl::WebIdlError> {
    let write = stream_callback_member(scope, object, "underlyingSink", "write")?;
    let close = stream_callback_member(scope, object, "underlyingSink", "close")?;
    let abort = stream_callback_member(scope, object, "underlyingSink", "abort")?;
    let start = stream_callback_member(scope, object, "underlyingSink", "start")?;
    Ok(WebIdlWritableStreamSink { object, start, write, close, abort })
}

pub(in crate::context_bootstrap) fn parse_transform_stream_transformer_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Result<WebIdlTransformStreamTransformer<'s>, webidl::WebIdlError> {
    // Chrome 156 不读取 `cancel`。
    let transform = stream_callback_member(scope, object, "transformer", "transform")?;
    let flush = stream_callback_member(scope, object, "transformer", "flush")?;
    let start = stream_callback_member(scope, object, "transformer", "start")?;
    Ok(WebIdlTransformStreamTransformer { object, start, transform, flush, cancel: None })
}

impl<'s> QueuingStrategyValues<'s> {
    /// 按 `size`、`highWaterMark` 的顺序读取，不做校验。
    pub(in crate::context_bootstrap) fn read(
        scope: &mut v8::PinScope<'s, '_>,
        value: v8::Local<'s, v8::Value>,
    ) -> Result<Self, webidl::WebIdlError> {
        // 省略策略时 Chrome 仍从空对象读取两个成员。
        let object = match stream_argument_object(scope, value)? {
            Some(object) => object,
            None => v8::Object::new(scope),
        };
        let size = stream_member(scope, object, "size")?;
        let high_water_mark = stream_member(scope, object, "highWaterMark")?;
        Ok(Self { size, high_water_mark })
    }

    pub(in crate::context_bootstrap) const fn has_size(&self) -> bool {
        self.size.is_some()
    }

    /// 校验并转换；先查 `size` 再查 `highWaterMark`。
    pub(in crate::context_bootstrap) fn resolve(
        self,
        scope: &mut v8::PinScope<'s, '_>,
        default_high_water_mark: f64,
    ) -> Result<StreamQueuingStrategy, webidl::WebIdlError> {
        let size = match self.size {
            Some(size) if !size.is_function() => {
                return Err(webidl::WebIdlError::custom_message("A queuing strategy's size property must be a function"));
            }
            Some(size) => Some(stream_callback(scope, size)?),
            None => None,
        };
        let high_water_mark = match self.high_water_mark {
            Some(value) => value.number_value(scope).ok_or_else(stream_exception_pending)?,
            None => default_high_water_mark,
        };
        if moli_streams::numeric::validate_high_water_mark(high_water_mark).is_err() {
            crate::util::throw_range_error(
                scope,
                "A queuing strategy's highWaterMark property must be a nonnegative, non-NaN number",
            );
            return Err(stream_exception_pending());
        }
        Ok(StreamQueuingStrategy { high_water_mark, size })
    }
}

/// Invokes one page-supplied callback through Web IDL while leaving exception,
/// return-value, Promise, and stream-state policy to the caller.
pub(in crate::context_bootstrap) fn invoke_stream_webidl_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback: StreamWebIdlCallbackCarrier<'s>,
    receiver: v8::Local<'s, v8::Value>,
    arguments: &[v8::Local<'s, v8::Value>],
) -> Result<Option<v8::Local<'s, v8::Value>>, v8::Local<'s, v8::Value>> {
    invoke_stream_webidl_callback_with(scope, callback, receiver, arguments, call_function_result)
}

fn invoke_stream_webidl_callback_with<'s, R>(
    scope: &mut v8::PinScope<'s, '_>,
    callback: StreamWebIdlCallbackCarrier<'s>,
    receiver: v8::Local<'s, v8::Value>,
    arguments: &[v8::Local<'s, v8::Value>],
    invoke_function: impl FnOnce(
        &mut v8::PinScope<'s, '_>,
        v8::Local<'s, v8::Function>,
        v8::Local<'s, v8::Value>,
        &[v8::Local<'s, v8::Value>],
    ) -> Result<R, v8::Local<'s, v8::Value>>,
) -> Result<R, v8::Local<'s, v8::Value>> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let host = unsafe { &*host_ptr };
        let callback =
            V8TracedWindowWebIdlCallbackFunction::from_object(callback.object).prepare(scope, host);
        return match callback.invoke(scope, host, receiver, arguments, invoke_function) {
            PreparedWindowWebIdlCallbackFunctionOutcome::Returned(result) => Ok(result),
            PreparedWindowWebIdlCallbackFunctionOutcome::Failed(error) => Err(error),
            PreparedWindowWebIdlCallbackFunctionOutcome::Retired => {
                Err(stream_callback_no_longer_runnable(scope))
            }
        };
    }

    if crate::worker::get_worker_state(scope).is_none() {
        return Err(stream_callback_no_longer_runnable(scope));
    }
    let callback = V8TracedWebIdlCallbackFunction::from_object(callback.object).prepare(scope);
    invoke_webidl_callback_function(scope, &callback, receiver, arguments, invoke_function)
}

/// Dispatches either a page-supplied typed callback carrier or a
/// browser-created raw algorithm. The array/slot that owns `algorithm`
/// determines which representation is valid; arbitrary objects are an
/// internal-state violation rather than a second dynamic callback protocol.
pub(in crate::context_bootstrap) fn invoke_stored_stream_algorithm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm: v8::Local<'s, v8::Value>,
    receiver: v8::Local<'s, v8::Value>,
    arguments: &[v8::Local<'s, v8::Value>],
) -> Result<Option<v8::Local<'s, v8::Value>>, v8::Local<'s, v8::Value>> {
    if algorithm.is_undefined() {
        return Ok(None);
    }
    if let Ok(function) = v8::Local::<v8::Function>::try_from(algorithm) {
        return call_function_result(scope, function, receiver, arguments);
    }
    let carrier = v8::Local::<v8::Object>::try_from(algorithm)
        .map(StreamWebIdlCallbackCarrier::from_object)
        .expect("a stored stream algorithm must be a browser function or typed callback carrier");
    invoke_stream_webidl_callback(scope, carrier, receiver, arguments)
}

/// Invokes a stored Promise-returning Streams algorithm.
///
/// A page-supplied Web IDL callback is converted to a Promise while its
/// relevant Realm is still entered. That matters for non-Promise return
/// values and thenables: the promise created by Web IDL belongs to the
/// callback Realm, while settlement and stream-state effects remain owned by
/// the caller. Browser-created algorithms retain their existing raw return
/// contract.
pub(in crate::context_bootstrap) fn invoke_stored_stream_promise_algorithm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm: v8::Local<'s, v8::Value>,
    receiver: v8::Local<'s, v8::Value>,
    arguments: &[v8::Local<'s, v8::Value>],
) -> Result<Option<v8::Local<'s, v8::Value>>, v8::Local<'s, v8::Value>> {
    if algorithm.is_undefined() {
        return Ok(None);
    }
    if let Ok(function) = v8::Local::<v8::Function>::try_from(algorithm) {
        return call_function_result(scope, function, receiver, arguments);
    }
    let carrier = v8::Local::<v8::Object>::try_from(algorithm)
        .map(StreamWebIdlCallbackCarrier::from_object)
        .expect("a stored stream algorithm must be a browser function or typed callback carrier");
    invoke_stream_webidl_callback_with(
        scope,
        carrier,
        receiver,
        arguments,
        |scope, callback, receiver, arguments| {
            let result = match call_function_result(scope, callback, receiver, arguments) {
                Ok(result) => result.unwrap_or_else(|| v8::undefined(scope).into()),
                Err(error) => {
                    let Some(resolver) = v8::PromiseResolver::new(scope) else {
                        return Err(error);
                    };
                    let promise = resolver.get_promise(scope);
                    if resolver.reject(scope, error) == Some(true) {
                        return Ok(Some(promise.into()));
                    }
                    return Err(error);
                }
            };
            // Web IDL Promise<T> conversion creates a new capability even
            // when the callback returned a Promise. Resolving it observes
            // thenables and preserves the adoption boundary in this Realm.
            let Some(resolver) = v8::PromiseResolver::new(scope) else {
                return Err(v8::undefined(scope).into());
            };
            let promise = resolver.get_promise(scope);
            if resolver.resolve(scope, result) == Some(true) {
                Ok(Some(promise.into()))
            } else {
                Err(v8::undefined(scope).into())
            }
        },
    )
}

pub(in crate::context_bootstrap) fn stored_stream_algorithm_is_webidl(
    algorithm: v8::Local<'_, v8::Value>,
) -> bool {
    !algorithm.is_undefined() && v8::Local::<v8::Function>::try_from(algorithm).is_err()
}

/// Invokes a queuing-strategy callback and performs its Web IDL
/// `unrestricted double` return conversion before leaving the callback's
/// relevant Realm. Browser-created size algorithms retain their raw stream
/// representation and are converted by their existing owner.
pub(in crate::context_bootstrap) fn invoke_stored_stream_size_algorithm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm: v8::Local<'s, v8::Value>,
    chunk: v8::Local<'s, v8::Value>,
) -> Result<Option<v8::Local<'s, v8::Value>>, v8::Local<'s, v8::Value>> {
    if algorithm.is_undefined() {
        return Ok(None);
    }
    let undefined = v8::undefined(scope);
    if let Ok(function) = v8::Local::<v8::Function>::try_from(algorithm) {
        return call_function_result(scope, function, undefined.into(), &[chunk]);
    }
    let carrier = v8::Local::<v8::Object>::try_from(algorithm)
        .map(StreamWebIdlCallbackCarrier::from_object)
        .expect("a stored size algorithm must be a browser function or typed callback carrier");
    invoke_stream_webidl_callback_with(
        scope,
        carrier,
        undefined.into(),
        &[chunk],
        |scope, callback, receiver, arguments| {
            let result = call_function_result(scope, callback, receiver, arguments)?
                .unwrap_or_else(|| v8::undefined(scope).into());
            let converted = {
                let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
                let scope = try_catch.init();
                match result.number_value(&scope) {
                    Some(number) => Ok(Some(v8::Number::new(&scope, number).into())),
                    None => Err(scope
                        .exception()
                        .unwrap_or_else(|| v8::undefined(&scope).into())),
                }
            };
            // 转换失败的报错由调用方补方法前缀。
            if let Err(error) = converted { moli_v8_util::mark_conversion_error(scope, error, ""); }
            converted
        },
    )
}

fn stream_callback_no_longer_runnable<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Value> {
    moli_v8_util::type_error(
        scope,
        v8str(
            scope,
            "The provided Streams callback is no longer runnable.",
        ),
    )
}
