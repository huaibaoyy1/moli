use std::{rc::Rc, sync::Arc};

use moli_browser_profile::HuaibaoFingerprintProfile;

struct RealmProfile(Arc<HuaibaoFingerprintProfile>);

/// 将已校验配置绑定到当前 Realm；参数为 V8 作用域和可选共享快照，无返回值和错误；不序列化整份配置，也不创建 JS 可见属性。
pub(crate) fn install(
    scope: &mut v8::PinScope<'_, '_>,
    profile: Option<Arc<HuaibaoFingerprintProfile>>,
) {
    let context = scope.get_current_context();
    if let Some(profile) = profile {
        context.set_slot(Rc::new(RealmProfile(profile)));
    } else {
        context.remove_slot::<RealmProfile>();
    }
}

/// 取得当前 Realm 的共享配置；参数为当前作用域，返回可选 Arc 快照，无错误；只克隆引用计数以避免各 iframe/Worker 复制大型 Canvas 数据。
pub(crate) fn profile(scope: &mut v8::PinScope<'_, '_>) -> Option<Arc<HuaibaoFingerprintProfile>> {
    scope
        .get_current_context()
        .get_slot::<RealmProfile>()
        .map(|value| value.0.clone())
}

/// 读取 receiver 所属 Realm 的不可变配置；参数为作用域和原生 receiver，返回共享快照或 None，无错误；避免借用另一 Realm 的方法时串用当前页面配置。
pub(crate) fn for_object(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
) -> Option<Arc<HuaibaoFingerprintProfile>> {
    object
        .get_creation_context(scope)?
        .get_slot::<RealmProfile>()
        .map(|value| value.0.clone())
}

/// 投影一个已选择 cap 的字段；参数为作用域、分区及字段，返回该单值，缺失或转换失败为 None；不序列化整个大型 Canvas 分区。
pub(crate) fn field<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    section: &str,
    key: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let profile = profile(scope)?;
    value(scope, profile.section(section)?.get(key)?)
}

/// 将单个 JSON 返回值投影到当前 Realm；参数为作用域和配置值，返回 V8 值，转换失败返回 None；不调用页面公开构造器。
pub(crate) fn value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: &serde_json::Value,
) -> Option<v8::Local<'s, v8::Value>> {
    serde_v8::to_v8(scope, value).ok()
}

/// 读取 `media.types[类型]` 中的一个字段；参数为作用域、完整类型文本和字段名，返回配置值，未配置时为 None。
pub(crate) fn media_type_value(scope: &mut v8::PinScope<'_, '_>, media_type: &str, key: &str) -> Option<serde_json::Value> {
    profile(scope)?.section("media")?.get("types")?.get(media_type)?.get(key).cloned()
}
