//! 省略 locales 时使用默认 locale 的原型方法：`Number`/`BigInt.prototype.toLocaleString`、
//! `String.prototype.localeCompare/toLocaleUpperCase/toLocaleLowerCase` 与 Temporal 各类型的
//! `toLocaleString`。
//!
//! 用 Rust 原生方法顶替（名字、length、描述符与原生一致），调用原始内建时把本 Realm 的 locale
//! 追加在页面请求之后，由原生 locale 匹配决定结果。`Array`/`TypedArray.prototype.toLocaleString`
//! 逐元素调用 `toLocaleString`，因此自动跟随，无需替换。

use crate::util::{call_script_visible_function, throw_type_error, v8str};
use crate::webidl;
use anyhow::Result;
use moli_webapi_declare::WebApiObject;

use super::bindings::callback_data;
use super::intl::{LocaleIntrinsics, defer_locale_list, intl_datetime_options_with_default_timezone};
use super::overrides::current_date_locale_overrides;

/// Temporal 中按 DateTimeFormat 匹配 locale 的类型；Instant 另行处理时区，Duration 走 DurationFormat。
const TEMPORAL_DATE_TIME_TYPES: &[&str] = &["PlainDate", "PlainDateTime", "PlainMonthDay", "PlainTime", "PlainYearMonth", "ZonedDateTime"];

#[derive(Clone, Copy, WebApiObject, webidl::WebIdlDictionary)]
#[webapi(plain, data_properties)]
struct LocaleMethodData<'s> {
    #[webidl(required)]
    original: v8::Local<'s, v8::Function>,
    #[webidl(required)]
    canonicalize: v8::Local<'s, v8::Function>,
    #[webidl(required)]
    supported: v8::Local<'s, v8::Function>,
}

#[derive(WebApiObject)]
#[webapi(fragment)]
struct ToLocaleStringDeclaration<'s> {
    data: LocaleMethodData<'s>,
    #[webapi(method = "toLocaleString", length = 0, callback = to_locale_string_callback, data = self.data)]
    to_locale_string: (),
}

#[derive(WebApiObject)]
#[webapi(fragment)]
struct InstantToLocaleStringDeclaration<'s> {
    data: LocaleMethodData<'s>,
    #[webapi(method = "toLocaleString", length = 0, callback = instant_to_locale_string_callback, data = self.data)]
    to_locale_string: (),
}

#[derive(WebApiObject)]
#[webapi(fragment)]
struct StringLocaleDeclaration<'s> {
    compare: LocaleMethodData<'s>,
    upper: LocaleMethodData<'s>,
    lower: LocaleMethodData<'s>,
    #[webapi(method = "localeCompare", length = 1, callback = string_locale_compare_callback, data = self.compare)]
    locale_compare: (),
    #[webapi(method = "toLocaleUpperCase", length = 0, callback = string_to_locale_upper_case_callback, data = self.upper)]
    to_locale_upper_case: (),
    #[webapi(method = "toLocaleLowerCase", length = 0, callback = string_to_locale_lower_case_callback, data = self.lower)]
    to_locale_lower_case: (),
}

