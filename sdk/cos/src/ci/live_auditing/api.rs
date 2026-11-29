use crate::Validate;
use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosRequest, CosResponse, CosResult, RequestParts, ensure_non_empty_str};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 直播审核
    // -----------------------------------------------------------------------

    /// 提交直播审核任务
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121181>
    /// - CI：<https://cloud.tencent.com/document/product/460/76261>
    ///
    /// `POST /video/auditing`，`Type` 固定为 `live_video`。提交后通过
    /// [`describe_live_auditing_job`](Self::describe_live_auditing_job) 或回调获取结果；
    /// 可用 [`cancel_live_auditing_job`](Self::cancel_live_auditing_job) 取消进行中的任务。
    pub async fn create_live_auditing_job(
        &self,
        req: CreateLiveAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateLiveAuditingJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("video/auditing")?;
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

    /// 取消直播审核任务
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121182>
    /// - CI：<https://cloud.tencent.com/document/product/460/76262>
    pub async fn cancel_live_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<CancelLiveAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("video/cancel_auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询直播审核任务结果
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121183>
    /// - CI：<https://cloud.tencent.com/document/product/460/76265>
    pub async fn describe_live_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeLiveAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("video/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }
}
