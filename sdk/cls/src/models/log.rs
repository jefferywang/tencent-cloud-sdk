//! 日志检索与下载相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// `SearchLog` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56447>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SearchLogRequest {
    /// 要检索分析的日志的起始时间，Unix 时间戳（毫秒）。时间范围为左闭右开区间，包含该时刻。
    pub from: i64,
    /// 要检索分析的日志的结束时间，Unix 时间戳（毫秒）。时间范围为左闭右开区间，不包含该时刻。
    pub to: i64,
    /// 检索分析语句，最大长度为 12KB，默认为空字符串。
    ///
    /// 语句由 `[检索条件] | [SQL语句]` 构成，无需对日志进行统计分析时，可省略其中的管道符及 SQL 语句。
    /// 使用 `*` 或空字符串可查询所有日志。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub query_string: Option<String>,
    /// 检索语法规则，默认值为 `1`，推荐使用 `1`。
    ///
    /// - `0`：Lucene 语法
    /// - `1`：CQL 语法（CLS Query Language，日志服务专用检索语法）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub query_syntax: Option<u64>,
    /// 要检索分析的日志主题 ID，仅能指定一个日志主题。
    ///
    /// 与 `topics` 不能同时使用，在一次请求中有且只能选择一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// 要检索分析的日志主题列表，最大支持 50 个日志主题。检索单个日志主题时请使用 `topic_id`。
    ///
    /// 与 `topic_id` 不能同时使用，在一次请求中有且只能选择一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topics: Option<Vec<MultiTopicSearchInformation>>,
    /// 原始日志是否按时间排序返回，可选值：`asc`（升序）、`desc`（降序），默认为 `desc`。
    ///
    /// 仅当检索分析语句不包含 SQL 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort: Option<String>,
    /// 单次查询返回的原始日志条数，默认为 `100`，最大值为 `1000`。仅当检索分析语句不包含 SQL 时有效。
    ///
    /// 可通过两种方式获取后续更多日志：
    ///
    /// - `context`：透传上次接口返回的值，总计最多可获取 1 万条原始日志
    /// - `offset`：偏移量，表示从第几行开始返回原始日志，无日志条数限制
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<i64>,
    /// 查询原始日志的偏移量，表示从第几行开始返回原始日志，默认为 `0`。
    ///
    /// - 仅当检索分析语句不包含 SQL 时有效
    /// - 不能与 `context` 同时使用
    /// - 仅适用于单日志主题检索
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 透传上次接口返回的 `context` 值，可获取后续更多日志，总计最多可获取 1 万条原始日志，过期时间 1 小时。
    ///
    /// - 透传该参数时，请勿修改除该参数外的其它参数
    /// - 仅适用于单日志主题检索，检索多个日志主题时，请使用 `topics` 中的 `context`
    /// - 仅当检索分析语句不包含 SQL 时有效
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub context: Option<String>,
    /// 执行统计分析（包含 SQL）时，是否对原始日志先进行采样，再进行统计分析。默认值为 `1`。
    ///
    /// - `0`：自动采样
    /// - 0 至 1：按指定采样率采样，例如 `0.02`
    /// - `1`：不采样，即精确分析
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sampling_rate: Option<f64>,
    /// 检索结果返回方式。两种返回方式在编码格式上有少量区别，建议使用 `true`。
    ///
    /// - `true`：使用新的返回方式，输出参数 `analysis_records` 和 `columns` 有效
    /// - `false`：使用老的返回方式，输出参数 `analysis_results` 和 `col_names` 有效
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub use_new_analysis: Option<bool>,
    /// 是否高亮符合检索条件的关键词。仅支持键值检索，不支持全文检索。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub high_light: Option<bool>,
}

/// `SearchLog` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56447>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchLogResponse {
    /// 透传本次接口返回的值，可获取后续更多日志，过期时间 1 小时。
    ///
    /// 仅适用于单日志主题检索，检索多个日志主题时，请使用 `topics` 中的 `context`。
    pub context: Option<String>,
    /// 符合检索条件的日志是否已全部返回，如未全部返回可使用 `context` 获取后续更多日志。
    ///
    /// 仅当检索分析语句不包含 SQL 时有效。
    pub list_over: Option<bool>,
    /// 返回的是否为统计分析（即 SQL）结果。
    pub analysis: Option<bool>,
    /// 匹配检索条件的原始日志。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub results: Vec<LogInfo>,
    /// 日志统计分析结果的列名。当 `use_new_analysis` 为 `false` 时生效。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub col_names: Vec<String>,
    /// 日志统计分析结果。当 `use_new_analysis` 为 `false` 时生效。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub analysis_results: Vec<LogItems>,
    /// 日志统计分析结果，每个元素为一行的 JSON 字符串。当 `use_new_analysis` 为 `true` 时生效。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub analysis_records: Vec<String>,
    /// 日志统计分析结果的列属性。当 `use_new_analysis` 为 `true` 时生效。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub columns: Vec<Column>,
    /// 本次统计分析使用的采样率。
    pub sampling_rate: Option<f64>,
    /// 使用多日志主题检索时，各个日志主题的基本信息，例如报错信息。
    pub topics: Option<SearchLogTopics>,
}

