//! 数据加工与定时 SQL 分析相关接口的请求、响应与数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::common::Filter;
use super::metric_types::MetricLabel;

/// `CreateDataTransform` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/72184>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDataTransformRequest {
    /// 任务类型。`1`：指定主题；`2`：动态创建。
    pub func_type: u64,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub src_topic_id: String,
    /// 加工任务名称。不能为空字符串，不能包含字符 `|`，最长 128 个字符。
    #[builder(into)]
    pub name: String,
    /// 加工语句。当 `func_type` 为 `2` 时，必须使用 `log_auto_output`。
    #[builder(into)]
    pub etl_content: String,
    /// 加工类型。
    ///
    /// - `1`：使用源日志主题中的随机数据，进行加工预览
    /// - `2`：使用用户自定义测试数据，进行加工预览
    /// - `3`：创建真实加工任务
    pub task_type: u64,
    /// 加工任务目标 topic_id 以及别名。当 `func_type` 为 `1` 时必填，为 `2` 时无需填写。
    ///
    /// 别名不能为空字符串，不能包含字符 `|`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_resources: Option<Vec<DataTransformResouceInfo>>,
    /// 任务启动状态。`1`：开启（默认）；`2`：关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_flag: Option<u64>,
    /// 用于预览加工结果的测试数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub preview_log_statistics: Option<Vec<PreviewLogStatistic>>,
    /// 当 `func_type` 为 `2` 时，动态创建的日志集、日志主题的个数超出产品规格限制是否丢弃数据，默认为 `false`。
    ///
    /// - `false`：创建兜底日志集、日志主题并将日志写入兜底主题
    /// - `true`：丢弃日志数据
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_give_up_data: Option<bool>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
    /// 数据加工类型。`0`：标准加工任务；`1`：前置加工任务。
    ///
    /// 前置加工任务将采集的日志处理完成后，再写入日志主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_transform_type: Option<u64>,
    /// 保留失败日志状态。`1`：不保留（默认）；`2`：保留。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keep_failure_log: Option<u64>,
    /// 失败日志的字段名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub failure_log_key: Option<String>,
    /// 指定加工数据的开始时间，秒级时间戳。
    ///
    /// 日志主题生命周期内的任意时间范围，如果超出了生命周期，只处理生命周期内有数据的部分。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_from_timestamp: Option<i64>,
    /// 指定加工数据的结束时间，秒级时间戳。不可指定未来的时间，不填则表示持续执行。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_to_timestamp: Option<i64>,
    /// 数据加工任务 ID。通过 `DescribeDataTransformInfo` 获取。
    ///
    /// 对已经创建的并且使用了关联外部数据库能力的任务预览（`task_type` 为 `1` 或 `2`）时必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_id: Option<String>,
    /// 关联的数据源信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_transform_sql_data_sources: Option<Vec<DataTransformSqlDataSource>>,
    /// 设置的环境变量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub env_infos: Option<Vec<EnvInfo>>,
}

/// `CreateDataTransform` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/72184>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDataTransformResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `DeleteDataTransform` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/72183>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDataTransformRequest {
    /// 数据加工任务 ID。通过 `DescribeDataTransformInfo` 获取。
    #[builder(into)]
    pub task_id: String,
}

/// `ModifyDataTransform` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/72181>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDataTransformRequest {
    /// 数据加工任务 ID。通过 `DescribeDataTransformInfo` 获取。
    #[builder(into)]
    pub task_id: String,
    /// 加工任务名称。不能为空字符串，不能包含字符 `|`，最长 255 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 加工语句。当任务类型（FuncType）为 `2` 时，必须使用 `log_auto_output`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub etl_content: Option<String>,
    /// 任务启动状态。`1`：开启（默认）；`2`：关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_flag: Option<u64>,
    /// 加工任务目的 topic_id 以及别名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_resources: Option<Vec<DataTransformResouceInfo>>,
    /// 超限之后是否丢弃日志数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_give_up_data: Option<bool>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
    /// 保留失败日志状态。`1`：不保留；`2`：保留。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keep_failure_log: Option<u64>,
    /// 失败日志的字段名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub failure_log_key: Option<String>,
    /// 外部数据源信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_transform_sql_data_sources: Option<Vec<DataTransformSqlDataSource>>,
    /// 设置的环境变量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub env_infos: Option<Vec<EnvInfo>>,
}

