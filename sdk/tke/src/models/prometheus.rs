//! 云原生监控相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreatePrometheusAlertPolicyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73918>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePrometheusAlertPolicyRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 告警配置
    #[builder(into)]
    pub alert_rule: PrometheusAlertPolicyItem,
}

/// `CreatePrometheusAlertPolicyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73918>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreatePrometheusAlertPolicyResponse {
    /// 告警id
    pub id: Option<String>,
}

/// `CreatePrometheusAlertRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59328>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePrometheusAlertRuleRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 告警配置
    #[builder(into)]
    pub alert_rule: PrometheusAlertRuleDetail,
}

/// `CreatePrometheusAlertRuleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59328>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreatePrometheusAlertRuleResponse {
    /// 告警id
    pub id: Option<String>,
}

/// `CreatePrometheusClusterAgentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76247>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePrometheusClusterAgentRequest {
    /// 实例ID
    #[builder(into)]
    pub instance_id: String,
    /// agent列表
    #[builder(into)]
    pub agents: Vec<PrometheusClusterAgentBasic>,
}

/// `CreatePrometheusConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76241>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePrometheusConfigRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 集群类型
    #[builder(into)]
    pub cluster_type: String,
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// ServiceMonitors配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_monitors: Option<Vec<PrometheusConfigItem>>,
    /// PodMonitors配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub pod_monitors: Option<Vec<PrometheusConfigItem>>,
    /// prometheus原生Job配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub raw_jobs: Option<Vec<PrometheusConfigItem>>,
    /// Probe 配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub probes: Option<Vec<PrometheusConfigItem>>,
}

/// `CreatePrometheusDashboardRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49282>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePrometheusDashboardRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 面板组名称
    #[builder(into)]
    pub dashboard_name: String,
    /// 面板列表 每一项是一个grafana dashboard的json定义
    #[builder(into)]
    pub contents: Vec<String>,
}

/// `CreatePrometheusGlobalNotificationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74076>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePrometheusGlobalNotificationRequest {
    /// 实例ID
    #[builder(into)]
    pub instance_id: String,
    /// 告警通知渠道
    #[builder(into)]
    pub notification: PrometheusNotificationItem,
}

/// `CreatePrometheusGlobalNotificationResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74076>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreatePrometheusGlobalNotificationResponse {
    /// 全局告警通知渠道ID
    pub id: Option<String>,
}

/// `CreatePrometheusRecordRuleYamlRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76240>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePrometheusRecordRuleYamlRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// yaml的内容
    #[builder(into)]
    pub content: String,
}

/// `CreatePrometheusTempRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73917>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePrometheusTempRequest {
    /// 模板设置
    #[builder(into)]
    pub template: PrometheusTemp,
}

/// `CreatePrometheusTempResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73917>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreatePrometheusTempResponse {
    /// 模板Id
    pub template_id: Option<String>,
}

/// `CreatePrometheusTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51024>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePrometheusTemplateRequest {
    /// 模板设置
    #[builder(into)]
    pub template: PrometheusTemplate,
}

/// `CreatePrometheusTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51024>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreatePrometheusTemplateResponse {
    /// 模板Id
    pub template_id: Option<String>,
}

/// `DeletePrometheusAlertPolicyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73916>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeletePrometheusAlertPolicyRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 告警策略id列表
    #[builder(into)]
    pub alert_ids: Vec<String>,
    /// 告警策略名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub names: Option<Vec<String>>,
}

/// `DeletePrometheusAlertRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59327>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeletePrometheusAlertRuleRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 告警规则id列表
    #[builder(into)]
    pub alert_ids: Vec<String>,
}

/// `DeletePrometheusClusterAgentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76246>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeletePrometheusClusterAgentRequest {
    /// agent列表
    #[builder(into)]
    pub agents: Vec<PrometheusAgentInfo>,
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 在7天可回收期间，强制解除绑定
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force: Option<bool>,
}

/// `DeletePrometheusConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76239>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeletePrometheusConfigRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 集群类型
    #[builder(into)]
    pub cluster_type: String,
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 要删除的ServiceMonitor名字列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_monitors: Option<Vec<String>>,
    /// 要删除的PodMonitor名字列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub pod_monitors: Option<Vec<String>>,
    /// 要删除的RawJobs名字列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub raw_jobs: Option<Vec<String>>,
    /// 要删除的Probe名字列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub probes: Option<Vec<String>>,
}

/// `DeletePrometheusRecordRuleYamlRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76238>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeletePrometheusRecordRuleYamlRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 聚合规则列表
    #[builder(into)]
    pub names: Vec<String>,
}

