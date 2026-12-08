use std::sync::Arc;

use super::*;

mod bindings;
mod date;
mod intl;
mod overrides;

struct RealmTimezone(Arc<str>);

/// 在尚未执行作者脚本的 Realm 安装时区。使用私有 Context 状态及显式时区，错误向 bootstrap 传播。
pub(crate) fn install(scope: &mut v8::PinScope<'_, '_>, zone: Option<Arc<str>>) -> anyhow::Result<()> {
    let Some(zone) = zone else { return Ok(()); };
    let context = scope.get_current_context();
    if context.get_slot::<RealmTimezone>().is_some() { return Ok(()); }
    anyhow::ensure!(moli_time::page_timezone::is_valid_time_zone_identifier(&zone), "invalid Page timeZone: {zone}");
    context.set_slot(std::rc::Rc::new(RealmTimezone(zone)));
    let global = context.global(scope);
    date::install_date_runtime_state(scope, global)?;
    intl::install_intl_default_override_constructors(scope, global)
}
