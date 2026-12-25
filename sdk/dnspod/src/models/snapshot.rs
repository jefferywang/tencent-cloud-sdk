//! 快照相关接口 — 请求 / 响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CheckRecordSnapshotRollbackRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83186>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckRecordSnapshotRollbackRequest {
    /// 域名。示例值：`xxyy.com`
    #[builder(into)]
    pub domain: String,
    /// 快照记录 ID。示例值：`BCED853D`
    #[builder(into)]
    pub snapshot_id: String,
    /// 解析记录信息
    pub record: SnapshotRecord,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`3123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `CheckRecordSnapshotRollbackResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83186>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckRecordSnapshotRollbackResponse {
    /// 错误原因。示例值：`记录线路不正确`
    pub reason: Option<String>,
}

/// `CheckSnapshotRollbackRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83185>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckSnapshotRollbackRequest {
    /// 域名。示例值：`xxyy.com`
    #[builder(into)]
    pub domain: String,
    /// 快照记录 ID。示例值：`EG34GE`
    #[builder(into)]
    pub snapshot_id: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`3123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `CheckSnapshotRollbackResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83185>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckSnapshotRollbackResponse {
    /// 快照记录 ID。示例值：`EG34GE`
    pub snapshot_id: Option<String>,
    /// 回滚时长（分钟）。示例值：`321`
    pub cost_minutes: Option<u64>,
    /// 快照所属域名。示例值：`xxyy.com`
    pub domain: Option<String>,
    /// 解析记录总数。示例值：`234`
    pub total: Option<u64>,
    /// 值为 1，表示超时。注意：此字段可能返回 null，表示取不到有效值。示例值：`1`
    pub timeout: Option<u64>,
    /// 检查失败数量。示例值：`13`
    pub failed: Option<u64>,
    /// 失败记录信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_record_list: Vec<SnapshotRecord>,
}

/// `CreateSnapshotRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83184>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSnapshotRequest {
    /// 域名。示例值：`xxyy.com`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`3123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DeleteSnapshotRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83183>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSnapshotRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 快照 ID。可以通过接口DescribeSnapshotList查询快照 ID。示例值：`EG34GE`
    #[builder(into)]
    pub snapshot_id: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeRecordSnapshotRollbackResultRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83182>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordSnapshotRollbackResultRequest {
    /// 域名。示例值：`xxyy.com`
    #[builder(into)]
    pub domain: String,
    /// 回滚任务 ID。示例值：`1234131`
    pub job_id: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`3123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeRecordSnapshotRollbackResultResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83182>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordSnapshotRollbackResultResponse {
    /// 回滚任务 ID。示例值：`121212`
    pub job_id: Option<u64>,
    /// 回滚状态。示例值：`ok`
    pub status: Option<String>,
    /// 失败的记录信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_record_list: Vec<SnapshotRecord>,
    /// 所属域名。注意：此字段可能返回 null，表示取不到有效值。示例值：`xxyy.com`
    pub domain: Option<String>,
    /// 回滚进度。注意：此字段可能返回 null，表示取不到有效值。示例值：`95`
    pub progress: Option<u64>,
    /// 回滚剩余时间（单位：分钟）。注意：此字段可能返回 null，表示取不到有效值。示例值：`1`
    pub left_minutes: Option<u64>,
    /// 总记录数。注意：此字段可能返回 null，表示取不到有效值。示例值：`2`
    pub total: Option<u64>,
    /// 失败记录数。注意：此字段可能返回 null，表示取不到有效值。示例值：`1`
    pub failed: Option<u64>,
    /// 成功记录数。注意：此字段可能返回 null，表示取不到有效值。示例值：`1`
    pub success: Option<u64>,
    /// 快照下载地址。注意：此字段可能返回 null，表示取不到有效值。示例值：`https://cos.xx.com/yyy.csv`
    pub cos_url: Option<String>,
}

/// `DescribeSnapshotConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83181>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSnapshotConfigRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeSnapshotConfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83181>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSnapshotConfigResponse {
    /// 解析快照配置
    pub snapshot_config: Option<SnapshotConfig>,
}

/// `DescribeSnapshotListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83180>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSnapshotListRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeSnapshotListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83180>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSnapshotListResponse {
    /// 分页信息
    pub info: Option<SnapshotPageInfo>,
    /// 快照列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub snapshot_list: Vec<SnapshotInfo>,
}

/// `DescribeSnapshotRollbackResultRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83179>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSnapshotRollbackResultRequest {
    /// 域名。示例值：`xxyy.com`
    #[builder(into)]
    pub domain: String,
    /// 快照回滚任务 ID。示例值：`124`
    pub task_id: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`3123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeSnapshotRollbackResultResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83179>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSnapshotRollbackResultResponse {
    /// 快照所属域名。示例值：`xxyy.com`
    pub domain: Option<String>,
    /// 回滚剩余时间（分钟）。示例值：`341`
    pub left_minutes: Option<u64>,
    /// 回滚进度百分比。示例值：`11`
    pub progress: Option<u64>,
    /// 快照 ID。示例值：`DFG335E`
    pub snapshot_id: Option<String>,
    /// 回滚状态。示例值：`waiting`
    pub status: Option<String>,
    /// 快照回滚任务 ID。示例值：`689167`
    pub task_id: Option<u64>,
    /// 成功数量。注意：此字段可能返回 null，表示取不到有效值。示例值：`2`
    pub success: Option<u64>,
    /// 失败数量。注意：此字段可能返回 null，表示取不到有效值。示例值：`0`
    pub failed: Option<u64>,
    /// 总数量。注意：此字段可能返回 null，表示取不到有效值。示例值：`2`
    pub total: Option<u64>,
    /// 失败详细信息。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_record_list: Vec<SnapshotRecord>,
    /// 快照的下载地址。注意：此字段可能返回 null，表示取不到有效值。示例值：`http://cos.xx.com/xxx.csv`
    pub cos_url: Option<String>,
}

/// `DescribeSnapshotRollbackTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83178>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSnapshotRollbackTaskRequest {
    /// 域名。示例值：`xxyy.com`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`3123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeSnapshotRollbackTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83178>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSnapshotRollbackTaskResponse {
    /// 快照所属域名。示例值：`xxyy.com`
    pub domain: Option<String>,
    /// 快照 ID。示例值：`DFG335E`
    pub snapshot_id: Option<String>,
    /// 回滚状态。示例值：`waiting`
    pub status: Option<String>,
    /// 快照回滚任务 ID。示例值：`689168`
    pub task_id: Option<u64>,
    /// 总数量。示例值：`2`
    pub record_count: Option<u64>,
    /// 开始回滚时间。示例值：`2022-09-21 14:37:32`
    pub created_on: Option<String>,
}

/// `DownloadSnapshotRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83177>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DownloadSnapshotRequest {
    /// 域名。示例值：`xxyy.com`
    #[builder(into)]
    pub domain: String,
    /// 快照记录 ID。示例值：`EG34GE`
    #[builder(into)]
    pub snapshot_id: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`3123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DownloadSnapshotResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83177>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DownloadSnapshotResponse {
    /// 快照下载链接。示例值：`https://xx.cos.yy.com/zzz.csv`
    pub cos_url: Option<String>,
}

/// `ModifySnapshotConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83176>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySnapshotConfigRequest {
    /// 域名。示例值：`xxyy.com`
    #[builder(into)]
    pub domain: String,
    /// 备件间隔：空字符串-不备份，half_hour-每半小时，hourly-每小时，daily-每天，monthly-每月。示例值：`daily`
    #[builder(into)]
    pub period: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`3123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `RollbackRecordSnapshotRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83175>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RollbackRecordSnapshotRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 快照 ID。可以通过接口DescribeSnapshotList查询快照 ID。示例值：`BCED853D`
    #[builder(into)]
    pub snapshot_id: String,
    /// 解析记录信息
    #[builder(into)]
    pub record_list: Vec<SnapshotRecord>,
    /// 之前的快照回滚任务 ID。可从RollbackSnapshot接口获取。示例值：`45`
    pub task_id: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `RollbackRecordSnapshotResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83175>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RollbackRecordSnapshotResponse {
    /// 回滚任务 ID。示例值：`23113`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
}

/// `RollbackSnapshotRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83174>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RollbackSnapshotRequest {
    /// 域名。示例值：`xxyy.com`
    #[builder(into)]
    pub domain: String,
    /// 快照记录 ID。示例值：`EG34GE`
    #[builder(into)]
    pub snapshot_id: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`3123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 指定需要回滚的记录
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_list: Option<Vec<SnapshotRecord>>,
}

/// `RollbackSnapshotResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83174>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RollbackSnapshotResponse {
    /// 回滚任务 ID，用来查询回滚状态。示例值：`689169`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub task_id: u64,
}
