//! 图片处理 / 样式 API

use http::Method;
use serde_json::Value;

use super::super::CiService;
use super::*;
use crate::{
    CosRequest, CosResponse, CosResult, FromResponseHeaders, RequestParts, ResponseMeta, Validate,
    ensure_non_empty_str, ensure_success, object::ObjectGetResponse,
};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 云上数据处理
    // -----------------------------------------------------------------------

    /// 对已存在对象执行图片持久化处理（`POST /{key}?image_process`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115609>
    pub async fn image_process(
        &self,
        key: impl Into<String>,
        ops: &PicOperations,
    ) -> CosResult<CosResponse<ImageProcessUploadResult>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        ops.validate()?;

        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::default();
        parts.insert_query("image_process", "");
        parts.insert_header("pic-operations", &ops.to_json()?)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }

    /// 下载时处理：对对象 GET，并以处理规则作为空值查询参数
    ///
    /// `rule` 形如 `imageMogr2/thumbnail/!50p` 或 `imageView2/1/w/400`。
    pub async fn get_with_image_rule(
        &self,
        key: impl Into<String>,
        rule: impl AsRef<str>,
    ) -> CosResult<ObjectGetResponse> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        let rule = rule.as_ref();
        ensure_non_empty_str(rule, "rule")?;

        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::default();
        parts.insert_query(rule, "");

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

    /// 获取图片基本信息（`?imageInfo`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113308>
    pub async fn describe_image_info(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<ImageInfoResult>> {
        self.get_image_query(key, "imageInfo").await
    }

    /// 获取图片主色调（`?imageAve`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113310>
    pub async fn describe_image_ave(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<ImageAveResult>> {
        self.get_image_query(key, "imageAve").await
    }

    /// 获取图片 EXIF（`?exif`），响应为 JSON 对象
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113309>
    pub async fn describe_image_exif(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<Value>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;

        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::default();
        parts.insert_query("exif", "");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        let resp = self.client.send(&request).await?;
        let resp = ensure_success(resp).await?;
        let status_code = resp.status().as_u16();
        let headers = resp.headers().clone();
        let body = resp.bytes().await?;
        let data: Value = serde_json::from_slice(&body)?;
        Ok(CosResponse {
            data,
            status_code,
            headers: ResponseMeta::from_headers(&headers)?,
        })
    }

    // -----------------------------------------------------------------------
    // 样式管理（pic 域名）
    // -----------------------------------------------------------------------

    /// 增加图片样式（`PUT /?style`，Host 为 `.pic.`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119416>
    pub async fn add_image_style(&self, req: AddImageStyleRequest) -> CosResult<CosResponse<()>> {
        req.validate()?;

        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("style", "");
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

    /// 查询图片样式（`GET /?style`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119417>
    pub async fn describe_image_styles(
        &self,
        req: Option<DescribeImageStylesRequest>,
    ) -> CosResult<CosResponse<DescribeImageStylesResult>> {
        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("style", "");
        if let Some(body) = req.as_ref() {
            parts.set_xml_body(body)?;
        }

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 删除图片样式（`DELETE /?style`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119418>
    pub async fn delete_image_style(
        &self,
        req: DeleteImageStyleRequest,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;

        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("style", "");
        parts.set_xml_body(&req)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::DELETE)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 原图保护 / 异常检测（同步）
    // -----------------------------------------------------------------------

    /// 获取原图（原图保护开启时，`?ci-process=originImage`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119346>
    pub async fn get_origin_image(&self, key: impl Into<String>) -> CosResult<ObjectGetResponse> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;

        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::default();
        parts.insert_query("ci-process", "originImage");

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

    /// 异常图片检测（同步，`?imageInspect`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115602>
    pub async fn inspect_image(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<ImageInspectResult>> {
        self.get_image_query(key, "imageInspect").await
    }

    // -----------------------------------------------------------------------
    // 极智压缩 / Guetzli（pic 域名）
    // -----------------------------------------------------------------------

    /// 开通极智压缩（`PUT /?image-slim`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113320>
    pub async fn put_image_slim(&self, req: PutImageSlimRequest) -> CosResult<CosResponse<()>> {
        req.validate()?;

        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("image-slim", "");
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

    /// 查询极智压缩状态（`GET /?image-slim`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113322>
    pub async fn describe_image_slim(&self) -> CosResult<CosResponse<DescribeImageSlimResult>> {
        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("image-slim", "");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }

    /// 关闭极智压缩（`DELETE /?image-slim`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113321>
    pub async fn delete_image_slim(&self) -> CosResult<CosResponse<()>> {
        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("image-slim", "");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::DELETE)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }

    /// 开通 Guetzli 压缩（`PUT /?guetzli`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119420>
    pub async fn put_guetzli(&self) -> CosResult<CosResponse<()>> {
        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("guetzli", "");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }

    /// 查询 Guetzli 状态（`GET /?guetzli`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119421>
    pub async fn describe_guetzli(&self) -> CosResult<CosResponse<DescribeGuetzliResult>> {
        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("guetzli", "");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }

    /// 关闭 Guetzli 压缩（`DELETE /?guetzli`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119422>
    pub async fn delete_guetzli(&self) -> CosResult<CosResponse<()>> {
        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("guetzli", "");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::DELETE)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 防盗链 / 原图保护（pic 域名）
    // -----------------------------------------------------------------------

    /// 设置图片防盗链（`PUT /?hotlink`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/30116>
    pub async fn set_hot_link(&self, req: SetHotLinkRequest) -> CosResult<CosResponse<()>> {
        req.validate()?;

        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("hotlink", "");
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

    /// 查询图片防盗链（`GET /?hotlink`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/30115>
    pub async fn get_hot_link(&self) -> CosResult<CosResponse<GetHotLinkResult>> {
        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("hotlink", "");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }

    /// 开通原图保护（`PUT /?origin-protect`）
    ///
    /// 开通后需配合样式访问；请在请求体中指定生效后缀。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/30121>
    pub async fn open_origin_protect(
        &self,
        req: OpenOriginProtectRequest,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;

        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("origin-protect", "");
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

    /// 查询原图保护状态（`GET /?origin-protect`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/30120>
    pub async fn get_origin_protect(&self) -> CosResult<CosResponse<GetOriginProtectResult>> {
        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("origin-protect", "");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }

    /// 关闭原图保护（`DELETE /?origin-protect`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/30122>
    pub async fn close_origin_protect(&self) -> CosResult<CosResponse<()>> {
        let url = self.client.make_pic_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("origin-protect", "");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::DELETE)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 图片处理（异步）：PicBucket / 模板 / 任务 / 队列
    // -----------------------------------------------------------------------

    /// 开通图片处理（异步）服务（`POST /picbucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115291>
    pub async fn create_pic_process_bucket(
        &self,
    ) -> CosResult<CosResponse<CreatePicProcessBucketResult>> {
        let url = self.client.make_ci_url("picbucket")?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询图片处理（异步）服务（`GET /picbucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115292>
    pub async fn describe_pic_process_buckets(
        &self,
        opt: Option<DescribePicProcessBucketsOptions>,
    ) -> CosResult<CosResponse<DescribePicProcessBucketsResult>> {
        let url = self.client.make_ci_url("picbucket")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 关闭图片处理（异步）服务（`DELETE /picbucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115293>
    pub async fn delete_pic_process_bucket(
        &self,
    ) -> CosResult<CosResponse<DeletePicProcessBucketResult>> {
        let url = self.client.make_ci_url("picbucket")?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 创建图片处理模板（`POST /template`，Tag=`PicProcess`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119457>
    pub async fn create_pic_process_template(
        &self,
        req: CreatePicProcessTemplateRequest,
    ) -> CosResult<CosResponse<CreatePicProcessTemplateResult>> {
        req.validate()?;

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

    /// 更新图片处理模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119458>
    pub async fn update_pic_process_template(
        &self,
        template_id: impl Into<String>,
        req: CreatePicProcessTemplateRequest,
    ) -> CosResult<CosResponse<CreatePicProcessTemplateResult>> {
        let template_id = template_id.into();
        ensure_non_empty_str(&template_id, "template_id")?;
        req.validate()?;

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

    /// 提交图片处理任务（`POST /jobs`，Tag=`PicProcess`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119455>
    ///
    /// 查询可用 [`describe_pic_process_job`](CiService::describe_pic_process_job)。
    pub async fn create_pic_process_job(
        &self,
        req: CreatePicProcessJobRequest,
    ) -> CosResult<CosResponse<CreatePicProcessJobResult>> {
        req.validate()?;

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

    /// 提交异常图片检测任务（`POST /jobs`，Tag=`ImageInspect`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119432>
    pub async fn create_image_inspect_job(
        &self,
        req: CreateImageInspectJobRequest,
    ) -> CosResult<CosResponse<CreateImageInspectJobResult>> {
        req.validate()?;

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

    /// 查询图片处理任务（类型化 [`PicProcessJobDetail`]）
    pub async fn describe_pic_process_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribePicProcessJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询异常图片检测任务（类型化 [`ImageInspectJobDetail`]）
    pub async fn describe_image_inspect_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeImageInspectJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询图片处理（异步）队列（`GET /picqueue`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115294>
    pub async fn describe_pic_process_queues(
        &self,
        opt: Option<DescribePicProcessQueuesOptions>,
    ) -> CosResult<CosResponse<DescribePicProcessQueuesResult>> {
        let url = self.client.make_ci_url("picqueue")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 更新图片处理（异步）队列（`PUT /picqueue/{queueId}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115295>
    pub async fn update_pic_process_queue(
        &self,
        queue_id: impl Into<String>,
        req: UpdatePicProcessQueueRequest,
    ) -> CosResult<CosResponse<UpdatePicProcessQueueResult>> {
        let queue_id = queue_id.into();
        ensure_non_empty_str(&queue_id, "queue_id")?;
        req.validate()?;

        let url = self.client.make_ci_url(&format!("picqueue/{queue_id}"))?;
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

    async fn get_image_query<T: crate::FromHttpResponse>(
        &self,
        key: impl Into<String>,
        query: &str,
    ) -> CosResult<CosResponse<T>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;

        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::default();
        parts.insert_query(query, "");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }
}
