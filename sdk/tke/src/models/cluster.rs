//! 集群相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `AcquireClusterAdminRoleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49014>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AcquireClusterAdminRoleRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// 自动变配集群等级
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AutoUpgradeClusterLevel {
    /// 是否开启自动变配集群等级
    #[builder(into)]
    pub is_auto_upgrade: Option<bool>,
}

/// 集群可用的自定义参数
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AvailableExtraArgs {
    /// kube-apiserver可用的自定义参数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub kube_api_server: Vec<Flag>,
    /// kube-controller-manager可用的自定义参数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub kube_controller_manager: Vec<Flag>,
    /// kube-scheduler可用的自定义参数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub kube_scheduler: Vec<Flag>,
    /// kubelet可用的自定义参数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub kubelet: Vec<Flag>,
}

/// 仓储仓库信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BackupStorageLocation {
    /// 备份仓库名称
    pub name: Option<String>,
    /// 存储仓库所属地域，比如COS广州(ap-guangzhou)
    pub storage_region: Option<String>,
    /// 存储服务提供方，默认腾讯云
    pub provider: Option<String>,
    /// 对象存储桶名称，如果是COS必须是tke-backup-前缀开头
    pub bucket: Option<String>,
    /// 对象存储桶路径
    pub path: Option<String>,
    /// 存储仓库状态 – Available: 可用 – Unavailable: 不可用
    pub state: Option<String>,
    /// 详细状态信息
    pub message: Option<String>,
    /// 最后一次检查时间
    pub last_validation_time: Option<String>,
}

/// 调度器客户端连接配置参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClientConnection {
    /// 客户端与服务器连接时每秒允许的最大查询数
    #[builder(into)]
    pub qps: Option<f64>,
    /// 客户端在短时间内超过QPS限制的突发请求数量
    #[builder(into)]
    pub burst: Option<u64>,
}

/// 集群信息结构体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Cluster {
    /// 集群ID
    pub cluster_id: Option<String>,
    /// 集群名称
    pub cluster_name: Option<String>,
    /// 集群描述
    pub cluster_description: Option<String>,
    /// 集群版本（默认值为1.10.5）
    pub cluster_version: Option<String>,
    /// 集群系统。centos7.2x86_64 或者 ubuntu16.04.1 LTSx86_64，默认取值为ubuntu16.04.1 LTSx86_64
    pub cluster_os: Option<String>,
    /// 集群类型，托管集群：MANAGED_CLUSTER，独立集群：INDEPENDENT_CLUSTER。
    pub cluster_type: Option<String>,
    /// 集群网络相关参数
    pub cluster_network_settings: Option<ClusterNetworkSettings>,
    /// 集群当前node数量
    pub cluster_node_num: Option<u64>,
    /// 集群所属的项目ID
    pub project_id: Option<u64>,
    /// 标签描述列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_specification: Vec<TagSpecification>,
    /// 集群状态 (Trading 集群开通中,Creating 创建中,Running 运行中,Deleting 删除中,Idling 闲置中,Recovering 唤醒中,Scaling
    /// 规模调整中,Upgrading 升级中,WaittingForConnect 等待注册,Trading 集群开通中,Isolated 欠费隔离中,Pause
    /// 集群升级暂停,NodeUpgrading 节点升级中,RuntimeUpgrading 节点运行时升级中,MasterScaling
    /// Master扩缩容中,ClusterLevelUpgrading 调整规格中,ResourceIsolate 隔离中,ResourceIsolated 已隔离,ResourceReverse
    /// 冲正中,Abnormal 异常)
    pub cluster_status: Option<String>,
    /// 集群属性(包括集群不同属性的MAP，属性字段包括NodeNameType (lan-ip模式和hostname 模式，默认无lan-ip模式))
    pub property: Option<String>,
    /// 集群当前master数量
    pub cluster_mater_node_num: Option<u64>,
    /// 集群使用镜像id
    pub image_id: Option<String>,
    /// OsCustomizeType 系统定制类型
    pub os_customize_type: Option<String>,
    /// 集群运行环境docker或container
    pub container_runtime: Option<String>,
    /// 创建时间
    pub created_time: Option<String>,
    /// 集群删除保护开关，打开：true，关闭：false
    pub deletion_protection: Option<bool>,
    /// 集群是否开启第三方节点支持，开启：true，关闭：false
    pub enable_external_node: Option<bool>,
    /// 集群等级，针对托管集群生效
    pub cluster_level: Option<String>,
    /// 自动变配集群等级，针对托管集群生效。开启：true，关闭：false
    pub auto_upgrade_cluster_level: Option<bool>,
    /// 是否开启QGPU共享，开启：true，关闭：false
    pub qgpu_share_enable: Option<bool>,
    /// 运行时版本
    pub runtime_version: Option<String>,
    /// 集群当前etcd数量
    pub cluster_etcd_node_num: Option<u64>,
    /// 本地专用集群Id
    pub cdc_id: Option<String>,
    /// 集群是否启用高可用模式。用于指导跨可用区资源打散等高可用策略的执行
    pub is_high_availability: Option<bool>,
    /// 集群分类：tke=标准TKE集群，agent=Agent集群 默认值：tke
    pub cluster_category: Option<String>,
    /// 开启后会下发Gatekeeper和网络策略
    pub security_mode_config: Option<SecurityModeConfig>,
}

/// 集群高级配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterAdvancedSettings {
    /// 是否启用集群节点自动扩缩容(创建集群流程不支持开启此功能)
    #[builder(into)]
    pub as_enabled: Option<bool>,
    /// 是否开启审计开关
    #[builder(into)]
    pub audit_enabled: Option<bool>,
    /// 审计日志上传到的topic
    #[builder(into)]
    pub audit_log_topic_id: Option<String>,
    /// 审计日志上传到的logset日志集
    #[builder(into)]
    pub audit_logset_id: Option<String>,
    /// 自定义模式下的基础pod数量
    #[builder(into)]
    pub base_pod_number: Option<i64>,
    /// 启用 CiliumMode 的模式，空值表示不启用，“clusterIP” 表示启用 Cilium 支持 ClusterIP
    #[builder(into)]
    pub cilium_mode: Option<String>,
    /// 集群使用的runtime类型，包括"docker"和"containerd"两种类型，默认为"docker"
    #[builder(into)]
    pub container_runtime: Option<String>,
    /// 是否启用 DataPlaneV2（cilium替代kube-proxy）
    #[builder(into)]
    pub data_plane_v2: Option<bool>,
    /// 是否启用集群删除保护
    #[builder(into)]
    pub deletion_protection: Option<bool>,
    /// 是否开节点podCIDR大小的自定义模式
    #[builder(into)]
    pub enable_customized_pod_cidr: Option<bool>,
    /// 元数据拆分存储Etcd配置
    #[builder(into)]
    pub etcd_override_configs: Option<Vec<EtcdOverrideConfig>>,
    /// 集群自定义参数
    #[builder(into)]
    pub extra_args: Option<ClusterExtraArgs>,
    /// 是否启用IPVS
    #[builder(into)]
    pub ipvs: Option<bool>,
    /// 集群VPC-CNI模式下是否是双栈集群，默认false，表明非双栈集群。
    #[builder(into)]
    pub is_dual_stack: Option<bool>,
    /// 集群VPC-CNI模式是否为非固定IP，默认: FALSE 固定IP。
    #[builder(into)]
    pub is_non_static_ip_mode: Option<bool>,
    /// 集群的网络代理模型，目前tke集群支持的网络代理模式有三种：iptables,ipvs,ipvs-bpf，此参数仅在使用ipvs-bpf模式时使用，三种网络模式的参数设置关系如下：
    /// iptables模式：IPVS和KubeProxyMode都不设置 ipvs模式: 设置IPVS为true, KubeProxyMode不设置 ipvs-bpf模式:
    /// 设置KubeProxyMode为kube-proxy-bpf 使用ipvs-bpf的网络模式需要满足以下条件： 集群版本必须为1.14及以上； 系统镜像必须是: Tencent Linux
    /// 2.4；
    #[builder(into)]
    pub kube_proxy_mode: Option<String>,
    /// 集群网络类型，默认为GR。 GR: 全局路由 VPC-CNI: VPC-CNI模式 CiliumOverlay: CiliumOverlay模式
    #[builder(into)]
    pub network_type: Option<String>,
    /// 集群中节点NodeName类型（包括
    /// hostname,lan-ip两种形式，默认为lan-ip。如果开启了hostname模式，创建节点时需要设置HostName参数，并且InstanceName需要和HostName一致）
    #[builder(into)]
    pub node_name_type: Option<String>,
    /// 是否开启QGPU共享
    #[builder(into)]
    pub qgpu_share_enable: Option<bool>,
    /// 运行时版本
    #[builder(into)]
    pub runtime_version: Option<String>,
    /// 区分共享网卡多IP模式和独立网卡模式，共享网卡多 IP 模式填写"tke-route-eni"，独立网卡模式填写"tke-direct-eni"，默认为共享网卡模式
    #[builder(into)]
    pub vpc_cni_type: Option<String>,
    /// 集群是否启用高可用模式。用于指导跨可用区资源打散等高可用策略的执行，默认为true
    #[builder(into)]
    pub is_high_availability: Option<bool>,
    /// 集群安全模式配置
    #[builder(into)]
    pub security_mode_config: Option<SecurityModeConfig>,
}

