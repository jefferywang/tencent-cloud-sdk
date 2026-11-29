use crate::Validate;
use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosRequest, CosResponse, CosResult, RequestParts, ensure_non_empty_str};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 图片审核
    // -----------------------------------------------------------------------

    /// 图片单次审核
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/119478>
    /// - CI：<https://cloud.tencent.com/document/product/460/37318>
    ///
    /// 请求发往 COS Host：`GET /{ObjectKey}?ci-process=sensitive-content-recognition`。
    /// 仅使用 `detect_url` 时对象键可省略。
    pub async fn audit_image(
        &self,
        opt: AuditImageOptions,
    ) -> CosResult<CosResponse<AuditImageResult>> {
        opt.validate()?;

        let object_key = opt.object_key.as_deref().unwrap_or("").trim();
        let url = if object_key.is_empty() {
            self.client.bucket_url()?.clone()
        } else {
            self.client.make_bucket_url(object_key)?
        };
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_query("ci-process", "sensitive-content-recognition");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 图片批量审核
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/119479>
    /// - CI：<https://cloud.tencent.com/document/product/460/63594>
    pub async fn audit_images(
        &self,
        req: AuditImagesRequest,
    ) -> CosResult<CosResponse<AuditImagesResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("image/auditing")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }

    /// 查询图片审核任务结果
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/119480>
    /// - CI：<https://cloud.tencent.com/document/product/460/68905>
    pub async fn describe_image_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeImageAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("image/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 反馈与预期不符的图片审核结果
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/119481>
    /// - CI：<https://cloud.tencent.com/document/product/460/75498>
    ///
    /// 本接口不会直接改写审核结果。
    pub async fn report_image_auditing_bad_case(
        &self,
        req: ReportImageAuditingBadCaseRequest,
    ) -> CosResult<CosResponse<ReportImageAuditingBadCaseResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("report/badcase")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }
}
