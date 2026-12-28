//! `Observable`、`Subscriber` 与 `EventTarget.when()`。
//!
//! 来源、订阅者与每次订阅的中间状态都放在 V8 数组和私有槽里，由 V8 回收；内部步骤是同一个原生函数，
//! 按状态里的 [`Step`] 分派，不经过页面可改写的属性。

use super::*;
use crate::abort_signal_route::{ResolvedAbortSignal, new_abort_signal};

type Any<'s> = v8::Local<'s, v8::Value>;
type Object<'s> = v8::Local<'s, v8::Object>;
type List<'s> = v8::Local<'s, v8::Array>;
/// 页面代码的执行结果；`Err` 为抛出的值。
type Completion<'s, T> = Result<T, Any<'s>>;

const SOURCE: &str = "__moliObservableSource";
const CURRENT: &str = "__moliObservableSubscriber";
const OBSERVERS: &str = "__moliSubscriberObservers";
const TEARDOWNS: &str = "__moliSubscriberTeardowns";
const ACTIVE: &str = "Subscriber::active";
const SIGNAL: &str = "Subscriber::signal";
const NOT_CONVERTIBLE: &str = "Cannot convert value to an Observable. Input value must be an Observable, async iterable, iterable, or Promise.";

const NEXT: u32 = 0;
const ERROR: u32 = 1;
const COMPLETE: u32 = 2;

/// 状态数组的下标。
const KIND: u32 = 0;
/// 下游订阅者；聚合方法里是 Promise 控制器。
const TARGET: u32 = 1;
const CALLBACK: u32 = 2;
const COUNT: u32 = 3;
const FIRST: u32 = 4;
const SECOND: u32 = 5;
const THIRD: u32 = 6;
/// 聚合方法自己的中止信号。
const OWN_SIGNAL: u32 = 7;
const STATE_LENGTH: usize = 8;

/// 来源种类与订阅期间的内部步骤。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    Callback, Map, Filter, Take, Drop, TakeUntil, FlatMap, SwitchMap, Inspect, Catch, Finally, Iterable, AsyncIterable, Promise, Event,
    Pass, Notifier, FlatInner, SwitchInner, InspectAbort, IteratorReturn, Unsubscribe, CancelPromise,
    ToArray, ForEach, Every, Some, First, Last, Find, Reduce,
}

const STEPS: [Step; 31] = {
    use Step::*;
    [
        Callback, Map, Filter, Take, Drop, TakeUntil, FlatMap, SwitchMap, Inspect, Catch, Finally, Iterable, AsyncIterable, Promise, Event,
        Pass, Notifier, FlatInner, SwitchInner, InspectAbort, IteratorReturn, Unsubscribe, CancelPromise,
        ToArray, ForEach, Every, Some, First, Last, Find, Reduce,
    ]
};

fn undefined<'s>(scope: &mut v8::PinScope<'s, '_>) -> Any<'s> { v8::undefined(scope).into() }

fn at<'s>(scope: &mut v8::PinScope<'s, '_>, list: List<'s>, index: u32) -> Any<'s> {
    list.get_index(scope, index).unwrap_or_else(|| undefined(scope))
}

fn object_at<'s>(scope: &mut v8::PinScope<'s, '_>, list: List<'s>, index: u32) -> Option<Object<'s>> {
    v8::Local::<v8::Object>::try_from(at(scope, list, index)).ok()
}

fn list_at<'s>(scope: &mut v8::PinScope<'s, '_>, list: List<'s>, index: u32) -> Option<List<'s>> {
    v8::Local::<v8::Array>::try_from(at(scope, list, index)).ok()
}

fn number_at<'s>(scope: &mut v8::PinScope<'s, '_>, list: List<'s>, index: u32) -> f64 {
    at(scope, list, index).number_value(scope).unwrap_or(0.0)
}

fn put_flag<'s>(scope: &mut v8::PinScope<'s, '_>, list: List<'s>, index: u32, value: bool) {
    let value = v8::Boolean::new(scope, value).into();
    let _ = list.set_index(scope, index, value);
}

fn put_number<'s>(scope: &mut v8::PinScope<'s, '_>, list: List<'s>, index: u32, value: f64) {
    let value = v8::Number::new(scope, value).into();
    let _ = list.set_index(scope, index, value);
}

fn push<'s>(scope: &mut v8::PinScope<'s, '_>, list: List<'s>, value: Any<'s>) {
    // 定义自有属性，不受页面改写 `Array.prototype` 的影响。
    let index = v8::Integer::new_from_unsigned(scope, list.length());
    if let Some(key) = index.to_string(scope) { let _ = list.create_data_property(scope, key.into(), value); }
}

/// 新状态：`values` 依次填入开头各格，其余为 `undefined`。
fn new_state<'s>(scope: &mut v8::PinScope<'s, '_>, step: Step, values: &[Any<'s>]) -> List<'s> {
    let kind = STEPS.iter().position(|candidate| *candidate == step).unwrap_or(0);
    let mut cells = vec![v8::Integer::new_from_unsigned(scope, kind as u32).into()];
    cells.extend_from_slice(values);
    cells.resize(STATE_LENGTH, undefined(scope));
    v8::Array::new_with_elements(scope, &cells)
}

fn step_of<'s>(scope: &mut v8::PinScope<'s, '_>, state: List<'s>) -> Step {
    STEPS.get(number_at(scope, state, KIND) as usize).copied().unwrap_or(Step::Pass)
}

/// 执行状态 `state` 的第 `which` 个步骤的原生函数。
fn native<'s>(scope: &mut v8::PinScope<'s, '_>, state: List<'s>, which: u32) -> Any<'s> {
    let which = v8::Integer::new_from_unsigned(scope, which).into();
    let data = v8::Array::new_with_elements(scope, &[state.into(), which]);
    match v8::Function::builder(step_callback).data(data.into()).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope) {
        Some(function) => function.into(),
        None => undefined(scope),
    }
}

