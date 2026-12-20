//! 升级任务相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CancelUpgradePlanRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125947>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CancelUpgradePlanRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 升级计划ID
    #[builder(into)]
    pub plan_id: i64,
}

/// 集群发布序列标签
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterRollOutSequenceTag {
    /// 集群ID
    pub cluster_id: Option<String>,
    /// 集群名称
    pub cluster_name: Option<String>,
    /// 集群发布序列标签
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 地域
    pub region: Option<String>,
}

/// `CreateClusterMaintenanceWindowAndExclusionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125946>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterMaintenanceWindowAndExclusionsRequest {
    /// 集群ID，可以从容器服务集群控制台获取（<https://console.cloud.tencent.com/tke2/cluster>）。
    #[builder(into)]
    pub cluster_id: String,
    /// 维护开始时间
    #[builder(into)]
    pub maintenance_time: String,
    /// 维护时长（小时）
    #[builder(into)]
    pub duration: i64,
    /// 维护周期（一周中的哪几天），支持的参数值如下： – MO：周一 – TU：周二 – WE：周三 – TH：周四 – FR：周五 – SA：周六 – SU：周日
    #[builder(into)]
    pub day_of_week: Vec<String>,
    /// 维护排除项
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclusions: Option<Vec<MaintenanceExclusion>>,
}

/// `CreateGlobalMaintenanceWindowAndExclusionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125945>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateGlobalMaintenanceWindowAndExclusionsRequest {
    /// 维护开始时间
    #[builder(into)]
    pub maintenance_time: String,
    /// 维护时长(小时)
    #[builder(into)]
    pub duration: i64,
    /// 维护周期（一周中的哪几天）
    #[builder(into)]
    pub day_of_week: Vec<String>,
    /// 地域
    #[builder(into)]
    pub target_regions: Vec<String>,
    /// 维护排除项
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclusions: Option<Vec<MaintenanceExclusion>>,
}

/// `CreateGlobalMaintenanceWindowAndExclusionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125945>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateGlobalMaintenanceWindowAndExclusionsResponse {
    /// 维护窗口ID
    pub id: Option<i64>,
}

/// `CreateRollOutSequenceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125944>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRollOutSequenceRequest {
    /// 发布序列名称
    #[builder(into)]
    pub name: String,
    /// 发布序列步骤
    #[builder(into)]
    pub sequence_flows: Vec<SequenceFlow>,
    /// 是否启用
    #[builder(into)]
    pub enabled: bool,
}

/// `CreateRollOutSequenceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125944>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRollOutSequenceResponse {
    /// 发布序列ID
    pub id: Option<i64>,
}

/// `DeleteClusterMaintenanceWindowAndExclusionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125943>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClusterMaintenanceWindowAndExclusionRequest {
    /// 集群ID，可以从容器服务控制台计划升级功能集群维护窗口页面获取（<https://console.cloud.tencent.com/tke2/upgrade-plan>）。
    #[builder(into)]
    pub cluster_id: String,
}

/// `DeleteGlobalMaintenanceWindowAndExclusionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125942>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteGlobalMaintenanceWindowAndExclusionRequest {
    /// 全局维护时间窗口ID
    #[builder(into)]
    pub id: i64,
}

/// `DeleteRollOutSequenceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125941>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRollOutSequenceRequest {
    /// 发布序列ID
    #[builder(into)]
    pub id: i64,
}

