use std::sync::Arc;

/// 读取当前 Realm 的独立时区。Locale 沿用现有的原生路径。
pub(super) fn current_date_locale_overrides(scope: &mut v8::PinScope<'_, '_>) -> (Option<String>, Option<Arc<str>>) {
    (None, scope.get_current_context().get_slot::<super::RealmTimezone>().map(|state| state.0.clone()))
}