fn native_observer<'s>(scope: &mut v8::PinScope<'s, '_>, state: List<'s>) -> List<'s> {
    let handlers = [NEXT, ERROR, COMPLETE].map(|which| native(scope, state, which));
    v8::Array::new_with_elements(scope, &handlers)
}

/// 把三种通知原样转给 `subscriber` 的观察者。
fn pass_observer<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>) -> List<'s> {
    let state = new_state(scope, Step::Pass, &[subscriber.into()]);
    native_observer(scope, state)
}

/// 在 `TryCatch` 里运行 `run`，把页面抛出的值作为 `Err` 返回。
fn attempt<'s>(scope: &mut v8::PinScope<'s, '_>, run: impl FnOnce(&mut v8::PinScope<'_, '_>) -> Option<v8::Global<v8::Value>>) -> Completion<'s, Any<'s>> {
    let outcome = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        match run(&mut scope) {
            Some(value) => Ok(value),
            None => Err(scope.exception().map(|error| v8::Global::new(&scope, error))),
        }
    };
    match outcome {
        Ok(value) => Ok(v8::Local::new(scope, &value)),
        Err(Some(error)) => Err(v8::Local::new(scope, &error)),
        Err(None) => Err(undefined(scope)),
    }
}

fn call_page<'s>(scope: &mut v8::PinScope<'s, '_>, function: Any<'s>, receiver: Any<'s>, arguments: &[Any<'s>]) -> Completion<'s, Any<'s>> {
    let Ok(function) = v8::Local::<v8::Function>::try_from(function) else { return Ok(undefined(scope)) };
    let function = v8::Global::new(scope, function);
    let receiver = v8::Global::new(scope, receiver);
    let arguments = arguments.iter().map(|argument| v8::Global::new(scope, *argument)).collect::<Vec<_>>();
    attempt(scope, |scope| {
        let function = v8::Local::new(scope, &function);
        let receiver = v8::Local::new(scope, &receiver);
        let arguments = arguments.iter().map(|argument| v8::Local::new(scope, argument)).collect::<Vec<_>>();
        let result = function.call(scope, receiver, &arguments)?;
        Some(v8::Global::new(scope, result))
    })
}

pub(super) fn call_callback<'s>(scope: &mut v8::PinScope<'s, '_>, function: Any<'s>, arguments: &[Any<'s>]) -> Completion<'s, Any<'s>> {
    let receiver = undefined(scope);
    call_page(scope, function, receiver, arguments)
}

fn read<'s>(scope: &mut v8::PinScope<'s, '_>, object: Object<'s>, key: Any<'s>) -> Completion<'s, Any<'s>> {
    let object = v8::Global::new(scope, object);
    let key = v8::Global::new(scope, key);
    attempt(scope, |scope| {
        let object = v8::Local::new(scope, &object);
        let key = v8::Local::new(scope, &key);
        let value = object.get(scope, key)?;
        Some(v8::Global::new(scope, value))
    })
}

fn read_name<'s>(scope: &mut v8::PinScope<'s, '_>, object: Object<'s>, name: &'static str) -> Completion<'s, Any<'s>> {
    let key = v8str(scope, name).into();
    read(scope, object, key)
}

fn type_error<'s>(scope: &mut v8::PinScope<'s, '_>, text: &str) -> Any<'s> {
    let text = crate::util::v8_string(scope, text).unwrap_or_else(|| v8::String::empty(scope));
    moli_v8_util::type_error(scope, text)
}

/// 按未捕获异常上报，派发全局 `error` 事件。
pub(super) fn report<'s>(scope: &mut v8::PinScope<'s, '_>, error: Any<'s>) {
    let global = scope.get_current_context().global(scope);
    let _ = if crate::context_bootstrap::context_host_ptr_from_global_bridge(scope).is_some() {
        crate::util::call_native_callback(scope, crate::context_bootstrap::window_events::window_report_error_callback, global, &[error])
    } else {
        crate::util::call_native_callback(scope, crate::worker::worker_report_error_callback, global, &[error])
    };
}

fn is_active<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>) -> bool {
    bulk_value(scope, subscriber, ACTIVE).is_some_and(|value| value.is_true())
}

fn signal_of<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>) -> Option<Object<'s>> {
    bulk_value(scope, subscriber, SIGNAL).and_then(|signal| v8::Local::<v8::Object>::try_from(signal).ok())
}

fn slot_items<'s>(scope: &mut v8::PinScope<'s, '_>, object: Object<'s>, slot: &str) -> Vec<Any<'s>> {
    let Some(list) = crate::util::get_private_value(scope, object, slot).and_then(|list| v8::Local::<v8::Array>::try_from(list).ok()) else { return Vec::new() };
    (0..list.length()).map(|index| at(scope, list, index)).collect()
}

fn set_slot_items<'s>(scope: &mut v8::PinScope<'s, '_>, object: Object<'s>, slot: &str, items: &[Any<'s>]) {
    let list = v8::Array::new_with_elements(scope, items);
    crate::util::set_private_value(scope, object, slot, list.into());
}

/// 中止信号；`reason` 缺省时用标准的 `AbortError`。
fn abort<'s>(scope: &mut v8::PinScope<'s, '_>, signal: Object<'s>, reason: Option<Any<'s>>) {
    let reason = reason.unwrap_or_else(|| crate::context_bootstrap::new_dom_exception_value(scope, "signal is aborted without reason", "AbortError"));
    if let Some(signal) = ResolvedAbortSignal::resolve(scope, signal) { signal.abort(scope, reason); }
}

/// 在 `signal` 中止时执行 `state` 的步骤，步骤的参数是中止原因。
fn on_abort<'s>(scope: &mut v8::PinScope<'s, '_>, signal: Object<'s>, state: List<'s>) {
    let Ok(algorithm) = v8::Local::<v8::Function>::try_from(native(scope, state, NEXT)) else { return };
    if let Some(signal) = ResolvedAbortSignal::resolve(scope, signal) { let _ = signal.register_algorithm(scope, algorithm); }
}

