use crate::Validate;
use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosRequest, CosResponse, CosResult, RequestParts, ensure_non_empty_str};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 文本审核
    // -----------------------------------------------------------------------

    /// 文本内容同步审核
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121170>
    /// - CI：<https://cloud.tencent.com/document/product/460/56285>
    ///
    /// `POST /text/auditing`，`Input.Content` 为 Base64 文本，结果同步返回。
    pub async fn audit_text(
        &self,
        req: AuditTextRequest,
    ) -> CosResult<CosResponse<AuditTextResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("text/auditing")?;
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

    /// 提交文本审核任务
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121171>
    /// - CI：<https://cloud.tencent.com/document/product/460/88135>
    ///
    /// 异步接口；审核 COS 对象或 URL，提交后通过
    /// [`describe_text_auditing_job`](Self::describe_text_auditing_job) 或回调获取结果。
    pub async fn create_text_auditing_job(
        &self,
        req: CreateTextAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateTextAuditingJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("text/auditing")?;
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

    /// 查询文本审核任务结果
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121172>
    /// - CI：<https://cloud.tencent.com/document/product/460/56284>
    pub async fn describe_text_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeTextAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("text/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 反馈与预期不符的文本审核结果
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121173>
    /// - CI：<https://cloud.tencent.com/document/product/460/75497>
    ///
    /// 本接口不会直接改写审核结果。
    pub async fn report_text_auditing_bad_case(
        &self,
        req: ReportTextAuditingBadCaseRequest,
    ) -> CosResult<CosResponse<ReportTextAuditingBadCaseResult>> {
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
