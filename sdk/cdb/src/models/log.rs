//! 日志相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::TagInfoItem;

/// 结构化的错误日志详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ErrlogItem {
    /// 错误发生时间。时间戳，秒级。
    pub timestamp: Option<u64>,
    /// 错误详情。
    pub content: Option<String>,
}

/// 结构化的慢日志详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SlowLogItem {
    /// SQL 的执行时间。秒级时间戳。
    pub timestamp: Option<u64>,
    /// SQL 的执行时长（秒）。
    pub query_time: Option<f64>,
    /// SQL 语句。
    pub sql_text: Option<String>,
    /// 客户端地址。
    pub user_host: Option<String>,
    /// 用户名。
    pub user_name: Option<String>,
    /// 数据库名。
    pub database: Option<String>,
    /// 锁时长（秒）。
    pub lock_time: Option<f64>,
    /// 扫描行数。
    pub rows_examined: Option<i64>,
    /// 结果集行数。
    pub rows_sent: Option<i64>,
    /// SQL 模板。
    pub sql_template: Option<String>,
    /// SQL 语句的 md5。
    pub md5: Option<String>,
}

/// DB 实例慢日志、错误日志投递 CLS 配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogToCLSConfig {
    /// 投递状态打开或者关闭。示例值：`ON`/`OFF`
    pub status: Option<String>,
    /// CLS 日志集 ID。
    pub log_set_id: Option<String>,
    /// 日志主题 ID。
    pub log_topic_id: Option<String>,
    /// CLS 服务所在地域。
    pub cls_region: Option<String>,
}

/// `DescribeErrorLogData` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/43041>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeErrorLogDataRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 开始时间戳，秒级。示例值：`1585142640`
    pub start_time: u64,
    /// 结束时间戳，秒级。示例值：`1585142640`
    pub end_time: u64,
    /// 要匹配的关键字列表，最多支持 15 个关键字，支持模糊匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key_words: Option<Vec<String>>,
    /// 分页的返回数量，默认为 `100`，最大为 `400`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 仅在实例为主实例或者灾备实例时生效，可选值：`slave`，代表拉取从机的日志。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub inst_type: Option<String>,
}

/// `DescribeErrorLogData` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/43041>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeErrorLogDataResponse {
    /// 符合条件的记录总数。
    pub total_count: Option<u64>,
    /// 返回的记录。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ErrlogItem>,
}

/// `DescribeSlowLogData` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/43060>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSlowLogDataRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 开始时间戳，单位为秒。示例值：`1585142640`
    pub start_time: u64,
    /// 结束时间戳，单位为秒。示例值：`1585142640`
    pub end_time: u64,
    /// 客户端 Host 列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_hosts: Option<Vec<String>>,
    /// 客户端用户名列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_names: Option<Vec<String>>,
    /// 访问的数据库列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_bases: Option<Vec<String>>,
    /// 排序字段，默认值为 `Timestamp`。
    ///
    /// - `Timestamp`：SQL 的执行时间
    /// - `QueryTime`：SQL 的执行时长（秒）
    /// - `LockTime`：锁时长（秒）
    /// - `RowsExamined`：扫描行数
    /// - `RowsSent`：结果集行数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<String>,
    /// 升序还是降序排列。当前支持值为 `ASC` - 升序，`DESC` - 降序，默认值为 `ASC`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_by: Option<String>,
    /// 偏移量，默认为 `0`，最大为 `9999`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 一次性返回的记录数量，默认为 `100`，最大为 `800`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 仅在实例为主实例或者灾备实例时生效，可选值：`slave`，代表拉取从机的日志。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub inst_type: Option<String>,
    /// 节点 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub op_resource_id: Option<String>,
}

/// `DescribeSlowLogData` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/43060>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSlowLogDataResponse {
    /// 符合条件的记录总数。
    pub total_count: Option<u64>,
    /// 查询到的记录。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<SlowLogItem>,
}

/// `DescribeDBInstanceLogToCLS` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/100576>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBInstanceLogToCLSRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// CLS 服务所在地域。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cls_region: Option<String>,
}

/// `DescribeDBInstanceLogToCLS` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/100576>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBInstanceLogToCLSResponse {
    /// 错误日志投递 CLS 配置。
    pub error_log: Option<LogToCLSConfig>,
    /// 慢日志投递 CLS 配置。
    pub slow_log: Option<LogToCLSConfig>,
}

/// `ModifyDBInstanceLogToCLS` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/100575>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDBInstanceLogToCLSRequest {
    /// 实例 ID，可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 日志类型。`error`：错误日志，`slowlog`：慢日志。
    #[builder(into)]
    pub log_type: String,
    /// 投递状态。`ON`：开启，`OFF`：关闭。
    #[builder(into)]
    pub status: String,
    /// 是否需要创建日志集。默认为 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub create_logset: Option<bool>,
    /// 需要创建日志集时为日志集名称；选择已有日志集时，为日志集 ID。默认为空。
    ///
    /// 当 `status` 的值为 `ON` 时，`logset` 和 `log_topic` 参数必须填一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset: Option<String>,
    /// 是否需要创建日志主题。默认为 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub create_log_topic: Option<bool>,
    /// 需要创建日志主题时为日志主题名称；选择已有日志主题时，为日志主题 ID。默认为空。
    ///
    /// 当 `status` 的值为 `ON` 时，`logset` 和 `log_topic` 参数必须填一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_topic: Option<String>,
    /// 日志主题有效期，不填写时，默认 30 天，最大值 `3600`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub period: Option<u64>,
    /// 创建日志主题时，是否创建索引，默认为 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub create_index: Option<bool>,
    /// CLS 所在地域，不填则默认为 `Region` 的参数值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cls_region: Option<String>,
    /// 创建日志集和日志主题的时候可选，最多不能超过 10 个标签。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_tags: Option<Vec<TagInfoItem>>,
}
