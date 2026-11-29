//! 图片样式（Style）管理
//!
//! 官方文档：
//! - 增加：COS <https://cloud.tencent.com/document/product/436/119416> · CI <https://cloud.tencent.com/document/product/460/30118>
//! - 查询：COS <https://cloud.tencent.com/document/product/436/119417> · CI <https://cloud.tencent.com/document/product/460/30117>
//! - 删除：COS <https://cloud.tencent.com/document/product/436/119418> · CI <https://cloud.tencent.com/document/product/460/30119>

use crate::FromHttpResponse;
use bon::Builder;

/// 增加样式请求体
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "AddStyle")]
pub struct AddImageStyleRequest {
    /// 样式名称
    #[builder(into)]
    #[serde(rename = "StyleName")]
    pub style_name: String,

    /// 样式详情（如 `imageMogr2/format/jpg/strip/thumbnail/480x270!`）
    #[builder(into)]
    #[serde(rename = "StyleBody")]
    pub style_body: String,
}

/// 查询指定样式请求体（不传则查询全部）
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "GetStyle")]
pub struct DescribeImageStylesRequest {
    /// 样式名称
    #[builder(into)]
    #[serde(rename = "StyleName", default, skip_serializing_if = "Option::is_none")]
    pub style_name: Option<String>,
}

/// 删除样式请求体
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "DeleteStyle")]
pub struct DeleteImageStyleRequest {
    /// 待删除样式名称
    #[builder(into)]
    #[serde(rename = "StyleName")]
    pub style_name: String,
}

/// 查询样式响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "StyleList")]
pub struct DescribeImageStylesResult {
    /// 样式列表
    #[serde(rename = "StyleRule", default)]
    pub style_rules: Vec<ImageStyleRule>,
}

/// 单条样式
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ImageStyleRule {
    /// 样式名称
    #[serde(rename = "StyleName", default)]
    pub style_name: Option<String>,
    /// 样式参数
    #[serde(rename = "StyleBody", default)]
    pub style_body: Option<String>,
}
