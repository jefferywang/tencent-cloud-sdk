//! Docker容器相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeDockerActivitiesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95476>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDockerActivitiesRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// Docker活动ID列表。可通过[DescribeDockerActivities](https://cloud.tencent.com/document/product/1207/95476)接口返回值中的ActivityId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub activity_ids: Option<Vec<String>>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 活动创建时间的起始值，时间戳秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub created_time_begin: Option<i64>,
    /// 活动创建时间的结束值，时间戳秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub created_time_end: Option<i64>,
}

/// `DescribeDockerActivitiesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95476>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDockerActivitiesResponse {
    /// 总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// Docker活动列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub docker_activity_set: Vec<DockerActivity>,
}

/// `DescribeDockerContainerConfigurationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95475>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDockerContainerConfigurationRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 容器ID。可通过[DescribeDockerContainers](https://cloud.tencent.com/document/product/1207/95473)接口返回值中的ContainerId获取。
    #[builder(into)]
    pub container_id: String,
}

/// `DescribeDockerContainerConfigurationResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95475>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDockerContainerConfigurationResponse {
    /// Docker容器配置信息。
    pub container_configuration: Option<DockerContainerConfiguration>,
}

/// `DescribeDockerContainerDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95474>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDockerContainerDetailRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 容器ID。可通过[DescribeDockerContainers](https://cloud.tencent.com/document/product/1207/95473)接口返回值中的ContainerId获取。
    #[builder(into)]
    pub container_id: String,
}

/// `DescribeDockerContainerDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95474>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDockerContainerDetailResponse {
    /// Docker容器详情，json字符串base64编码。
    pub container_detail: Option<String>,
}

/// `DescribeDockerContainersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95473>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDockerContainersRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 容器ID列表。可通过[DescribeDockerContainers](https://cloud.tencent.com/document/product/1207/95473)接口返回值中的ContainerId获取。参数不支持同时指定 ContainerIds 和 Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container_ids: Option<Vec<String>>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 过滤器列表。 container-id 按照【容器ID】进行过滤。 类型：String 必选：否 container-name 按照【容器名称】进行过滤。 类型：String 必选：否
    /// 每次请求的 Filters 的上限为 10，Filter.Values 的上限为 5。参数不支持同时指定 ContainerIds 和 Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeDockerContainersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95473>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDockerContainersResponse {
    /// 总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 容器列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub docker_container_set: Vec<DockerContainer>,
}

/// Docker活动信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DockerActivity {
    /// 活动ID。
    pub activity_id: Option<String>,
    /// 活动名称。
    pub activity_name: Option<String>,
    /// 活动状态。取值范围： INIT：表示初始化，活动尚未执行 OPERATING：表示活动执行中 SUCCESS：表示活动执行成功 FAILED：表示活动执行失败
    pub activity_state: Option<String>,
    /// 活动执行的命令输出，以base64编码。
    pub activity_command_output: Option<String>,
    /// 容器ID列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub container_ids: Vec<String>,
    /// 创建时间。按照 ISO8601 标准表示，并且使用 UTC 时间。
    pub created_time: Option<String>,
    /// 结束时间。按照 ISO8601 标准表示，并且使用 UTC 时间。
    pub end_time: Option<String>,
}

/// Docker容器信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DockerContainer {
    /// 容器ID
    pub container_id: Option<String>,
    /// 容器名称
    pub container_name: Option<String>,
    /// 容器镜像地址
    pub container_image: Option<String>,
    /// 容器Command
    pub command: Option<String>,
    /// 容器状态描述
    pub status: Option<String>,
    /// 容器状态，和docker的容器状态保持一致，当前取值有：created（已创建）、restarting（重启中）、running（运行中）、removing（迁移中）、paused（暂停）、exited（停止）和dead（死亡）
    pub state: Option<String>,
    /// 容器端口主机端口映射列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub publish_port_set: Vec<DockerContainerPublishPort>,
    /// 容器挂载本地卷列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub volume_set: Vec<DockerContainerVolume>,
    /// 创建时间。按照 ISO8601 标准表示，并且使用 UTC 时间。
    pub created_time: Option<String>,
}

