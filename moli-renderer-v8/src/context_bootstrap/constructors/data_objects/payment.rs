//! `PaymentRequest` 与 `PresentationRequest`：没有支付处理程序和投屏设备时的结果。

use super::media_element::throw_plain;
use super::*;

const METHODS: &str = "PaymentRequest::methods";
const SHOWN: &str = "PaymentRequest::shown";

/// 读取必填成员的原值；缺少时抛 TypeError，`prefix` 是外层字典的报错前缀。
fn required<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, prefix: &str, dictionary: &str, name: &'static str) -> Option<v8::Local<'s, v8::Value>> {
    let value = member(scope, object, name)?;
    if value.is_none() { throw_type_error(scope, &format!("{prefix}Failed to read the '{name}' property from '{dictionary}': Required member is undefined.")); }
    value
}

/// 把值视为字典；不是对象时抛 TypeError。null 与 undefined 视为空字典。
fn dictionary<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, prefix: &str, name: &str) -> Option<v8::Local<'s, v8::Object>> {
    if value.is_null_or_undefined() { let null = v8::null(scope).into(); return Some(v8::Object::with_prototype_and_properties(scope, null, &[], &[])); }
    let object = v8::Local::<v8::Object>::try_from(value).ok();
    if object.is_none() { throw_type_error(scope, &format!("{prefix}The provided value is not of type '{name}'.")); }
    object
}

/// 转换 `PaymentItem`，返回币种与金额。
fn payment_item<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, prefix: &str, name: &str) -> Option<(String, String)> {
    let item = dictionary(scope, value, prefix, name)?;
    let amount = required(scope, item, prefix, name, "amount")?;
    let inner = format!("{prefix}Failed to read the 'amount' property from '{name}': ");
    let amount = dictionary(scope, amount, &inner, "PaymentCurrencyAmount")?;
    let currency = required(scope, amount, &inner, "PaymentCurrencyAmount", "currency")?.to_string(scope)?.to_rust_string_lossy(scope);
    let value = required(scope, amount, &inner, "PaymentCurrencyAmount", "value")?.to_string(scope)?.to_rust_string_lossy(scope);
    required(scope, item, prefix, name, "label")?.to_string(scope)?;
    Some((currency, value))
}

/// 校验币种与金额写法；`label` 是报错中的位置名。
fn check_amount(scope: &mut v8::PinScope<'_, '_>, (currency, value): &(String, String), label: &str) -> Option<()> {
    if currency.len() != 3 || !currency.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        throw_range_error(scope, &format!("'{currency}' is not a valid ISO 4217 currency code, should be well-formed 3-letter alphabetic code."));
        return None;
    }
    let digits = value.strip_prefix('-').unwrap_or(value);
    let (whole, fraction) = digits.split_once('.').map_or((digits, None), |(whole, fraction)| (whole, Some(fraction)));
    let numeric = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if !numeric(whole) || !fraction.is_none_or(numeric) {
        throw_type_error(scope, &format!("'{value}' is not a valid amount format for {label}"));
        return None;
    }
    Some(())
}

/// 支付方式标识是否合法：HTTPS 地址，或由小写字母、数字与连字符组成的标准名称。
fn is_method_identifier(identifier: &str) -> bool {
    if let Ok(url) = url::Url::parse(identifier) { return url.scheme() == "https" && url.username().is_empty() && url.password().is_none(); }
    !identifier.is_empty() && identifier.split('-').all(|part| part.bytes().next().is_some_and(|byte| byte.is_ascii_lowercase()) && part.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()))
}

