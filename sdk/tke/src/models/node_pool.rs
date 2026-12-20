//! 节点池相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `AddNodeToNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49437>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AddNodeToNodePoolRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池id
    #[builder(into)]
    pub node_pool_id: String,
    /// 节点id，获取参考 <https://cloud.tencent.com/document/product/213/15728>
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// 注释
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AnnotationValue {
    /// 注释键
    #[builder(into)]
    pub name: Option<String>,
    /// 注释值
    #[builder(into)]
    pub value: Option<String>,
}

/// 自动扩缩容的节点
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AutoscalingAdded {
    /// 正在加入中的节点数量
    pub joining: Option<i64>,
    /// 初始化中的节点数量
    pub initializing: Option<i64>,
    /// 正常的节点数量
    pub normal: Option<i64>,
    /// 节点总数
    pub total: Option<i64>,
}

/// 集群弹性伸缩配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterAsGroupOption {
    /// 是否开启缩容
    #[builder(into)]
    pub is_scale_down_enabled: Option<bool>,
    /// 多伸缩组情况下扩容选择算法(random 随机选择，most-pods 最多类型的Pod least-waste 最少的资源浪费，默认为random)
    #[builder(into)]
    pub expander: Option<String>,
    /// 最大并发缩容数
    #[builder(into)]
    pub max_empty_bulk_delete: Option<i64>,
    /// 集群扩容后多少分钟开始判断缩容（默认为10分钟）
    #[builder(into)]
    pub scale_down_delay: Option<i64>,
    /// 节点连续空闲多少分钟后被缩容（默认为 10分钟）
    #[builder(into)]
    pub scale_down_unneeded_time: Option<i64>,
    /// 节点资源使用量低于多少(百分比)时认为空闲(默认: 50(百分比))
    #[builder(into)]
    pub scale_down_utilization_threshold: Option<i64>,
    /// 含有本地存储Pod的节点是否不缩容(默认： true)
    #[builder(into)]
    pub skip_nodes_with_local_storage: Option<bool>,
    /// 含有kube-system namespace下非DaemonSet管理的Pod的节点是否不缩容 (默认： true)
    #[builder(into)]
    pub skip_nodes_with_system_pods: Option<bool>,
    /// 计算资源使用量时是否默认忽略DaemonSet的实例(默认值: False，不忽略)
    #[builder(into)]
    pub ignore_daemon_sets_utilization: Option<bool>,
    /// CA做健康性判断的个数，默认3，即超过OkTotalUnreadyCount个数后，CA会进行健康性判断。
    #[builder(into)]
    pub ok_total_unready_count: Option<i64>,
    /// 未就绪节点的最大百分比，此后CA会停止操作
    #[builder(into)]
    pub max_total_unready_percentage: Option<i64>,
    /// 表示未准备就绪的节点在有资格进行缩减之前应该停留多少分钟
    #[builder(into)]
    pub scale_down_unready_time: Option<i64>,
    /// CA删除未在Kubernetes中注册的节点之前等待的分钟数
    #[builder(into)]
    pub unregistered_node_removal_time: Option<i64>,
}

/// `CreateClusterNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49436>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterNodePoolRequest {
    /// cluster id
    #[builder(into)]
    pub cluster_id: String,
    /// AutoScalingGroupPara AS组参数，参考 <https://cloud.tencent.com/document/product/377/20440>
    #[builder(into)]
    pub auto_scaling_group_para: String,
    /// LaunchConfigurePara 运行参数，参考 <https://cloud.tencent.com/document/product/377/20447>
    #[builder(into)]
    pub launch_configure_para: String,
    /// InstanceAdvancedSettings
    #[builder(into)]
    pub instance_advanced_settings: InstanceAdvancedSettings,
    /// 是否启用自动伸缩
    #[builder(into)]
    pub enable_autoscale: bool,
    /// 节点池名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// Labels标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub labels: Option<Vec<Label>>,
    /// Taints互斥
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub taints: Option<Vec<Taint>>,
    /// 节点Annotation 列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub annotations: Option<Vec<AnnotationValue>>,
    /// 节点池纬度运行时类型及版本
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container_runtime: Option<String>,
    /// 运行时版本
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub runtime_version: Option<String>,
    /// 节点池os，当为自定义镜像时，传镜像id；否则为公共镜像的osName
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_pool_os: Option<String>,
    /// 容器的镜像版本，"DOCKER_CUSTOMIZE"(容器定制版),"GENERAL"(普通版本，默认值)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub os_customize_type: Option<String>,
    /// 资源标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 删除保护开关
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deletion_protection: Option<bool>,
    /// 跳过校验选项，目前支持 "VpcDnsCheck"
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub skip_validate_options: Option<Vec<String>>,
}

