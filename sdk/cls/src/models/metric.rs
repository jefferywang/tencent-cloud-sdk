//! 指标查询与预聚合任务相关接口的请求与响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::Filter;
use super::metric_types::{MetricLabel, RecordingRuleTaskInfo, RecordingRuleYamlTaskInfo};

/// `QueryMetric` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/98729>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct QueryMetricRequest {
    /// 查询语句，使用 PromQL 语法。
    #[builder(into)]
    pub query: String,
    /// 指标主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 查询时间，秒级 Unix 时间戳。为空时代表当前时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time: Option<i64>,
}

/// `QueryMetric` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/98729>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QueryMetricResponse {
    /// 指标查询结果类型。`scalar`：标量值；`string`：字符串值；`vector`：瞬时向量；`matrix`：区间向量。
    pub result_type: Option<String>,
    /// 指标查询结果，JSON 字符串。
    pub result: Option<String>,
}

/// `QueryRangeMetric` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/98728>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct QueryRangeMetricRequest {
    /// 指标主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 查询语句，使用 PromQL 语法。
    #[builder(into)]
    pub query: String,
    /// 查询起始时间，秒级 Unix 时间戳。
    pub start: i64,
    /// 查询结束时间，秒级 Unix 时间戳。
    pub end: i64,
    /// 查询时间间隔，单位秒。
    pub step: u64,
}

/// `QueryRangeMetric` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/98728>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QueryRangeMetricResponse {
    /// 指标查询结果类型。`scalar`：标量值；`string`：字符串值；`vector`：瞬时向量；`matrix`：区间向量。
    pub result_type: Option<String>,
    /// 指标查询结果，JSON 字符串。
    pub result: Option<String>,
}

/// `CreateRecordingRuleTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131371>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRecordingRuleTaskRequest {
    /// 源指标主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 目标指标主题 ID，可与 `topic_id` 相同。
    #[builder(into)]
    pub dst_topic_id: String,
    /// 预聚合任务名称。仅支持字母、数字及下划线，不允许下划线开头，小于 256 个字符。
    #[builder(into)]
    pub name: String,
    /// 任务状态。`1`：开启；`2`：关闭。
    pub enable_flag: u64,
    /// 任务执行开始时间，Unix 时间戳，单位：ms。
    pub process_start_time: i64,
    /// 调度周期，单位：分钟，支持范围 `(0, 1440]`。
    pub process_period: u64,
    /// 执行延迟，单位：秒。建议设置为 30 秒，避免指标上报延迟导致预聚合任务计算结果不精确。
    pub process_delay: u64,
    /// 执行语句（PromQL）。
    #[builder(into)]
    pub recording_rule_content: String,
    /// 指标名称。
    #[builder(into)]
    pub metric_name: String,
    /// 指标自定义维度。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_metric_labels: Option<Vec<MetricLabel>>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
}

/// `CreateRecordingRuleTask` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131371>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRecordingRuleTaskResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `CreateRecordingRuleYamlTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131370>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRecordingRuleYamlTaskRequest {
    /// 源指标主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 目标指标主题 ID，可与 `topic_id` 相同。
    #[builder(into)]
    pub dst_topic_id: String,
    /// 任务状态。`1`：开启；`2`：关闭。
    pub enable_flag: u64,
    /// 任务执行开始时间，Unix 时间戳，单位：ms。
    pub process_start_time: i64,
    /// 调度周期，单位：分钟，支持范围 `(0, 1440]`。
    ///
    /// 也可在 YAML 中使用 `interval: duration` 为每个 group 单独设置执行间隔。
    pub process_period: u64,
    /// 执行延迟，单位：秒。建议设置为 30 秒，避免指标上报延迟导致预聚合任务计算结果不精确。
    pub process_delay: u64,
    /// YAML 配置名称。
    #[builder(into)]
    pub yaml_config_name: String,
    /// YAML 配置内容，兼容 Prometheus Recording Rules 配置文件。请注意字符串中的换行与缩进。
    #[builder(into)]
    pub yaml_content: String,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
}

