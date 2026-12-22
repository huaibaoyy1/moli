//! CSS 数学值（`CSSMathSum` 等）的构造、类型与序列化，以及 `CSS.px()` 等单位工厂。
//!
//! shortcut: 只实现构造、`type()` 与 `toString()`；页面需要 `add()`、`to()` 等换算时再补运算。

use super::values::*;
use super::*;
use crate::util::v8str;
use crate::web_api_interfaces;
use crate::context_bootstrap::bulk_surface::{bulk_value, set_bulk_value};

/// `CSS` 命名空间的方法，顺序与 Chrome 154 相同；除三个普通方法外都是单位工厂，单位名为其小写形式。
const NAMESPACE_MEMBERS: &[&str] = &[
    "Hz", "Q", "cap", "ch", "cm", "cqb", "cqh", "cqi", "cqmax", "cqmin", "cqw", "deg", "dpcm", "dpi", "dppx", "dvb",
    "dvh", "dvi", "dvmax", "dvmin", "dvw", "em", "escape", "ex", "fr", "grad", "ic", "in", "kHz", "lh", "lvb", "lvh",
    "lvi", "lvmax", "lvmin", "lvw", "mm", "ms", "number", "pc", "percent", "pt", "px", "rad", "rcap", "rch", "registerProperty", "rem",
    "rex", "ric", "rlh", "s", "supports", "svb", "svh", "svi", "svmax", "svmin", "svw", "turn", "vb", "vh", "vi", "vmax",
    "vmin", "vw", "x",
];

/// 每种类型的指数，顺序与 `CSSNumericType` 字典一致，最后一项是百分比。
const BASE_TYPES: [&str; 7] = ["length", "angle", "time", "frequency", "resolution", "flex", "percent"];
const PERCENT: usize = 6;

#[derive(Clone, Copy, Default, Eq, PartialEq)]
struct NumericType {
    exponents: [i32; 7],
    percent_hint: Option<usize>,
}

impl NumericType {
    /// 单位对应的类型；`number` 没有任何指数。
    fn of_unit(unit: &str) -> Self {
        let base = match unit {
            "number" => return Self::default(),
            "percent" => PERCENT,
            "deg" | "grad" | "rad" | "turn" => 1,
            "s" | "ms" => 2,
            "hz" | "khz" => 3,
            "dpi" | "dpcm" | "dppx" | "x" => 4,
            "fr" => 5,
            _ => 0,
        };
        let mut result = Self::default();
        result.exponents[base] = 1;
        result
    }

    /// 把百分比并入 `base` 类型，并记录提示。
    fn with_hint(mut self, base: usize) -> Self {
        self.exponents[base] += std::mem::take(&mut self.exponents[PERCENT]);
        self.percent_hint = Some(base);
        self
    }

    /// 相加时的结果类型；不相容返回 `None`。
    fn add(self, other: Self) -> Option<Self> {
        let hint = match (self.percent_hint, other.percent_hint) {
            (Some(left), Some(right)) if left != right => return None,
            (left, right) => left.or(right),
        };
        let (left, right) = match hint { Some(base) => (self.with_hint(base), other.with_hint(base)), None => (self, other) };
        if left.exponents == right.exponents { return Some(left); }
        if left.exponents[PERCENT] == 0 && right.exponents[PERCENT] == 0 { return None; }
        (0..PERCENT).filter(|&base| left.exponents[base] != 0 || right.exponents[base] != 0).map(|base| (left.with_hint(base), right.with_hint(base))).find(|(left, right)| left.exponents == right.exponents).map(|(left, _)| left)
    }

    /// 相乘时的结果类型；百分比提示冲突返回 `None`。
    fn multiply(self, other: Self) -> Option<Self> {
        let hint = match (self.percent_hint, other.percent_hint) {
            (Some(left), Some(right)) if left != right => return None,
            (left, right) => left.or(right),
        };
        let (mut left, right) = match hint { Some(base) => (self.with_hint(base), other.with_hint(base)), None => (self, other) };
        left.exponents.iter_mut().zip(right.exponents).for_each(|(left, right)| *left += right);
        Some(left)
    }