/// `CreateClusterNodePoolResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49436>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateClusterNodePoolResponse {
    /// 节点池id
    pub node_pool_id: Option<String>,
}

/// `DeleteClusterNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49434>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterNodePoolRequest {
    /// 节点池对应的 ClusterId
    #[builder(into)]
    pub cluster_id: String,
    /// 需要删除的节点池 Id 列表
    #[builder(into)]
    pub node_pool_ids: Vec<String>,
    /// 删除节点池时是否保留节点池内节点(节点仍然会被移出集群，但对应的实例不会被销毁)
    #[builder(into)]
    pub keep_instance: bool,
}

/// `DescribeClusterAsGroupOptionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/40472>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterAsGroupOptionRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribeClusterAsGroupOptionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/40472>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterAsGroupOptionResponse {
    /// 集群弹性伸缩属性
    pub cluster_as_group_option: Option<ClusterAsGroupOption>,
}

/// `DescribeClusterNodePoolDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49433>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterNodePoolDetailRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池id
    #[builder(into)]
    pub node_pool_id: String,
}

/// `DescribeClusterNodePoolDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49433>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterNodePoolDetailResponse {
    /// 节点池详情
    pub node_pool: Option<NodePool>,
}

/// `DescribeClusterNodePoolsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49432>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterNodePoolsRequest {
    /// ClusterId（集群id）
    #[builder(into)]
    pub cluster_id: String,
    /// · "Name":"NodePoolsName","Values": \["test"\] 按照【节点池名】进行过滤。 类型：String 必选：否 ·
    /// "Name":"NodePoolsId","Values": \["np-d2mb2zb"\] 按照【节点池id】进行过滤。 类型：String 必选：否 ·
    /// "Name":"Tags","Values": \["product:tke"\] 按照【标签键值对】进行过滤。 类型：String 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeClusterNodePoolsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49432>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterNodePoolsResponse {
    /// NodePools（节点池列表）
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub node_pool_set: Vec<NodePool>,
    /// 资源总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// 手动加入的节点
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ManuallyAdded {
    /// 加入中的节点数量
    pub joining: Option<i64>,
    /// 初始化中的节点数量
    pub initializing: Option<i64>,
    /// 正常的节点数量
    pub normal: Option<i64>,
    /// 节点总数
    pub total: Option<i64>,
}

/// `ModifyClusterAsGroupOptionAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51289>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterAsGroupOptionAttributeRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群弹性伸缩属性
    #[builder(into)]
    pub cluster_as_group_option: ClusterAsGroupOption,
}

/// `ModifyClusterNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49431>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterNodePoolRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池ID
    #[builder(into)]
    pub node_pool_id: String,
    /// 名称，最长63个字符，只能包含小写字母、数字及分隔符“_”，且必须以小写字母开头，数字或小写字母结尾
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 最大节点数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_nodes_num: Option<i64>,
    /// 最小节点数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub min_nodes_num: Option<i64>,
    /// 标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub labels: Option<Vec<Label>>,
    /// 污点
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub taints: Option<Vec<Taint>>,
    /// 节点 Annotation 列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub annotations: Option<Vec<AnnotationValue>>,
    /// 是否开启伸缩
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_autoscale: Option<bool>,
    /// 操作系统名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub os_name: Option<String>,
    /// 镜像版本，"DOCKER_CUSTOMIZE"(容器定制版),"GENERAL"(普通版本，默认值)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub os_customize_type: Option<String>,
    /// GPU驱动版本，CUDA版本，cuDNN版本以及是否启用MIG特性
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub gpu_args: Option<GPUArgs>,
    /// base64编码后的自定义脚本
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_script: Option<String>,
    /// 更新label和taint时忽略存量节点
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ignore_existed_node: Option<bool>,
    /// 节点自定义参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extra_args: Option<InstanceExtraArgs>,
    /// 资源标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 设置加入的节点是否参与调度，默认值为0，表示参与调度；非0表示不参与调度, 待节点初始化完成之后, 可执行kubectl uncordon nodename使node加入调度.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub unschedulable: Option<i64>,
    /// 删除保护开关
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deletion_protection: Option<bool>,
    /// dockerd --graph 指定值, 默认为 /var/lib/docker
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub docker_graph_path: Option<String>,
    /// base64编码后的自定义脚本
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub pre_start_user_script: Option<String>,
}

