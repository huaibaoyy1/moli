use crate::util::{
    call_script_visible_function, define_v8_array_data_property, get_private_value,
    set_private_value, v8_string, v8str,
};
use crate::webidl;
use anyhow::{Result, anyhow};
use moli_webapi_declare::WebApiObject;

use super::bindings::{
    ConstructorApplyArgs, ConstructorConstructArgs, ReflectIntrinsics, callback_data,
    replace_constructor_natively,
};
use super::overrides::current_date_locale_overrides;

mod locales;
pub(super) use locales::{LocaleIntrinsics, defer_locale_list};

const INTL_DEFAULT_LOCALE_SLOT: &str = "__moliIntlDefaultLocale";

/// 所有在省略 locales 时使用默认 locale 的 Intl 构造器；`Intl.Locale` 必须显式传标签，不在其列。
/// 当前 V8 缺少的构造器在安装时跳过。
const INTL_CONSTRUCTORS: &[&str] = &["Collator", "DateTimeFormat", "DisplayNames", "DurationFormat", "ListFormat", "NumberFormat", "PluralRules", "RelativeTimeFormat", "Segmenter"];

#[derive(Clone, Copy, WebApiObject, webidl::WebIdlDictionary)]
#[webapi(plain, data_properties)]
struct IntlConstructorData<'s> {
    #[webidl(required)]
    reflect: v8::Local<'s, v8::Function>,
    #[webidl(required)]
    uses_timezone: bool,
    #[webidl(required)]
    canonicalize_locales: v8::Local<'s, v8::Function>,
    #[webidl(required)]
    supported_locales: v8::Local<'s, v8::Function>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct IntlConstructorHandler<'s> {
    apply_data: IntlConstructorData<'s>,
    construct_data: IntlConstructorData<'s>,
    #[webapi(method, length = 3, callback = intl_constructor_proxy_apply_callback, data = self.apply_data)]
    apply: (),
    #[webapi(method, length = 3, callback = intl_constructor_proxy_construct_callback, data = self.construct_data)]
    construct: (),
}

#[derive(WebApiObject)]
#[webapi(fragment)]
struct IntlResolvedOptionsDeclaration<'s> {
    original: v8::Local<'s, v8::Function>,
    #[webapi(method, length = 0, callback = intl_resolved_options_callback, data = self.original)]
    resolved_options: (),
}

#[derive(Clone, Copy, WebApiObject, webidl::WebIdlDictionary)]
#[webapi(plain, data_properties)]
struct TimezoneOptionsData<'s> {
    #[webidl(required)]
    original: v8::Local<'s, v8::Object>,
    #[webidl(required)]
    timezone: v8::Local<'s, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct TimezoneOptionsHandler<'s> {
    data: TimezoneOptionsData<'s>,
    #[webapi(method, length = 3, callback = intl_datetime_options_get_callback, data = self.data)]
    get: (),
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct DefaultTimezoneOptions<'s> {
    time_zone: v8::Local<'s, v8::Value>,
}

pub(super) fn install_intl_default_override_constructors<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    // Chromium changes ICU's process-wide default and notifies every isolate.
    // Moli can host independently configured targets in one renderer process,
    // so a process-global ICU mutation would leak one target's emulation into
    // another. Keep the override context-local; native locale matching tries
    // the page's canonical requests before our fallback, and explicit timeZone
    // values win. The locale adapter is lazy to preserve native getter order.
    let Some(intl_value) = global.get(scope, v8str(scope, "Intl").into()) else {
        return Ok(());
    };
    let Ok(intl) = v8::Local::<v8::Object>::try_from(intl_value) else {
        return Ok(());
    };
    let Some(reflect) = ReflectIntrinsics::from_global(scope, global) else {
        return Ok(());
    };
    let canonicalize = intl
        .get(scope, v8str(scope, "getCanonicalLocales").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
        .ok_or_else(|| anyhow!("missing native Intl.getCanonicalLocales"))?;
    for &name in INTL_CONSTRUCTORS {
        let key = v8str(scope, name);
        let Some(original_value) = intl.get(scope, key.into()) else {
            continue;
        };
        let Ok(original) = v8::Local::<v8::Function>::try_from(original_value) else {
            continue;
        };
        if let Some(prototype) = original
            .get(scope, v8str(scope, "prototype").into())
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        {
            install_intl_resolved_options_override(scope, prototype)?;
        }
        let uses_timezone = name == "DateTimeFormat";
        let supported = original
            .get(scope, v8str(scope, "supportedLocalesOf").into())
            .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
            .ok_or_else(|| anyhow!("missing native Intl.{name}.supportedLocalesOf"))?;
        if uses_timezone {
            locales::retain_date_locale_intrinsics(
                scope,
                global,
                LocaleIntrinsics::new(canonicalize, supported),
            )?;
        }
        let handler = IntlConstructorHandler::new(
            IntlConstructorData::new(reflect.apply, uses_timezone, canonicalize, supported),
            IntlConstructorData::new(reflect.construct, uses_timezone, canonicalize, supported),
        )
        .bind(scope)?;
        let prototype = original
            .get(scope, v8str(scope, "prototype").into())
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
            .ok_or_else(|| anyhow!("missing native Intl.{name}.prototype"))?;
        if uses_timezone {
            retain_date_time_format(scope, global, original, prototype);
        }
        replace_constructor_natively(scope, intl, key, original, prototype, handler)?;
    }
    Ok(())
}