    fn invert(mut self) -> Self {
        self.exponents.iter_mut().for_each(|value| *value = -*value);
        self
    }
}

/// 数学值的运算种类，与接口一一对应。
fn operator_of(interface: &str) -> Option<&'static str> {
    Some(match interface {
        "CSSMathSum" => "sum",
        "CSSMathProduct" => "product",
        "CSSMathMin" => "min",
        "CSSMathMax" => "max",
        "CSSMathNegate" => "negate",
        "CSSMathInvert" => "invert",
        "CSSMathClamp" => "clamp",
        _ => return None,
    })
}

/// 创建 `CSSUnitValue`；`unit` 必须是小写的合法单位名。
pub(in crate::context_bootstrap) fn new_css_unit_value<'s>(scope: &mut v8::PinScope<'s, '_>, value: f64, unit: &str) -> v8::Local<'s, v8::Object> {
    CssUnitValueObjectDeclaration::new(value, unit.to_owned()).bind(scope).expect("CSSUnitValue declaration should bind")
}

/// 按 `(double or CSSNumericValue)` 转换参数；数字变成无单位值，失败时返回 WebIDL 错误。
fn numeric_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, context: webidl::Context) -> Result<v8::Local<'s, v8::Object>, webidl::WebIdlError> {
    if let Ok(object) = v8::Local::<v8::Object>::try_from(value) && web_api_interfaces::CSSNumericValue::is_instance(scope, object) { return Ok(object); }
    let number = webidl::convert::<webidl::Double>(scope, value, context)?.0;
    Ok(new_css_unit_value(scope, number, "number"))
}

/// 取数学值的运算种类与全部子项；`value` 不是数学值时返回 `None`。
fn math_parts<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Object>) -> Option<(String, Vec<v8::Local<'s, v8::Object>>)> {
    let operator = bulk_value(scope, value, "CSSMathValue::operator")?.to_rust_string_lossy(scope);
    let keys: &[&str] = match operator.as_str() {
        "clamp" => &["CSSMathClamp::lower", "CSSMathClamp::value", "CSSMathClamp::upper"],
        "negate" => &["CSSMathNegate::value"],
        "invert" => &["CSSMathInvert::value"],
        "sum" => &["CSSMathSum::values"],
        "product" => &["CSSMathProduct::values"],
        "min" => &["CSSMathMin::values"],
        _ => &["CSSMathMax::values"],
    };
    let mut children = Vec::new();
    for key in keys {
        let child = v8::Local::<v8::Object>::try_from(bulk_value(scope, value, key)?).ok()?;
        if key.ends_with("::values") {
            let length = bulk_value(scope, child, "CSSNumericArray::length")?.uint32_value(scope)?;
            for index in 0..length { children.push(v8::Local::<v8::Object>::try_from(child.get_index(scope, index)?).ok()?); }
        } else {
            children.push(child);
        }
    }
    Some((operator, children))
}

fn combined_type(operator: &str, types: impl IntoIterator<Item = NumericType>) -> Option<NumericType> {
    let mut types = types.into_iter();
    let first = types.next()?;
    match operator {
        "product" => types.try_fold(first, NumericType::multiply),
        "invert" => Some(first.invert()),
        _ => types.try_fold(first, NumericType::add),
    }
}

/// 递归计算数值的类型；构造时已校验，因此内部对象总能得到结果。
fn numeric_type<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Object>) -> Option<NumericType> {
    if let Some(unit) = css_unit_value_unit(scope, value) { return Some(NumericType::of_unit(&unit)); }
    let (operator, children) = math_parts(scope, value)?;
    let types = children.into_iter().map(|child| numeric_type(scope, child)).collect::<Option<Vec<_>>>()?;
    combined_type(&operator, types)
}

