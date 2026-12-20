//! 网络相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `AddClusterCIDRRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59036>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AddClusterCIDRRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 增加的ClusterCIDR
    #[builder(into)]
    pub cluster_cid_rs: Vec<String>,
    /// 是否忽略ClusterCIDR与VPC路由表的冲突，默认false，为true时忽略冲突
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ignore_cluster_cidr_conflict: Option<bool>,
}

/// `AddVpcCniSubnetsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/56371>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AddVpcCniSubnetsRequest {
    /// 集群 ID，请[登录控制台](https://console.cloud.tencent.com/tke2/cluster)在集群列表复制ID
    #[builder(into)]
    pub cluster_id: String,
    /// 为集群容器网络增加的子网列表
    #[builder(into)]
    pub subnet_ids: Vec<String>,
    /// 集群所属的VPC的ID
    #[builder(into)]
    pub vpc_id: String,
    /// 是否同步添加 vpc 网段到 ip-masq-agent-config 的 NonMasqueradeCIDRs 字段，默认 false 会同步添加
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub skip_adding_non_masquerade_cid_rs: Option<bool>,
}

/// `CreateClusterRouteRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37186>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterRouteRequest {
    /// 路由表名称。
    #[builder(into)]
    pub route_table_name: String,
    /// 目的节点的 PodCIDR
    #[builder(into)]
    pub destination_cidr_block: String,
    /// 下一跳地址，即目的节点的内网 IP 地址
    #[builder(into)]
    pub gateway_ip: String,
}

/// `CreateClusterRouteTableRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37185>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterRouteTableRequest {
    /// 路由表名称，一般为集群ID
    #[builder(into)]
    pub route_table_name: String,
    /// 路由表CIDR
    #[builder(into)]
    pub route_table_cidr_block: String,
    /// 路由表绑定的VPC
    #[builder(into)]
    pub vpc_id: String,
    /// 是否忽略CIDR与 vpc 路由表的冲突， 0 表示不忽略，1表示忽略。默认不忽略
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ignore_cluster_cidr_conflict: Option<i64>,
}

/// `DeleteClusterRouteRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37184>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterRouteRequest {
    /// 路由表名称。
    #[builder(into)]
    pub route_table_name: String,
    /// 下一跳地址。
    #[builder(into)]
    pub gateway_ip: String,
    /// 目的端CIDR。
    #[builder(into)]
    pub destination_cidr_block: String,
}

/// `DeleteClusterRouteTableRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37183>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterRouteTableRequest {
    /// 路由表名称
    #[builder(into)]
    pub route_table_name: String,
}

/// `DescribeClusterRouteTablesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37182>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterRouteTablesRequest {}

/// `DescribeClusterRouteTablesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37182>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterRouteTablesResponse {
    /// 符合条件的实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 集群路由表对象。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub route_table_set: Vec<RouteTableInfo>,
}

/// `DescribeClusterRoutesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37181>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterRoutesRequest {
    /// 路由表名称。与集群 ID 一致，可以到[集群控制台](https://console.cloud.tencent.com/tke2)进行复制。
    #[builder(into)]
    pub route_table_name: String,
    /// 过滤条件,当前只支持按照单个条件GatewayIP进行过滤（可选）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeClusterRoutesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37181>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterRoutesResponse {
    /// 符合条件的实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 集群路由对象。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub route_set: Vec<RouteInfo>,
}

/// `DescribeEnableVpcCniProgressRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/55758>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEnableVpcCniProgressRequest {
    /// 开启vpc-cni的集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeEnableVpcCniProgressResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/55758>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEnableVpcCniProgressResponse {
    /// 任务进度的描述：Running/Succeed/Failed
    pub status: Option<String>,
    /// 当任务进度为Failed时，对任务状态的进一步描述，例如IPAMD组件安装失败
    pub error_message: Option<String>,
}

/// `DescribeIPAMDRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/101765>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeIPAMDRequest {
    /// 集群 ID，请[登录控制台](https://console.cloud.tencent.com/tke2/cluster)在集群列表复制ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeIPAMDResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/101765>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeIPAMDResponse {
    /// 是否安装了eniipamd组件
    pub enable_ipamd: Option<bool>,
    /// 是否开启自定义podcidr，默认为false，已安装eniipamd组件才意义
    pub enable_customized_pod_cidr: Option<bool>,
    /// 是否不开启vpccni模式，默认为false，已安装eniipamd组件才意义
    pub disable_vpc_cni_mode: Option<bool>,
    /// 组件状态，已安装eniipamd组件才会有值
    pub phase: Option<String>,
    /// 错误信息，已安装eniipamd组件且状态为非running才会有错误信息
    pub reason: Option<String>,
    /// 子网信息，已安装eniipamd组件才会有值
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subnet_ids: Vec<String>,
    /// 固定ip回收时间，已安装eniipamd组件才会有值
    pub claim_expired_duration: Option<String>,
    /// 是否开启了中继网卡模式
    pub enable_trunking_eni: Option<bool>,
}

/// `DescribeRouteTableConflictsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37180>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRouteTableConflictsRequest {
    /// 路由表CIDR
    #[builder(into)]
    pub route_table_cidr_block: String,
    /// 路由表绑定的VPC，请到 [VPC 控制台](https://console.cloud.tencent.com/vpc/vpc)复制 VPC ID
    #[builder(into)]
    pub vpc_id: String,
}

/// `DescribeRouteTableConflictsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/37180>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRouteTableConflictsResponse {
    /// 路由表是否冲突。
    pub has_conflict: Option<bool>,
    /// 路由表冲突列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub route_table_conflict_set: Vec<RouteTableConflict>,
}

/// `DescribeVpcCniPodLimitsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59275>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeVpcCniPodLimitsRequest {
    /// 查询的机型所在可用区，如：ap-guangzhou-3，默认为空，即不按可用区过滤信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 查询的实例机型系列信息，如：S5，默认为空，即不按机型系列过滤信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_family: Option<String>,
    /// 查询的实例机型信息，如：S5.LARGE8，默认为空，即不按机型过滤信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_type: Option<String>,
}

/// `DescribeVpcCniPodLimitsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59275>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeVpcCniPodLimitsResponse {
    /// 机型数据数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 机型信息及其可支持的最大VPC-CNI模式Pod数量信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pod_limits_instance_set: Vec<PodLimitsInstance>,
}

/// `DisableVpcCniNetworkTypeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59035>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableVpcCniNetworkTypeRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `EnableVpcCniNetworkTypeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/55757>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableVpcCniNetworkTypeRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 开启vpc-cni的模式，tke-route-eni开启的是策略路由模式，tke-direct-eni开启的是独立网卡模式
    #[builder(into)]
    pub vpc_cni_type: String,
    /// 是否开启固定IP模式
    #[builder(into)]
    pub enable_static_ip: bool,
    /// 使用的容器子网
    #[builder(into)]
    pub subnets: Vec<String>,
    /// 在固定IP模式下，Pod销毁后退还IP的时间，传参必须大于300；不传默认IP永不销毁。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expired_seconds: Option<u64>,
    /// 是否同步添加 vpc 网段到 ip-masq-agent-config 的 NonMasqueradeCIDRs 字段，默认 false 会同步添加
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub skip_adding_non_masquerade_cid_rs: Option<bool>,
}

/// 某机型可支持的最大 VPC-CNI 模式的 Pod 数量
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PodLimitsByType {
    /// TKE共享网卡非固定IP模式可支持的Pod数量
    pub tke_route_eni_non_static_ip: Option<i64>,
    /// TKE共享网卡固定IP模式可支持的Pod数量
    pub tke_route_eni_static_ip: Option<i64>,
    /// TKE独立网卡模式可支持的Pod数量
    pub tke_direct_eni: Option<i64>,
    /// TKE中继网卡模式可支持的Pod数量
    pub tke_sub_eni: Option<i64>,
}

/// 机型信息和其可支持的最大VPC-CNI模式Pod数量信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PodLimitsInstance {
    /// 机型所在可用区
    pub zone: Option<String>,
    /// 机型所属机型族
    pub instance_family: Option<String>,
    /// 实例机型名称
    pub instance_type: Option<String>,
    /// 机型可支持的最大VPC-CNI模式Pod数量信息
    pub pod_limits: Option<PodLimitsByType>,
}

/// 集群路由对象
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RouteInfo {
    /// 路由表名称。
    pub route_table_name: Option<String>,
    /// 目的端CIDR。
    pub destination_cidr_block: Option<String>,
    /// 下一跳地址。
    pub gateway_ip: Option<String>,
}

/// 路由表冲突对象
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RouteTableConflict {
    /// 路由表类型。 枚举值：CcsCluster、Vpc、VpcRouteTable、CcsClusterRouteTable
    pub route_table_type: Option<String>,
    /// 路由表CIDR。
    pub route_table_cidr_block: Option<String>,
    /// 路由表名称。
    pub route_table_name: Option<String>,
    /// 路由表ID。
    pub route_table_id: Option<String>,
}

/// 集群路由表对象
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RouteTableInfo {
    /// 路由表名称。
    pub route_table_name: Option<String>,
    /// 路由表CIDR。
    pub route_table_cidr_block: Option<String>,
    /// VPC实例ID。
    pub vpc_id: Option<String>,
}
