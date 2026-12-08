use crate::util::v8str;
use anyhow::{Result, anyhow, ensure};

const METHODS: &[(&str, i32)] = &[
    ("debug", 0), ("error", 0), ("info", 0), ("log", 0), ("warn", 0),
    ("dir", 0), ("dirxml", 0), ("table", 0), ("trace", 0), ("group", 0),
    ("groupCollapsed", 0), ("groupEnd", 0), ("clear", 0), ("count", 0),
    ("countReset", 0), ("assert", 0), ("profile", 0), ("profileEnd", 0),
    ("time", 0), ("timeLog", 0), ("timeEnd", 0), ("timeStamp", 0),
    ("context", 1), ("createTask", 0),
];

/// 按Chromium顺序构建console命名空间；scope/callback为所属Realm及原生转发回调、memory表示Window暴露堆统计，返回console对象；分配/定义失败报错，方法允许借用但禁止new，Worker不暴露memory。
pub(crate) fn build_console_object<'s, F>(scope: &mut v8::PinScope<'s, '_>, callback: F, memory: bool) -> Result<v8::Local<'s, v8::Object>>
where F: v8::MapFnTo<v8::FunctionCallback> + Copy {
    let object = v8::Object::new(scope);
    let prototype = v8::Object::new(scope);
    ensure!(object.set_prototype(scope, prototype.into()) == Some(true), "failed to initialize console prototype");
    // 同一表维护创建顺序与函数形状，避免Window/Worker两套声明再次漂移。
    for (index, &(name, length)) in METHODS.iter().enumerate() {
        let function = if name == "createTask" {
            v8::Function::builder(super::console_task::create).length(length).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope)
        } else {
            v8::Function::builder(callback).data(v8::Integer::new_from_unsigned(scope, index as u32).into()).length(length).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope)
        }.ok_or_else(|| anyhow!("failed to build console.{name}"))?;
        function.set_name(v8str(scope, name));
        ensure!(object.define_own_property(scope, v8str(scope, name).into(), function.into(), v8::PropertyAttribute::NONE) == Some(true), "failed to define console.{name}");
    }
    if memory {
        let get = v8::Function::builder(crate::context_bootstrap::performance_runtime::memory::console_memory_getter).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope).ok_or_else(|| anyhow!("failed to build console.memory getter"))?;
        let set = v8::Function::builder(crate::context_bootstrap::performance_runtime::memory::console_memory_setter).length(1).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope).ok_or_else(|| anyhow!("failed to build console.memory setter"))?;
        let mut descriptor = v8::PropertyDescriptor::new_from_get_set(get.into(), set.into());
        descriptor.set_configurable(true);
        descriptor.set_enumerable(true);
        ensure!(object.define_property(scope, v8str(scope, "memory").into(), &descriptor) == Some(true), "failed to define console.memory");
    }
    let tag = v8::Symbol::get_to_string_tag(scope);
    ensure!(object.define_own_property(scope, tag.into(), v8str(scope, "console").into(), v8::PropertyAttribute::READ_ONLY | v8::PropertyAttribute::DONT_ENUM) == Some(true), "failed to define console tag");
    Ok(object)
}

/// 读取原生命令索引；参数为作用域与callback参数，返回静态方法名，非法数据返回None；按索引O(1)查找，不在每次日志时分配方法名字符串。
pub(crate) fn console_method_name(scope: &mut v8::PinScope<'_, '_>, args: &v8::FunctionCallbackArguments<'_>) -> Option<&'static str> {
    METHODS.get(args.data().uint32_value(scope)? as usize).map(|entry| entry.0)
}