/// 描述集群的基本配置信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterBasicSettings {
    /// 集群操作系统，支持设置公共镜像(字段传相应镜像Name)和自定义镜像(字段传相应镜像ID)，详情参考：<https://cloud.tencent.com/document/product/457/68289>
    #[builder(into)]
    pub cluster_os: Option<String>,
    /// 集群版本,默认值为1.10.5
    #[builder(into)]
    pub cluster_version: Option<String>,
    /// 集群名称
    #[builder(into)]
    pub cluster_name: Option<String>,
    /// 集群描述
    #[builder(into)]
    pub cluster_description: Option<String>,
    /// 私有网络ID，形如vpc-e55paxnt。创建托管空集群时必传。
    #[builder(into)]
    pub vpc_id: Option<String>,
    /// 集群内新增资源所属项目ID。
    #[builder(into)]
    pub project_id: Option<i64>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到相应的资源实例，当前仅支持绑定标签到集群实例。
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
    /// 容器的镜像版本，"DOCKER_CUSTOMIZE"(容器定制版),"GENERAL"(普通版本，默认值)
    #[builder(into)]
    pub os_customize_type: Option<String>,
    /// 是否开启节点的默认安全组(默认: 否，Alpha特性)
    #[builder(into)]
    pub need_work_security_group: Option<bool>,
    /// 控制面子网信息，仅在以下场景使用时要求必填。 – 容器网络插件为CiliumOverlay时，TKE会从该子网获取2个IP用来创建内网负载均衡。 –
    /// 创建支持CDC的托管集群，且网络插件为VPC-CNI时，要求预留至少12个IP。
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// 集群等级，针对托管集群生效
    #[builder(into)]
    pub cluster_level: Option<String>,
    /// 自动变配集群等级，针对托管集群生效
    #[builder(into)]
    pub auto_upgrade_cluster_level: Option<AutoUpgradeClusterLevel>,
}

/// 集群容器网络相关参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterCIDRSettings {
    /// 用于分配集群容器和服务 IP 的 CIDR，不得与 VPC CIDR 冲突，也不得与同 VPC 内其他集群 CIDR 冲突。且网段范围必须在内网网段内，例如:10.1.0.0/14,
    /// 192.168.0.1/18,172.16.0.0/16。
    #[builder(into)]
    pub cluster_cidr: Option<String>,
    /// 是否忽略 ClusterCIDR 冲突错误, 默认不忽略
    #[builder(into)]
    pub ignore_cluster_cidr_conflict: Option<bool>,
    /// 集群中每个Node上最大的Pod数量。取值范围16～256。不为2的幂值时会向上取最接近的2的幂值。
    #[builder(into)]
    pub max_node_pod_num: Option<u64>,
    /// 集群最大的service数量。取值范围32～32768，不为2的幂值时会向上取最接近的2的幂值。默认值256
    #[builder(into)]
    pub max_cluster_service_num: Option<u64>,
    /// 用于分配集群服务 IP 的 CIDR，不得与 VPC CIDR 冲突，也不得与同 VPC 内其他集群 CIDR 冲突。且网段范围必须在内网网段内，例如:10.1.0.0/14,
    /// 192.168.0.1/18,172.16.0.0/16。
    #[builder(into)]
    pub service_cidr: Option<String>,
    /// VPC-CNI网络模式下，弹性网卡的子网Id。
    #[builder(into)]
    pub eni_subnet_ids: Option<Vec<String>>,
    /// VPC-CNI网络模式下，弹性网卡IP的回收时间，取值范围\[300,15768000)
    #[builder(into)]
    pub claim_expired_seconds: Option<i64>,
    /// 是否忽略 ServiceCIDR 冲突错误, 仅在 VPC-CNI 模式生效，默认不忽略
    #[builder(into)]
    pub ignore_service_cidr_conflict: Option<bool>,
}

/// 集群master自定义参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterExtraArgs {
    /// etcd自定义参数，只支持独立集群
    #[builder(into)]
    pub etcd: Option<Vec<String>>,
    /// kube-apiserver自定义参数，参数格式为\["k1=v1", "k1=v2"\]，
    /// 例如\["max-requests-inflight=500","feature-gates=PodShareProcessNamespace=true,DynamicKubeletConfig=true"\]
    #[builder(into)]
    pub kube_api_server: Option<Vec<String>>,
    /// kube-controller-manager自定义参数
    #[builder(into)]
    pub kube_controller_manager: Option<Vec<String>>,
    /// kube-scheduler自定义参数
    #[builder(into)]
    pub kube_scheduler: Option<Vec<String>>,
}

/// 托管集群等级属性
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterLevelAttribute {
    /// 集群等级
    pub name: Option<String>,
    /// 等级名称
    pub alias: Option<String>,
    /// 节点数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub node_count: u64,
    /// Pod数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pod_count: u64,
    /// Configmap数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub config_map_count: u64,
    /// ReplicaSets数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rs_count: u64,
    /// CRD数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub crd_count: u64,
    /// 是否启用
    pub enable: Option<bool>,
    /// 其他资源数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub other_count: u64,
}

/// 集群等级变配记录
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterLevelChangeRecord {
    /// 记录ID
    pub id: Option<String>,
    /// 集群ID
    pub cluster_id: Option<String>,
    /// 变配状态：trading 发货中,upgrading 变配中,success 变配成功,failed 变配失败。
    pub status: Option<String>,
    /// 状态描述
    pub message: Option<String>,
    /// 变配前规模
    pub old_level: Option<String>,
    /// 变配后规模
    pub new_level: Option<String>,
    /// 变配触发类型：manual 手动,auto 自动
    pub trigger_type: Option<String>,
    /// 创建时间
    pub created_at: Option<String>,
    /// 开始时间
    pub started_at: Option<String>,
    /// 结束时间
    pub ended_at: Option<String>,
}

/// 集群网络相关的参数
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterNetworkSettings {
    /// 用于分配集群容器和服务 IP 的 CIDR，不得与 VPC CIDR 冲突，也不得与同 VPC 内其他集群 CIDR 冲突
    pub cluster_cidr: Option<String>,
    /// 是否忽略 ClusterCIDR 冲突错误, 默认不忽略
    pub ignore_cluster_cidr_conflict: Option<bool>,
    /// 集群中每个Node上最大的Pod数量(默认为256)
    pub max_node_pod_num: Option<u64>,
    /// 集群最大的service数量(默认为256)
    pub max_cluster_service_num: Option<u64>,
    /// 是否启用IPVS(默认不开启)
    pub ipvs: Option<bool>,
    /// 集群的VPCID（如果创建空集群，为必传值，否则自动设置为和集群的节点保持一致）
    pub vpc_id: Option<String>,
    /// 网络插件是否启用CNI(默认开启)
    pub cni: Option<bool>,
    /// service的网络模式，当前参数只适用于ipvs+bpf模式
    pub kube_proxy_mode: Option<String>,
    /// 用于分配service的IP range，不得与 VPC CIDR 冲突，也不得与同 VPC 内其他集群 CIDR 冲突
    pub service_cidr: Option<String>,
    /// 集群关联的容器子网
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subnets: Vec<String>,
    /// 是否忽略 ServiceCIDR 冲突错误, 仅在 VPC-CNI 模式生效，默认不忽略
    pub ignore_service_cidr_conflict: Option<bool>,
    /// 集群VPC-CNI模式是否为非双栈集群，默认false，非双栈。
    pub is_dual_stack: Option<bool>,
    /// 用于分配service的IP range，由系统自动分配
    pub ipv6_service_cidr: Option<String>,
    /// 集群Cilium Mode配置 – clusterIP
    pub cilium_mode: Option<String>,
    /// 控制面子网信息，仅在以下场景返回。 – 容器网络插件为CiliumOverlay。 – 支持CDC的托管集群，且网络插件为VPC-CNI。
    pub subnet_id: Option<String>,
    /// 是否启用了 DataPlaneV2（cilium替代kube-proxy）
    pub data_plane_v2: Option<bool>,
}

/// 集群属性
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterProperty {
    /// 节点hostname命名模式
    #[builder(into)]
    pub node_name_type: Option<String>,
}

/// 集群状态信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterStatus {
    /// 集群Id
    pub cluster_id: Option<String>,
    /// 集群状态 运行中：Running 集群等级中：ClusterLevelUpgrading 集群升级中：Upgrading 集群控制面扩容中：MasterScaling
    /// 托管集群修改参数中：RuntimeUpgrading 节点升级中：NodeUpgrading 集群删除中：Deleting 集群创建中：Creating 集群已隔离：Isolated
    /// 集群升级暂停：Pause 集群执行隔离：ResourceIsolate 集群隔离：ResourceIsolated 集群执行冲正：ResourceReverse
    /// 集群冲正：ResourceReversal 集群执行销毁：ResourceDestroy 集群销毁：ResourceDestroyed 集群变配交易中：ClusterLevelTrading
    pub cluster_state: Option<String>,
    /// 集群下机器实例的状态 节点全部正常：AllNormal 节点全部异常： AllAbnormal 节点部分异常：PartialAbnormal
    pub cluster_instance_state: Option<String>,
    /// 集群是否开启监控
    pub cluster_b_monitor: Option<bool>,
    /// 集群创建中的节点数，-1表示获取节点状态超时，-2表示获取节点状态失败
    pub cluster_init_node_num: Option<i64>,
    /// 集群运行中的节点数，-1表示获取节点状态超时，-2表示获取节点状态失败
    pub cluster_running_node_num: Option<i64>,
    /// 集群异常的节点数，-1表示获取节点状态超时，-2表示获取节点状态失败
    pub cluster_failed_node_num: Option<i64>,
    /// 集群已关机的节点数，-1表示获取节点状态超时，-2表示获取节点状态失败
    pub cluster_closed_node_num: Option<i64>,
    /// 集群关机中的节点数，-1表示获取节点状态超时，-2表示获取节点状态失败
    pub cluster_closing_node_num: Option<i64>,
    /// 集群是否开启删除保护
    pub cluster_deletion_protection: Option<bool>,
    /// 集群是否可审计
    pub cluster_audit_enabled: Option<bool>,
}

/// 集群版本信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterVersion {
    /// 集群ID
    pub cluster_id: Option<String>,
    /// 集群主版本号列表，例如1.18.4
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub versions: Vec<String>,
}

