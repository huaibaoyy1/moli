use std::rc::Rc;
use anyhow::{Context, Result, bail};

struct WorkerGlobalCount(u32);

/// 保存所属Realm的可选计数目标；scope/count为当前作用域与启动目标，无返回值或错误；只使用原生槽，不公开宿主对象。
pub(crate) fn install(scope: &mut v8::PinScope<'_, '_>, count: Option<u32>) {
    let context = scope.get_current_context();
    if let Some(count) = count { context.set_slot(Rc::new(WorkerGlobalCount(count))); } else { context.remove_slot::<WorkerGlobalCount>(); }
}

/// 读取创建者Realm快照；scope/object为当前作用域与原生创建者对象，返回可选目标，无错误；不得用当前调用者替代对象所属Realm。
pub(crate) fn for_object(scope: &mut v8::PinScope<'_, '_>, object: v8::Local<'_, v8::Object>) -> Option<u32> {
    object.get_creation_context(scope)?.get_slot::<WorkerGlobalCount>().map(|count| count.0)
}

/// 在原脚本前同步填充真实JS成员；scope/count为Worker作用域与目标，成功返回空，超范围/原生基数过大/JS异常返回错误；缺省零编译开销，不删除标准API。
pub(crate) fn apply(scope: &mut v8::PinScope<'_, '_>, count: Option<u32>) -> Result<()> {
    let Some(count) = count else { return Ok(()); };
    if !(1..=100_000).contains(&count) { bail!("workerGlobalCount must be an integer between 1 and 100000"); }
    let guard = std::pin::pin!(v8::TryCatch::new(scope));
    let scope = &mut guard.init();
    let source = v8::String::new(scope, include_str!("global_count.js")).context("cannot allocate Worker count initializer")?;
    let result = v8::Script::compile(scope, source, None).and_then(|script| crate::script_execution::execute_compiled_script(scope, script));
    let initialized = if let Some(value) = result {
        if let Ok(function) = v8::Local::<v8::Function>::try_from(value) {
            let receiver = v8::undefined(scope).into();
            let target = v8::Integer::new_from_unsigned(scope, count).into();
            function.call(scope, receiver, &[target]).is_some()
        } else { false }
    } else { false };
    if initialized { return Ok(()); }
    let error = scope.exception().and_then(|error| error.to_string(scope)).map(|error| error.to_rust_string_lossy(scope)).unwrap_or_else(|| "Worker count initializer failed".into());
    bail!("{error}")
}
