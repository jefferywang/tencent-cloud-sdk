//! 其他接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 组件日志采集配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComponentLogConfig {
    /// 组件名称
    #[builder(into)]
    pub name: Option<String>,
    /// 日志级别，对于支持动态调整日志级别的组件，开启日志时可指定该参数
    #[builder(into)]
    pub log_level: Option<i64>,
    /// 日志集ID。如果不指定，则自动创建
    #[builder(into)]
    pub log_set_id: Option<String>,
    /// 日志主题ID。如果不指定，则自动创建
    #[builder(into)]
    pub topic_id: Option<String>,
    /// topic 所属region。 该参数可实现日志跨地域投递
    #[builder(into)]
    pub topic_region: Option<String>,
}

/// `CreateCLSLogConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/102410>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCLSLogConfigRequest {
    /// 日志采集配置的json表达
    #[builder(into)]
    pub log_config: String,
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// CLS日志集ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_id: Option<String>,
    /// 当前集群类型支持tke（标准集群）、eks（serverless集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `DeleteLogConfigsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111089>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteLogConfigsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 待删除采集规则名称，多个采集规则使用","分隔
    #[builder(into)]
    pub log_config_names: String,
    /// 集群集群类型, tke/eks 默认为 tke 集群
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `DeleteLogConfigsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111089>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteLogConfigsResponse {
    /// 删除采集规则遇到错误时返回错误原因
    pub message: Option<String>,
}

/// `DescribeControlPlaneLogsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/126445>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeControlPlaneLogsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群类型。当前只支持tke
    #[builder(into)]
    pub cluster_type: String,
}

/// `DescribeControlPlaneLogsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/126445>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeControlPlaneLogsResponse {
    /// 日志采集配置查询结果
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub details: Vec<ComponentLogConfig>,
}

/// `DescribeImagesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/42941>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeImagesRequest {}

/// `DescribeImagesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/42941>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImagesResponse {
    /// 镜像数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 镜像信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_instance_set: Vec<ImageInstance>,
}

/// `DescribeLogConfigsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111168>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLogConfigsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 当前集群类型支持tke、eks。默认为tke
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
    /// 按照采集规则名称查找，多个采集规则使用 "," 分隔。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_config_names: Option<String>,
    /// 偏移量,默认0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 最大输出条数，默认20，最大为100
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeLogConfigsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/111168>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLogConfigsResponse {
    /// 分页查找时返回采集规则总数
    pub total: Option<i64>,
    /// 指定采集规则名称查找，部分失败时返回失败采集规则名称及最后一个失败原因
    pub message: Option<String>,
    /// 采集规则查询结果
    pub log_configs: Option<String>,
}

/// `DescribeLogSwitchesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/102050>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLogSwitchesRequest {
    /// 集群ID列表
    #[builder(into)]
    pub cluster_ids: Vec<String>,
    /// 集群类型，tke 或eks
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `DescribeLogSwitchesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/102050>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLogSwitchesResponse {
    /// 集群日志开关集合
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub switch_set: Vec<Switch>,
}

/// `DescribeMasterComponentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/119713>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMasterComponentRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// master组件名称，支持kube-apiserver、kube-scheduler、kube-controller-manager
    #[builder(into)]
    pub component: String,
}

/// `DescribeMasterComponentResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/119713>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMasterComponentResponse {
    /// master组件名称
    pub component: Option<String>,
    /// master组件状态，三种状态：running、updating、shutdown
    pub status: Option<String>,
}

/// `DescribeOSImagesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/117354>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeOSImagesRequest {
    /// 镜像拉取接口增加过滤字段
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeOSImagesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/117354>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeOSImagesResponse {
    /// 镜像信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub os_image_series_set: Vec<OSImage>,
    /// 镜像数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeRegionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/42940>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRegionsRequest {}

/// `DescribeRegionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/42940>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRegionsResponse {
    /// 地域的数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 地域列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub region_instance_set: Vec<RegionInstance>,
}

/// `DescribeVersionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59513>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeVersionsRequest {}

/// `DescribeVersionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/59513>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeVersionsResponse {
    /// 版本数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 版本列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub version_instance_set: Vec<VersionInstance>,
}

/// `DisableControlPlaneLogsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/126444>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableControlPlaneLogsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群类型。当前只支持tke
    #[builder(into)]
    pub cluster_type: String,
    /// 组件名称列表，目前支持的组件有：cluster-autoscaler、kapenter
    #[builder(into)]
    pub component_names: Vec<String>,
    /// 是否删除日志集和topic。 如果日志集和topic被其他采集规则使用，则不会被删除
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_log_set_and_topic: Option<bool>,
}

