use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::Value;

/// 生效条件（Condition）：三层嵌套有序映射
/// **操作符 → 条件键 → 条件值**。
///
/// 使用 [`BTreeMap`] 保证 JSON 序列化输出顺序完全确定，便于签名、缓存与对比。
/// 对应 [`Statement::condition`](crate::Statement::condition)。外层 key 是
/// [`ConditionOperator`]（如何比较），内层 key 是 [`ConditionKey`]（比较哪个键），
/// value 是 [`Value`]（期望的取值，单个或数组）。
///
/// # 示例
///
/// ```
/// use std::collections::BTreeMap;
/// use tencent_cloud_cam::{Condition, ConditionKey, ConditionOperator, Value};
///
/// let mut condition: Condition = BTreeMap::new();
/// condition.insert(
///     ConditionOperator::IpEqual,
///     BTreeMap::from([(ConditionKey::Ip, Value::from(vec!["10.9.189.79"]))]),
/// );
/// ```
pub type Condition = BTreeMap<ConditionOperator, BTreeMap<ConditionKey, Value>>;

/// CAM 策略条件操作符（Condition Operator）
///
/// 用于 [`Condition`] 中作为操作符键，决定如何比较条件键与条件值。
/// 覆盖官方文档
/// [策略语法 · 条件操作符](https://cloud.tencent.com/document/product/598/10608)
/// 中的全部类别：字符串、数字、日期、布尔、二进制、IP、空值。
///
/// 序列化为小写下划线命名（`snake_case`），例如 [`StringEqual`](Self::StringEqual)
/// → `string_equal`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionOperator {
    // ===== 字符串条件运算符 =====
    /// 字符串等于（区分大小写）
    StringEqual,
    /// 字符串不等于（区分大小写）
    StringNotEqual,
    /// 字符串等于（不区分大小写）
    StringEqualIgnoreCase,
    /// 字符串不等于（不区分大小写）
    StringNotEqualIgnoreCase,
    /// 字符串模糊匹配（条件值仅支持大小写字母、数字、`-`、`_`；不支持列表类接口）
    StringLike,
    /// 字符串模糊非匹配（条件值仅支持大小写字母、数字、`-`、`_`；不支持列表类接口）
    StringNotLike,

    // ===== 数字条件运算符 =====
    /// 数值等于
    NumericEqual,
    /// 数值不等于
    NumericNotEqual,
    /// 数值小于
    NumericLessThan,
    /// 数值小于等于
    NumericLessThanEqual,
    /// 数值大于
    NumericGreaterThan,
    /// 数值大于等于
    NumericGreaterThanEqual,

    // ===== 日期条件运算符 =====
    /// 日期时间等于
    DateEqual,
    /// 日期时间不等于
    DateNotEqual,
    /// 日期时间小于
    DateLessThan,
    /// 日期时间小于等于
    DateLessThanEqual,
    /// 日期时间大于
    DateGreaterThan,
    /// 日期时间大于等于
    DateGreaterThanEqual,

    // ===== 布尔值条件运算符 =====
    /// 布尔值匹配
    BoolEqual,

    // ===== 二进制条件运算符 =====
    /// 二进制值匹配
    BinaryEqual,

    // ===== IP 地址条件运算符 =====
    /// IP 地址等于
    IpEqual,
    /// IP 地址不等于
    IpNotEqual,

    // ===== 空条件键运算符 =====
    /// 条件键为空匹配
    NullEqual,
}

/// CAM 条件键（Condition Key）
///
/// 通用条件键统一以 `qcs:` 为前缀，区分大小写，可应用于全局服务或特定服务；
/// 各产品特有条件键（如 `cos:prefix`、`qcs:resource_tag/env`）可通过 [`ConditionKey::Custom`] 表达。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ConditionKey {
    /// Web Server 接收到请求的时间（Date and time 类型，ISO8601 标准、UTC 时间）
    CurrentTime,
    /// 发起请求的 IP 地址（IP address 类型，需符合 CIDR 规范）
    Ip,
    /// 基于资源上的标签控制访问（String 类型）
    ResourceTag,
    /// 控制请求中可传递的标签（String 类型）
    RequestTag,
    /// 自定义或产品特有条件键（如 `"cos:prefix"`、`"qcs:resource_tag/env"`）
    Custom(String),
}

impl ConditionKey {
    /// 返回条件键对应的协议字符串表示。
    pub fn as_str(&self) -> &str {
        match self {
            Self::CurrentTime => "qcs:current_time",
            Self::Ip => "qcs:ip",
            Self::ResourceTag => "qcs:resource_tag",
            Self::RequestTag => "qcs:request_tag",
            Self::Custom(s) => s.as_str(),
        }
    }
}

