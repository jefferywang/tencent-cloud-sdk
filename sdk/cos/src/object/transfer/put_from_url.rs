//! 从任意 HTTP(S) URL 下载内容并分片上传到 COS

use bytes::Bytes;
use futures_util::StreamExt;

use super::types::{MAX_PARTS, PutFromUrlOptions};
use tencent_cloud_common::{HttpClientOptions, shared_http_client};

use crate::{
    CosConfig, CosError, CosResponse, CosResult, Validate,
    object::{CompleteMultipartUploadRequest, CompletedPart, ObjectService},
};

/// 未指定 `part_size` 时的默认分块大小
const DEFAULT_PUT_FROM_URL_PART_SIZE: u64 = 8 * 1024 * 1024;

impl<'a> ObjectService<'a> {
    /// 从 `download_url` 拉取内容并分片上传到当前桶
    ///
    /// 非独立 REST：下载客户端复用 [`CosConfig`] 的超时与 User-Agent，并跟随最多 10 次重定向；
    /// 再复用 [`initiate_multipart_upload`](Self::initiate_multipart_upload) /
    /// [`upload_part`](Self::upload_part) /
    /// [`complete_multipart_upload`](Self::complete_multipart_upload)。
    ///
    /// 下载大小受 [`PutFromUrlOptions::max_size`] 限制；未指定时上限为 `10000 * part_size`。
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

        let part_size = opt.part_size.unwrap_or(DEFAULT_PUT_FROM_URL_PART_SIZE);
        let max_size = opt
            .max_size
            .unwrap_or_else(|| MAX_PARTS.saturating_mul(part_size));

        let init = self
            .initiate_multipart_upload(&key, opt.initiate.clone())
            .await?;
        let upload_id = init.data.upload_id.clone();

        let result = self
            .put_from_url_inner(&key, &upload_id, download_url.as_ref(), part_size, max_size)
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
        max_size: u64,
    ) -> CosResult<CosResponse<crate::object::CompleteMultipartUploadResult>> {
        let http = download_http_client(&self.client.config)?;

        let resp = http
            .as_reqwest()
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
        if let Some(len) = resp.content_length()
            && len > max_size
        {
            return Err(CosError::InvalidParameter(format!(
                "download_url content-length {len} exceeds max_size {max_size}"
            )));
        }

        let mut stream = resp.bytes_stream();
        let mut buf = Vec::with_capacity(part_size as usize);
        let mut completed = Vec::new();
        let mut part_number: u32 = 0;
        let mut downloaded: u64 = 0;

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(CosError::Http)?;
            downloaded = downloaded.saturating_add(chunk.len() as u64);
            if downloaded > max_size {
                return Err(CosError::InvalidParameter(format!(
                    "download_url body exceeds max_size {max_size}"
                )));
            }
            let mut offset = 0usize;
            while offset < chunk.len() {
                let space = (part_size as usize).saturating_sub(buf.len());
                let take = space.min(chunk.len() - offset);
                buf.extend_from_slice(&chunk[offset..offset + take]);
                offset += take;
                if buf.len() as u64 >= part_size {
                    part_number += 1;
                    ensure_part_limit(part_number)?;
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
            ensure_part_limit(part_number)?;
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

fn download_http_client(config: &CosConfig) -> CosResult<tencent_cloud_common::HttpClient> {
    shared_http_client(&HttpClientOptions {
        connect_timeout: Some(config.connect_timeout),
        read_timeout: Some(config.read_timeout),
        timeout: config.timeout,
        user_agent: Some(config.user_agent.clone()),
        ..HttpClientOptions::default()
    })
    .map_err(CosError::Http)
}

fn ensure_part_limit(part_number: u32) -> CosResult<()> {
    if u64::from(part_number) > MAX_PARTS {
        return Err(CosError::InvalidParameter(
            "download_url body requires more than 10000 parts; increase part_size or max_size"
                .into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CosConfig;

    #[test]
    fn test_download_http_client_builds_with_cos_timeouts() {
        let config = CosConfig::builder()
            .connect_timeout(std::time::Duration::from_secs(3))
            .read_timeout(std::time::Duration::from_secs(9))
            .user_agent("cos-test-agent".to_string())
            .build();
        download_http_client(&config).unwrap();
    }

    #[test]
    fn test_ensure_part_limit() {
        assert!(ensure_part_limit(10_000).is_ok());
        assert!(ensure_part_limit(10_001).is_err());
    }
}