/// `DeletePrometheusTempRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73915>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeletePrometheusTempRequest {
    /// 模板id
    #[builder(into)]
    pub template_id: String,
}

/// `DeletePrometheusTempSyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73914>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeletePrometheusTempSyncRequest {
    /// 模板id
    #[builder(into)]
    pub template_id: String,
    /// 取消同步的对象列表
    #[builder(into)]
    pub targets: Vec<PrometheusTemplateSyncTarget>,
}

/// `DeletePrometheusTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51023>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeletePrometheusTemplateRequest {
    /// 模板id
    #[builder(into)]
    pub template_id: String,
}

/// `DeletePrometheusTemplateSyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51022>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeletePrometheusTemplateSyncRequest {
    /// 模板id
    #[builder(into)]
    pub template_id: String,
    /// 取消同步的对象列表
    #[builder(into)]
    pub targets: Vec<PrometheusTemplateSyncTarget>,
}

/// `DescribePrometheusAgentInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49281>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusAgentInstancesRequest {
    /// 集群id 可以是tke, eks, edge的集群id
    #[builder(into)]
    pub cluster_id: String,
}

/// `DescribePrometheusAgentInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/49281>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusAgentInstancesResponse {
    /// 关联该集群的实例列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instances: Vec<String>,
}

/// `DescribePrometheusAgentsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51021>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusAgentsRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 用于分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 用于分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribePrometheusAgentsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51021>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusAgentsResponse {
    /// 被关联集群信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub agents: Vec<PrometheusAgentOverview>,
    /// 被关联集群总量
    pub total: Option<u64>,
}

/// `DescribePrometheusAlertHistoryRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/53194>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusAlertHistoryRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 告警名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 开始时间
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
    /// label集合
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub labels: Option<String>,
    /// 分片
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分片
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribePrometheusAlertHistoryResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/53194>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusAlertHistoryResponse {
    /// 告警历史
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<PrometheusAlertHistoryItem>,
    /// 总数
    pub total: Option<u64>,
}

/// `DescribePrometheusAlertPolicyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73913>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusAlertPolicyRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤 支持ID，Name
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribePrometheusAlertPolicyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73913>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusAlertPolicyResponse {
    /// 告警详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alert_rules: Vec<PrometheusAlertPolicyItem>,
    /// 总数
    pub total: Option<u64>,
}

/// `DescribePrometheusAlertRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51020>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusAlertRuleRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤 支持ID，Name
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribePrometheusAlertRuleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51020>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusAlertRuleResponse {
    /// 告警详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alert_rules: Vec<PrometheusAlertRuleDetail>,
    /// 总数
    pub total: Option<u64>,
}

/// `DescribePrometheusClusterAgentsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73912>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusClusterAgentsRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 用于分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 用于分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribePrometheusClusterAgentsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73912>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusClusterAgentsResponse {
    /// 被关联集群信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub agents: Vec<PrometheusAgentOverview>,
    /// 被关联集群总量
    pub total: Option<u64>,
}

/// `DescribePrometheusConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76237>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusConfigRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 集群类型
    #[builder(into)]
    pub cluster_type: String,
}

/// `DescribePrometheusConfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76237>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusConfigResponse {
    /// 全局配置
    pub config: Option<String>,
    /// ServiceMonitor配置
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub service_monitors: Vec<PrometheusConfigItem>,
    /// PodMonitor配置
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pod_monitors: Vec<PrometheusConfigItem>,
    /// 原生Job
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub raw_jobs: Vec<PrometheusConfigItem>,
    /// Probe配置
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub probes: Vec<PrometheusConfigItem>,
}

/// `DescribePrometheusGlobalConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76245>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusGlobalConfigRequest {
    /// 实例级别抓取配置
    #[builder(into)]
    pub instance_id: String,
    /// 是否禁用统计
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_statistics: Option<bool>,
}

/// `DescribePrometheusGlobalConfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76245>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusGlobalConfigResponse {
    /// 配置内容
    pub config: Option<String>,
    /// ServiceMonitors列表以及对应targets信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub service_monitors: Vec<PrometheusConfigItem>,
    /// PodMonitors列表以及对应targets信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pod_monitors: Vec<PrometheusConfigItem>,
    /// RawJobs列表以及对应targets信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub raw_jobs: Vec<PrometheusConfigItem>,
}

/// `DescribePrometheusGlobalNotificationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74075>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusGlobalNotificationRequest {
    /// 实例ID
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribePrometheusGlobalNotificationResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74075>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusGlobalNotificationResponse {
    /// 全局告警通知渠道
    pub notification: Option<PrometheusNotificationItem>,
}

/// `DescribePrometheusInstanceInitStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76244>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusInstanceInitStatusRequest {
    /// 实例ID
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribePrometheusInstanceInitStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76244>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusInstanceInitStatusResponse {
    /// 实例初始化状态，取值： uninitialized 未初始化 initializing 初始化中 running 初始化完成，运行中
    pub status: Option<String>,
    /// 初始化任务步骤
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub steps: Vec<TaskStepInfo>,
    /// 实例eks集群ID
    pub eks_cluster_id: Option<String>,
}

/// `DescribePrometheusInstanceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59326>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusInstanceRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribePrometheusInstanceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59326>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusInstanceResponse {
    /// 实例id
    pub instance_id: Option<String>,
    /// 实例名称
    pub name: Option<String>,
    /// 私有网络id
    pub vpc_id: Option<String>,
    /// 子网id
    pub subnet_id: Option<String>,
    /// cos桶名称
    pub cos_bucket: Option<String>,
    /// 数据查询地址
    pub query_address: Option<String>,
    /// 实例中grafana相关的信息
    pub grafana: Option<PrometheusGrafanaInfo>,
    /// 用户自定义alertmanager
    pub alert_manager_url: Option<String>,
}

/// `DescribePrometheusInstancesOverviewRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73911>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusInstancesOverviewRequest {
    /// 用于分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 用于分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤实例，目前支持： ID: 通过实例ID来过滤 Name: 通过实例名称来过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribePrometheusInstancesOverviewResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73911>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusInstancesOverviewResponse {
    /// 实例列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instances: Vec<PrometheusInstancesOverview>,
    /// 实例总数
    pub total: Option<u64>,
}

/// `DescribePrometheusOverviewsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51019>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusOverviewsRequest {
    /// 用于分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 用于分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤实例，目前支持： ID: 通过实例ID来过滤 Name: 通过实例名称来过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribePrometheusOverviewsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51019>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusOverviewsResponse {
    /// 实例列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instances: Vec<PrometheusInstanceOverview>,
    /// 实例总数
    pub total: Option<u64>,
}

/// `DescribePrometheusRecordRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73910>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusRecordRulesRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribePrometheusRecordRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73910>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusRecordRulesResponse {
    /// 聚合规则
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub records: Vec<PrometheusRecordRuleYamlItem>,
    /// 总数
    pub total: Option<u64>,
}

/// `DescribePrometheusTargetsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51018>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusTargetsRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 集群类型
    #[builder(into)]
    pub cluster_type: String,
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 过滤条件，当前支持 Name=state Value=up, down, unknown
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribePrometheusTargetsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51018>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusTargetsResponse {
    /// 所有Job的targets信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub jobs: Vec<PrometheusJobTargets>,
}

/// `DescribePrometheusTempRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73909>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusTempRequest {
    /// 模糊过滤条件，支持 Level 按模板级别过滤 Name 按名称过滤 Describe 按描述过滤 ID 按templateId过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页偏移
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 总数限制
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribePrometheusTempResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73909>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusTempResponse {
    /// 模板列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub templates: Vec<PrometheusTemp>,
    /// 总数
    pub total: Option<u64>,
}

/// `DescribePrometheusTempSyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73908>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusTempSyncRequest {
    /// 模板ID
    #[builder(into)]
    pub template_id: String,
}

/// `DescribePrometheusTempSyncResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73908>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusTempSyncResponse {
    /// 同步目标详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub targets: Vec<PrometheusTemplateSyncTarget>,
}

/// `DescribePrometheusTemplateSyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51017>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusTemplateSyncRequest {
    /// 模板ID
    #[builder(into)]
    pub template_id: String,
}

/// `DescribePrometheusTemplateSyncResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51017>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusTemplateSyncResponse {
    /// 同步目标详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub targets: Vec<PrometheusTemplateSyncTarget>,
}

/// `DescribePrometheusTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51016>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrometheusTemplatesRequest {
    /// 模糊过滤条件，支持 Level 按模板级别过滤 Name 按名称过滤 Describe 按描述过滤 ID 按templateId过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页偏移
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 总数限制
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribePrometheusTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51016>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrometheusTemplatesResponse {
    /// 模板列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub templates: Vec<PrometheusTemplate>,
    /// 总数
    pub total: Option<u64>,
}

/// `ModifyPrometheusAgentExternalLabelsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76243>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPrometheusAgentExternalLabelsRequest {
    /// 实例ID
    #[builder(into)]
    pub instance_id: String,
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 新的external_labels
    #[builder(into)]
    pub external_labels: Vec<Label>,
}

/// `ModifyPrometheusAlertPolicyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73907>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPrometheusAlertPolicyRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 告警配置
    #[builder(into)]
    pub alert_rule: PrometheusAlertPolicyItem,
}

/// `ModifyPrometheusAlertRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59325>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPrometheusAlertRuleRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 告警配置
    #[builder(into)]
    pub alert_rule: PrometheusAlertRuleDetail,
}

/// `ModifyPrometheusConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76236>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPrometheusConfigRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 集群类型
    #[builder(into)]
    pub cluster_type: String,
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// ServiceMonitors配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_monitors: Option<Vec<PrometheusConfigItem>>,
    /// PodMonitors配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub pod_monitors: Option<Vec<PrometheusConfigItem>>,
    /// prometheus原生Job配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub raw_jobs: Option<Vec<PrometheusConfigItem>>,
    /// Probes 配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub probes: Option<Vec<PrometheusConfigItem>>,
}

/// `ModifyPrometheusGlobalNotificationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74074>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPrometheusGlobalNotificationRequest {
    /// 实例ID
    #[builder(into)]
    pub instance_id: String,
    /// 告警通知渠道
    #[builder(into)]
    pub notification: PrometheusNotificationItem,
}

/// `ModifyPrometheusRecordRuleYamlRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76235>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPrometheusRecordRuleYamlRequest {
    /// 实例id
    #[builder(into)]
    pub instance_id: String,
    /// 聚合实例名称
    #[builder(into)]
    pub name: String,
    /// 新的内容
    #[builder(into)]
    pub content: String,
}

/// `ModifyPrometheusTempRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/74013>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPrometheusTempRequest {
    /// 模板ID
    #[builder(into)]
    pub template_id: String,
    /// 修改内容
    #[builder(into)]
    pub template: PrometheusTempModify,
}

/// `ModifyPrometheusTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51015>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPrometheusTemplateRequest {
    /// 模板ID
    #[builder(into)]
    pub template_id: String,
    /// 修改内容
    #[builder(into)]
    pub template: PrometheusTemplateModify,
}

/// 托管Prometheus agent信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusAgentInfo {
    /// 集群类型
    #[builder(into)]
    pub cluster_type: Option<String>,
    /// 集群id
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 备注
    #[builder(into)]
    pub describe: Option<String>,
    /// 集群所在地域
    #[builder(into)]
    pub region: Option<String>,
}

/// 托管prometheus agent概览
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusAgentOverview {
    /// 集群类型
    pub cluster_type: Option<String>,
    /// 集群id
    pub cluster_id: Option<String>,
    /// agent状态 normal = 正常 abnormal = 异常
    pub status: Option<String>,
    /// 集群名称
    pub cluster_name: Option<String>,
    /// 额外labels 本集群的所有指标都会带上这几个label
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub external_labels: Vec<Label>,
    /// 集群所在地域
    pub region: Option<String>,
    /// 集群所在VPC ID
    pub vpc_id: Option<String>,
    /// 记录关联等操作的失败信息
    pub failed_reason: Option<String>,
}

/// prometheus告警历史
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusAlertHistoryItem {
    /// 告警名称
    pub rule_name: Option<String>,
    /// 告警开始时间
    pub start_time: Option<String>,
    /// 告警内容
    pub content: Option<String>,
    /// 告警状态
    pub state: Option<String>,
    /// 触发的规则名称
    pub rule_item: Option<String>,
    /// 告警渠道的id
    pub topic_id: Option<String>,
    /// 告警渠道的名称
    pub topic_name: Option<String>,
}

/// 告警渠道使用自建alertmanager的配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusAlertManagerConfig {
    /// alertmanager url
    #[builder(into)]
    pub url: Option<String>,
    /// alertmanager部署所在集群类型
    #[builder(into)]
    pub cluster_type: Option<String>,
    /// alertmanager部署所在集群ID
    #[builder(into)]
    pub cluster_id: Option<String>,
}

/// 托管prometheus告警策略实例
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusAlertPolicyItem {
    /// 策略名称
    #[builder(into)]
    pub name: Option<String>,
    /// 规则列表
    #[builder(into)]
    pub rules: Option<Vec<PrometheusAlertRule>>,
    /// 告警策略 id
    #[builder(into)]
    pub id: Option<String>,
    /// 如果该告警来自模板下发，则TemplateId为模板id
    #[builder(into)]
    pub template_id: Option<String>,
    /// 告警渠道，模板中使用可能返回null
    #[builder(into)]
    pub notification: Option<PrometheusNotificationItem>,
    /// 最后修改时间
    #[builder(into)]
    pub updated_at: Option<String>,
    /// 如果告警策略来源于用户集群CRD资源定义，则ClusterId为所属集群ID
    #[builder(into)]
    pub cluster_id: Option<String>,
}

