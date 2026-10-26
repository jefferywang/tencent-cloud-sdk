use bytes::Bytes;
use reqwest::Response;
use serde::de::DeserializeOwned;

use crate::{
    CosResult, ErrorResponse, FromResponseHeaders,
    helper::{get_content_length, get_crc64, get_etag, get_request_id},
};

/// COS 响应（包含 HTTP 响应元信息）
///
/// SDK 内部从 HTTP 响应构造，不支持序列化/反序列化——如需持久化或传输，
/// 请取出 [`data`](Self::data) 字段单独处理。
#[derive(Debug, Clone)]
pub struct CosResponse<T> {
    /// 解析后的响应数据
    pub data: T,
    /// HTTP 状态码
    pub status_code: u16,
    /// 请求 ID
    pub request_id: String,
    /// 内容长度
    pub content_length: Option<u64>,
    /// ETag
    pub etag: Option<String>,
    /// CRC64
    pub crc64: Option<String>,
}

/// 响应元信息
///
/// `Response::bytes()` 会消耗 `Response`，因此需在读取响应体之前先从响应头中提取。
struct ResponseMeta {
    status_code: u16,
    request_id: String,
    content_length: Option<u64>,
    etag: Option<String>,
    crc64: Option<String>,
}

impl ResponseMeta {
    fn from_response(resp: &Response) -> Self {
        let headers = resp.headers();
        Self {
            status_code: resp.status().as_u16(),
            request_id: get_request_id(headers),
            content_length: get_content_length(headers),
            etag: get_etag(headers),
            crc64: get_crc64(headers),
        }
    }
}

/// 非 2xx 时转换为 COS 错误
///
/// 全 crate 统一的状态码校验入口——`CosResponse::parse_with`/`from_empty`/`from_headers`
/// 以及 `ObjectService::get` 等流式方法共用此函数，确保错误解析路径唯一。
pub(crate) async fn ensure_success(resp: Response) -> CosResult<Response> {
    if resp.status().is_success() {
        Ok(resp)
    } else {
        Err(ErrorResponse::from_response(resp).await)
    }
}

impl<T> CosResponse<T> {
    fn new(meta: ResponseMeta, data: T) -> Self {
        Self {
            data,
            status_code: meta.status_code,
            request_id: meta.request_id,
            content_length: meta.content_length,
            etag: meta.etag,
            crc64: meta.crc64,
        }
    }

    /// 统一流程：检查状态码 → 提取元信息 → 读取响应体 → 用 `parse` 解析
    async fn parse_with(
        resp: Response,
        parse: impl FnOnce(Bytes) -> CosResult<T>,
    ) -> CosResult<Self> {
        let resp = ensure_success(resp).await?;
        let meta = ResponseMeta::from_response(&resp);
        #[cfg(feature = "tracing")]
        let headers = resp.headers().clone();
        let body = resp.bytes().await?;
        #[cfg(feature = "tracing")]
        tracing::trace!(
            status = meta.status_code,
            headers = ?headers,
            body = %crate::telemetry::body_log(
                headers.get("content-type").and_then(|v| v.to_str().ok()),
                &body,
            ),
            "COS 响应"
        );
        Ok(Self::new(meta, parse(body)?))
    }

    /// 从响应头解析数据，不读取响应体，如 HeadBucket、HeadObject
    ///
    /// 约束写在方法上而非 impl 块上：`FromResponseHeaders` 是 crate 内部 trait，
    /// 放在公开类型的 impl 块上会触发 `private_bounds` 警告
    pub(crate) async fn from_headers(resp: Response) -> CosResult<Self>
    where
        T: FromResponseHeaders,
    {
        let resp = ensure_success(resp).await?;
        let data = T::from_headers(resp.headers())?;
        #[cfg(feature = "tracing")]
        tracing::trace!(
            status = resp.status().as_u16(),
            headers = ?resp.headers(),
            "COS 响应（仅头部）"
        );
        Ok(Self::new(ResponseMeta::from_response(&resp), data))
    }
}

impl<T: DeserializeOwned> CosResponse<T> {
    /// XML 响应体，如 ListObjects、InitiateMultipartUpload
    pub(crate) async fn from_xml(resp: Response) -> CosResult<Self> {
        Self::parse_with(resp, |body| Ok(quick_xml::de::from_reader(body.as_ref())?)).await
    }
}