/// `new PaymentRequest(methods, details, options)`：先转换全部参数，再校验内容。
pub(super) fn construct_payment<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    const DETAILS: &str = "PaymentDetailsInit";
    const OPTIONS: &str = "PaymentOptions";
    let mut methods = Vec::new();
    for value in iterable_values(scope, args.get(0), "The provided value cannot be converted to a sequence.")? {
        let method = dictionary(scope, value, "", "PaymentMethodData")?;
        methods.push(required(scope, method, "", "PaymentMethodData", "supportedMethods")?.to_string(scope)?.to_rust_string_lossy(scope));
    }
    let details = dictionary(scope, args.get(1), "", DETAILS)?;
    let mut items = Vec::new();
    if let Some(list) = member(scope, details, "displayItems")? {
        for value in iterable_values(scope, list, "Failed to read the 'displayItems' property from 'PaymentDetailsBase': The provided value cannot be converted to a sequence.")? {
            items.push((payment_item(scope, value, "Failed to read the 'displayItems' property from 'PaymentDetailsBase': ", "PaymentItem")?, "display items"));
        }
    }
    let mut selected_option = None;
    if let Some(list) = member(scope, details, "shippingOptions")? {
        const PREFIX: &str = "Failed to read the 'shippingOptions' property from 'PaymentDetailsBase': ";
        for value in iterable_values(scope, list, "Failed to read the 'shippingOptions' property from 'PaymentDetailsBase': The provided value cannot be converted to a sequence.")? {
            items.push((payment_item(scope, value, PREFIX, "PaymentShippingOption")?, "shippingOptions"));
            let option = v8::Local::<v8::Object>::try_from(value).ok()?;
            let id = required(scope, option, PREFIX, "PaymentShippingOption", "id")?.to_string(scope)?;
            if member(scope, option, "selected")?.is_some_and(|selected| selected.boolean_value(scope)) { selected_option = Some(id); }
        }
    }
    let id = match member(scope, details, "id")? { Some(id) => id.to_string(scope)?.to_rust_string_lossy(scope), None => String::new() };
    let total = match member(scope, details, "total")? { Some(total) => Some(payment_item(scope, total, "Failed to read the 'total' property from 'PaymentDetailsInit': ", "PaymentItem")?), None => None };
    let options = dictionary_object(scope, args.get(2), OPTIONS)?;
    let mut read = |name: &'static str, kind: Kind| match options { Some(options) => read_member(scope, options, OPTIONS, name, kind), None => Some(None) };
    for name in ["requestPayerEmail", "requestPayerName", "requestPayerPhone"] { read(name, Kind::Boolean)?; }
    let shipping = read("requestShipping", Kind::Boolean)?.is_some_and(|value| value.is_true());
    let shipping_type = read("shippingType", Kind::Enum("PaymentShippingType", &["shipping", "delivery", "pickup"]))?;

    if methods.is_empty() { throw_type_error(scope, "At least one payment method is required"); return None; }
    if methods.iter().any(|method| !is_method_identifier(method)) { throw_range_error(scope, "Invalid payment method identifier format"); return None; }
    let Some(total) = total else { throw_type_error(scope, "required member details is undefined."); return None };
    check_amount(scope, &total, "total")?;
    if total.1.starts_with('-') { throw_type_error(scope, "Total amount value should be non-negative"); return None; }
    for (item, label) in &items { check_amount(scope, item, label)?; }

    let this = args.this();
    initialize_instance(scope, this, "PaymentRequest");
    let id = if id.is_empty() { crate::context_bootstrap::crypto::random_uuid().ok()? } else { id };
    let null: v8::Local<v8::Value> = v8::null(scope).into();
    let id = text_value(scope, &id);
    let methods = text_value(scope, &methods.join("\n"));
    let option = selected_option.filter(|_| shipping).map_or(null, Into::into);
    let shipping_type = if shipping { shipping_type.unwrap_or_else(|| v8str(scope, "shipping").into()) } else { null };
    for (key, value) in [("PaymentRequest::id", id), (METHODS, methods), ("PaymentRequest::shippingAddress", null), ("PaymentRequest::shippingOption", option), ("PaymentRequest::shippingType", shipping_type)] {
        set_bulk_value(scope, this, key, value);
    }
    Some(())
}

