//! 模块脚本原始异常的暂存与页面可见的错误文字。
//!
//! 模块加载链只传递文字与 `ScriptErrorConstructorKind`。编译、链接、求值产生的异常先存进 isolate，
//! 用编号随链路传递，派发 `error` 事件或拒绝 `import()` 时取回同一个对象与它的行列号。

use std::collections::VecDeque;
use std::rc::Rc;

use url::Url;

use crate::module_runtime::{ModuleLoadStage, PendingDynamicModuleImport};
use crate::types::ScriptErrorConstructorKind;
use crate::util::v8_string;

/// 每个 isolate 最多保留的异常数。
/// shortcut: 超出后最早的异常只剩文字、且保留的异常会延长其 Realm 的寿命, 同页同时失败的模块超过此数时再改为按文档存放。
const MAX_STORED_EXCEPTIONS: usize = 32;

/// 一个已捕获的脚本异常；`message` 含 `Uncaught ` 前缀，行列从 1 开始，未知为 0。
pub(crate) struct StoredScriptException {
    pub(crate) value: v8::Global<v8::Value>,
    pub(crate) message: String,
    pub(crate) filename: String,
    pub(crate) line: u32,
    pub(crate) column: u32,
}

#[derive(Default)]
struct ScriptExceptionStore {
    next_id: u32,
    entries: VecDeque<(u32, Rc<StoredScriptException>)>,
}

/// 保存 `exception` 并返回可随模块错误传递的编号；`syntax` 表示它来自编译或链接阶段。
///
/// 位置取自 V8 为该异常记录的内部信息，不读取页面可改写的 `name`、`message` 或 `stack`。
pub(crate) fn remember_script_exception<'s>(scope: &mut v8::PinScope<'s, '_>, exception: v8::Local<'s, v8::Value>, syntax: bool) -> ScriptErrorConstructorKind {
    let details = v8::Exception::create_message(scope, exception);
    let stored = Rc::new(StoredScriptException {
        value: v8::Global::new(scope, exception),
        message: details.get(scope).to_rust_string_lossy(scope),
        filename: details.get_script_resource_name(scope).filter(|name| name.is_string()).and_then(|name| name.to_string(scope)).map(|name| name.to_rust_string_lossy(scope)).unwrap_or_default(),
        line: details.get_line_number(scope).and_then(|line| u32::try_from(line).ok()).unwrap_or(0),
        column: details.get_start_column().checked_add(1).and_then(|column| u32::try_from(column).ok()).unwrap_or(0),
    });
    if scope.get_slot::<ScriptExceptionStore>().is_none() {
        scope.set_slot(ScriptExceptionStore::default());
    }
    let store = scope.get_slot_mut::<ScriptExceptionStore>().expect("刚写入的异常存放处必须存在");
    let id = store.next_id;
    store.next_id = store.next_id.wrapping_add(1);
    if store.entries.len() == MAX_STORED_EXCEPTIONS {
        store.entries.pop_front();
    }
    store.entries.push_back((id, stored));
    ScriptErrorConstructorKind::Original { id, syntax }
}

/// 取回 `kind` 指向的原始异常；不是原始异常或已被淘汰时返回 `None`。
pub(crate) fn stored_script_exception(scope: &mut v8::PinScope<'_, '_>, kind: Option<ScriptErrorConstructorKind>) -> Option<Rc<StoredScriptException>> {
    let ScriptErrorConstructorKind::Original { id, .. } = kind? else { return None };
    scope.get_slot::<ScriptExceptionStore>()?.entries.iter().find(|(stored, _)| *stored == id).map(|(_, exception)| exception.clone())
}

/// 按正文判断 import map 错误的类型：JSON 语法错误是 SyntaxError，结构错误是 TypeError；其他文字返回 `None`。
pub(crate) fn import_map_error_constructor(message: &str) -> Option<ScriptErrorConstructorKind> {
    let detail = message.strip_prefix("Failed to parse import map: ")?;
    Some(if detail == "invalid JSON" { ScriptErrorConstructorKind::SyntaxError } else { ScriptErrorConstructorKind::TypeError })
}

/// `import.meta.resolve()` 无法解析时的正文。
pub(crate) fn import_meta_resolve_message(specifier: &str) -> String {
    format!("Failed to resolve module specifier {specifier}: Relative references must start with either \"/\", \"./\", or \"../\".")
}

pub(crate) const DYNAMIC_IMPORT_FETCH_FAILED: &str = "Failed to fetch dynamically imported module:";

/// 动态导入请求失败的正文；网络、MIME、CSP、CORS 等原因 Chrome 都不区分。
pub(crate) fn dynamic_import_fetch_message(url: &Url) -> String {
    format!("{DYNAMIC_IMPORT_FETCH_FAILED} {url}")
}

/// `import()` 参数本身无法解析时的正文；模块内部静态导入的裸名称另有写法，由 import map 解析器给出。
pub(crate) fn dynamic_import_resolve_message(specifier: &str) -> String {
    format!("Failed to resolve module specifier '{specifier}'")
}

/// 生成动态导入失败时交给页面的拒绝值。
///
/// 有原始异常时原样返回；否则按失败阶段给出 Chrome 的 TypeError 文字。
pub(crate) fn dynamic_import_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    request: &PendingDynamicModuleImport,
    stage: ModuleLoadStage,
    message: &str,
    kind: Option<ScriptErrorConstructorKind>,
) -> v8::Local<'s, v8::Value> {
    if let Some(stored) = stored_script_exception(scope, kind) {
        return v8::Local::new(scope, &stored.value);
    }
    let resolved = request.resolved_url().cloned().or_else(|| moli_import_map::resolve_url_like_module_specifier(request.specifier(), request.base_url()));
    let message = match (stage, resolved) {
        (ModuleLoadStage::Fetch, Some(url)) => dynamic_import_fetch_message(&url),
        (ModuleLoadStage::Resolve, None) => dynamic_import_resolve_message(request.specifier()),
        _ => message.to_owned(),
    };
    let message = v8_string(scope, &message).unwrap_or_else(|| v8::String::empty(scope));
    kind.and_then(|kind| crate::script_vm::script_error_value(scope, kind, message)).unwrap_or_else(|| moli_v8_util::type_error(scope, message))
}