impl CosResponse<Bytes> {
    /// 原始字节，如 GetObject
    pub(crate) async fn from_bytes(resp: Response) -> CosResult<Self> {
        Self::parse_with(resp, Ok).await
    }
}

impl CosResponse<()> {
    /// 无响应体，如 PutObject、DeleteObject、HeadObject
    pub(crate) async fn from_empty(resp: Response) -> CosResult<Self> {
        let resp = ensure_success(resp).await?;
        #[cfg(feature = "tracing")]
        tracing::trace!(
            status = resp.status().as_u16(),
            headers = ?resp.headers(),
            "COS 响应（无响应体）"
        );
        Ok(Self::new(ResponseMeta::from_response(&resp), ()))
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::CosError;

    #[derive(Debug, Deserialize, PartialEq)]
    #[serde(rename = "Demo")]
    struct Demo {
        #[serde(rename = "Name")]
        name: String,
    }

    fn build_response(status: u16, body: &'static str) -> Response {
        http::Response::builder()
            .status(status)
            .header("x-cos-request-id", "req-123")
            .header("content-length", body.len())
            .header("etag", "\"abc\"")
            .header("x-cos-hash-crc64ecma", "123456")
            .body(body)
            .unwrap()
            .into()
    }

    fn assert_meta<T>(resp: &CosResponse<T>, content_length: u64) {
        assert_eq!(resp.status_code, 200);
        assert_eq!(resp.request_id, "req-123");
        assert_eq!(resp.content_length, Some(content_length));
        assert_eq!(resp.etag.as_deref(), Some("abc"));
        assert_eq!(resp.crc64.as_deref(), Some("123456"));
    }

    #[tokio::test]
    async fn test_from_xml() {
        let body = "<Demo><Name>bucket</Name></Demo>";
        let resp = CosResponse::<Demo>::from_xml(build_response(200, body))
            .await
            .unwrap();
        assert_eq!(
            resp.data,
            Demo {
                name: "bucket".to_string()
            }
        );
        assert_meta(&resp, body.len() as u64);
    }

    #[tokio::test]
    async fn test_from_xml_invalid_body() {
        let err = CosResponse::<Demo>::from_xml(build_response(200, "not xml"))
            .await
            .unwrap_err();
        assert!(matches!(err, CosError::Xml(_)));
    }

    #[tokio::test]
    async fn test_from_bytes() {
        let body = "hello";
        let resp = CosResponse::from_bytes(build_response(200, body))
            .await
            .unwrap();
        assert_eq!(resp.data, Bytes::from_static(b"hello"));
        assert_meta(&resp, body.len() as u64);
    }

    #[tokio::test]
    async fn test_from_empty() {
        let resp = CosResponse::from_empty(build_response(200, ""))
            .await
            .unwrap();
        assert_eq!(resp.data, ());
        assert_meta(&resp, 0);
    }

    #[derive(Debug, PartialEq, crate::FromResponseHeaders)]
    struct HeadDemo {
        #[cos(header = "x-cos-request-id")]
        request_id: String,
        #[cos(header = "x-cos-bucket-region")]
        region: Option<String>,
    }

    #[tokio::test]
    async fn test_from_headers() {
        let resp = CosResponse::<HeadDemo>::from_headers(build_response(200, ""))
            .await
            .unwrap();
        assert_eq!(
            resp.data,
            HeadDemo {
                request_id: "req-123".into(),
                region: None
            }
        );
        assert_meta(&resp, 0);
    }

    /// 非 2xx 时优先返回服务端错误，而不是响应头解析错误
    #[tokio::test]
    async fn test_from_headers_non_success() {
        let err = CosResponse::<HeadDemo>::from_headers(build_response(404, ""))
            .await
            .unwrap_err();
        assert!(matches!(err, CosError::Server(e) if e.status_code == 404));
    }

    #[tokio::test]
    async fn test_non_success_returns_server_error() {
        let body = "<Error><Code>NoSuchKey</Code><Message>not found</Message></Error>";
        let err = CosResponse::from_bytes(build_response(404, body))
            .await
            .unwrap_err();
        match err {
            CosError::Server(e) => {
                assert_eq!(e.status_code, 404);
                assert_eq!(e.code, "NoSuchKey");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }
}
