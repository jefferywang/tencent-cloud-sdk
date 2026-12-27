use bytes::Bytes;
use http::HeaderMap;
use reqwest::Response;
use serde::de::DeserializeOwned;

use crate::{CosResult, ErrorResponse, FromResponseHeaders, reject_cos_error_xml};

/// 解析 COS XML 成功响应。
///
/// HTTP 2xx 但 body 根元素为 `<Error>` 时返回 [`CosError::Server`](crate::CosError::Server)，
/// 避免 `serde(default)` 把错误 XML 填成空成功对象。
pub(crate) fn from_xml_response<T: DeserializeOwned>(status: u16, body: &[u8]) -> CosResult<T> {
    reject_cos_error_xml(body, status)?;
    Ok(quick_xml::de::from_reader(body)?)
}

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

pub(crate) use tencent_cloud_cos_derive::FromHttpResponse;

/// 从完整 HTTP 响应（状态码 + 头 + body）一次性构造业务数据类型
///
/// 所有走 [`CosResponse::parse`] / [`CosClient::execute`](crate::CosClient::execute)
/// 的接口均通过本 trait 统一解析，避免在 API 层分别拆 header / XML / JSON。
///
/// 纯 XML / JSON / 纯响应头场景可用 `#[derive(FromHttpResponse)]` +
/// `#[cos(from_http = "xml"|"json"|"headers")]`；需要结合 status / SSE / ReturnBody
/// 等额外逻辑时请手写实现。
pub(crate) trait FromHttpResponse: Sized {
    fn from_http(status: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self>;
}

impl FromHttpResponse for () {
    fn from_http(_: u16, _: &HeaderMap, _: Bytes) -> CosResult<Self> {
        Ok(())
    }
}

impl FromHttpResponse for Bytes {
    fn from_http(_: u16, _: &HeaderMap, body: Bytes) -> CosResult<Self> {
        Ok(body)
    }
}

/// 读取可选响应头字符串
pub(crate) fn header_string(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|v| std::str::from_utf8(v.as_bytes()).ok())
        .map(str::to_owned)
}

/// 取出 Content-Type 的 media type（去掉 `;` 参数）并转为小写。
fn media_type(content_type: &str) -> String {
    content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}

/// Content-Type 是否表示 JSON，如 `application/json`、`text/json`、`application/problem+json`。
pub(crate) fn is_json_media_type(content_type: Option<&str>) -> bool {
    content_type.is_some_and(|ct| {
        let media = media_type(ct);
        media == "application/json" || media == "text/json" || media.ends_with("+json")
    })
}