/// Prometheus告警规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusAlertRule {
    /// 规则名称
    #[builder(into)]
    pub name: Option<String>,
    /// prometheus语句
    #[builder(into)]
    pub rule: Option<String>,
    /// 额外标签
    #[builder(into)]
    pub labels: Option<Vec<Label>>,
    /// 告警发送模板
    #[builder(into)]
    pub template: Option<String>,
    /// 持续时间
    pub r#for: Option<String>,
    /// 该条规则的描述信息
    #[builder(into)]
    pub describe: Option<String>,
    /// 参考prometheus rule中的annotations
    #[builder(into)]
    pub annotations: Option<Vec<Label>>,
    /// 告警规则状态
    #[builder(into)]
    pub rule_state: Option<i64>,
}

/// 托管prometheus告警配置实例
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusAlertRuleDetail {
    /// 规则名称
    #[builder(into)]
    pub name: Option<String>,
    /// 规则列表
    #[builder(into)]
    pub rules: Option<Vec<PrometheusAlertRule>>,
    /// 最后修改时间
    #[builder(into)]
    pub updated_at: Option<String>,
    /// 告警渠道
    #[builder(into)]
    pub notification: Option<PrometheusNotification>,
    /// 告警 id
    #[builder(into)]
    pub id: Option<String>,
    /// 如果该告警来至模板下发，则TemplateId为模板id
    #[builder(into)]
    pub template_id: Option<String>,
    /// 计算周期
    #[builder(into)]
    pub interval: Option<String>,
}

/// 与云监控融合托管prometheus实例，关联集群基础信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusClusterAgentBasic {
    /// 地域
    #[builder(into)]
    pub region: Option<String>,
    /// 集群类型
    #[builder(into)]
    pub cluster_type: Option<String>,
    /// 集群ID
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 是否开启公网CLB
    #[builder(into)]
    pub enable_external: Option<bool>,
    /// 集群内部署组件的pod配置
    #[builder(into)]
    pub in_cluster_pod_config: Option<PrometheusClusterAgentPodConfig>,
    /// 该集群采集的所有指标都会带上这些labels
    #[builder(into)]
    pub external_labels: Option<Vec<Label>>,
    /// 是否安装默认采集配置
    #[builder(into)]
    pub not_install_basic_scrape: Option<bool>,
    /// 是否采集指标，true代表drop所有指标，false代表采集默认指标
    #[builder(into)]
    pub not_scrape: Option<bool>,
}

/// 关联集群时在集群内部署组件的pod额外配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusClusterAgentPodConfig {
    /// 是否使用HostNetWork
    #[builder(into)]
    pub host_net: Option<bool>,
    /// 指定pod运行节点
    #[builder(into)]
    pub node_selector: Option<Vec<Label>>,
    /// 容忍污点
    #[builder(into)]
    pub tolerations: Option<Vec<Toleration>>,
}

/// prometheus配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusConfigItem {
    /// 名称
    #[builder(into)]
    pub name: Option<String>,
    /// 配置内容
    #[builder(into)]
    pub config: Option<String>,
    /// 用于出参，如果该配置来至模板，则为模板id
    #[builder(into)]
    pub template_id: Option<String>,
}

/// 托管prometheus中grafana的信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusGrafanaInfo {
    /// 是否启用
    pub enabled: Option<bool>,
    /// 域名，只有开启外网访问才有效果
    pub domain: Option<String>,
    /// 内网地址，或者外网地址
    pub address: Option<String>,
    /// 是否开启了外网访问 close = 未开启外网访问 opening = 正在开启外网访问 open = 已开启外网访问
    pub internet: Option<String>,
    /// grafana管理员用户名
    pub admin_user: Option<String>,
}

/// 托管prometheus实例概览
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusInstanceOverview {
    /// 实例id
    pub instance_id: Option<String>,
    /// 实例名称
    pub name: Option<String>,
    /// 实例vpcId
    pub vpc_id: Option<String>,
    /// 实例子网Id
    pub subnet_id: Option<String>,
    /// 实例当前的状态 prepare_env = 初始化环境 install_suit = 安装组件 running = 运行中
    pub status: Option<String>,
    /// COS桶存储
    pub cos_bucket: Option<String>,
    /// grafana默认地址，如果开启外网访问得为域名，否则为内网地址
    pub grafana_url: Option<String>,
    /// 关联集群总数
    pub bound_total: Option<u64>,
    /// 运行正常的集群数
    pub bound_normal: Option<u64>,
}

