//! 节点相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `AddExistedInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/31865>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AddExistedInstancesRequest {
    /// 集群ID（请登录 TKE 控制台 获取集群 ID ）
    #[builder(into)]
    pub cluster_id: String,
    /// 实例列表，不支持竞价实例（请登录 CVM控制台 获取待添加节点ID ）
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 实例额外需要设置参数信息(默认值)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_advanced_settings: Option<InstanceAdvancedSettings>,
    /// 增强服务。通过该参数可以指定是否开启云安全、云监控等服务。若不指定该参数，则默认开启云监控、云安全服务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enhanced_service: Option<EnhancedService>,
    /// 节点登录信息（目前仅支持使用Password或者单个KeyIds）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub login_settings: Option<LoginSettings>,
    /// 重装系统时，可以指定修改实例的HostName(集群为HostName模式时，此参数必传，规则名称除不支持大写字符外与 CVM创建实例 接口HostName一致)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_name: Option<String>,
    /// 实例所属安全组。该参数可以通过调用 DescribeSecurityGroups 的返回值中的sgId字段来获取。若不指定该参数，则绑定默认安全组。（目前仅支持设置单个sgId）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
    /// 节点池选项
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_pool: Option<NodePoolOption>,
    /// 校验规则相关选项，可配置跳过某些校验规则。目前支持GlobalRouteCIDRCheck（跳过GlobalRouter的相关校验），VpcCniCIDRCheck（跳过VpcCni相关校验）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub skip_validate_options: Option<Vec<String>>,
    /// 参数InstanceAdvancedSettingsOverride数组用于定制化地配置各台instance，与InstanceIds顺序对应。当传入InstanceAdvancedSettingsOverrides数组时，将覆盖默认参数InstanceAdvancedSettings；当没有传入参数InstanceAdvancedSettingsOverrides时，InstanceAdvancedSettings参数对每台instance生效。参数InstanceAdvancedSettingsOverride数组的长度应与InstanceIds数组一致；当长度大于InstanceIds数组长度时将报错；当长度小于InstanceIds数组时，没有对应配置的instance将使用默认配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_advanced_settings_overrides: Option<Vec<InstanceAdvancedSettings>>,
    /// 添加已有节点时需要跳过的步骤，默认为空，当前支持 : ResetCVM——跳过 CVM 重装（请确保 TKE 的 UserData 已经写入 CVM）
    /// InstallRuntime——跳过运行时安装 ConfigRuntime——跳过运行时配置文件下发 InstallKubelet——跳过 kubelet 配置文件下发
    /// ConfigKubelet——跳过 kubelet安装
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub skip_options: Option<Vec<String>>,
    /// 节点镜像
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_id: Option<String>,
    /// 直接添加为原生节点
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_type: Option<String>,
    /// 云标签列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 自动续费标识，NOTIFY_AND_AUTO_RENEW（通知过期且自动续费）、NOTIFY_AND_MANUAL_RENEW（通知过期不自动续费）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_flag: Option<String>,
}

/// `AddExistedInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/31865>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AddExistedInstancesResponse {
    /// 失败的节点ID
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_instance_ids: Vec<String>,
    /// 成功的节点ID
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub succ_instance_ids: Vec<String>,
    /// 超时未返回出来节点的ID(可能失败，也可能成功)
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub timeout_instance_ids: Vec<String>,
    /// 失败的节点的失败原因
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_reasons: Vec<String>,
}

/// `CheckInstancesUpgradeAbleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/50366>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckInstancesUpgradeAbleRequest {
    /// 集群ID（请登录 [TKE 控制台](https://console.cloud.tencent.com/tke2) 获取集群 ID ）
    #[builder(into)]
    pub cluster_id: String,
    /// 节点列表，空为全部节点
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 升级类型，枚举值：reset(重装升级，支持大版本和小版本)，hot(原地滚动小版本升级)，major(原地滚动大版本升级)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub upgrade_type: Option<String>,
    /// 偏移量，默认为0。关于 Offset 的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。关于Limit的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件列表，Name 可选值为ip、instanceId、hostname、label – Name 为 ip 时，Value 为待查询节点 ip – Name 为 hostname
    /// 时，Value 为待查询节点名称 – Name 为 label 时，Value 为待查询 K8S 节点 label – Name 为 instanceId 时，Value 为 待查询节点 id
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filter: Option<Vec<Filter>>,
}

/// `CheckInstancesUpgradeAbleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/50366>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckInstancesUpgradeAbleResponse {
    /// 集群master当前小版本
    pub cluster_version: Option<String>,
    /// 集群master对应的大版本目前最新小版本
    pub latest_version: Option<String>,
    /// 可升级节点列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub upgrade_able_instances: Vec<UpgradeAbleInstancesItem>,
    /// 总数
    pub total: Option<i64>,
    /// 不可升级原因
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub unavailable_version_reason: Vec<UnavailableReason>,
}

/// `CreateClusterInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/36707>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterInstancesRequest {
    /// 集群 ID，请填写 查询集群列表 接口中返回的 clusterId 字段
    #[builder(into)]
    pub cluster_id: String,
    /// CVM创建透传参数，json化字符串格式，如需要保证扩展集群节点请求幂等性需要在此参数添加ClientToken字段，详见[CVM创建实例](https://cloud.tencent.com/document/product/213/15730)接口。
    #[builder(into)]
    pub run_instance_para: String,
    /// 实例额外需要设置参数信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_advanced_settings: Option<InstanceAdvancedSettings>,
    /// 校验规则相关选项，可配置跳过某些校验规则。目前支持GlobalRouteCIDRCheck（跳过GlobalRouter的相关校验），VpcCniCIDRCheck（跳过VpcCni相关校验）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub skip_validate_options: Option<Vec<String>>,
}

/// `CreateClusterInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/36707>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateClusterInstancesResponse {
    /// 节点实例ID
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_id_set: Vec<String>,
}

/// `DeleteClusterInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/31864>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterInstancesRequest {
    /// 集群ID（请登录 [TKE 控制台](https://console.cloud.tencent.com/tke2) 获取集群 ID ）
    #[builder(into)]
    pub cluster_id: String,
    /// 主机 InstanceId 列表
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 集群实例删除时的策略：terminate（销毁实例，仅支持按量计费云主机实例） retain （仅移除，保留实例）
    #[builder(into)]
    pub instance_delete_mode: String,
    /// 是否强制删除(当节点在初始化时，可以指定参数为TRUE)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_delete: Option<bool>,
    /// 集群删除时资源的删除策略，目前支持CBS（默认保留CBS）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_delete_options: Option<Vec<ResourceDeleteOption>>,
}

/// `DeleteClusterInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/31864>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteClusterInstancesResponse {
    /// 删除成功的实例ID列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub succ_instance_ids: Vec<String>,
    /// 删除失败的实例ID列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_instance_ids: Vec<String>,
    /// 未匹配到的实例ID列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub not_found_instance_ids: Vec<String>,
}

/// `DescribeClusterInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/31863>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterInstancesRequest {
    /// 集群ID（请登录 [TKE 控制台](https://console.cloud.tencent.com/tke2) 获取集群 ID ）
    #[builder(into)]
    pub cluster_id: String,
    /// 偏移量，默认为0。关于Offset的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。关于Limit的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 需要获取的节点实例 ID 列表。如果为空，表示拉取集群下所有节点实例。普通节点用 CVM ID（如 ins-1cghhuuu ），原生节点用节点池内机器 ID （如
    /// np-1ade4uid-0a2dc ）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 节点角色，默认为WORKER类型 – WOKRER 集群内常规计算节点 – MASTER 独立集群控制面组件节点 – ETCD 独立集群 etcd 存储节点 – MASTER_ETCD
    /// 独立集群控制面、etcd 共同部署的 master 节点
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_role: Option<String>,
    /// 过滤条件列表；Name的可选值为nodepool-id、nodepool-instance-type；Name为nodepool-id表示根据节点池id过滤机器，Value的值为具体的节点池id，Name为nodepool-instance-type表示节点加入节点池的方式，Value的值为MANUALLY_ADDED（手动加入节点池）、AUTOSCALING_ADDED（伸缩组扩容方式加入节点池）、ALL（手动加入节点池
    /// 和 伸缩组扩容方式加入节点池）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeClusterInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/31863>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterInstancesResponse {
    /// 集群中实例总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 集群中实例列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_set: Vec<Instance>,
}

