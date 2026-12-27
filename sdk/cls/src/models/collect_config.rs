//! 日志采集配置相关接口的请求与响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::collect_types::{
    CollectInfo, ConfigExtraInfo, ConfigInfo, ContainerFileInfo, ContainerStdoutInfo,
    ExcludePathInfo, HostFileInfo, MachineGroupInfo,
};
use super::common::ExtractRuleInfo;
use super::common::Filter;

/// `CreateConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58620>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateConfigRequest {
    /// 采集配置名称。不得包含特殊字符 `/`，最长 255 字符，超过截断。
    #[builder(into)]
    pub name: String,
    /// 采集配置所属日志主题 ID，即 `TopicId`。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub output: String,
    /// 日志采集路径，包含文件名，支持多个路径，多个路径之间英文逗号分隔。文件采集情况下必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub path: Option<String>,
    /// 采集的日志类型，默认为 `minimalist_log`。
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
    /// - `journal_log`：journal 日志采集
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_type: Option<String>,
    /// 提取规则，如果设置了该参数，则必须设置 `log_type`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extract_rule: Option<ExtractRuleInfo>,
    /// 采集黑名单路径列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclude_paths: Option<Vec<ExcludePathInfo>>,
    /// 用户自定义采集规则，JSON 格式序列化的字符串。当 `log_type` 为 `user_define_log` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_define_rule: Option<String>,
    /// 高级采集配置，JSON 字符串。控制台默认占位值：`{"ClsAgentDefault":0}`。
    ///
    /// - `ClsAgentFileTimeout`：超时属性，大于等于 0 的整数，`0` 为不超时
    /// - `ClsAgentMaxDepth`：最大目录深度，大于等于 0 的整数
    /// - `ClsAgentParseFailMerge`：合并解析失败日志，`true` 或 `false`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub advanced_config: Option<String>,
    /// 日志输入类型。Windows 场景必填且仅支持 `file` 和 `windows_event` 类型。
    ///
    /// - `file`：文件类型采集
    /// - `windows_event`：Windows 事件采集
    /// - `syslog`：系统日志采集
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub input_type: Option<String>,
}

/// `CreateConfig` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58620>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateConfigResponse {
    /// 采集配置 ID。
    pub config_id: Option<String>,
}

/// `DeleteConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58619>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteConfigRequest {
    /// 采集配置 ID。通过 `DescribeConfigs` 获取。
    #[builder(into)]
    pub config_id: String,
}

/// `ModifyConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58614>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyConfigRequest {
    /// 采集规则配置 ID。通过 `DescribeConfigs` 获取。
    #[builder(into)]
    pub config_id: String,
    /// 采集规则配置名称。不能包含特殊字符 `｜`，长度不能超过 255 字符，超过会被截断。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 日志采集路径，包含文件名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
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
    /// - `journal_log`：journal 日志采集
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_type: Option<String>,
    /// 提取规则，如果设置了该参数，则必须设置 `log_type`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extract_rule: Option<ExtractRuleInfo>,
    /// 采集黑名单路径列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclude_paths: Option<Vec<ExcludePathInfo>>,
    /// 采集配置关联的日志主题 ID，即 `TopicId`。通过 `DescribeTopics` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub output: Option<String>,
    /// 用户自定义解析字符串，JSON 格式序列化的字符串。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_define_rule: Option<String>,
    /// 高级采集配置，JSON 字符串。
    ///
    /// - `ClsAgentFileTimeout`：超时属性，大于等于 0 的整数，`0` 为不超时
    /// - `ClsAgentMaxDepth`：最大目录深度，大于等于 0 的整数
    /// - `ClsAgentParseFailMerge`：合并解析失败日志，`true` 或 `false`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub advanced_config: Option<String>,
    /// 日志输入类型。Windows 场景必填且仅支持 `file` 和 `windows_event` 类型。
    ///
    /// - `file`：文件类型采集
    /// - `windows_event`：Windows 事件采集
    /// - `syslog`：系统日志采集
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub input_type: Option<String>,
}

/// `DescribeConfigs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58616>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConfigsRequest {
    /// 过滤条件。每次请求的 `Filters` 上限为 10，`Filter.Values` 上限为 5。
    ///
    /// - `configName`：按采集配置名称进行模糊匹配过滤
    /// - `configId`：按采集配置 ID 过滤
    /// - `topicId`：按日志主题过滤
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

