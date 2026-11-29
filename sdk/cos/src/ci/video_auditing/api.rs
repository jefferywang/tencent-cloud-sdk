use crate::Validate;
use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosRequest, CosResponse, CosResult, RequestParts};

use crate::ci::validate::validate_video_auditing_job_ids;

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 视频审核
    // -----------------------------------------------------------------------

    /// 提交视频审核任务
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/119485>
    /// - CI：<https://cloud.tencent.com/document/product/460/46427>
    ///
    /// 异步接口；提交后通过 [`describe_video_auditing_job`](Self::describe_video_auditing_job)
    /// 或回调获取结果。
    pub async fn create_video_auditing_job(
        &self,
        req: CreateVideoAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateVideoAuditingJobResult>> {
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

    /// 查询视频审核任务结果
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/119486>
    /// - CI：<https://cloud.tencent.com/document/product/460/46926>
    ///
    /// `job_id` 支持逗号分隔传入多个任务 ID，最多 10 个。
    pub async fn describe_video_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeVideoAuditingJobResult>> {
        let job_id = job_id.into();
        validate_video_auditing_job_ids(&job_id)?;

        let url = self
            .client
            .make_ci_url(&format!("video/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }
}
