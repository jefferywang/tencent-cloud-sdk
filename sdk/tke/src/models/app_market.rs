//! 应用市场相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CancelClusterReleaseRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83759>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CancelClusterReleaseRequest {
    /// 应用ID
    #[builder(into)]
    pub id: String,
    /// 集群ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 集群类型，支持传入 tke(标准集群), eks(Serverless集群), external(注册集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `CancelClusterReleaseResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83759>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CancelClusterReleaseResponse {
    /// 应用信息
    pub release: Option<PendingRelease>,
}

/// `CreateClusterReleaseRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83554>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClusterReleaseRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 应用名称，最长63个字符，只能包含小写字母、数字及分隔符“-”，且必须以小写字母开头，数字或小写字母结尾
    #[builder(into)]
    pub name: String,
    /// 应用命名空间，从集群详情命名空间获取
    #[builder(into)]
    pub namespace: String,
    /// 制品名称(从应用市场获取)或从第三方repo 安装chart时，制品压缩包下载地址, 不支持重定向类型chart 地址，结尾为*.tgz
    #[builder(into)]
    pub chart: String,
    /// 自定义参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub values: Option<ReleaseValues>,
    /// 制品来源，范围：tke-market 或 other默认值：tke-market。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chart_from: Option<String>,
    /// 制品版本
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chart_version: Option<String>,
    /// 制品仓库URL地址
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chart_repo_url: Option<String>,
    /// 制品访问用户名
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub username: Option<String>,
    /// 制品访问密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 制品命名空间，ChartFrom为tke-market时ChartNamespace不为空，值为DescribeProducts接口反馈的Namespace
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chart_namespace: Option<String>,
    /// 集群类型，支持传 tke, eks, tkeedge, external(注册集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `CreateClusterReleaseResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83554>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateClusterReleaseResponse {
    /// 应用详情
    pub release: Option<PendingRelease>,
}

/// `DescribeClusterPendingReleasesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83758>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterPendingReleasesRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 返回数量限制，默认20，最大100
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 集群类型，支持传入tke（标准集群），eks（Serverless集群)，external（注册集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `DescribeClusterPendingReleasesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83758>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterPendingReleasesResponse {
    /// 正在安装中应用列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub release_set: Vec<PendingRelease>,
    /// 每页返回数量限制
    pub limit: Option<u64>,
    /// 页偏移量
    pub offset: Option<u64>,
    /// 总数量
    pub total: Option<i64>,
}

/// `DescribeClusterReleaseDetailsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83757>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterReleaseDetailsRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 应用名称
    #[builder(into)]
    pub name: String,
    /// 应用所在命名空间
    #[builder(into)]
    pub namespace: String,
    /// 集群类型，传入 tke(标准集群), eks(Serverless集群), external(注册集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `DescribeClusterReleaseDetailsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83757>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterReleaseDetailsResponse {
    /// 应用详情
    pub release: Option<ReleaseDetails>,
}

/// `DescribeClusterReleaseHistoryRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83756>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterReleaseHistoryRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 应用名称
    #[builder(into)]
    pub name: String,
    /// 应用所在命名空间
    #[builder(into)]
    pub namespace: String,
    /// 集群类型，传入 tke(标准集群), eks(Serverless集群), external(注册集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `DescribeClusterReleaseHistoryResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83756>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterReleaseHistoryResponse {
    /// 已安装应用版本历史
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub release_history_set: Vec<ReleaseHistory>,
    /// 总数量
    pub total: Option<i64>,
}

/// `DescribeClusterReleasesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83755>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterReleasesRequest {
    /// 集群id
    #[builder(into)]
    pub cluster_id: String,
    /// 每页数量限制，默认值为20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 页偏移量，默认值为0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 集群类型，传入 tke(标准集群)，eks(Serverless集群)，external(注册集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
    /// helm Release 安装的namespace
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub namespace: Option<String>,
    /// helm Release 的名字
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub release_name: Option<String>,
    /// helm Chart 的名字
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chart_name: Option<String>,
}

