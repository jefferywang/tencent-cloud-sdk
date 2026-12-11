use std::fmt::{Display, Formatter, Result};

use bon::Builder;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::{Deserialize, Serialize};

use crate::{Condition, Effect, Principal, Value};

/// RFC 3986 unreserved 字符集之外的字符全部执行百分号编码（与 `urlencoding::encode` 一致）。
const POLICY_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

/// CAM 策略（Policy），策略语法的顶层结构。
///
/// 对应官方文档
/// [策略语法 · 元素参考概述](https://cloud.tencent.com/document/product/598/10603)
/// 中的顶层对象，由一个语法版本号和一组权限声明组成。
///
/// 推荐用 [`Policy::builder`] 构造，`version` 会自动填充为 `"2.0"`，无需手动指定。
///
/// # 示例
///
/// ```
/// use tencent_cloud_cam::{Effect, Policy, Statement};
///
/// let policy = Policy::builder()
///     .statement(vec![
///         Statement::builder()
///             .effect(Effect::Allow)
///             .action(vec!["cos:GetObject".to_string()])
///             .resource(vec!["qcs::cos:ap-beijing:uid/1238423:bucketA-1238423/*".to_string()])
///             .build(),
///     ])
///     .build();
///
/// assert_eq!(policy.version, "2.0");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Builder)]
pub struct Policy {
    /// 策略语法版本，固定为 `"2.0"`。
    ///
    /// 使用 builder 构造时会自动填入，无需手动设置。
    #[builder(skip = "2.0".to_owned())]
    pub version: String,

    /// 一条或多条权限声明。策略中至少包含一个 [`Statement`]。
    pub statement: Vec<Statement>,
}

/// 权限声明（Statement），描述单条授权规则。
///
/// 一条声明回答「**谁**（[`principal`](Self::principal)）在满足
/// **什么条件**（[`condition`](Self::condition)）下，被
/// **允许还是拒绝**（[`effect`](Self::effect)）对**哪些资源**
/// （[`resource`](Self::resource)）执行**哪些操作**（[`action`](Self::action)）」。
///
/// 其中 `principal` 与 `condition` 是可选元素，为 `None` 时不会出现在序列化结果中。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Builder)]
pub struct Statement {
    /// 委托人（可选）。
    ///
    /// 仅在**角色信任策略**与 **COS 存储桶策略**中使用，普通用户/用户组策略无需设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal: Option<Principal>,

    /// 效力：允许（[`Effect::Allow`]）或拒绝（[`Effect::Deny`]）。
    pub effect: Effect,

    /// 操作列表（必填），形如 `"cos:GetObject"`（服务名 + 接口名）。
    #[builder(into)]
    pub action: Value,

    /// 资源列表（必填），采用六段式 QCS 描述，
    /// 形如 `qcs::cos:ap-beijing:uid/1238423:bucketA-1238423/*`。
    #[builder(into)]
    pub resource: Value,

    /// 生效条件（可选）。为 `None` 时该声明无附加条件，恒定生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<Condition>,
}

impl Policy {
    /// 序列化为紧凑 JSON 字符串。
    pub fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string(self)
    }

    /// 序列化为 JSON 并执行 URL 编码（常用于 STS `Policy` 请求参数）。
    pub fn to_url_encoded(&self) -> serde_json::Result<String> {
        let json = self.to_json()?;
        Ok(utf8_percent_encode(&json, POLICY_ENCODE_SET).to_string())
    }
}

impl Display for Policy {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.to_json().unwrap_or_default())
    }
}

impl From<Policy> for String {
    fn from(val: Policy) -> Self {
        val.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_policy() {
        let policy = Policy::builder()
            .statement(vec![Statement {
                principal: Some(Principal {
                    qcs: vec!["qcs::cam::uid/1238423:uin/3232523".to_string()].into(),
                }),
                effect: Effect::Allow,
                action: "cos:GetObject".into(),
                resource: "qcs::cos:ap-beijing:uid/1238423:bucketA-1238423/*".into(),
                condition: None,
            }])
            .build();

        let value = serde_json::to_value(&policy).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "version": "2.0",
                "statement": [{
                    "principal": { "qcs": ["qcs::cam::uid/1238423:uin/3232523"] },
                    "effect": "allow",
                    "action": "cos:GetObject",
                    "resource": "qcs::cos:ap-beijing:uid/1238423:bucketA-1238423/*"
                }]
            })
        );
    }

    #[test]
    fn test_policy_display() {
        let policy = Policy::builder()
            .statement(vec![Statement {
                principal: Some(Principal {
                    qcs: vec!["qcs::cam::uid/1238423:uin/3232523".to_string()].into(),
                }),
                effect: Effect::Allow,
                action: "cos:GetObject".into(),
                resource: "qcs::cos:ap-beijing:uid/1238423:bucketA-1238423/*".into(),
                condition: None,
            }])
            .build();
        assert_eq!(
            policy.to_string(),
            r#"{"version":"2.0","statement":[{"principal":{"qcs":["qcs::cam::uid/1238423:uin/3232523"]},"effect":"allow","action":"cos:GetObject","resource":"qcs::cos:ap-beijing:uid/1238423:bucketA-1238423/*"}]}"#
        );
    }

    #[test]
    fn test_policy_into() {
        let policy = Policy::builder()
            .statement(vec![Statement {
                principal: Some(Principal {
                    qcs: vec!["qcs::cam::uid/1238423:uin/3232523".to_string()].into(),
                }),
                effect: Effect::Allow,
                action: "cos:GetObject".into(),
                resource: "qcs::cos:ap-beijing:uid/1238423:bucketA-1238423/*".into(),
                condition: None,
            }])
            .build();
        let json = policy.to_json().unwrap();
        let encoded = utf8_percent_encode(&json, POLICY_ENCODE_SET).to_string();

        assert_eq!(policy.to_url_encoded().unwrap(), encoded);

        let ret: String = policy.into();
        assert_eq!(ret, json);
    }
}
