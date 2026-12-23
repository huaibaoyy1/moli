use std::sync::Arc;

use crate::DocumentStartScript;

/// 宿主 `addInitScript` 登记的、需要在 Worker 中执行的脚本；只含共享文本，可跨线程传递。
pub(crate) type WorkerInitScripts = Vec<Arc<DocumentStartScript>>;

struct InheritedInitScripts(WorkerInitScripts);

/// 取得当前创建者应传给新 Worker 的脚本；参数为作用域，返回共享文本列表，无错误。
/// 文档中读取宿主登记表，Worker 中读取启动时继承的列表，因此嵌套 Worker 同样生效。
pub(crate) fn for_creator(scope: &mut v8::PinScope<'_, '_>) -> WorkerInitScripts {
    if let Some(inherited) = scope.get_slot::<InheritedInitScripts>() {
        return inherited.0.clone();
    }
    crate::util::context_host_ptr_from_global_bridge(scope).map(|host| unsafe { &*host }.stored_worker_init_scripts()).unwrap_or_default()
}

/// 在 Worker 原脚本之前按登记顺序执行同步部分；参数为 Worker 作用域和继承的脚本，无返回值。
/// 单个脚本编译或运行失败只写警告日志并继续，与 iframe 一致，不影响页面自己的 Worker 启动。
pub(crate) fn run(scope: &mut v8::PinScope<'_, '_>, scripts: WorkerInitScripts) {
    for script in &scripts {
        let guard = std::pin::pin!(v8::TryCatch::new(scope));
        let scope = &mut guard.init();
        let completed = v8::String::new(scope, &script.source)
            .and_then(|source| v8::Script::compile(scope, source, None))
            .and_then(|script| crate::script_execution::execute_compiled_script(scope, script))
            .is_some();
        if !completed {
            let error = scope.exception().and_then(|error| error.to_string(scope)).map(|error| error.to_rust_string_lossy(scope)).unwrap_or_default();
            tracing::warn!(%error, "worker init script failed before Worker script");
        }
        if scope.is_execution_terminating() { return; }
    }
    scope.set_slot(InheritedInitScripts(scripts));
}
