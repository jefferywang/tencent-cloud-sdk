//! 伸缩组相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 集群关联的伸缩组最大实例数最小值实例数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AutoScalingGroupRange {
    /// 伸缩组最小实例数
    #[builder(into)]
    pub min_size: Option<i64>,
    /// 伸缩组最大实例数
    #[builder(into)]
    pub max_size: Option<i64>,
}

/// 集群关联的伸缩组信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterAsGroup {
    /// 伸缩组ID
    pub auto_scaling_group_id: Option<String>,
    /// 伸缩组状态(开启 enabled 开启中 enabling 关闭 disabled 关闭中 disabling 更新中 updating 删除中 deleting 开启缩容中
    /// scaleDownEnabling 关闭缩容中 scaleDownDisabling)
    pub status: Option<String>,
    /// 节点是否设置成不可调度
    pub is_unschedulable: Option<bool>,
    /// 伸缩组的label列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub labels: Vec<Label>,
    /// 创建时间
    pub created_time: Option<String>,
}

/// 集群伸缩组属性
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterAsGroupAttribute {
    /// 伸缩组ID
    #[builder(into)]
    pub auto_scaling_group_id: Option<String>,
    /// 是否开启
    #[builder(into)]
    pub auto_scaling_group_enabled: Option<bool>,
    /// 伸缩组最大最小实例数
    #[builder(into)]
    pub auto_scaling_group_range: Option<AutoScalingGroupRange>,
}

/// `DeleteClusterAsGroupsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37978>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterAsGroupsRequest {
    /// 集群ID，通过[DescribeClusters](https://cloud.tencent.com/document/api/457/31862)接口获取。
    #[builder(into)]
    pub cluster_id: String,
    /// 集群伸缩组ID的列表
    #[builder(into)]
    pub auto_scaling_group_ids: Vec<String>,
    /// 是否保留伸缩组中的节点(默认值： false(不保留))
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keep_instance: Option<bool>,
}

/// `DescribeClusterAsGroupsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/40471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterAsGroupsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 伸缩组ID列表，如果为空，表示拉取集群关联的所有伸缩组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_scaling_group_ids: Option<Vec<String>>,
    /// 偏移量，默认为0。关于Offset的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。关于Limit的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeClusterAsGroupsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/40471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterAsGroupsResponse {
    /// 集群关联的伸缩组总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 集群关联的伸缩组列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cluster_as_group_set: Vec<ClusterAsGroup>,
}

/// `ModifyClusterAsGroupAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/40470>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterAsGroupAttributeRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群关联的伸缩组属性
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_as_group_attribute: Option<ClusterAsGroupAttribute>,
}
