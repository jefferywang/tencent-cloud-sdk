//! 集群巡检相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeClusterInspectionResultsOverviewRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/91059>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterInspectionResultsOverviewRequest {
    /// Array of String 目标集群列表，为空查询用户所有集群
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_ids: Option<Vec<String>>,
    /// 聚合字段信息，概览结果按照 GroupBy 信息聚合后返回，可选参数： catalogue.first：按一级分类聚合 catalogue.second：按二级分类聚合
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_by: Option<Vec<String>>,
}

/// `DescribeClusterInspectionResultsOverviewResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/91059>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterInspectionResultsOverviewResponse {
    /// 诊断结果统计
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub statistics: Vec<KubeJarvisStateStatistic>,
    /// 诊断结果概览
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub diagnostics: Vec<KubeJarvisStateDiagnosticOverview>,
    /// 集群诊断结果概览
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub inspection_overview: Vec<KubeJarvisStateInspectionOverview>,
}

/// 集群巡检诊断的默认目录类型
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KubeJarvisStateCatalogue {
    /// 目录级别，支持参数： first：一级目录 second：二级目录
    pub catalogue_level: Option<String>,
    /// 目录名
    pub catalogue_name: Option<String>,
}

/// 集群巡检诊断结果
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KubeJarvisStateDiagnostic {
    /// 诊断开始时间
    pub start_time: Option<String>,
    /// 诊断结束时间
    pub end_time: Option<String>,
    /// 诊断目录
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub catalogues: Vec<KubeJarvisStateCatalogue>,
    /// 诊断类型
    pub r#type: Option<String>,
    /// 诊断名称
    pub name: Option<String>,
    /// 诊断描述
    pub desc: Option<String>,
    /// 诊断结果列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub results: Vec<KubeJarvisStateResultsItem>,
    /// 诊断结果统计
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub statistics: Vec<KubeJarvisStateStatistic>,
}

/// 集群巡检诊断概览
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KubeJarvisStateDiagnosticOverview {
    /// 诊断目录
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub catalogues: Vec<KubeJarvisStateCatalogue>,
    /// 诊断结果统计
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub statistics: Vec<KubeJarvisStateStatistic>,
}

/// 集群巡检检查结果概览
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KubeJarvisStateInspectionOverview {
    /// 集群ID
    pub cluster_id: Option<String>,
    /// 诊断结果统计
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub statistics: Vec<KubeJarvisStateStatistic>,
    /// 诊断结果详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub diagnostics: Vec<KubeJarvisStateDiagnosticOverview>,
}

/// 集群巡检检查结果
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KubeJarvisStateInspectionResult {
    /// 集群ID
    pub cluster_id: Option<String>,
    /// 诊断开始时间
    pub start_time: Option<String>,
    /// 诊断结束时间
    pub end_time: Option<String>,
    /// 诊断结果统计
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub statistics: Vec<KubeJarvisStateStatistic>,
    /// 诊断结果详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub diagnostics: Vec<KubeJarvisStateDiagnostic>,
    /// 查询巡检报告相关报错
    pub error: Option<String>,
}

/// 集群巡检结果历史列表
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KubeJarvisStateInspectionResultsItem {
    /// 巡检结果名称
    pub name: Option<String>,
    /// 诊断结果统计
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub statistics: Vec<KubeJarvisStateStatistic>,
    /// 诊断数据开始时间
    pub start_time: Option<String>,
    /// 诊断数据结束时间
    pub end_time: Option<String>,
}

/// 集群巡检诊断对象信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KubeJarvisStateResultObjInfo {
    /// 对象属性名称
    pub property_name: Option<String>,
    /// 对象属性值
    pub property_value: Option<String>,
}

/// 集群巡检诊断结果详情信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KubeJarvisStateResultsItem {
    /// 诊断结果级别
    pub level: Option<String>,
    /// 诊断对象名
    pub obj_name: Option<String>,
    /// 诊断对象信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub obj_info: Vec<KubeJarvisStateResultObjInfo>,
    /// 诊断项标题
    pub title: Option<String>,
    /// 诊断项描述
    pub desc: Option<String>,
    /// 诊断建议
    pub proposal: Option<String>,
    /// 诊断建议文档链接
    pub proposal_doc_url: Option<String>,
    /// 诊断建议文档名称
    pub proposal_doc_name: Option<String>,
}

/// 集群巡检统计结果
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KubeJarvisStateStatistic {
    /// 诊断结果的健康水平，健康水平取值： serious：高风险 risk：中风险 warn：低风险 good：健康 failed：诊断流程异常
    pub healthy_level: Option<String>,
    /// 诊断结果的统计
    pub count: Option<i64>,
}

/// `ListClusterInspectionResultsItemsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/91057>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ListClusterInspectionResultsItemsRequest {
    /// 目标集群ID 取值可参考： [查询TKE集群列表](https://cloud.tencent.com/document/api/457/31862)
    #[builder(into)]
    pub cluster_id: String,
    /// 查询历史结果的开始时间，Unix时间戳
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 查询历史结果的结束时间，默认当前距离开始时间3天，Unix时间戳
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
}

/// `ListClusterInspectionResultsItemsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/91057>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ListClusterInspectionResultsItemsResponse {
    /// 巡检结果历史列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub inspection_results_items: Vec<KubeJarvisStateInspectionResultsItem>,
}

/// `ListClusterInspectionResultsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/91058>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ListClusterInspectionResultsRequest {
    /// 目标集群列表，为空查询用户所有集群
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_ids: Option<Vec<String>>,
    /// 隐藏的字段信息，为了减少无效的字段返回，隐藏字段不会在返回值中返回。可选值：results
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hide: Option<Vec<String>>,
    /// 指定查询结果的报告名称，默认查询最新的每个集群只查询最新的一条
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
}

/// `ListClusterInspectionResultsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/91058>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ListClusterInspectionResultsResponse {
    /// 集群诊断结果列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub inspection_results: Vec<KubeJarvisStateInspectionResult>,
}