/// 托管prometheusV2实例概览
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusInstancesOverview {
    /// 实例ID
    pub instance_id: Option<String>,
    /// 实例名
    pub instance_name: Option<String>,
    /// VPC ID
    pub vpc_id: Option<String>,
    /// 子网ID
    pub subnet_id: Option<String>,
    /// 运行状态（1:正在创建；2:运行中；3:异常；4:重启中；5:销毁中； 6:已停机； 7: 已删除）
    pub instance_status: Option<i64>,
    /// 计费状态（1:正常；2:过期; 3:销毁; 4:分配中; 5:分配失败）
    pub charge_status: Option<i64>,
    /// 是否开启 Grafana（0:不开启，1:开启）
    pub enable_grafana: Option<i64>,
    /// Grafana 面板 URL
    pub grafana_url: Option<String>,
    /// 实例付费类型（1:试用版；2:预付费）
    pub instance_charge_type: Option<i64>,
    /// 规格名称
    pub spec_name: Option<String>,
    /// 存储周期
    pub data_retention_time: Option<i64>,
    /// 购买的实例过期时间
    pub expire_time: Option<String>,
    /// 自动续费标记(0:不自动续费；1:开启自动续费；2:禁止自动续费；-1:无效)
    pub auto_renew_flag: Option<i64>,
    /// 绑定集群总数
    pub bound_total: Option<i64>,
    /// 绑定集群正常状态总数
    pub bound_normal: Option<i64>,
}

/// prometheus一个job的targets
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusJobTargets {
    /// 该Job的targets列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub targets: Vec<PrometheusTarget>,
    /// job的名称
    pub job_name: Option<String>,
    /// targets总数
    pub total: Option<u64>,
    /// 健康的target总数
    pub up: Option<u64>,
}

/// amp告警渠道配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusNotification {
    /// 是否启用
    #[builder(into)]
    pub enabled: Option<bool>,
    /// 收敛时间
    #[builder(into)]
    pub repeat_interval: Option<String>,
    /// 生效起始时间
    #[builder(into)]
    pub time_range_start: Option<String>,
    /// 生效结束时间
    #[builder(into)]
    pub time_range_end: Option<String>,
    /// 告警通知方式。目前有SMS、EMAIL、CALL、WECHAT方式。 分别代表：短信、邮件、电话、微信
    #[builder(into)]
    pub notify_way: Option<Vec<String>>,
    /// 告警接收组（用户组）
    #[builder(into)]
    pub receiver_groups: Option<Vec<u64>>,
    /// 电话告警顺序。 注：NotifyWay选择CALL，采用该参数。
    #[builder(into)]
    pub phone_notify_order: Option<Vec<u64>>,
    /// 电话告警次数。 注：NotifyWay选择CALL，采用该参数。
    #[builder(into)]
    pub phone_circle_times: Option<i64>,
    /// 电话告警轮内间隔。单位：秒 注：NotifyWay选择CALL，采用该参数。
    #[builder(into)]
    pub phone_inner_interval: Option<i64>,
    /// 电话告警轮外间隔。单位：秒 注：NotifyWay选择CALL，采用该参数。
    #[builder(into)]
    pub phone_circle_interval: Option<i64>,
    /// 电话告警触达通知 注：NotifyWay选择CALL，采用该参数。
    #[builder(into)]
    pub phone_arrive_notice: Option<bool>,
    /// 通道类型，默认为amp，支持以下 amp webhook
    pub r#type: Option<String>,
    /// 如果Type为webhook, 则该字段为必填项
    #[builder(into)]
    pub web_hook: Option<String>,
}

