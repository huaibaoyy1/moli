//! `TaskController` 与 `TaskSignal`：在 AbortController / AbortSignal 之上增加可变的任务优先级。

use moli_webapi_declare::v8;

use super::super::events::{event_private_value, set_event_private_value};
use super::super::exposed_interfaces::{ensure_intrinsic_interface_constructor, ensure_intrinsic_interface_prototype};
use super::super::{abort_signal_events, throw_dom_exception_value};
use super::scheduler::{DEFAULT_PRIORITY, PRIORITIES, reprioritize};
use crate::util::{context_host_ptr_from_global_bridge, get_private_value, new_null_prototype_object, set_private_value, throw_type_error, v8str};
use crate::{native_bridge::abort, web_api_interfaces, webidl, worker::abort as worker_abort};

const PRIORITY_SLOT: &str = "__moliTaskSignalPriority";
const CHANGING_SLOT: &str = "__moliTaskSignalChanging";
const DEPENDENTS_SLOT: &str = "__moliTaskSignalDependents";
const PREVIOUS_PRIORITY_SLOT: &str = "__moliTaskPriorityChangePrevious";

/// 把页面传入的值转为优先级序号；值不在枚举内时返回带 `context` 的错误，转换抛错时返回“异常已挂起”。
pub(super) fn priority_from_value<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, context: webidl::Context) -> Result<u8, webidl::WebIdlError> {
    if value.is_symbol() { return Err(webidl::WebIdlError::cannot_convert(context, "DOMString")); }
    let name = value.to_string(scope).ok_or_else(|| webidl::WebIdlError::pending_exception(context))?.to_rust_string_lossy(scope);
    PRIORITIES.iter().position(|item| *item == name).map(|index| index as u8).ok_or_else(|| webidl::WebIdlError::new(context, webidl::WebIdlErrorKind::InvalidEnum { kind: "TaskPriority", value: name }))
}

/// 读取字典里的 `priority` 成员；字典为 null/undefined 或成员未给时返回 None，字典不是对象时返回错误。
fn priority_member<'s>(scope: &mut v8::PinScope<'s, '_>, init: v8::Local<'s, v8::Value>, dictionary: &'static str) -> Result<Option<v8::Local<'s, v8::Value>>, webidl::WebIdlError> {
    if init.is_null_or_undefined() { return Ok(None); }
    let Ok(object) = v8::Local::<v8::Object>::try_from(init) else { return Err(webidl::WebIdlError::custom(format!("The provided value is not of type '{dictionary}'."))) };
    Ok(webidl::property_result(scope, object, "priority", webidl::Context::member(dictionary, "priority"))?.filter(|value| !value.is_undefined()))
}

/// 信号当前的优先级；普通 AbortSignal 没有优先级，返回 None。
pub(super) fn signal_priority<'s>(scope: &mut v8::PinScope<'s, '_>, signal: v8::Local<'s, v8::Object>) -> Option<u8> {
    get_private_value(scope, signal, PRIORITY_SLOT)?.uint32_value(scope).map(|priority| priority as u8)
}

fn set_signal_priority(scope: &mut v8::PinScope<'_, '_>, signal: v8::Local<'_, v8::Object>, priority: u8) {
    let priority = v8::Integer::new_from_unsigned(scope, u32::from(priority)).into();
    set_private_value(scope, signal, PRIORITY_SLOT, priority);
}

/// 当前 Realm 是否属于 Worker；Worker 没有页面宿主，中止状态存在它自己的仓库里。
fn in_worker(scope: &mut v8::PinScope<'_, '_>) -> bool { context_host_ptr_from_global_bridge(scope).is_none() }

/// 控制器持有的信号，按当前 Realm 选择页面或 Worker 的存储位置。
fn controller_signal<'s>(scope: &mut v8::PinScope<'s, '_>, controller: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    if in_worker(scope) { worker_abort::worker_controller_signal(scope, controller) } else { abort::controller_signal(scope, controller) }
}

