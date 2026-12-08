use serde_json::Value;

use crate::fingerprint_profile;

/// 读取当前 Realm 已选择 cap 下的单个音频字段，避免把完整 profile 重新编码到 V8。
/// 参数 `scope` 为当前 Realm，`section` 为顶层分区，`path` 为分区内字段路径；返回字段副本，缺失或非对象路径返回 None。
/// 异常：profile 缺失、字段缺失或路径形状不符时返回 None。调用方必须把 None 解释为真实默认，不得跨 cap 猜测。
pub(super) fn cap_value(
    scope: &mut v8::PinScope<'_, '_>,
    section: &str,
    path: &[&str],
) -> Option<Value> {
    let profile = fingerprint_profile::profile(scope)?;
    let mut value = profile.section(section)?;
    for key in path {
        value = value.get(*key)?;
    }
    Some(value.clone())
}

/// 将 profile 的数组、数值或逗号分隔字符串转换为采样值；参数缺失或包含无法解析的项返回 None。
/// 返回值按输入顺序保留 NaN；调用方负责决定写入位置，不得把单值扩散成整段波形。
pub(super) fn values(value: Option<Value>) -> Option<Vec<f64>> {
    match value? {
        Value::Array(values) => values.into_iter().map(|value| value.as_f64()).collect(),
        Value::Number(value) => value.as_f64().map(|value| vec![value]),
        Value::String(value) => value
            .split(',')
            .map(|item| item.trim().parse::<f64>().ok())
            .collect(),
        _ => None,
    }
}
