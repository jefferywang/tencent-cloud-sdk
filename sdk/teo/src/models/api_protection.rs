//! API 防护相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// API 资源。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct APIResource {
    /// 资源 ID。
    #[builder(into)]
    pub id: Option<String>,
    /// 资源名称。
    #[builder(into)]
    pub name: Option<String>,
    /// API 资源关联的 API 服务 ID 列表。
    #[builder(into)]
    pub api_service_ids: Option<Vec<String>>,
    /// 资源路径。
    #[builder(into)]
    pub path: Option<String>,
    /// 请求方法列表。支持以下取值：GET, POST, PUT, HEAD, PATCH, OPTIONS, DELETE。
    #[builder(into)]
    pub methods: Option<Vec<String>>,
    /// 请求内容匹配规则的具体内容，需符合表达式语法，详细规范参见产品文档。
    #[builder(into)]
    pub request_constraint: Option<String>,
}

/// API 服务配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct APIService {
    /// API 服务 ID。
    #[builder(into)]
    pub id: Option<String>,
    /// API 服务名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 基础路径。
    #[builder(into)]
    pub base_path: Option<String>,
}

/// `CreateSecurityAPIResourceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122125>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSecurityAPIResourceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// API 资源列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub api_resources: Option<Vec<APIResource>>,
}

/// `CreateSecurityAPIResourceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122125>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSecurityAPIResourceResponse {
    /// API 资源 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub api_resource_ids: Vec<String>,
}

/// `CreateSecurityAPIServiceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122124>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSecurityAPIServiceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// API 服务列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub api_services: Option<Vec<APIService>>,
}

/// `CreateSecurityAPIServiceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122124>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSecurityAPIServiceResponse {
    /// API 服务 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub api_service_ids: Vec<String>,
}

/// `DeleteSecurityAPIResourceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122123>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSecurityAPIResourceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 需要删除的 API 资源 ID 列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub api_resource_ids: Option<Vec<String>>,
}

/// `DeleteSecurityAPIServiceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122122>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSecurityAPIServiceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// API 服务 ID 列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub api_service_ids: Option<Vec<String>>,
}

/// `DescribeSecurityAPIResourceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122121>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSecurityAPIResourceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询限制数目。默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeSecurityAPIResourceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122121>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSecurityAPIResourceResponse {
    /// API 资源总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// API 资源列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub api_resources: Vec<APIResource>,
}

/// `DescribeSecurityAPIServiceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122120>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSecurityAPIServiceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询限制数目。默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeSecurityAPIServiceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122120>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSecurityAPIServiceResponse {
    /// API 服务总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// API 服务列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub api_services: Vec<APIService>,
}

/// `ModifySecurityAPIResourceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122119>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySecurityAPIResourceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// API 资源列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub api_resources: Option<Vec<APIResource>>,
}

/// `ModifySecurityAPIServiceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122118>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySecurityAPIServiceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// API 服务列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub api_services: Option<Vec<APIService>>,
}
