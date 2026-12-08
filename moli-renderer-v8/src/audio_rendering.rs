//! 音频计算选择绑定创建Realm；统一宿主显式传false，基础原生Rust调用无覆盖时保持原生。
use std::rc::Rc;
struct AudioRendering(bool);
/// 为当前Realm安装音频计算选择；enabled为是否计算，无返回/错误，不暴露全局属性。
pub(crate) fn install(scope: &mut v8::PinScope<'_, '_>, enabled: bool) { scope.get_current_context().set_slot(Rc::new(AudioRendering(enabled))); }
/// 从对象创建Realm读取音频计算选择；无覆盖时为基础原生模式，无错误，不读取调用者Realm代替owner。
pub(crate) fn for_object(scope: &mut v8::PinScope<'_, '_>, object: v8::Local<'_, v8::Object>) -> bool { object.get_creation_context(scope).and_then(|context|context.get_slot::<AudioRendering>()).map(|value|value.0).unwrap_or(true) }