/// 关闭订阅：先中止信号，再倒序执行清理函数。
fn close<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>, reason: Option<Any<'s>>) {
    if !is_active(scope, subscriber) { return; }
    let inactive = v8::Boolean::new(scope, false).into();
    set_bulk_value(scope, subscriber, ACTIVE, inactive);
    if let Some(signal) = signal_of(scope, subscriber) { abort(scope, signal, reason); }
    for teardown in slot_items(scope, subscriber, TEARDOWNS).into_iter().rev() {
        if let Err(error) = call_callback(scope, teardown, &[]) { report(scope, error); }
    }
    set_slot_items(scope, subscriber, TEARDOWNS, &[]);
}

/// 向全部观察者派发一种通知；错误没有处理函数时按未捕获异常上报。
fn notify<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>, which: u32, value: Any<'s>) {
    if !is_active(scope, subscriber) {
        if which == ERROR { report(scope, value); }
        return;
    }
    let observers = slot_items(scope, subscriber, OBSERVERS);
    if which != NEXT {
        close(scope, subscriber, (which == ERROR).then_some(value));
        set_slot_items(scope, subscriber, OBSERVERS, &[]);
    }
    let arguments = [value];
    for observer in observers {
        let Ok(observer) = v8::Local::<v8::Array>::try_from(observer) else { continue };
        let handler = at(scope, observer, which);
        if handler.is_undefined() {
            if which == ERROR { report(scope, value); }
            continue;
        }
        if let Err(error) = call_callback(scope, handler, &arguments[..usize::from(which != COMPLETE)]) { report(scope, error); }
    }
}

fn next<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>, value: Any<'s>) { notify(scope, subscriber, NEXT, value); }
fn error<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>, value: Any<'s>) { notify(scope, subscriber, ERROR, value); }
fn complete<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>) {
    let value = undefined(scope);
    notify(scope, subscriber, COMPLETE, value);
}

/// 新建来源为 `source` 的 `Observable`。
fn new_observable<'s>(scope: &mut v8::PinScope<'s, '_>, source: List<'s>) -> Option<Object<'s>> {
    let observable = new_interface_object(scope, "Observable")?;
    crate::util::set_private_value(scope, observable, SOURCE, source.into());
    Some(observable)
}

/// `new Observable(callback)`。
pub(super) fn construct<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let callback = function_argument(scope, args, 0)?;
    let missing = undefined(scope);
    let source = new_state(scope, Step::Callback, &[missing, callback]);
    let this = args.this();
    initialize_instance(scope, this, "Observable");
    crate::util::set_private_value(scope, this, SOURCE, source.into());
    Some(())
}

/// 订阅。还有活动的订阅者时只加入观察者，不重新启动来源。
fn subscribe<'s>(scope: &mut v8::PinScope<'s, '_>, observable: Object<'s>, observer: List<'s>, signal: Option<Object<'s>>) {
    let resolved = signal.and_then(|signal| ResolvedAbortSignal::resolve(scope, signal));
    let aborted = resolved.is_some_and(|signal| signal.is_aborted(scope));
    let current = crate::util::get_private_value(scope, observable, CURRENT).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok());
    let shared = current.filter(|subscriber| is_active(scope, *subscriber));
    if shared.is_some() && aborted { return; }
    let subscriber = match shared {
        Some(subscriber) => {
            let mut observers = slot_items(scope, subscriber, OBSERVERS);
            observers.push(observer.into());
            set_slot_items(scope, subscriber, OBSERVERS, &observers);
            subscriber
        }
        None => {
            let Some(subscriber) = new_interface_object(scope, "Subscriber") else { return };
            let Some(own) = new_abort_signal(scope, Vec::new()) else { return };
            let active = v8::Boolean::new(scope, true).into();
            set_bulk_value(scope, subscriber, ACTIVE, active);
            set_bulk_value(scope, subscriber, SIGNAL, own.into());
            set_slot_items(scope, subscriber, OBSERVERS, &[observer.into()]);
            set_slot_items(scope, subscriber, TEARDOWNS, &[]);
            crate::util::set_private_value(scope, observable, CURRENT, subscriber.into());
            subscriber
        }
    };
    if let (Some(signal), Some(resolved)) = (signal, resolved) {
        if aborted {
            let reason = resolved.reason(scope);
            close(scope, subscriber, reason);
        } else {
            let state = new_state(scope, Step::Unsubscribe, &[subscriber.into(), observer.into()]);
            on_abort(scope, signal, state);
        }
    }
    if shared.is_none() { run_source(scope, observable, subscriber); }
}

