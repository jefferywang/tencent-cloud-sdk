//! 从任意 HTTP(S) URL 下载内容并分片上传到 COS

use bytes::Bytes;
use futures_util::StreamExt;

use super::types::PutFromUrlOptions;
use crate::{
    CosError, CosResponse, CosResult, Validate,
    object::{CompleteMultipartUploadRequest, CompletedPart, ObjectService},
};

impl<'a> ObjectService<'a> {
    /// 从 `download_url` 拉取内容并分片上传到当前桶
    ///
    /// 非独立 REST：使用独立 HTTP 客户端跟随重定向下载，再复用
    /// [`initiate_multipart_upload`](Self::initiate_multipart_upload) /
    /// [`upload_part`](Self::upload_part) /
    /// [`complete_multipart_upload`](Self::complete_multipart_upload)。
    ///
    /// 失败时会尝试 [`abort_multipart_upload`](Self::abort_multipart_upload)。
    /// 空响应用一个空分块完成上传（与常见 SDK 行为一致）。
    pub async fn put_from_url(
        &self,
        key: impl Into<String>,
        download_url: impl AsRef<str>,
        opt: Option<PutFromUrlOptions>,
    ) -> CosResult<CosResponse<crate::object::CompleteMultipartUploadResult>> {
        let key = key.into();
        let opt = opt.unwrap_or_default();
        opt.validate()?;

        let part_size = opt.part_size.unwrap_or(8 * 1024 * 1024);

        let init = self
            .initiate_multipart_upload(&key, opt.initiate.clone())
            .await?;
        let upload_id = init.data.upload_id.clone();

        let result = self
            .put_from_url_inner(&key, &upload_id, download_url.as_ref(), part_size)
            .await;

        match result {
            Ok(resp) => Ok(resp),
            Err(e) => {
                let _ = self.abort_multipart_upload(&key, &upload_id).await;
                Err(e)
            }
        }
    }

    async fn put_from_url_inner(
        &self,
        key: &str,
        upload_id: &str,
        download_url: &str,
        part_size: u64,
    ) -> CosResult<CosResponse<crate::object::CompleteMultipartUploadResult>> {
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::limited(10))
            .build()
            .map_err(|e| CosError::Internal(format!("build http client: {e}")))?;

        let resp = http
            .get(download_url)
            .send()
            .await
            .map_err(CosError::Http)?;
        if !resp.status().is_success() {
            return Err(CosError::InvalidParameter(format!(
                "download_url response status is {}: {}",
                resp.status().as_u16(),
                resp.status()
            )));
        }

        let mut stream = resp.bytes_stream();
        let mut buf = Vec::with_capacity(part_size as usize);
        let mut completed = Vec::new();
        let mut part_number: u32 = 0;

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(CosError::Http)?;
            let mut offset = 0usize;
            while offset < chunk.len() {
                let space = (part_size as usize).saturating_sub(buf.len());
                let take = space.min(chunk.len() - offset);
                buf.extend_from_slice(&chunk[offset..offset + take]);
                offset += take;
                if buf.len() as u64 >= part_size {
                    part_number += 1;
                    let data = Bytes::from(std::mem::take(&mut buf));
                    let len = data.len() as u64;
                    let part_resp = self
                        .upload_part(key, upload_id, part_number, data, None)
                        .await?;
                    completed.push(CompletedPart::from_upload_part(
                        part_number,
                        len,
                        &part_resp,
                    ));
                }
            }
        }

        if !buf.is_empty() {
            part_number += 1;
            let data = Bytes::from(buf);
            let len = data.len() as u64;
            let part_resp = self
                .upload_part(key, upload_id, part_number, data, None)
                .await?;
            completed.push(CompletedPart::from_upload_part(
                part_number,
                len,
                &part_resp,
            ));
        }

        // 兼容 0 字节：上传一个空分块
        if completed.is_empty() {
            part_number = 1;
            let part_resp = self
                .upload_part(key, upload_id, part_number, Bytes::new(), None)
                .await?;
            completed.push(CompletedPart::from_upload_part(part_number, 0, &part_resp));
        }

        self.complete_multipart_upload(
            key,
            upload_id,
            CompleteMultipartUploadRequest { parts: completed },
            None,
        )
        .await
    }
}