/// 告警通知渠道配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusNotificationItem {
    /// 是否启用
    #[builder(into)]
    pub enabled: Option<bool>,
    /// 通道类型，默认为amp，支持以下 amp webhook alertmanager
    pub r#type: Option<String>,
    /// 如果Type为webhook, 则该字段为必填项
    #[builder(into)]
    pub web_hook: Option<String>,
    /// 如果Type为alertmanager, 则该字段为必填项
    #[builder(into)]
    pub alert_manager: Option<PrometheusAlertManagerConfig>,
    /// 收敛时间
    #[builder(into)]
    pub repeat_interval: Option<String>,
    /// 生效起始时间
    #[builder(into)]
    pub time_range_start: Option<String>,
    /// 生效结束时间
    #[builder(into)]
    pub time_range_end: Option<String>,
    /// 告警通知方式。目前有SMS、EMAIL、CALL、WECHAT方式。
    #[builder(into)]
    pub notify_way: Option<Vec<String>>,
    /// 告警接收组（用户组）
    #[builder(into)]
    pub receiver_groups: Option<Vec<String>>,
    /// 电话告警顺序。 注：NotifyWay选择CALL，采用该参数。
    #[builder(into)]
    pub phone_notify_order: Option<Vec<u64>>,
    /// 电话告警次数。 注：NotifyWay选择CALL，采用该参数。
    #[builder(into)]
    pub phone_circle_times: Option<i64>,
    /// 电话告警轮内间隔。单位：秒 注：NotifyWay选择CALL，采用该参数。
    #[builder(into)]
    pub phone_inner_interval: Option<i64>,
    /// 电话告警轮外间隔。单位：秒 注：NotifyWay选择CALL，采用该参数。
    #[builder(into)]
    pub phone_circle_interval: Option<i64>,
    /// 电话告警触达通知 注：NotifyWay选择CALL，采用该参数。
    #[builder(into)]
    pub phone_arrive_notice: Option<bool>,
}

/// prometheus聚合规则实例详情，包含所属集群ID
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusRecordRuleYamlItem {
    /// 实例名称
    pub name: Option<String>,
    /// 最近更新时间
    pub update_time: Option<String>,
    /// Yaml内容
    pub template_id: Option<String>,
    /// 如果该聚合规则来至模板，则TemplateId为模板id
    pub content: Option<String>,
    /// 该聚合规则如果来源于用户集群crd资源定义，则ClusterId为所属集群ID
    pub cluster_id: Option<String>,
}

/// prometheus一个抓取目标的信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusTarget {
    /// 抓取目标的URL
    pub url: Option<String>,
    /// target当前状态,当前支持 up = 健康 down = 不健康 unknown = 未知
    pub state: Option<String>,
    /// target的元label
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub labels: Vec<Label>,
    /// 上一次抓取的时间
    pub last_scrape: Option<String>,
    /// 上一次抓取的耗时，单位是s
    pub scrape_duration: Option<f64>,
    /// 上一次抓取如果错误，该字段存储错误信息
    pub error: Option<String>,
}

/// 模板实例
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusTemp {
    /// 模板名称
    #[builder(into)]
    pub name: Option<String>,
    /// 模板维度，支持以下类型 instance 实例级别 cluster 集群级别
    #[builder(into)]
    pub level: Option<String>,
    /// 模板描述
    #[builder(into)]
    pub describe: Option<String>,
    /// 当Level为instance时有效， 模板中的聚合规则列表
    #[builder(into)]
    pub record_rules: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的ServiceMonitor规则列表
    #[builder(into)]
    pub service_monitors: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的PodMonitors规则列表
    #[builder(into)]
    pub pod_monitors: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的RawJobs规则列表
    #[builder(into)]
    pub raw_jobs: Option<Vec<PrometheusConfigItem>>,
    /// 模板的ID, 用于出参
    #[builder(into)]
    pub template_id: Option<String>,
    /// 最近更新时间，用于出参
    #[builder(into)]
    pub update_time: Option<String>,
    /// 当前版本，用于出参
    #[builder(into)]
    pub version: Option<String>,
    /// 是否系统提供的默认模板，用于出参
    #[builder(into)]
    pub is_default: Option<bool>,
    /// 当Level为instance时有效， 模板中的告警配置列表
    #[builder(into)]
    pub alert_detail_rules: Option<Vec<PrometheusAlertPolicyItem>>,
    /// 关联实例数目
    #[builder(into)]
    pub targets_total: Option<i64>,
}

/// 云原生Prometheus模板可修改项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusTempModify {
    /// 修改名称
    #[builder(into)]
    pub name: Option<String>,
    /// 修改描述
    #[builder(into)]
    pub describe: Option<String>,
    /// 当Level为cluster时有效， 模板中的ServiceMonitor规则列表
    #[builder(into)]
    pub service_monitors: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的PodMonitors规则列表
    #[builder(into)]
    pub pod_monitors: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的RawJobs规则列表
    #[builder(into)]
    pub raw_jobs: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为instance时有效， 模板中的聚合规则列表
    #[builder(into)]
    pub record_rules: Option<Vec<PrometheusConfigItem>>,
    /// 修改内容，只有当模板类型是Alert时生效
    #[builder(into)]
    pub alert_detail_rules: Option<Vec<PrometheusAlertPolicyItem>>,
}

