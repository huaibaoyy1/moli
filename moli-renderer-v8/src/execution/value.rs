use anyhow::{Result, anyhow};
use serde_json::{Value, json};

/// 将 value 转为宿主按值结果；scope 必须属于值的 Realm，特殊标量保留标记。
/// 对象使用原生自有属性序列化，不创建远端对象；循环引用、BigInt 成员或抛错 getter 返回错误。
pub(super) fn serialize<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<Value> {
    if value.is_undefined() {
        return Ok(json!({ "type": "undefined" }));
    }
    if value.is_null() {
        return Ok(json!({ "type": "object", "subtype": "null", "value": null }));
    }
    if value.is_boolean() {
        return Ok(json!({ "type": "boolean", "value": value.boolean_value(scope) }));
    }
    if value.is_string() {
        return Ok(json!({ "type": "string", "value": value.to_rust_string_lossy(scope) }));
    }
    if value.is_number() {
        let number = value
            .number_value(scope)
            .ok_or_else(|| anyhow!("failed to read number"))?;
        let special = if number.is_nan() {
            Some("NaN")
        } else if number == f64::INFINITY {
            Some("Infinity")
        } else if number == f64::NEG_INFINITY {
            Some("-Infinity")
        } else if number == 0.0 && number.is_sign_negative() {
            Some("-0")
        } else {
            None
        };
        return Ok(special
            .map(|text| json!({ "type": "number", "unserializableValue": text }))
            .unwrap_or_else(|| json!({ "type": "number", "value": json_number(number) })));
    }
    if value.is_big_int() {
        let text = value
            .to_string(scope)
            .ok_or_else(|| anyhow!("failed to read bigint"))?
            .to_rust_string_lossy(scope);
        return Ok(json!({ "type": "bigint", "unserializableValue": format!("{text}n") }));
    }
    if value.is_symbol() {
        let symbol = v8::Local::<v8::Symbol>::try_from(value).expect("checked symbol");
        let description = symbol.description(scope);
        let description = if description.is_undefined() {
            "Symbol()".to_owned()
        } else {
            format!("Symbol({})", description.to_rust_string_lossy(scope))
        };
        return Ok(json!({ "type": "symbol", "description": description }));
    }
    if value.is_function() {
        return Ok(json!({ "type": "function" }));
    }
    let catch = std::pin::pin!(v8::TryCatch::new(scope));
    let scope = &mut catch.init();
    let mut active = std::collections::HashSet::new();
    let data = match json_value(scope, value, &mut active, 0) {
        Ok(value) => value.unwrap_or(Value::Null),
        Err(error) => {
            let exception = scope
                .exception()
                .and_then(|value| value.to_string(scope))
                .map(|text| text.to_rust_string_lossy(scope));
            return Err(anyhow!(
                exception.map_or(error.to_string(), |text| format!("{error}: {text}"))
            ));
        }
    };
    let mut payload = json!({ "type": "object", "value": data });
    if value.is_array() {
        payload["subtype"] = json!("array");
    }
    Ok(payload)
}

/// 直接读取原生自有可枚举属性，不调用页面可改写的toJSON；活动路径用哈希集合避免循环检测O(n²)。
/// scope/value/active属于同一Realm，depth限制恶意递归；getter异常、循环或嵌套BigInt返回错误并由外层TryCatch清理。
fn json_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    active: &mut std::collections::HashSet<v8::Local<'s, v8::Object>>,
    depth: usize,
) -> Result<Option<Value>> {
    anyhow::ensure!(
        depth < 1000,
        "evaluation result exceeds the serialization depth limit"
    );
    if value.is_undefined() {
        return Ok(None);
    }
    anyhow::ensure!(
        !value.is_symbol(),
        "nested Symbol cannot be serialized by value"
    );
    if value.is_null() {
        return Ok(Some(Value::Null));
    }
    if value.is_boolean() {
        return Ok(Some(json!(value.boolean_value(scope))));
    }
    if value.is_string() {
        return Ok(Some(json!(value.to_rust_string_lossy(scope))));
    }
    if value.is_number() {
        return Ok(Some(json_number(
            value
                .number_value(scope)
                .ok_or_else(|| anyhow!("failed to read number"))?,
        )));
    }
    anyhow::ensure!(
        !value.is_big_int(),
        "nested BigInt cannot be serialized by value"
    );
    let object = v8::Local::<v8::Object>::try_from(value)
        .map_err(|_| anyhow!("evaluation result cannot be serialized by value"))?;
    anyhow::ensure!(
        active.insert(object),
        "circular evaluation result cannot be serialized by value"
    );
    let result = if let Ok(array) = v8::Local::<v8::Array>::try_from(value) {
        let mut data = reserve_array(array.length() as usize)?;
        for index in 0..array.length() {
            let value = array
                .get_index(scope, index)
                .ok_or_else(|| anyhow!("evaluation array property access threw"))?;
            data.push(json_value(scope, value, active, depth + 1)?.unwrap_or(Value::Null));
        }
        Value::Array(data)
    } else {
        let names = object
            .get_own_property_names(scope, v8::GetPropertyNamesArgs::default())
            .ok_or_else(|| anyhow!("evaluation property enumeration threw"))?;
        let mut data = serde_json::Map::new();
        for index in 0..names.length() {
            let key = names
                .get_index(scope, index)
                .ok_or_else(|| anyhow!("failed to read evaluation property name"))?;
            let value = object
                .get(scope, key)
                .ok_or_else(|| anyhow!("evaluation property access threw"))?;
            if let Some(value) = json_value(scope, value, active, depth + 1)? {
                data.insert(key.to_rust_string_lossy(scope), value);
            }
        }
        Value::Object(data)
    };
    active.remove(&object);
    Ok(Some(result))
}

/// 保留JSON整数字面量形状；number为V8的double，无有限表示时返回null，不会失败。
fn json_number(number: f64) -> Value {
    if number.fract() == 0.0 {
        if number >= i64::MIN as f64 && number < i64::MAX as f64 {
            return json!(number as i64);
        }
        if number >= 0.0 && number < u64::MAX as f64 {
            return json!(number as u64);
        }
    }
    json!(number)
}

/// 为length个序列化元素申请存储；稀疏JS数组长度不代表已占堆大小，必须把容量/分配失败返回给宿主。
/// 返回空Vec，失败返回既有求值错误；不设置额外长度限制，调用方随后填充真实元素。
pub(super) fn reserve_array(length: usize) -> Result<Vec<Value>> {
    let mut values = Vec::new();
    values
        .try_reserve(length)
        .map_err(|error| anyhow!("evaluation array result cannot be allocated: {error}"))?;
    Ok(values)
}
