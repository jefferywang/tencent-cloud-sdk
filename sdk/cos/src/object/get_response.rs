//! 流式 GET Object 响应（可选 CRC64 校验）

use std::fmt;

use bytes::Bytes;
use futures_util::StreamExt;
use http::HeaderMap;
use reqwest::Response;
use tokio::io::AsyncWriteExt;

use crate::{
    CosError, CosResult,
    helper::{Crc64Hasher, cal_crc64, verify_crc64},
    response_header_optional,
};

const HEADER_CRC64ECMA: &str = "x-cos-hash-crc64ecma";

/// [`ObjectService::get`](super::ObjectService::get) 的返回值
///
/// 在 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 开启且请求未带 `Range`
/// 时，通过 [`bytes`](Self::bytes) / [`text`](Self::text) /
/// [`write_to`](Self::write_to) 消费 body 会校验 `x-cos-hash-crc64ecma`。
/// 使用 [`into_raw`](Self::into_raw) 取出原始 [`Response`] 时不做校验。
pub struct ObjectGetResponse {
    inner: Response,
    enable_crc: bool,
}

impl fmt::Debug for ObjectGetResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ObjectGetResponse")
            .field("status", &self.inner.status())
            .field("enable_crc", &self.enable_crc)
            .finish_non_exhaustive()
    }
}

impl ObjectGetResponse {
    pub(crate) fn new(inner: Response, enable_crc: bool) -> Self {
        Self { inner, enable_crc }
    }

    /// HTTP 状态码
    pub fn status(&self) -> reqwest::StatusCode {
        self.inner.status()
    }

    /// 响应头
    pub fn headers(&self) -> &HeaderMap {
        self.inner.headers()
    }

    /// 是否会在消费 body 时做 CRC 校验
    pub fn crc_enabled(&self) -> bool {
        self.enable_crc
    }

    /// 取出原始 `reqwest::Response`（跳过 CRC 校验）
    pub fn into_raw(self) -> Response {
        self.inner
    }

    fn parse_server_crc64(&self) -> CosResult<Option<u64>> {
        response_header_optional(self.inner.headers(), HEADER_CRC64ECMA)
    }

    /// 读取完整 body；在启用 CRC 时与服务端头比对
    pub async fn bytes(self) -> CosResult<Bytes> {
        let server_crc = if self.enable_crc {
            self.parse_server_crc64()?
        } else {
            None
        };
        let data = self.inner.bytes().await.map_err(CosError::Http)?;
        if self.enable_crc {
            verify_crc64(true, server_crc, cal_crc64(&data))?;
        }
        Ok(data)
    }

    /// 读取完整 body 为 UTF-8 文本（先按字节做 CRC，再解码）
    pub async fn text(self) -> CosResult<String> {
        let data = self.bytes().await?;
        String::from_utf8(data.to_vec())
            .map_err(|e| CosError::Internal(format!("response body is not valid UTF-8: {e}")))
    }

    /// 流式写入 `writer`；在启用 CRC 时边写边算并在结束后校验
    pub async fn write_to(self, writer: &mut (impl AsyncWriteExt + Unpin)) -> CosResult<()> {
        let server_crc = if self.enable_crc {
            self.parse_server_crc64()?
        } else {
            None
        };
        let mut hasher = (self.enable_crc && server_crc.is_some()).then(Crc64Hasher::new);

        let mut stream = self.inner.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(CosError::Http)?;
            if let Some(hasher) = hasher.as_mut() {
                hasher.update(&chunk);
            }
            writer.write_all(&chunk).await.map_err(CosError::Io)?;
        }
        writer.flush().await.map_err(CosError::Io)?;

        if let Some(hasher) = hasher {
            verify_crc64(true, server_crc, hasher.finalize())?;
        }
        Ok(())
    }
}