/// 账户UIN与客户端证书CommonName的映射
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CommonName {
    /// 子账户UIN
    pub subaccount_uin: Option<String>,
    /// 子账户客户端证书中的CommonName字段
    pub cn: Option<String>,
}

/// 集群中控制器的状态描述
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ControllerStatus {
    /// 控制器的名字
    pub name: Option<String>,
    /// 控制器是否开启
    pub enabled: Option<bool>,
}

/// `CreateBackupStorageLocationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/90380>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateBackupStorageLocationRequest {
    /// 存储仓库所属地域，比如COS广州(ap-guangzhou)
    #[builder(into)]
    pub storage_region: String,
    /// 对象存储桶名称，如果是COS必须是tke-backup前缀开头，字符长度是19
    #[builder(into)]
    pub bucket: String,
    /// 备份仓库名称，字符长度为63
    #[builder(into)]
    pub name: String,
    /// 存储服务提供方，默认腾讯云
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub provider: Option<String>,
    /// 对象存储桶路径
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub path: Option<String>,
}

/// `CreateClusterEndpointRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/39414>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterEndpointRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群端口所在的子网ID (仅在开启非外网访问时需要填，必须为集群所在VPC内的子网)。获取方式：<https://cloud.tencent.com/document/product/215/15784>
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// 是否为外网访问（TRUE 外网访问 FALSE 内网访问，默认值： FALSE）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_extranet: Option<bool>,
    /// 设置域名
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain: Option<String>,
    /// 使用的安全组（开启内外网访问且不使用已有clb时可传，内网访问需要先找clb侧加白使用）。获取方式：<https://cloud.tencent.com/document/api/215/15808>
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group: Option<String>,
    /// 创建lb参数，只有外网访问需要设置，是一个json格式化后的字符串：{"InternetAccessible":{"InternetChargeType":"TRAFFIC_POSTPAID_BY_HOUR","InternetMaxBandwidthOut":200},"VipIsp":"","BandwidthPackageId":""}。
    /// 各个参数意义：
    /// InternetAccessible.InternetChargeType含义：TRAFFIC_POSTPAID_BY_HOUR按流量按小时后计费;BANDWIDTH_POSTPAID_BY_HOUR
    /// 按带宽按小时后计费;InternetAccessible.BANDWIDTH_PACKAGE 按带宽包计费。
    /// InternetMaxBandwidthOut含义：最大出带宽，单位Mbps，范围支持0到2048，默认值10。 VipIsp含义：CMCC | CTCC | CUCC，分别对应 移动 |
    /// 电信 | 联通，如果不指定本参数，则默认使用BGP。可通过 DescribeSingleIsp
    /// 接口查询一个地域所支持的Isp。如果指定运营商，则网络计费式只能使用按带宽包计费BANDWIDTH_PACKAGE。
    /// BandwidthPackageId含义：带宽包ID，指定此参数时，网络计费方式InternetAccessible.InternetChargeType只支持按带宽包计费BANDWIDTH_PACKAGE。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extensive_parameters: Option<String>,
    /// 使用已有clb开启内网或外网访问
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub existed_load_balancer_id: Option<String>,
}

/// `CreateClusterEndpointVipRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/39413>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterEndpointVipRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 安全策略放通单个IP或CIDR(例如: "192.168.1.0/24",默认为拒绝所有)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_policies: Option<Vec<String>>,
}

/// `CreateClusterEndpointVipResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/39413>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateClusterEndpointVipResponse {
    /// 请求任务的FlowId
    pub request_flow_id: Option<i64>,
}

/// `CreateClusterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/34527>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterRequest {
    /// 集群类型，托管集群：MANAGED_CLUSTER，独立集群：INDEPENDENT_CLUSTER。
    #[builder(into)]
    pub cluster_type: String,
    /// 集群容器网络配置信息
    #[builder(into)]
    pub cluster_cidr_settings: ClusterCIDRSettings,
    /// CVM创建透传参数，json化字符串格式，详见 CVM创建实例
    /// 接口。总机型(包括地域)数量不超过10个，相同机型(地域)购买多台机器可以通过设置参数中RunInstances中InstanceCount来实现。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub run_instances_for_node: Option<Vec<RunInstancesForNode>>,
    /// 集群的基本配置信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_basic_settings: Option<ClusterBasicSettings>,
    /// 集群高级配置信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_advanced_settings: Option<ClusterAdvancedSettings>,
    /// 节点高级配置信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_advanced_settings: Option<InstanceAdvancedSettings>,
    /// 已存在实例的配置信息。所有实例必须在同一个VPC中，最大数量不超过 50，不支持添加竞价实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub existed_instances_for_node: Option<Vec<ExistedInstancesForNode>>,
    /// CVM类型和其对应的数据盘挂载配置信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_data_disk_mount_settings: Option<Vec<InstanceDataDiskMountSetting>>,
    /// 需要安装的扩展组件信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extension_addons: Option<Vec<ExtensionAddon>>,
    /// 本地专用集群Id
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cdc_id: Option<String>,
    /// 屏蔽安装指定Addon组件，填写相应的AddonName
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_addons: Option<Vec<String>>,
}

/// `CreateClusterResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/34527>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateClusterResponse {
    /// 集群ID
    pub cluster_id: Option<String>,
}

/// `DeleteBackupStorageLocationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/90379>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteBackupStorageLocationRequest {
    /// 备份仓库名称
    #[builder(into)]
    pub name: String,
}

/// `DeleteClusterEndpointRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/39412>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterEndpointRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 是否为外网访问（TRUE 外网访问 FALSE 内网访问，默认值： FALSE）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_extranet: Option<bool>,
}

/// `DeleteClusterEndpointVipRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/39411>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterEndpointVipRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DeleteClusterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/36704>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群实例删除时的策略：terminate（销毁实例，仅支持按量计费云主机实例） retain （仅移除，保留实例）
    #[builder(into)]
    pub instance_delete_mode: String,
    /// 集群删除时资源的删除策略，目前支持CBS（默认保留CBS）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_delete_options: Option<Vec<ResourceDeleteOption>>,
}

/// `DescribeAvailableClusterVersionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52135>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAvailableClusterVersionRequest {
    /// 集群 Id。若只查询某个集群可升级的版本，需填写此项，与ClusterIds 参数二选一。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 集群 Id 列表。若查询多个集群可升级的版本，需填写此项，与ClusterId 参数二选一。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_ids: Option<Vec<String>>,
}

/// `DescribeAvailableClusterVersionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52135>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAvailableClusterVersionResponse {
    /// 可升级的集群版本号
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub versions: Vec<String>,
    /// 集群信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub clusters: Vec<ClusterVersion>,
}

/// `DescribeBackupStorageLocationsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/90378>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBackupStorageLocationsRequest {
    /// 多个备份仓库名称，如果不填写，默认返回当前地域所有存储仓库名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub names: Option<Vec<String>>,
}

/// `DescribeBackupStorageLocationsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/90378>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBackupStorageLocationsResponse {
    /// 详细备份仓库信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub backup_storage_location_set: Vec<BackupStorageLocation>,
}

/// `DescribeBatchModifyTagsStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111753>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBatchModifyTagsStatusRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeBatchModifyTagsStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111753>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBatchModifyTagsStatusResponse {
    /// 失败资源列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_resources: Vec<FailedResource>,
    /// 任务状态： – running 运行中 – failed 失败 – done 成功
    pub status: Option<String>,
    /// 是否同步集群内子资源标签
    pub sync_subresource: Option<bool>,
    /// 集群标签
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// `DescribeClusterAuthenticationOptionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/62278>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterAuthenticationOptionsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeClusterAuthenticationOptionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/62278>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterAuthenticationOptionsResponse {
    /// ServiceAccount认证配置
    pub service_accounts: Option<ServiceAccountAuthenticationOptions>,
    /// 最近一次修改操作结果，返回值可能为：Updating，Success，Failed，TimeOut
    pub latest_operation_state: Option<String>,
    /// OIDC认证配置
    pub oidc_config: Option<OIDCConfigAuthenticationOptions>,
}

/// `DescribeClusterAvailableExtraArgsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125021>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterAvailableExtraArgsRequest {
    /// 集群版本
    #[builder(into)]
    pub cluster_version: String,
    /// 集群类型(MANAGED_CLUSTER或INDEPENDENT_CLUSTER)
    #[builder(into)]
    pub cluster_type: String,
}

/// `DescribeClusterAvailableExtraArgsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125021>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterAvailableExtraArgsResponse {
    /// 集群版本
    pub cluster_version: Option<String>,
    /// 可用的自定义参数
    pub available_extra_args: Option<AvailableExtraArgs>,
    /// 集群类型
    pub cluster_type: Option<String>,
}

/// `DescribeClusterCommonNamesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/55721>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterCommonNamesRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 子账户列表，不可超出最大值50
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subaccount_uins: Option<Vec<String>>,
    /// 角色ID列表，不可超出最大值50
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_ids: Option<Vec<String>>,
}

/// `DescribeClusterCommonNamesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/55721>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterCommonNamesResponse {
    /// 子账户Uin与其客户端证书的CN字段映射
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub common_names: Vec<CommonName>,
}

/// `DescribeClusterControllersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/57744>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterControllersRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeClusterControllersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/57744>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterControllersResponse {
    /// 描述集群中各个控制器的状态
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub controller_status_set: Vec<ControllerStatus>,
}

/// `DescribeClusterEndpointStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/39410>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterEndpointStatusRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 是否为外网访问（TRUE 外网访问 FALSE 内网访问，默认值： FALSE）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_extranet: Option<bool>,
}

/// `DescribeClusterEndpointStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/39410>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterEndpointStatusResponse {
    /// 查询集群访问端口状态（Created 开启成功，Creating 开启中，NotFound 未开启，CreateFailed 开启失败）
    pub status: Option<String>,
    /// 开启访问入口失败信息
    pub error_msg: Option<String>,
}

/// `DescribeClusterEndpointVipStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/39409>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterEndpointVipStatusRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeClusterEndpointVipStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/39409>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterEndpointVipStatusResponse {
    /// 端口操作状态 (Creating 创建中 CreateFailed 创建失败 Created 创建完成 Deleting 删除中 DeletedFailed 删除失败 Deleted 已删除
    /// NotFound 未发现操作 )
    pub status: Option<String>,
    /// 操作失败的原因
    pub error_msg: Option<String>,
}

/// `DescribeClusterEndpointsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/78051>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterEndpointsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeClusterEndpointsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/78051>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterEndpointsResponse {
    /// 集群APIServer的CA证书
    pub certification_authority: Option<String>,
    /// 集群APIServer的外网访问地址
    pub cluster_external_endpoint: Option<String>,
    /// 集群APIServer的内网访问地址
    pub cluster_intranet_endpoint: Option<String>,
    /// 集群APIServer的域名
    pub cluster_domain: Option<String>,
    /// 集群APIServer的外网访问ACL列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cluster_external_acl: Vec<String>,
    /// 外网域名
    pub cluster_external_domain: Option<String>,
    /// 内网域名
    pub cluster_intranet_domain: Option<String>,
    /// 外网安全组
    pub security_group: Option<String>,
    /// 内网访问所属子网
    pub cluster_intranet_subnet_id: Option<String>,
    /// 内网安全组
    pub intranet_security_group: Option<String>,
}

/// `DescribeClusterExtraArgsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/101764>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterExtraArgsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeClusterExtraArgsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/101764>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterExtraArgsResponse {
    /// 集群自定义参数
    pub cluster_extra_args: Option<ClusterExtraArgs>,
}

/// `DescribeClusterKubeconfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/48149>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterKubeconfigRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 默认false 获取内网，是否获取外网访问的kubeconfig
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_extranet: Option<bool>,
}

/// `DescribeClusterKubeconfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/48149>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterKubeconfigResponse {
    /// 子账户kubeconfig文件，可用于直接访问集群kube-apiserver（入参IsExtranet为false，返回内网访问的kubeconfig，没开内网的情况下server会是一个默认域名；入参IsExtranet为true，返回外网的kubeconfig，没开外网的情况下server会是一个默认域名。默认域名默认不可达，需要自行处理）
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub kubeconfig: Option<SecretString>,
}

impl DescribeClusterKubeconfigResponse {
    /// 暴露 kubeconfig 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn kubeconfig(&self) -> Option<&str> {
        self.kubeconfig
            .as_ref()
            .map(secrecy::ExposeSecret::expose_secret)
    }
}

/// `DescribeClusterLevelAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/72007>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterLevelAttributeRequest {
    /// 集群ID，变配时使用
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_id: Option<String>,
}

/// `DescribeClusterLevelAttributeResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/72007>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterLevelAttributeResponse {
    /// 总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 集群规模
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ClusterLevelAttribute>,
}

/// `DescribeClusterLevelChangeRecordsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/72006>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterLevelChangeRecordsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 开始时间
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_at: Option<String>,
    /// 结束时间
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_at: Option<String>,
    /// 偏移量,默认0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 最大输出条数，默认20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeClusterLevelChangeRecordsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/72006>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterLevelChangeRecordsResponse {
    /// 总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 集群规模
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ClusterLevelChangeRecord>,
}

/// `DescribeClusterSchedulerPolicyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/130334>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterSchedulerPolicyRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeClusterSchedulerPolicyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/130334>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterSchedulerPolicyResponse {
    /// 调度策略json字符串
    pub policy: Option<String>,
    /// SchedulerPolicy配置信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub scheduler_policy_config: Vec<SchedulerPolicyConfig>,
    /// 客户端连接
    pub client_connection: Option<ClientConnection>,
    /// 扩展调度器
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub extenders: Vec<Extenders>,
    /// 高性能模式
    pub high_performance: Option<bool>,
}

/// `DescribeClusterSecurityRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/36703>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterSecurityRequest {
    /// 集群 ID，请填写 查询集群列表 接口中返回的 clusterId 字段
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeClusterSecurityResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/36703>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterSecurityResponse {
    /// 集群的账号名称
    pub user_name: Option<String>,
    /// 集群的访问密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub password: Option<SecretString>,
    /// 集群访问CA证书
    pub certification_authority: Option<String>,
    /// 集群访问的地址
    pub cluster_external_endpoint: Option<String>,
    /// 集群访问的域名
    pub domain: Option<String>,
    /// 集群Endpoint地址
    pub pgw_endpoint: Option<String>,
    /// 集群访问策略组
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub security_policy: Vec<String>,
    /// 集群Kubeconfig文件。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub kubeconfig: Option<SecretString>,
    /// 集群JnsGw的访问地址
    pub jns_gw_endpoint: Option<String>,
}

impl DescribeClusterSecurityResponse {
    /// 暴露集群访问密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        self.password
            .as_ref()
            .map(secrecy::ExposeSecret::expose_secret)
    }

    /// 暴露 kubeconfig 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn kubeconfig(&self) -> Option<&str> {
        self.kubeconfig
            .as_ref()
            .map(secrecy::ExposeSecret::expose_secret)
    }
}

/// `DescribeClusterStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/68727>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterStatusRequest {
    /// 集群ID列表，不传默认拉取所有集群
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_ids: Option<Vec<String>>,
}

/// `DescribeClusterStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/68727>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterStatusResponse {
    /// 集群状态列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cluster_status_set: Vec<ClusterStatus>,
    /// 集群个数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeClustersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/31862>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClustersRequest {
    /// 集群ID列表(为空时， 表示获取账号下所有集群)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_ids: Option<Vec<String>>,
    /// 偏移量,默认0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 最大输出条数，默认20，最大为100
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// · "Name":"ClusterName","Values": \["test"\] 按照【集群名】进行过滤。 类型：String 必选：否 ·
    /// "Name":"ClusterType","Values": \["MANAGED_CLUSTER"\] 按照【集群类型】进行过滤。 类型：String 必选：否 ·
    /// "Name":"ClusterStatus","Values": \["Running"\] 按照【集群状态】进行过滤。 类型：String 必选：否 ·
    /// "Name":"vpc-id","Values": \["vpc-2wds9k9p"\] 按照【VPC】进行过滤。 类型：String 必选：否 ·
    /// "Name":"tag-key","Values": \["testKey"\] 按照【标签键】进行过滤。 类型：String 必选：否 ·
    /// "Name":"tag-value","Values": \["testValue"\] 按照【标签值】进行过滤。 类型：String 必选：否 ·
    /// "Name":"Tags","Values": \["product:tke"\] 按照【标签键值对】进行过滤。 类型：String 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 集群类型，托管集群：MANAGED_CLUSTER，独立集群：INDEPENDENT_CLUSTER。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `DescribeClustersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/31862>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClustersResponse {
    /// 集群总个数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 集群信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub clusters: Vec<Cluster>,
}

/// `DescribeEdgeAvailableExtraArgsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74854>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEdgeAvailableExtraArgsRequest {
    /// 集群版本
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_version: Option<String>,
}

/// `DescribeEdgeAvailableExtraArgsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74854>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEdgeAvailableExtraArgsResponse {
    /// 集群版本
    pub cluster_version: Option<String>,
    /// 可用的自定义参数
    pub available_extra_args: Option<EdgeAvailableExtraArgs>,
}

/// `DescribeEdgeClusterExtraArgsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74853>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEdgeClusterExtraArgsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeEdgeClusterExtraArgsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74853>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEdgeClusterExtraArgsResponse {
    /// 集群自定义参数
    pub cluster_extra_args: Option<EdgeClusterExtraArgs>,
}

/// `DescribeEncryptionStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94085>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEncryptionStatusRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeEncryptionStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94085>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEncryptionStatusResponse {
    /// 加密状态 – Opening: 开启中 – Opened: 已开启 – Closing: 关闭中 – Closed: 已关闭
    pub status: Option<String>,
    /// 加密错误信息
    pub error_msg: Option<String>,
}

/// `DescribeOpenPolicyListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111011>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeOpenPolicyListRequest {
    /// 集群ID，请从容器服务集群列表获取（<https://console.cloud.tencent.com/tke2/cluster>）
    #[builder(into)]
    pub cluster_id: String,
    /// 策略分类 基线：baseline 优选：priority 可选：optional
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub category: Option<String>,
}

/// `DescribeOpenPolicyListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111011>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeOpenPolicyListResponse {
    /// 策略信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub open_policy_info_list: Vec<OpenPolicyInfo>,
    /// 集群内是否安装了gatekeeper addon
    pub gatekeeper_status: Option<i64>,
}

/// `DescribeResourceUsageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/72005>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceUsageRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeResourceUsageResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/72005>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceUsageResponse {
    /// CRD使用量
    pub crd_usage: Option<ResourceUsage>,
    /// Pod使用量，单位：个数
    pub pod_usage: Option<u64>,
    /// ReplicaSet使用量，单位：个数
    pub rs_usage: Option<u64>,
    /// ConfigMap使用量，单位：个数
    pub config_map_usage: Option<u64>,
    /// 其他资源使用量
    pub other_usage: Option<ResourceUsage>,
}

/// `DescribeSupportedRuntimeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/105241>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSupportedRuntimeRequest {
    /// K8S版本
    #[builder(into)]
    pub k8s_version: String,
}

/// `DescribeSupportedRuntimeResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/105241>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSupportedRuntimeResponse {
    /// 可选运行时列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub optional_runtimes: Vec<OptionalRuntimes>,
}