/// 模板实例
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusTemplate {
    /// 模板名称
    #[builder(into)]
    pub name: Option<String>,
    /// 模板维度，支持以下类型 instance 实例级别 cluster 集群级别
    #[builder(into)]
    pub level: Option<String>,
    /// 模板描述
    #[builder(into)]
    pub describe: Option<String>,
    /// 当Level为instance时有效， 模板中的告警配置列表
    #[builder(into)]
    pub alert_rules: Option<Vec<PrometheusAlertRule>>,
    /// 当Level为instance时有效， 模板中的聚合规则列表
    #[builder(into)]
    pub record_rules: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的ServiceMonitor规则列表
    #[builder(into)]
    pub service_monitors: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的PodMonitors规则列表
    #[builder(into)]
    pub pod_monitors: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的RawJobs规则列表
    #[builder(into)]
    pub raw_jobs: Option<Vec<PrometheusConfigItem>>,
    /// 模板的ID, 用于出参
    #[builder(into)]
    pub template_id: Option<String>,
    /// 最近更新时间，用于出参
    #[builder(into)]
    pub update_time: Option<String>,
    /// 当前版本，用于出参
    #[builder(into)]
    pub version: Option<String>,
    /// 是否系统提供的默认模板，用于出参
    #[builder(into)]
    pub is_default: Option<bool>,
    /// 当Level为instance时有效， 模板中的告警配置列表
    #[builder(into)]
    pub alert_detail_rules: Option<Vec<PrometheusAlertRuleDetail>>,
}

/// 云原生Prometheus模板可修改项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusTemplateModify {
    /// 修改名称
    #[builder(into)]
    pub name: Option<String>,
    /// 修改描述
    #[builder(into)]
    pub describe: Option<String>,
    /// 修改内容，只有当模板类型是Alert时生效
    #[builder(into)]
    pub alert_rules: Option<Vec<PrometheusAlertRule>>,
    /// 当Level为instance时有效， 模板中的聚合规则列表
    #[builder(into)]
    pub record_rules: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的ServiceMonitor规则列表
    #[builder(into)]
    pub service_monitors: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的PodMonitors规则列表
    #[builder(into)]
    pub pod_monitors: Option<Vec<PrometheusConfigItem>>,
    /// 当Level为cluster时有效， 模板中的RawJobs规则列表
    #[builder(into)]
    pub raw_jobs: Option<Vec<PrometheusConfigItem>>,
    /// 修改内容，只有当模板类型是Alert时生效
    #[builder(into)]
    pub alert_detail_rules: Option<Vec<PrometheusAlertRuleDetail>>,
}

/// 云原生Prometheus模板同步目标
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrometheusTemplateSyncTarget {
    /// 目标所在地域
    #[builder(into)]
    pub region: Option<String>,
    /// 目标实例
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 集群id，只有当采集模板的Level为cluster的时候需要
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 最后一次同步时间， 用于出参
    #[builder(into)]
    pub sync_time: Option<String>,
    /// 当前使用的模板版本，用于出参
    #[builder(into)]
    pub version: Option<String>,
    /// 集群类型，只有当采集模板的Level为cluster的时候需要
    #[builder(into)]
    pub cluster_type: Option<String>,
    /// 用于出参，实例名称
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 用于出参，集群名称
    #[builder(into)]
    pub cluster_name: Option<String>,
}

/// `RunPrometheusInstanceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/76242>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RunPrometheusInstanceRequest {
    /// 实例ID
    #[builder(into)]
    pub instance_id: String,
    /// 子网ID，默认使用实例所用子网初始化，也可通过该参数传递新的子网ID初始化
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_id: Option<String>,
}

/// `SyncPrometheusTempRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73906>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SyncPrometheusTempRequest {
    /// 实例id
    #[builder(into)]
    pub template_id: String,
    /// 同步目标
    #[builder(into)]
    pub targets: Vec<PrometheusTemplateSyncTarget>,
}

/// `SyncPrometheusTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/51014>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SyncPrometheusTemplateRequest {
    /// 实例id
    #[builder(into)]
    pub template_id: String,
    /// 同步目标
    #[builder(into)]
    pub targets: Vec<PrometheusTemplateSyncTarget>,
}

/// kubernetes Taint
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Toleration {
    /// 容忍应用到的 taint key
    #[builder(into)]
    pub key: Option<String>,
    /// 键与值的关系
    #[builder(into)]
    pub operator: Option<String>,
    /// 要匹配的污点效果
    #[builder(into)]
    pub effect: Option<String>,
}