/// `DisableEventPersistenceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73905>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableEventPersistenceRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 取值为true代表关闭集群审计时删除默认创建的日志集和主题，false代表不删除
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_log_set_and_topic: Option<bool>,
    /// 集群类型 tke/eks 默认值：tke
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `EnableControlPlaneLogsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/126443>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableControlPlaneLogsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群类型。当前只支持tke
    #[builder(into)]
    pub cluster_type: String,
    /// 组件名称列表，目前支持的组件有：cluster-autoscaler、kapenter
    #[builder(into)]
    pub components: Vec<ComponentLogConfig>,
}

/// `EnableEventPersistenceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73904>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableEventPersistenceRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// cls服务的logsetID，通过cls接口或者控制台获取
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_id: Option<String>,
    /// cls服务的topicID，通过cls接口或者控制台获取
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// topic所在地域，默认为集群所在地域
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_region: Option<String>,
    /// 集群类型 tke/eks 默认值：tke
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// 镜像信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageInstance {
    /// 镜像别名
    pub alias: Option<String>,
    /// 操作系统名称
    pub os_name: Option<String>,
    /// 镜像ID
    pub image_id: Option<String>,
    /// 容器的镜像版本，"DOCKER_CUSTOMIZE"(容器定制版),"GENERAL"(普通版本，默认值)
    pub os_customize_type: Option<String>,
}

/// `InstallLogAgentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73903>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InstallLogAgentRequest {
    /// TKE集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// kubelet根目录
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub kubelet_root_dir: Option<String>,
    /// 集群类型 tke/eks，默认tke
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `ModifyLogConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/130677>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyLogConfigRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 日志采集配置的json表达
    #[builder(into)]
    pub log_config: String,
    /// 当前集群类型支持tke（标准集群）、eks（serverless集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `ModifyMasterComponentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/119712>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMasterComponentRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// master组件名称，支持kube-apiserver、kube-scheduler、kube-controller-manager
    #[builder(into)]
    pub component: String,
    /// 停机或恢复，值只能为：shutdown或restore
    #[builder(into)]
    pub operation: String,
    /// 为true时，不真正执行停机或恢复操作
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
}

/// 操作系统描述
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OSImage {
    /// os聚合名称
    pub series_name: Option<String>,
    /// os别名
    pub alias: Option<String>,
    /// os名称
    pub os_name: Option<String>,
    /// 操作系统类型(分为定制和非定制，取值分别为:DOCKER_CUSTOMIZE、GENERAL)
    pub os_customize_type: Option<String>,
    /// os是否下线(online表示在线,offline表示下线)
    pub status: Option<String>,
    /// 镜像id
    pub image_id: Option<String>,
    /// 架构
    pub arch: Option<String>,
}

/// 地域属性信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RegionInstance {
    /// 地域名称
    pub region_name: Option<String>,
    /// 地域ID
    pub region_id: Option<i64>,
    /// 地域状态\n- alluser: 所有用户可见
    pub status: Option<String>,
    /// 地域特性开关(按照JSON的形式返回所有属性)
    pub feature_gates: Option<String>,
    /// 地域简称
    pub alias: Option<String>,
    /// 地域白名单
    pub remark: Option<String>,
}

/// 集群日志开关集合
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Switch {
    /// 审计开关的详细信息
    pub audit: Option<SwitchInfo>,
    /// 集群ID
    pub cluster_id: Option<String>,
    /// 事件开关的详细信息
    pub event: Option<SwitchInfo>,
    /// 普通日志的详细信息
    pub log: Option<SwitchInfo>,
    /// master 日志详细信息
    pub master_log: Option<SwitchInfo>,
}

/// 日志开关详细信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SwitchInfo {
    /// 开启标识符 true代表开启
    pub enable: Option<bool>,
    /// 获取日志状态失败时，返回错误信息
    pub error_msg: Option<String>,
    /// CLS日志集ID
    pub logset_id: Option<String>,
    /// 日志主题状态，opened表示已开启，opening开启中，closed表示已关闭，closing 表示关闭中
    pub status: Option<String>,
    /// CLS日志主题ID
    pub topic_id: Option<String>,
    /// CLS日志主题所属region
    pub topic_region: Option<String>,
    /// 是否可升级
    pub upgrade_able: Option<bool>,
    /// 当前log-agent版本
    pub version: Option<String>,
}

/// `UninstallLogAgentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/73902>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UninstallLogAgentRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 集群类型tke/eks 默认值：tke
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VersionInstance {
    /// 版本名称
    pub name: Option<String>,
    /// 版本信息
    pub version: Option<String>,
    /// 备注
    pub remark: Option<String>,
}