/// `DescribeTasksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125020>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTasksRequest {
    /// 根据filter做过滤，支持ClusterId（取值示例：cls-xxxx）、TaskType（任务类型，取值示例：add_cluster_cidr、node_upgrade、node_upgrade_ctl等）其中任务类型必传
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filter: Option<Vec<Filter>>,
    /// 表示最新的任务条目，此值为true的话，输出任务列表中只会有最新的一条
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub latest: Option<bool>,
}

/// `DescribeTasksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125020>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTasksResponse {
    /// 任务步骤信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tasks: Vec<Task>,
}

/// `DisableClusterAuditRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73901>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableClusterAuditRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 取值为true代表关闭集群审计时删除默认创建的日志集和主题，false代表不删除
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_log_set_and_topic: Option<bool>,
}

/// `DisableClusterDeletionProtectionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/64876>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableClusterDeletionProtectionRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DisableEncryptionProtectionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94084>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableEncryptionProtectionRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// 边缘容器参数描述
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EdgeArgsFlag {
    /// 参数名
    pub name: Option<String>,
    /// 参数类型
    pub r#type: Option<String>,
    /// 参数描述
    pub usage: Option<String>,
    /// 参数默认值
    pub default: Option<String>,
    /// 参数可选范围（目前包含range和in两种，"\[\]"代表range，如"\[1, 5\]"表示参数必须\>=1且 <=5, "()"代表in， 如"('aa',
    /// 'bb')"表示参数只能为字符串'aa'或者'bb'，该参数为空表示不校验）
    pub constraint: Option<String>,
}

/// 边缘容器集群可用的自定义参数
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EdgeAvailableExtraArgs {
    /// kube-apiserver可用的自定义参数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub kube_api_server: Vec<EdgeArgsFlag>,
    /// kube-controller-manager可用的自定义参数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub kube_controller_manager: Vec<EdgeArgsFlag>,
    /// kube-scheduler可用的自定义参数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub kube_scheduler: Vec<EdgeArgsFlag>,
    /// kubelet可用的自定义参数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub kubelet: Vec<EdgeArgsFlag>,
}

/// `EnableClusterAuditRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73900>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableClusterAuditRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// CLS日志集ID，可以通过cls接口或者控制台获取
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_id: Option<String>,
    /// CLS日志主题ID，可以通过cls接口或者控制台获取
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// topic所在region，默认为集群当前region
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_region: Option<String>,
    /// 集群类型 tke/eks 默认值：tke
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `EnableClusterDeletionProtectionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/64875>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableClusterDeletionProtectionRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `EnableEncryptionProtectionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94083>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableEncryptionProtectionRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// kms加密配置
    #[builder(into)]
    pub kms_configuration: KMSConfiguration,
}

/// 元数据拆分存储Etcd配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EtcdOverrideConfig {
    /// k8s资源，支持核心资源，控制类资源，配置及敏感资源
    #[builder(into)]
    pub resources: Option<Vec<String>>,
}

/// 不同角色的已存在节点配置参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExistedInstancesForNode {
    /// 节点角色，取值:MASTER_ETCD, WORKER。MASTER_ETCD只有在创建 INDEPENDENT_CLUSTER
    /// 独立集群时需要指定。MASTER_ETCD节点数量为3～7，建议为奇数。MASTER_ETCD最小配置为4C8G。
    #[builder(into)]
    pub node_role: Option<String>,
    /// 已存在实例的重装参数
    #[builder(into)]
    pub existed_instances_para: Option<ExistedInstancesPara>,
    /// 节点高级设置，会覆盖集群级别设置的InstanceAdvancedSettings（当前只对节点自定义参数ExtraArgs生效）
    #[builder(into)]
    pub instance_advanced_settings_override: Option<InstanceAdvancedSettings>,
    /// 自定义模式集群，可指定每个节点的pod数量
    #[builder(into)]
    pub desired_pod_numbers: Option<Vec<i64>>,
}

/// 已存在实例的重装参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExistedInstancesPara {
    /// 集群ID
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 实例额外需要设置参数信息（目前后端暂不支持此字段，我们将在未来的版本中实现）
    #[builder(into)]
    pub instance_advanced_settings: Option<InstanceAdvancedSettings>,
    /// 增强服务。通过该参数可以指定是否开启云安全、云监控等服务。若不指定该参数，则默认开启云监控、云安全服务。
    #[builder(into)]
    pub enhanced_service: Option<EnhancedService>,
    /// 节点登录信息（目前仅支持使用Password或者单个KeyIds）
    #[builder(into)]
    pub login_settings: Option<LoginSettings>,
    /// 实例所属安全组。该参数可以通过调用 DescribeSecurityGroups 的返回值中的sgId字段来获取。若不指定该参数，则绑定默认安全组。
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
    /// 重装系统时，可以指定修改实例的HostName(集群为HostName模式时，此参数必传，规则名称除不支持大写字符外与[CVM创建实例](https://cloud.tencent.com/document/product/213/15730)接口HostName一致)
    #[builder(into)]
    pub host_name: Option<String>,
}

/// 扩展调度器(Extenders)客户端配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtenderClientConfig {
    /// 访问extender服务url设置
    #[builder(into)]
    pub service: Option<ServiceReference>,
}

/// 扩展调度器(Extender)管理的扩展资源
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtenderManagedResource {
    /// 自定义资源的名称
    #[builder(into)]
    pub name: Option<String>,
    /// 调度器是否忽略该资源的默认处理
    #[builder(into)]
    pub ignored_by_scheduler: Option<bool>,
}

/// 扩展调度器(Extenders)
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Extenders {
    /// 过滤阶段接口
    #[builder(into)]
    pub filter_verb: Option<String>,
    /// 打分阶段扩展接口
    #[builder(into)]
    pub prioritize_verb: Option<String>,
    /// 打分阶段节点分数的权重,取值范围限定(0,2】
    #[builder(into)]
    pub weight: Option<i64>,
    /// 扩展调度器(Extender)管理的扩展资源
    #[builder(into)]
    pub managed_resources: Option<Vec<ExtenderManagedResource>>,
    /// extender客户端配置
    #[builder(into)]
    pub extender_client_config: Option<ExtenderClientConfig>,
    /// 抢占接口
    #[builder(into)]
    pub preempt_verb: Option<String>,
    /// 节点缓存能力
    #[builder(into)]
    pub node_cache_capable: Option<bool>,
    /// extender 是否可忽略
    #[builder(into)]
    pub ignorable: Option<bool>,
}

/// 创建集群时，选择安装的扩展组件的信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtensionAddon {
    /// 扩展组件名称
    #[builder(into)]
    pub addon_name: Option<String>,
    /// 扩展组件信息(扩展组件资源对象的json字符串描述)
    #[builder(into)]
    pub addon_param: Option<String>,
}

/// 修改标签失败的资源
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FailedResource {
    /// 资源六段式
    pub resource: Option<String>,
    /// 执行失败的原因
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Flag {
    /// 参数名
    pub name: Option<String>,
    /// 参数类型
    pub r#type: Option<String>,
    /// 参数描述
    pub usage: Option<String>,
    /// 参数默认值
    pub default: Option<String>,
    /// 参数可选范围（目前包含range和in两种，"\[\]"代表range，如"\[1, 5\]"表示参数必须\>=1且 <=5, "()"代表in， 如"('aa',
    /// 'bb')"表示参数只能为字符串'aa'或者'bb'，该参数为空表示不校验）
    pub constraint: Option<String>,
}

/// `GetClusterLevelPriceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/72004>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetClusterLevelPriceRequest {
    /// 集群规格，托管集群询价，集群等级：L20、L50、L100、L200、L500、L1000、L3000、L5000
    #[builder(into)]
    pub cluster_level: String,
}

/// `GetClusterLevelPriceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/72004>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetClusterLevelPriceResponse {
    /// 询价结果，单位：分，打折后
    pub cost: Option<u64>,
    /// 询价结果，单位：分，折扣前
    pub total_cost: Option<u64>,
    /// 总的折扣，100表示100%不打折
    pub policy: Option<f64>,
}

/// `GetUpgradeInstanceProgressRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52134>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetUpgradeInstanceProgressRequest {
    /// 集群ID（请登录 [TKE 控制台](https://console.cloud.tencent.com/tke2) 获取集群 ID ）
    #[builder(into)]
    pub cluster_id: String,
    /// 最多获取多少个节点的进度
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 从第几个节点开始获取进度
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `GetUpgradeInstanceProgressResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52134>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetUpgradeInstanceProgressResponse {
    /// 升级节点总数
    pub total: Option<i64>,
    /// 已升级节点总数
    pub done: Option<i64>,
    /// 升级任务生命周期 pending 还未开始 process 运行中 paused 已停止 pauing 正在停止 done 已完成 timeout 已超时 aborted 已取消
    pub life_state: Option<String>,
    /// 各节点升级进度详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instances: Vec<InstanceUpgradeProgressItem>,
    /// 集群当前状态
    pub cluster_status: Option<InstanceUpgradeClusterStatus>,
}

/// CVM实例数据盘挂载配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceDataDiskMountSetting {
    /// CVM实例类型
    #[builder(into)]
    pub instance_type: Option<String>,
    /// 数据盘挂载信息
    #[builder(into)]
    pub data_disks: Option<Vec<DataDisk>>,
    /// CVM实例所属可用区
    #[builder(into)]
    pub zone: Option<String>,
}

/// 节点升级过程中集群当前状态
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceUpgradeClusterStatus {
    /// pod总数
    pub pod_total: Option<i64>,
    /// NotReady pod总数
    pub not_ready_pod: Option<i64>,
}

/// 某个节点升级前检查结果
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceUpgradePreCheckResult {
    /// 检查是否通过
    pub check_pass: Option<bool>,
    /// 检查项数组
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<InstanceUpgradePreCheckResultItem>,
    /// 本节点独立pod列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub single_pods: Vec<String>,
}

/// 节点升级检查项结果
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceUpgradePreCheckResultItem {
    /// 工作负载的命名空间
    pub namespace: Option<String>,
    /// 工作负载类型
    pub work_load_kind: Option<String>,
    /// 工作负载名称
    pub work_load_name: Option<String>,
    /// 驱逐节点前工作负载running的pod数目
    pub before: Option<u64>,
    /// 驱逐节点后工作负载running的pod数目
    pub after: Option<u64>,
    /// 工作负载在本节点上的pod列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pods: Vec<String>,
}

/// 某个节点的升级进度
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceUpgradeProgressItem {
    /// 节点instanceID
    pub instance_id: Option<String>,
    /// 任务生命周期 process 运行中 paused 已停止 pauing 正在停止 done 已完成 timeout 已超时 aborted 已取消 pending 还未开始
    pub life_state: Option<String>,
    /// 升级开始时间
    pub start_at: Option<String>,
    /// 升级结束时间
    pub end_at: Option<String>,
    /// 升级前检查结果
    pub check_result: Option<InstanceUpgradePreCheckResult>,
    /// 升级步骤详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail: Vec<TaskStepInfo>,
}

/// kms加密参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KMSConfiguration {
    /// 自定义密钥,当不指定KeyId时，采用默认生成密钥（TKE-KMS）
    #[builder(into)]
    pub key_id: Option<String>,
    /// 默认生成密钥或自定义密钥地域信息
    #[builder(into)]
    pub kms_region: Option<String>,
}

/// `ModifyClusterAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/42938>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterAttributeRequest {
    /// 集群ID 取值参考： DescribeClusters
    #[builder(into)]
    pub cluster_id: String,
    /// 集群所属项目
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub project_id: Option<i64>,
    /// 集群名称,字符长度50
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_name: Option<String>,
    /// 集群描述
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_desc: Option<String>,
    /// 集群等级，等级类型：L20、L50、L100、L200、L500、L1000、L3000、L5000
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_level: Option<String>,
    /// 自动变配集群等级
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_upgrade_cluster_level: Option<AutoUpgradeClusterLevel>,
    /// 是否开启QGPU共享
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub qgpu_share_enable: Option<bool>,
    /// 集群属性
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_property: Option<ClusterProperty>,
    /// 集群是否启用高可用模式。用于指导跨可用区资源打散等高可用策略的执行
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_high_availability: Option<bool>,
    /// 集群安全模式配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_mode_config: Option<SecurityModeConfig>,
}

/// `ModifyClusterAttributeResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/42938>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyClusterAttributeResponse {
    /// 集群所属项目
    pub project_id: Option<i64>,
    /// 集群名称
    pub cluster_name: Option<String>,
    /// 集群描述
    pub cluster_desc: Option<String>,
    /// 集群等级
    pub cluster_level: Option<String>,
    /// 自动变配集群等级
    pub auto_upgrade_cluster_level: Option<AutoUpgradeClusterLevel>,
    /// 是否开启QGPU共享
    pub qgpu_share_enable: Option<bool>,
    /// 集群属性
    pub cluster_property: Option<ClusterProperty>,
    /// 集群是否启用高可用模式。用于指导跨可用区资源打散等高可用策略的执行
    pub is_high_availability: Option<bool>,
    /// 集群安全模式配置
    pub security_mode_config: Option<SecurityModeConfig>,
}

/// `ModifyClusterAuthenticationOptionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/62277>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterAuthenticationOptionsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// ServiceAccount认证配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_accounts: Option<ServiceAccountAuthenticationOptions>,
    /// OIDC认证配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub oidc_config: Option<OIDCConfigAuthenticationOptions>,
}

/// `ModifyClusterEndpointSPRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/39408>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterEndpointSPRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 安全策略放通单个IP或CIDR(例如: "192.168.1.0/24",默认为拒绝所有)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_policies: Option<Vec<String>>,
    /// 修改外网访问安全组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group: Option<String>,
}

/// `ModifyClusterExtraArgsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125019>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterExtraArgsRequest {
    /// 目标集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群自定义参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_extra_args: Option<ClusterExtraArgs>,
}

/// `ModifyClusterExtraArgsTaskStateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125018>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterExtraArgsTaskStateRequest {
    /// 集群实例ID
    #[builder(into)]
    pub cluster_id: String,
    /// 操作类型： abort 取消并回退任务
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub operation: Option<String>,
}

/// `ModifyClusterImageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111984>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterImageRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 指定有效的镜像ID，格式形如img-e55paxnt。可通过登录控制台查询，也可调用接口 [DescribeImages](https://cloud.tencent.com/document/api/213/15715)，取返回信息中的ImageId字段。
    #[builder(into)]
    pub image_id: String,
}

/// `ModifyClusterRuntimeConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/105240>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterRuntimeConfigRequest {
    /// 集群ID，必填
    #[builder(into)]
    pub cluster_id: String,
    /// 运行时版本需依据指定的Kubernetes版本进行设置。典型情况为，在升级过程中因版本冲突而需要调整运行时版本时。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_k8_s_version: Option<String>,
    /// 需要修改集群运行时填写
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_runtime_config: Option<RuntimeConfig>,
    /// 需要修改节点池运行时，填需要修改的部分
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_pool_runtime_config: Option<Vec<NodePoolRuntime>>,
}

/// `ModifyClusterSchedulerPolicyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/130333>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterSchedulerPolicyRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// SchedulerPolicy配置信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scheduler_policy_config: Option<Vec<SchedulerPolicyConfig>>,
    /// 客户端连接
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_connection: Option<ClientConnection>,
    /// 扩展调度器
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extenders: Option<Vec<Extenders>>,
    /// 高性能模式
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub high_performance: Option<bool>,
}

/// `ModifyClusterTagsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111752>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterTagsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群标签: \[{"TagKey":"env","TagValue":"dev"}\]}\]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 是否同步集群内子资源标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sync_subresource: Option<bool>,
    /// 是否同步节点池标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sync_node_pool_tags: Option<bool>,
}

/// `ModifyClusterTagsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111752>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyClusterTagsResponse {
    /// 集群标签
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// `ModifyOpenPolicyListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111010>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyOpenPolicyListRequest {
    /// 集群ID，请从容器服务集群控制台获取（<https://console.cloud.tencent.com/tke2/cluster>）。
    #[builder(into)]
    pub cluster_id: String,
    /// 修改的策略列表，目前仅支持修改EnforcementAction字段
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub open_policy_info_list: Option<Vec<OpenPolicySwitch>>,
    /// 策略分类 基线：baseline 优选：priority 可选：optional
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub category: Option<String>,
}

/// NodePool的运行时配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NodePoolRuntime {
    /// 节点池ID
    #[builder(into)]
    pub node_pool_id: Option<String>,
    /// 运行时类型，参考：<https://cloud.tencent.com/document/api/457/105241>
    #[builder(into)]
    pub runtime_type: Option<String>,
    /// 运行时版本，参考：<https://cloud.tencent.com/document/api/457/105241>
    #[builder(into)]
    pub runtime_version: Option<String>,
    /// 节点池名称，限制 255 字符
    #[builder(into)]
    pub node_pool_name: Option<String>,
}

/// OIDC认证相关配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OIDCConfigAuthenticationOptions {
    /// 创建身份提供商
    #[builder(into)]
    pub auto_create_oidc_config: Option<bool>,
    /// 创建身份提供商的ClientId
    #[builder(into)]
    pub auto_create_client_id: Option<Vec<String>>,
    /// 创建PodIdentityWebhook组件
    #[builder(into)]
    pub auto_install_pod_identity_webhook_addon: Option<bool>,
}

/// 策略实例信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OpenConstraintInfo {
    /// 策略实例关联事件数
    #[builder(into)]
    pub event_nums: Option<u64>,
    /// 策略实例名称
    #[builder(into)]
    pub name: Option<String>,
    /// 实例yaml详情base64编码
    #[builder(into)]
    pub yaml_detail: Option<String>,
}

