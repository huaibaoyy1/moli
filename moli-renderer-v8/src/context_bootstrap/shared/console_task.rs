use crate::util::{get_private_value, set_private_value, v8str};

const CONSTRUCTOR_SLOT: &str = "__moliConsoleTaskConstructor";
const TASK_SLOT: &str = "__moliConsoleTask";

/// 构建无调试依赖的原生Task；参数为非空字符串标签，返回含run的Task；无效标签抛Error，V8分配异常保留。模板按Realm缓存，不额外创建Rust回调状态。
pub(super) fn create<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !v8::Local::<v8::String>::try_from(args.get(0)).is_ok_and(|name| name.length() != 0) { error(scope, "First argument must be a non-empty string."); return; }
    let global = scope.get_current_context().global(scope);
    let constructor = match get_private_value(scope, global, CONSTRUCTOR_SLOT).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok()) {
        Some(value) => value,
        None => {
            let template = v8::FunctionTemplate::new(scope, constructor);
            let run = v8::FunctionTemplate::new(scope, run);
            template.instance_template(scope).set(v8str(scope, "run").into(), run.into());
            let Some(value) = template.get_function(scope) else { return; };
            set_private_value(scope, global, CONSTRUCTOR_SLOT, value.into());
            value
        }
    };
    let Some(task) = constructor.new_instance(scope, &[]) else { return; };
    let brand = v8::Boolean::new(scope, true);
    set_private_value(scope, task, TASK_SLOT, brand.into());
    rv.set(task.into());
}

/// 保留浏览器匿名模板构造器行为；参数为任意原生调用，返回undefined（new时由V8返回实例），无主动错误；直接构造不会取得Task内部品牌。
fn constructor(_scope: &mut v8::PinScope<'_, '_>, _args: v8::FunctionCallbackArguments<'_>, _rv: v8::ReturnValue<'_, v8::Value>) {}

/// 执行Task回调；参数为一个函数，返回该函数原始结果（包含Promise）；缺少函数或非法Task receiver抛Error，用户回调异常保留，不主动等待Promise或授予用户激活。
fn run<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Ok(callback) = v8::Local::<v8::Function>::try_from(args.get(0)) else { error(scope, "First argument must be a function."); return; };
    if get_private_value(scope, args.this(), TASK_SLOT).is_none() { error(scope, "'run' called with illegal receiver."); return; }
    let receiver = v8::undefined(scope);
    if let Some(value) = callback.call(scope, receiver.into(), &[]) { rv.set(value); }
}

/// 生成浏览器Task API的普通Error；scope和message为所属Realm及静态文本，无返回值；异常留给原调用方，不转换为TypeError。
fn error(scope: &mut v8::PinScope<'_, '_>, message: &'static str) { let message = v8str(scope, message); let exception = v8::Exception::error(scope, message); scope.throw_exception(exception); }
