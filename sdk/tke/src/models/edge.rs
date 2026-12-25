//! 边缘计算集群相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CheckEdgeClusterCIDRRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74870>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckEdgeClusterCIDRRequest {
    /// 集群的vpc-id
    #[builder(into)]
    pub vpc_id: String,
    /// 集群的pod CIDR
    #[builder(into)]
    pub pod_cidr: String,
    /// 集群的service CIDR
    #[builder(into)]
    pub service_cidr: String,
}

/// `CheckEdgeClusterCIDRResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74870>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckEdgeClusterCIDRResponse {
    /// 返回码，具体如下 -1 内部错误 0 没冲突 1 vpc 和 serviceCIDR 冲突 2 vpc 和 podCIDR 冲突 3 serviceCIDR 和 podCIDR 冲突
    pub conflict_code: Option<i64>,
    /// CIDR冲突描述信息。
    pub conflict_msg: Option<String>,
}

/// 集群创建过程
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterCondition {
    /// 集群创建过程类型
    pub r#type: Option<String>,
    /// 集群创建过程状态
    pub status: Option<String>,
    /// 最后一次探测到该状态的时间
    pub last_probe_time: Option<String>,
    /// 最后一次转换到该过程的时间
    pub last_transition_time: Option<String>,
    /// 转换到该过程的简明原因
    pub reason: Option<String>,
    /// 转换到该过程的更多信息
    pub message: Option<String>,
}

/// `CreateECMInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74869>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateECMInstancesRequest {
    /// 集群id，边缘集群需要先开启公网访问才能添加ecm节点
    #[builder(into)]
    pub cluster_id: String,
    /// 边缘模块id
    #[builder(into)]
    pub module_id: String,
    /// 需要创建实例的可用区及创建数目及运营商的列表
    #[builder(into)]
    pub zone_instance_count_isp_set: Vec<ECMZoneInstanceCountISP>,
    /// 密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 公网带宽，单位为Mbps
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub internet_max_bandwidth_out: Option<i64>,
    /// 镜像id
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_id: Option<String>,
    /// 实例名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 主机名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_name: Option<String>,
    /// 增强服务，包括云镜和云监控
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enhanced_service: Option<ECMEnhancedService>,
    /// 用户自定义脚本
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_data: Option<String>,
    /// 实例扩展信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub external: Option<String>,
    /// 实例所属安全组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
}

/// `CreateECMInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74869>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateECMInstancesResponse {
    /// ecm id 列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ecm_id_set: Vec<String>,
}

/// `CreateEdgeCVMInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/79153>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateEdgeCVMInstancesRequest {
    /// 集群id，边缘集群需要先开启公网访问才能添加cvm节点
    #[builder(into)]
    pub cluster_id: String,
    /// CVM创建透传参数，json化字符串格式，如需要保证扩展集群节点请求幂等性需要在此参数添加ClientToken字段，详见[CVM创建实例](https://cloud.tencent.com/document/product/213/15730)接口。
    #[builder(into)]
    pub run_instance_para: String,
    /// CVM所属Region
    #[builder(into)]
    pub cvm_region: String,
    /// CVM数量
    #[builder(into)]
    pub cvm_count: i64,
    /// 实例扩展信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub external: Option<String>,
    /// 用户自定义脚本
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_script: Option<String>,
    /// 是否开启弹性网卡功能
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_eni: Option<bool>,
}

/// `CreateEdgeCVMInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/79153>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateEdgeCVMInstancesResponse {
    /// cvm id 列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cvm_id_set: Vec<String>,
}

/// `CreateEdgeLogConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/78055>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateEdgeLogConfigRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 日志采集配置的json表达
    #[builder(into)]
    pub log_config: String,
    /// CLS日志集ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_id: Option<String>,
}

/// `CreateTKEEdgeClusterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74868>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateTKEEdgeClusterRequest {
    /// k8s版本号
    #[builder(into)]
    pub k8_s_version: String,
    /// vpc 的Id
    #[builder(into)]
    pub vpc_id: String,
    /// 集群名称
    #[builder(into)]
    pub cluster_name: String,
    /// 集群pod cidr
    #[builder(into)]
    pub pod_cidr: String,
    /// 集群service cidr
    #[builder(into)]
    pub service_cidr: String,
    /// 集群描述信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_desc: Option<String>,
    /// 集群高级设置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_advanced_settings: Option<EdgeClusterAdvancedSettings>,
    /// 节点上最大Pod数量
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_node_pod_num: Option<i64>,
    /// 边缘计算集群公网访问LB信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub public_lb: Option<EdgeClusterPublicLB>,
    /// 集群的级别
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_level: Option<String>,
    /// 集群是否支持自动升配
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_upgrade_cluster_level: Option<bool>,
    /// 集群计费方式
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub charge_type: Option<String>,
    /// 边缘集群版本，此版本区别于k8s版本，是整个集群各组件版本集合
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub edge_version: Option<String>,
    /// 边缘组件镜像仓库前缀
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub registry_prefix: Option<String>,
    /// 集群绑定的云标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<TagSpecification>,
}

/// `CreateTKEEdgeClusterResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74868>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateTKEEdgeClusterResponse {
    /// 边缘计算集群Id
    pub cluster_id: Option<String>,
}

/// `DeleteECMInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74867>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteECMInstancesRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// ecm id集合
    #[builder(into)]
    pub ecm_id_set: Vec<String>,
}

/// `DeleteEdgeCVMInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74866>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteEdgeCVMInstancesRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// cvm id集合
    #[builder(into)]
    pub cvm_id_set: Vec<String>,
}

/// `DeleteEdgeClusterInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74865>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteEdgeClusterInstancesRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 待删除实例ID数组
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `DeleteTKEEdgeClusterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74864>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteTKEEdgeClusterRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeAvailableTKEEdgeVersionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74863>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAvailableTKEEdgeVersionRequest {
    /// 填写ClusterId获取当前集群各个组件版本和最新版本
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_id: Option<String>,
}

/// `DescribeAvailableTKEEdgeVersionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74863>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAvailableTKEEdgeVersionResponse {
    /// 版本列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub versions: Vec<String>,
    /// 边缘集群最新版本
    pub edge_version_latest: Option<String>,
    /// 边缘集群当前版本
    pub edge_version_current: Option<String>,
}

/// `DescribeECMInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74862>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeECMInstancesRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 过滤条件 仅支持ecm-id过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeECMInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74862>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeECMInstancesResponse {
    /// 返回的实例相关信息列表的长度
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 返回的实例相关信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_info_set: Vec<String>,
}

/// `DescribeEdgeCVMInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74861>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEdgeCVMInstancesRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 过滤条件 仅支持cvm-id过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeEdgeCVMInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74861>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEdgeCVMInstancesResponse {
    /// 返回的实例相关信息列表的长度
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 返回的实例相关信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_info_set: Vec<String>,
}

/// `DescribeEdgeClusterInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74860>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEdgeClusterInstancesRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 查询总数
    #[builder(into)]
    pub limit: u64,
    /// 偏移量
    #[builder(into)]
    pub offset: u64,
    /// 过滤条件，仅支持NodeName过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeEdgeClusterInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74860>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEdgeClusterInstancesResponse {
    /// 该集群总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 节点信息集合
    pub instance_info_set: Option<String>,
}

/// `DescribeEdgeClusterUpgradeInfoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/81249>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEdgeClusterUpgradeInfoRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 要升级到的TKEEdge版本
    #[builder(into)]
    pub edge_version: String,
}

/// `DescribeEdgeClusterUpgradeInfoResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/81249>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEdgeClusterUpgradeInfoResponse {
    /// 可升级的集群组件及其版本
    pub component_version: Option<String>,
    /// 边缘集群当前版本
    pub edge_version_current: Option<String>,
    /// 边缘组件镜像仓库地址前缀，包含域名和命名空间
    pub registry_prefix: Option<String>,
    /// 集群升级状态，可能值：running、updating、failed
    pub cluster_upgrade_status: Option<String>,
    /// 集群升级中状态或者失败原因
    pub cluster_upgrade_status_reason: Option<String>,
}

/// `DescribeEdgeLogSwitchesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/78054>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEdgeLogSwitchesRequest {
    /// 集群ID列表
    #[builder(into)]
    pub cluster_ids: Vec<String>,
}

/// `DescribeEdgeLogSwitchesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/78054>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEdgeLogSwitchesResponse {
    /// 集群日志开关集合
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub switch_set: Vec<String>,
}

/// `DescribeTKEEdgeClusterCredentialRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74859>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTKEEdgeClusterCredentialRequest {
    /// 集群Id
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeTKEEdgeClusterCredentialResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74859>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTKEEdgeClusterCredentialResponse {
    /// 集群的接入地址信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub addresses: Vec<IPAddress>,
    /// 集群的认证信息
    pub credential: Option<ClusterCredential>,
    /// 集群的公网访问信息
    pub public_lb: Option<EdgeClusterPublicLB>,
    /// 集群的内网访问信息
    pub internal_lb: Option<EdgeClusterInternalLB>,
    /// 集群的CoreDns部署信息
    pub core_dns: Option<String>,
    /// 集群的健康检查多地域部署信息
    pub health_region: Option<String>,
    /// 集群的健康检查部署信息
    pub health: Option<String>,
    /// 是否部署GridDaemon以支持headless service
    pub grid_daemon: Option<String>,
    /// 公网访问kins集群
    pub unit_cluster: Option<String>,
}

/// `DescribeTKEEdgeClusterStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74858>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTKEEdgeClusterStatusRequest {
    /// 边缘计算容器集群Id
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeTKEEdgeClusterStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74858>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTKEEdgeClusterStatusResponse {
    /// 集群当前状态
    pub phase: Option<String>,
    /// 集群过程数组
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub conditions: Vec<ClusterCondition>,
}

/// `DescribeTKEEdgeClustersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74857>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTKEEdgeClustersRequest {
    /// 集群ID列表(为空时， 表示获取账号下所有集群)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_ids: Option<Vec<String>>,
    /// 偏移量,默认0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 最大输出条数，默认20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件,当前只支持按照ClusterName和云标签进行过滤,云标签过滤格式Tags:\["key1:value1","key2:value2"\]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeTKEEdgeClustersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74857>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTKEEdgeClustersResponse {
    /// 集群总个数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 集群信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub clusters: Vec<EdgeCluster>,
}

/// `DescribeTKEEdgeExternalKubeconfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74856>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTKEEdgeExternalKubeconfigRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeTKEEdgeExternalKubeconfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74856>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTKEEdgeExternalKubeconfigResponse {
    /// kubeconfig文件内容。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub kubeconfig: Option<SecretString>,
}

impl DescribeTKEEdgeExternalKubeconfigResponse {
    /// 暴露 kubeconfig 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn kubeconfig(&self) -> Option<&str> {
        self.kubeconfig
            .as_ref()
            .map(secrecy::ExposeSecret::expose_secret)
    }
}

/// `DescribeTKEEdgeScriptRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/70732>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTKEEdgeScriptRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 网卡名,指定边缘节点上kubelet向apiserver注册使用的网卡
    #[builder(into)]
    pub interface: String,
    /// 节点名字
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_name: Option<String>,
    /// json格式的节点配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub config: Option<String>,
    /// 可以下载某个历史版本的edgectl脚本，默认下载最新版本，edgectl版本信息可以在脚本里查看
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub script_version: Option<String>,
}

/// `DescribeTKEEdgeScriptResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/70732>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTKEEdgeScriptResponse {
    /// 下载链接
    pub link: Option<String>,
    /// 下载需要的 token（敏感，受 [`SecretString`] 保护）
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub token: Option<SecretString>,
    /// 下载命令
    pub command: Option<String>,
    /// edgectl脚本版本，默认拉取最新版本
    pub script_version: Option<String>,
}

/// ECM增强服务
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ECMEnhancedService {
    /// 是否开启云监控服务
    #[builder(into)]
    pub security_service: Option<ECMRunMonitorServiceEnabled>,
    /// 是否开启云镜服务
    #[builder(into)]
    pub monitor_service: Option<ECMRunSecurityServiceEnabled>,
}

/// ECM云监控服务
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ECMRunMonitorServiceEnabled {
    /// 是否开启
    #[builder(into)]
    pub enabled: Option<bool>,
}

/// ECM云镜服务
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ECMRunSecurityServiceEnabled {
    /// 是否开启
    #[builder(into)]
    pub enabled: Option<bool>,
    /// 云镜版本：0 基础版，1 专业版
    #[builder(into)]
    pub version: Option<i64>,
}

/// ECM实例可用区及对应的实例创建数目及运营商的组合
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ECMZoneInstanceCountISP {
    /// 创建实例的可用区
    #[builder(into)]
    pub zone: Option<String>,
    /// 在当前可用区欲创建的实例数目
    #[builder(into)]
    pub instance_count: Option<i64>,
    /// 运营商
    #[builder(into)]
    pub isp: Option<String>,
}

