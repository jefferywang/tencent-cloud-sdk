//! 分块上传 API

use bytes::Bytes;
use http::Method;

use super::super::ObjectService;
use super::*;
use crate::{
    CosError, CosRequest, CosResponse, CosResult, RequestParts, Validate, ensure_in_range,
    helper::{cal_crc64, md5_base64, verify_crc64},
};

impl<'a> ObjectService<'a> {
    /// 初始化分块上传
    ///
    /// 对应 COS API: Initiate Multipart Upload
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7746>
    ///
    /// 成功后返回 `UploadId`，用于后续 Upload Part / Complete / Abort。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `opt` - 元数据、ACL、SSE 等选项；`content_type` 为 COS 必选头部
    pub async fn initiate_multipart_upload(
        &self,
        key: impl Into<String>,
        opt: Option<InitiateMultipartUploadOptions>,
    ) -> CosResult<CosResponse<InitiateMultipartUploadResult>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("uploads");

        let request = self.client.build_request(url, Method::POST, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 上传分块
    ///
    /// 对应 COS API: Upload Part
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7750>
    ///
    /// 分块编号范围 1–10000，单块大小 1MB–5GB（最后一块可小于 1MB）。
    /// 成功后的分块 ETag 在 [`CosResponse::headers`](crate::CosResponse::headers) 的 `etag` 字段中，
    /// Complete 时需原样提交。若 Initiate 时启用了服务端加密，[`UploadPartResponse::sse`]
    /// 会包含对应的 SSE 响应头。
    ///
    /// # Arguments
    /// * `key` - 与 Initiate 时相同的对象键
    /// * `upload_id` - Initiate 返回的 UploadId
    /// * `part_number` - 分块编号（1–10000）
    /// * `data` - 分块内容
    /// * `opt` - 可选限速、SSE-C 等
    ///
    /// 当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 为 `true` 时，会将本地
    /// 分块 CRC64 与响应头 `x-cos-hash-crc64ecma` 比对。
    pub async fn upload_part(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        part_number: u32,
        data: impl Into<Bytes>,
        opt: Option<UploadPartOptions>,
    ) -> CosResult<CosResponse<UploadPartResponse>> {
        ensure_in_range(&part_number, 1..=10000, "part_number")?;

        let data = data.into();
        let local_crc = self.client.config.enable_crc.then(|| cal_crc64(&data));

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("partNumber", &part_number.to_string())
            .append_pair("uploadId", &upload_id.into());

        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        request.body = Some(data);
        let resp = self.client.execute(request).await?;
        if let Some(local_crc) = local_crc {
            verify_crc64(true, resp.headers.crc64, local_crc)?;
        }
        Ok(resp)
    }

    /// 分块拷贝
    ///
    /// 对应 COS API: Upload Part - Copy
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8287>
    ///
    /// 将源对象（或其字节范围）复制为当前分块上传任务中的一个分块。
    /// 允许的分块大小为 1MB–5GB。
    ///
    /// # Arguments
    /// * `key` - 目标对象键（与 Initiate 时相同）
    /// * `upload_id` - Initiate 返回的 UploadId
    /// * `part_number` - 分块编号（1–10000）
    /// * `copy_source` - 源对象 URL（不含 `https://`），格式同 [`copy`](Self::copy)
    /// * `opt` - 字节范围、条件拷贝、SSE-C 等
    pub async fn upload_part_copy(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        part_number: u32,
        copy_source: impl Into<String>,
        opt: Option<UploadPartCopyOptions>,
    ) -> CosResult<CosResponse<CopyPartResult>> {
        ensure_in_range(&part_number, 1..=10000, "part_number")?;

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("partNumber", &part_number.to_string())
            .append_pair("uploadId", &upload_id.into());

        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        let headers = request.headers.get_or_insert_with(http::HeaderMap::new);
        headers.insert(
            "x-cos-copy-source",
            copy_source
                .into()
                .parse()
                .map_err(|e| CosError::InvalidConfig(format!("invalid x-cos-copy-source: {e}")))?,
        );
        self.client.execute(request).await
    }

    /// 完成分块上传
    ///
    /// 对应 COS API: Complete Multipart Upload
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7742>
    ///
    /// 提交所有分块的 PartNumber 与 ETag 以合并为完整对象。
    /// SDK 会按 PartNumber 升序排序，并自动设置 `Content-MD5`。
    ///
    /// 可通过 [`CompleteMultipartUploadOptions::return_body`] 携带
    /// [ReturnBody](https://cloud.tencent.com/document/product/436/97529)；
    /// 结果在 [`CompleteMultipartUploadResult::return_body_result`]。
    ///
    /// 当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 为 `true`，且每个
    /// [`CompletedPart`] 都通过 [`CompletedPart::with_integrity`] /
    /// [`CompletedPart::from_upload_part`] 带上了 CRC（从第二块起还需 `size`）时，
    /// 会用 `crc64_combine` 合并后与 Complete 响应头比对。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `upload_id` - Initiate 返回的 UploadId
    /// * `req` - 分块列表
    /// * `opt` - 禁止覆盖、分块数量限制、ReturnBody 等
    pub async fn complete_multipart_upload(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        mut req: CompleteMultipartUploadRequest,
        opt: Option<CompleteMultipartUploadOptions>,
    ) -> CosResult<CosResponse<CompleteMultipartUploadResult>> {
        req.validate()?;
        req.parts.sort_by_key(|p| p.part_number);
        let local_crc = self
            .client
            .config
            .enable_crc
            .then(|| combine_completed_part_crcs(&req.parts))
            .flatten();

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("uploadId", &upload_id.into());

        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        let resp = self.client.execute(request).await?;
        if let Some(local_crc) = local_crc {
            verify_crc64(true, resp.headers.crc64, local_crc)?;
        }
        Ok(resp)
    }

    /// 舍弃分块上传
    ///
    /// 对应 COS API: Abort Multipart Upload
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7740>
    ///
    /// 删除已上传的分块并终止该 UploadId。成功时通常返回 HTTP 204。
    pub async fn abort_multipart_upload(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("uploadId", &upload_id.into());
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 列出进行中的分块上传
    ///
    /// 对应 COS API: List Multipart Uploads
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7736>
    ///
    /// 单次最多返回 1000 条。
    pub async fn list_multipart_uploads(
        &self,
        opt: Option<ListMultipartUploadsOptions>,
    ) -> CosResult<CosResponse<ListMultipartUploadsResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("uploads");
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 列出指定 UploadId 下已上传的分块
    ///
    /// 对应 COS API: List Parts
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7747>
    ///
    /// 单次最多返回 1000 条。
    pub async fn list_parts(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        opt: Option<ListPartsOptions>,
    ) -> CosResult<CosResponse<ListPartsResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("uploadId", &upload_id.into());
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }
}