/// 启动来源，把结果送给 `subscriber`。
fn run_source<'s>(scope: &mut v8::PinScope<'s, '_>, observable: Object<'s>, subscriber: Object<'s>) {
    let Some(source) = crate::util::get_private_value(scope, observable, SOURCE).and_then(|source| v8::Local::<v8::Array>::try_from(source).ok()) else { return };
    let step = step_of(scope, source);
    let upstream = object_at(scope, source, TARGET);
    let callback = at(scope, source, CALLBACK);
    let count = at(scope, source, COUNT);
    let signal = signal_of(scope, subscriber);
    let state = new_state(scope, step, &[subscriber.into(), callback, count]);
    match step {
        Step::Callback => {
            if let Err(value) = call_callback(scope, callback, &[subscriber.into()]) { error(scope, subscriber, value); }
        }
        Step::Iterable => iterate(scope, subscriber, source),
        Step::AsyncIterable => iterate_async(scope, subscriber, source),
        Step::Promise => {
            if let Ok(promise) = v8::Local::<v8::Promise>::try_from(callback) { then(scope, promise, state); }
        }
        Step::Event => {
            let (Some(target), Some(options)) = (upstream, object_at(scope, source, COUNT)) else { return };
            // 选项对象每次新建，信号跟随这一次订阅。
            let listener = v8::Object::new(scope);
            let _ = listener.set_prototype(scope, v8::null(scope).into());
            for name in ["capture", "passive"] {
                let key = v8str(scope, name).into();
                if let Some(value) = options.get(scope, key).filter(|value| !value.is_undefined()) { let _ = listener.create_data_property(scope, v8str(scope, name).into(), value); }
            }
            if let Some(signal) = signal { let _ = listener.create_data_property(scope, v8str(scope, "signal").into(), signal.into()); }
            let handler = native(scope, state, NEXT);
            let _ = crate::util::call_native_callback(scope, crate::window_host::event_target_add_event_listener_callback, target, &[callback, handler, listener.into()]);
        }
        _ => {
            let Some(upstream) = upstream else { return };
            let observer = match step {
                Step::Take if number_at(scope, state, COUNT) <= 0.0 => return complete(scope, subscriber),
                Step::TakeUntil => {
                    let Some(notifier) = object_at(scope, source, CALLBACK) else { return };
                    let state = new_state(scope, Step::Notifier, &[subscriber.into()]);
                    let observer = native_observer(scope, state);
                    subscribe(scope, notifier, observer, signal);
                    if !is_active(scope, subscriber) { return; }
                    pass_observer(scope, subscriber)
                }
                Step::Finally => {
                    let mut teardowns = slot_items(scope, subscriber, TEARDOWNS);
                    if is_active(scope, subscriber) { teardowns.push(callback); set_slot_items(scope, subscriber, TEARDOWNS, &teardowns); }
                    else if let Err(value) = call_callback(scope, callback, &[]) { report(scope, value); }
                    pass_observer(scope, subscriber)
                }
                Step::Inspect => {
                    let Some(handlers) = list_at(scope, state, CALLBACK) else { return };
                    let started = at(scope, handlers, 3);
                    if let Err(value) = call_callback(scope, started, &[]) { return error(scope, subscriber, value); }
                    if let Some(signal) = signal {
                        let state = new_state(scope, Step::InspectAbort, &[state.into()]);
                        on_abort(scope, signal, state);
                    }
                    native_observer(scope, state)
                }
                Step::FlatMap => {
                    let queue = v8::Array::new(scope, 0).into();
                    let _ = state.set_index(scope, SECOND, queue);
                    native_observer(scope, state)
                }
                _ => native_observer(scope, state),
            };
            subscribe(scope, upstream, observer, signal);
        }
    }
}

/// Promise 敲定后执行 `state` 的成功或失败步骤。
fn then<'s>(scope: &mut v8::PinScope<'s, '_>, promise: v8::Local<'s, v8::Promise>, state: List<'s>) {
    let handlers = [NEXT, ERROR].map(|which| v8::Local::<v8::Function>::try_from(native(scope, state, which)));
    if let [Ok(fulfilled), Ok(rejected)] = handlers { let _ = promise.then2(scope, fulfilled, rejected); }
}

fn iterator_error<'s>(scope: &mut v8::PinScope<'s, '_>, text: &str) -> Any<'s> {
    type_error(scope, &format!("Failed to execute 'subscribe' on 'Observable': {text}"))
}

/// 取得迭代器，返回状态：`CALLBACK` 为迭代器，`FIRST` 为 `next` 方法，`SECOND` 为是否已结束。
fn open_iterator<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>, source: List<'s>, asynchronous: bool) -> Completion<'s, Option<(Object<'s>, List<'s>)>> {
    let Some(iterable) = object_at(scope, source, CALLBACK) else { return Ok(None) };
    let symbol = if asynchronous { v8::Symbol::get_async_iterator(scope) } else { v8::Symbol::get_iterator(scope) };
    let method = read(scope, iterable, symbol.into())?;
    let iterator = call_page(scope, method, iterable.into(), &[])?;
    let Ok(iterator) = v8::Local::<v8::Object>::try_from(iterator) else { return Err(iterator_error(scope, "Iterator object must be an object.")) };
    let method = read_name(scope, iterator, "next")?;
    let asynchronous = v8::Boolean::new(scope, asynchronous).into();
    let state = new_state(scope, Step::AsyncIterable, &[subscriber.into(), iterator.into(), asynchronous, method]);
    if let Some(signal) = signal_of(scope, subscriber) {
        let state = new_state(scope, Step::IteratorReturn, &[state.into()]);
        on_abort(scope, signal, state);
    }
    Ok(Some((iterator, state)))
}

/// 解析 `next()` 的结果；结束时返回 `None`。
fn iterator_value<'s>(scope: &mut v8::PinScope<'s, '_>, result: Any<'s>) -> Completion<'s, Option<Any<'s>>> {
    let Ok(result) = v8::Local::<v8::Object>::try_from(result) else { return Err(iterator_error(scope, "Expected iterator.next() to return an Object.")) };
    let done = read_name(scope, result, "done")?;
    if done.boolean_value(scope) { return Ok(None); }
    read_name(scope, result, "value").map(Some)
}

/// 迭代已自行结束或失败，之后中止不再调用 `return()`。
fn finish_iterator<'s>(scope: &mut v8::PinScope<'s, '_>, state: List<'s>) { put_flag(scope, state, SECOND, true); }

fn iterate<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>, source: List<'s>) {
    let (iterator, state) = match open_iterator(scope, subscriber, source, false) {
        Ok(Some(opened)) => opened,
        Ok(None) => return,
        Err(value) => return error(scope, subscriber, value),
    };
    let method = at(scope, state, FIRST);
    while is_active(scope, subscriber) {
        let result = call_page(scope, method, iterator.into(), &[]).and_then(|result| iterator_value(scope, result));
        match result {
            Ok(Some(value)) => next(scope, subscriber, value),
            Ok(None) => { finish_iterator(scope, state); return complete(scope, subscriber); }
            Err(value) => { finish_iterator(scope, state); return error(scope, subscriber, value); }
        }
    }
}

