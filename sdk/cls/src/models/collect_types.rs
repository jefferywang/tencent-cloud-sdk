//! 机器组与日志采集配置相关的数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::{ExtractRuleInfo, MetaTagInfo, Tag};

/// 高级过滤规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdvanceFilterRuleInfo {
    /// 过滤字段。
    #[builder(into)]
    pub key: String,
    /// 过滤规则，`0`：等于，`1`：字段存在，`2`：字段不存在。
    pub rule: u64,
    /// 过滤值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<String>,
}

/// 机器组类型描述
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MachineGroupTypeInfo {
    /// 机器组类型。
    ///
    /// - `ip`：`values` 中存的是采集机器的 IP 地址
    /// - `label`：`values` 中存储的是机器的标签
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// 机器描述列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 机器组信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MachineGroupInfo {
    /// 机器组 ID。
    pub group_id: Option<String>,
    /// 机器组名称。
    pub group_name: Option<String>,
    /// 机器组类型。
    pub machine_group_type: Option<MachineGroupTypeInfo>,
    /// 创建时间，格式：`yyyy-MM-dd HH:mm:ss`。
    pub create_time: Option<String>,
    /// 机器组绑定的标签列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 是否开启机器组自动更新，如 `"true"`。
    pub auto_update: Option<String>,
    /// 升级开始时间，格式：`HH:mm:ss`。
    pub update_start_time: Option<String>,
    /// 升级结束时间，格式：`HH:mm:ss`。
    pub update_end_time: Option<String>,
    /// 是否开启服务日志，用于记录因 LogListener 服务自身产生的日志。
    ///
    /// 开启后会创建内部日志集 `cls_service_logging` 和日志主题 `loglistener_status`、
    /// `loglistener_alarm`、`loglistener_business`，不产生计费。
    pub service_logging: Option<bool>,
    /// 机器组中机器离线定期清理时间，单位天，默认设置 30 天。
    pub delay_cleanup_time: Option<i64>,
    /// 机器组元数据信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub meta_tags: Vec<MetaTagInfo>,
    /// 操作系统类型，`0`：Linux，`1`：Windows。
    #[serde(rename = "OSType")]
    pub os_type: Option<u64>,
}

/// 机器状态信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MachineInfo {
    /// 机器的 IP。
    pub ip: Option<String>,
    /// 机器实例 ID。
    #[serde(rename = "InstanceID")]
    pub instance_id: Option<String>,
    /// 机器状态，`0`：异常，`1`：正常。
    pub status: Option<i64>,
    /// 机器离线时间，空为正常，异常返回具体时间。格式：`YYYY-MM-DD HH:mm:ss`。
    pub offline_time: Option<String>,
    /// 机器是否开启自动升级。`0`：关闭，`1`：开启。
    pub auto_update: Option<i64>,
    /// 机器当前版本号。
    pub version: Option<String>,
    /// 机器升级功能状态。`0`：升级成功，`1`：升级中，`-1`：升级失败。
    pub update_status: Option<i64>,
    /// 机器升级结果标识。`0`：成功，`1200`：升级成功，其他值表示异常。
    pub err_code: Option<i64>,
    /// 机器升级结果信息。`ok`：成功，`update success`：升级成功，其他值为失败原因。
    pub err_msg: Option<String>,
}

/// 采集日志配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogConfigInfo {
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 采集日志路径列表。
    pub path: Option<String>,
    /// 日志类型。
    pub log_type: Option<String>,
    /// 提取规则。
    pub extract_rule: Option<ExtractRuleInfo>,
    /// 日志格式化格式。
    pub log_format: Option<String>,
    /// 黑名单 path 列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub exclude_paths: Vec<ExcludePathInfo>,
    /// 用户自定义解析字符串。
    pub user_define_rule: Option<String>,
    /// 采集配置 ID。
    pub config_id: Option<String>,
    /// 使用了元数据的机器组 ID 列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_ids: Vec<String>,
}

/// 服务日志 topic 信息
///
/// 官方文档未列出该结构的字段。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ServiceLogConfigInfo {}

/// 黑名单 path 信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExcludePathInfo {
    /// 类型，选填 `File` 或 `Path`。
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// `type` 对应的具体内容。
    #[builder(into)]
    pub value: String,
}

