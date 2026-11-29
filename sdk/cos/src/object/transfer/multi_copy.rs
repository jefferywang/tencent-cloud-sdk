//! 高层 MultiCopy：小对象单次 Copy，大对象分片 Upload Part - Copy

use futures_util::{StreamExt, stream};
use http::Method;
use url::Url;

use super::types::{MAX_PART_SIZE, MultiCopyOptions, MultiCopyOutcome, split_size_into_chunks};
use crate::{
    CosError, CosResult, Validate,
    object::{
        CompleteMultipartUploadRequest, CompletedPart, InitiateMultipartUploadOptions,
        ObjectCopyOptions, ObjectHeadOptions, ObjectHeadResponse, ObjectService,
        UploadPartCopyOptions,
    },
};

impl<'a> ObjectService<'a> {
    /// 高层拷贝：小对象走 [`copy`](Self::copy)，大对象自动分片并发 Upload Part - Copy
    ///
    /// 官方文档：
    /// - 分块复制概览：<https://cloud.tencent.com/document/product/436/14118>
    /// - Upload Part - Copy：<https://cloud.tencent.com/document/product/436/8287>
    ///
    /// `copy_source` 格式与 [`copy`](Self::copy) 相同（不含 `http(s)://`）：
    /// `<BucketName-APPID>.cos.<Region>.myqcloud.com/<SourceObjectKey>`，
    /// 可通过 `?versionId=` 指定版本。
    pub async fn multi_copy(
        &self,
        key: impl Into<String>,
        copy_source: impl Into<String>,
        opt: Option<MultiCopyOptions>,
    ) -> CosResult<MultiCopyOutcome> {
        let key = key.into();
        let copy_source = copy_source.into();
        let opt = opt.unwrap_or_default();
        opt.validate()?;

        if copy_source.starts_with("http://") || copy_source.starts_with("https://") {
            return Err(CosError::InvalidParameter(
                "copy_source must not include http(s):// scheme".into(),
            ));
        }

        let head = self.head_copy_source(&copy_source).await?;
        let total_bytes =
            head.headers
                .content_length
                .ok_or_else(|| CosError::InvalidResponseHeader {
                    name: "content-length".into(),
                    reason: "missing".into(),
                })?;

        let (chunks, _) = split_size_into_chunks(total_bytes, opt.part_size, true)?;
        if chunks.len() <= 1 && total_bytes <= MAX_PART_SIZE {
            let resp = self.copy(&key, &copy_source, opt.copy.clone()).await?;
            return Ok(MultiCopyOutcome::Copy(resp));
        }

        let init_opt = opt.copy.as_ref().map(initiate_from_copy);
        let init = self.initiate_multipart_upload(&key, init_opt).await?;
        let upload_id = init.data.upload_id;

        let concurrency = opt.concurrency.unwrap_or(1).max(1);
        let part_base = part_copy_opts_from_copy(opt.copy.as_ref());

        let mut stream = stream::iter(chunks.into_iter().map(|chunk| {
            let this = self;
            let key = key.clone();
            let upload_id = upload_id.clone();
            let copy_source = copy_source.clone();
            let mut part_opt = part_base.clone();
            part_opt.copy_source_range = Some(crate::format_range(
                chunk.offset,
                Some(chunk.offset + chunk.size - 1),
            ));
            async move {
                let resp = this
                    .upload_part_copy(&key, &upload_id, chunk.number, &copy_source, Some(part_opt))
                    .await?;
                let mut part = CompletedPart::new(chunk.number, resp.data.etag.clone());
                if let Some(crc) = resp.headers.crc64 {
                    part = part.with_integrity(crc, chunk.size);
                }
                Ok::<_, CosError>((chunk.number, part))
            }
        }))
        .buffer_unordered(concurrency);

        let mut completed = Vec::new();
        let mut first_err: Option<CosError> = None;
        while let Some(r) = stream.next().await {
            match r {
                Ok((_, part)) => completed.push(part),
                Err(e) => {
                    first_err = Some(e);
                    drop(stream);
                    break;
                }
            }
        }

        if let Some(e) = first_err {
            let _ = self.abort_multipart_upload(&key, &upload_id).await;
            return Err(e);
        }

        match self
            .complete_multipart_upload(
                &key,
                &upload_id,
                CompleteMultipartUploadRequest { parts: completed },
                None,
            )
            .await
        {
            Ok(r) => Ok(MultiCopyOutcome::Multipart(r)),
            Err(e) => {
                let _ = self.abort_multipart_upload(&key, &upload_id).await;
                Err(e)
            }
        }
    }

    /// 对 `copy_source`（host/key[?versionId=]）发起签名 HEAD，以获取源对象大小
    async fn head_copy_source(
        &self,
        copy_source: &str,
    ) -> CosResult<crate::CosResponse<ObjectHeadResponse>> {
        let (host, key, version_id) = parse_copy_source(copy_source)?;
        let scheme = self.client.bucket_url()?.scheme();
        // copy_source 中的对象键通常已 URL 编码，直接拼进 path，避免二次编码
        let mut url = Url::parse(&format!("{scheme}://{host}/{key}"))
            .map_err(|e| CosError::InvalidParameter(format!("invalid copy_source: {e}")))?;
        if let Some(v) = version_id {
            url.query_pairs_mut().append_pair("versionId", &v);
        }

        let request = self
            .client
            .build_request(url, Method::HEAD, None::<&ObjectHeadOptions>)?;
        self.client.execute(request).await
    }
}

fn parse_copy_source(source: &str) -> CosResult<(String, String, Option<String>)> {
    let (host, rest) = source.split_once('/').ok_or_else(|| {
        CosError::InvalidParameter(format!("invalid copy_source format: {source}"))
    })?;
    if host.is_empty() || rest.is_empty() {
        return Err(CosError::InvalidParameter(format!(
            "invalid copy_source format: {source}"
        )));
    }
    let (key, version) = match rest.split_once("?versionId=") {
        Some((k, v)) => (k.to_string(), Some(v.to_string())),
        None => (rest.to_string(), None),
    };
    Ok((host.to_string(), key, version))
}

fn initiate_from_copy(opt: &ObjectCopyOptions) -> InitiateMultipartUploadOptions {
    InitiateMultipartUploadOptions {
        cache_control: opt.cache_control.clone(),
        content_disposition: opt.content_disposition.clone(),
        content_encoding: opt.content_encoding.clone(),
        content_type: opt.content_type.clone(),
        expires: opt.expires.clone(),
        metadata: opt.metadata.clone(),
        storage_class: opt.storage_class.clone(),
        tagging: opt.tagging.clone(),
        forbid_overwrite: opt.forbid_overwrite,
        acl: opt.acl.clone(),
        sse: opt.sse.clone(),
    }
}

fn part_copy_opts_from_copy(opt: Option<&ObjectCopyOptions>) -> UploadPartCopyOptions {
    let Some(opt) = opt else {
        return UploadPartCopyOptions::default();
    };
    UploadPartCopyOptions {
        copy_source_range: None,
        copy_source_if_modified_since: opt.if_modified_since.clone(),
        copy_source_if_unmodified_since: opt.if_unmodified_since.clone(),
        copy_source_if_match: opt.if_match.clone(),
        copy_source_if_none_match: opt.if_none_match.clone(),
        source_sse_custom_algorithm: opt.source_sse_custom_algorithm.clone(),
        source_sse_custom_key: opt.source_sse_custom_key.clone(),
        source_sse_custom_key_md5: opt.source_sse_custom_key_md5.clone(),
    }
}