/// Content-Type 是否表示 XML，如 `application/xml`、`text/xml`、`application/atom+xml`。
pub(crate) fn is_xml_media_type(content_type: Option<&str>) -> bool {
    content_type.is_some_and(|ct| {
        let media = media_type(ct);
        media == "application/xml" || media == "text/xml" || media.ends_with("+xml")
    })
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
/// 全 crate 统一的状态码校验入口——[`CosResponse::parse`] / [`from_header_map`](CosResponse::from_header_map)
/// 以及 `ObjectService::get` 等流式方法共用此函数，确保错误解析路径唯一。
pub(crate) async fn ensure_success(resp: Response) -> CosResult<Response> {
    ensure_status(resp, |status| status.is_success()).await
}

/// POST Object 成功状态：HTTP 2xx，或设置了 `success_action_redirect` 时的 303。
///
/// 客户端关闭了自动跟随重定向，303 会原样返回给调用方，Location 中带有目标 URL。
pub(crate) fn is_post_object_success(status: reqwest::StatusCode) -> bool {
    status.is_success() || status.as_u16() == 303
}

async fn ensure_status(
    resp: Response,
    ok: impl FnOnce(reqwest::StatusCode) -> bool,
) -> CosResult<Response> {
    if ok(resp.status()) {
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

    /// 统一入口：检查状态码 → 提取 [`ResponseMeta`] → 用 [`FromHttpResponse`] 解析业务数据
    pub(crate) async fn parse(resp: Response) -> CosResult<Self>
    where
        T: FromHttpResponse,
    {
        Self::parse_with(resp, |status| status.is_success()).await
    }

    /// 解析 POST Object 响应。
    ///
    /// 除 2xx 外，也将 `success_action_redirect` 的 HTTP 303 视为成功。
    pub(crate) async fn parse_post_object(resp: Response) -> CosResult<Self>
    where
        T: FromHttpResponse,
    {
        Self::parse_with(resp, is_post_object_success).await
    }

    async fn parse_with(
        resp: Response,
        ok: impl FnOnce(reqwest::StatusCode) -> bool,
    ) -> CosResult<Self>
    where
        T: FromHttpResponse,
    {
        let resp = ensure_status(resp, ok).await?;
        let status_code = resp.status().as_u16();
        let meta = ResponseMeta::from_headers(resp.headers())?;
        #[cfg(feature = "tracing")]
        let raw_headers = resp.headers().clone();
        // 先 clone headers：`bytes()` 会消费 Response
        let headers = resp.headers().clone();
        let body = resp.bytes().await.map_err(crate::CosError::http)?;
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
        Ok(Self::new(
            status_code,
            meta,
            T::from_http(status_code, &headers, body)?,
        ))
    }

    /// 从已提取的 `HeaderMap` 构造（用于流式 API 等已消费响应体的场景）
    pub(crate) fn from_header_map(status_code: u16, raw_headers: &HeaderMap) -> CosResult<Self>
    where
        T: FromHttpResponse,
    {
        let meta = ResponseMeta::from_headers(raw_headers)?;
        let data = T::from_http(status_code, raw_headers, Bytes::new())?;
        Ok(Self::new(status_code, meta, data))
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::CosError;

    #[derive(Debug, Deserialize, PartialEq, crate::FromHttpResponse)]
    #[cos(from_http = "xml")]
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

    #[test]
    fn test_json_and_xml_media_types() {
        assert!(is_json_media_type(Some("application/json")));
        assert!(is_json_media_type(Some("application/json; charset=utf-8")));
        assert!(is_json_media_type(Some("application/problem+json")));
        assert!(!is_json_media_type(Some("application/xml")));
        assert!(!is_json_media_type(None));

        assert!(is_xml_media_type(Some("application/xml")));
        assert!(is_xml_media_type(Some("text/xml; charset=utf-8")));
        assert!(is_xml_media_type(Some("application/atom+xml")));
        assert!(!is_xml_media_type(Some("application/json")));
        assert!(!is_xml_media_type(None));
    }

    fn assert_meta<T>(resp: &CosResponse<T>, content_length: u64) {
        assert_eq!(resp.status_code, 200);
        assert_eq!(resp.headers.request_id.as_deref(), Some("req-123"));
        assert_eq!(resp.headers.content_length, Some(content_length));
        assert_eq!(resp.headers.etag.as_deref(), Some("\"abc\""));
        assert_eq!(resp.headers.crc64, Some(123456));
    }

    #[tokio::test]
    async fn test_parse_xml() {
        let body = "<Demo><Name>bucket</Name></Demo>";
        let resp = CosResponse::<Demo>::parse(build_response(200, body))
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
    async fn test_parse_xml_invalid_body() {
        let err = CosResponse::<Demo>::parse(build_response(200, "not xml"))
            .await
            .unwrap_err();
        assert!(matches!(err, CosError::Xml(_)));
    }

    #[tokio::test]
    async fn test_parse_bytes() {
        let body = "hello";
        let resp = CosResponse::<Bytes>::parse(build_response(200, body))
            .await
            .unwrap();
        assert_eq!(resp.data, Bytes::from_static(b"hello"));
        assert_meta(&resp, body.len() as u64);
    }

    #[tokio::test]
    async fn test_parse_empty() {
        let resp = CosResponse::<()>::parse(build_response(200, ""))
            .await
            .unwrap();
        assert_eq!(resp.data, ());
        assert_meta(&resp, 0);
    }

    #[derive(Debug, PartialEq, crate::FromResponseHeaders, crate::FromHttpResponse)]
    #[cos(from_http = "headers")]
    struct HeadDemo {
        #[cos(header = "x-cos-request-id")]
        request_id: String,
        #[cos(header = "x-cos-bucket-region")]
        region: Option<String>,
    }

    #[tokio::test]
    async fn test_parse_headers() {
        let resp = CosResponse::<HeadDemo>::parse(build_response(200, ""))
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
    async fn test_parse_non_success() {
        let err = CosResponse::<HeadDemo>::parse(build_response(404, ""))
            .await
            .unwrap_err();
        assert!(matches!(err, CosError::Server(e) if e.status_code == 404));
    }

    /// 普通接口仍把 303 当成错误；只有 POST Object 把 success_action_redirect 的 303 视为成功。
    #[tokio::test]
    async fn test_parse_303_is_error_for_non_post() {
        let err = CosResponse::<()>::parse(build_response(303, ""))
            .await
            .unwrap_err();
        assert!(matches!(err, CosError::Server(e) if e.status_code == 303));
    }

    #[tokio::test]
    async fn test_parse_post_object_accepts_303_redirect() {
        let http_resp = http::Response::builder()
            .status(303)
            .header("x-cos-request-id", "req-303")
            .header("etag", "\"ee8de918d05640145b18f70f4c3aa602\"")
            .header(
                "location",
                "https://my.website/upload_success.html?bucket=examplebucket-1250000000&key=exampleobject&etag=%22ee8de918d05640145b18f70f4c3aa602%22",
            )
            .body("")
            .unwrap();
        let resp =
            CosResponse::<crate::object::PostObjectResponse>::parse_post_object(http_resp.into())
                .await
                .unwrap();
        assert_eq!(resp.status_code, 303);
        assert_eq!(
            resp.data.location.as_deref(),
            Some(
                "https://my.website/upload_success.html?bucket=examplebucket-1250000000&key=exampleobject&etag=%22ee8de918d05640145b18f70f4c3aa602%22"
            )
        );
        assert_eq!(
            resp.data.etag.as_deref(),
            Some("\"ee8de918d05640145b18f70f4c3aa602\"")
        );
        assert_eq!(resp.headers.request_id.as_deref(), Some("req-303"));
    }

    #[tokio::test]
    async fn test_non_success_returns_server_error() {
        let body = "<Error><Code>NoSuchKey</Code><Message>not found</Message></Error>";
        let err = CosResponse::<Bytes>::parse(build_response(404, body))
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

    /// Copy / Complete 可能 HTTP 200 但 body 为 `<Error>`，不得当成成功结果。
    #[tokio::test]
    async fn test_parse_http_200_xml_error_is_server_error() {
        let body = "<Error><Code>InternalError</Code><Message>copy failed</Message><RequestId>req-copy</RequestId></Error>";
        let err = CosResponse::<crate::object::CopyObjectResult>::parse(build_response(200, body))
            .await
            .unwrap_err();
        match err {
            CosError::Server(e) => {
                assert_eq!(e.status_code, 200);
                assert_eq!(e.code, "InternalError");
                assert_eq!(e.message, "copy failed");
                assert_eq!(e.request_id, "req-copy");
            }
            other => panic!("unexpected error: {other:?}"),
        }

        let err = CosResponse::<crate::object::CompleteMultipartUploadResult>::parse(
            build_response(200, body),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, CosError::Server(e) if e.code == "InternalError"));
    }

    #[tokio::test]
    async fn test_parse_copy_object_result_success() {
        let body = r#"<CopyObjectResult><ETag>"abc"</ETag><CRC64>1</CRC64><LastModified>2026-01-01T00:00:00Z</LastModified></CopyObjectResult>"#;
        let resp = CosResponse::<crate::object::CopyObjectResult>::parse(build_response(200, body))
            .await
            .unwrap();
        assert_eq!(resp.data.etag, "\"abc\"");
        assert_eq!(resp.data.crc64, 1);
    }

    /// 对象内容本身可以是 Error XML；Bytes 解析不得把它当成 API 错误。
    #[tokio::test]
    async fn test_parse_bytes_keeps_error_xml_payload() {
        let body = "<Error><Code>InternalError</Code></Error>";
        let resp = CosResponse::<Bytes>::parse(build_response(200, body))
            .await
            .unwrap();
        assert_eq!(resp.data, Bytes::from(body));
    }
}
