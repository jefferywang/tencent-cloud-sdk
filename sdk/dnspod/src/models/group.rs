//! 域名分组相关接口 — 请求 / 响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateDomainGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56181>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDomainGroupRequest {
    /// 域名分组。示例值：`常用域名`
    #[builder(into)]
    pub group_name: String,
}

/// `CreateDomainGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56181>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDomainGroupResponse {
    /// 域名分组ID。示例值：`43957`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_id: u64,
}

/// `CreateRecordGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83227>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRecordGroupRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 分组名称。示例值：`分组2`
    #[builder(into)]
    pub group_name: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `CreateRecordGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83227>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRecordGroupResponse {
    /// 新增的分组 ID。示例值：`1578`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_id: u64,
}

/// `DeleteRecordGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83226>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRecordGroupRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 分组 ID，可通过DescribeRecordGroupList接口获取所有记录分组。示例值：`145`
    pub group_id: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainGroupListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/80523>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainGroupListRequest {}

/// `DescribeDomainGroupListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/80523>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainGroupListResponse {
    /// 分组列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_list: Vec<GroupInfo>,
}

/// `DescribeRecordGroupListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83225>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordGroupListRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 分页开始位置 默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 分页每页数 默认值：10。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
}

/// `DescribeRecordGroupListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83225>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordGroupListResponse {
    /// 分组列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_list: Vec<RecordGroupInfo>,
}

/// `ModifyDomainToGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/106668>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDomainToGroupRequest {
    /// 域名。示例值：`myfm.cc`
    #[builder(into)]
    pub domain: String,
    /// 域名分组ID。示例值：`32424`
    pub group_id: u64,
    /// 域名ID，参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`14535`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `ModifyRecordGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83224>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordGroupRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 分组名称。示例值：`分组2`
    #[builder(into)]
    pub group_name: String,
    /// 要修改的分组 ID，可通过DescribeRecordGroupList接口获取所有记录分组。示例值：`146`
    pub group_id: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `ModifyRecordGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83224>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRecordGroupResponse {
    /// 修改的分组 ID。示例值：`1578`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_id: u64,
}

/// `ModifyRecordToGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83223>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordToGroupRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 分组 ID，可通过DescribeRecordGroupList接口获取所有记录分组。示例值：`145`
    pub group_id: u64,
    /// 记录 ID，多个 ID 用竖线“|”分割。示例值：`123232|2343232`
    #[builder(into)]
    pub record_id: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}