/// 构造 `interface` 指定的数学值；类型不相容抛 TypeError，没有参数抛 SyntaxError。返回是否由本函数处理。
pub(in crate::context_bootstrap) fn construct_css_math_value<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str) -> bool {
    let Some(operator) = operator_of(interface) else { return false };
    let limit = match operator { "negate" | "invert" => 1, "clamp" => 3, _ => args.length() };
    if limit == 0 {
        crate::context_bootstrap::throw_dom_exception_value(scope, "Arguments can't be empty", "SyntaxError");
        return true;
    }
    let mut values = Vec::with_capacity(limit as usize);
    for index in 0..limit {
        match numeric_argument(scope, args.get(index), webidl::Context::argument("CSSMathValue", index as usize + 1)) {
            Ok(value) => values.push(value),
            Err(error) => { webidl::throw_error(scope, &error); return true; }
        }
    }
    let types = values.iter().map(|value| numeric_type(scope, *value)).collect::<Option<Vec<_>>>();
    if types.and_then(|types| combined_type(operator, types)).is_none() {
        throw_type_error(scope, "Incompatible types");
        return true;
    }
    let this = args.this();
    let _ = web_api_interfaces::initialize(scope, this, interface);
    set_bulk_value(scope, this, "CSSMathValue::operator", v8str(scope, operator).into());
    match operator {
        "clamp" => for (name, value) in ["lower", "value", "upper"].into_iter().zip(values) { set_bulk_value(scope, this, &format!("{interface}::{name}"), value.into()); },
        "negate" | "invert" => set_bulk_value(scope, this, &format!("{interface}::value"), values[0].into()),
        _ => {
            let Some(array) = crate::context_bootstrap::constructors::new_interface_object(scope, "CSSNumericArray") else { return true };
            for (index, value) in values.iter().enumerate() {
                let key = v8::Integer::new_from_unsigned(scope, index as u32).to_string(scope).expect("整数总能转成字符串");
                let _ = array.define_own_property(scope, key.into(), (*value).into(), v8::PropertyAttribute::READ_ONLY | v8::PropertyAttribute::DONT_DELETE);
            }
            let length = v8::Integer::new_from_unsigned(scope, values.len() as u32);
            set_bulk_value(scope, array, "CSSNumericArray::length", length.into());
            set_bulk_value(scope, this, &format!("{interface}::values"), array.into());
        }
    }
    true
}

/// 序列化单位值，百分比与纯数字没有字母单位。
fn unit_text(scope: &mut v8::PinScope<'_, '_>, value: f64, unit: &str) -> String {
    let number = v8::Number::new(scope, value).to_string(scope).map_or_else(|| value.to_string(), |text| text.to_rust_string_lossy(scope));
    match unit { "number" => number, "percent" => format!("{number}%"), _ => format!("{number}{unit}") }
}

/// 序列化数值；`nested` 表示位于其他数学值内，`bare` 表示外层函数已提供括号。不是数值时返回 `None`。
pub(super) fn numeric_text<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Object>, nested: bool, bare: bool) -> Option<String> {
    if let Some(unit) = css_unit_value_unit(scope, value) {
        let number = css_unit_value_number(scope, value).unwrap_or(0.0);
        return Some(unit_text(scope, number, &unit));
    }
    let (operator, children) = math_parts(scope, value)?;
    if matches!(operator.as_str(), "min" | "max" | "clamp") {
        let children = children.into_iter().map(|child| numeric_text(scope, child, true, true)).collect::<Option<Vec<_>>>()?;
        return Some(format!("{operator}({})", children.join(", ")));
    }
    let mut text = match operator.as_str() { "negate" => "-".to_owned(), "invert" => "1 / ".to_owned(), _ => String::new() };
    let (join, inverse, inverse_join) = if operator == "product" { (" * ", "invert", " / ") } else { (" + ", "negate", " - ") };
    for (index, child) in children.into_iter().enumerate() {
        let inner = (index > 0).then(|| math_parts(scope, child)).flatten().filter(|(child_operator, _)| child_operator == inverse).and_then(|(_, children)| children.first().copied());
        if index > 0 { text.push_str(if inner.is_some() { inverse_join } else { join }); }
        text.push_str(&numeric_text(scope, inner.unwrap_or(child), true, false)?);
    }
    Some(if bare { text } else if nested { format!("({text})") } else { format!("calc({text})") })
}

