//! 媒体模板查询 / 删除 API 类型
//!
//! 官方文档：
//! - 删除：
//!   - COS：<https://cloud.tencent.com/document/product/436/121194>
//!   - CI：<https://cloud.tencent.com/document/product/460/84738>
//! - 查询：
//!   - COS：<https://cloud.tencent.com/document/product/436/121195>
//!   - CI：<https://cloud.tencent.com/document/product/460/84739>

use super::CiService;
use crate::{
    CosRequest, CosResponse, CosResult, FromHttpResponse, RequestParts, Validate,
    ensure_non_empty_str,
};
use bon::Builder;
use http::Method;
use tencent_cloud_cos_derive::CosOptions;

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

    /// 文档页码
    #[cos(query = "pageNumber")]
    pub page_number: Option<i32>,
    /// 每页数量

    #[cos(query = "pageSize")]
    pub page_size: Option<i32>,
}

/// 媒体模板公共字段（各 Tag 专属配置按创建模板接口扩展）
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaTemplate {
    /// 模板 ID
    #[serde(rename = "TemplateId", default)]
    pub template_id: Option<String>,

    /// 识别出的实体名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 标签

    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,

    /// 命中的具体审核类别
    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    /// 存储桶名称
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 创建时间

    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// 更新时间

    #[serde(rename = "UpdateTime", default)]
    pub update_time: Option<String>,
}

/// 查询模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaTemplatesResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 总数

    #[serde(rename = "TotalCount", default)]
    pub total_count: Option<i32>,

    /// 文档页码
    #[serde(rename = "PageNumber", default)]
    pub page_number: Option<i32>,
    /// 每页数量

    #[serde(rename = "PageSize", default)]
    pub page_size: Option<i32>,
    /// 模板列表

    #[serde(rename = "TemplateList", default)]
    pub template_list: Vec<MediaTemplate>,
    /// 不存在的模板 ID

    #[serde(rename = "NonExistIDs", default)]
    pub non_exist_ids: Option<String>,
}

/// 删除模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DeleteMediaTemplateResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 模板 ID

    #[serde(rename = "TemplateId", default)]
    pub template_id: String,
}

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 媒体模板
    // -----------------------------------------------------------------------

    /// 删除媒体模板
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121194>
    /// - CI：<https://cloud.tencent.com/document/product/460/84738>
    pub async fn delete_media_template(
        &self,
        template_id: impl Into<String>,
    ) -> CosResult<CosResponse<DeleteMediaTemplateResult>> {
        let template_id = template_id.into();
        ensure_non_empty_str(&template_id, "template_id")?;

        let url = self
            .client
            .make_ci_url(&format!("template/{template_id}"))?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询媒体模板
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121195>
    /// - CI：<https://cloud.tencent.com/document/product/460/84739>
    pub async fn describe_media_templates(
        &self,
        opt: Option<DescribeMediaTemplatesOptions>,
    ) -> CosResult<CosResponse<DescribeMediaTemplatesResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let url = self.client.make_ci_url("template")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }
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
