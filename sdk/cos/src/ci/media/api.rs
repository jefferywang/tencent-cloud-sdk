//! 媒体处理 API（开通服务 / 队列 / 共享 helpers）
//!
//! 同步处理见 [`super::sync`]；模板见 [`super::api_templates`]；
//! 异步任务见 [`super::api_jobs`]。

use http::Method;

use super::super::CiService;
use super::*;
use crate::{
    CosError, CosRequest, CosResponse, CosResult, RequestParts, Validate, ensure_non_empty_str,
};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // MediaBucket / PlayKey
    // -----------------------------------------------------------------------

    /// 开通媒体处理服务（`POST /mediabucket`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115297>
    /// - CI：<https://cloud.tencent.com/document/product/460/72823>
    pub async fn create_media_bucket(&self) -> CosResult<CosResponse<CreateMediaBucketResult>> {
        let url = self.client.make_ci_url("mediabucket")?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询媒体处理服务（`GET /mediabucket`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115298>
    /// - CI：<https://cloud.tencent.com/document/product/460/38914>
    pub async fn describe_media_buckets(
        &self,
        opt: Option<DescribeMediaBucketsOptions>,
    ) -> CosResult<CosResponse<DescribeMediaBucketsResult>> {
        let url = self.client.make_ci_url("mediabucket")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 关闭媒体处理服务（`DELETE /mediabucket`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115299>
    /// - CI：<https://cloud.tencent.com/document/product/460/79399>
    pub async fn delete_media_bucket(&self) -> CosResult<CosResponse<DeleteMediaBucketResult>> {
        let url = self.client.make_ci_url("mediabucket")?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询 HLS 播放密钥（`GET /playKey`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115309>
    /// - CI：<https://cloud.tencent.com/document/product/460/104329>
    pub async fn describe_media_play_key(&self) -> CosResult<CosResponse<MediaPlayKeyResult>> {
        let url = self.client.make_ci_url("playKey")?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 更新 HLS 播放密钥（`PUT /playKey`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115308>
    /// - CI：<https://cloud.tencent.com/document/product/460/104328>
    pub async fn update_media_play_key(
        &self,
        opt: UpdateMediaPlayKeyOptions,
    ) -> CosResult<CosResponse<MediaPlayKeyResult>> {
        if opt.master_play_key.as_ref().is_none_or(|s| s.is_empty())
            && opt.backup_play_key.as_ref().is_none_or(|s| s.is_empty())
        {
            return Err(CosError::InvalidParameter(
                "masterPlayKey or backupPlayKey is required".into(),
            ));
        }
        let url = self.client.make_ci_url("playKey")?;
        let parts = RequestParts::from_options(Some(&opt))?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 队列
    // -----------------------------------------------------------------------

    /// 查询媒体处理队列（`GET /queue`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115300>
    /// - CI：<https://cloud.tencent.com/document/product/460/38913>
    pub async fn describe_media_queues(
        &self,
        opt: Option<DescribeMediaQueuesOptions>,
    ) -> CosResult<CosResponse<DescribeMediaQueuesResult>> {
        let url = self.client.make_ci_url("queue")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 更新媒体处理队列（`PUT /queue/{queueId}`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115301>
    /// - CI：<https://cloud.tencent.com/document/product/460/42324>
    pub async fn update_media_queue(
        &self,
        queue_id: impl Into<String>,
        req: UpdateMediaQueueRequest,
    ) -> CosResult<CosResponse<UpdateMediaQueueResult>> {
        let queue_id = queue_id.into();
        ensure_non_empty_str(&queue_id, "queue_id")?;
        req.validate()?;

        let url = self.client.make_ci_url(&format!("queue/{queue_id}"))?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }

    pub(crate) async fn post_jobs<Req, Res>(&self, req: Req) -> CosResult<CosResponse<Res>>
    where
        Req: serde::Serialize,
        Res: crate::FromHttpResponse,
    {
        let url = self.client.make_ci_url("jobs")?;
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

    pub(crate) async fn post_template<Req, Res>(&self, req: Req) -> CosResult<CosResponse<Res>>
    where
        Req: serde::Serialize,
        Res: crate::FromHttpResponse,
    {
        let url = self.client.make_ci_url("template")?;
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

    pub(crate) async fn put_template<Req, Res>(
        &self,
        template_id: impl Into<String>,
        req: Req,
    ) -> CosResult<CosResponse<Res>>
    where
        Req: serde::Serialize,
        Res: crate::FromHttpResponse,
    {
        let template_id = template_id.into();
        ensure_non_empty_str(&template_id, "template_id")?;
        let url = self
            .client
            .make_ci_url(&format!("template/{template_id}"))?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }
}
