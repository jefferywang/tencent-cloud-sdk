use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// `id = "default"` 为低频层规则（开启智能分层）；其它 id 为归档 / 深度归档规则。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "IntelligentTieringConfiguration")]
pub struct IntelligentTieringConfiguration {
    /// 规则名称；低频层固定为 `default`
    #[builder(into)]
    #[serde(rename = "Id")]
    pub id: String,

    /// `Enabled` / `Disabled`；`default` 规则仅支持 `Enabled`
    #[builder(into)]
    #[serde(rename = "Status")]
    pub status: String,

    /// 筛选条件（仅非 `default` 规则）
    #[serde(rename = "Filter", default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<IntelligentTieringFilter>,

    /// 沉降层配置（可多条）
    #[builder(default)]
    #[serde(rename = "Tiering", default)]
    pub tierings: Vec<IntelligentTieringTiering>,
}

/// 智能分层对象筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct IntelligentTieringFilter {
    /// 前缀（与 [`and`](Self::and) 二选一场景见文档）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 组合筛选（前缀 + 多标签）
    #[serde(rename = "And", default, skip_serializing_if = "Option::is_none")]
    pub and: Option<IntelligentTieringAndOperator>,
}

/// 智能分层组合筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct IntelligentTieringAndOperator {
    /// 对象键前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// 标签列表

    #[builder(default)]
    #[serde(rename = "Tag", default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<IntelligentTieringTag>,
}

/// 智能分层标签筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct IntelligentTieringTag {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

/// 智能分层沉降配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct IntelligentTieringTiering {
    /// 目标层：`INFREQUENT` / `ARCHIVE_ACCESS` / `DEEP_ARCHIVE_ACCESS`
    #[builder(into)]
    #[serde(rename = "AccessTier")]
    pub access_tier: String,

    /// 连续无访问天数
    #[serde(rename = "Days")]
    pub days: i32,

    /// 访问次数阈值阈值（低频层规则使用，默认 1）
    #[serde(
        rename = "RequestFrequent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub request_frequent: Option<i32>,
}

/// LIST Bucket IntelligentTiering Configurations 响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/106783>
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListBucketIntelligentTieringConfigurationOutput")]
pub struct ListBucketIntelligentTieringConfigurations {
    /// 全部智能分层规则（含 `default`）
    #[serde(rename = "IntelligentTieringConfiguration", default)]
    pub configurations: Vec<IntelligentTieringConfiguration>,
}
