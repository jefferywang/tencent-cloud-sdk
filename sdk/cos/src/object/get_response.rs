//! 流式 GET Object 响应（可选 CRC64 校验）

use std::fmt;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::Bytes;
use futures_util::{Stream, StreamExt};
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

    /// 将响应体转换为带 CRC64 校验的字节流。
    ///
    /// 在启用 CRC 且响应头包含 `x-cos-hash-crc64ecma` 时，流会在消费每个 chunk 时增量计算
    /// CRC64；底层流结束时自动比对服务端校验值，若不匹配则在流末尾产出 `Err(CosError::CrcMismatch { .. })`。
    pub fn into_bytes_stream(self) -> CosResult<CrcBytesStream> {
        let server_crc = if self.enable_crc {
            self.parse_server_crc64()?
        } else {
            None
        };
        let inner = Box::pin(
            self.inner
                .bytes_stream()
                .map(|res| res.map_err(CosError::Http)),
        );
        Ok(CrcBytesStream::new(inner, self.enable_crc, server_crc))
    }
}

type BoxByteStream = Pin<Box<dyn Stream<Item = CosResult<Bytes>> + Send>>;

/// 带可选 CRC64 校验的流式响应体，由 [`ObjectGetResponse::into_bytes_stream`] 返回。
pub struct CrcBytesStream {
    inner: BoxByteStream,
    server_crc: Option<u64>,
    hasher: Option<Crc64Hasher>,
    finished: bool,
}

impl CrcBytesStream {
    fn new(inner: BoxByteStream, enable_crc: bool, server_crc: Option<u64>) -> Self {
        let hasher = (enable_crc && server_crc.is_some()).then(Crc64Hasher::new);
        Self {
            inner,
            server_crc,
            hasher,
            finished: false,
        }
    }
}

impl Stream for CrcBytesStream {
    type Item = CosResult<Bytes>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if this.finished {
            return Poll::Ready(None);
        }

        match this.inner.as_mut().poll_next(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(Some(Ok(chunk))) => {
                if let Some(hasher) = this.hasher.as_mut() {
                    hasher.update(&chunk);
                }
                Poll::Ready(Some(Ok(chunk)))
            }
            Poll::Ready(Some(Err(err))) => {
                this.finished = true;
                Poll::Ready(Some(Err(err)))
            }
            Poll::Ready(None) => {
                this.finished = true;
                if let Some(hasher) = this.hasher.take()
                    && let Err(err) = verify_crc64(true, this.server_crc, hasher.finalize())
                {
                    return Poll::Ready(Some(Err(err)));
                }
                Poll::Ready(None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::stream;

    #[tokio::test]
    async fn test_crc_bytes_stream_verifies_ok() {
        let chunks = vec![
            Ok(Bytes::from_static(b"hello ")),
            Ok(Bytes::from_static(b"world")),
        ];
        let expected_crc = cal_crc64(b"hello world");
        let mut s = CrcBytesStream::new(Box::pin(stream::iter(chunks)), true, Some(expected_crc));

        let mut out = Vec::new();
        while let Some(item) = s.next().await {
            out.extend_from_slice(&item.unwrap());
        }
        assert_eq!(out, b"hello world");
    }

    #[tokio::test]
    async fn test_crc_bytes_stream_detects_mismatch() {
        let chunks = vec![
            Ok(Bytes::from_static(b"hello ")),
            Ok(Bytes::from_static(b"world")),
        ];
        let wrong_crc = cal_crc64(b"other data");
        let mut s = CrcBytesStream::new(Box::pin(stream::iter(chunks)), true, Some(wrong_crc));

        let mut results = Vec::new();
        while let Some(item) = s.next().await {
            results.push(item);
        }
        assert_eq!(results.len(), 3);
        assert!(results[0].is_ok());
        assert!(results[1].is_ok());
        assert!(matches!(results[2], Err(CosError::CrcMismatch { .. })));
    }
}
