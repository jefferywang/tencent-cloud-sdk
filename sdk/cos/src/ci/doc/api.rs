//! 文档处理 API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{
    CosError, CosRequest, CosResponse, CosResult, RequestOptions, RequestParts, Validate,
    ensure_non_empty_str, ensure_success, object::ObjectGetResponse,
};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 服务 / 队列
    // -----------------------------------------------------------------------

    /// 开通文档处理服务（`POST /docbucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121084>
    /// - CI：<https://cloud.tencent.com/document/product/460/103608>
    pub async fn create_doc_bucket(&self) -> CosResult<CosResponse<CreateDocBucketResult>> {
        let url = self.client.make_ci_url("docbucket")?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询文档处理开通状态（`GET /docbucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121085>
    /// - CI：<https://cloud.tencent.com/document/product/460/46945>
    pub async fn describe_doc_buckets(
        &self,
        opt: Option<DescribeDocBucketsOptions>,
    ) -> CosResult<CosResponse<DescribeDocBucketsResult>> {
        let url = self.client.make_ci_url("docbucket")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 关闭文档处理服务（`DELETE /docbucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121086>
    /// - CI：<https://cloud.tencent.com/document/product/460/102928>
    pub async fn delete_doc_bucket(&self) -> CosResult<CosResponse<DeleteDocBucketResult>> {
        let url = self.client.make_ci_url("docbucket")?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询文档转码队列（`GET /docqueue`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121087>
    /// - CI：<https://cloud.tencent.com/document/product/460/46946>
    pub async fn describe_doc_queues(
        &self,
        opt: Option<DescribeDocQueuesOptions>,
    ) -> CosResult<CosResponse<DescribeDocQueuesResult>> {
        let url = self.client.make_ci_url("docqueue")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 更新文档转码队列（`PUT /docqueue/{queueId}`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121088>
    /// - CI：<https://cloud.tencent.com/document/product/460/46947>
    pub async fn update_doc_queue(
        &self,
        queue_id: impl Into<String>,
        req: UpdateDocQueueRequest,
    ) -> CosResult<CosResponse<UpdateDocQueueResult>> {
        let queue_id = queue_id.into();
        ensure_non_empty_str(&queue_id, "queue_id")?;
        req.validate()?;

        let url = self.client.make_ci_url(&format!("docqueue/{queue_id}"))?;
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

    // -----------------------------------------------------------------------
    // 同步预览
    // -----------------------------------------------------------------------

    /// 文档转码同步预览（`ci-process=doc-preview`，返回图片二进制）
    ///
    /// 响应头含 `X-Total-Page` / `X-Total-Sheet` / `X-Sheet-Name` 等。
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121090>
    /// - CI：<https://cloud.tencent.com/document/product/460/47074>
    pub async fn doc_preview(
        &self,
        key: impl Into<String>,
        opt: Option<DocPreviewOptions>,
    ) -> CosResult<ObjectGetResponse> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        self.get_doc_preview_binary(key, opt.as_ref()).await
    }

    /// 文档转 HTML 同步预览（`ci-process=doc-preview&dstType=html`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121097>
    pub async fn doc_preview_html(
        &self,
        key: impl Into<String>,
        opt: Option<DocHtmlPreviewOptions>,
    ) -> CosResult<ObjectGetResponse> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.insert_query("ci-process", "doc-preview");
        parts.insert_query("dstType", "html");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        let resp = self.client.send(&request).await?;
        let resp = ensure_success(resp).await?;
        Ok(ObjectGetResponse::new(resp, false))
    }

    /// 获取文档 HTML 预览链接 / Token（`weboffice_url`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121098>
    pub async fn get_doc_preview_url(
        &self,
        key: impl Into<String>,
        opt: DocPreviewUrlOptions,
    ) -> CosResult<CosResponse<DocPreviewUrlResult>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        if opt.weboffice_url != 1 && opt.weboffice_url != 2 {
            return Err(CosError::InvalidParameter(
                "weboffice_url must be 1 or 2".into(),
            ));
        }
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_query("ci-process", "doc-preview");
        parts.insert_query("dstType", "html");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 查询文档 AIGC 元数据（`ci-process=DocAIGCMetadata`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/124905>
    /// - CI：<https://cloud.tencent.com/document/product/460/123077>
    pub async fn describe_doc_aigc_metadata(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeDocAigcMetadataResult>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::default();
        parts.insert_query("ci-process", "DocAIGCMetadata");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 获取文档元数据（`ci-process=doc-info`）
    ///
    /// 返回文档格式、总页数、大小、是否加密及创建/修改时间等。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/139810>
    pub async fn describe_doc_info(
        &self,
        key: impl Into<String>,
        opt: Option<DescribeDocInfoOptions>,
    ) -> CosResult<CosResponse<DescribeDocInfoResult>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.insert_query("ci-process", "doc-info");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 异步任务
    // -----------------------------------------------------------------------

    /// 提交文档转码任务（`POST /doc_jobs`，Tag=`DocProcess`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121092>
    /// - CI：<https://cloud.tencent.com/document/product/460/46942>
    pub async fn create_doc_process_job(
        &self,
        req: CreateDocProcessJobRequest,
    ) -> CosResult<CosResponse<CreateDocProcessJobResult>> {
        req.validate()?;
        self.post_doc_jobs(req).await
    }

    /// 查询指定文档转码任务（`GET /doc_jobs/{jobId}`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121093>
    /// - CI：<https://cloud.tencent.com/document/product/460/46943>
    pub async fn describe_doc_process_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeDocProcessJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;
        let url = self.client.make_ci_url(&format!("doc_jobs/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 拉取符合条件的文档转码任务（`GET /doc_jobs`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121094>
    /// - CI：<https://cloud.tencent.com/document/product/460/46944>
    pub async fn describe_doc_process_jobs(
        &self,
        opt: DescribeDocProcessJobsOptions,
    ) -> CosResult<CosResponse<DescribeDocProcessJobsResult>> {
        opt.validate()?;
        let url = self.client.make_ci_url("doc_jobs")?;
        let parts = RequestParts::from_options(Some(&opt))?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 提交文档 AIGC 元数据任务（`POST /doc_jobs`，Tag=`DocAIGCMetadata`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/124904>
    /// - CI：<https://cloud.tencent.com/document/product/460/123076>
    pub async fn create_doc_aigc_metadata_job(
        &self,
        req: CreateDocAigcMetadataJobRequest,
    ) -> CosResult<CosResponse<CreateDocAigcMetadataJobResult>> {
        req.validate()?;
        self.post_doc_jobs(req).await
    }

    /// 查询文档 AIGC 元数据任务（类型化 [`DocAigcMetadataJobDetail`]）
    pub async fn describe_doc_aigc_metadata_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeDocAigcMetadataJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;
        let url = self.client.make_ci_url(&format!("doc_jobs/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // helpers
    // -----------------------------------------------------------------------

    async fn get_doc_preview_binary(
        &self,
        key: String,
        opt: Option<&impl RequestOptions>,
    ) -> CosResult<ObjectGetResponse> {
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(opt)?;
        parts.insert_query("ci-process", "doc-preview");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        let resp = self.client.send(&request).await?;
        let resp = ensure_success(resp).await?;
        Ok(ObjectGetResponse::new(resp, false))
    }

    async fn post_doc_jobs<Req, Res>(&self, req: Req) -> CosResult<CosResponse<Res>>
    where
        Req: serde::Serialize,
        Res: crate::FromHttpResponse,
    {
        let url = self.client.make_ci_url("doc_jobs")?;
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
