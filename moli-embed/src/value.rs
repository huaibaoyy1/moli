use anyhow::{Result, bail};
use serde_json::{Value, json};

/// 参数 remote 为原生按值求值结果；返回独立 envelope 防止用户对象撞标记；JS 异常及不可序列化值返回错误，不在脚本内转换对象。
pub(crate) fn decode(remote: Value) -> Result<Value> {
    if let Some(exception) = remote.get("exception") { bail!("JavaScript exception: {exception}"); }
    if matches!(remote.get("type").and_then(Value::as_str), Some("function" | "symbol")) { bail!("JavaScript function or symbol cannot be returned by value"); }
    if let Some(value) = remote.get("value") { return Ok(json!({"kind":"value","value":value})); }
    if remote.get("type").and_then(Value::as_str) == Some("undefined") { return Ok(json!({"kind":"undefined"})); }
    if let Some(value) = remote.get("unserializableValue").and_then(Value::as_str) { return Ok(json!({"kind":"unserializable","value":value})); }
    bail!("JavaScript result cannot be returned by value: {remote}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 无参数；断言用户对象与特殊返回标记隔离，异常不能成功；失败触发断言，仅验证宿主 envelope。
    #[test]
    fn evaluation_envelope_preserves_values_and_errors() {
        assert_eq!(decode(json!({"type":"object","value":{"kind":"undefined"}})).unwrap(), json!({"kind":"value","value":{"kind":"undefined"}}));
        assert_eq!(decode(json!({"type":"undefined"})).unwrap(), json!({"kind":"undefined"}));
        assert_eq!(decode(json!({"type":"number","unserializableValue":"-0"})).unwrap(), json!({"kind":"unserializable","value":"-0"}));
        assert!(decode(json!({"exception":"Uncaught Error: fixture"})).is_err());
        assert!(decode(json!({"type":"function","objectId":"1"})).is_err());
        assert!(decode(json!({"type":"function","value":{}})).is_err());
    }
}
