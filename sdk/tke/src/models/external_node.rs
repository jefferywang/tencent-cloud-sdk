//! 注册节点相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 开启注册节点池支持配置信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterExternalConfig {
    /// 容器网络类型，支持：HostNetwork、CiliumBGP
    #[builder(into)]
    pub network_type: Option<String>,
    /// 子网ID
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// 集群CIDR，网络模式HostNetwork 时无需填写
    #[builder(into)]
    pub cluster_cidr: Option<String>,
    /// 【已废弃】是否开启专线连接能力
    #[deprecated(note = "已废弃，开启注册节点池支持时无需再传入")]
    #[builder(into)]
    pub enabled: Option<bool>,
    /// ProxyCLBMode 枚举值： Dedicated： 默认，独立专属 CLB 元素 Shared： 复用支撑面 CLB 默认值：Dedicated
    #[builder(into)]
    pub proxy_clb_mode: Option<String>,
}

/// `CreateExternalNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129229>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateExternalNodePoolRequest {
    /// 集群Id
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池名称
    #[builder(into)]
    pub name: String,
    /// 运行时
    #[builder(into)]
    pub container_runtime: String,
    /// 运行时版本
    #[builder(into)]
    pub runtime_version: String,
    /// 注册节点标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub labels: Option<Vec<Label>>,
    /// 注册节点污点
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub taints: Option<Vec<Taint>>,
    /// 注册节点高级设置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_advanced_settings: Option<InstanceAdvancedSettings>,
    /// 删除保护开关
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deletion_protection: Option<bool>,
    /// 节点类型，支持 CPU、GPU
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_type: Option<String>,
}

/// `CreateExternalNodePoolResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129229>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateExternalNodePoolResponse {
    /// 节点池ID
    pub node_pool_id: Option<String>,
}

/// `DeleteExternalNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129227>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteExternalNodePoolRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 注册节点池ID列表
    #[builder(into)]
    pub node_pool_ids: Vec<String>,
    /// 是否强制删除，在注册节点上有pod的情况下，如果选择非强制删除，则删除会失败
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force: Option<bool>,
}

/// `DeleteExternalNodeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129228>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteExternalNodeRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 注册节点列表
    #[builder(into)]
    pub names: Vec<String>,
    /// 是否强制删除：如果注册节点上有运行中Pod，则非强制删除状态下不会进行删除
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force: Option<bool>,
}

/// `DescribeExternalNodePoolsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129225>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeExternalNodePoolsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeExternalNodePoolsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129225>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeExternalNodePoolsResponse {
    /// 节点池总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 注册节点池列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub node_pool_set: Vec<ExternalNodePool>,
}

/// `DescribeExternalNodeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129226>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeExternalNodeRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_pool_id: Option<String>,
    /// 节点名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub names: Option<Vec<String>>,
}

/// `DescribeExternalNodeResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129226>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeExternalNodeResponse {
    /// 节点列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub nodes: Vec<ExternalNode>,
    /// 节点总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeExternalNodeScriptRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129224>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeExternalNodeScriptRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 注册节点池ID
    #[builder(into)]
    pub node_pool_id: String,
    /// 网卡名
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interface: Option<String>,
    /// 节点名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 是否内网获取节点初始化脚本
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub internal: Option<bool>,
}

/// `DescribeExternalNodeScriptResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129224>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeExternalNodeScriptResponse {
    /// 添加脚本cos下载链接
    pub link: Option<String>,
    /// cos临时密钥（敏感，受 [`SecretString`] 保护）
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub token: Option<SecretString>,
    /// 添加脚本下载命令
    pub command: Option<String>,
}

/// `DescribeExternalNodeSupportConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/101767>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeExternalNodeSupportConfigRequest {
    /// 集群Id，可通过查看集群的基本信息-\>基础信息页获取
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeExternalNodeSupportConfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/101767>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeExternalNodeSupportConfigResponse {
    /// 用于分配集群容器和服务 IP 的 CIDR，不得与 VPC CIDR 冲突，也不得与同 VPC 内其他集群 CIDR 冲突。且网段范围必须在内网网段内，例如:10.1.0.0/14,
    /// 192.168.0.1/18,172.16.0.0/16。
    pub cluster_cidr: Option<String>,
    /// 集群网络插件类型，支持：CiliumOverlay、HostNetwork
    pub network_type: Option<String>,
    /// 子网ID
    pub subnet_id: Option<String>,
    /// 是否开启注册节点专线连接支持
    pub enabled: Option<bool>,
    /// 节点所属交换机的BGP AS 号
    pub r#as: Option<String>,
    /// 节点所属交换机的交换机 IP
    pub switch_ip: Option<String>,
    /// 开启注册节点池状态，支持 Initializing、InitFailed、Enabled、Disabled
    pub status: Option<String>,
    /// 如果开启失败原因
    pub failed_reason: Option<String>,
    /// 内网访问地址
    pub master: Option<String>,
    /// 镜像仓库代理地址
    pub proxy: Option<String>,
    /// 开启注册节点能力的进度
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub progress: Vec<Step>,
    /// 是否开启注册节点公网连接支持
    pub enabled_public_connect: Option<bool>,
    /// 注册节点公网版公网连接地址
    pub public_connect_url: Option<String>,
    /// 注册节点公网版自定义域名
    pub public_custom_domain: Option<String>,
}

/// `DrainExternalNodeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129223>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DrainExternalNodeRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 节点名
    #[builder(into)]
    pub name: String,
}

/// `EnableExternalNodeSupportRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129222>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableExternalNodeSupportRequest {
    /// 集群Id
    #[builder(into)]
    pub cluster_id: String,
    /// 开启注册节点池支持配置信息
    #[builder(into)]
    pub cluster_external_config: ClusterExternalConfig,
}

/// 注册节点
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExternalNode {
    /// 注册节点名称
    pub name: Option<String>,
    /// 注册节点所属节点池
    pub node_pool_id: Option<String>,
    /// 注册节点IP地址
    pub ip: Option<String>,
    /// 注册节点地域
    pub location: Option<String>,
    /// 注册节点状态 枚举值： Running： 运行中 Failed： 异常状态 Terminating： 删除中 Draining： 驱逐中
    pub status: Option<String>,
    /// 创建时间
    pub created_time: Option<String>,
    /// 异常原因
    pub reason: Option<String>,
    /// 是否封锁。true表示已封锁，false表示未封锁
    pub unschedulable: Option<bool>,
}

/// 注册节点池信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExternalNodePool {
    /// 注册节点池ID
    pub node_pool_id: Option<String>,
    /// 注册节点池名称
    pub name: Option<String>,
    /// 节点池生命周期
    pub life_state: Option<String>,
    /// 集群CIDR
    pub cluster_cidr: Option<String>,
    /// 集群网络插件类型
    pub network_type: Option<String>,
    /// 注册节点运行时配置
    pub runtime_config: Option<RuntimeConfig>,
    /// 注册节点标签
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub labels: Vec<Label>,
    /// 注册节点污点
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub taints: Vec<Taint>,
    /// 注册节点高级设置
    pub instance_advanced_settings: Option<InstanceAdvancedSettings>,
    /// 删除保护开关
    pub deletion_protection: Option<bool>,
    /// 注册节点类型
    pub node_type: Option<String>,
}

/// `ModifyExternalNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/129221>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyExternalNodePoolRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池ID
    #[builder(into)]
    pub node_pool_id: String,
    /// 节点池名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 注册节点标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub labels: Option<Vec<Label>>,
    /// 注册节点污点
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub taints: Option<Vec<Taint>>,
    /// 删除保护开关
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deletion_protection: Option<bool>,
    /// base64 编码的用户脚本, 此脚本会在 k8s 组件运行后执行, 需要用户保证脚本的可重入及重试逻辑, 脚本及其生成的日志文件可在节点的 /data/ccs_userscript/
    /// 路径查看
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_script: Option<String>,
}

/// 执行步骤信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Step {
    /// 名称
    pub name: Option<String>,
    /// 开始时间
    pub start_at: Option<String>,
    /// 结束时间
    pub end_at: Option<String>,
    /// 当前状态
    pub status: Option<String>,
    /// 执行信息
    pub message: Option<String>,
    /// 错误详情
    pub detail: Option<String>,
}