fn iterate_async<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>, source: List<'s>) {
    match open_iterator(scope, subscriber, source, true) {
        Ok(Some((_, state))) => pull_async(scope, subscriber, state),
        Ok(None) => {}
        Err(value) => error(scope, subscriber, value),
    }
}

/// 请求异步迭代器的下一个结果。
fn pull_async<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>, state: List<'s>) {
    if !is_active(scope, subscriber) { return; }
    let (iterator, method) = (at(scope, state, CALLBACK), at(scope, state, FIRST));
    match call_page(scope, method, iterator, &[]) {
        Ok(result) => {
            let Some(resolver) = v8::PromiseResolver::new(scope) else { return };
            let _ = resolver.resolve(scope, result);
            let promise = resolver.get_promise(scope);
            then(scope, promise, state);
        }
        Err(value) => { finish_iterator(scope, state); error(scope, subscriber, value); }
    }
}

/// 把任意值转换为 `Observable`；`prefix` 是报错文字里的位置。
fn from_value<'s>(scope: &mut v8::PinScope<'s, '_>, value: Any<'s>, prefix: &str) -> Completion<'s, Object<'s>> {
    let missing = undefined(scope);
    if let Ok(object) = v8::Local::<v8::Object>::try_from(value) {
        if web_api_interfaces::Observable::is_instance(scope, object) { return Ok(object); }
        for (step, name) in [(Step::AsyncIterable, "@@asyncIterator"), (Step::Iterable, "@@iterator")] {
            let symbol = if step == Step::AsyncIterable { v8::Symbol::get_async_iterator(scope) } else { v8::Symbol::get_iterator(scope) };
            let method = read(scope, object, symbol.into())?;
            if method.is_null_or_undefined() { continue; }
            if !method.is_function() { return Err(type_error(scope, &format!("{prefix}{name} must be a callable."))); }
            let source = new_state(scope, step, &[missing, value]);
            return new_observable(scope, source).ok_or(missing);
        }
        if value.is_promise() {
            let source = new_state(scope, Step::Promise, &[missing, value]);
            return new_observable(scope, source).ok_or(missing);
        }
    }
    Err(type_error(scope, &format!("{prefix}{NOT_CONVERTIBLE}")))
}

/// 调用映射函数并订阅它返回的内层来源；失败时把错误送给 `subscriber`。
fn subscribe_inner<'s>(scope: &mut v8::PinScope<'s, '_>, subscriber: Object<'s>, outer: List<'s>, value: Any<'s>, method: &str, inner: Step, signal: Option<Object<'s>>) {
    let callback = at(scope, outer, CALLBACK);
    // Chrome 给 `flatMap`、`switchMap` 的序号从 1 开始，其余操作符从 0 开始。
    let count = number_at(scope, outer, COUNT) + 1.0;
    put_number(scope, outer, COUNT, count);
    let index = v8::Number::new(scope, count).into();
    let prefix = format!("Failed to execute '{method}' on 'Observable': Failed to execute 'next' on 'Subscriber': ");
    let result = call_callback(scope, callback, &[value, index]).and_then(|result| from_value(scope, result, &prefix));
    match result {
        Ok(observable) => {
            let state = new_state(scope, inner, &[outer.into()]);
            let observer = native_observer(scope, state);
            subscribe(scope, observable, observer, signal);
        }
        Err(value) => error(scope, subscriber, value),
    }
}

/// 内部步骤的统一入口；`data` 为 `[状态, 序号]`。
fn step_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(data) = v8::Local::<v8::Array>::try_from(args.data()) else { return };
    let Some(state) = list_at(scope, data, 0) else { return };
    let which = number_at(scope, data, 1) as u32;
    let step = step_of(scope, state);
    let value = args.get(0);
    match step {
        Step::ToArray | Step::ForEach | Step::Every | Step::Some | Step::First | Step::Last | Step::Find | Step::Reduce | Step::CancelPromise => aggregate(scope, state, step, which, value),
        Step::FlatInner | Step::SwitchInner => inner_step(scope, state, step, which, value),
        Step::InspectAbort => {
            let Some(outer) = list_at(scope, state, TARGET) else { return };
            // 来源自己结束或出错时已置位，只有消费者中止才通知。
            if at(scope, outer, FIRST).is_true() { return; }
            let Some(handlers) = list_at(scope, outer, CALLBACK) else { return };
            let handler = at(scope, handlers, 4);
            if let Err(error) = call_callback(scope, handler, &[value]) { report(scope, error); }
        }
        Step::IteratorReturn => {
            let Some(outer) = list_at(scope, state, TARGET) else { return };
            if at(scope, outer, SECOND).is_true() { return; }
            finish_iterator(scope, outer);
            let Some(iterator) = object_at(scope, outer, CALLBACK) else { return };
            let asynchronous = at(scope, outer, COUNT).is_true();
            let arguments = [value];
            let result = read_name(scope, iterator, "return").and_then(|method| call_page(scope, method, iterator.into(), &arguments[..usize::from(asynchronous)]));
            if let Err(error) = result { report(scope, error); }
        }
        Step::Unsubscribe => {
            let Some(subscriber) = object_at(scope, state, TARGET) else { return };
            if !is_active(scope, subscriber) { return; }
            let observer = at(scope, state, CALLBACK);
            let observers = slot_items(scope, subscriber, OBSERVERS).into_iter().filter(|candidate| !candidate.strict_equals(observer)).collect::<Vec<_>>();
            set_slot_items(scope, subscriber, OBSERVERS, &observers);
            if observers.is_empty() { close(scope, subscriber, Some(value)); }
        }
        _ => {
            let Some(subscriber) = object_at(scope, state, TARGET) else { return };
            operator_step(scope, state, step, which, subscriber, value);
        }
    }
}

