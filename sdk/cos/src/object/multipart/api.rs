//! 分块上传 API

use std::path::Path;

use bytes::Bytes;
use http::Method;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

use super::super::ObjectService;
use super::*;
use crate::{
    CosError, CosRequest, CosResponse, CosResult, RequestParts, Validate, ensure_in_range,
    helper::{cal_crc64, cal_crc64_file_range, md5_base64, verify_crc64},
    is_no_such_upload_error, is_not_found_error,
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
    /// * `opt` - 元数据、ACL、SSE 等选项。官方文档将 `Content-Type` 标为必选；
    ///   未指定或为空时 SDK 默认发送 `application/octet-stream`
    pub async fn initiate_multipart_upload(
        &self,
        key: impl Into<String>,
        opt: Option<InitiateMultipartUploadOptions>,
    ) -> CosResult<CosResponse<InitiateMultipartUploadResult>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("uploads");

        let opt = opt.unwrap_or_default().with_required_content_type();
        let request = self.client.build_request(url, Method::POST, Some(&opt))?;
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

    /// 流式上传本地文件中的一个分块
    ///
    /// 对应 COS API: Upload Part
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7750>
    ///
    /// 从 `local_path` 的 [`FilePartRange`] 指定区间流式上传，不会把整块读入内存。
    /// 流式请求体无法重放，因此**不参与重试**（与 [`upload_part`](Self::upload_part) 不同）。
    ///
    /// 当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 为 `true` 时，会先流式
    /// 计算该区间 CRC64，上传后再与响应头比对（多一次本地读盘）。
    pub async fn upload_part_file(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        part_number: u32,
        local_path: impl AsRef<Path>,
        range: FilePartRange,
        opt: Option<UploadPartOptions>,
    ) -> CosResult<CosResponse<UploadPartResponse>> {
        ensure_in_range(&part_number, 1..=10000, "part_number")?;

        let local_path = local_path.as_ref();
        let local_crc = if self.client.config.enable_crc {
            Some(
                cal_crc64_file_range(local_path, range.offset, range.size)
                    .await
                    .map_err(CosError::Io)?,
            )
        } else {
            None
        };

        let mut file = tokio::fs::File::open(local_path)
            .await
            .map_err(CosError::Io)?;
        file.seek(std::io::SeekFrom::Start(range.offset))
            .await
            .map_err(CosError::Io)?;
        let limited = file.take(range.size);
        let stream = tokio_util::io::ReaderStream::new(limited);
        let body = reqwest::Body::wrap_stream(stream);

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("partNumber", &part_number.to_string())
            .append_pair("uploadId", &upload_id.into());

        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.insert_header("content-length", &range.size)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .stream(body)
            .build();

        let resp = self.client.execute_streaming(request).await?;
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

    /// 完成分块上传，并在 `NoSuchUpload` 时用 HEAD 兜底确认对象是否已合并
    ///
    /// 对应 COS API: Complete Multipart Upload
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7742>
    ///
    /// Complete 在服务端不是幂等的：合并成功后 UploadId 失效，客户端若未收到成功响应再
    /// 重试会得到 `404 NoSuchUpload`，但对象可能已生成。本方法在 Complete 返回
    /// [`is_no_such_upload_error`] 时对同一 key 做 HEAD：
    /// - 对象不存在 → 返回原 Complete 错误
    /// - HEAD 失败 → 返回原 Complete 错误
    /// - HEAD 成功且未指定 `expected_crc64` → 视为成功，用 HEAD 元数据构造结果
    /// - HEAD 成功且指定了 `expected_crc64` → 与 `x-cos-hash-crc64ecma` 一致才视为成功
    ///
    /// 入参与 [`complete_multipart_upload`](Self::complete_multipart_upload) 一致，额外的
    /// `expected_crc64` 仅用于兜底比对，不参与 HTTP 请求。
    pub async fn complete_multipart_upload_with_head(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        req: CompleteMultipartUploadRequest,
        opt: Option<CompleteMultipartUploadOptions>,
        expected_crc64: Option<u64>,
    ) -> CosResult<CosResponse<CompleteMultipartUploadResult>> {
        let key = key.into();
        match self
            .complete_multipart_upload(&key, upload_id, req, opt)
            .await
        {
            Ok(resp) => Ok(resp),
            Err(e) if is_no_such_upload_error(&e) => {
                self.complete_with_head_fallback(&key, expected_crc64, e)
                    .await
            }
            Err(e) => Err(e),
        }
    }

    async fn complete_with_head_fallback(
        &self,
        key: &str,
        expected_crc64: Option<u64>,
        cause: CosError,
    ) -> CosResult<CosResponse<CompleteMultipartUploadResult>> {
        let head = match self.head(key, None).await {
            Ok(h) => h,
            Err(e) if is_not_found_error(&e) => return Err(cause),
            Err(_) => return Err(cause),
        };

        if let Some(want) = expected_crc64 {
            if head.headers.crc64.is_none() {
                return Err(cause);
            }
            verify_crc64(true, head.headers.crc64, want)?;
        }

        let location = self
            .client
            .make_bucket_url(key)
            .map(|u| u.to_string())
            .unwrap_or_default();

        Ok(CosResponse {
            status_code: head.status_code,
            headers: head.headers.clone(),
            data: CompleteMultipartUploadResult {
                location,
                bucket: String::new(),
                key: key.to_string(),
                etag: head.headers.etag.clone().unwrap_or_default(),
                return_body_result: None,
                version_id: head.data.version_id.clone(),
                sse: head.data.sse.clone(),
            },
        })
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
    ///
    /// 指定 `encoding_type = "url"` 时，SDK 会自动解码
    /// `Upload.Key`、`Prefix`、`KeyMarker`、`NextKeyMarker`、`Delimiter`、`CommonPrefixes.Prefix`。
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
        let mut resp: CosResponse<ListMultipartUploadsResult> =
            self.client.execute(request).await?;
        resp.data.decode_url_encoding()?;
        Ok(resp)
    }

    /// 列出指定 UploadId 下已上传的分块
    ///
    /// 对应 COS API: List Parts
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7747>
    ///
    /// 单次最多返回 1000 条。
    ///
    /// 指定 `encoding_type = "url"` 时，SDK 会自动解码响应中的对象键 `Key`。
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
        let mut resp: CosResponse<ListPartsResult> = self.client.execute(request).await?;
        resp.data.decode_url_encoding()?;
        Ok(resp)
    }
}