fn install_intl_resolved_options_override<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    prototype: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let key = v8str(scope, "resolvedOptions");
    let Some(original) = prototype.get(scope, key.into()) else {
        return Ok(());
    };
    let Ok(original) = v8::Local::<v8::Function>::try_from(original) else {
        return Ok(());
    };
    IntlResolvedOptionsDeclaration::new(original).initialize(scope, prototype)?;
    Ok(())
}

fn intl_constructor_proxy_apply_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(data) = callback_data::<IntlConstructorData>(scope, args.data()) else {
        return;
    };
    let Some(args) = webidl::parse_args::<ConstructorApplyArgs>(scope, &args) else {
        return;
    };
    let locale_list = apply_intl_constructor_defaults(scope, args.arguments, data);
    let invoke_args = [args.target, args.receiver, args.arguments.into()];
    let receiver = v8::undefined(scope);
    if let Some(result) = call_script_visible_function(
        scope,
        data.reflect,
        receiver.into(),
        &invoke_args,
        "invoke Intl constructor through Reflect.apply",
    ) {
        tag_intl_default_locale(scope, result, locale_list);
        rv.set(result);
    }
}

fn intl_constructor_proxy_construct_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(data) = callback_data::<IntlConstructorData>(scope, args.data()) else {
        return;
    };
    let Some(args) = webidl::parse_args::<ConstructorConstructArgs>(scope, &args) else {
        return;
    };
    let locale_list = apply_intl_constructor_defaults(scope, args.arguments, data);
    let invoke_args = [args.target, args.arguments.into(), args.new_target];
    let receiver = v8::undefined(scope);
    if let Some(result) = call_script_visible_function(
        scope,
        data.reflect,
        receiver.into(),
        &invoke_args,
        "invoke Intl constructor through Reflect.construct",
    ) {
        tag_intl_default_locale(scope, result, locale_list);
        rv.set(result);
    }
}

/// 给 Intl 构造实参补本 Realm 的默认 locale 与时区；返回用于标记 resolvedOptions 默认身份的来源：
/// 字符串表示页面省略了 locales，对象是延迟列表（只有页面请求全部不受支持时才带默认标记）。
fn apply_intl_constructor_defaults<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    arguments: v8::Local<'s, v8::Array>,
    data: IntlConstructorData<'s>,
) -> Option<v8::Local<'s, v8::Value>> {
    let (locale_override, timezone_override) = current_date_locale_overrides(scope);
    let locale_list = locale_override.as_deref().and_then(|locale| {
        // The trap array is internal and dense. Reading beyond its
        // length would incorrectly consult the page's Array.prototype.
        let original = if arguments.length() == 0 {
            v8::undefined(scope).into()
        } else {
            arguments.get_index(scope, 0)?
        };
        // 页面省略 locales 时直接传默认标签字符串：结果与默认 locale 相同，且不必为每次构造
        // 规范化/匹配一遍列表；resolvedOptions 仍按这个字符串标记默认身份。
        if original.is_undefined() {
            let tag: v8::Local<v8::Value> = v8_string(scope, locale)?.into();
            define_v8_array_data_property(scope, arguments, 0, tag)?;
            return Some(tag);
        }
        let list = locales::defer_locale_list(
            scope,
            original,
            locale,
            LocaleIntrinsics::new(data.canonicalize_locales, data.supported_locales),
        )?;
        define_v8_array_data_property(scope, arguments, 0, list.into())?;
        Some(list.into())
    });
    if data.uses_timezone
        && let Some(timezone) = timezone_override.as_deref()
        && let Some(options) = intl_datetime_options_with_default_timezone(
            scope,
            (arguments.length() > 1)
                .then(|| arguments.get_index(scope, 1))
                .flatten(),
            timezone,
        )
    {
        let _ = define_v8_array_data_property(scope, arguments, 1, options);
    }
    locale_list
}

