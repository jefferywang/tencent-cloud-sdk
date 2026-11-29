use crate::Validate;
use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosRequest, CosResponse, CosResult, RequestParts, ensure_non_empty_str};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 网页审核
    // -----------------------------------------------------------------------

    /// 提交网页审核任务
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121178>
    /// - CI：<https://cloud.tencent.com/document/product/460/63968>
    ///
    /// 异步接口；审核网页 URL，提交后通过
    /// [`describe_webpage_auditing_job`](Self::describe_webpage_auditing_job) 或回调获取结果。
    pub async fn create_webpage_auditing_job(
        &self,
        req: CreateWebpageAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateWebpageAuditingJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("webpage/auditing")?;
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

    /// 查询网页审核任务结果
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121179>
    /// - CI：<https://cloud.tencent.com/document/product/460/63970>
    pub async fn describe_webpage_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeWebpageAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("webpage/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }
}
