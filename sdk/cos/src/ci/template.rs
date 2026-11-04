//! 媒体模板查询 / 删除 API 类型
//!
//! 官方文档：
//! - 删除：<https://cloud.tencent.com/document/product/436/121194>
//! - 查询：<https://cloud.tencent.com/document/product/436/121195>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

/// 查询模板选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeMediaTemplatesOptions {
    /// 模板类型，默认 `All`
    #[builder(into)]
    #[cos(query = "tag")]
    pub tag: Option<String>,

    /// `Official` / `Custom`（默认）
    #[builder(into)]
    #[cos(query = "category")]
    pub category: Option<String>,

    /// 模板 ID，逗号分隔
    #[builder(into)]
    #[cos(query = "ids")]
    pub ids: Option<String>,

    /// 模板名称前缀
    #[builder(into)]
    #[cos(query = "name")]
    pub name: Option<String>,

    #[cos(query = "pageNumber")]
    pub page_number: Option<i32>,

    #[cos(query = "pageSize")]
    pub page_size: Option<i32>,
}

/// 媒体模板公共字段（各 Tag 专属配置按创建模板接口扩展）
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaTemplate {
    #[serde(rename = "TemplateId", default)]
    pub template_id: Option<String>,

    #[serde(rename = "Name", default)]
    pub name: Option<String>,

    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,

    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,

    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,

    #[serde(rename = "UpdateTime", default)]
    pub update_time: Option<String>,
}

/// 查询模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaTemplatesResult {
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    #[serde(rename = "TotalCount", default)]
    pub total_count: Option<i32>,

    #[serde(rename = "PageNumber", default)]
    pub page_number: Option<i32>,

    #[serde(rename = "PageSize", default)]
    pub page_size: Option<i32>,

    #[serde(rename = "TemplateList", default)]
    pub template_list: Vec<MediaTemplate>,

    #[serde(rename = "NonExistIDs", default)]
    pub non_exist_ids: Option<String>,
}

/// 删除模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DeleteMediaTemplateResult {
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    #[serde(rename = "TemplateId", default)]
    pub template_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_describe_templates_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response>",
            "<RequestId>r1</RequestId>",
            "<TotalCount>1</TotalCount>",
            "<PageNumber>1</PageNumber>",
            "<PageSize>10</PageSize>",
            "<TemplateList>",
            "<TemplateId>t1</TemplateId>",
            "<Name>TemplateName</Name>",
            "<Tag>Transcode</Tag>",
            "<Category>Custom</Category>",
            "</TemplateList>",
            "</Response>",
        );
        let resp: DescribeMediaTemplatesResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.total_count, Some(1));
        assert_eq!(resp.template_list[0].template_id.as_deref(), Some("t1"));
        assert_eq!(resp.template_list[0].tag.as_deref(), Some("Transcode"));
        Ok(())
    }

    #[test]
    fn test_delete_template_result_xml() -> Result<()> {
        let resp: DeleteMediaTemplateResult = quick_xml::de::from_str(
            "<Response><RequestId>r</RequestId><TemplateId>t1</TemplateId></Response>",
        )?;
        assert_eq!(resp.template_id, "t1");
        Ok(())
    }
}