/// `DescribeLogHistogram` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/71726>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLogHistogramRequest {
    /// 要查询的日志的起始时间，Unix 时间戳，单位 ms。
    pub from: i64,
    /// 要查询的日志的结束时间，Unix 时间戳，单位 ms。
    pub to: i64,
    /// 检索分析语句。使用 `*` 或空字符串可查询所有日志。
    ///
    /// 语句由 `[检索条件] | [SQL语句]` 构成，无需对日志进行统计分析时，可省略其中的管道符及 SQL 语句。
    #[builder(into)]
    pub query: String,
    /// 要查询的日志主题 ID。通过 `DescribeTopics` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// 时间间隔，单位 ms。限制性条件：`(to - from) / interval <= 200`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<i64>,
    /// 检索语法规则，默认值为 `0`。`0`：Lucene 语法，`1`：CQL 语法。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub syntax_rule: Option<u64>,
}

/// `DescribeLogHistogram` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/71726>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLogHistogramResponse {
    /// 统计周期，单位 ms。
    pub interval: Option<i64>,
    /// 命中关键字的日志总条数。
    pub total_count: Option<i64>,
    /// 周期内统计结果详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub histogram_infos: Vec<HistogramInfo>,
}

/// `DescribeLogContext` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56448>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLogContextRequest {
    /// 要查询的日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 日志时间，即 `SearchLog` 返回的 `LogInfo` 中的 `time`。
    ///
    /// 需按照 UTC+8 时区将该毫秒级 Unix 时间戳转换为 `YYYY-mm-dd HH:MM:SS.FFF` 格式的字符串，
    /// 如 `2021-04-25 14:25:00.000`。
    #[builder(into)]
    pub b_time: String,
    /// 日志包序号，即 `SearchLog` 返回的 `LogInfo` 中的 `pkg_id`。
    #[builder(into)]
    pub pkg_id: String,
    /// 日志包内一条日志的序号，即 `SearchLog` 返回的 `LogInfo` 中的 `pkg_log_id`。
    pub pkg_log_id: i64,
    /// 前多少条日志，默认值 `10`，最大 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prev_logs: Option<i64>,
    /// 后多少条日志，默认值 `10`，最大 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub next_logs: Option<i64>,
    /// 检索语句，对日志上下文进行过滤，最大长度为 12KB。只能包含检索条件，不支持 SQL 语句。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub query: Option<String>,
    /// 上下文检索的开始时间，毫秒级时间戳。为空时表示不做限制；与 `to` 都非空时需小于 `to`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub from: Option<i64>,
    /// 上下文检索的结束时间，毫秒级时间戳。为空时表示不做限制；与 `from` 都非空时需大于 `from`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub to: Option<i64>,
}

/// `DescribeLogContext` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56448>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLogContextResponse {
    /// 日志上下文信息集合。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub log_context_infos: Vec<LogContextInfo>,
    /// 上文日志是否已经返回完成。为 `false` 表示有上文日志还未全部返回。
    pub prev_over: Option<bool>,
    /// 下文日志是否已经返回完成。为 `false` 表示有下文日志还未全部返回。
    pub next_over: Option<bool>,
}

/// `CreateExport` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56451>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateExportRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 日志导出数量，最大值 5000 万。
    pub count: u64,
    /// 日志导出检索语句，不支持 SQL 语句。
    #[builder(into)]
    pub query: String,
    /// 日志导出起始时间，毫秒时间戳。
    pub from: i64,
    /// 日志导出结束时间，毫秒时间戳。
    pub to: i64,
    /// 日志导出时间排序，`desc` 或 `asc`，默认为 `desc`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
    /// 日志导出数据格式，`json` 或 `csv`，默认为 `json`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
    /// 检索语法规则，默认值为 `1`，推荐使用 `1`。
    ///
    /// - `0`：Lucene 语法
    /// - `1`：CQL 语法（CLS Query Language，日志服务专用检索语法）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub syntax_rule: Option<u64>,
    /// 导出字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub derived_fields: Option<Vec<String>>,
}

