//! 弹性集群相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 弹性容器集群内网访问LB信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterInternalLB {
    /// 是否开启内网访问LB
    #[builder(into)]
    pub enabled: Option<bool>,
    /// 内网访问LB关联的子网Id
    #[builder(into)]
    pub subnet_id: Option<String>,
}

/// 弹性容器集群公网访问负载均衡信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterPublicLB {
    /// 是否开启公网访问LB
    #[builder(into)]
    pub enabled: Option<bool>,
    /// 允许访问的来源CIDR列表
    #[builder(into)]
    pub allow_from_cidrs: Option<Vec<String>>,
    /// 安全策略放通单个IP或CIDR(例如: "192.168.1.0/24",默认为拒绝所有)
    #[builder(into)]
    pub security_policies: Option<Vec<String>>,
    /// 外网访问相关的扩展参数，格式为json
    #[builder(into)]
    pub extra_param: Option<String>,
    /// 新内外网功能，需要传递安全组
    #[builder(into)]
    pub security_group: Option<String>,
}

/// `CreateEKSClusterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52353>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateEKSClusterRequest {
    /// k8s版本号。可为1.18.4 1.20.6。
    #[builder(into)]
    pub k8_s_version: String,
    /// vpc 的Id
    #[builder(into)]
    pub vpc_id: String,
    /// 集群名称
    #[builder(into)]
    pub cluster_name: String,
    /// 子网Id 列表
    #[builder(into)]
    pub subnet_ids: Vec<String>,
    /// 集群描述信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_desc: Option<String>,
    /// Service CIDR 或 Serivce 所在子网Id
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_subnet_id: Option<String>,
    /// 集群自定义的Dns服务器信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_servers: Option<Vec<DnsServerConf>>,
    /// 扩展参数。须是map\[string\]string 的json 格式。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extra_param: Option<String>,
    /// 是否在用户集群内开启Dns。默认为true
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_vpc_core_dns: Option<bool>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到相应的资源实例，当前仅支持绑定标签到集群实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
    /// 子网信息列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_infos: Option<Vec<SubnetInfos>>,
}

/// `CreateEKSClusterResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52353>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateEKSClusterResponse {
    /// 弹性集群Id
    pub cluster_id: Option<String>,
}

/// `CreateEksLogConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/102409>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateEksLogConfigRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 日志采集配置的json表达
    #[builder(into)]
    pub log_config: String,
    /// 日志集ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_id: Option<String>,
}

/// `CreateEksLogConfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/102409>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateEksLogConfigResponse {
    /// 日志采集topicid
    pub topic_id: Option<String>,
}

/// `DeleteEKSClusterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52352>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteEKSClusterRequest {
    /// 弹性集群Id
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeEKSClusterCredentialRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52351>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEKSClusterCredentialRequest {
    /// 集群Id
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeEKSClusterCredentialResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52351>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEKSClusterCredentialResponse {
    /// 集群的接入地址信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub addresses: Vec<IPAddress>,
    /// 集群的认证信息（token只有请求是主账号才返回，子账户请使用返回的kubeconfig）
    pub credential: Option<ClusterCredential>,
    /// 集群的公网访问信息
    pub public_lb: Option<ClusterPublicLB>,
    /// 集群的内网访问信息
    pub internal_lb: Option<ClusterInternalLB>,
    /// 标记是否新的内外网功能
    pub proxy_lb: Option<bool>,
    /// 连接用户集群k8s 的Config。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub kubeconfig: Option<SecretString>,
}

impl DescribeEKSClusterCredentialResponse {
    /// 暴露 kubeconfig 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn kubeconfig(&self) -> Option<&str> {
        self.kubeconfig
            .as_ref()
            .map(secrecy::ExposeSecret::expose_secret)
    }
}