/// 边缘计算集群信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EdgeCluster {
    /// 集群Id
    pub cluster_id: Option<String>,
    /// 集群名称
    pub cluster_name: Option<String>,
    /// Vpc Id
    pub vpc_id: Option<String>,
    /// 集群pod cidr
    pub pod_cidr: Option<String>,
    /// 集群 service cidr
    pub service_cidr: Option<String>,
    /// k8s 版本号
    pub k8_s_version: Option<String>,
    /// 集群状态
    pub status: Option<String>,
    /// 集群描述信息
    pub cluster_desc: Option<String>,
    /// 集群创建时间
    pub created_time: Option<String>,
    /// 边缘集群版本
    pub edge_cluster_version: Option<String>,
    /// 节点最大Pod数
    pub max_node_pod_num: Option<i64>,
    /// 集群高级设置
    pub cluster_advanced_settings: Option<EdgeClusterAdvancedSettings>,
    /// 边缘容器集群级别
    pub level: Option<String>,
    /// 是否支持自动提升集群配置
    pub auto_upgrade_cluster_level: Option<bool>,
    /// 集群付费模式，支持POSTPAID_BY_HOUR或者PREPAID
    pub charge_type: Option<String>,
    /// 边缘集群组件的版本
    pub edge_version: Option<String>,
    /// 集群绑定的云标签
    pub tag_specification: Option<TagSpecification>,
}

/// 边缘容器集群高级配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EdgeClusterAdvancedSettings {
    /// 集群自定义参数
    #[builder(into)]
    pub extra_args: Option<EdgeClusterExtraArgs>,
    /// 运行时类型，支持"docker"和"containerd"，默认为docker
    #[builder(into)]
    pub runtime: Option<String>,
    /// 集群kube-proxy转发模式，支持"iptables"和"ipvs"，默认为iptables
    #[builder(into)]
    pub proxy_mode: Option<String>,
}

/// 边缘计算集群内网访问LB信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EdgeClusterInternalLB {
    /// 是否开启内网访问LB
    #[builder(into)]
    pub enabled: Option<bool>,
    /// 内网访问LB关联的子网Id
    #[builder(into)]
    pub subnet_id: Option<Vec<String>>,
}

/// 边缘计算集群公网访问负载均衡信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EdgeClusterPublicLB {
    /// 是否开启公网访问LB
    #[builder(into)]
    pub enabled: Option<bool>,
    /// 允许访问的公网cidr
    #[builder(into)]
    pub allow_from_cidrs: Option<Vec<String>>,
}

/// `ForwardTKEEdgeApplicationRequestV3Request` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76042>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ForwardTKEEdgeApplicationRequestV3Request {
    /// 请求集群addon的访问
    #[builder(into)]
    pub method: String,
    /// 请求集群addon的路径
    #[builder(into)]
    pub path: String,
    /// 请求集群addon后允许接收的数据格式
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub accept: Option<String>,
    /// 请求集群addon的数据格式
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content_type: Option<String>,
    /// 请求集群addon的数据
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub request_body: Option<String>,
    /// 集群名称，例如cls-1234abcd
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_name: Option<String>,
    /// 是否编码请求内容
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encoded_body: Option<String>,
}

/// `ForwardTKEEdgeApplicationRequestV3Response` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76042>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ForwardTKEEdgeApplicationRequestV3Response {
    /// 请求集群addon后返回的数据
    pub response_body: Option<String>,
}

/// `InstallEdgeLogAgentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/78053>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InstallEdgeLogAgentRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `UninstallEdgeLogAgentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/78052>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UninstallEdgeLogAgentRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `UpdateEdgeClusterVersionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/81248>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateEdgeClusterVersionRequest {
    /// 集群 Id
    #[builder(into)]
    pub cluster_id: String,
    /// 需要升级到的版本
    #[builder(into)]
    pub edge_version: String,
    /// 自定义边缘组件镜像仓库前缀
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub registry_prefix: Option<String>,
    /// 是否跳过预检查阶段
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub skip_pre_check: Option<bool>,
}

/// `UpdateTKEEdgeClusterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74855>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateTKEEdgeClusterRequest {
    /// 边缘计算集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 边缘计算集群名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_name: Option<String>,
    /// 边缘计算集群描述信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_desc: Option<String>,
    /// 边缘计算集群的pod cidr
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub pod_cidr: Option<String>,
    /// 边缘计算集群的service cidr
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_cidr: Option<String>,
    /// 边缘计算集群公网访问LB信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub public_lb: Option<EdgeClusterPublicLB>,
    /// 边缘计算集群内网访问LB信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub internal_lb: Option<EdgeClusterInternalLB>,
    /// 边缘计算集群的CoreDns部署信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub core_dns: Option<String>,
    /// 边缘计算集群的健康检查多地域部署信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub health_region: Option<String>,
    /// 边缘计算集群的健康检查部署信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub health: Option<String>,
    /// 边缘计算集群的GridDaemon部署信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub grid_daemon: Option<String>,
    /// 边缘集群开启自动升配
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_upgrade_cluster_level: Option<bool>,
    /// 边缘集群的集群规模
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_level: Option<String>,
}
