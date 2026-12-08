//! Page计算策略只保存在原生owner与Realm槽，禁止页面JS绕过关闭计算。
use std::rc::Rc;
use moli_browser_profile::PageRenderingOptions;
/// 安装已校验策略；参数为当前Realm与策略，无返回/错误，子Realm在脚本执行前复制。
pub(crate) fn install(scope:&mut v8::PinScope<'_, '_>,value:PageRenderingOptions){scope.get_current_context().set_slot(Rc::new(value));}
/// 读取对象创建Realm策略；参数为scope/合法对象，返回不可变副本，无异常，基础原生模式默认全开。
pub(crate) fn for_object(scope:&mut v8::PinScope<'_, '_>,object:v8::Local<'_,v8::Object>)->PageRenderingOptions { object.get_creation_context(scope).and_then(|realm|realm.get_slot::<PageRenderingOptions>()).map(|value|*value).unwrap_or_default() }
