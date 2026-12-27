//! 日志集管理相关接口的请求与响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::{Filter, Tag};
use super::topic_types::LogsetInfo;

/// `CreateLogset` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58626>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateLogsetRequest {
    /// 日志集名字。最大支持 255 个字符，不支持 `/` 字符。
    #[builder(into)]
    pub logset_name: String,
    /// 标签描述列表。最大支持 10 个标签键值对，并且不能有重复的键值对。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 日志集 ID，格式为：用户自定义部分-用户 APPID。未填写该参数时将自动生成 ID。
    ///
    /// 用户自定义部分仅支持小写字母、数字和 `-`，且不能以 `-` 开头和结尾，长度为 3 至 40 字符。
    /// 尾部需要使用 `-` 拼接用户 APPID。如果指定该字段，需保证全地域唯一。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_id: Option<String>,
}

/// `CreateLogset` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58626>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateLogsetResponse {
    /// 日志集 ID。
    pub logset_id: Option<String>,
}

/// `DeleteLogset` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58625>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteLogsetRequest {
    /// 日志集 ID。通过 `DescribeLogsets` 获取。
    #[builder(into)]
    pub logset_id: String,
}

/// `ModifyLogset` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58623>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyLogsetRequest {
    /// 日志集 ID。通过 `DescribeLogsets` 获取。
    #[builder(into)]
    pub logset_id: String,
    /// 日志集名字。最大支持 255 个字符，不支持 `/` 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_name: Option<String>,
    /// 日志集绑定的标签键值对。最大支持 10 个标签键值对，同一个资源只能同时绑定一个标签键。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `DescribeLogsets` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58624>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLogsetsRequest {
    /// 过滤条件。每次请求的 `Filters` 上限为 10，`Filter.Values` 上限为 5。
    ///
    /// - `logsetName`：按日志集名称过滤
    /// - `logsetId`：按日志集 ID 过滤
    /// - `tagKey`：按标签键过滤
    /// - `tag:tagKey`：按标签键值对过滤，`tagKey` 使用具体的标签键进行替换
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页的限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeLogsets` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58624>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLogsetsResponse {
    /// 分页的总数目。
    pub total_count: Option<u64>,
    /// 日志集列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub logsets: Vec<LogsetInfo>,
}