/// `CreateExport` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56451>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateExportResponse {
    /// 日志导出 ID。
    pub export_id: Option<String>,
}

/// `DeleteExport` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56450>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteExportRequest {
    /// 日志导出任务 ID。通过 `DescribeExports` 获取。
    #[builder(into)]
    pub export_id: String,
}

/// `DescribeExports` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56449>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeExportsRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeExports` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56449>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeExportsResponse {
    /// 日志导出列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub exports: Vec<ExportInfo>,
    /// 总数目。
    pub total_count: Option<u64>,
}

/// `GetMetricLabelValues` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126717>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetMetricLabelValuesRequest {
    /// 时序主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 时序 label 名称。
    #[builder(into)]
    pub label_name: String,
    /// 起始时间，秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start: Option<i64>,
    /// 结束时间，秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end: Option<i64>,
    /// Label 匹配规则。
    #[serde(rename = "Match", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#match: Option<Vec<String>>,
}

/// `GetMetricLabelValues` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126717>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetMetricLabelValuesResponse {
    /// 时序 metric label values。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub values: Vec<String>,
}

/// 多日志主题检索相关信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MultiTopicSearchInformation {
    /// 要检索分析的日志主题 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// 透传上次接口返回的 `context` 值，可获取后续更多日志，总计最多可获取 1 万条原始日志，过期时间 1 小时。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub context: Option<String>,
}

/// 日志结果信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogInfo {
    /// 日志时间，单位 ms。
    pub time: Option<i64>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志主题名称。
    pub topic_name: Option<String>,
    /// 日志来源 IP。
    pub source: Option<String>,
    /// 日志文件名称。
    pub file_name: Option<String>,
    /// 日志上报请求包的 ID。
    pub pkg_id: Option<String>,
    /// 请求包内日志的 ID。
    pub pkg_log_id: Option<String>,
    /// 符合检索条件的关键词，一般用于高亮显示。仅支持键值检索，不支持全文检索。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub high_lights: Vec<HighLightItem>,
    /// 日志内容的 JSON 序列化字符串。
    pub log_json: Option<String>,
    /// 日志来源主机名称。
    pub host_name: Option<String>,
    /// 原始日志（仅在日志创建索引异常时有值）。
    pub raw_log: Option<String>,
    /// 日志创建索引异常原因（仅在日志创建索引异常时有值）。
    pub index_status: Option<String>,
    /// 日志时间，单位纳秒。
    pub time_nanos: Option<i64>,
}

/// [`LogItem`] 的数组
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogItems {
    /// 分析结果返回的 KV 数据对。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<LogItem>,
}

/// 日志中的 KV 对
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogItem {
    /// 日志 Key。
    pub key: Option<String>,
    /// 日志 Value。
    pub value: Option<String>,
}

/// 日志分析的列属性
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Column {
    /// 列的名字。
    pub name: Option<String>,
    /// 列的属性。
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
}

/// 符合检索条件的关键词，一般用于高亮显示
///
/// 仅支持键值检索，不支持全文检索。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HighLightItem {
    /// 高亮的日志字段名称。
    pub key: Option<String>,
    /// 高亮的关键词。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub values: Vec<String>,
}

/// 多主题检索返回信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchLogTopics {
    /// 多日志主题检索对应的错误信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub errors: Vec<SearchLogErrors>,
    /// 多日志主题检索各日志主题信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<SearchLogInfos>,
}

/// 多日志主题检索错误信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchLogErrors {
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 错误信息。
    pub error_msg: Option<String>,
    /// 错误码，如 `FailedOperation.QueryError`。
    pub error_code_str: Option<String>,
}

/// 多日志主题检索 topic 信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchLogInfos {
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志存储生命周期。
    pub period: Option<i64>,
    /// 透传本次接口返回的值，可获取后续更多日志，过期时间 1 小时。
    pub context: Option<String>,
}

/// 直方图详细信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HistogramInfo {
    /// 统计周期内的日志条数。
    pub count: Option<i64>,
    /// 按统计周期取整后的 Unix 时间戳，单位毫秒。
    pub b_time: Option<i64>,
}

