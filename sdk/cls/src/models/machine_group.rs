//! 机器组与 Agent 采集相关接口的请求与响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::collect_types::{
    LogConfigInfo, MachineGroupInfo, MachineGroupTypeInfo, MachineInfo, ServiceLogConfigInfo,
};
use super::common::MetaTagInfo;
use super::common::{Filter, Tag};

/// `CreateMachineGroup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56440>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateMachineGroupRequest {
    /// 机器组名字。最大支持 255 个字符，不能为空字符串，不能包含字符 `/`。
    #[builder(into)]
    pub group_name: String,
    /// 创建机器组类型。
    ///
    /// - `Type` 为 `ip`：`Values` 中为 IP 字符串列表
    /// - `Type` 为 `label`：`Values` 中为标签字符串列表
    pub machine_group_type: MachineGroupTypeInfo,
    /// 标签描述列表，通过指定该参数可以同时绑定标签到相应的机器组。
    ///
    /// 最大支持 10 个标签键值对，同一个资源只能绑定到同一个标签键下。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 是否开启机器组自动更新，默认 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_update: Option<bool>,
    /// 升级开始时间，建议业务低峰期升级 LogListener。时间格式：`HH:mm:ss`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub update_start_time: Option<String>,
    /// 升级结束时间，建议业务低峰期升级 LogListener。时间格式：`HH:mm:ss`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub update_end_time: Option<String>,
    /// 是否开启服务日志，用于记录因 LogListener 服务自身产生的日志，默认 `false`。
    ///
    /// 开启后会创建内部日志集 `cls_service_logging` 和日志主题 `loglistener_status`、
    /// `loglistener_alarm`、`loglistener_business`，不产生计费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_logging: Option<bool>,
    /// 机器组中机器离线清理时间，单位：天。大于 0 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delay_cleanup_time: Option<i64>,
    /// 机器组元数据信息列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub meta_tags: Option<Vec<MetaTagInfo>>,
    /// 系统类型。`0`：Linux（默认值），`1`：Windows。
    #[serde(rename = "OSType", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub os_type: Option<u64>,
}

/// `CreateMachineGroup` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56440>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateMachineGroupResponse {
    /// 机器组 ID。
    pub group_id: Option<String>,
}

/// `DeleteMachineGroup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56439>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteMachineGroupRequest {
    /// 机器组 ID。通过 `DescribeMachineGroups` 获取。
    #[builder(into)]
    pub group_id: String,
}

/// `ModifyMachineGroup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56436>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMachineGroupRequest {
    /// 机器组 ID。通过 `DescribeMachineGroups` 获取。
    #[builder(into)]
    pub group_id: String,
    /// 机器组名称。不能为空字符串，不能包含字符 `/`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_name: Option<String>,
    /// 机器组类型。
    ///
    /// - `Type` 为 `ip`：`Values` 中为 IP 字符串列表
    /// - `Type` 为 `label`：`Values` 中为标签字符串列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub machine_group_type: Option<MachineGroupTypeInfo>,
    /// 标签列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 是否开启机器组自动更新。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_update: Option<bool>,
    /// 升级开始时间，建议业务低峰期升级 LogListener。时间格式：`HH:mm:ss`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub update_start_time: Option<String>,
    /// 升级结束时间，建议业务低峰期升级 LogListener。时间格式：`HH:mm:ss`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub update_end_time: Option<String>,
    /// 是否开启服务日志，用于记录因 LogListener 服务自身产生的日志。
    ///
    /// 开启后会创建内部日志集 `cls_service_logging` 和日志主题 `loglistener_status`、
    /// `loglistener_alarm`、`loglistener_business`，不产生计费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_logging: Option<bool>,
    /// 机器组中机器定期离线清理时间，单位：天。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delay_cleanup_time: Option<i64>,
    /// 机器组元数据信息列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub meta_tags: Option<Vec<MetaTagInfo>>,
}

