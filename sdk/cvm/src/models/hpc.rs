//! 高性能计算集群相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateHpcClusterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/83222>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateHpcClusterRequest {
    /// 可用区信息。可用区信息可通过 [查询可用区信息](https://cloud.tencent.com/document/api/213/15707) 接口获取。
    #[builder(into)]
    pub zone: String,
    /// 高性能计算集群名称，长度限制\[1-60\]。
    #[builder(into)]
    pub name: String,
    /// 高性能计算集群备注，长度\[1-256\]。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 高性能计算集群类型，当前有三个取值：分别是CDC/CHC/STANDARD，其中STANDARD是默认的标准模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hpc_cluster_type: Option<String>,
    /// 高性能计算集群对应的业务场景标识，当前只支持CDC场景类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hpc_cluster_business_id: Option<String>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到相应的HPC高性能集群。集群信息可通过 [查询高性能集群信息](https://cloud.tencent.com/document/api/213/83220) 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
}

/// `CreateHpcClusterResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/83222>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateHpcClusterResponse {
    /// 高性能计算集群信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub hpc_cluster_set: Vec<HpcClusterInfo>,
}

/// `DeleteHpcClustersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/83221>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteHpcClustersRequest {
    /// 高性能计算集群ID列表。
    #[builder(into)]
    pub hpc_cluster_ids: Vec<String>,
}

/// `DescribeHpcClustersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/83220>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHpcClustersRequest {
    /// 一个或多个待操作的高性能计算集群ID。集群ID信息可通过 [查询高性能集群信息](https://cloud.tencent.com/document/api/213/83220) 接口获取。每次请求高性能计算集群信息的批量上限为100，默认配合Limit传参数，不能超过Limit值，Limit默认20。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hpc_cluster_ids: Option<Vec<String>>,
    /// 高性能计算集群名称，长度限制\[1-60\]。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 可用区信息。可用区信息可通过 [查询可用区信息](https://cloud.tencent.com/document/api/213/15707) 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 偏移量, 默认值0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 本次请求量, 默认值20，范围限制为\[1-100\]。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 高性能计算集群类型，当前有三个取值：分别是CDC/CHC/STANDARD，其中STANDARD是默认的标准模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hpc_cluster_type: Option<String>,
    /// 高性能计算集群对应的业务场景标识，当前只支持CDC场景类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hpc_cluster_business_id: Option<String>,
    /// 高性能计算集群实例类型
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_type: Option<String>,
    /// tag-key 按照【 标签键 】进行过滤。 类型：String 必选：否 tag-value 按照【 标签值 】进行过滤。 类型：String 必选：否 tag:tag-key 按照【
    /// 标签键值对 】进行过滤。tag-key使用具体的标签键进行替换。 类型：String 必选：否 每次请求的`Filters`的上限为10，`Filter.Values`的上限为5。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeHpcClustersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/83220>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHpcClustersResponse {
    /// 高性能计算集群信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub hpc_cluster_set: Vec<HpcClusterInfo>,
    /// 高性能计算集群总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// 高性能计算集群
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HpcClusterInfo {
    /// 高性能计算集群ID
    pub hpc_cluster_id: Option<String>,
    /// 高性能计算集群名
    pub name: Option<String>,
    /// 高性能计算集群备注
    pub remark: Option<String>,
    /// 集群下设备容量
    pub cvm_quota_total: Option<u64>,
    /// 集群所在可用区
    pub zone: Option<String>,
    /// 集群当前已有设备量
    pub current_num: Option<u64>,
    /// 集群创建时间
    pub create_time: Option<String>,
    /// 集群内实例ID列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_ids: Vec<String>,
    /// 高性能计算集群类型。
    pub hpc_cluster_type: Option<String>,
    /// 高性能计算集群对应的业务场景标识，当前只支持CDC。
    pub hpc_cluster_business_id: Option<String>,
    /// 高性能计算集群网络模式
    pub hpc_cluster_net_mode: Option<u64>,
    /// 高性能计算集群关联的标签列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// `ModifyHpcClusterAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/83219>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyHpcClusterAttributeRequest {
    /// 高性能计算集群ID。集群ID可通过 [查询高性能集群信息](https://cloud.tencent.com/document/api/213/83220) 接口获取。
    #[builder(into)]
    pub hpc_cluster_id: String,
    /// 高性能计算集群新名称，长度限制\[1-60\]。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 高性能计算集群新备注，长度\[1-256\]。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}