fn tag_intl_default_locale<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    result: v8::Local<'s, v8::Value>,
    locale_list: Option<v8::Local<'s, v8::Value>>,
) {
    // Supplying the emulated default as an explicit locale can minimize a
    // service's resolved tag (for example Collator may report `fr`). ICU's
    // overridden default, and therefore Chromium, retains `fr-FR`. Tag the
    // instance so resolvedOptions can expose that same default identity.
    let Some(source) = locale_list else { return; };
    let locale = if source.is_string() {
        Some(source)
    } else {
        v8::Local::<v8::Object>::try_from(source).ok().and_then(|list| get_private_value(scope, list, locales::DEFAULT_LOCALE_SLOT))
    };
    if let Some(locale) = locale
        && let Ok(instance) = v8::Local::<v8::Object>::try_from(result)
    {
        set_private_value(scope, instance, INTL_DEFAULT_LOCALE_SLOT, locale);
    }
}

pub(super) fn intl_date_locales_with_default<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    original: v8::Local<'s, v8::Value>,
    locale: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    // 页面省略 locales 时传字符串，结果相同且省去列表规范化。
    if original.is_undefined() {
        return v8_string(scope, locale).map(Into::into);
    }
    locales::defer_date_locale_list(scope, original, locale).map(Into::into)
}

fn intl_resolved_options_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok(original) = v8::Local::<v8::Function>::try_from(args.data()) else {
        rv.set_undefined();
        return;
    };
    let Some(result) = call_script_visible_function(
        scope,
        original,
        args.this().into(),
        &[],
        "Intl resolvedOptions",
    ) else {
        return;
    };
    let Ok(options) = v8::Local::<v8::Object>::try_from(result) else {
        rv.set(result);
        return;
    };
    if let Some(locale) = get_private_value(scope, args.this(), INTL_DEFAULT_LOCALE_SLOT) {
        let _ = options.set(scope, v8str(scope, "locale").into(), locale);
    }
    rv.set(options.into());
}

pub(super) fn intl_datetime_options_with_default_timezone<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    original: Option<v8::Local<'s, v8::Value>>,
    timezone: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(original) = original.filter(|value| !value.is_undefined()) {
        if original.is_null() {
            // Native code owns when null throws (an invalid Date, for example,
            // returns before consulting options). Other primitives are boxed
            // by CoerceOptionsToObject and must receive the default too.
            return Some(original);
        }
        let original = original.to_object(scope)?;
        // Do not inspect `timeZone` here. Reading it before V8 processes the
        // remaining options changes observable getter/Proxy ordering and can
        // read an explicit accessor twice. The transparent proxy supplies the
        // default exactly when V8 performs its ordinary [[Get]]. Do not use
        // the page's object as the Proxy target: substituting a default for a
        // frozen own `timeZone: undefined` would violate Proxy [[Get]]'s
        // SameValue invariant. The empty target has no such own properties;
        // callback data retains the original object only for forwarding reads.
        let target = v8::Object::new(scope);
        let timezone = v8_string(scope, timezone)?;
        let handler =
            TimezoneOptionsHandler::new(TimezoneOptionsData::new(original, timezone.into()))
                .bind(scope)
                .ok()?;
        return v8::Proxy::new(scope, target, handler).map(Into::into);
    }
    let timezone = v8_string(scope, timezone)?;
    DefaultTimezoneOptions::new(timezone.into())
        .bind(scope)
        .ok()
        .map(Into::into)
}

fn intl_datetime_options_get_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(data) = callback_data::<TimezoneOptionsData>(scope, args.data()) else {
        return;
    };
    let key = args.get(1);
    // The outer proxy is an implementation detail. Forward with the page's
    // original options object as receiver so an accessor observes exactly the
    // same `this` value it would have seen without emulation.
    let Some(value) = data.original.get(scope, key) else {
        return;
    };
    if key.strict_equals(v8str(scope, "timeZone").into()) && value.is_undefined() {
        rv.set(data.timezone);
    } else {
        rv.set(value);
    }
}

