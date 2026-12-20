//! Addon相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// addon的具体描述
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Addon {
    /// addon名称
    pub addon_name: Option<String>,
    /// addon的版本
    pub addon_version: Option<String>,
    /// addon的参数，是一个json格式的base64转码后的字符串
    pub raw_values: Option<String>,
    /// addon的状态： – Installing：安装中 – Upgrading：升级中 – Terminating：删除中 – Succeeded：安装/升级成功 –
    /// InstallFailed：安装失败 – UpgradFailed：升级失败
    pub phase: Option<String>,
    /// addon失败的原因
    pub reason: Option<String>,
    /// addon的创建时间
    pub create_time: Option<String>,
}

/// app所支持的chart
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AppChart {
    /// chart名称
    pub name: Option<String>,
    /// chart的标签
    pub label: Option<String>,
    /// chart的版本
    pub latest_version: Option<String>,
}

/// `DeleteAddonRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94184>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAddonRequest {
    /// 集群ID，请从容器服务控制台集群列表中获取（<https://console.cloud.tencent.com/tke2/cluster>）。
    #[builder(into)]
    pub cluster_id: String,
    /// addon名称，请从容器服务控制台进入集群详情页后，在组件管理页面中获取。
    #[builder(into)]
    pub addon_name: String,
}

/// `DescribeAddonRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94183>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAddonRequest {
    /// 集群ID，请从容器服务控制台集群列表中获取（<https://console.cloud.tencent.com/tke2/cluster>）。
    #[builder(into)]
    pub cluster_id: String,
    /// addon名称（不传时会返回集群下全部的addon）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub addon_name: Option<String>,
}

/// `DescribeAddonResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94183>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAddonResponse {
    /// addon列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub addons: Vec<Addon>,
}

/// `DescribeAddonValuesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94182>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAddonValuesRequest {
    /// 集群ID，请从容器服务控制台集群列表中获取（<https://console.cloud.tencent.com/tke2/cluster>）。
    #[builder(into)]
    pub cluster_id: String,
    /// addon名称，请从容器服务控制台进入集群详情页后，在组件管理页面中获取。
    #[builder(into)]
    pub addon_name: String,
}

/// `DescribeAddonValuesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94182>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAddonValuesResponse {
    /// 参数列表，如果addon已安装，会使用已设置的参数和chart里的默认参数做渲染，是一个json格式的字符串，未安装addon时返回为空值。
    pub values: Option<String>,
    /// addon支持的参数列表，值为chart的默认值，是一个json格式的字符串。
    pub default_values: Option<String>,
}

/// `GetTkeAppChartListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/64977>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetTkeAppChartListRequest {
    /// app类型，取值log,scheduler,network,storage,monitor,dns,image,other,invisible
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub kind: Option<String>,
    /// app支持的操作系统，取值arm32、arm64、amd64
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub arch: Option<String>,
    /// 集群类型，取值tke、eks
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `GetTkeAppChartListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/64977>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetTkeAppChartListResponse {
    /// 所支持的chart列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub app_charts: Vec<AppChart>,
}

/// `InstallAddonRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94181>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InstallAddonRequest {
    /// 集群ID（仅支持标准tke集群），请从容器服务控制台集群列表中获取（<https://console.cloud.tencent.com/tke2/cluster>）。
    #[builder(into)]
    pub cluster_id: String,
    /// addon名称，请从容器服务控制台进入集群详情页后，在组件管理页面中获取。
    #[builder(into)]
    pub addon_name: String,
    /// addon版本（不传默认安装最新版本）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub addon_version: Option<String>,
    /// addon的参数，是一个json格式的base64转码后的字符串（addon参数由DescribeAddonValues获取）。不同的addon组件支持的RawValues参数参考文档：<https://cloud.tencent.com/document/product/457/39048>。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub raw_values: Option<String>,
    /// 是否仅做安装检查，设置为true时仅做检查，不会安装组件。默认值为 false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
}

/// `UpdateAddonRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/94180>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateAddonRequest {
    /// 集群ID，请从容器服务控制台集群列表中获取（<https://console.cloud.tencent.com/tke2/cluster>）。
    #[builder(into)]
    pub cluster_id: String,
    /// addon名称，请从容器服务控制台进入集群详情页后，在组件管理页面中获取。
    #[builder(into)]
    pub addon_name: String,
    /// addon版本（不传默认不更新，不传AddonVersion时RawValues必传）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub addon_version: Option<String>,
    /// addon的参数，是一个json格式的base64转码后的字符串（addon参数由DescribeAddonValues获取，不传RawValues时AddonVersion必传）。不同的addon组件支持的RawValues参数参考文档：<https://cloud.tencent.com/document/product/457/39048>。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub raw_values: Option<String>,
    /// addon参数的更新策略，支持replace和merge两种策略，默认值为merge，兼容旧版本API。replace：使用新RawValues全量替换addon原RawValues，merge：根据新RawValues新增或更新addon原RawValues中对应参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub update_strategy: Option<String>,
    /// 是否仅做更新检查，设置为true时仅做检查，不会更新组件。默认值为 false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
}