/// `DescribeEKSClustersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52350>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEKSClustersRequest {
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
    /// 过滤条件,当前只支持按照单个条件ClusterName进行过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeEKSClustersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52350>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEKSClustersResponse {
    /// 集群总个数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 集群信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub clusters: Vec<EksCluster>,
}

/// `DescribePostNodeResourcesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99168>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePostNodeResourcesRequest {
    /// 集群 ID
    #[builder(into)]
    pub cluster_id: String,
    /// 节点名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_name: Option<String>,
}

/// `DescribePostNodeResourcesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99168>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePostNodeResourcesResponse {
    /// Pod详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pod_set: Vec<SuperNodeResource>,
    /// 预留券详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub reserved_instance_set: Vec<SuperNodeResource>,
}

/// Eks 自定义域名服务器 配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DnsServerConf {
    /// 域名。空字符串表示所有域名。
    #[builder(into)]
    pub domain: Option<String>,
    /// dns 服务器地址列表。地址格式 ip:port
    #[builder(into)]
    pub dns_servers: Option<Vec<String>>,
}

/// 弹性集群信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EksCluster {
    /// 集群Id
    pub cluster_id: Option<String>,
    /// 集群名称
    pub cluster_name: Option<String>,
    /// Vpc Id
    pub vpc_id: Option<String>,
    /// 子网列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subnet_ids: Vec<String>,
    /// k8s 版本号
    pub k8_s_version: Option<String>,
    /// 集群状态(running 运行中，initializing 初始化中，Failed 异常，Idling 空闲中，Activating 激活中，Terminating 删除中)
    pub status: Option<String>,
    /// 集群描述信息
    pub cluster_desc: Option<String>,
    /// 集群创建时间
    pub created_time: Option<String>,
    /// Service 子网Id
    pub service_subnet_id: Option<String>,
    /// 集群的自定义dns 服务器信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dns_servers: Vec<DnsServerConf>,
    /// 将来删除集群时是否要删除cbs。默认为 FALSE
    pub need_delete_cbs: Option<bool>,
    /// 是否在用户集群内开启Dns。默认为TRUE
    pub enable_vpc_core_dns: Option<bool>,
    /// 标签描述列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_specification: Vec<TagSpecification>,
}

/// `EnableEksEventPersistenceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/127837>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableEksEventPersistenceRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// cls服务的logsetID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_id: Option<String>,
    /// cls服务的topicID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// topic所在region
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_region: Option<String>,
}

/// 子网信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubnetInfos {
    /// 子网id
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// 子网节点名称
    #[builder(into)]
    pub name: Option<String>,
    /// 安全组id
    #[builder(into)]
    pub security_groups: Option<Vec<String>>,
    /// 系统，默认linux
    #[builder(into)]
    pub os: Option<String>,
    /// 硬件架构，默认amd64
    #[builder(into)]
    pub arch: Option<String>,
}

/// `UpdateEKSClusterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52349>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateEKSClusterRequest {
    /// 弹性集群Id
    #[builder(into)]
    pub cluster_id: String,
    /// 弹性集群名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_name: Option<String>,
    /// 弹性集群描述信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_desc: Option<String>,
    /// 子网Id 列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_ids: Option<Vec<String>>,
    /// 弹性容器集群公网访问LB信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub public_lb: Option<ClusterPublicLB>,
    /// 弹性容器集群内网访问LB信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub internal_lb: Option<ClusterInternalLB>,
    /// Service 子网Id
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_subnet_id: Option<String>,
    /// 集群自定义的dns 服务器信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_servers: Option<Vec<DnsServerConf>>,
    /// 是否清空自定义dns 服务器设置。为1 表示 是。其他表示 否。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub clear_dns_server: Option<String>,
    /// 将来删除集群时是否要删除cbs。默认为 FALSE
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub need_delete_cbs: Option<bool>,
    /// 标记是否是新的内外网。默认为false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_lb: Option<bool>,
    /// 扩展参数。须是map\[string\]string 的json 格式。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extra_param: Option<String>,
}
