//! 内容标识符相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 内容标识符。该功能仅白名单开放。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContentIdentifier {
    /// 内容标识符 ID。
    pub content_id: Option<String>,
    /// 内容标识符描述。
    pub description: Option<String>,
    /// 被规则引擎引用的次数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub reference_count: i64,
    /// 绑定的套餐 ID。
    pub plan_id: Option<String>,
    /// 绑定的标签。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 内容标识符状态，取值有： active：已生效； deleted：已删除。
    pub status: Option<String>,
    /// 创建时间，时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub created_on: Option<String>,
    /// 最新一次更新时间，时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub modified_on: Option<String>,
    /// 删除时间，状态非 deleted 时候为空；时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub deleted_on: Option<String>,
}

/// `CreateContentIdentifierRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/114249>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateContentIdentifierRequest {
    /// 内容标识符的描述，长度限制不超过 20 个字符。
    #[builder(into)]
    pub description: String,
    /// 待绑定的目标套餐 ID，仅限企业版可用。 当您账号下已存在套餐时，需要先前往 [套餐管理](https://console.cloud.tencent.com/edgeone/package) 获取套餐 ID，直接将内容标识符绑定至该套餐； 若您当前没有可绑定的套餐时，请先购买企业版套餐。
    #[builder(into)]
    pub plan_id: String,
    /// 标签。该参数用于对内容标识符进行分权限管控。您需要先前往 [标签控制台](https://console.cloud.tencent.com/tag/taglist) 创建标签才可以在此处传入对应的标签键和标签值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateContentIdentifierResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/114249>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateContentIdentifierResponse {
    /// 生成的内容标识符 ID。创建完成之后您可以前往规则引擎在一定匹配条件下「设置内容标识符」。
    pub content_id: Option<String>,
}

/// `DeleteContentIdentifierRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/114248>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteContentIdentifierRequest {
    /// 内容标识符 ID。
    #[builder(into)]
    pub content_id: String,
}

/// `DescribeContentIdentifiersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/114247>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeContentIdentifiersRequest {
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters 的上限为 20，Filters.Values 的上限为 20。该参数不填写时，默认返回当前 AppId 下有权限的内容标识符。详细的过滤条件如下：
    /// description：按照内容标识符描述批量进行过滤；例如：test； content-id：按照内容标识符 ID 批量进行过滤；例如：eocontent-2noz78a8ev6k；
    /// tag-key：按照标签键进行过滤； tag-value： 按照标签值进行过滤； status：按照内容标识符状态进行过滤，取值有：active：生效中；deleted：已删除。 仅支持按照
    /// description 模糊查询，其余字段需要精准查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
}

/// `DescribeContentIdentifiersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/114247>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeContentIdentifiersResponse {
    /// 符合过滤条件的内容标识符总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 内容标识符详细内容列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub content_identifiers: Vec<ContentIdentifier>,
}

/// `ModifyContentIdentifierRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/114246>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyContentIdentifierRequest {
    /// 内容标识符 ID。
    #[builder(into)]
    pub content_id: String,
    /// 内容标识符描述，长度限制不超过 20 个字符。
    #[builder(into)]
    pub description: String,
}