/// 把刚创建、尚未交给页面的 AbortSignal 升级为 TaskSignal；原型或品牌不可用时返回 None。
fn upgrade_signal<'s>(scope: &mut v8::PinScope<'s, '_>, signal: v8::Local<'s, v8::Object>, priority: u8) -> Option<()> {
    let prototype = ensure_intrinsic_interface_prototype(scope, "TaskSignal").ok()?;
    signal.set_prototype(scope, prototype.into())?;
    web_api_interfaces::TaskSignal::DESCRIPTOR.initialize(scope, signal).ok()?;
    set_signal_priority(scope, signal, priority);
    Some(())
}

/// `new TaskController(init)`：先校验优先级，再复用 AbortController 的初始化；品牌由构造适配层写入。
pub(in crate::context_bootstrap) fn task_controller_constructor<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) {
    let priority = match priority_member(scope, args.get(0), "TaskControllerInit") {
        Ok(None) => Ok(DEFAULT_PRIORITY),
        Ok(Some(value)) => priority_from_value(scope, value, webidl::Context::member("TaskControllerInit", "priority")),
        Err(error) => Err(error),
    };
    let priority = match priority { Ok(priority) => priority, Err(error) => { webidl::throw_error(scope, &error); return; } };
    let controller = args.this();
    if in_worker(scope) { worker_abort::worker_abort_controller_constructor_callback(scope, args, rv) } else { abort::abort_controller_constructor_callback(scope, args, rv) }
    if let Some(signal) = controller_signal(scope, controller) { let _ = upgrade_signal(scope, signal, priority); }
}

/// `TaskController.setPriority(priority)`：更新信号并同步派发 `prioritychange`；派发期间再次修改抛 NotAllowedError。
pub(in crate::context_bootstrap) fn set_priority_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::TaskController::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return; }
    let priority = match priority_from_value(scope, args.get(0), webidl::Context::argument("TaskController.setPriority", 1)) {
        Ok(priority) => priority,
        Err(error) => { webidl::throw_error(scope, &error); return; }
    };
    if let Some(signal) = controller_signal(scope, args.this()) { change_priority(scope, signal, priority); }
}

/// 修改信号优先级并重排它的任务，然后通知页面，最后传给由 `TaskSignal.any` 派生的信号；优先级没变时不做任何事。
fn change_priority<'s>(scope: &mut v8::PinScope<'s, '_>, signal: v8::Local<'s, v8::Object>, priority: u8) {
    if get_private_value(scope, signal, CHANGING_SLOT).is_some_and(|value| value.is_true()) {
        throw_dom_exception_value(scope, "Cannot change priority when a prioritychange event is in progress.", "NotAllowedError");
        return;
    }
    let Some(previous) = signal_priority(scope, signal).filter(|previous| *previous != priority) else { return };
    set_signal_priority(scope, signal, priority);
    reprioritize(scope, signal, priority);
    let (busy, idle) = (v8::Boolean::new(scope, true), v8::Boolean::new(scope, false));
    set_private_value(scope, signal, CHANGING_SLOT, busy.into());
    if let Some(event) = priority_change_event(scope, previous) { abort_signal_events::dispatch_priority_change(scope, signal, event); }
    set_private_value(scope, signal, CHANGING_SLOT, idle.into());
    let Some(dependents) = get_private_value(scope, signal, DEPENDENTS_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) else { return };
    for index in 0..dependents.length() {
        if let Some(dependent) = dependents.get_index(scope, index).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) { change_priority(scope, dependent, priority); }
    }
}

/// 建立浏览器派发的 `prioritychange` 事件；构造器不可用时返回 None。
fn priority_change_event<'s>(scope: &mut v8::PinScope<'s, '_>, previous: u8) -> Option<v8::Local<'s, v8::Object>> {
    let constructor = ensure_intrinsic_interface_constructor(scope, "TaskPriorityChangeEvent").ok()?;
    let init = new_null_prototype_object(scope);
    let previous = v8str(scope, PRIORITIES[usize::from(previous)]).into();
    init.set(scope, v8str(scope, "previousPriority").into(), previous)?;
    constructor.new_instance(scope, &[v8str(scope, "prioritychange").into(), init.into()])
}