/// 操作符收到上游通知；没有特别处理的通知原样转给下游。
fn operator_step<'s>(scope: &mut v8::PinScope<'s, '_>, state: List<'s>, step: Step, which: u32, subscriber: Object<'s>, value: Any<'s>) {
    let callback = at(scope, state, CALLBACK);
    let count = number_at(scope, state, COUNT);
    match (step, which) {
        (Step::Map | Step::Filter, NEXT) => {
            let index = v8::Number::new(scope, count).into();
            put_number(scope, state, COUNT, count + 1.0);
            match call_callback(scope, callback, &[value, index]) {
                Ok(result) if step == Step::Map => next(scope, subscriber, result),
                Ok(result) => if result.boolean_value(scope) { next(scope, subscriber, value) },
                Err(value) => error(scope, subscriber, value),
            }
        }
        (Step::Take, NEXT) => {
            put_number(scope, state, COUNT, count - 1.0);
            next(scope, subscriber, value);
            if count <= 1.0 { complete(scope, subscriber); }
        }
        (Step::Drop, NEXT) if count > 0.0 => put_number(scope, state, COUNT, count - 1.0),
        (Step::Notifier, NEXT | ERROR) => complete(scope, subscriber),
        (Step::Notifier, _) => {}
        (Step::FlatMap, NEXT) => {
            if at(scope, state, FIRST).is_true() {
                if let Some(queue) = list_at(scope, state, SECOND) { push(scope, queue, value); }
                return;
            }
            put_flag(scope, state, FIRST, true);
            let signal = signal_of(scope, subscriber);
            subscribe_inner(scope, subscriber, state, value, "flatMap", Step::FlatInner, signal);
        }
        (Step::FlatMap, COMPLETE) => {
            put_flag(scope, state, THIRD, true);
            // 有内层在运行时由最后一个内层收尾。
            if !at(scope, state, FIRST).is_true() { complete(scope, subscriber); }
        }
        (Step::SwitchMap, NEXT) => {
            if let Some(previous) = object_at(scope, state, FIRST) { abort(scope, previous, None); }
            let sources = signal_of(scope, subscriber).into_iter().collect();
            let Some(signal) = new_abort_signal(scope, sources) else { return };
            let _ = state.set_index(scope, FIRST, signal.into());
            subscribe_inner(scope, subscriber, state, value, "switchMap", Step::SwitchInner, Some(signal));
        }
        (Step::SwitchMap, COMPLETE) => {
            put_flag(scope, state, THIRD, true);
            if !at(scope, state, FIRST).is_object() { complete(scope, subscriber); }
        }
        (Step::Inspect, _) => {
            let Some(handlers) = list_at(scope, state, CALLBACK) else { return };
            if which != NEXT { put_flag(scope, state, FIRST, true); }
            let handler = at(scope, handlers, which);
            let arguments = [value];
            match call_callback(scope, handler, &arguments[..usize::from(which != COMPLETE)]) {
                Ok(_) => notify(scope, subscriber, which, value),
                Err(thrown) => {
                    put_flag(scope, state, FIRST, true);
                    error(scope, subscriber, thrown);
                }
            }
        }
        (Step::Catch, ERROR) => {
            let result = call_callback(scope, callback, &[value]).and_then(|result| from_value(scope, result, "Failed to execute 'catch' on 'Observable': Failed to execute 'error' on 'Subscriber': "));
            match result {
                Ok(observable) => {
                    let observer = pass_observer(scope, subscriber);
                    let signal = signal_of(scope, subscriber);
                    subscribe(scope, observable, observer, signal);
                }
                Err(thrown) => error(scope, subscriber, thrown),
            }
        }
        (Step::Promise, NEXT) => {
            next(scope, subscriber, value);
            complete(scope, subscriber);
        }
        (Step::AsyncIterable, NEXT) => {
            if !is_active(scope, subscriber) { return; }
            match iterator_value(scope, value) {
                Ok(Some(value)) => {
                    next(scope, subscriber, value);
                    pull_async(scope, subscriber, state);
                }
                Ok(None) => { finish_iterator(scope, state); complete(scope, subscriber); }
                Err(thrown) => { finish_iterator(scope, state); error(scope, subscriber, thrown); }
            }
        }
        (Step::AsyncIterable, ERROR) => {
            finish_iterator(scope, state);
            if is_active(scope, subscriber) { error(scope, subscriber, value); }
        }
        _ => notify(scope, subscriber, which, value),
    }
}

/// `flatMap` 与 `switchMap` 的内层来源发出的通知。
fn inner_step<'s>(scope: &mut v8::PinScope<'s, '_>, state: List<'s>, step: Step, which: u32, value: Any<'s>) {
    let Some(outer) = list_at(scope, state, TARGET) else { return };
    let Some(subscriber) = object_at(scope, outer, TARGET) else { return };
    if which != COMPLETE { return notify(scope, subscriber, which, value); }
    if step == Step::FlatInner && let Some(queue) = list_at(scope, outer, SECOND) && queue.length() > 0 {
        let items = (0..queue.length()).map(|index| at(scope, queue, index)).collect::<Vec<_>>();
        let rest = v8::Array::new_with_elements(scope, &items[1..]).into();
        let _ = outer.set_index(scope, SECOND, rest);
        let signal = signal_of(scope, subscriber);
        return subscribe_inner(scope, subscriber, outer, items[0], "flatMap", Step::FlatInner, signal);
    }
    put_flag(scope, outer, FIRST, false);
    if at(scope, outer, THIRD).is_true() { complete(scope, subscriber); }
}