/// 安装本 Realm 的 locale 方法替换。
///
/// 只在本 Realm 有 locale 覆盖时替换 Number/BigInt/String 与 Temporal 的方法；Temporal.Instant
/// 的 `toLocaleString` 还依赖默认时区，所以只有时区覆盖时也会替换。缺少的内建（例如没有
/// Temporal）直接跳过。错误：声明安装失败；调用方须在作者脚本执行前调用。
pub(super) fn install<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) -> Result<()> {
    let (locale, timezone) = current_date_locale_overrides(scope);
    let Some(intl) = object_property(scope, global, "Intl") else { return Ok(()); };
    let Some(canonicalize) = function_property(scope, intl, "getCanonicalLocales") else { return Ok(()); };
    if locale.is_some() {
        if let Some(number) = supported_of(scope, intl, "NumberFormat") {
            for owner in ["Number", "BigInt"] {
                if let Some((prototype, original)) = prototype_method(scope, global, owner, "toLocaleString") {
                    ToLocaleStringDeclaration::new(LocaleMethodData::new(original, canonicalize, number)).initialize(scope, prototype)?;
                }
            }
        }
        if let Some(collator) = supported_of(scope, intl, "Collator")
            && let Some((prototype, compare)) = prototype_method(scope, global, "String", "localeCompare")
            && let (Some(upper), Some(lower)) = (function_property(scope, prototype, "toLocaleUpperCase"), function_property(scope, prototype, "toLocaleLowerCase"))
        {
            let data = |original| LocaleMethodData::new(original, canonicalize, collator);
            StringLocaleDeclaration::new(data(compare), data(upper), data(lower)).initialize(scope, prototype)?;
        }
    }
    let Some(temporal) = object_property(scope, global, "Temporal") else { return Ok(()); };
    let Some(date_time) = supported_of(scope, intl, "DateTimeFormat") else { return Ok(()); };
    if (locale.is_some() || timezone.is_some())
        && let Some((prototype, original)) = prototype_method(scope, temporal, "Instant", "toLocaleString")
    {
        InstantToLocaleStringDeclaration::new(LocaleMethodData::new(original, canonicalize, date_time)).initialize(scope, prototype)?;
    }
    if locale.is_none() { return Ok(()); }
    for &name in TEMPORAL_DATE_TIME_TYPES {
        if let Some((prototype, original)) = prototype_method(scope, temporal, name, "toLocaleString") {
            ToLocaleStringDeclaration::new(LocaleMethodData::new(original, canonicalize, date_time)).initialize(scope, prototype)?;
        }
    }
    let duration_supported = supported_of(scope, intl, "DurationFormat").unwrap_or(date_time);
    if let Some((prototype, original)) = prototype_method(scope, temporal, "Duration", "toLocaleString") {
        ToLocaleStringDeclaration::new(LocaleMethodData::new(original, canonicalize, duration_supported)).initialize(scope, prototype)?;
    }
    Ok(())
}

/// 返回 `Intl[service].supportedLocalesOf`，用于判断页面请求的 locale 能否被该服务匹配。
fn supported_of<'s>(scope: &mut v8::PinScope<'s, '_>, intl: v8::Local<'s, v8::Object>, service: &'static str) -> Option<v8::Local<'s, v8::Function>> {
    object_property(scope, intl, service).and_then(|ctor| function_property(scope, ctor, "supportedLocalesOf"))
}

/// 读取安装期的内建对象属性；此时作者脚本尚未执行，不会触发页面 getter。
fn object_property<'s>(scope: &mut v8::PinScope<'s, '_>, holder: v8::Local<'s, v8::Object>, name: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    holder.get(scope, v8str(scope, name).into()).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

/// 读取安装期的内建函数属性；不是函数时返回 None。
fn function_property<'s>(scope: &mut v8::PinScope<'s, '_>, holder: v8::Local<'s, v8::Object>, name: &'static str) -> Option<v8::Local<'s, v8::Function>> {
    holder.get(scope, v8str(scope, name).into()).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
}

/// 返回 `holder[owner].prototype` 及其上的原始方法 `method`；任一缺失返回 None。
fn prototype_method<'s>(scope: &mut v8::PinScope<'s, '_>, holder: v8::Local<'s, v8::Object>, owner: &'static str, method: &'static str) -> Option<(v8::Local<'s, v8::Object>, v8::Local<'s, v8::Function>)> {
    let prototype = object_property(scope, holder, owner).and_then(|ctor| object_property(scope, ctor, "prototype"))?;
    Some((prototype, function_property(scope, prototype, method)?))
}

