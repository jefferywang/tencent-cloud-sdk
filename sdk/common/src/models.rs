use serde::{Deserialize, Deserializer, Serialize};

/// 空 JSON 对象 `{}`。
///
/// 用作无业务字段的请求 payload。空响应反序列化时也会忽略 `RequestId` 等多余字段。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmptyData {}

/// 将 JSON `null` 反序列化为 [`Default`]，字段缺失仍走 `#[serde(default)]`。
///
/// 用于响应里的列表和计数：服务端省略或显式给 `null` 时得到空列表 / `0`，
/// 避免把成功响应打成反序列化错误。
pub fn null_to_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize, PartialEq)]
    struct Sample {
        #[serde(default, deserialize_with = "null_to_default")]
        total_count: u64,
        #[serde(default, deserialize_with = "null_to_default")]
        instance_set: Vec<String>,
    }

    #[test]
    fn missing_null_and_value() {
        let missing: Sample = serde_json::from_str("{}").unwrap();
        assert_eq!(missing.total_count, 0);
        assert!(missing.instance_set.is_empty());

        let nulls: Sample =
            serde_json::from_str(r#"{"total_count":null,"instance_set":null}"#).unwrap();
        assert_eq!(nulls.total_count, 0);
        assert!(nulls.instance_set.is_empty());

        let values: Sample =
            serde_json::from_str(r#"{"total_count":2,"instance_set":["a"]}"#).unwrap();
        assert_eq!(values.total_count, 2);
        assert_eq!(values.instance_set, vec!["a".to_string()]);
    }
}
