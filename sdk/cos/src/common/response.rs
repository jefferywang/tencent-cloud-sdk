use bytes::Bytes;
use reqwest::Response;
use serde::de::DeserializeOwned;

use crate::{CosResult, ErrorResponse, FromResponseHeaders};

/// COS 响应通用头部信息
///
/// 通过 `FromResponseHeaders` 派生宏自动从 HTTP 响应头提取，涵盖 COS 所有 API
/// 共有的标准 HTTP 头和 `x-cos-*` 扩展头。
///
/// 位于 [`CosResponse::headers`] 字段中，所有 API 的调用方均可访问。
#[derive(Debug, Clone, Default, FromResponseHeaders)]
pub struct ResponseMeta {
    /// RFC 2616 中定义的 HTTP 响应内容长度（字节）
    #[cos(header = "content-length")]
    pub content_length: Option<u64>,

    /// RFC 2616 中定义的 HTTP 响应内容类型（MIME）
    #[cos(header = "content-type")]
    pub content_type: Option<String>,

    /// RFC 2616 中定义，表明响应完成后是否关闭网络连接（keep-alive / close）
    #[cos(header = "connection")]
    pub connection: Option<String>,

    /// RFC 1123 中定义的 GMT 格式服务端响应时间
    #[cos(header = "date")]
    pub date: Option<String>,

    /// 对象的 ETag（实体标签），格式为带双引号的 ASCII 字符串
    #[cos(header = "etag")]
    pub etag: Option<String>,

    /// 对象最近一次上传的时间
    #[cos(header = "last-modified")]
    pub last_modified: Option<String>,

    /// 服务器名称，默认为 `tencent-cos`
    #[cos(header = "server")]
    pub server: Option<String>,

    /// RFC 2616 中定义的传输编码格式
    #[cos(header = "transfer-encoding")]
    pub transfer_encoding: Option<String>,

    /// 对象的 CRC64 校验值
    #[cos(header = "x-cos-hash-crc64ecma")]
    pub crc64: Option<u64>,

    /// 请求 ID，每次请求由服务端自动生成
    #[cos(header = "x-cos-request-id")]
    pub request_id: Option<String>,

    /// 请求出错时的追踪 ID
    #[cos(header = "x-cos-trace-id")]
    pub trace_id: Option<String>,
}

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
    /// 响应头部元信息
    pub headers: ResponseMeta,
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
    fn new(status_code: u16, headers: ResponseMeta, data: T) -> Self {
        Self {
            data,
            status_code,
            headers,
        }
    }

    /// 统一流程：检查状态码 → 提取元信息 → 读取响应体 → 用 `parse` 解析
    async fn parse_with(
        resp: Response,
        parse: impl FnOnce(Bytes) -> CosResult<T>,
    ) -> CosResult<Self> {
        let resp = ensure_success(resp).await?;
        let status_code = resp.status().as_u16();
        let meta = ResponseMeta::from_headers(resp.headers())?;
        #[cfg(feature = "tracing")]
        let raw_headers = resp.headers().clone();
        let body = resp.bytes().await?;
        #[cfg(feature = "tracing")]
        tracing::trace!(
            status = status_code,
            headers = ?raw_headers,
            body = %crate::telemetry::body_log(
                raw_headers.get("content-type").and_then(|v| v.to_str().ok()),
                &body,
            ),
            "COS 响应"
        );
        Ok(Self::new(status_code, meta, parse(body)?))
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
        let status_code = resp.status().as_u16();
        let meta = ResponseMeta::from_headers(resp.headers())?;
        let data = T::from_headers(resp.headers())?;
        #[cfg(feature = "tracing")]
        tracing::trace!(
            status = status_code,
            headers = ?resp.headers(),
            "COS 响应（仅头部）"
        );
        Ok(Self::new(status_code, meta, data))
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
        let status_code = resp.status().as_u16();
        let meta = ResponseMeta::from_headers(resp.headers())?;
        #[cfg(feature = "tracing")]
        tracing::trace!(
            status = status_code,
            headers = ?resp.headers(),
            "COS 响应（无响应体）"
        );
        Ok(Self::new(status_code, meta, ()))
    }

    /// 从已提取的 `HeaderMap` 构造（用于流式 API 等已消费响应体的场景）
    pub(crate) fn from_header_map(
        status_code: u16,
        raw_headers: &http::HeaderMap,
    ) -> CosResult<Self> {
        let meta = ResponseMeta::from_headers(raw_headers)?;
        Ok(Self::new(status_code, meta, ()))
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
        assert_eq!(resp.headers.request_id.as_deref(), Some("req-123"));
        assert_eq!(resp.headers.content_length, Some(content_length));
        assert_eq!(resp.headers.etag.as_deref(), Some("\"abc\""));
        assert_eq!(resp.headers.crc64, Some(123456));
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