/// 采集规则配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConfigInfo {
    /// 采集规则配置 ID。
    pub config_id: Option<String>,
    /// 采集规则配置名称。
    pub name: Option<String>,
    /// 日志格式化方式。
    pub log_format: Option<String>,
    /// 日志采集路径。
    pub path: Option<String>,
    /// 采集的日志类型。
    ///
    /// - `json_log`：JSON-文件日志
    /// - `delimiter_log`：分隔符-文件日志
    /// - `minimalist_log`：单行全文-文件日志
    /// - `fullregex_log`：单行完全正则-文件日志
    /// - `multiline_log`：多行全文-文件日志
    /// - `multiline_fullregex_log`：多行完全正则-文件日志
    /// - `user_define_log`：组合解析（适用于多格式嵌套的日志）
    /// - `service_syslog`：syslog 采集
    /// - `windows_event_log`：Windows 事件日志
    pub log_type: Option<String>,
    /// 提取规则。
    pub extract_rule: Option<ExtractRuleInfo>,
    /// 采集黑名单路径列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub exclude_paths: Vec<ExcludePathInfo>,
    /// 采集配置所属日志主题 ID，即 `TopicId`。
    pub output: Option<String>,
    /// 更新时间，格式：`yyyy-MM-dd HH:mm:ss`。
    pub update_time: Option<String>,
    /// 创建时间，格式：`yyyy-MM-dd HH:mm:ss`。
    pub create_time: Option<String>,
    /// 用户自定义解析字符串。
    pub user_define_rule: Option<String>,
    /// 高级采集配置，JSON 字符串。控制台默认占位值：`{"ClsAgentDefault":0}`。
    ///
    /// - `ClsAgentFileTimeout`：超时属性，大于等于 0 的整数，`0` 为不超时
    /// - `ClsAgentMaxDepth`：最大目录深度，大于等于 0 的整数
    /// - `ClsAgentParseFailMerge`：合并解析失败日志，`true` 或 `false`
    pub advanced_config: Option<String>,
    /// 日志输入类型。
    ///
    /// - `file`：文件类型采集
    /// - `windows_event`：Windows 事件采集
    /// - `syslog`：系统日志采集
    pub input_type: Option<String>,
}

/// 特殊采集规则配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConfigExtraInfo {
    /// 采集规则扩展配置 ID。
    pub config_extra_id: Option<String>,
    /// 采集规则名称。
    pub name: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 自建 K8S 集群日志采集类型。
    ///
    /// - `container_stdout`：标准输出
    /// - `container_file`：标准文件
    /// - `host_file`：节点文件
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    /// 节点文件配置信息。
    pub host_file: Option<HostFileInfo>,
    /// 容器文件路径信息。
    pub container_file: Option<ContainerFileInfo>,
    /// 容器标准输出信息。
    pub container_stdout: Option<ContainerStdoutInfo>,
    /// 日志格式化方式。
    pub log_format: Option<String>,
    /// 采集的日志类型，默认为 `minimalist_log`。
    ///
    /// - `json_log`：JSON 格式日志
    /// - `delimiter_log`：分隔符格式日志
    /// - `minimalist_log`：极简日志
    /// - `multiline_log`：多行日志
    /// - `fullregex_log`：完整正则
    pub log_type: Option<String>,
    /// 提取规则。
    pub extract_rule: Option<ExtractRuleInfo>,
    /// 采集黑名单路径列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub exclude_paths: Vec<ExcludePathInfo>,
    /// 更新时间，格式：`yyyy-MM-dd HH:mm:ss`。
    pub update_time: Option<String>,
    /// 创建时间，格式：`yyyy-MM-dd HH:mm:ss`。
    pub create_time: Option<String>,
    /// 用户自定义解析字符串。
    pub user_define_rule: Option<String>,
    /// 机器组 ID。
    pub group_id: Option<String>,
    /// 自建采集配置标记，如 `label_k8s`。
    pub config_flag: Option<String>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 日志集名称。
    pub logset_name: Option<String>,
    /// 日志主题名称。
    pub topic_name: Option<String>,
    /// 采集相关配置信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub collect_infos: Vec<CollectInfo>,
    /// 高级采集配置，JSON 字符串。
    ///
    /// - `ClsAgentFileTimeout`：超时属性，大于等于 0 的整数，`0` 为不超时
    /// - `ClsAgentMaxDepth`：最大目录深度，大于等于 0 的整数
    /// - `ClsAgentParseFailMerge`：合并解析失败日志，`true` 或 `false`
    pub advanced_config: Option<String>,
}

