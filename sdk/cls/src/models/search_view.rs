//! 查询视图相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::Filter;

/// `CreateSearchView` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/130943>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSearchViewRequest {
    /// 日志集 ID。
    ///
    /// 查询视图所属的日志集，仅用于管理查询视图，视图中包含的主题可与该日志集无关。
    #[builder(into)]
    pub logset_id: String,
    /// 日志集所属地域，如 `ap-guangzhou`。
    #[builder(into)]
    pub logset_region: String,
    /// 视图名称。最大支持 255 字符，不能包含 `|` 字符。
    #[builder(into)]
    pub view_name: String,
    /// 视图类型。`log`：日志主题；`metric`：指标主题。应与 `topics` 中配置的主题类型匹配。
    #[builder(into)]
    pub view_type: String,
    /// 查询视图中包含的主题，最大可包含 10 个主题。
    #[builder(into)]
    pub topics: Vec<ViewSearchTopic>,
    /// 自定义查询视图 ID 前缀，格式：`^[a-z0-9][a-z0-9_-]{1,61}[a-z0-9]$`。
    ///
    /// 创建成功的视图 ID 格式为 `${ViewIdPrefix}-view`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub view_id_prefix: Option<String>,
    /// 描述信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}

/// `CreateSearchView` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/130943>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSearchViewResponse {
    /// 视图 ID。
    pub view_id: Option<String>,
}

/// `DeleteSearchView` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/130942>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSearchViewRequest {
    /// 视图 ID。
    #[builder(into)]
    pub view_id: String,
}

/// `ModifySearchView` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/130940>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySearchViewRequest {
    /// 视图 ID。
    #[builder(into)]
    pub view_id: String,
    /// 视图名称，格式：`^[a-z0-9][a-z0-9_-]{1,61}[a-z0-9]$`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub view_name: Option<String>,
    /// 视图类型。`log`：日志主题；`metric`：指标主题。应与 `topics` 中配置的主题类型匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub view_type: Option<String>,
    /// 查询视图中包含的主题，最大可包含 10 个主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topics: Option<Vec<ViewSearchTopic>>,
    /// 描述信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}

/// `DescribeSearchViews` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/130941>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSearchViewsRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `viewId`：按照视图 ID 过滤
    /// - `viewName`：按照视图名称过滤
    /// - `logsetId`：按照日志集 ID 过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeSearchViews` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/130941>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSearchViewsResponse {
    /// 查询视图详细信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<SearchViewInfo>,
    /// 符合条件的视图总数。
    pub total: Option<u64>,
}

/// 查询视图主题配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ViewSearchTopic {
    /// 日志集与主题所属地域，如 `ap-guangzhou`。同一查询视图内，各个主题需为相同地域。
    #[builder(into)]
    pub region: String,
    /// 日志集 ID。
    #[builder(into)]
    pub logset_id: String,
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
}

/// 查询视图信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchViewInfo {
    /// 视图 ID。
    pub view_id: Option<String>,
    /// 视图名称。
    pub view_name: Option<String>,
    /// 视图类型。`log`：日志主题；`metric`：指标主题。
    pub view_type: Option<String>,
    /// 视图所属日志集 ID。
    pub logset_id: Option<String>,
    /// 日志集所属地域。
    pub logset_region: Option<String>,
    /// 视图日志主题信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub topics: Vec<ViewSearchTopic>,
    /// 视图描述。
    pub description: Option<String>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
}