/// `DescribeClusterReleasesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83755>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterReleasesResponse {
    /// 数量限制
    pub limit: Option<u64>,
    /// 偏移量
    pub offset: Option<u64>,
    /// 已安装应用列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub release_set: Vec<Release>,
    /// 已安装应用总数量
    pub total: Option<i64>,
}

/// 应用市场安装的Pending应用
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PendingRelease {
    /// 应用状态详情
    pub condition: Option<String>,
    /// 创建时间
    pub created_time: Option<String>,
    /// 应用ID
    pub id: Option<String>,
    /// 应用名称
    pub name: Option<String>,
    /// 应用命名空间
    pub namespace: Option<String>,
    /// 应用状态，参考 Helm 发布状态。 可选值及其释义如下： • ​​unknown​​: 状态未知 • ​​deployed​​: 已成功部署 • ​​uninstalled​​: 已卸载 •
    /// ​​superseded​​: 已被新版本替代 • ​​failed​​: 部署失败 • ​​uninstalling​​: 正在卸载中 • ​​pending-install​​:
    /// 等待安装/安装进行中 • ​​pending-upgrade​​: 等待升级/升级进行中 • ​​pending-rollback​​: 等待回滚/回滚进行中
    pub status: Option<String>,
    /// 更新时间
    pub updated_time: Option<String>,
}

/// 应用市场部署的应用结构
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Release {
    /// 应用名称
    pub name: Option<String>,
    /// 应用命名空间
    pub namespace: Option<String>,
    /// 应用当前版本
    pub revision: Option<String>,
    /// 应用状态，参考 Helm 发布状态。 可选值及其释义如下： • ​​unknown​​: 状态未知 • ​​deployed​​: 已成功部署 • ​​uninstalled​​: 已卸载 •
    /// ​​superseded​​: 已被新版本替代 • ​​failed​​: 部署失败 • ​​uninstalling​​: 正在卸载中 • ​​pending-install​​:
    /// 等待安装/安装进行中 • ​​pending-upgrade​​: 等待升级/升级进行中 • ​​pending-rollback​​: 等待回滚/回滚进行中
    pub status: Option<String>,
    /// 制品名称
    pub chart_name: Option<String>,
    /// 制品版本
    pub chart_version: Option<String>,
    /// 制品应用版本
    pub app_version: Option<String>,
    /// 更新时间
    pub updated_time: Option<String>,
    /// 应用描述
    pub description: Option<String>,
}

/// 应用市场的安装应用详情
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReleaseDetails {
    /// 应用名称
    pub name: Option<String>,
    /// 应用所在命名空间
    pub namespace: Option<String>,
    /// 应用当前版本
    pub version: Option<u64>,
    /// 应用状态，参考 Helm 发布状态。 可选值及其释义如下： • ​​unknown​​: 状态未知 • ​​deployed​​: 已成功部署 • ​​uninstalled​​: 已卸载 •
    /// ​​superseded​​: 已被新版本替代 • ​​failed​​: 部署失败 • ​​uninstalling​​: 正在卸载中 • ​​pending-install​​:
    /// 等待安装/安装进行中 • ​​pending-upgrade​​: 等待升级/升级进行中 • ​​pending-rollback​​: 等待回滚/回滚进行中
    pub status: Option<String>,
    /// 应用描述
    pub description: Option<String>,
    /// 应用提示
    pub notes: Option<String>,
    /// 用户自定义参数
    pub config: Option<String>,
    /// 应用资源详情
    pub manifest: Option<String>,
    /// 应用制品版本
    pub chart_version: Option<String>,
    /// 应用制品名称
    pub chart_name: Option<String>,
    /// 应用制品描述
    pub chart_description: Option<String>,
    /// 应用制品app版本
    pub app_version: Option<String>,
    /// 应用首次部署时间
    pub first_deployed_time: Option<String>,
    /// 应用最近部署时间
    pub last_deployed_time: Option<String>,
    /// 应用参数
    pub computed_values: Option<String>,
    /// chart 的来源， tke-market, others
    pub chart_from: Option<String>,
    /// 第三方chart 的安装地址
    pub chart_url: Option<String>,
    /// 通过chart 创建的资源
    pub resources: Option<String>,
}

