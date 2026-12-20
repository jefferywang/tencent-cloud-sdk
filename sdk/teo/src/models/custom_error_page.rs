//! 自定义响应页面相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateCustomizeErrorPageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/107118>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCustomizeErrorPageRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 自定义响应页面名称，名称为 2-30 个字符。
    #[builder(into)]
    pub name: String,
    /// 自定义响应页面类型，取值有： text/html application/json plain/text text/xml text/css text/javascript
    /// application/javascript text/markdown
    #[builder(into)]
    pub content_type: String,
    /// 自定义响应页面描述，描述不超过 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 自定义响应页面内容，内容不超过 16KB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<String>,
}

/// `CreateCustomizeErrorPageResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/107118>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCustomizeErrorPageResponse {
    /// 自定义响应页面 ID。
    pub page_id: Option<String>,
}

/// 自定义错误码页面结构体。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomErrorPage {
    /// 自定义错误页面 ID。
    pub page_id: Option<String>,
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 自定义错误页面名称。
    pub name: Option<String>,
    /// 自定义错误页面类型。
    pub content_type: Option<String>,
    /// 自定义错误页面描述。
    pub description: Option<String>,
    /// 自定义错误页面内容。
    pub content: Option<String>,
    /// 自定义错误页面引用。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub references: Vec<ErrorPageReference>,
}

/// `DeleteCustomErrorPageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/107117>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteCustomErrorPageRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 自定义响应页面 ID。
    #[builder(into)]
    pub page_id: String,
}

/// `DescribeCustomErrorPagesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/107116>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCustomErrorPagesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 过滤条件，Filters.Values 的上限为 20，详细的过滤条件Name值如下： page-id： 按照页面 ID 进行过滤； name： 按照页面名称进行过滤；
    /// description：按照页面描述过滤； content-type：按照页面类型过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeCustomErrorPagesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/107116>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCustomErrorPagesResponse {
    /// 自定义响应页面总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 自定义响应页面数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub error_pages: Vec<CustomErrorPage>,
}

/// 自定义错误页面被引用的来源
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ErrorPageReference {
    /// 引用的业务 ID，如自定义拦截规则 ID。
    pub business_id: Option<String>,
}

/// `ModifyCustomErrorPageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/107115>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCustomErrorPageRequest {
    /// 自定义响应页面 ID。
    #[builder(into)]
    pub page_id: String,
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 自定义响应页面名称，名称为 2 – 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 自定义响应页面描述，描述内容不超过 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 自定义响应页面类型，取值有： text/html application/json plain/text text/xml text/css text/javascript
    /// application/javascript text/markdown
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content_type: Option<String>,
    /// 自定义响应页面内容。内容不超过 16KB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<String>,
}