/// `DescribeDataTransformInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/72182>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDataTransformInfoRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。
    ///
    /// - `taskName`：按照加工任务名称过滤
    /// - `taskId`：按照加工任务 ID 过滤
    /// - `topicId`：按照源 topicId 过滤
    /// - `status`：按照任务运行状态过滤。`1`：准备中；`2`：运行中；`3`：停止中；`4`：已停止
    /// - `hasServiceLog`：按照是否开启服务日志过滤。`1`：未开启；`2`：已开启
    /// - `dstTopicType`：按照目标 topic 类型过滤。`1`：固定；`2`：动态
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 查询类型。`1`：获取单个任务的详细信息；`2`：获取任务列表（默认）。
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<u64>,
    /// 数据加工任务 ID，`type` 为 `1` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_id: Option<String>,
}

/// `DescribeDataTransformInfo` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/72182>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDataTransformInfoResponse {
    /// 数据加工任务列表信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data_transform_task_infos: Vec<DataTransformTaskInfo>,
    /// 任务总数。
    pub total_count: Option<u64>,
}

/// `CheckFunction` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/101381>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckFunctionRequest {
    /// 加工语句。当 `func_type` 为 `2` 时，必须使用 `log_auto_output`。
    #[builder(into)]
    pub etl_content: String,
    /// 加工任务目标 topic_id 以及别名，当 `func_type` 为 `1` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_resources: Option<Vec<DataTransformResouceInfo>>,
    /// 数据加工目标主题的类型。`1`：固定主题；`2`：动态创建。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub func_type: Option<u64>,
}

/// `CheckFunction` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/101381>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckFunctionResponse {
    /// 失败错误码。
    pub error_code: Option<i64>,
    /// 失败错误信息。
    pub error_msg: Option<String>,
}

/// `CreateScheduledSql` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95138>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateScheduledSqlRequest {
    /// 源日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub src_topic_id: String,
    /// 任务名称，0 ～ 255 字符。
    #[builder(into)]
    pub name: String,
    /// 任务启动状态。`1`：开启；`2`：关闭。
    pub enable_flag: u64,
    /// 定时 SQL 分析目标日志主题。
    pub dst_resource: ScheduledSqlResouceInfo,
    /// 查询语句。
    #[builder(into)]
    pub scheduled_sql_content: String,
    /// 调度开始时间，Unix 时间戳，单位 ms。
    pub process_start_time: i64,
    /// 调度类型。`1`：持续运行；`2`：指定时间范围。
    pub process_type: u64,
    /// 调度周期，1 ～ 1440 分钟。
    pub process_period: u64,
    /// 单次查询的时间窗口，如 `@m-15m,@m`。
    ///
    /// 如果目标主题为指标主题，建议该参数的大小不超过 30 分钟，否则可能转指标失败。
    #[builder(into)]
    pub process_time_window: String,
    /// 执行延迟，0 ～ 120 秒，默认 60 秒。
    pub process_delay: u64,
    /// 源 topicId 的地域信息，如 `ap-guangzhou`。
    #[builder(into)]
    pub src_topic_region: String,
    /// 调度时间单位。`1`：分钟（默认）；`2`：秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_period_unit: Option<u64>,
    /// 调度结束时间，Unix 时间戳，单位 ms。当 `process_type` 为 `2` 时必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_end_time: Option<i64>,
    /// 查询语法规则，默认值为 `0`。`0`：Lucene 语法；`1`：CQL 语法。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub syntax_rule: Option<u64>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
    /// 全文检索标记。`1`：关闭（默认）；`2`：打开。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub full_query: Option<u64>,
}