/// `DescribeExistedInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/36706>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeExistedInstancesRequest {
    /// 集群 ID，请填写查询集群列表 接口中返回的 ClusterId
    /// 字段（仅通过ClusterId获取需要过滤条件中的VPCID。节点状态比较时会使用该地域下所有集群中的节点进行比较。参数不支持同时指定InstanceIds和ClusterId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 按照一个或者多个实例ID查询。实例ID形如：ins-xxxxxxxx。（此参数的具体格式可参考API简介的id.N一节）。每次请求的实例的上限为100。参数不支持同时指定InstanceIds和Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 过滤条件,字段和详见[CVM查询实例](https://cloud.tencent.com/document/api/213/15728)如果设置了ClusterId，会附加集群的VPCID作为查询字段，在此情况下如果在Filter中指定了"vpc-id"作为过滤字段，指定的VPCID必须与集群的VPCID相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 实例IP进行过滤(同时支持内网IP和外网IP)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vague_ip_address: Option<String>,
    /// 实例名称进行过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vague_instance_name: Option<String>,
    /// 偏移量，默认为0。关于Offset的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。关于Limit的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 根据多个实例IP进行过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ip_addresses: Option<Vec<String>>,
}

/// `DescribeExistedInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/36706>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeExistedInstancesResponse {
    /// 已经存在的实例信息数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub existed_instance_set: Vec<ExistedInstance>,
    /// 符合条件的实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// 已经存在的实例信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExistedInstance {
    /// 实例是否支持加入集群(TRUE 可以加入 FALSE 不能加入)。
    pub usable: Option<bool>,
    /// 实例不支持加入的原因。
    pub unusable_reason: Option<String>,
    /// 实例已经所在的集群ID。
    pub already_in_cluster: Option<String>,
    /// 实例ID形如：ins-e55paxnt。
    pub instance_id: Option<String>,
    /// 实例名称。
    pub instance_name: Option<String>,
    /// 实例主网卡的内网IP列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub private_ip_addresses: Vec<String>,
    /// 实例主网卡的公网IP列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub public_ip_addresses: Vec<String>,
    /// 创建时间。按照ISO8601标准表示，并且使用UTC时间。格式为：YYYY-MM-DDThh:mm:ssZ。
    pub created_time: Option<String>,
    /// 实例的CPU核数，单位：核。
    pub cpu: Option<u64>,
    /// 实例内存容量，单位：GB。
    pub memory: Option<u64>,
    /// 操作系统名称。
    pub os_name: Option<String>,
    /// 实例机型。
    pub instance_type: Option<String>,
    /// 伸缩组ID
    pub autoscaling_group_id: Option<String>,
    /// 实例计费模式。取值范围： PREPAID：表示预付费，即包年包月 POSTPAID_BY_HOUR：表示后付费，即按量计费
    /// CDHPAID：CDH付费，即只对CDH计费，不对CDH上的实例计费。
    pub instance_charge_type: Option<String>,
    /// 实例的IPv6地址。
    #[serde(
        rename = "IPv6Addresses",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ipv6_addresses: Vec<String>,
}

/// 集群的实例信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Instance {
    /// 实例ID
    pub instance_id: Option<String>,
    /// 节点角色, MASTER, WORKER, ETCD, MASTER_ETCD,ALL, 默认为WORKER
    pub instance_role: Option<String>,
    /// 实例异常(或者处于初始化中)的原因
    pub failed_reason: Option<String>,
    /// 实例的状态（running 运行中，initializing 初始化中，failed 异常）
    pub instance_state: Option<String>,
    /// 实例是否封锁状态
    pub drain_status: Option<String>,
    /// 节点配置
    pub instance_advanced_settings: Option<InstanceAdvancedSettings>,
    /// 添加时间
    pub created_time: Option<String>,
    /// 节点内网IP
    pub lan_ip: Option<String>,
    /// 资源池ID
    pub node_pool_id: Option<String>,
    /// 自动伸缩组ID
    pub autoscaling_group_id: Option<String>,
}

/// 加入存量节点时的节点池选项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NodePoolOption {
    /// 是否加入节点池
    #[builder(into)]
    pub add_to_node_pool: Option<bool>,
    /// 节点池id
    #[builder(into)]
    pub node_pool_id: Option<String>,
    /// 是否继承节点池相关配置
    #[builder(into)]
    pub inherit_configuration_from_node_pool: Option<bool>,
}

/// 不可用原因
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UnavailableReason {
    /// 实例ID
    pub instance_id: Option<String>,
    /// 原因
    pub reason: Option<String>,
}

/// 可升级节点信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradeAbleInstancesItem {
    /// 节点Id
    pub instance_id: Option<String>,
    /// 节点的当前版本
    pub version: Option<String>,
    /// 当前版本的最新小版本
    pub latest_version: Option<String>,
    /// RuntimeVersion
    pub runtime_version: Option<String>,
    /// RuntimeLatestVersion
    pub runtime_latest_version: Option<String>,
}
