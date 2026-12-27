//! 索引相关接口的请求与响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::topic_types::{RebuildIndexTaskInfo, RuleInfo};

/// `CreateIndex` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56445>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateIndexRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 索引规则。
    pub rule: RuleInfo,
    /// 是否生效，默认为 `true`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<bool>,
    /// 内置保留字段（`__FILENAME__`、`__HOSTNAME__` 及 `__SOURCE__`）是否包含至全文索引，
    /// 默认为 `false`，推荐设置为 `true`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub include_internal_fields: Option<bool>,
    /// 元数据字段（前缀为 `__TAG__` 的字段）是否包含至全文索引，默认为 `0`，推荐设置为 `1`。
    ///
    /// - `0`：仅包含开启键值索引的元数据字段
    /// - `1`：包含所有元数据字段
    /// - `2`：不包含任何元数据字段
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata_flag: Option<u64>,
    /// 自定义日志解析异常存储字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub coverage_field: Option<String>,
}

/// `DeleteIndex` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56444>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteIndexRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `ModifyIndex` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56442>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyIndexRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 索引状态。`false`：关闭索引，`true`：开启索引。
    ///
    /// 开启后可对日志进行检索分析，将产生索引流量、索引存储及相应费用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<bool>,
    /// 索引规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule: Option<RuleInfo>,
    /// 内置保留字段（`__FILENAME__`、`__HOSTNAME__` 及 `__SOURCE__`）是否包含至全文索引，
    /// 默认为 `false`，推荐设置为 `true`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub include_internal_fields: Option<bool>,
    /// 元数据字段（前缀为 `__TAG__` 的字段）是否包含至全文索引，默认为 `0`，推荐设置为 `1`。
    ///
    /// - `0`：仅包含开启键值索引的元数据字段
    /// - `1`：包含所有元数据字段
    /// - `2`：不包含任何元数据字段
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata_flag: Option<u64>,
    /// 自定义日志解析异常存储字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub coverage_field: Option<String>,
}

/// `DescribeIndex` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56443>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeIndexRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `DescribeIndex` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56443>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeIndexResponse {
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 索引状态。`true`：开启状态，`false`：关闭状态。
    ///
    /// 开启后可对日志进行检索分析，将产生索引流量、索引存储及相应费用。
    pub status: Option<bool>,
    /// 索引配置信息。可能返回 `null`，表示取不到有效值。
    pub rule: Option<RuleInfo>,
    /// 索引修改时间，初始值为索引创建时间。格式 `YYYY-MM-DD HH:MM:SS`。
    pub modify_time: Option<String>,
    /// 内置保留字段（`__FILENAME__`、`__HOSTNAME__` 及 `__SOURCE__`）是否包含至全文索引。
    pub include_internal_fields: Option<bool>,
    /// 元数据字段（前缀为 `__TAG__` 的字段）是否包含至全文索引。
    ///
    /// - `0`：仅包含开启键值索引的元数据字段
    /// - `1`：包含所有元数据字段
    /// - `2`：不包含任何元数据字段
    pub metadata_flag: Option<u64>,
    /// 自定义日志解析异常存储字段。
    pub coverage_field: Option<String>,
}

/// `CreateRebuildIndexTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127536>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRebuildIndexTaskRequest {
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 重建起始时间戳，毫秒。起始时间不允许超过日志生命周期。
    pub start_time: i64,
    /// 重建结束时间戳，毫秒。结束时间不晚于当前时间往前推 15 分钟。
    pub end_time: i64,
}

/// `CreateRebuildIndexTask` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127536>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRebuildIndexTaskResponse {
    /// 索引重建任务 ID。
    pub task_id: Option<String>,
}

/// `CancelRebuildIndexTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127537>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CancelRebuildIndexTaskRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 索引重建任务 ID。通过 `DescribeRebuildIndexTasks` 获取。
    #[builder(into)]
    pub task_id: String,
}

/// `EstimateRebuildIndexTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127534>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EstimateRebuildIndexTaskRequest {
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 预估任务起始时间，毫秒。
    pub start_time: i64,
    /// 预估任务结束时间，毫秒。
    pub end_time: i64,
}

/// `EstimateRebuildIndexTask` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127534>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EstimateRebuildIndexTaskResponse {
    /// 预估索引重建需要时间，单位秒。
    pub remain_time: Option<i64>,
    /// 预估写流量大小，单位 MB。
    pub write_traffic: Option<i64>,
}

/// `DescribeRebuildIndexTasks` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127535>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRebuildIndexTasksRequest {
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 索引重建任务 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_id: Option<String>,
    /// 索引重建任务状态，不填返回所有状态任务列表，多种状态之间用逗号分隔，如 `0,1,2,3`。
    ///
    /// - `0`：索引重建任务已创建
    /// - `1`：正在创建索引重建资源
    /// - `2`：已创建索引重建资源
    /// - `3`：重建中
    /// - `4`：暂停
    /// - `5`：重建完成
    /// - `6`：重建成功（可检索）
    /// - `7`：重建失败
    /// - `8`：任务取消
    /// - `9`：元数据和索引已删除
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<String>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `10`，最大值 `20`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeRebuildIndexTasks` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127535>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRebuildIndexTasksResponse {
    /// 索引重建任务列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rebuild_tasks: Vec<RebuildIndexTaskInfo>,
}
