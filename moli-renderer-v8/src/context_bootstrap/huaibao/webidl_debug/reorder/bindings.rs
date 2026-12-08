use anyhow::{Context, Result, bail};
use crate::util::throw_type_error;

use super::Binding;

#[derive(Clone, Copy)]
#[repr(u32)]
pub(super) enum MemberType { Any, Undefined, Boolean, String, UsvString, ByteString, Object, Byte, Octet, Short, UShort, Long, ULong, Float, Double, UnrestrictedFloat, UnrestrictedDouble }

impl MemberType {
    /// 解析开发声明的 WebIDL 基础类型，省略方法返回值时按 undefined；未知类型拒绝。
    pub(super) fn parse(scope: &mut v8::PinScope<'_, '_>, value: v8::Local<'_, v8::Value>, allow_void: bool) -> Result<Self> {
        if value.is_undefined() && allow_void { return Ok(Self::Undefined); }
        Ok(match super::string(scope, value)?.as_str() {
            "any" => Self::Any,
            "undefined" if allow_void => Self::Undefined,
            "boolean" => Self::Boolean,
            "DOMString" => Self::String,
            "USVString" => Self::UsvString,
            "ByteString" => Self::ByteString,
            "object" => Self::Object,
            "byte" => Self::Byte,
            "octet" => Self::Octet,
            "short" => Self::Short,
            "unsigned short" => Self::UShort,
            "long" => Self::Long,
            "unsigned long" => Self::ULong,
            "float" => Self::Float,
            "double" => Self::Double,
            "unrestricted float" => Self::UnrestrictedFloat,
            "unrestricted double" => Self::UnrestrictedDouble,
            _ => bail!("unsupported WebIDL type for development binding"),
        })
    }

    fn decode(code: u32) -> Option<Self> {
        const TYPES: &[MemberType] = &[MemberType::Any, MemberType::Undefined, MemberType::Boolean, MemberType::String, MemberType::UsvString, MemberType::ByteString, MemberType::Object, MemberType::Byte, MemberType::Octet, MemberType::Short, MemberType::UShort, MemberType::Long, MemberType::ULong, MemberType::Float, MemberType::Double, MemberType::UnrestrictedFloat, MemberType::UnrestrictedDouble];
        TYPES.get(code as usize).copied()
    }

    fn convert<'s>(self, scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Value>> {
        Some(match self {
            Self::Any => value,
            Self::Undefined => v8::undefined(scope).into(),
            Self::Boolean => v8::Boolean::new(scope, value.boolean_value(scope)).into(),
            Self::String => value.to_string(scope)?.into(),
            Self::UsvString => {
                let text = value.to_string(scope)?.to_rust_string_lossy(scope);
                v8::String::new(scope, &text)?.into()
            }
            Self::ByteString => {
                let string = value.to_string(scope)?;
                if string.to_rust_string_lossy(scope).chars().any(|ch| u32::from(ch) > 255) { throw_type_error(scope, "WebIDL ByteString contains a code unit above 255"); return None; }
                string.into()
            }
            Self::Object => {
                if !value.is_object() { throw_type_error(scope, "WebIDL object requires an object"); return None; }
                value
            }
            Self::Byte | Self::Octet | Self::Short | Self::UShort | Self::Long | Self::ULong => {
                let number = value.int32_value(scope)?;
                let number = match self {
                    Self::Byte => f64::from(number as i8), Self::Octet => f64::from(number as u8),
                    Self::Short => f64::from(number as i16), Self::UShort => f64::from(number as u16),
                    Self::ULong => f64::from(number as u32), _ => f64::from(number),
                };
                v8::Number::new(scope, number).into()
            }
            Self::Float | Self::Double | Self::UnrestrictedFloat | Self::UnrestrictedDouble => {
                let mut number = value.number_value(scope)?;
                if matches!(self, Self::Float | Self::UnrestrictedFloat) { number = f64::from(number as f32); }
                if matches!(self, Self::Float | Self::Double) && !number.is_finite() { throw_type_error(scope, "WebIDL floating-point value must be finite"); return None; }
                v8::Number::new(scope, number).into()
            }
        })
    }
}