/// 敲定聚合方法的 Promise，并停止继续订阅来源。
fn settle<'s>(scope: &mut v8::PinScope<'s, '_>, state: List<'s>, result: Completion<'s, Any<'s>>) {
    // SAFETY: `TARGET` 只由 `aggregate_promise` 写入，值来自 `PromiseResolver::new`。
    let resolver = unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(at(scope, state, TARGET)) };
    let reason = result.err();
    let _ = match result { Ok(value) => resolver.resolve(scope, value), Err(value) => resolver.reject(scope, value) };
    if let Some(signal) = object_at(scope, state, OWN_SIGNAL) { abort(scope, signal, reason); }
}

/// 返回 Promise 的方法收到来源的通知。
fn aggregate<'s>(scope: &mut v8::PinScope<'s, '_>, state: List<'s>, step: Step, which: u32, value: Any<'s>) {
    if which == ERROR || step == Step::CancelPromise { return settle(scope, state, Err(value)); }
    let count = number_at(scope, state, COUNT);
    let empty = undefined(scope);
    if which == COMPLETE {
        let result = match step {
            Step::ToArray => Ok(at(scope, state, FIRST)),
            Step::Every => Ok(v8::Boolean::new(scope, true).into()),
            Step::Some => Ok(v8::Boolean::new(scope, false).into()),
            Step::First | Step::Last if count == 0.0 => {
                let text = v8str(scope, "No values in Observable");
                Err(v8::Exception::range_error(scope, text))
            }
            Step::Last => Ok(at(scope, state, FIRST)),
            Step::Reduce if !at(scope, state, SECOND).is_true() => Err(type_error(scope, "Reduce of empty array with no initial value")),
            Step::Reduce => Ok(at(scope, state, FIRST)),
            _ => Ok(empty),
        };
        return settle(scope, state, result);
    }
    let callback = at(scope, state, CALLBACK);
    let index = v8::Number::new(scope, count).into();
    put_number(scope, state, COUNT, count + 1.0);
    match step {
        Step::ToArray => if let Some(values) = list_at(scope, state, FIRST) { push(scope, values, value) },
        Step::First => settle(scope, state, Ok(value)),
        Step::Last => { let _ = state.set_index(scope, FIRST, value); }
        Step::Reduce if !at(scope, state, SECOND).is_true() => {
            let _ = state.set_index(scope, FIRST, value);
            put_flag(scope, state, SECOND, true);
        }
        Step::Reduce => {
            let accumulator = at(scope, state, FIRST);
            match call_callback(scope, callback, &[accumulator, value, index]) {
                Ok(result) => { let _ = state.set_index(scope, FIRST, result); }
                Err(thrown) => settle(scope, state, Err(thrown)),
            }
        }
        _ => match call_callback(scope, callback, &[value, index]) {
            Err(thrown) => settle(scope, state, Err(thrown)),
            Ok(_) if step == Step::ForEach => {}
            Ok(result) => {
                let matched = result.boolean_value(scope);
                match step {
                    Step::Every if !matched => { let result = v8::Boolean::new(scope, false).into(); settle(scope, state, Ok(result)); }
                    Step::Some if matched => { let result = v8::Boolean::new(scope, true).into(); settle(scope, state, Ok(result)); }
                    Step::Find if matched => settle(scope, state, Ok(value)),
                    _ => {}
                }
            }
        },
    }
}

/// 建立返回 Promise 的方法的状态并开始订阅。
fn aggregate_promise<'s>(scope: &mut v8::PinScope<'s, '_>, observable: Object<'s>, step: Step, callback: Any<'s>, initial: Option<Any<'s>>, signal: Option<Object<'s>>) -> Option<Any<'s>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope).into();
    let outer = signal.and_then(|signal| ResolvedAbortSignal::resolve(scope, signal));
    if let Some(outer) = outer && outer.is_aborted(scope) {
        let reason = outer.reason(scope).unwrap_or_else(|| undefined(scope));
        let _ = resolver.reject(scope, reason);
        return Some(promise);
    }
    let own = new_abort_signal(scope, Vec::new())?;
    let zero = v8::Integer::new(scope, 0).into();
    let accumulator = match initial { Some(value) => value, None if step == Step::ToArray => v8::Array::new(scope, 0).into(), None => undefined(scope) };
    let has_initial = v8::Boolean::new(scope, initial.is_some()).into();
    let empty = undefined(scope);
    let values = [resolver.into(), callback, zero, accumulator, has_initial, empty, own.into()];
    let state = new_state(scope, step, &values);
    if let Some(signal) = signal {
        let state = new_state(scope, Step::CancelPromise, &values);
        on_abort(scope, signal, state);
    }
    let observer = native_observer(scope, state);
    subscribe(scope, observable, observer, Some(own));
    Some(promise)
}

fn function_argument<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, index: i32) -> Option<Any<'s>> {
    if args.length() <= index { throw_type_error(scope, &format!("{} argument{} required, but only {} present.", index + 1, if index == 0 { "" } else { "s" }, args.length())); return None; }
    if !args.get(index).is_function() { throw_type_error(scope, &format!("parameter {} is not of type 'Function'.", index + 1)); return None; }
    Some(args.get(index))
}

/// 读取 `SubscribeOptions.signal`；转换失败时已抛出异常并返回 `None`。
fn signal_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: Any<'s>) -> Option<Option<Object<'s>>> {
    let Some(options) = dictionary_object(scope, value, "SubscribeOptions")? else { return Some(None) };
    let signal = options.get(scope, v8str(scope, "signal").into())?;
    if signal.is_undefined() { return Some(None); }
    let signal = v8::Local::<v8::Object>::try_from(signal).ok().filter(|signal| ResolvedAbortSignal::resolve(scope, *signal).is_some());
    if signal.is_none() { throw_type_error(scope, "Failed to read the 'signal' property from 'SubscribeOptions': Failed to convert value to 'AbortSignal'."); }
    signal.map(Some)
}

