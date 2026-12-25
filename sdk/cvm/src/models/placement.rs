//! 置放群组相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};
use tencent_cloud_common::GetClientToken;

#[allow(unused_imports)]
use super::common::*;

/// `CreateDisasterRecoverGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17813>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDisasterRecoverGroupRequest {
    /// 分散置放群组名称，长度1-60个字符，支持中、英文。
    #[builder(into)]
    pub name: String,
    /// 分散置放群组类型，取值范围： HOST：物理机 SW：交换机 RACK：机架
    #[builder(into)]
    pub r#type: String,
    /// 用于保证请求幂等性的字符串。该字符串由客户生成，需保证不同请求之间唯一，最大值不超过64个ASCII字符。若不指定该参数，则无法保证请求的幂等性。 更多详细信息请参阅：如何保证幂等性。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 置放群组的亲和度，在置放群组的实例会按该亲和度分布，亲和度的取值范围是：1-10，默认为1
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub affinity: Option<i64>,
    /// 置放群组类型，当前支持两种，分散置放群组和分区置放群组(灰度中)，取值范围：PARTITION：分区置放群组，SPREAD：分散置放群组，不传该值默认是分散置放群组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub strategy: Option<String>,
    /// 分区置放群组的分区数量，取值范围：2-30，当置放群组类型是分区置放群组时传入(分区置放群组功能灰度中)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition_count: Option<i64>,
    /// 标签描述列表。通过指定该参数可以绑定标签到置放群组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
}

/// `CreateDisasterRecoverGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17813>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDisasterRecoverGroupResponse {
    /// 分散置放群组ID列表。
    pub disaster_recover_group_id: Option<String>,
    /// 分散置放群组类型，取值范围： HOST：物理机 SW：交换机 RACK：机架
    pub r#type: Option<String>,
    /// 分散置放群组名称，长度1-60个字符，支持中、英文。
    pub name: Option<String>,
    /// 置放群组内可容纳的云服务器数量。
    pub cvm_quota_total: Option<i64>,
    /// 置放群组内已有的云服务器数量。
    pub current_num: Option<i64>,
    /// 分散置放群组创建时间。按照ISO8601标准表示，并且使用UTC时间。格式为：YYYY-MM-DDThh:mm:ssZ。
    pub create_time: Option<String>,
    /// 置放群组类型，当前支持两种，分散置放群组和分区置放群组(功能灰度中)，取值范围：PARTITION：分区置放群组，SPREAD：分散置放群组，默认是分散置放群组。
    pub strategy: Option<String>,
    /// 分区置放群组的分区数量，取值范围：2-30，当置放群组类型是分区置放群组时，才有该值(分区置放群组功能灰度中)。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub partition_count: i64,
}

/// `DeleteDisasterRecoverGroupsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17812>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDisasterRecoverGroupsRequest {
    /// 分散置放群组ID列表，可通过[DescribeDisasterRecoverGroups](https://cloud.tencent.com/document/api/213/17810)接口获取。每次请求允许操作的分散置放群组数量上限是10。
    #[builder(into)]
    pub disaster_recover_group_ids: Vec<String>,
}

/// `DeleteInstancesDisasterRecoverGroupsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/130154>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteInstancesDisasterRecoverGroupsRequest {
    /// 一个或多个待操作的实例ID。可通过[`DescribeInstances`](https://cloud.tencent.com/document/api/213/15728)接口返回值中的`InstanceId`获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 分散置放群组ID列表，可通过[DescribeDisasterRecoverGroups](https://cloud.tencent.com/document/api/213/17810)接口获取。
    #[builder(into)]
    pub disaster_recover_group_ids: Vec<String>,
}

/// `DescribeDisasterRecoverGroupQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17811>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDisasterRecoverGroupQuotaRequest {}

/// `DescribeDisasterRecoverGroupQuotaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17811>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDisasterRecoverGroupQuotaResponse {
    /// 可创建置放群组数量的上限。
    pub group_quota: Option<i64>,
    /// 当前用户已经创建的置放群组数量。
    pub current_num: Option<i64>,
    /// 物理机类型容灾组内实例的配额数。
    pub cvm_in_host_group_quota: Option<i64>,
    /// 机架类型容灾组内实例的配额数。
    pub cvm_in_rack_group_quota: Option<i64>,
    /// 交换机类型容灾组内实例的配额数。
    pub cvm_in_switch_group_quota: Option<i64>,
}

/// `DescribeDisasterRecoverGroupsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17810>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDisasterRecoverGroupsRequest {
    /// 分散置放群组ID列表。每次请求允许操作的分散置放群组数量上限是10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disaster_recover_group_ids: Option<Vec<String>>,
    /// 分散置放群组名称，支持模糊匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 偏移量，默认为0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// tag-key 按照【 标签键 】进行过滤。 类型：String 必选：否 tag-value 按照【 标签值 】进行过滤。 类型：String 必选：否 tag:tag-key 按照【
    /// 标签键值对 】进行过滤。tag-key使用具体的标签键进行替换。 类型：String 必选：否 每次请求的`Filters`的上限为10，`Filter.Values`的上限为5。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeDisasterRecoverGroupsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17810>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDisasterRecoverGroupsResponse {
    /// 分散置放群组信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disaster_recover_group_set: Vec<DisasterRecoverGroup>,
    /// 用户置放群组总量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// 容灾组信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DisasterRecoverGroup {
    /// 分散置放群组id。
    pub disaster_recover_group_id: Option<String>,
    /// 分散置放群组名称，长度1-60个字符。
    pub name: Option<String>,
    /// 分散置放群组类型，取值范围： HOST：物理机 SW：交换机 RACK：机架
    pub r#type: Option<String>,
    /// 分散置放群组内最大容纳云服务器数量。
    pub cvm_quota_total: Option<i64>,
    /// 分散置放群组内云服务器当前数量。
    pub current_num: Option<i64>,
    /// 分散置放群组内，云服务器id列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_ids: Vec<String>,
    /// 分散置放群组创建时间。按照 ISO8601 标准表示，并且使用 UTC 时间。格式为： YYYY-MM-DDThh:mm:ssZ 。
    pub create_time: Option<String>,
    /// 置放群组亲和度
    pub affinity: Option<i64>,
    /// 置放群组类型，当前支持两种；分散置放群组和分区置放群组(功能灰度中)，取值范围：PARTITION：分区置放群组，SPREAD：分散置放群组
    pub strategy: Option<String>,
    /// 分区置放群组的分区数量，如果是分区置放群组会返回(功能灰度中)
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub partition_count: i64,
    /// 置放群组关联的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// `ModifyDisasterRecoverGroupAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17809>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDisasterRecoverGroupAttributeRequest {
    /// 分散置放群组ID，可使用 DescribeDisasterRecoverGroups 接口获取。
    #[builder(into)]
    pub disaster_recover_group_id: String,
    /// 分散置放群组名称，长度1-60个字符，支持中、英文。
    #[builder(into)]
    pub name: String,
    /// 分散置放群组的亲和度，在置放群组的实例会按该亲和度分布，亲和度的取值范围是：1-10。 取值范围：\[1, 10\] 调整只能从小调到大，不能从大调到小
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub affinity: Option<i64>,
}