/// 生成带原生 V8 元数据的成员入口；回调只保存在 V8 data，身份和类型转换均在进入作者回调前确定。
fn entry<'s>(scope: &mut v8::PinScope<'s, '_>, interface: &str, name: &str, callback: v8::Local<'s, v8::Function>, args: &[MemberType], returns: MemberType) -> Result<v8::Local<'s, v8::Value>> {
    let brand = v8::String::new(scope, interface).context("missing interface name")?;
    let name = v8::String::new(scope, name).context("missing function name")?;
    let codes: Vec<_> = args.iter().map(|ty| v8::Integer::new_from_unsigned(scope, *ty as u32).into()).collect();
    let types = v8::Array::new_with_elements(scope, &codes);
    let returns = v8::Integer::new_from_unsigned(scope, returns as u32);
    let data = v8::Array::new_with_elements(scope, &[brand.into(), callback.into(), types.into(), returns.into()]);
    let native = v8::Function::builder(invoke).length(i32::try_from(args.len())?).data(data.into()).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope).context("could not create WebIDL native entry")?;
    native.set_name(name);
    Ok(native.into())
}

fn invoke<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut result: v8::ReturnValue<'s>) {
    let Ok(data) = v8::Local::<v8::Array>::try_from(args.data()) else { return; };
    let Some(brand) = data.get_index(scope, 0) else { return; };
    let brand = brand.to_rust_string_lossy(scope);
    if !moli_webapi_declare::implements_interface(scope, args.this(), &brand) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(callback) = data.get_index(scope, 1).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok()) else { return; };
    let Some(types) = data.get_index(scope, 2).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) else { return; };
    let Some(returns) = data.get_index(scope, 3).and_then(|value| value.uint32_value(scope)).and_then(MemberType::decode) else { return; };
    if args.length() < types.length() as i32 { throw_type_error(scope, "not enough arguments for WebIDL member"); return; }
    let mut values = Vec::new();
    for i in 0..types.length() {
        let Some(ty) = types.get_index(scope, i).and_then(|value| value.uint32_value(scope)).and_then(MemberType::decode) else { return; };
        let Some(value) = ty.convert(scope, args.get(i as i32)) else { return; };
        values.push(value);
    }
    let Some(value) = callback.call(scope, args.this().into(), &values) else { return; };
    if let Some(value) = returns.convert(scope, value) { result.set(value); }
}

/// 生成属性或方法描述符。访问器缺失的一侧保留 undefined，方法可写且不可构造。
pub(super) fn create<'s>(scope: &mut v8::PinScope<'s, '_>, interface: &str, name: &str, binding: Binding<'s>) -> Result<v8::PropertyDescriptor> {
    let mut descriptor = match binding {
        Binding::Attribute { ty, get, set } => {
            let get = get.map(|callback| entry(scope, interface, &format!("get {name}"), callback, &[], ty)).transpose()?.unwrap_or_else(|| v8::undefined(scope).into());
            let set = set.map(|callback| entry(scope, interface, &format!("set {name}"), callback, &[ty], MemberType::Undefined)).transpose()?.unwrap_or_else(|| v8::undefined(scope).into());
            v8::PropertyDescriptor::new_from_get_set(get, set)
        }
        Binding::Method { types, returns, callback } => v8::PropertyDescriptor::new_from_value_writable(entry(scope, interface, name, callback, &types, returns)?, true),
        Binding::Constant(value) => return Ok(constant(value)),
    };
    descriptor.set_enumerable(true);
    descriptor.set_configurable(true);
    Ok(descriptor)
}

pub(super) fn constant(value: v8::Local<'_, v8::Value>) -> v8::PropertyDescriptor {
    let mut descriptor = v8::PropertyDescriptor::new_from_value_writable(value, false);
    descriptor.set_enumerable(true);
    descriptor.set_configurable(false);
    descriptor
}
