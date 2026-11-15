//! 文件处理 API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosError, CosRequest, CosResponse, CosResult, RequestParts, ensure_non_empty_str};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 服务 / 队列
    // -----------------------------------------------------------------------

    /// 开通文件处理服务（`POST /file_bucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121021>
    pub async fn create_file_bucket(&self) -> CosResult<CosResponse<CreateFileBucketResult>> {
        let url = self.client.make_ci_url("file_bucket")?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询文件处理服务（`GET /file_bucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121022>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121023>
    pub async fn delete_file_bucket(&self) -> CosResult<CosResponse<DeleteFileBucketResult>> {
        let url = self.client.make_ci_url("file_bucket")?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询文件处理队列（`GET /file_queue`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121024>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121025>
    pub async fn update_file_queue(
        &self,
        queue_id: impl Into<String>,
        req: UpdateFileQueueRequest,
    ) -> CosResult<CosResponse<UpdateFileQueueResult>> {
        let queue_id = queue_id.into();
        ensure_non_empty_str(&queue_id, "queue_id")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.state, "State")?;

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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121027>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121033>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121028>
    pub async fn create_file_hash_code_job(
        &self,
        req: CreateFileHashCodeJobRequest,
    ) -> CosResult<CosResponse<CreateFileHashCodeJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(&req.operation.file_hash_code_config.r#type, "Type")?;
        self.post_jobs(req).await
    }

    /// 提交文件解压任务（Tag=`FileUncompress`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/116003>
    pub async fn create_file_uncompress_job(
        &self,
        req: CreateFileUncompressJobRequest,
    ) -> CosResult<CosResponse<CreateFileUncompressJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(
            req.operation.output.region.as_deref().unwrap_or(""),
            "Output.Region",
        )?;
        ensure_non_empty_str(
            req.operation.output.bucket.as_deref().unwrap_or(""),
            "Output.Bucket",
        )?;
        self.post_jobs(req).await
    }

    /// 提交多文件打包压缩任务（Tag=`FileCompress`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121031>
    pub async fn create_file_compress_job(
        &self,
        req: CreateFileCompressJobRequest,
    ) -> CosResult<CosResponse<CreateFileCompressJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.operation.file_compress_config.format, "Format")?;
        ensure_non_empty_str(&req.operation.file_compress_config.flatten, "Flatten")?;
        let cfg = &req.operation.file_compress_config;
        let has_source = cfg.url_list.as_ref().is_some_and(|s| !s.is_empty())
            || cfg.prefix.as_ref().is_some_and(|s| !s.is_empty())
            || !cfg.key_config.is_empty();
        if !has_source {
            return Err(CosError::InvalidParameter(
                "FileCompressConfig.UrlList, Prefix or KeyConfig is required".into(),
            ));
        }
        ensure_non_empty_str(
            req.operation.output.region.as_deref().unwrap_or(""),
            "Output.Region",
        )?;
        ensure_non_empty_str(
            req.operation.output.bucket.as_deref().unwrap_or(""),
            "Output.Bucket",
        )?;
        ensure_non_empty_str(
            req.operation.output.object.as_deref().unwrap_or(""),
            "Output.Object",
        )?;
        self.post_jobs(req).await
    }

    /// 查询文件处理任务（`GET /file_jobs/{jobId}`，最多 10 个 ID）
    ///
    /// 适用于哈希 / 解压 / 打包任务结果查询。
    ///
    /// 官方文档：
    /// - <https://cloud.tencent.com/document/product/436/121029>
    /// - <https://cloud.tencent.com/document/product/436/116004>
    /// - <https://cloud.tencent.com/document/product/436/121032>
    pub async fn describe_file_process_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeFileProcessJobResult>> {
        let job_ids = job_ids.into();
        ensure_non_empty_str(&job_ids, "job_ids")?;
        let url = self.client.make_ci_url(&format!("file_jobs/{job_ids}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }
}
