use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 存储桶事件通知配置
///
/// PUT 为覆盖写；`cloud_functions` 为空时表示删除原有配置。
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8588>
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "NotificationConfiguration")]
pub struct NotificationConfiguration {
    /// 云函数回调规则列表
    #[serde(
        rename = "CloudFunctionConfiguration",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub cloud_functions: Vec<CloudFunctionConfiguration>,
}

/// 单条云函数回调规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct CloudFunctionConfiguration {
    /// 规则 ID
    #[builder(into)]
    #[serde(rename = "Id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// 对象键过滤；不指定则作用于整个存储桶
    #[serde(rename = "Filter", default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<NotificationFilter>,

    /// 云函数回调地址，格式：
    /// `qcs:0:lambda:地区:用户标识(appid/10000):业务标识`
    #[builder(into)]
    #[serde(rename = "CloudFunction")]
    pub cloud_function: String,

    /// 回调事件，例如 `cos:ObjectCreated:*`
    #[serde(rename = "Event", default)]
    pub events: Vec<String>,
}

/// 回调规则的对象键过滤
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct NotificationFilter {
    /// 前缀 / 后缀规则集合
    #[serde(rename = "S3Key", default, skip_serializing_if = "Option::is_none")]
    pub s3_key: Option<NotificationKeyFilter>,
}

/// `Filter.S3Key`：包含一条或多条 [`NotificationFilterRule`]
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct NotificationKeyFilter {
    /// 过滤规则，最多各一条 Prefix / Suffix
    #[serde(rename = "FilterRule", default)]
    pub rules: Vec<NotificationFilterRule>,
}

/// 单条前缀或后缀过滤规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct NotificationFilterRule {
    /// 规则类型：`Prefix` 或 `Suffix`
    #[builder(into)]
    #[serde(rename = "Name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// 前缀或后缀的值
    #[builder(into)]
    #[serde(rename = "Value", default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