const ORIGINAL_DATE_TIME_FORMAT_SLOT: &str = "__moliOriginalDateTimeFormat";
const DATE_TIME_FORMAT_FORMAT_GETTER_SLOT: &str = "__moliDateTimeFormatFormatGetter";
const DATE_LOCALE_FORMATTER_SLOTS: [&str; 3] = ["__moliDateToLocaleStringFormat", "__moliDateToLocaleDateStringFormat", "__moliDateToLocaleTimeStringFormat"];

/// `Date.prototype.toLocale*` 无参调用对应的格式器种类：按 ECMA-402 ToDateTimeOptions 补的默认字段。
#[derive(Clone, Copy)]
pub(super) enum DateLocaleFormat {
    DateTime = 0,
    Date = 1,
    Time = 2,
}

/// 安装期保存原始 `Intl.DateTimeFormat` 与原型上 `format` 的 getter，供快路径使用；
/// 之后页面替换全局构造器或原型 getter 都影响不到它们。只在安装期调用，失败时快路径自动不可用。
fn retain_date_time_format<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>, original: v8::Local<'s, v8::Function>, prototype: v8::Local<'s, v8::Object>) {
    set_private_value(scope, global, ORIGINAL_DATE_TIME_FORMAT_SLOT, original.into());
    let key = v8str(scope, "format");
    if let Some(descriptor) = prototype.get_own_property_descriptor(scope, key.into()).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        && let Some(getter) = descriptor.get(scope, v8str(scope, "get").into()).filter(|value| value.is_function())
    {
        set_private_value(scope, global, DATE_TIME_FORMAT_FORMAT_GETTER_SLOT, getter);
    }
}

/// 返回本 Realm 缓存的原生 `format` 函数，等价于无参调用对应的 `Date.prototype.toLocale*`。
///
/// V8 只在 locales 为 undefined/字符串且 options 为 undefined 时复用缓存格式器，而补默认时区必须传
/// options，所以这里用原始构造器按“本 Realm locale + 默认字段 + 时区”建一次格式器并缓存（每次省约 100 微秒）。
/// options 是无原型对象，页面在 `Object.prototype` 上的 getter 观察不到。返回 None 时调用方走通用路径。
pub(super) fn cached_date_locale_formatter<'s>(scope: &mut v8::PinScope<'s, '_>, kind: DateLocaleFormat) -> Option<v8::Local<'s, v8::Function>> {
    let global = scope.get_current_context().global(scope);
    let slot = DATE_LOCALE_FORMATTER_SLOTS[kind as usize];
    if let Some(cached) = get_private_value(scope, global, slot) {
        return v8::Local::<v8::Function>::try_from(cached).ok();
    }
    let constructor = v8::Local::<v8::Function>::try_from(get_private_value(scope, global, ORIGINAL_DATE_TIME_FORMAT_SLOT)?).ok()?;
    let getter = v8::Local::<v8::Function>::try_from(get_private_value(scope, global, DATE_TIME_FORMAT_FORMAT_GETTER_SLOT)?).ok()?;
    let (locale, timezone) = current_date_locale_overrides(scope);
    let fields: &[&'static str] = match kind {
        DateLocaleFormat::DateTime => &["year", "month", "day", "hour", "minute", "second"],
        DateLocaleFormat::Date => &["year", "month", "day"],
        DateLocaleFormat::Time => &["hour", "minute", "second"],
    };
    let null = v8::null(scope).into();
    let options = v8::Object::with_prototype_and_properties(scope, null, &[], &[]);
    let numeric = v8_string(scope, "numeric")?;
    for &field in fields {
        options.create_data_property(scope, v8str(scope, field).into(), numeric.into())?;
    }
    if let Some(timezone) = timezone.as_deref() {
        let zone = v8_string(scope, timezone)?;
        options.create_data_property(scope, v8str(scope, "timeZone").into(), zone.into())?;
    }
    let locales: v8::Local<v8::Value> = match locale.as_deref() {
        Some(locale) => v8_string(scope, locale)?.into(),
        None => v8::undefined(scope).into(),
    };
    let instance = constructor.new_instance(scope, &[locales, options.into()])?;
    let format = call_script_visible_function(scope, getter, instance.into(), &[], "read native Intl.DateTimeFormat format")?;
    let format = v8::Local::<v8::Function>::try_from(format).ok()?;
    set_private_value(scope, global, slot, format.into());
    Some(format)
}
