//! 超级节点相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// AgentPlugin 安装配置，包含域名、Chart 版本和外部 PostgreSQL 连接信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AgentPluginConfig {
    /// Helm Chart 版本，一般无需指定
    #[builder(into)]
    pub chart_version: Option<String>,
    /// 外部 PostgreSQL 内网地址；配置后跳过内置 PostgreSQL
    #[builder(into)]
    pub host: Option<String>,
    /// 外部 PostgreSQL 密码，配置 Host 时必填。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 外部 PostgreSQL 端口
    #[builder(into)]
    pub port: Option<i64>,
    /// SSL 模式，取值：disable / require / verify-full
    #[builder(into)]
    pub ssl_mode: Option<String>,
    /// Agent 实例访问域名，不填则不创建域名路由
    #[builder(into)]
    pub service_domain: Option<String>,
    /// 外部 PostgreSQL 用户名，配置 Host 时必填
    #[builder(into)]
    pub username: Option<String>,
}

/// `CreateClusterVirtualNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85354>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterVirtualNodePoolRequest {
    /// 集群ID，通过DescribeClusters接口获取
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池名称
    #[builder(into)]
    pub name: String,
    /// 安全组ID列表
    #[builder(into)]
    pub security_group_ids: Vec<String>,
    /// 子网ID列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_ids: Option<Vec<String>>,
    /// 虚拟节点label
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub labels: Option<Vec<Label>>,
    /// 虚拟节点taint
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub taints: Option<Vec<Taint>>,
    /// 节点列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_nodes: Option<Vec<VirtualNodeSpec>>,
    /// 删除保护开关，默认关闭
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deletion_protection: Option<bool>,
    /// 节点池操作系统： linux（默认） windows
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub os: Option<String>,
    /// 子网资源分配策略，精确控制各子网之间的资源分配比例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_allocation_policy: Option<SubnetAllocationPolicy>,
    /// AgentPlugin 安装配置。传入即表示需要安装（即使是空对象 {}）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub agent_plugin: Option<AgentPluginConfig>,
}

/// `CreateClusterVirtualNodePoolResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85354>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateClusterVirtualNodePoolResponse {
    /// 节点池ID
    pub node_pool_id: Option<String>,
}

/// `CreateClusterVirtualNodeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85355>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterVirtualNodeRequest {
    /// 集群ID，通过DescribeClusters接口获取
    #[builder(into)]
    pub cluster_id: String,
    /// 虚拟节点所属节点池，通过DescribeNodePools接口获取
    #[builder(into)]
    pub node_pool_id: String,
    /// 虚拟节点所属子网，SubnetId、SubnetIds、VirtualNodes必选一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// 虚拟节点子网ID列表，SubnetId、SubnetIds、VirtualNodes必选一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_ids: Option<Vec<String>>,
    /// 虚拟节点列表，SubnetId、SubnetIds、VirtualNodes必选一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_nodes: Option<Vec<VirtualNodeSpec>>,
}

/// `CreateClusterVirtualNodeResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85355>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateClusterVirtualNodeResponse {
    /// 虚拟节点名称
    pub node_name: Option<String>,
}

/// `DeleteClusterVirtualNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85352>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterVirtualNodePoolRequest {
    /// 集群ID，通过DescribeClusters接口获取
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池ID，通过DescribeNodePools接口获取
    #[builder(into)]
    pub node_pool_ids: Vec<String>,
    /// 是否强制删除，在超级节点上有pod的情况下，如果选择非强制删除，则删除会失败
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force: Option<bool>,
}

/// `DeleteClusterVirtualNodeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85353>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterVirtualNodeRequest {
    /// 集群ID，通过DescribeClusters接口获取
    #[builder(into)]
    pub cluster_id: String,
    /// 虚拟节点ID列表
    #[builder(into)]
    pub node_names: Vec<String>,
    /// 是否强制删除：如果虚拟节点上有运行中Pod，则非强制删除状态下不会进行删除
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force: Option<bool>,
}

/// `DescribeClusterVirtualNodePoolsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85350>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterVirtualNodePoolsRequest {
    /// 集群ID，通过DescribeClusters接口获取
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeClusterVirtualNodePoolsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85350>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterVirtualNodePoolsResponse {
    /// 节点池总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 虚拟节点池列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub node_pool_set: Vec<VirtualNodePool>,
}

/// `DescribeClusterVirtualNodeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85351>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterVirtualNodeRequest {
    /// 集群ID，通过DescribeClusters接口获取
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池ID，通过DescribeNodePools接口获取
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_pool_id: Option<String>,
    /// 节点名称，可搜索DescribeClusterVirtualNode接口节点
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_names: Option<Vec<String>>,
}

/// `DescribeClusterVirtualNodeResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85351>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterVirtualNodeResponse {
    /// 节点列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub nodes: Vec<VirtualNode>,
    /// 节点总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribePodChargeInfoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/107507>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePodChargeInfoRequest {
    /// 集群 ID。TKE 集群可通过 [DescribeClusters](https://cloud.tencent.com/document/api/457/31862) 接口返回值中的ClusterId获取。
    #[builder(into)]
    pub cluster_id: String,
    /// 命名空间
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub namespace: Option<String>,
    /// Pod名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// Pod的Uid，可以通过Uids 来批量查询，也可以通过 Namespace 和 Name 来查询某个 Pod 的计费信息。Uids 不传时，Namespace 和 Name 必须同时传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uids: Option<Vec<String>>,
}

/// `DescribePodChargeInfoResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/107507>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePodChargeInfoResponse {
    /// Pod计费信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub charge_info_set: Vec<PodChargeInfo>,
}

/// `DrainClusterVirtualNodeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85349>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DrainClusterVirtualNodeRequest {
    /// 集群ID，通过DescribeClusters接口获取
    #[builder(into)]
    pub cluster_id: String,
    /// 节点ID
    #[builder(into)]
    pub node_name: String,
}

/// `ModifyClusterVirtualNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/85348>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterVirtualNodePoolRequest {
    /// 集群ID，通过DescribeClusters接口获取
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池ID，通过DescribeNodePools接口获取
    #[builder(into)]
    pub node_pool_id: String,
    /// 节点池名称，必须修改至少一个参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 安全组ID列表，必须修改至少一个参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
    /// 虚拟节点label，必须修改至少一个参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub labels: Option<Vec<Label>>,
    /// 虚拟节点taint，必须修改至少一个参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub taints: Option<Vec<Taint>>,
    /// 删除保护开关，必须修改至少一个参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deletion_protection: Option<bool>,
    /// 子网分配策略
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_allocation_policy: Option<SubnetAllocationPolicy>,
}

/// Pod计费信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PodChargeInfo {
    /// Pod计费开始时间
    pub start_time: Option<String>,
    /// Pod的Uid
    pub uid: Option<String>,
    /// Pod的CPU
    pub cpu: Option<f64>,
    /// Pod的内存
    pub memory: Option<f64>,
    /// Pod类型：intel、amd、v100、t4、a10\*gnv4、a10\*gnv4v等。
    pub r#type: Option<String>,
    /// Pod是GPU时，表示GPU卡数
    pub gpu: Option<String>,
    /// 计费类型 PREPAID：Pod调度到包月超级节点 POSTPAID_BY_HOUR：按量计费 RESERVED_INSTANCE：上个周期被预留券抵扣 SPOT：竞价实例 TPOD：特惠实例
    pub charge_type: Option<String>,
    /// 命名空间
    pub namespace: Option<String>,
    /// Pod名称
    pub name: Option<String>,
}

/// 子网资源分配
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubnetAllocation {
    /// 子网 ID
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// 分配比例（百分比），所有 Ratio 之和必须等于 100
    #[builder(into)]
    pub ratio: Option<u64>,
}

/// 子网资源分配策略，精确控制各子网之间的资源分配比例。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubnetAllocationPolicy {
    /// 子网分配列表
    #[builder(into)]
    pub allocations: Option<Vec<SubnetAllocation>>,
}

/// 虚拟节点
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VirtualNode {
    /// 虚拟节点名称
    pub name: Option<String>,
    /// 虚拟节点所属子网
    pub subnet_id: Option<String>,
    /// 虚拟节点状态
    pub phase: Option<String>,
    /// 创建时间
    pub created_time: Option<String>,
}

/// 虚拟节点池
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VirtualNodePool {
    /// 节点池ID
    pub node_pool_id: Option<String>,
    /// 子网列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subnet_ids: Vec<String>,
    /// 节点池名称
    pub name: Option<String>,
    /// 节点池生命周期 creating：创建中 normal：正常 updating：更新中
    pub life_state: Option<String>,
    /// 虚拟节点label
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub labels: Vec<Label>,
    /// 虚拟节点taint
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub taints: Vec<Taint>,
    /// 子网分配策略
    pub subnet_allocation_policy: Option<SubnetAllocationPolicy>,
}

/// 超级节点
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VirtualNodeSpec {
    /// 节点展示名称，建议不超过20个字符
    #[builder(into)]
    pub display_name: Option<String>,
    /// 子网ID
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// 腾讯云标签
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 按量配额
    #[builder(into)]
    pub quota: Option<SuperNodeResource>,
}