/// `ModifyDockerContainerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95472>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDockerContainerRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 容器ID。可通过[DescribeDockerContainers](https://cloud.tencent.com/document/product/1207/95473)接口返回值中的ContainerId获取。
    #[builder(into)]
    pub container_id: String,
    /// 环境变量列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub envs: Option<Vec<ContainerEnv>>,
    /// 容器端口主机端口映射列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub publish_ports: Option<Vec<DockerContainerPublishPort>>,
    /// 容器加载本地卷列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub volumes: Option<Vec<DockerContainerVolume>>,
    /// 运行的命令
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub command: Option<String>,
    /// 容器重启策略，对应docker "--restart"参数。 枚举值: no: 不自动重启。默认策略。 on-failure\[:max-retries\]:
    /// 当容器退出码非0时重启容器。使用max-retries限制重启次数，比如on-failure:10，限制最多重启10次。 always: 只要容器退出就重启。 unless-stopped:
    /// 始终重新启动容器，包括在守护进程启动时，除非容器在 Docker 守护进程停止之前进入停止状态。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub restart_policy: Option<String>,
}

/// `ModifyDockerContainerResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95472>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyDockerContainerResponse {
    /// Docker活动ID。
    pub docker_activity_id: Option<String>,
}

/// `RemoveDockerContainersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RemoveDockerContainersRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 容器ID列表。可通过[DescribeDockerContainers](https://cloud.tencent.com/document/product/1207/95473)接口返回值中的ContainerId获取。
    #[builder(into)]
    pub container_ids: Vec<String>,
}

/// `RemoveDockerContainersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RemoveDockerContainersResponse {
    /// Docker活动ID。
    pub docker_activity_id: Option<String>,
}

/// `RenameDockerContainerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95470>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RenameDockerContainerRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 容器ID。可通过[DescribeDockerContainers](https://cloud.tencent.com/document/product/1207/95473)接口返回值中的ContainerId获取。
    #[builder(into)]
    pub container_id: String,
    /// 容器新的名称。
    #[builder(into)]
    pub container_name: String,
}

/// `RenameDockerContainerResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95470>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RenameDockerContainerResponse {
    /// Docker活动ID。
    pub docker_activity_id: Option<String>,
}

/// `RerunDockerContainerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95469>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RerunDockerContainerRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 重新创建的容器配置。
    #[builder(into)]
    pub container_configuration: DockerContainerConfiguration,
    /// 容器ID。可通过[DescribeDockerContainers](https://cloud.tencent.com/document/product/1207/95473)接口返回值中的ContainerId获取。
    #[builder(into)]
    pub container_id: String,
}

/// `RerunDockerContainerResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95469>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RerunDockerContainerResponse {
    /// Docker活动ID。
    pub docker_activity_id: Option<String>,
}

/// `RestartDockerContainersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95468>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RestartDockerContainersRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 容器ID列表。可通过[DescribeDockerContainers](https://cloud.tencent.com/document/product/1207/95473)接口返回值中的ContainerId获取。
    #[builder(into)]
    pub container_ids: Vec<String>,
}

/// `RestartDockerContainersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95468>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RestartDockerContainersResponse {
    /// Docker活动ID。
    pub docker_activity_id: Option<String>,
}

/// `RunDockerContainersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95467>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RunDockerContainersRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 要创建的容器列表。
    #[builder(into)]
    pub containers: Vec<DockerContainerConfiguration>,
}

/// `RunDockerContainersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95467>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RunDockerContainersResponse {
    /// Docker活动ID列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub docker_activity_set: Vec<String>,
}

/// `StartDockerContainersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95466>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StartDockerContainersRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 容器ID列表。可通过[DescribeDockerContainers](https://cloud.tencent.com/document/product/1207/95473)接口返回值中的ContainerId获取。
    #[builder(into)]
    pub container_ids: Vec<String>,
}

/// `StartDockerContainersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95466>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StartDockerContainersResponse {
    /// Docker活动ID。
    pub docker_activity_id: Option<String>,
}

/// `StopDockerContainersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95465>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StopDockerContainersRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 容器ID列表。可通过[DescribeDockerContainers](https://cloud.tencent.com/document/product/1207/95473)接口返回值中的ContainerId获取。
    #[builder(into)]
    pub container_ids: Vec<String>,
}

/// `StopDockerContainersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/95465>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StopDockerContainersResponse {
    /// Docker活动ID。
    pub docker_activity_id: Option<String>,
}