/// 以 `receiver` 调用原始方法；第 `locale_index` 个实参换成“页面请求 + 本 Realm 默认 locale”的延迟列表，
/// `timezone_index` 给出时把该位置的 options 换成带默认时区的视图。没有对应覆盖的位置原样转发。
fn forward_with_defaults<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'s, v8::Value>,
    receiver: v8::Local<'s, v8::Value>,
    locale_index: usize,
    timezone_index: Option<usize>,
    action: &str,
) {
    let Some(data) = callback_data::<LocaleMethodData>(scope, args.data()) else { return; };
    let (locale, timezone) = current_date_locale_overrides(scope);
    let undefined: v8::Local<v8::Value> = v8::undefined(scope).into();
    let mut forwarded = (0..args.length()).map(|index| args.get(index)).collect::<Vec<_>>();
    if let Some(locale) = locale.as_deref() {
        let requested = forwarded.get(locale_index).copied().unwrap_or(undefined);
        // 页面省略 locales 时传默认标签字符串：V8 只对 undefined/字符串 locales 复用缓存的 ICU 对象，
        // 传列表对象会让每次调用都重建 Collator/NumberFormat（实测慢 20–30 微秒）。
        let replacement = if requested.is_undefined() {
            crate::util::v8_string(scope, locale).map(Into::into)
        } else {
            defer_locale_list(scope, requested, locale, LocaleIntrinsics::new(data.canonicalize, data.supported)).map(Into::into)
        };
        if let Some(replacement) = replacement {
            if forwarded.len() <= locale_index { forwarded.resize(locale_index + 1, undefined); }
            forwarded[locale_index] = replacement;
        }
    }
    if let (Some(index), Some(timezone)) = (timezone_index, timezone.as_deref())
        && let Some(options) = intl_datetime_options_with_default_timezone(scope, forwarded.get(index).copied(), timezone)
    {
        if forwarded.len() <= index { forwarded.resize(index + 1, undefined); }
        forwarded[index] = options;
    }
    if let Some(value) = call_script_visible_function(scope, data.original, receiver, &forwarded, action) {
        rv.set(value);
    }
}

/// `toLocaleString(locales, options)`：接收者类型由原始方法自行校验。
fn to_locale_string_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let receiver = args.this().into();
    forward_with_defaults(scope, &args, &mut rv, receiver, 0, None, "toLocaleString with Page locale");
}

/// `Temporal.Instant.prototype.toLocaleString(locales, options)`：同时补默认时区。
fn instant_to_locale_string_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let receiver = args.this().into();
    forward_with_defaults(scope, &args, &mut rv, receiver, 0, Some(1), "Temporal.Instant toLocaleString with Page defaults");
}

/// 原生 API 函数会把 null/undefined 接收者换成全局代理；String 方法据此还原原生的 TypeError。
/// shortcut: 显式以 window 为接收者调用也会被当作 null/undefined，真实页面几乎不会这样调用。
fn string_receiver<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let global = scope.get_current_context().global(scope);
    if args.this().strict_equals(global.into()) {
        throw_type_error(scope, &format!("String.prototype.{method} called on null or undefined"));
        return None;
    }
    Some(args.this().into())
}

/// `String.prototype.localeCompare(that, locales, options)`。
fn string_locale_compare_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(receiver) = string_receiver(scope, &args, "localeCompare") else { return; };
    forward_with_defaults(scope, &args, &mut rv, receiver, 1, None, "String.prototype.localeCompare");
}

/// `String.prototype.toLocaleUpperCase(locales)`。
fn string_to_locale_upper_case_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(receiver) = string_receiver(scope, &args, "toLocaleUpperCase") else { return; };
    forward_with_defaults(scope, &args, &mut rv, receiver, 0, None, "String.prototype.toLocaleUpperCase");
}

/// `String.prototype.toLocaleLowerCase(locales)`。
fn string_to_locale_lower_case_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(receiver) = string_receiver(scope, &args, "toLocaleLowerCase") else { return; };
    forward_with_defaults(scope, &args, &mut rv, receiver, 0, None, "String.prototype.toLocaleLowerCase");
}