/// 自建 K8S 节点文件配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostFileInfo {
    /// 日志文件夹。
    #[builder(into)]
    pub log_path: String,
    /// 日志文件名，如 `**.log`。
    #[builder(into)]
    pub file_pattern: String,
    /// metadata 信息，如 `key1=value1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_labels: Option<Vec<String>>,
}

/// 自建 K8S 容器文件路径信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContainerFileInfo {
    /// 命名空间，可以多个，用分隔号分割，例如 `A,B`。
    #[builder(into)]
    pub namespace: String,
    /// 容器名称。
    #[builder(into)]
    pub container: String,
    /// 日志文件夹。
    #[builder(into)]
    pub log_path: String,
    /// 日志名称，如 `*.log`。
    #[builder(into)]
    pub file_pattern: String,
    /// 日志文件信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_paths: Option<Vec<FilePathInfo>>,
    /// Pod 标签信息，如 `key1=value1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub include_labels: Option<Vec<String>>,
    /// 工作负载信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub work_load: Option<ContainerWorkLoadInfo>,
    /// 需要排除的命名空间，可以多个，用分隔号分割，例如 `A,B`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclude_namespace: Option<String>,
    /// 需要排除的 Pod 标签信息，如 `key1=value1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclude_labels: Option<Vec<String>>,
    /// metadata 信息，如 `key1=value1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_labels: Option<Vec<String>>,
}

/// 自建 K8S 容器标准输出信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContainerStdoutInfo {
    /// 是否所有容器。
    pub all_containers: bool,
    /// 为空表示所有的容器，不为空采集指定的容器。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container: Option<String>,
    /// 命名空间，可以多个，用分隔号分割，例如 `A,B`；为空或者没有这个字段，表示所有命名空间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub namespace: Option<String>,
    /// Pod 标签信息，如 `key1=value1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub include_labels: Option<Vec<String>>,
    /// 工作负载信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub work_loads: Option<Vec<ContainerWorkLoadInfo>>,
    /// 需要排除的命名空间，可以多个，用分隔号分割，例如 `A,B`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclude_namespace: Option<String>,
    /// 需要排除的 Pod 标签信息，如 `key1=value1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclude_labels: Option<Vec<String>>,
    /// metadata 信息，如 `key1=value1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_labels: Option<Vec<String>>,
}

/// 自建 K8S 工作负载信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContainerWorkLoadInfo {
    /// 工作负载的类型，支持 `deployment`、`statefulset`、`daemonset`、`job`、`cronjob`。
    #[builder(into)]
    pub kind: String,
    /// 工作负载的名称。
    #[builder(into)]
    pub name: String,
    /// 容器名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container: Option<String>,
    /// 命名空间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub namespace: Option<String>,
}

/// 文件路径信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FilePathInfo {
    /// 文件路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub path: Option<String>,
    /// 文件名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file: Option<String>,
}

/// 采集配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CollectInfo {
    /// 采集类型。`0`：元数据配置，`1`：指定 Pod Label。
    #[serde(rename = "Type")]
    pub r#type: u64,
    /// 指定采集类型的采集配置信息。
    ///
    /// - `type` 为 `0` 时不允许为空
    /// - `type` 为 `1` 时，为空表示选择所有 Pod Label，否则为指定的 Pod Label
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub collect_configs: Option<Vec<CollectConfig>>,
}

/// 采集配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CollectConfig {
    /// 指定采集类型的采集配置名称信息。
    ///
    /// - `CollectInfo` 的 `type` 为 `0`：元数据名称，目前支持 `container_id`、`container_name`、`image_name`、
    ///   `namespace`、`pod_uid`、`pod_name`、`pod_ip`
    /// - `CollectInfo` 的 `type` 为 `1`：指定的 Pod Label 名称
    #[builder(into)]
    pub name: String,
}
