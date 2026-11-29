//! 文件处理 API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{
    CosRequest, CosResponse, CosResult, FromHttpResponse, RequestParts, Validate,
    ensure_non_empty_str,
};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 服务 / 队列
    // -----------------------------------------------------------------------

    /// 开通文件处理服务（`POST /file_bucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121021>
    /// - CI：<https://cloud.tencent.com/document/product/460/86377>
    pub async fn create_file_bucket(&self) -> CosResult<CosResponse<CreateFileBucketResult>> {
        let url = self.client.make_ci_url("file_bucket")?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询文件处理服务（`GET /file_bucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121022>
    /// - CI：<https://cloud.tencent.com/document/product/460/95747>
    pub async fn describe_file_buckets(
        &self,
        opt: Option<DescribeFileBucketsOptions>,
    ) -> CosResult<CosResponse<DescribeFileBucketsResult>> {
        let url = self.client.make_ci_url("file_bucket")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 关闭文件处理服务（`DELETE /file_bucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121023>
    /// - CI：<https://cloud.tencent.com/document/product/460/95748>
    pub async fn delete_file_bucket(&self) -> CosResult<CosResponse<DeleteFileBucketResult>> {
        let url = self.client.make_ci_url("file_bucket")?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询文件处理队列（`GET /file_queue`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121024>
    /// - CI：<https://cloud.tencent.com/document/product/460/86421>
    pub async fn describe_file_queues(
        &self,
        opt: Option<DescribeFileQueuesOptions>,
    ) -> CosResult<CosResponse<DescribeFileQueuesResult>> {
        let url = self.client.make_ci_url("file_queue")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 更新文件处理队列（`PUT /file_queue/{queueId}`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121025>
    /// - CI：<https://cloud.tencent.com/document/product/460/86420>
    pub async fn update_file_queue(
        &self,
        queue_id: impl Into<String>,
        req: UpdateFileQueueRequest,
    ) -> CosResult<CosResponse<UpdateFileQueueResult>> {
        let queue_id = queue_id.into();
        ensure_non_empty_str(&queue_id, "queue_id")?;
        req.validate()?;

        let url = self.client.make_ci_url(&format!("file_queue/{queue_id}"))?;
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
    // 同步处理
    // -----------------------------------------------------------------------

    /// 哈希值计算同步请求（`ci-process=filehash`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121027>
    /// - CI：<https://cloud.tencent.com/document/product/460/83084>
    pub async fn describe_file_hash(
        &self,
        key: impl Into<String>,
        opt: FileHashOptions,
    ) -> CosResult<CosResponse<DescribeFileHashResult>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        ensure_non_empty_str(&opt.r#type, "type")?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_query("ci-process", "filehash");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 压缩包预览（`ci-process=zippreview`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121033>
    /// - CI：<https://cloud.tencent.com/document/product/460/93030>
    pub async fn zip_preview(
        &self,
        key: impl Into<String>,
        opt: Option<ZipPreviewOptions>,
    ) -> CosResult<CosResponse<ZipPreviewResult>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.insert_query("ci-process", "zippreview");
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

    /// 提交哈希值计算任务（Tag=`FileHashCode`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121028>
    /// - CI：<https://cloud.tencent.com/document/product/460/83085>
    pub async fn create_file_hash_code_job(
        &self,
        req: CreateFileHashCodeJobRequest,
    ) -> CosResult<CosResponse<CreateFileHashCodeJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交文件解压任务（Tag=`FileUncompress`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/116003>
    /// - CI：<https://cloud.tencent.com/document/product/460/83087>
    pub async fn create_file_uncompress_job(
        &self,
        req: CreateFileUncompressJobRequest,
    ) -> CosResult<CosResponse<CreateFileUncompressJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交多文件打包压缩任务（Tag=`FileCompress`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121031>
    /// - CI：<https://cloud.tencent.com/document/product/460/83091>
    pub async fn create_file_compress_job(
        &self,
        req: CreateFileCompressJobRequest,
    ) -> CosResult<CosResponse<CreateFileCompressJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 查询文件处理任务（`GET /file_jobs/{jobId}`，最多 10 个 ID）
    ///
    /// 返回兼容三 Tag 的公共字段视图 [`DescribeFileProcessJobResult`]。
    /// 若需要某 Tag 的完整 `Operation`，请使用类型化方法，例如
    /// [`describe_file_hash_code_job`](Self::describe_file_hash_code_job)。
    ///
    /// 官方文档：
    /// - 查询哈希：COS <https://cloud.tencent.com/document/product/436/121029> · CI <https://cloud.tencent.com/document/product/460/83086>
    /// - 查询解压：COS <https://cloud.tencent.com/document/product/436/116004> · CI <https://cloud.tencent.com/document/product/460/83088>
    /// - 查询打包：COS <https://cloud.tencent.com/document/product/436/121032> · CI <https://cloud.tencent.com/document/product/460/83092>
    pub async fn describe_file_process_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeFileProcessJobResult>> {
        self.describe_file_job_as(job_ids).await
    }

    /// 查询文件哈希任务（类型化 [`FileHashCodeJobDetail`]）
    pub async fn describe_file_hash_code_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeFileHashCodeJobResult>> {
        self.describe_file_job_as(job_ids).await
    }

    /// 查询文件解压任务（类型化 [`FileUncompressJobDetail`]）
    pub async fn describe_file_uncompress_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeFileUncompressJobResult>> {
        self.describe_file_job_as(job_ids).await
    }

    /// 查询文件打包任务（类型化 [`FileCompressJobDetail`]）
    pub async fn describe_file_compress_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeFileCompressJobResult>> {
        self.describe_file_job_as(job_ids).await
    }

    /// 以指定响应类型查询文件处理任务（`GET /file_jobs/{jobId}`）
    ///
    /// 供类型化 `describe_file_*_job` 复用；`R` 为对应 `Describe*JobResult`。
    pub(crate) async fn describe_file_job_as<R: FromHttpResponse>(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<R>> {
        let job_ids = job_ids.into();
        ensure_non_empty_str(&job_ids, "job_ids")?;
        let url = self.client.make_ci_url(&format!("file_jobs/{job_ids}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }
}