/// opa策略信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OpenPolicyInfo {
    /// 策略分类：cluster集群策略、node节点策略、namespace命名空间策略、configuration配置相关策略、compute计算资源策略、storage存储资源策略、network网络资源策略
    pub policy_category: Option<String>,
    /// 策略中文名称
    pub policy_name: Option<String>,
    /// 策略描述
    pub policy_desc: Option<String>,
    /// 策略运行模式：dryrun空跑不生效，deny拦截生效
    pub enforcement_action: Option<String>,
    /// 关联的事件数量(最近7d)
    pub event_nums: Option<u64>,
    /// 策略英文名称
    pub name: Option<String>,
    /// 策略模板类型，支持的类型如下： 优选策略： blocknamespacedeletion：存在pod的命名空间不允许删除 blockcrddeletion：存在cr的crd不允许删除
    /// blockmountablevolumetype：禁止挂载指定的volume类型 disallowalwayspullimage：禁止镜像拉取策略使用Always
    /// tkeallowedrepos：容器镜像来源限制 blockunknowndaemonset：禁止未知的DaemonSet部署 blockpvdeletion：PV处于绑定状态则不允许删除
    /// corednsprotect：CoreDNS组件删除保护 blockschedulablenodedelete：非封锁状态的Node不允许删除
    /// resourcesdeletionprotection：资源删除保护 tkeenirequest：弹性网卡资源配置限制
    /// blockworkloadcrossversionupgrade：工作负载镜像版本升级策略管控
    /// blockserviceaccountgranthighprivilegepermission：ServiceAccount权限管控
    /// blockclusteripserviceexist：不允许Service为ClusterIP类型 blockinternetaccess：禁止公网访问 assign：禁止访问Metadata
    /// Server blockhostnetworkpod：禁止创建HostNetwork类型Pod 可选策略： blockvolumemountpath：禁止容器挂载指定的目录
    /// k8sallowedrepos：容器镜像必须以指定字符串列表中的字符串开头 k8sblockendpointeditdefaultrole：禁止默认ClusterRole修改Endpoints
    /// k8sblockloadbalancer：不允许Service为LoadBalancer类型 k8sblocknodeport：不允许Service为NodePort类型
    /// k8sblockwildcardingress：禁止ingress配置空白或通配符类型的hostname k8scontainerlimits：限制容器必须设置CPU和内存Limit
    /// k8scontainerratios：限制CPU和内存的Request与Limit的最大比率
    /// k8scontainerrequests：限制CPU和内存的Request必须设置且小于配置的最大值
    /// k8srequiredresources：必须配置内存的Limit，CPU和内存的Request
    /// k8sdisallowanonymous：不允许将白名单以外的ClusterRole和Role关联到system:anonymous User和system:unauthenticated
    /// Group k8sdisallowedtags：约束容器镜像tag k8sexternalips：限制服务externalIP仅为允许的IP地址列表
    /// k8simagedigests：容器镜像必须包含digest noupdateserviceaccount：拒绝白名单外的资源更新ServiceAccount
    /// k8sreplicalimits：要求具有spec.replicas字段的对象（Deployments、ReplicaSets等）在定义的范围内
    /// k8srequiredannotations：要求资源包含指定的annotations，其值与提供的正则表达式匹配
    /// k8srequiredlabels：要求资源包含指定的标签，其值与提供的正则表达式匹配 k8srequiredprobes：要求Pod具有Readiness或Liveness Probe
    /// k8spspautomountserviceaccounttokenpod：约束容器不能设置automountServiceAccountToken为true
    /// k8spspallowprivilegeescalationcontainer：约束PodSecurityPolicy中的allowPrivilegeEscalation字段为false
    /// k8spspapparmor：约束AppArmor字段列表
    /// k8spspcapabilities：限制PodSecurityPolicy中的allowedCapabilities和requiredDropCapabilities字段
    /// k8spspflexvolumes：约束PodSecurityPolicy中的allowedFlexVolumes字段类型
    /// k8spspforbiddensysctls：约束PodSecurityPolicy中的sysctls字段不能使用的name
    /// k8spspfsgroup：控制PodSecurityPolicy中的fsGroup字段在限制范围内
    /// k8spsphostfilesystem：约束PodSecurityPolicy中的hostPath字段的参数
    /// k8spsphostnamespace：限制PodSecurityPolicy中的hostPID和hostIPC字段
    /// k8spsphostnetworkingports：约束PodSecurityPolicy中的hostNetwork和hostPorts字段
    /// k8spspprivilegedcontainer：禁止PodSecurityPolicy中的privileged字段为true
    /// k8spspprocmount：约束PodSecurityPolicy中的allowedProcMountTypes字段
    /// k8spspreadonlyrootfilesystem：约束PodSecurityPolicy中的readOnlyRootFilesystem字段
    /// k8spspseccomp：约束PodSecurityPolicy上的seccomp.security.alpha.kubernetes.io/allowedProfileNames注解
    /// k8spspselinuxv2：约束Pod定义SELinux配置的允许列表
    /// k8spspallowedusers：约束PodSecurityPolicy中的runAsUser、runAsGroup、supplementalGroups和fsGroup字段
    /// k8spspvolumetypes：约束PodSecurityPolicy中的volumes字段类型
    pub kind: Option<String>,
    /// 策略开关状态：open打开，close关闭
    pub enabled_status: Option<String>,
    /// 策略的实例的yaml示例base64编码
    pub constraint_yaml_example: Option<String>,
    /// 策略关联的实例列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub open_constraint_info_list: Vec<OpenConstraintInfo>,
}

/// opa策略开关
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OpenPolicySwitch {
    /// 策略运行模式：dryrun空跑不生效，deny拦截生效
    #[builder(into)]
    pub enforcement_action: Option<String>,
    /// 策略英文名称
    #[builder(into)]
    pub name: Option<String>,
    /// 策略模板类型，可选值： 优选策略： blocknamespacedeletion：存在pod的命名空间不允许删除 blockcrddeletion：存在cr的crd不允许删除
    /// blockmountablevolumetype：禁止挂载指定的volume类型 disallowalwayspullimage：禁止镜像拉取策略使用Always
    /// tkeallowedrepos：容器镜像来源限制 blockunknowndaemonset：禁止未知的DaemonSet部署 blockpvdeletion：PV处于绑定状态则不允许删除
    /// corednsprotect：CoreDNS组件删除保护 blockschedulablenodedelete：非封锁状态的Node不允许删除
    /// resourcesdeletionprotection：资源删除保护 tkeenirequest：弹性网卡资源配置限制
    /// blockworkloadcrossversionupgrade：工作负载镜像版本升级策略管控
    /// blockserviceaccountgranthighprivilegepermission：ServiceAccount权限管控
    /// blockclusteripserviceexist：不允许Service为ClusterIP类型 blockinternetaccess：禁止公网访问 assign：禁止访问Metadata
    /// Server blockhostnetworkpod：禁止创建HostNetwork类型Pod 可选策略： blockvolumemountpath：禁止容器挂载指定的目录
    /// k8sallowedrepos：容器镜像必须以指定字符串列表中的字符串开头 k8sblockendpointeditdefaultrole：禁止默认ClusterRole修改Endpoints
    /// k8sblockloadbalancer：不允许Service为LoadBalancer类型 k8sblocknodeport：不允许Service为NodePort类型
    /// k8sblockwildcardingress：禁止ingress配置空白或通配符类型的hostname k8scontainerlimits：限制容器必须设置CPU和内存Limit
    /// k8scontainerratios：限制CPU和内存的Request与Limit的最大比率
    /// k8scontainerrequests：限制CPU和内存的Request必须设置且小于配置的最大值
    /// k8srequiredresources：必须配置内存的Limit，CPU和内存的Request
    /// k8sdisallowanonymous：不允许将白名单以外的ClusterRole和Role关联到system:anonymous User和system:unauthenticated
    /// Group k8sdisallowedtags：约束容器镜像tag k8sexternalips：限制服务externalIP仅为允许的IP地址列表
    /// k8simagedigests：容器镜像必须包含digest noupdateserviceaccount：拒绝白名单外的资源更新ServiceAccount
    /// k8sreplicalimits：要求具有spec.replicas字段的对象（Deployments、ReplicaSets等）在定义的范围内
    /// k8srequiredannotations：要求资源包含指定的annotations，其值与提供的正则表达式匹配
    /// k8srequiredlabels：要求资源包含指定的标签，其值与提供的正则表达式匹配 k8srequiredprobes：要求Pod具有Readiness或Liveness Probe
    /// k8spspautomountserviceaccounttokenpod：约束容器不能设置automountServiceAccountToken为true
    /// k8spspallowprivilegeescalationcontainer：约束PodSecurityPolicy中的allowPrivilegeEscalation字段为false
    /// k8spspapparmor：约束AppArmor字段列表
    /// k8spspcapabilities：限制PodSecurityPolicy中的allowedCapabilities和requiredDropCapabilities字段
    /// k8spspflexvolumes：约束PodSecurityPolicy中的allowedFlexVolumes字段类型
    /// k8spspforbiddensysctls：约束PodSecurityPolicy中的sysctls字段不能使用的name
    /// k8spspfsgroup：控制PodSecurityPolicy中的fsGroup字段在限制范围内
    /// k8spsphostfilesystem：约束PodSecurityPolicy中的hostPath字段的参数
    /// k8spsphostnamespace：限制PodSecurityPolicy中的hostPID和hostIPC字段
    /// k8spsphostnetworkingports：约束PodSecurityPolicy中的hostNetwork和hostPorts字段
    /// k8spspprivilegedcontainer：禁止PodSecurityPolicy中的privileged字段为true
    /// k8spspprocmount：约束PodSecurityPolicy中的allowedProcMountTypes字段
    /// k8spspreadonlyrootfilesystem：约束PodSecurityPolicy中的readOnlyRootFilesystem字段
    /// k8spspseccomp：约束PodSecurityPolicy上的seccomp.security.alpha.kubernetes.io/allowedProfileNames注解
    /// k8spspselinuxv2：约束Pod定义SELinux配置的允许列表
    /// k8spspallowedusers：约束PodSecurityPolicy中的runAsUser、runAsGroup、supplementalGroups和fsGroup字段
    /// k8spspvolumetypes：约束PodSecurityPolicy中的volumes字段类型
    #[builder(into)]
    pub kind: Option<String>,
    /// 策略开关状态：open打开，close关闭
    #[builder(into)]
    pub enabled_status: Option<String>,
    /// 策略关联的实例列表
    #[builder(into)]
    pub open_constraint_info_list: Option<Vec<OpenConstraintInfo>>,
}

/// 可选运行时
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OptionalRuntimes {
    /// 运行时类型
    pub runtime_type: Option<String>,
    /// 运行时版本列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub runtime_versions: Vec<String>,
    /// 该类型的默认运行时版本
    pub default_version: Option<String>,
}

/// 管理调度插件(plugins)的启用和禁用
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PluginSet {
    /// 指定需要额外启用的插件列表
    #[builder(into)]
    pub enabled: Option<Vec<SchedulerPolicyPriority>>,
    /// 指定需要禁用的默认插件列表
    #[builder(into)]
    pub disabled: Option<Vec<SchedulerPolicyPriority>>,
}

/// 集群资源使用量
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResourceUsage {
    /// 资源类型，参考k8s 官方资源
    pub name: Option<String>,
    /// 资源使用量，单位：个数
    pub usage: Option<u64>,
    /// 资源使用详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub details: Vec<ResourceUsageDetail>,
}

/// 资源使用明细
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResourceUsageDetail {
    /// 资源名称
    pub name: Option<String>,
    /// 资源使用量
    pub usage: Option<u64>,
}