/// 日志上下文信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogContextInfo {
    /// 日志来源设备。
    pub source: Option<String>,
    /// 采集路径。
    pub filename: Option<String>,
    /// 日志内容。
    pub content: Option<String>,
    /// 日志包序号。
    pub pkg_id: Option<String>,
    /// 日志包内一条日志的序号。
    pub pkg_log_id: Option<i64>,
    /// 日志时间戳。
    pub b_time: Option<i64>,
    /// 日志来源主机名称。
    pub host_name: Option<String>,
    /// 原始日志（仅在日志创建索引异常时有值）。
    pub raw_log: Option<String>,
    /// 日志创建索引异常原因（仅在日志创建索引异常时有值）。
    pub index_status: Option<String>,
    /// 日志内容的高亮描述信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub high_lights: Vec<HighLightItem>,
}

/// 日志导出信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExportInfo {
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志导出任务 ID。
    pub export_id: Option<String>,
    /// 日志导出查询语句。
    pub query: Option<String>,
    /// 日志导出文件名。
    pub file_name: Option<String>,
    /// 日志文件大小，单位 Byte。
    pub file_size: Option<u64>,
    /// 日志导出时间排序。
    pub order: Option<String>,
    /// 日志导出格式。
    pub format: Option<String>,
    /// 日志导出数量。
    pub count: Option<u64>,
    /// 日志下载状态。
    ///
    /// - `Processing`：导出正在进行中
    /// - `Completed`：导出完成
    /// - `Failed`：导出失败
    /// - `Expired`：日志导出已过期（三天有效期）
    /// - `Queuing`：排队中
    pub status: Option<String>,
    /// 日志导出起始时间，毫秒时间戳。
    pub from: Option<i64>,
    /// 日志导出结束时间，毫秒时间戳。
    pub to: Option<i64>,
    /// 日志导出路径，有效期一个小时，请尽快使用该路径下载。
    pub cos_path: Option<String>,
    /// 日志导出创建时间，格式：`yyyy-MM-dd HH:mm:ss`。
    pub create_time: Option<String>,
    /// 语法规则，默认值为 `0`。`0`：Lucene 语法，`1`：CQL 语法。
    pub syntax_rule: Option<u64>,
    /// 导出字段。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub derived_fields: Vec<String>,
    /// 日志导出创建时间，毫秒时间戳。
    pub create_timestamp: Option<i64>,
}

/// `DeleteLog` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/135612>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteLogRequest {
    /// 日志主题 ID。
    ///
    /// 仅在创建日志主题时开启了日志修改/删除开关的主题支持，该功能暂时仅面向白名单内客户使用。
    #[builder(into)]
    pub topic_id: String,
    /// 检索时间范围的开始时间，毫秒级时间戳。
    pub from: i64,
    /// 检索时间范围的结束时间，毫秒级时间戳。
    pub to: i64,
    /// 日志检索条件，对符合检索条件的日志进行删除。仅支持 CQL 语法，不支持 Lucene 语法。
    #[builder(into)]
    pub query_string: String,
}

/// `DeleteLog` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/135612>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteLogResponse {
    /// 影响日志条数。
    pub affected_rows: Option<u64>,
}

/// `ModifyLog` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/135611>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyLogRequest {
    /// 日志主题 ID。
    ///
    /// 仅在创建日志主题时开启了日志修改/删除开关的主题支持，该功能暂时仅面向白名单内客户使用。
    #[builder(into)]
    pub topic_id: String,
    /// 检索时间范围的开始时间，毫秒级时间戳。
    pub from: i64,
    /// 检索时间范围的结束时间，毫秒级时间戳。
    pub to: i64,
    /// 日志检索条件，对符合检索条件的日志进行修改。仅支持 CQL 语法，不支持 Lucene 语法。
    #[builder(into)]
    pub query_string: String,
    /// 修改模式。
    ///
    /// - `PARTIAL`：只修改指定的日志字段
    /// - `REPLACE`：整体替换原有日志（不包含预置字段及元数据字段）
    #[builder(into)]
    pub modify_mode: String,
    /// 修改内容，JSON 字符串，如 `{"bytes_sent":222222}`。
    ///
    /// 不支持修改预置字段（`__FILENAME__`、`__SOURCE__` 等，但不包括 `__CONTENT__`）及元数据字段（`__TAG__` 开头的字段）。
    #[builder(into)]
    pub modify_content: String,
}

/// `ModifyLog` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/135611>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyLogResponse {
    /// 影响日志条数。
    pub affected_rows: Option<u64>,
}
