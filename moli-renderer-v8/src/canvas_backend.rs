use std::rc::Rc;
use moli_browser_profile::CanvasBackend;

/// 安装Realm所属Page后端；scope/requested为作用域和配置，返回选定值，缺feature/随机失败报错；同一Realm重复安装不重选。
pub(crate) fn install(scope: &mut v8::PinScope<'_, '_>, requested: Option<CanvasBackend>) -> anyhow::Result<CanvasBackend> {
    let context = scope.get_current_context();
    let selected = match context.get_slot::<CanvasBackend>() { Some(value) => *value, None => CanvasBackend::select(requested)? };
    if selected == CanvasBackend::TinySkia && !cfg!(feature = "canvas-tiny-skia") { anyhow::bail!("canvasBackend tiny-skia is not compiled into this renderer"); }
    context.set_slot(Rc::new(selected));
    Ok(selected)
}

/// 从合法对象创建Realm读取选择；scope/object为当前作用域与所属对象，返回具体后端，无异常；不能按调用者Realm替代创建者。
pub(crate) fn for_object(scope: &mut v8::PinScope<'_, '_>, object: v8::Local<'_, v8::Object>) -> CanvasBackend {
    object.get_creation_context(scope).and_then(|context| context.get_slot::<CanvasBackend>()).map(|value| *value).unwrap_or(CanvasBackend::Original)
}

/// 判断对象所属Realm是否仅配置模式；返回bool，无分配/异常，基础未配置Rust上下文保持原生选择。
pub(crate) fn profile_only(scope: &mut v8::PinScope<'_, '_>, object: v8::Local<'_, v8::Object>) -> bool { for_object(scope, object) == CanvasBackend::Profile }