/// `DescribeConfigs` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58616>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConfigsResponse {
    /// 采集配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub configs: Vec<ConfigInfo>,
    /// 过滤到的总数目。
    pub total_count: Option<u64>,
}

/// `ApplyConfigToMachineGroup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58621>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ApplyConfigToMachineGroupRequest {
    /// 采集配置 ID。通过 `DescribeConfigs` 获取。
    #[builder(into)]
    pub config_id: String,
    /// 机器组 ID。通过 `DescribeMachineGroups` 获取。
    #[builder(into)]
    pub group_id: String,
}

/// `DeleteConfigFromMachineGroup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58618>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteConfigFromMachineGroupRequest {
    /// 机器组 ID。通过 `DescribeMachineGroups` 获取。
    #[builder(into)]
    pub group_id: String,
    /// 采集配置 ID。通过 `DescribeConfigs` 获取。
    #[builder(into)]
    pub config_id: String,
}

/// `DescribeConfigMachineGroups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58617>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConfigMachineGroupsRequest {
    /// 采集配置 ID。通过 `DescribeConfigs` 获取。
    #[builder(into)]
    pub config_id: String,
}

/// `DescribeConfigMachineGroups` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58617>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConfigMachineGroupsResponse {
    /// 采集规则配置绑定的机器组列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub machine_groups: Vec<MachineGroupInfo>,
}

/// `DescribeMachineGroupConfigs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58615>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMachineGroupConfigsRequest {
    /// 机器组 ID。通过 `DescribeMachineGroups` 获取。
    #[builder(into)]
    pub group_id: String,
}

/// `DescribeMachineGroupConfigs` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58615>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMachineGroupConfigsResponse {
    /// 采集规则配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub configs: Vec<ConfigInfo>,
}

/// `DeleteConfigExtra` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/71165>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteConfigExtraRequest {
    /// 特殊采集规则扩展配置 ID。通过 `DescribeConfigExtras` 获取。
    #[builder(into)]
    pub config_extra_id: String,
}

/// `DescribeConfigExtras` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/71164>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConfigExtrasRequest {
    /// 过滤条件。每次请求的 `Filters` 上限为 10，`Filter.Values` 上限为 5。
    ///
    /// - `name`：按特殊采集配置名称进行模糊匹配过滤
    /// - `configExtraId`：按特殊采集配置 ID 过滤
    /// - `topicId`：按日志主题过滤
    /// - `machineGroupId`：按机器组 ID 过滤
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

/// `DescribeConfigExtras` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/71164>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConfigExtrasResponse {
    /// 采集配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub configs: Vec<ConfigExtraInfo>,
    /// 过滤到的总数目。
    pub total_count: Option<u64>,
}

/// `CreateConfigExtra` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/71166>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateConfigExtraRequest {
    /// 采集配置规程名称。
    ///
    /// 最长 63 个字符，只能包含小写字符、数字及分隔符 `-`，且必须以小写字符开头，数字或小写字符结尾。
    #[builder(into)]
    pub name: String,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 日志源类型。
    ///
    /// - `container_stdout`：容器标准输出
    /// - `container_file`：容器文件路径
    /// - `host_file`：节点文件路径
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// 采集的日志类型，默认为 `minimalist_log`。
    ///
    /// - `json_log`：JSON-文件日志
    /// - `delimiter_log`：分隔符-文件日志
    /// - `minimalist_log`：单行全文-文件日志
    /// - `fullregex_log`：单行完全正则-文件日志
    /// - `multiline_log`：多行全文-文件日志
    /// - `multiline_fullregex_log`：多行完全正则-文件日志
    /// - `user_define_log`：组合解析（适用于多格式嵌套的日志）
    #[builder(into)]
    pub log_type: String,
    /// 采集配置标记。目前只支持 `label_k8s`，用于标记自建 K8S 集群使用的采集配置。
    #[builder(into)]
    pub config_flag: String,
    /// 日志集 ID。通过 `DescribeLogsets` 获取。
    #[builder(into)]
    pub logset_id: String,
    /// 日志集名称。通过 `DescribeLogsets` 获取。
    #[builder(into)]
    pub logset_name: String,
    /// 日志主题名称。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_name: String,
    /// 自建 K8S 节点文件配置信息，包括文件路径、名称及元数据相关信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_file: Option<HostFileInfo>,
    /// 容器文件路径类型配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container_file: Option<ContainerFileInfo>,
    /// 自建 K8S 容器标准输出信息，包括容器、命名空间等。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container_stdout: Option<ContainerStdoutInfo>,
    /// 提取规则，如果设置了该参数，则必须设置 `log_type`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extract_rule: Option<ExtractRuleInfo>,
    /// 采集黑名单路径列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclude_paths: Option<Vec<ExcludePathInfo>>,
    /// 组合解析采集规则，用于复杂场景下的日志采集。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_define_rule: Option<String>,
    /// 绑定的机器组 ID。与 `group_ids` 选择其一即可，不可同时为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_id: Option<String>,
    /// 绑定的机器组 ID 列表。与 `group_id` 选择其一即可，不可同时为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_ids: Option<Vec<String>>,
    /// 采集相关配置信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub collect_infos: Option<Vec<CollectInfo>>,
    /// 高级采集配置，JSON 字符串。
    ///
    /// - `ClsAgentFileTimeout`：超时属性，大于等于 0 的整数，`0` 为不超时
    /// - `ClsAgentMaxDepth`：最大目录深度，大于等于 0 的整数
    /// - `ClsAgentParseFailMerge`：合并解析失败日志，`true` 或 `false`
    /// - `ClsAgentDefault`：自定义默认值，无特殊含义，用于清空其他选项，建议取值 `0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub advanced_config: Option<String>,
}