/// `CreateRecordingRuleYamlTask` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131370>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRecordingRuleYamlTaskResponse {
    /// YAML 配置 ID，可以关联多个子任务。
    pub yaml_id: Option<String>,
}

/// `DeleteRecordingRuleTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131369>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRecordingRuleTaskRequest {
    /// 任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 源指标主题 ID。
    #[builder(into)]
    pub topic_id: String,
}

/// `DeleteRecordingRuleYamlTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131368>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRecordingRuleYamlTaskRequest {
    /// 任务 ID。
    #[builder(into)]
    pub yaml_id: String,
    /// 源指标主题 ID。
    #[builder(into)]
    pub topic_id: String,
}

/// `DescribeRecordingRuleTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131367>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordingRuleTaskRequest {
    /// 源指标主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 分页的偏移量，默认值为 `0`。
    pub offset: u64,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    pub limit: u64,
    /// 过滤条件，均为模糊匹配。
    ///
    /// - `yamlId`：按照关联 YAML 配置 ID 过滤
    /// - `taskName`：按照任务名称过滤
    /// - `taskId`：按照任务 ID 过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeRecordingRuleTask` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131367>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordingRuleTaskResponse {
    /// RecordingRule 任务列表信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub recording_rule_task_infos: Vec<RecordingRuleTaskInfo>,
    /// 任务总条数。
    pub total_count: Option<u64>,
}

/// `DescribeRecordingRuleYamlTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131366>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordingRuleYamlTaskRequest {
    /// 源指标主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 分页的偏移量，默认值为 `0`。
    pub offset: u64,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    pub limit: u64,
    /// 过滤条件，均为模糊匹配。
    ///
    /// - `yamlConfigName`：按照配置文件名称过滤
    /// - `yamlId`：按照 YAML ID 过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeRecordingRuleYamlTask` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131366>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordingRuleYamlTaskResponse {
    /// RecordingRule YAML 任务列表信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub recording_rule_yaml_task_infos: Vec<RecordingRuleYamlTaskInfo>,
    /// 任务总条数。
    pub total_count: Option<u64>,
}

/// `ModifyRecordingRuleTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131365>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordingRuleTaskRequest {
    /// 任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 源指标主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 目标指标主题 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_topic_id: Option<String>,
    /// 任务名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 任务启动状态。`1`：开启；`2`：关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_flag: Option<u64>,
    /// 调度开始时间，Unix 时间戳，单位：ms。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_start_time: Option<i64>,
    /// 调度周期，单位：分钟，支持范围 `(0, 1440]`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_period: Option<u64>,
    /// 执行延迟，单位：秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_delay: Option<u64>,
    /// 指标名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metric_name: Option<String>,
    /// 执行语句（PromQL）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub recording_rule_content: Option<String>,
    /// 自定义指标名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_metric_labels: Option<Vec<MetricLabel>>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
}

/// `ModifyRecordingRuleTask` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131365>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRecordingRuleTaskResponse {
    /// 预聚合任务 ID。
    pub task_id: Option<String>,
}

/// `ModifyRecordingRuleYamlTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/131364>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordingRuleYamlTaskRequest {
    /// YAML 配置 ID。
    #[serde(rename = "YamlID")]
    #[builder(into)]
    pub yaml_id: String,
    /// 源指标主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 目标指标主题 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_topic_id: Option<String>,
    /// 任务状态。`1`：开启；`2`：关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_flag: Option<u64>,
    /// 调度开始时间，Unix 时间戳，单位：ms。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_start_time: Option<i64>,
    /// 调度周期，单位：分钟，支持范围 `(0, 1440]`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_period: Option<u64>,
    /// 执行延迟，单位：秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_delay: Option<u64>,
    /// YAML 配置名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub yaml_config_name: Option<String>,
    /// YAML 配置内容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub yaml_content: Option<String>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
}