/// 应用市场中部署的应用版本历史
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReleaseHistory {
    /// 应用名称
    pub name: Option<String>,
    /// 应用命名空间
    pub namespace: Option<String>,
    /// 应用版本
    pub revision: Option<u64>,
    /// 应用状态，参考 Helm 发布状态。 可选值及其释义如下： • ​​unknown​​: 状态未知 • ​​deployed​​: 已成功部署 • ​​uninstalled​​: 已卸载 •
    /// ​​superseded​​: 已被新版本替代 • ​​failed​​: 部署失败 • ​​uninstalling​​: 正在卸载中 • ​​pending-install​​:
    /// 等待安装/安装进行中 • ​​pending-upgrade​​: 等待升级/升级进行中 • ​​pending-rollback​​: 等待回滚/回滚进行中
    pub status: Option<String>,
    /// 应用制品名称
    pub chart: Option<String>,
    /// 应用制品版本
    pub app_version: Option<String>,
    /// 应用更新时间
    pub updated_time: Option<String>,
    /// 应用描述
    pub description: Option<String>,
}

/// 应用市场自定义参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReleaseValues {
    /// 自定义参数原始值
    #[builder(into)]
    pub raw_original: Option<String>,
    /// 自定义参数值类型
    #[builder(into)]
    pub values_type: Option<String>,
}

/// `RollbackClusterReleaseRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83754>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RollbackClusterReleaseRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 应用名称
    #[builder(into)]
    pub name: String,
    /// 应用命名空间
    #[builder(into)]
    pub namespace: String,
    /// 回滚版本号
    #[builder(into)]
    pub revision: i64,
    /// 集群类型，传入 tke(标准集群)，eks(Serverless集群)，external(注册集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `RollbackClusterReleaseResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83754>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RollbackClusterReleaseResponse {
    /// 应用详情
    pub release: Option<PendingRelease>,
}

/// `UninstallClusterReleaseRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83753>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UninstallClusterReleaseRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 应用名称
    #[builder(into)]
    pub name: String,
    /// 应用命名空间
    #[builder(into)]
    pub namespace: String,
    /// 集群类型，传入 tke(标准集群)， eks(Serverless集群)，external(注册集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `UninstallClusterReleaseResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83753>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UninstallClusterReleaseResponse {
    /// 应用详情
    pub release: Option<PendingRelease>,
}

/// `UpgradeClusterReleaseRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83752>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpgradeClusterReleaseRequest {
    /// 集群ID
    #[builder(into)]
    pub cluster_id: String,
    /// 自定义的应用名称
    #[builder(into)]
    pub name: String,
    /// 应用命名空间
    #[builder(into)]
    pub namespace: String,
    /// 制品名称或从第三方repo 安装chart时，制品压缩包下载地址, 不支持重定向类型chart 地址，结尾为*.tgz
    #[builder(into)]
    pub chart: String,
    /// 自定义参数，覆盖chart 中values.yaml 中的参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub values: Option<ReleaseValues>,
    /// 制品来源，范围：tke-market 或 other 默认值：tke-market，示例值：tke-market
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chart_from: Option<String>,
    /// 制品版本( 从第三方安装时，不传这个参数）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chart_version: Option<String>,
    /// 制品仓库URL地址
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chart_repo_url: Option<String>,
    /// 制品访问用户名
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub username: Option<String>,
    /// 制品访问密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 制品命名空间，ChartFrom为tke-market时ChartNamespace不为空，值为DescribeProducts接口反馈的Namespace
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chart_namespace: Option<String>,
    /// 集群类型，支持传 tke, eks, tkeedge, external(注册集群）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
}

/// `UpgradeClusterReleaseResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/83752>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradeClusterReleaseResponse {
    /// 应用详情
    pub release: Option<PendingRelease>,
}