/// `TaskSignal.any(signals, { priority })`：中止来源沿用 `AbortSignal.any`；`priority` 可以是固定值或要跟随的 TaskSignal。
pub(in crate::context_bootstrap) fn any_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let init = args.get(1);
    if in_worker(scope) { worker_abort::worker_abort_signal_any_callback(scope, args, rv) } else { abort::abort_signal_any_callback(scope, args, rv) }
    let Ok(signal) = v8::Local::<v8::Object>::try_from(rv.get(scope)) else { return };
    let source = match priority_member(scope, init, "TaskSignalAnyInit") {
        Ok(source) => source,
        Err(error) => { rv.set_undefined(); webidl::throw_error(scope, &error); return; }
    };
    let followed = source.and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()).filter(|value| web_api_interfaces::TaskSignal::is_instance(scope, *value));
    let priority = match (followed, source) {
        (Some(followed), _) => Ok(signal_priority(scope, followed).unwrap_or(DEFAULT_PRIORITY)),
        (None, Some(value)) => priority_from_value(scope, value, webidl::Context::member("TaskSignalAnyInit", "priority")),
        (None, None) => Ok(DEFAULT_PRIORITY),
    };
    match priority {
        Ok(priority) => { let _ = upgrade_signal(scope, signal, priority); }
        Err(error) => { rv.set_undefined(); webidl::throw_error(scope, &error); return; }
    }
    if let Some(followed) = followed { follow_signal(scope, followed, signal); }
}

/// 让 `dependent` 跟随 `source` 的后续优先级变化。
/// shortcut: 来源信号强引用派生信号，页面长期持有来源并反复 `any` 时不回收；出现真实泄漏再改弱引用。
fn follow_signal<'s>(scope: &mut v8::PinScope<'s, '_>, source: v8::Local<'s, v8::Object>, dependent: v8::Local<'s, v8::Object>) {
    let dependents = get_private_value(scope, source, DEPENDENTS_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()).unwrap_or_else(|| {
        let created = v8::Array::new(scope, 0);
        set_private_value(scope, source, DEPENDENTS_SLOT, created.into());
        created
    });
    let index = dependents.length();
    let _ = dependents.set_own_index(scope, index, dependent.into());
}

/// `TaskSignal.priority`：返回当前优先级名称；接收者不是 TaskSignal 时抛 TypeError。
pub(in crate::context_bootstrap) fn priority_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::TaskSignal::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let priority = signal_priority(scope, args.this()).unwrap_or(DEFAULT_PRIORITY);
    rv.set(v8str(scope, PRIORITIES[usize::from(priority)]).into());
}

/// `TaskPriorityChangeEvent.previousPriority`；接收者不是该事件时抛 TypeError。
pub(in crate::context_bootstrap) fn previous_priority_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::TaskPriorityChangeEvent::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = event_private_value(scope, args.this(), PREVIOUS_PRIORITY_SLOT) { rv.set(value); }
}

/// 解析 `TaskPriorityChangeEventInit.previousPriority`（必填）并写入事件状态；缺失或不在枚举内时返回错误。
pub(in crate::context_bootstrap) fn initialize_priority_change_event<'s>(scope: &mut v8::PinScope<'s, '_>, state: v8::Local<'s, v8::Object>, init: v8::Local<'s, v8::Object>) -> Result<(), webidl::WebIdlError> {
    let context = webidl::Context::member("TaskPriorityChangeEventInit", "previousPriority");
    let value = webidl::property_result(scope, init, "previousPriority", context)?.filter(|value| !value.is_undefined()).ok_or_else(|| webidl::WebIdlError::missing_required(context))?;
    let priority = priority_from_value(scope, value, context)?;
    let name = v8str(scope, PRIORITIES[usize::from(priority)]).into();
    set_event_private_value(scope, state, PREVIOUS_PRIORITY_SLOT, name);
    Ok(())
}