/// `CreateScheduledSql` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95138>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateScheduledSqlResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `DeleteScheduledSql` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95520>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteScheduledSqlRequest {
    /// 任务 ID。通过 `DescribeScheduledSqlInfo` 获取。
    #[builder(into)]
    pub task_id: String,
    /// 源日志主题 ID。通过 `DescribeScheduledSqlInfo` 获取。
    #[builder(into)]
    pub src_topic_id: String,
}

/// `ModifyScheduledSql` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95518>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyScheduledSqlRequest {
    /// 任务 ID。通过 `DescribeScheduledSqlInfo` 获取。
    #[builder(into)]
    pub task_id: String,
    /// 源日志主题 ID。通过 `DescribeScheduledSqlInfo` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub src_topic_id: Option<String>,
    /// 任务启动状态。`1`：开启；`2`：关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_flag: Option<u64>,
    /// 定时 SQL 分析的目标日志主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_resource: Option<ScheduledSqlResouceInfo>,
    /// 查询语句。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scheduled_sql_content: Option<String>,
    /// 调度周期，1 ～ 1440 分钟。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_period: Option<u64>,
    /// 单次查询的时间窗口，如 `@m-15m,@m` 表示近 15 分钟。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_time_window: Option<String>,
    /// 执行延迟，0 ～ 120 秒，默认 60 秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_delay: Option<u64>,
    /// 源 topicId 的地域信息，如 `ap-guangzhou`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub src_topic_region: Option<String>,
    /// 任务名称，0 ～ 255 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 语法规则，默认值为 `0`。`0`：Lucene 语法；`1`：CQL 语法。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub syntax_rule: Option<u64>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
    /// 全文检索查询标记。`1`：关闭；`2`：打开。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub full_query: Option<u64>,
    /// 调度周期单位。`1`：分钟（默认）；`2`：秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_period_unit: Option<u64>,
}