impl Display for ConditionKey {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for ConditionKey {
    fn from(s: &str) -> Self {
        match s {
            "qcs:current_time" => Self::CurrentTime,
            "qcs:ip" => Self::Ip,
            "qcs:resource_tag" => Self::ResourceTag,
            "qcs:request_tag" => Self::RequestTag,
            other => Self::Custom(other.to_owned()),
        }
    }
}

impl From<String> for ConditionKey {
    fn from(s: String) -> Self {
        match s.as_str() {
            "qcs:current_time" => Self::CurrentTime,
            "qcs:ip" => Self::Ip,
            "qcs:resource_tag" => Self::ResourceTag,
            "qcs:request_tag" => Self::RequestTag,
            _ => Self::Custom(s),
        }
    }
}

impl Serialize for ConditionKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ConditionKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Value, ValueItem};

    #[test]
    fn serialize_operator_as_snake_case() {
        assert_eq!(
            serde_json::to_string(&ConditionOperator::StringEqual).unwrap(),
            r#""string_equal""#
        );
        assert_eq!(
            serde_json::to_string(&ConditionOperator::StringEqualIgnoreCase).unwrap(),
            r#""string_equal_ignore_case""#
        );
        assert_eq!(
            serde_json::to_string(&ConditionOperator::StringNotLike).unwrap(),
            r#""string_not_like""#
        );
        assert_eq!(
            serde_json::to_string(&ConditionOperator::NumericLessThanEqual).unwrap(),
            r#""numeric_less_than_equal""#
        );
        assert_eq!(
            serde_json::to_string(&ConditionOperator::IpEqual).unwrap(),
            r#""ip_equal""#
        );
        assert_eq!(
            serde_json::to_string(&ConditionOperator::BoolEqual).unwrap(),
            r#""bool_equal""#
        );
        assert_eq!(
            serde_json::to_string(&ConditionOperator::NullEqual).unwrap(),
            r#""null_equal""#
        );
    }

    #[test]
    fn deserialize_operator() {
        let op: ConditionOperator = serde_json::from_str(r#""date_greater_than_equal""#).unwrap();
        assert_eq!(op, ConditionOperator::DateGreaterThanEqual);
    }

    #[test]
    fn serialize_condition_key() {
        assert_eq!(
            serde_json::to_string(&ConditionKey::CurrentTime).unwrap(),
            r#""qcs:current_time""#
        );
        assert_eq!(
            serde_json::to_string(&ConditionKey::Ip).unwrap(),
            r#""qcs:ip""#
        );
        assert_eq!(
            serde_json::to_string(&ConditionKey::ResourceTag).unwrap(),
            r#""qcs:resource_tag""#
        );
        assert_eq!(
            serde_json::to_string(&ConditionKey::RequestTag).unwrap(),
            r#""qcs:request_tag""#
        );
        assert_eq!(
            serde_json::to_string(&ConditionKey::Custom("cos:prefix".to_owned())).unwrap(),
            r#""cos:prefix""#
        );
    }

    #[test]
    fn deserialize_condition_key() {
        let key: ConditionKey = serde_json::from_str(r#""qcs:ip""#).unwrap();
        assert_eq!(key, ConditionKey::Ip);

        let custom: ConditionKey = serde_json::from_str(r#""cos:prefix""#).unwrap();
        assert_eq!(custom, ConditionKey::Custom("cos:prefix".to_owned()));
    }

    #[test]
    fn condition_uses_operator_key() {
        let mut condition: Condition = BTreeMap::new();
        condition.insert(
            ConditionOperator::IpEqual,
            [(ConditionKey::Ip, vec!["10.9.189.79"].into())]
                .into_iter()
                .collect(),
        );
        condition.insert(
            ConditionOperator::StringEqual,
            [(
                ConditionKey::Custom("cos:prefix".to_owned()),
                "logs/".into(),
            )]
            .into_iter()
            .collect(),
        );

        let json = serde_json::to_value(&condition).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "string_equal": { "cos:prefix": "logs/" },
                "ip_equal": { "qcs:ip": ["10.9.189.79"] }
            })
        );
    }

    #[test]
    fn condition_value_supports_single_or_list() {
        // 单个字符串
        let single_str: Value = "10.9.189.79".into();
        assert_eq!(
            serde_json::to_value(&single_str).unwrap(),
            serde_json::json!("10.9.189.79")
        );

        // 单个数字
        let single_num: Value = 42i64.into();
        assert_eq!(
            serde_json::to_value(&single_num).unwrap(),
            serde_json::json!(42)
        );

        // 字符串数组
        let list: Value = vec!["10.9.189.79", "10.9.189.80"].into();
        assert_eq!(
            serde_json::to_value(&list).unwrap(),
            serde_json::json!(["10.9.189.79", "10.9.189.80"])
        );

        // 反序列化：数字 -> 单个值，数组 -> 列表
        let from_num: Value = serde_json::from_value(serde_json::json!(7)).unwrap();
        assert_eq!(from_num, Value::Single(ValueItem::I64(7)));
        let from_list: Value = serde_json::from_value(serde_json::json!(["a", "b"])).unwrap();
        assert_eq!(
            from_list,
            Value::List(vec![
                ValueItem::String("a".to_owned()),
                ValueItem::String("b".to_owned()),
            ])
        );
    }
}
