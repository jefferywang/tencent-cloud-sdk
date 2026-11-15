use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 字段名同时兼容文档 PascalCase 与部分实现的 lowercase。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct BucketPolicy {
    /// 策略语法版本，一般为 `"2.0"`
    #[builder(into)]
    #[serde(rename = "version", alias = "Version", default)]
    pub version: String,

    /// 权限声明列表
    #[builder(default)]
    #[serde(rename = "Statement", alias = "statement", default)]
    pub statement: Vec<BucketPolicyStatement>,
}

/// 单条存储桶策略声明
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct BucketPolicyStatement {
    /// 策略 ID
    #[builder(into)]
    #[serde(
        rename = "Sid",
        alias = "sid",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sid: Option<String>,

    /// 委托人
    #[serde(
        rename = "Principal",
        alias = "principal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub principal: Option<BucketPolicyPrincipal>,

    /// `allow` / `deny`
    #[builder(into)]
    #[serde(rename = "Effect", alias = "effect")]
    pub effect: String,

    /// 操作列表，如 `name/cos:GetBucket`
    #[builder(default)]
    #[serde(rename = "Action", alias = "action", default)]
    pub action: Vec<String>,

    /// 资源列表（六段式 QCS）
    #[builder(default)]
    #[serde(rename = "Resource", alias = "resource", default)]
    pub resource: Vec<String>,

    /// 生效条件
    #[serde(
        rename = "Condition",
        alias = "condition",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub condition: Option<serde_json::Value>,
}

/// 策略委托人
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct BucketPolicyPrincipal {
    /// qcs 身份列表
    #[builder(default)]
    #[serde(rename = "qcs", default)]
    pub qcs: Vec<String>,
}
