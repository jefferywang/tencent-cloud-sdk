use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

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

/// 将 [`SecretString`] 序列化为明文。
///
/// `secrecy` 打开 `serde` feature 后只提供 [`Deserialize`]，默认不实现
/// [`Serialize`]，避免密钥被意外写出。云 API 请求仍需输出官方 JSON 明文，
/// 因此产品模型通过 `#[serde(serialize_with = "tencent_cloud_common::serialize_secret")]`
/// 显式暴露字段值。
pub fn serialize_secret<S: Serializer>(
    secret: &SecretString,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(secret.expose_secret())
}

/// 将 `Option<SecretString>` 序列化为明文或 `null`。
///
/// 语义与 [`serialize_secret`] 相同，用于可选敏感字段。
pub fn serialize_option_secret<S: Serializer>(
    secret: &Option<SecretString>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match secret {
        Some(value) => serializer.serialize_some(value.expose_secret()),
        None => serializer.serialize_none(),
    }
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

    #[derive(Debug, Serialize, Deserialize)]
    struct SecretSample {
        #[serde(serialize_with = "serialize_secret")]
        password: SecretString,
        #[serde(serialize_with = "serialize_option_secret")]
        token: Option<SecretString>,
    }

    #[test]
    fn secret_serialize_emits_plaintext_and_deserialize_roundtrip() {
        let sample = SecretSample {
            password: SecretString::from("s3cret"),
            token: Some(SecretString::from("tok")),
        };
        let json = serde_json::to_value(&sample).unwrap();
        assert_eq!(json["password"], "s3cret");
        assert_eq!(json["token"], "tok");
        assert!(!format!("{sample:?}").contains("s3cret"));

        let decoded: SecretSample =
            serde_json::from_str(r#"{"password":"s3cret","token":null}"#).unwrap();
        assert_eq!(decoded.password.expose_secret(), "s3cret");
        assert!(decoded.token.is_none());
    }
}