/// `PaymentRequest` 的实例方法；没有支付处理程序，所有方式都不可用。
pub(super) fn call_payment<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    match method {
        "canMakePayment" | "hasEnrolledInstrument" => return Some(v8::Boolean::new(scope, false).into()),
        "abort" => throw_dom_exception_value(scope, "No show() or retry() in progress, so nothing to abort", "InvalidStateError"),
        "show" if bulk_value(scope, this, SHOWN).is_some() => throw_dom_exception_value(scope, "Already called show() once", "InvalidStateError"),
        "show" => {
            let shown = v8::Boolean::new(scope, true).into();
            set_bulk_value(scope, this, SHOWN, shown);
            let methods = bulk_value(scope, this, METHODS).map(|methods| methods.to_rust_string_lossy(scope)).unwrap_or_default();
            let names = methods.lines().map(|name| format!("\"{name}\"")).collect::<Vec<_>>();
            let mut message = if names.len() == 1 { format!("The payment method {} is not supported.", names[0]) } else { format!("The payment methods {} are not supported.", names.join(", ")) };
            for name in names.iter().filter(|name| name.starts_with("\"https:")) { message += &format!(" Unable to download payment manifest {name}."); }
            throw_plain(scope, &message, "NotSupportedError");
        }
        _ => return Some(v8::undefined(scope).into()),
    }
    None
}

/// `new PresentationRequest(url)` 与 `new PresentationRequest(urls)`；没有可用协议的地址时抛错。
pub(super) fn construct_presentation<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let mut urls = Vec::new();
    // 能迭代的对象按地址列表处理，其余转成一个地址。
    let iterable = match v8::Local::<v8::Object>::try_from(args.get(0)) {
        Ok(object) => { let symbol = v8::Symbol::get_iterator(scope); !object.get(scope, symbol.into())?.is_null_or_undefined() }
        Err(_) => false,
    };
    if iterable {
        for value in iterable_values(scope, args.get(0), "The provided value cannot be converted to a sequence.")? { urls.push(value.to_string(scope)?.to_rust_string_lossy(scope)); }
    } else {
        urls.push(args.get(0).to_string(scope)?.to_rust_string_lossy(scope));
    }
    let base = crate::context_bootstrap::css_stylesheet_runtime::constructor_document_base_url(scope, None);
    let mut usable = 0;
    for raw in &urls {
        let Ok(url) = url::Url::options().base_url(base.as_ref()).parse(raw) else {
            throw_dom_exception_value(scope, &format!("'{raw}' can't be resolved to a valid URL."), "SyntaxError");
            return None;
        };
        if matches!(url.scheme(), "http" | "https" | "cast" | "cast-dial" | "remote-playback") { usable += 1; }
    }
    if usable == 0 { throw_dom_exception_value(scope, "An empty sequence of URLs is not supported.", "NotSupportedError"); return None; }
    initialize_instance(scope, args.this(), "PresentationRequest");
    Some(())
}

/// `PresentationRequest` 的方法；没有投屏设备。
pub(super) fn call_presentation<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    match method {
        "start" => throw_dom_exception_value(scope, "PresentationRequest::start() requires user gesture.", "InvalidAccessError"),
        "reconnect" => {
            if !require_arguments(scope, args, 1) { return None; }
            args.get(0).to_string(scope)?;
            throw_plain(scope, "Route not found", "NotFoundError");
        }
        "getAvailability" => {
            let availability = new_instance(scope, "PresentationAvailability")?;
            let value = v8::Boolean::new(scope, false).into();
            set_bulk_value(scope, availability, "PresentationAvailability::value", value);
            return Some(availability.into());
        }
        _ => return Some(v8::undefined(scope).into()),
    }
    None
}

#[cfg(test)]
mod tests {
    use super::is_method_identifier;

    #[test]
    fn payment_method_identifiers_follow_the_standard_syntax() {
        for valid in ["x", "basic-card", "secure-payment-confirmation", "https://a.com/x"] { assert!(is_method_identifier(valid), "{valid}"); }
        for invalid in ["", "http://a.com/x", "Basic", "-a", "a-", "1a", "https://u:p@a.com/"] { assert!(!is_method_identifier(invalid), "{invalid}"); }
    }
}