/// `DescribeClusterMaintenanceWindowAndExclusionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125940>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterMaintenanceWindowAndExclusionsRequest {
    /// 偏移量，默认为0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 最大输出条目数，默认为20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤项
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeClusterMaintenanceWindowAndExclusionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125940>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterMaintenanceWindowAndExclusionsResponse {
    /// 维护时间窗口和排除项
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub maintenance_window_and_exclusions: Vec<MaintenanceWindowAndExclusion>,
    /// 总条目数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeClusterRollOutSequenceTagsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125939>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterRollOutSequenceTagsRequest {
    /// 偏移量，默认为0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 最大输出条目数，默认为20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤项
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeClusterRollOutSequenceTagsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125939>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterRollOutSequenceTagsResponse {
    /// 集群发布序列标签
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cluster_tags: Vec<ClusterRollOutSequenceTag>,
    /// 总条目数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeGlobalMaintenanceWindowAndExclusionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125938>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeGlobalMaintenanceWindowAndExclusionsRequest {
    /// 偏移量，默认为0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 最大输出条目数，默认为20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 筛选项，支持按照以下字段过滤： – "ID"：维护窗口ID，如：10
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeGlobalMaintenanceWindowAndExclusionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125938>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeGlobalMaintenanceWindowAndExclusionsResponse {
    /// 总条目数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 维护时间窗口
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub maintenance_window_and_exclusions: Vec<GlobalMaintenanceWindowAndExclusion>,
}

/// `DescribeRollOutSequencesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125937>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRollOutSequencesRequest {
    /// 偏移量，默认为0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 最大输出条目数，默认为20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeRollOutSequencesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125937>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRollOutSequencesResponse {
    /// 发布序列
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sequences: Vec<RollOutSequence>,
    /// 总条目数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeUpgradeTaskDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125936>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeUpgradeTaskDetailRequest {
    /// 升级任务ID
    #[builder(into)]
    pub id: i64,
    /// 偏移量，默认为0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 最大输出条目数，默认为20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeUpgradeTaskDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125936>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeUpgradeTaskDetailResponse {
    /// 升级计划
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub upgrade_plans: Vec<UpgradePlan>,
    /// 总条目数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeUpgradeTasksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125935>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeUpgradeTasksRequest {
    /// 偏移量，默认为0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 最大输出条目数，默认为20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeUpgradeTasksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125935>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeUpgradeTasksResponse {
    /// 升级任务
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub upgrade_tasks: Vec<UpgradeTask>,
    /// 总条目数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// 全局维护时间窗口和排除项
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GlobalMaintenanceWindowAndExclusion {
    /// 地域
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub target_regions: Vec<String>,
    /// 维护开始时间
    pub maintenance_time: Option<String>,
    /// 维护时长（小时）
    pub duration: Option<i64>,
    /// 维护周期（一周中的哪几天）
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub day_of_week: Vec<String>,
    /// 排除项
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub exclusions: Vec<MaintenanceExclusion>,
    /// 维护窗口ID
    pub id: Option<i64>,
}

/// 维护时间排除项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MaintenanceExclusion {
    /// 维护排除项名称
    #[builder(into)]
    pub name: Option<String>,
    /// 维护排除项开始时间
    #[builder(into)]
    pub start_at: Option<String>,
    /// 维护排除项结束时间
    #[builder(into)]
    pub end_at: Option<String>,
    /// 维护排除项ID
    #[builder(into)]
    pub id: Option<i64>,
}

/// 维护时间窗口和排除项
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MaintenanceWindowAndExclusion {
    /// 维护开始时间
    pub maintenance_time: Option<String>,
    /// 维护时长（小时）
    pub duration: Option<i64>,
    /// 集群ID
    pub cluster_id: Option<String>,
    /// 维护周期（一周中的哪几天）
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub day_of_week: Vec<String>,
    /// 地域
    pub region: Option<String>,
    /// 集群名称
    pub cluster_name: Option<String>,
    /// 集群版本
    pub cluster_version: Option<String>,
    /// 排除项
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub exclusions: Vec<MaintenanceExclusion>,
}

/// `ModifyClusterMaintenanceWindowAndExclusionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125934>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterMaintenanceWindowAndExclusionsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 维护开始时间
    #[builder(into)]
    pub maintenance_time: String,
    /// 维护时长（小时）
    #[builder(into)]
    pub duration: i64,
    /// 维护周期（一周中的哪几天），支持的参数值如下： – MO：周一 – TU：周二 – WE：周三 – TH：周四 – FR：周五 – SA：周六 – SU：周日
    #[builder(into)]
    pub day_of_week: Vec<String>,
    /// 维护排除项
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclusions: Option<Vec<MaintenanceExclusion>>,
}

/// `ModifyClusterRollOutSequenceTagsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125933>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClusterRollOutSequenceTagsRequest {
    /// 集群ID，可以从容器服务集群控制台获取（<https://console.cloud.tencent.com/tke2/cluster>）。
    #[builder(into)]
    pub cluster_id: String,
    /// 集群发布序列标签（为空时表示移除集群标签）。支持以下集群标签： – 标签键："Env"，支持的标签值：\["Test","Pre-Production","Production"\] –
    /// 标签键："Protection-Level"，支持的标签值：\["Low","Medium","High"\]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `ModifyGlobalMaintenanceWindowAndExclusionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125932>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyGlobalMaintenanceWindowAndExclusionsRequest {
    /// 维护窗口ID
    #[builder(into)]
    pub id: i64,
    /// 地域
    #[builder(into)]
    pub target_regions: Vec<String>,
    /// 维护开始时间
    #[builder(into)]
    pub maintenance_time: String,
    /// 维护时长（小时）
    #[builder(into)]
    pub duration: i64,
    /// 维护周期（一周中的哪几天）
    #[builder(into)]
    pub day_of_week: Vec<String>,
    /// 维护排除项
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub exclusions: Option<Vec<MaintenanceExclusion>>,
}

/// `ModifyRollOutSequenceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/125931>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRollOutSequenceRequest {
    /// 发布序列ID
    #[builder(into)]
    pub id: i64,
    /// 发布序列名称
    #[builder(into)]
    pub name: String,
    /// 发布序列步骤
    #[builder(into)]
    pub sequence_flows: Vec<SequenceFlow>,
    /// 是否启用
    #[builder(into)]
    pub enabled: bool,
}

/// 发布序列
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RollOutSequence {
    /// 发布序列名称
    pub name: Option<String>,
    /// 发布序列步骤
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sequence_flows: Vec<SequenceFlow>,
    /// 是否启用
    pub enabled: Option<bool>,
    /// 发布序列ID
    pub id: Option<i64>,
}

/// 发布序列步骤
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SequenceFlow {
    /// 发布序列步骤标签
    #[builder(into)]
    pub tags: Option<Vec<SequenceTag>>,
    /// 等待时间（秒）
    #[builder(into)]
    pub soak_time: Option<i64>,
}

/// 发布序列标签
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SequenceTag {
    /// 标签键
    #[builder(into)]
    pub key: Option<String>,
    /// 标签值
    #[builder(into)]
    pub value: Option<Vec<String>>,
}

/// 升级计划
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradePlan {
    /// 升级计划ID
    pub id: Option<i64>,
    /// 集群ID
    pub cluster_id: Option<String>,
    /// 集群名称
    pub cluster_name: Option<String>,
    /// 集群地域
    pub region: Option<String>,
    /// 预计开始时间
    pub planed_start_at: Option<String>,
    /// 升级开始时间
    pub upgrade_start_at: Option<String>,
    /// 升级结束时间
    pub upgrade_end_at: Option<String>,
    /// 升级状态，包括以下状态值： – Pending：等待中 – Processing：升级配置处理中 – Running：升级中 – Succeed：升级成功 – Failed：升级失败 –
    /// Cancelled：已取消
    pub status: Option<String>,
    /// 原因
    pub reason: Option<String>,
}

/// 升级任务
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradeTask {
    /// 任务ID
    pub id: Option<i64>,
    /// 任务名称
    pub name: Option<String>,
    /// 组件名称
    pub component: Option<String>,
    /// 关联资源
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub related_resources: Vec<String>,
    /// 升级影响
    pub upgrade_impact: Option<String>,
    /// 预计开始时间
    pub planed_start_at: Option<String>,
    /// 创建时间
    pub created_at: Option<String>,
}