/// `DescribeMachineGroups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56438>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMachineGroupsRequest {
    /// 过滤条件。每次请求的 `Filters` 上限为 10，`Filter.Values` 上限为 5。
    ///
    /// - `machineGroupName`：按机器组名称过滤
    /// - `machineGroupId`：按机器组 ID 过滤
    /// - `osType`：按操作系统类型过滤，`0`：Linux，`1`：Windows
    /// - `tagKey`：按标签键过滤
    /// - `tag:tagKey`：按标签键值对过滤，`tagKey` 使用具体的标签键进行替换
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页的限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeMachineGroups` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56438>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMachineGroupsResponse {
    /// 机器组信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub machine_groups: Vec<MachineGroupInfo>,
    /// 分页的总数目。
    pub total_count: Option<u64>,
}

/// `DescribeMachines` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56437>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMachinesRequest {
    /// 查询的机器组 ID。通过 `DescribeMachineGroups` 获取。
    #[builder(into)]
    pub group_id: String,
    /// 过滤条件。每次请求的 `Filters` 上限为 10，`Filter.Values` 上限为 100。
    ///
    /// - `ip`：按 IP 过滤
    /// - `instance`：按实例 ID 过滤
    /// - `version`：按 LogListener 版本过滤
    /// - `status`：按机器状态过滤，`0`：离线，`1`：正常
    /// - `offlineTime`：按机器离线时间过滤，`0`：无离线时间，`12`：12 小时内，`24`：一天内，
    ///   `48`：两天内，`99`：两天前
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，最大支持 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeMachines` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56437>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMachinesResponse {
    /// 机器状态信息组。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub machines: Vec<MachineInfo>,
    /// 机器组是否开启自动升级功能。`0`：未开启，`1`：已开启。
    pub auto_update: Option<i64>,
    /// 机器组自动升级功能预设开始时间。
    pub update_start_time: Option<String>,
    /// 机器组自动升级功能预设结束时间。
    pub update_end_time: Option<String>,
    /// 当前用户可用最新的 LogListener 版本。
    pub latest_agent_version: Option<String>,
    /// 是否开启服务日志。
    pub service_logging: Option<bool>,
    /// 总数目。
    pub total_count: Option<u64>,
}

/// `AddMachineGroupInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/82425>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AddMachineGroupInfoRequest {
    /// 机器组 ID。通过 `DescribeMachineGroups` 获取。
    #[builder(into)]
    pub group_id: String,
    /// 机器组类型。目前 `Type` 支持 `ip` 和 `label`。
    pub machine_group_type: MachineGroupTypeInfo,
}

/// `DeleteMachineGroupInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/82424>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteMachineGroupInfoRequest {
    /// 机器组 ID。通过 `DescribeMachineGroups` 获取。
    #[builder(into)]
    pub group_id: String,
    /// 机器组类型。目前 `Type` 支持 `ip` 和 `label`。
    pub machine_group_type: MachineGroupTypeInfo,
}

/// `DescribeAgentConfigs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134205>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAgentConfigsRequest {
    /// Agent 的版本号。
    #[builder(into)]
    pub agent_version: String,
    /// Agent 的 IP 地址。
    #[builder(into)]
    pub agent_ip: String,
    /// 机器组标签列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub labels: Option<Vec<String>>,
    /// Agent 的 instance id。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
}

/// `DescribeAgentConfigs` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134205>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAgentConfigsResponse {
    /// 采集配置。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub log_configs: Vec<LogConfigInfo>,
    /// 服务日志的配置信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub service_log_configs: Vec<ServiceLogConfigInfo>,
    /// 官方标注弃用。
    pub last_version: Option<String>,
    /// 官方标注弃用。
    pub need_update: Option<bool>,
    /// 官方标注弃用。
    #[serde(rename = "URL")]
    pub url: Option<String>,
    /// 官方标注弃用。
    pub file_md5: Option<String>,
}