/// `CSSNumericValue.type()`：返回只含非零指数的普通对象；receiver 不是数值时抛 TypeError。
pub(in crate::context_bootstrap) fn css_numeric_value_type_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let this = args.this();
    let numeric = if web_api_interfaces::CSSNumericValue::is_instance(scope, this) { numeric_type(scope, this) } else { None };
    let Some(numeric) = numeric else { throw_type_error(scope, "Illegal invocation"); return };
    let result = v8::Object::new(scope);
    for (name, exponent) in BASE_TYPES.into_iter().zip(numeric.exponents).filter(|(_, exponent)| *exponent != 0) {
        let exponent = v8::Integer::new(scope, exponent);
        let _ = result.create_data_property(scope, v8str(scope, name).into(), exponent.into());
    }
    if let Some(base) = numeric.percent_hint {
        let _ = result.create_data_property(scope, v8str(scope, "percentHint").into(), v8str(scope, BASE_TYPES[base]).into());
    }
    rv.set(result.into());
}

/// 单位工厂的共用回调；`data` 是函数名。
fn unit_factory_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let name = args.data().to_rust_string_lossy(scope);
    if args.length() == 0 {
        throw_type_error(scope, &format!("Failed to execute '{name}' on 'CSS': 1 argument required, but only 0 present."));
        return;
    }
    match webidl::convert::<webidl::Double>(scope, args.get(0), webidl::Context::argument("CSS", 1)) {
        Ok(value) => rv.set(new_css_unit_value(scope, value.0, &name.to_ascii_lowercase()).into()),
        Err(error) if error.is_pending_exception() => {}
        Err(error) => throw_type_error(scope, &format!("Failed to execute '{name}' on 'CSS': {}", error.detail())),
    }
}

/// `CSS.paintWorklet` 的 getter：返回当前命名空间唯一的 `Worklet`。
fn paint_worklet_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    const SLOT: &str = "__moliCssPaintWorklet";
    let this = args.this();
    let worklet = get_private_value(scope, this, SLOT).or_else(|| {
        let worklet = crate::context_bootstrap::constructors::new_interface_object(scope, "Worklet")?;
        set_private_value(scope, this, SLOT, worklet.into());
        Some(worklet.into())
    });
    if let Some(worklet) = worklet { rv.set(worklet); }
}

/// 在 `CSS` 命名空间上安装单位工厂；`secure_context` 为真时另装 `paintWorklet`。
pub(in crate::context_bootstrap::css_runtime) fn install_unit_factories<'s>(scope: &mut v8::PinScope<'s, '_>, namespace: v8::Local<'s, v8::Object>, secure_context: bool) {
    for name in NAMESPACE_MEMBERS {
        let key = v8str(scope, name);
        if matches!(*name, "escape" | "registerProperty" | "supports") {
            // 声明中已安装的方法只移到 Chrome 的位置。
            if let Some(method) = namespace.get(scope, key.into()) {
                let _ = namespace.delete(scope, key.into());
                let _ = namespace.create_data_property(scope, key.into(), method);
            }
            continue;
        }
        let Some(function) = v8::Function::builder(unit_factory_callback).data(key.into()).length(1).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope) else { continue };
        function.set_name(key);
        let _ = namespace.create_data_property(scope, key.into(), function.into());
    }
    if !secure_context { return; }
    let Some(getter) = v8::Function::builder(paint_worklet_getter).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope) else { return };
    getter.set_name(v8str(scope, "get paintWorklet"));
    let mut descriptor = v8::PropertyDescriptor::new_from_get_set(getter.into(), v8::undefined(scope).into());
    descriptor.set_enumerable(true);
    descriptor.set_configurable(true);
    let _ = namespace.define_property(scope, v8str(scope, "paintWorklet").into(), &descriptor);
}

#[cfg(test)]
mod tests {
    use super::NumericType;

    #[test]
    fn numeric_types_follow_css_addition_and_multiplication() {
        let unit = NumericType::of_unit;
        assert!(unit("px").add(unit("s")).is_none());
        assert!(unit("percent").add(unit("number")).is_none());
        let mixed = unit("px").add(unit("percent")).expect("长度与百分比可以相加");
        assert_eq!((mixed.exponents[0], mixed.exponents[6], mixed.percent_hint), (1, 0, Some(0)));
        assert_eq!(unit("px").multiply(unit("em")).expect("可以相乘").exponents[0], 2);
        assert_eq!(unit("px").invert().exponents[0], -1);
    }
}
