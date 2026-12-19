//! `Temporal.Now` 的默认时区。V8 取 ICU 的进程默认时区，而每个 Page 的时区各自独立，
//! 所以用 Rust 原生方法顶替依赖默认时区的方法（名字、length、描述符与原生一致）；
//! `Temporal.Now.instant()` 与时区无关，保持原生。

use crate::util::{call_script_visible_function, v8_string, v8str};
use crate::webidl;
use anyhow::Result;
use moli_webapi_declare::WebApiObject;

use super::bindings::callback_data;
use super::overrides::current_date_locale_overrides;

#[derive(Clone, Copy, WebApiObject, webidl::WebIdlDictionary)]
#[webapi(plain, data_properties)]
struct NowMethodData<'s> {
    #[webidl(required)]
    original: v8::Local<'s, v8::Function>,
    #[webidl(required)]
    zone: v8::Local<'s, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(fragment)]
struct TemporalNowDeclaration<'s> {
    zone_id: v8::Local<'s, v8::Value>,
    date_time: NowMethodData<'s>,
    zoned: NowMethodData<'s>,
    date: NowMethodData<'s>,
    time: NowMethodData<'s>,
    #[webapi(method = "timeZoneId", length = 0, callback = now_time_zone_id_callback, data = self.zone_id)]
    time_zone_id: (),
    #[webapi(method = "plainDateTimeISO", length = 0, callback = now_with_default_zone_callback, data = self.date_time)]
    plain_date_time_iso: (),
    #[webapi(method = "zonedDateTimeISO", length = 0, callback = now_with_default_zone_callback, data = self.zoned)]
    zoned_date_time_iso: (),
    #[webapi(method = "plainDateISO", length = 0, callback = now_with_default_zone_callback, data = self.date)]
    plain_date_iso: (),
    #[webapi(method = "plainTimeISO", length = 0, callback = now_with_default_zone_callback, data = self.time)]
    plain_time_iso: (),
}

/// 本 Realm 有时区覆盖且存在 `Temporal.Now` 时替换其默认时区方法。
///
/// `timeZoneId()` 的返回值在安装时用原生 `zonedDateTimeISO(zone).timeZoneId` 求出，
/// 与 V8 对同一时区的规范化结果一致。任一方法缺失时整体跳过，不新增属性。
/// 错误：原生求值或声明安装失败；调用方须在作者脚本执行前调用。
pub(super) fn install<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) -> Result<()> {
    let (_, timezone) = current_date_locale_overrides(scope);
    let Some(timezone) = timezone else { return Ok(()); };
    let Some(now) = object(scope, global, "Temporal").and_then(|temporal| object(scope, temporal, "Now")) else { return Ok(()); };
    let names = ["timeZoneId", "plainDateTimeISO", "zonedDateTimeISO", "plainDateISO", "plainTimeISO"];
    let mut originals = Vec::with_capacity(names.len());
    for name in names {
        let Some(original) = now.get(scope, v8str(scope, name).into()).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok()) else { return Ok(()); };
        originals.push(original);
    }
    let zone = v8_string(scope, &timezone).ok_or_else(|| anyhow::anyhow!("failed to allocate Page timeZone"))?;
    let zoned = call_script_visible_function(scope, originals[2], now.into(), &[zone.into()], "resolve Page timeZone for Temporal.Now").and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()).ok_or_else(|| anyhow::anyhow!("Temporal rejected Page timeZone: {timezone}"))?;
    let zone_id = zoned.get(scope, v8str(scope, "timeZoneId").into()).filter(|value| value.is_string()).ok_or_else(|| anyhow::anyhow!("Temporal returned no timeZoneId"))?;
    let data = |original| NowMethodData::new(original, zone.into());
    TemporalNowDeclaration::new(zone_id, data(originals[1]), data(originals[2]), data(originals[3]), data(originals[4])).initialize(scope, now)?;
    Ok(())
}

/// 读取安装期的内建对象属性；此时作者脚本尚未执行。
fn object<'s>(scope: &mut v8::PinScope<'s, '_>, holder: v8::Local<'s, v8::Object>, name: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    holder.get(scope, v8str(scope, name).into()).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

/// `Temporal.Now.timeZoneId()`：返回本 Page 时区的规范 ID。
fn now_time_zone_id_callback<'s>(_scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    rv.set(args.data());
}

/// `Temporal.Now.*ISO(timeZone)`：省略或传 undefined 时补本 Page 时区，其余实参原样交给原生实现校验。
fn now_with_default_zone_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(data) = callback_data::<NowMethodData>(scope, args.data()) else { return; };
    let mut forwarded = (0..args.length()).map(|index| args.get(index)).collect::<Vec<_>>();
    if forwarded.first().is_none_or(|value| value.is_undefined()) {
        if forwarded.is_empty() { forwarded.push(data.zone); } else { forwarded[0] = data.zone; }
    }
    if let Some(value) = call_script_visible_function(scope, data.original, args.this().into(), &forwarded, "Temporal.Now with Page timeZone") {
        rv.set(value);
    }
}