/// 读取观察者参数：函数当作 `next`，对象按 `names` 的次序读取回调，结果按 `slots` 排列。
fn observer_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: Any<'s>, dictionary: &str, names: &[(&'static str, usize)]) -> Option<List<'s>> {
    let mut handlers = [undefined(scope); 5];
    if value.is_function() {
        handlers[0] = value;
    } else if let Ok(object) = v8::Local::<v8::Object>::try_from(value) {
        for &(name, slot) in names {
            let handler = object.get(scope, v8str(scope, name).into())?;
            if handler.is_undefined() { continue; }
            if !handler.is_function() { throw_type_error(scope, &format!("Failed to read the '{name}' property from '{dictionary}': The given value is not a function.")); return None; }
            handlers[slot] = handler;
        }
    } else if !value.is_null_or_undefined() {
        throw_type_error(scope, &format!("The provided value is not of type '({dictionary} or ObserverCallback)'."));
        return None;
    }
    Some(v8::Array::new_with_elements(scope, &handlers))
}

/// 转换为 `unsigned long long` 计数，负数按模回绕成极大值。
fn count_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: Any<'s>) -> Option<f64> {
    let number = value.number_value(scope)?;
    if !number.is_finite() { return Some(0.0); }
    Some(number.trunc().rem_euclid(18_446_744_073_709_551_616.0))
}

/// 执行 `Observable`、`Subscriber` 的方法与 `EventTarget.when()`；抛出异常时返回 `None`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, method: &str) -> Option<Any<'s>> {
    let this = args.this();
    let done = undefined(scope);
    match (interface, method) {
        ("EventTarget", _) => return when(scope, args),
        ("Subscriber", "next") => next(scope, this, args.get(0)),
        ("Subscriber", "error") => error(scope, this, args.get(0)),
        ("Subscriber", "complete") => complete(scope, this),
        ("Subscriber", _) => {
            let teardown = function_argument(scope, args, 0)?;
            if is_active(scope, this) {
                let mut teardowns = slot_items(scope, this, TEARDOWNS);
                teardowns.push(teardown);
                set_slot_items(scope, this, TEARDOWNS, &teardowns);
            } else if let Err(error) = call_callback(scope, teardown, &[]) { report(scope, error); }
        }
        (_, "from") => {
            return match from_value(scope, args.get(0), "Failed to execute 'from' on 'Observable': ") {
                Ok(observable) => Some(observable.into()),
                Err(error) => { scope.throw_exception(error); None }
            };
        }
        (_, "subscribe") => {
            let observer = observer_argument(scope, args.get(0), "Observer", &[("complete", 2), ("error", 1), ("next", 0)])?;
            let signal = signal_argument(scope, args.get(1))?;
            subscribe(scope, this, observer, signal);
        }
        (_, "toArray" | "first" | "last") => {
            let signal = signal_argument(scope, args.get(0))?;
            let step = match method { "toArray" => Step::ToArray, "first" => Step::First, _ => Step::Last };
            return aggregate_promise(scope, this, step, done, None, signal);
        }
        (_, "forEach" | "every" | "some" | "find") => {
            let callback = function_argument(scope, args, 0)?;
            let signal = signal_argument(scope, args.get(1))?;
            let step = match method { "forEach" => Step::ForEach, "every" => Step::Every, "some" => Step::Some, _ => Step::Find };
            return aggregate_promise(scope, this, step, callback, None, signal);
        }
        (_, "reduce") => {
            let callback = function_argument(scope, args, 0)?;
            let signal = signal_argument(scope, args.get(2))?;
            return aggregate_promise(scope, this, Step::Reduce, callback, (!args.get(1).is_undefined()).then(|| args.get(1)), signal);
        }
        _ => {
            let zero = v8::Integer::new(scope, 0).into();
            let (step, callback, count) = match method {
                "take" | "drop" => {
                    let count = count_argument(scope, args.get(0))?;
                    (if method == "take" { Step::Take } else { Step::Drop }, done, v8::Number::new(scope, count).into())
                }
                "takeUntil" => {
                    let notifier = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|notifier| web_api_interfaces::Observable::is_instance(scope, *notifier));
                    let Some(notifier) = notifier else { throw_type_error(scope, "parameter 1 is not of type 'Observable'."); return None };
                    (Step::TakeUntil, notifier.into(), zero)
                }
                "inspect" => {
                    let handlers = observer_argument(scope, args.get(0), "ObservableInspector", &[("abort", 4), ("complete", 2), ("error", 1), ("next", 0), ("subscribe", 3)])?;
                    (Step::Inspect, handlers.into(), zero)
                }
                _ => {
                    let step = match method { "map" => Step::Map, "filter" => Step::Filter, "flatMap" => Step::FlatMap, "switchMap" => Step::SwitchMap, "catch" => Step::Catch, _ => Step::Finally };
                    (step, function_argument(scope, args, 0)?, zero)
                }
            };
            let source = new_state(scope, step, &[this.into(), callback, count]);
            return new_observable(scope, source).map(Into::into);
        }
    }
    Some(done)
}

/// `EventTarget.when(type, options)`：每次订阅登记一个监听器，取消订阅时移除。
fn when<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<Any<'s>> {
    let kind = args.get(0).to_string(scope)?;
    let options = v8::Object::new(scope);
    options.set_prototype(scope, v8::null(scope).into())?;
    if let Some(input) = dictionary_object(scope, args.get(1), "ObservableEventListenerOptions")? {
        for name in ["capture", "passive"] {
            let value = input.get(scope, v8str(scope, name).into())?;
            if value.is_undefined() { continue; }
            let value = v8::Boolean::new(scope, value.boolean_value(scope)).into();
            options.create_data_property(scope, v8str(scope, name).into(), value)?;
        }
    }
    let source = new_state(scope, Step::Event, &[args.this().into(), kind.into(), options.into()]);
    new_observable(scope, source).map(Into::into)
}