/// `RotateClusterTokenRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/133506>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RotateClusterTokenRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群类型，枚举类型：TKEServerless、TKE，为对应集群类型。默认TKE
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
    /// 执行操作，枚举类型：CreateNewToken、RevokeOldToken、RecoverOldToken。
    /// CreateNewToken：创建新的token并使之生效，注意默认最多有两个token同时生效，需要多个token生效，Force必须为true。
    /// RevokeOldToken：删除老的token并使之失效，此时ClusterToken是必传。
    /// RecoverOldToken：恢复老的token并使之生效，此时ClusterToken是必传，必须有对应的RevokeOldToken任务且任务成功才可以调用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub operation: Option<String>,
    /// 集群token，只有Operation为RevokeOldToken和RecoverOldToken时需要传入。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub cluster_token: Option<SecretString>,
    /// 默认false，只有Operation为CreateNewToken时需要，设置为true时，才可以超过两个token。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force: Option<bool>,
}

/// 不同角色的节点配置参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RunInstancesForNode {
    /// 节点角色，取值:MASTER_ETCD, WORKER。MASTER_ETCD只有在创建 INDEPENDENT_CLUSTER
    /// 独立集群时需要指定。MASTER_ETCD节点数量为3～7，建议为奇数。MASTER_ETCD节点最小配置为4C8G。
    #[builder(into)]
    pub node_role: Option<String>,
    /// CVM创建透传参数，json化字符串格式，详见[CVM创建实例](https://cloud.tencent.com/document/product/213/15730)接口，传入公共参数外的其他参数即可，其中ImageId会替换为TKE集群OS对应的镜像。
    #[builder(into)]
    pub run_instances_para: Option<Vec<String>>,
    /// 节点高级设置，该参数会覆盖集群级别设置的InstanceAdvancedSettings，和上边的RunInstancesPara按照顺序一一对应（当前只对节点自定义参数ExtraArgs生效）。
    #[builder(into)]
    pub instance_advanced_settings_overrides: Option<Vec<InstanceAdvancedSettings>>,
}

/// `ScaleInClusterMasterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/64792>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ScaleInClusterMasterRequest {
    /// 集群实例ID
    #[builder(into)]
    pub cluster_id: String,
    /// master缩容选项
    #[builder(into)]
    pub scale_in_masters: Vec<ScaleInMaster>,
}

/// master节点缩容参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ScaleInMaster {
    /// 实例ID
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 缩容的实例角色：MASTER,ETCD,MASTER_ETCD
    #[builder(into)]
    pub node_role: Option<String>,
    /// 实例删除时的策略：terminate（销毁实例，仅支持按量计费云主机实例） retain （仅移除，保留实例）
    #[builder(into)]
    pub instance_delete_mode: Option<String>,
}

/// `ScaleOutClusterMasterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/64791>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ScaleOutClusterMasterRequest {
    /// 集群实例ID
    #[builder(into)]
    pub cluster_id: String,
    /// 新建节点参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub run_instances_for_node: Option<Vec<RunInstancesForNode>>,
    /// 添加已有节点相关参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub existed_instances_for_node: Option<Vec<ExistedInstancesForNode>>,
    /// 实例高级设置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_advanced_settings: Option<InstanceAdvancedSettings>,
    /// 集群master组件自定义参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extra_args: Option<ClusterExtraArgs>,
}

/// 调度器plugin配置参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SchedulerPluginConfigs {
    /// 配置的插件的名称
    #[builder(into)]
    pub name: Option<String>,
    /// 初始化时传递给插件的参数，对{"apiVersion":"kubescheduler.config.k8s.io/v1beta3","kind":"NodeResourcesFitArgs","scoringStrategy":{"type":"LeastAllocated"}}base64后的结果
    #[builder(into)]
    pub args: Option<String>,
}

/// SchedulerPolicy配置信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SchedulerPolicyConfig {
    /// 调度器名称
    #[builder(into)]
    pub scheduler_name: Option<String>,
    /// 调度器plugin配置参数
    #[builder(into)]
    pub plugin_configs: Option<Vec<SchedulerPluginConfigs>>,
    /// 插件配置
    #[builder(into)]
    pub plugin_set: Option<PluginSet>,
}

/// 调度策略权重
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SchedulerPolicyPriority {
    /// 打分函数名称
    #[builder(into)]
    pub name: Option<String>,
    /// 权重
    #[builder(into)]
    pub weight: Option<i64>,
}

/// 集群安全模式相关参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityModeConfig {
    /// 安全模式开关（true 开启 / false 关闭）
    #[builder(into)]
    pub enabled: Option<bool>,
    /// 灰度 namespace 列表
    #[builder(into)]
    pub namespaces: Option<Vec<String>>,
    /// 灰度 Pod label
    #[builder(into)]
    pub labels: Option<Vec<Label>>,
}

/// ServiceAccount认证相关配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ServiceAccountAuthenticationOptions {
    /// 使用TKE默认issuer和jwksuri
    #[builder(into)]
    pub use_tke_default: Option<bool>,
    /// service-account-issuer
    #[builder(into)]
    pub issuer: Option<String>,
    /// service-account-jwks-uri
    #[builder(into)]
    pub jwksuri: Option<String>,
    /// 如果为true，则会自动创建允许匿名用户访问'/.well-known/openid-configuration'和/openid/v1/jwks的rbac规则
    #[builder(into)]
    pub auto_create_discovery_anonymous_auth: Option<bool>,
}

/// 调度器访问自定义 Extender 服务 URL 的设置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ServiceReference {
    /// 命名空间
    #[builder(into)]
    pub namespace: Option<String>,
    /// 服务名称
    #[builder(into)]
    pub name: Option<String>,
    /// 服务端口
    #[builder(into)]
    pub port: Option<i64>,
    /// 服务路径
    #[builder(into)]
    pub path: Option<String>,
    /// 服务协议
    #[builder(into)]
    pub scheme: Option<String>,
}

/// `SwitchClusterEndpointRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125920>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SwitchClusterEndpointRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 是否为外网访问（TRUE 外网访问 FALSE 内网访问，默认值： FALSE）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_extranet: Option<bool>,
    /// 切换回滚至非直连
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rollback: Option<bool>,
}

/// 任务信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Task {
    /// 任务状态（process(运行中)、pause(暂停)、pausing(暂停中)、paused(已暂停)、done(已完成)、abort(中止)、aborted(已中止)、resume(重新执行)）
    pub life_state: Option<String>,
    /// 任务目标ID
    pub target_obj: Option<String>,
    /// 任务参数
    pub param: Option<String>,
    /// 任务类型
    pub task_type: Option<String>,
    /// 任务失败原因
    pub last_error: Option<String>,
    /// 任务所属集群ID
    pub cluster_id: Option<String>,
    /// 任务开始时间
    pub created_at: Option<String>,
    /// 任务更新时间
    pub updated_at: Option<String>,
    /// 创建任务唯一请求ID
    pub task_id: Option<String>,
}

/// `UpdateClusterKubeconfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/90300>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateClusterKubeconfigRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 子账户Uin列表，传空默认为调用此接口的SubUin
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_accounts: Option<Vec<String>>,
}

/// `UpdateClusterKubeconfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/90300>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpdateClusterKubeconfigResponse {
    /// 已更新的子账户Uin列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub updated_sub_accounts: Vec<String>,
}

/// `UpdateClusterVersionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/52133>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateClusterVersionRequest {
    /// 集群 Id
    #[builder(into)]
    pub cluster_id: String,
    /// 需要升级到的版本
    #[builder(into)]
    pub dst_version: String,
    /// 集群自定义参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extra_args: Option<ClusterExtraArgs>,
    /// 可容忍的最大不可用pod数目。默认0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_not_ready_percent: Option<f64>,
    /// 是否跳过预检查阶段，默认false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub skip_pre_check: Option<bool>,
}

/// `UpgradeClusterInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/50365>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpgradeClusterInstancesRequest {
    /// 集群ID（请登录 TKE 控制台 获取集群 ID ）
    #[builder(into)]
    pub cluster_id: String,
    /// create 表示开始一次升级任务 pause 表示停止任务 resume表示继续任务 abort表示终止任务
    #[builder(into)]
    pub operation: String,
    /// 升级类型，只有Operation是create需要设置 reset 大版本重装升级 hot 小版本热升级 major 大版本原地升级
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub upgrade_type: Option<String>,
    /// 需要升级的节点列表，可以通过控制台或 查询待升级节点接口 获取
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 当节点重新加入集群时候所使用的参数，参考添加已有节点接口
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub reset_param: Option<UpgradeNodeResetParam>,
    /// 是否忽略节点升级前检查，默认值 false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub skip_pre_check: Option<bool>,
    /// 最大可容忍的不可用Pod百分比，如果设置 0 表示不做校验 取值范围：\[0, 100\] 默认值：20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_not_ready_percent: Option<f64>,
    /// 是否升级节点运行时，默认false不升级
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub upgrade_run_time: Option<bool>,
    /// 支持多个节点并行升级，默认值为 1，最大并行数为15
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub concurrent: Option<i64>,
}

/// 节点升级重装参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradeNodeResetParam {
    /// 实例额外需要设置参数信息
    #[builder(into)]
    pub instance_advanced_settings: Option<InstanceAdvancedSettings>,
    /// 增强服务。通过该参数可以指定是否开启云安全、云监控等服务。若不指定该参数，则默认开启云监控、云安全服务。
    #[builder(into)]
    pub enhanced_service: Option<EnhancedService>,
    /// 节点登录信息（目前仅支持使用Password或者单个KeyIds）
    #[builder(into)]
    pub login_settings: Option<LoginSettings>,
    /// 实例所属安全组。该参数可以通过调用 DescribeSecurityGroups 的返回值中的sgId字段来获取。若不指定该参数，则绑定默认安全组。（目前仅支持设置单个sgId）
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
}
