//! 媒体分类相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 分类信息描述
///
/// 被如下接口引用：DescribeAllClass。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaClassInfo {
    /// 分类 ID。示例值：`0`
    pub class_id: Option<i64>,
    /// 父类 ID，一级分类的父类 ID 为 -1。示例值：`0`
    pub parent_id: Option<i64>,
    /// 分类名称。示例值：`SystemDefault`
    pub name: Option<String>,
    /// 分类级别，一级分类为 0，最大值为 3，即最多允许 4 级分类层次。示例值：`0`
    pub level: Option<u64>,
    /// 当前分类的第一级子类 ID 集合。示例值：`[4]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sub_class_id_set: Vec<i64>,
    /// 分类名称（该字段已不推荐使用，建议使用新的分类名称字段 Name）。
    pub class_name: Option<String>,
}

/// `CreateClassRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31772>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateClassRequest {
    /// 父类 ID，一级分类填写 -1。示例值：`-1`
    pub parent_id: i64,
    /// 分类名称，长度限制：1-64 个字符。示例值：`一级分类1`
    #[builder(into)]
    pub class_name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `CreateClassResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31772>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateClassResponse {
    /// 分类 ID。示例值：`1`
    pub class_id: Option<i64>,
}

/// `DeleteClassRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31771>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteClassRequest {
    /// 分类 ID。示例值：`1`
    pub class_id: i64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeAllClassRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31770>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAllClassRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeAllClassResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31770>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAllClassResponse {
    /// 分类信息集合。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub class_info_set: Vec<MediaClassInfo>,
}

/// `ModifyClassRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31769>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyClassRequest {
    /// 分类 ID。示例值：`1`
    pub class_id: i64,
    /// 分类名称。长度限制：1-64 个字符。示例值：`一级分类2`
    #[builder(into)]
    pub class_name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}