/// `ModifyNodePoolDesiredCapacityAboutAsgRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51013>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyNodePoolDesiredCapacityAboutAsgRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池id
    #[builder(into)]
    pub node_pool_id: String,
    /// 节点池所关联的伸缩组的期望实例数，单位个
    #[builder(into)]
    pub desired_capacity: i64,
}

/// `ModifyNodePoolInstanceTypesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/60598>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyNodePoolInstanceTypesRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池id
    #[builder(into)]
    pub node_pool_id: String,
    /// 机型列表，参考 <https://cloud.tencent.com/document/product/213/11518，主实例机型不支持修改>
    #[builder(into)]
    pub instance_types: Vec<String>,
}

/// 节点统计列表
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NodeCountSummary {
    /// 手动管理的节点
    pub manually_added: Option<ManuallyAdded>,
    /// 自动管理的节点
    pub autoscaling_added: Option<AutoscalingAdded>,
}

/// 节点池描述
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NodePool {
    /// NodePoolId 资源池id
    pub node_pool_id: Option<String>,
    /// Name 资源池名称
    pub name: Option<String>,
    /// ClusterInstanceId 集群实例id
    pub cluster_instance_id: Option<String>,
    /// LifeState 状态，当前节点池生命周期状态包括：creating，normal，updating，deleting，deleted
    pub life_state: Option<String>,
    /// LaunchConfigurationId 配置
    pub launch_configuration_id: Option<String>,
    /// AutoscalingGroupId 分组id
    pub autoscaling_group_id: Option<String>,
    /// Labels 标签
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub labels: Vec<Label>,
    /// Taints 污点标记
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub taints: Vec<Taint>,
    /// 节点 Annotation 列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub annotations: Vec<AnnotationValue>,
    /// NodeCountSummary 节点列表
    pub node_count_summary: Option<NodeCountSummary>,
    /// 状态信息
    pub autoscaling_group_status: Option<String>,
    /// 最大节点数量
    pub max_nodes_num: Option<i64>,
    /// 最小节点数量
    pub min_nodes_num: Option<i64>,
    /// 期望的节点数量
    pub desired_nodes_num: Option<i64>,
    /// 运行时描述
    pub runtime_config: Option<RuntimeConfig>,
    /// 节点池osName
    pub node_pool_os: Option<String>,
    /// 容器的镜像版本，"DOCKER_CUSTOMIZE"(容器定制版),"GENERAL"(普通版本，默认值)
    pub os_customize_type: Option<String>,
    /// 镜像id
    pub image_id: Option<String>,
    /// 集群属于节点podCIDR大小自定义模式时，节点池需要带上pod数量属性
    pub desired_pod_num: Option<i64>,
    /// 用户自定义脚本
    pub user_script: Option<String>,
    /// 资源标签
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 删除保护开关
    pub deletion_protection: Option<bool>,
    /// 节点配置
    pub extra_args: Option<InstanceExtraArgs>,
    /// GPU驱动相关参数
    pub gpu_args: Option<GPUArgs>,
    /// dockerd --graph 指定值, 默认为 /var/lib/docker
    pub docker_graph_path: Option<String>,
    /// 多盘数据盘挂载信息：新建节点时请确保购买CVM的参数传递了购买多个数据盘的信息，如CreateClusterInstances
    /// API的RunInstancesPara下的DataDisks也需要设置购买多个数据盘,
    /// 具体可以参考CreateClusterInstances接口的添加集群节点(多块数据盘)样例；添加已有节点时，请确保填写的分区信息在节点上真实存在
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data_disks: Vec<DataDisk>,
    /// 是否不可调度
    pub unschedulable: Option<i64>,
    /// 用户自定义脚本,在UserScript前执行
    pub pre_start_user_script: Option<String>,
}

/// `RemoveNodeFromNodePoolRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49430>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RemoveNodeFromNodePoolRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池id
    #[builder(into)]
    pub node_pool_id: String,
    /// 节点id列表，一次最多支持100台
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `SetNodePoolNodeProtectionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/53705>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SetNodePoolNodeProtectionRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 节点池id
    #[builder(into)]
    pub node_pool_id: String,
    /// 节点id
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 节点是否需要移出保护
    #[builder(into)]
    pub protected_from_scale_in: bool,
}

/// `SetNodePoolNodeProtectionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/53705>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SetNodePoolNodeProtectionResponse {
    /// 成功设置的节点id
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub succeed_instance_ids: Vec<String>,
    /// 没有成功设置的节点id
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_instance_ids: Vec<String>,
}