/// `DescribeScheduledSqlInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95519>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeScheduledSqlInfoRequest {
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 任务名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 任务 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_id: Option<String>,
    /// 过滤条件。
    ///
    /// - `srcTopicName`：按照源日志主题名称过滤，模糊匹配
    /// - `dstTopicName`：按照目标日志主题名称过滤，模糊匹配
    /// - `srcTopicId`：按照源日志主题 ID 过滤
    /// - `dstTopicId`：按照目标日志主题 ID 过滤
    /// - `bizType`：按照主题类型过滤。`0`：日志主题；`1`：指标主题
    /// - `status`：按照任务状态过滤。`1`：运行；`2`：停止；`3`：异常
    /// - `taskName`：按照任务名称过滤，模糊匹配
    /// - `taskId`：按照任务 ID 过滤，模糊匹配
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeScheduledSqlInfo` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95519>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeScheduledSqlInfoResponse {
    /// ScheduledSQL 任务列表信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub scheduled_sql_task_infos: Vec<ScheduledSqlTaskInfo>,
    /// 任务总数。
    pub total_count: Option<u64>,
}

/// 数据加工的资源信息
///
/// 类型名沿用官方拼写 `DataTransformResouceInfo`。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DataTransformResouceInfo {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 别名。不能包含字符 `|`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alias: Option<String>,
    /// 是否是跨账号主题，默认 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_cross_account: Option<bool>,
    /// 跨账号场景下，被投递账号给投递账号创建的角色 ARN 值，在被投递账号的角色里查找。
    #[serde(rename = "RoleARN", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_arn: Option<String>,
    /// 外部 ID 值，可以在被投递账号的角色-载体里找到该值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub external_id: Option<String>,
    /// 目标日志主题的名称。数据加工类型为前置加工任务时，该值和源日志主题名称的值相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_name: Option<String>,
    /// 日志集的名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_name: Option<String>,
}

/// 预览数据详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PreviewLogStatistic {
    /// 日志内容。
    #[builder(into)]
    pub log_content: String,
    /// 行号，从 0 开始。
    pub line_num: u64,
    /// 目标日志主题 ID。通过 `DescribeTopics` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_topic_id: Option<String>,
    /// 失败错误信息，空字符串表示正常。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fail_reason: Option<String>,
    /// 日志时间，格式如 `2024-05-07 17:13:17.105`。入参时无效，出参时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time: Option<String>,
}

/// 外部表 SQL 信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DataTransformSqlDataSource {
    /// 数据源类型。`1`：云数据库 MySQL；`2`：自建 MySQL；`3`：PostgreSQL。
    pub data_source: u64,
    /// `instance_id` 所属地域，如 `ap-guangzhou`。
    #[builder(into)]
    pub region: String,
    /// 实例 ID。当 `data_source` 为 `1` 时，表示云数据库 MySQL 实例 ID，如 `cdb-zxcvbnm`。
    #[builder(into)]
    pub instance_id: String,
    /// MySQL 访问用户名。
    #[builder(into)]
    pub user: String,
    /// 别名，数据加工语句中使用。
    #[builder(into)]
    pub alias_name: String,
    /// MySQL 访问密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
}

impl DataTransformSqlDataSource {
    /// 暴露访问密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        self.password.as_ref().map(|v| v.expose_secret())
    }
}

/// 数据加工-高级设置-环境变量
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EnvInfo {
    /// 环境变量名。
    #[builder(into)]
    pub key: String,
    /// 环境变量值。常用于存放密钥，按敏感字段处理，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub value: Option<SecretString>,
}

impl EnvInfo {
    /// 暴露环境变量值明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn value(&self) -> Option<&str> {
        self.value.as_ref().map(|v| v.expose_secret())
    }
}

/// 数据加工任务基本详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DataTransformTaskInfo {
    /// 数据加工任务名称。
    pub name: Option<String>,
    /// 数据加工任务 ID。
    pub task_id: Option<String>,
    /// 任务启用状态。`1`：开启（默认）；`2`：关闭。
    pub enable_flag: Option<u64>,
    /// 加工任务类型。`1`：DSL（使用自定义加工语言）；`2`：SQL（使用 SQL）。
    #[serde(rename = "Type")]
    pub r#type: Option<u64>,
    /// 源日志主题 ID。当 `data_transform_type` 为 `1` 时，和目标日志主题的 ID 相同。
    pub src_topic_id: Option<String>,
    /// 当前加工任务状态。`1`：准备中；`2`：运行中；`3`：停止中；`4`：已停止。
    pub status: Option<u64>,
    /// 创建时间。格式：`yyyy-MM-dd HH:mm:ss`。
    pub create_time: Option<String>,
    /// 最近修改时间。格式：`yyyy-MM-dd HH:mm:ss`。
    pub update_time: Option<String>,
    /// 最后启用时间，如果需要重建集群，修改该时间。格式：`yyyy-MM-dd HH:mm:ss`。
    pub last_enable_time: Option<String>,
    /// 源日志主题名称。当 `data_transform_type` 为 `1` 时，和目标日志主题的名称相同。
    pub src_topic_name: Option<String>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 加工任务目的 topic_id 以及别名。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dst_resources: Vec<DataTransformResouceInfo>,
    /// 加工逻辑函数。
    pub etl_content: Option<String>,
    /// 兜底 topic_id。
    #[serde(rename = "BackupTopicID")]
    pub backup_topic_id: Option<String>,
    /// 超限之后是否丢弃日志数据。
    pub backup_give_up_data: Option<bool>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    pub has_services_log: Option<u64>,
    /// 任务目标日志主题数量。
    pub task_dst_count: Option<u64>,
    /// 数据加工类型。`0`：标准加工任务；`1`：前置加工任务，此时源日志主题和目标日志主题的名称和 ID 相同。
    pub data_transform_type: Option<u64>,
    /// 保留失败日志状态。`1`：不保留；`2`：保留。
    pub keep_failure_log: Option<u64>,
    /// 失败日志的字段名称。
    pub failure_log_key: Option<String>,
    /// 指定加工数据的开始时间，秒级时间戳。
    pub process_from_timestamp: Option<i64>,
    /// 指定加工数据的结束时间，秒级时间戳。
    pub process_to_timestamp: Option<i64>,
    /// SQL 数据源信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data_transform_sql_data_sources: Vec<DataTransformSqlDataSource>,
    /// 环境变量。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub env_infos: Vec<EnvInfo>,
    /// 前置加工任务源主题、目标主题说明。
    pub describe: Option<String>,
}

/// ScheduledSql 的资源信息
///
/// 类型名沿用官方拼写 `ScheduledSqlResouceInfo`。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ScheduledSqlResouceInfo {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 主题的地域信息，如 `ap-guangzhou`，当前不支持跨地域。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub region: Option<String>,
    /// 主题类型。`0`：日志主题；`1`：指标主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub biz_type: Option<u64>,
    /// 指标名称。当 `biz_type` 为 `1` 时需要填写。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metric_name: Option<String>,
    /// 指标名称。`biz_type` 为 `1` 时优先使用。
    ///
    /// 多指标只能填充到该字段，单指标建议填充到 `metric_name`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metric_names: Option<Vec<String>>,
    /// 指标维度，不接受时间类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metric_labels: Option<Vec<String>>,
    /// 指标时间戳，默认值为 SQL 查询时间范围的左侧时间点。
    ///
    /// 也可以指定其他字段（类型为 Unix 时间、TimeStamp，精度毫秒）为指标时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_time: Option<String>,
    /// 除了 `metric_labels`，还可以使用该参数为指标补充静态的维度。
    ///
    /// 维度名以字母或下划线开头，后面可以跟字母、数字或下划线，长度小于等于 1024 字节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_metric_labels: Option<Vec<MetricLabel>>,
}

/// ScheduledSql 任务详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ScheduledSqlTaskInfo {
    /// ScheduledSql 任务 ID。
    pub task_id: Option<String>,
    /// ScheduledSql 任务名称。
    pub name: Option<String>,
    /// 源日志主题 ID。
    pub src_topic_id: Option<String>,
    /// 源日志主题名称。
    pub src_topic_name: Option<String>,
    /// 定时 SQL 分析目标主题。
    pub dst_resource: Option<ScheduledSqlResouceInfo>,
    /// 任务创建时间。格式：`yyyy-MM-dd HH:mm:ss`。
    pub create_time: Option<String>,
    /// 任务更新时间。格式：`yyyy-MM-dd HH:mm:ss`。
    pub update_time: Option<String>,
    /// 任务状态。
    ///
    /// `1`：运行；`2`：停止；`3`：异常-找不到源日志主题；`4`：异常-找不到目标主题；
    /// `5`：访问权限问题；`6`：内部故障；`7`：其他故障。
    pub status: Option<u64>,
    /// 任务启用状态。`1`：开启；`2`：关闭。
    pub enable_flag: Option<u64>,
    /// 查询语句。
    pub scheduled_sql_content: Option<String>,
    /// 调度开始时间。格式：`yyyy-MM-dd HH:mm:ss`。
    pub process_start_time: Option<String>,
    /// 调度类型。`1`：持续运行；`2`：指定时间范围。
    pub process_type: Option<u64>,
    /// 调度结束时间。格式：`yyyy-MM-dd HH:mm:ss`。
    pub process_end_time: Option<String>,
    /// 调度周期，1 ～ 1440 分钟。
    pub process_period: Option<u64>,
    /// 查询的时间窗口，如 `@m-15m, @m` 表示近 15 分钟。
    pub process_time_window: Option<String>,
    /// 执行延迟，0 ～ 120 秒，默认 60 秒。
    pub process_delay: Option<u64>,
    /// 源 topicId 的地域信息，如 `ap-guangzhou`。
    pub src_topic_region: Option<String>,
    /// 语法规则。`0`：Lucene 语法；`1`：CQL 语法。
    pub syntax_rule: Option<u64>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    pub has_services_log: Option<u64>,
    /// 全文检索标记。`1`：关闭；`2`：打开。
    pub full_query: Option<u64>,
    /// 调度周期时间单位。`1`：分钟（默认）；`2`：秒。
    pub process_period_unit: Option<u64>,
}
