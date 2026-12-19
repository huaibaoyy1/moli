use std::sync::Arc;

/// 读取当前 Realm 的 locale（规范 BCP47 标签）与时区覆盖；未安装覆盖的 Realm 返回 (None, None)。
pub(super) fn current_date_locale_overrides(scope: &mut v8::PinScope<'_, '_>) -> (Option<String>, Option<Arc<str>>) {
    let Some(state) = scope.get_current_context().get_slot::<super::RealmDateLocale>() else { return (None, None); };
    (state.locale.as_ref().map(|locale| locale.tag.to_string()), state.zone.clone())
}