/// `CreateConfigExtra` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/71166>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateConfigExtraResponse {
    /// 采集配置扩展信息 ID。
    pub config_extra_id: Option<String>,
}

/// `ModifyConfigExtra` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/71163>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyConfigExtraRequest {
    /// 采集配置扩展信息 ID。通过 `DescribeConfigExtras` 获取。
    #[builder(into)]
    pub config_extra_id: String,
    /// 采集配置规程名称。
    ///
    /// 最长 63 个字符，只能包含小写字符、数字及分隔符 `-`，且必须以小写字符开头，数字或小写字符结尾。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// 自建 K8S 节点文件配置信息，包括文件路径、名称及元数据相关信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_file: Option<HostFileInfo>,
    /// 容器文件路径类型配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container_file: Option<ContainerFileInfo>,
    /// 自建 K8S 容器标准输出信息，包括容器、命名空间等。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container_stdout: Option<ContainerStdoutInfo>,
    /// 采集的日志类型，默认为 `minimalist_log`。
    ///
    /// - `json_log`：JSON-文件日志
    /// - `delimiter_log`：分隔符-文件日志
    /// - `minimalist_log`：单行全文-文件日志
    /// - `fullregex_log`：单行完全正则-文件日志
    /// - `multiline_log`：多行全文-文件日志
    /// - `multiline_fullregex_log`：多行完全正则-文件日志
    /// - `user_define_log`：组合解析（适用于多格式嵌套的日志）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_type: Option<String>,
    /// 提取规则，如果设置了该参数，则必须设置 `log_type`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extract_rule: Option<ExtractRuleInfo>,
    /// 采集黑名单路径列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclude_paths: Option<Vec<ExcludePathInfo>>,
    /// 组合解析采集规则，用于复杂场景下的日志采集。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_define_rule: Option<String>,
    /// 容器场景，日志采集输入类型。
    ///
    /// - `container_stdout`：标准输出
    /// - `container_file`：容器文件
    /// - `host_file`：主机节点文件
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 机器组 ID。通过 `DescribeMachineGroups` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_id: Option<String>,
    /// 自建采集配置标记，如 `label_k8s`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub config_flag: Option<String>,
    /// 日志集 ID。通过 `DescribeLogsets` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_id: Option<String>,
    /// 日志集名称。通过 `DescribeLogsets` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_name: Option<String>,
    /// 日志主题名称。通过 `DescribeTopics` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_name: Option<String>,
    /// 高级采集配置，JSON 字符串。
    ///
    /// - `ClsAgentFileTimeout`：超时属性，大于等于 0 的整数，`0` 为不超时
    /// - `ClsAgentMaxDepth`：最大目录深度，大于等于 0 的整数
    /// - `ClsAgentParseFailMerge`：合并解析失败日志，`true` 或 `false`
    /// - `ClsAgentDefault`：自定义默认值，无特殊含义，用于清空其他选项，建议取值 `0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub advanced_config: Option<String>,
}
