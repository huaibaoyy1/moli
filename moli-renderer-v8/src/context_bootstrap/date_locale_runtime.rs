use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use super::*;

mod bindings;
mod date;
mod intl;
mod locale_methods;
mod overrides;
mod temporal_now;

/// 本 Realm 的时区与 locale 覆盖；在作者脚本执行前写入一次，之后只读。
///
/// ICU 的默认 locale/时区是进程级的，而同一进程里每个 Page 可以各自配置，所以覆盖值
/// 存在 Context 槽里，由 Rust 原生函数在调用原始内建时作为默认值传入。
struct RealmDateLocale {
    zone: Option<Arc<str>>,
    locale: Option<RealmLocale>,
    /// 按 UTC 偏移秒数缓存的时区长名；V8 同样只按标准/夏令两种状态缓存。
    zone_names: RefCell<HashMap<i32, Option<String>>>,
}

/// Page locale 的两种写法：规范 BCP47 标签给 Intl，ICU locale ID 给 ICU C 接口。
struct RealmLocale {
    tag: Arc<str>,
    icu_id: Arc<str>,
}

/// 在尚未执行作者脚本的 Realm 安装时区与 locale 覆盖。
///
/// 参数 `zone` 为 IANA 时区、`locale` 为 BCP47 标签，两者都为 None 时不安装任何东西，
/// 保持完全原生。同一 Context 重复调用直接返回。
/// 错误：时区或 locale 非法，或内建对象安装失败；错误向 bootstrap 传播使 Page 创建失败。
pub(crate) fn install(scope: &mut v8::PinScope<'_, '_>, zone: Option<Arc<str>>, locale: Option<Arc<str>>) -> anyhow::Result<()> {
    if zone.is_none() && locale.is_none() { return Ok(()); }
    let context = scope.get_current_context();
    if context.get_slot::<RealmDateLocale>().is_some() { return Ok(()); }
    if let Some(zone) = zone.as_deref() {
        anyhow::ensure!(moli_time::page_timezone::is_valid_time_zone_identifier(zone), "invalid Page timeZone: {zone}");
    }
    let locale = match locale.as_deref() {
        Some(raw) => {
            let (tag, icu_id) = v8::icu::canonicalize_language_tag(raw.trim()).ok_or_else(|| anyhow::anyhow!("invalid Page locale: {raw}"))?;
            Some(RealmLocale { tag: tag.into(), icu_id: icu_id.into() })
        }
        None => None,
    };
    context.set_slot(std::rc::Rc::new(RealmDateLocale { zone, locale, zone_names: RefCell::default() }));
    let global = context.global(scope);
    date::install_date_runtime_state(scope, global)?;
    intl::install_intl_default_override_constructors(scope, global)?;
    locale_methods::install(scope, global)?;
    temporal_now::install(scope, global)
}

/// 返回当前 Realm 的独立时区；None 表示沿用进程默认。供 `document.lastModified` 等宿主 API 使用，无副作用。
pub(crate) fn realm_timezone(scope: &mut v8::PinScope<'_, '_>) -> Option<Arc<str>> {
    scope.get_current_context().get_slot::<RealmDateLocale>().and_then(|state| state.zone.clone())
}

/// 返回 `Date.prototype.toString`/`toTimeString` 末尾的 ` (时区长名)`。
///
/// 时区名按本 Realm 的时区和 locale 由 ICU 生成，与 V8 原生输出同源；本 Realm 没有覆盖、
/// 时间戳非有限值或 ICU 出错时返回空串（V8 在取不到名字时同样省略括号）。
pub(super) fn zone_name_suffix(scope: &mut v8::PinScope<'_, '_>, timestamp_ms: f64) -> String {
    let Some(state) = scope.get_current_context().get_slot::<RealmDateLocale>() else { return String::new(); };
    let zone = state.zone.as_deref();
    let Some(offset) = zone.map_or_else(|| moli_time::local_time_zone_offset_seconds(timestamp_ms), |zone| moli_time::time_zone_offset_seconds(timestamp_ms, zone)) else { return String::new(); };
    let name = state.zone_names.borrow_mut().entry(offset).or_insert_with(|| v8::icu::time_zone_long_display_name(zone, state.locale.as_ref().map(|locale| &*locale.icu_id), timestamp_ms)).clone();
    name.map(|name| format!(" ({name})")).unwrap_or_default()
}
