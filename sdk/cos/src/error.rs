use http::header::InvalidHeaderValue;
use serde::Deserialize;
use std::fmt;

/// COS SDK 统一 Result 类型
pub type CosResult<T> = Result<T, CosError>;

/// COS SDK 错误类型
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CosError {
    /// COS 服务端返回的错误
    #[error("COS server error: {0}")]
    Server(Box<ErrorResponse>),

    /// HTTP 请求错误
    #[error("HTTP error: {0}")]
    Http(#[from] tencent_cloud_common::TransportError),

    /// IO 错误
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// XML 解析错误
    #[error("XML parse error: {0}")]
    Xml(#[from] quick_xml::DeError),

    /// XML 序列化错误
    #[error("XML serialize error: {0}")]
    XmlSerialize(#[from] quick_xml::SeError),

    /// CRC64 校验失败
    #[error("CRC64 mismatch: expected {expected}, got {actual}")]
    CrcMismatch {
        /// 期望的 CRC64
        expected: u64,
        /// 实际计算得到的 CRC64
        actual: u64,
    },

    /// CRC32 校验失败（如 COS Select 事件流）
    #[error("CRC32 mismatch: expected {expected}, got {actual}")]
    Crc32Mismatch {
        /// 期望的 CRC32
        expected: u32,
        /// 实际计算得到的 CRC32
        actual: u32,
    },

    /// COS Select 请求级错误（事件流中的 error 消息）
    #[error("COS Select error: [{code}] {message}")]
    Select {
        /// 错误码
        code: String,
        /// 错误描述
        message: String,
    },

    /// 配置错误
    #[error("Invalid config: {0}")]
    InvalidConfig(String),

    /// 无效的参数
    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),

    /// 无效的请求头
    #[error("Invalid header value: {0}")]
    InvalidHeaderValue(#[from] InvalidHeaderValue),

    /// 响应头缺失或无法解析
    #[error("Invalid response header `{name}`: {reason}")]
    InvalidResponseHeader {
        /// 响应头名称
        name: String,
        /// 无法解析的原因
        reason: String,
    },

    /// URL 解析错误
    #[error("URL parse error: {0}")]
    UrlParse(#[from] url::ParseError),

    /// URL 解码错误（解码结果不是合法的 UTF-8）
    #[error("URL decode error: {0}")]
    UrlDecode(#[from] std::string::FromUtf8Error),

    /// JSON 序列化/反序列化错误
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// 内部错误（如 task join 失败等）
    #[error("Internal error: {0}")]
    Internal(String),

    /// 调用腾讯云 KMS 失败。
    ///
    /// `source` 保留原始 [`SdkError`](tencent_cloud_common::SdkError)，可用
    /// [`SdkError::request_id`](tencent_cloud_common::SdkError::request_id) 取出
    /// `RequestId`，业务错误码仍在 [`SdkError::ApiError`](tencent_cloud_common::SdkError::ApiError) 中。
    #[error("KMS {operation} failed: {source}")]
    Kms {
        /// 失败的 KMS 操作，例如 `Encrypt`、`Decrypt`、`NewClient`。
        operation: &'static str,
        /// 原始 KMS / Cloud API 错误。
        #[source]
        source: tencent_cloud_common::SdkError,
    },

    /// 共享凭证无法用于签名，例如临时密钥已过期。
    #[error("{0}")]
    Credential(#[source] tencent_cloud_common::SdkError),
}

impl CosError {
    pub(crate) fn http(err: impl Into<tencent_cloud_common::TransportError>) -> Self {
        Self::Http(err.into())
    }
}

/// 若错误来自 KMS 调用，返回原始 [`SdkError`](tencent_cloud_common::SdkError)。
pub fn kms_source(err: &CosError) -> Option<&tencent_cloud_common::SdkError> {
    match err {
        CosError::Kms { source, .. } => Some(source),
        _ => None,
    }
}

/// 读取 XML 根元素的本地名；无法识别时返回 `None`。
pub(crate) fn xml_root_local_name(body: &[u8]) -> Option<String> {
    let mut reader = quick_xml::Reader::from_reader(body);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(quick_xml::events::Event::Start(e)) | Ok(quick_xml::events::Event::Empty(e)) => {
                return Some(e.local_name().as_ref().to_owned());
            }
            Ok(quick_xml::events::Event::Eof) => return None,
            Ok(_) => {}
            Err(_) => return None,
        }
        buf.clear();
    }
}

/// 判断 XML 根元素本地名是否为 `name`。
pub(crate) fn xml_root_is(body: &[u8], name: &str) -> bool {
    xml_root_local_name(body).as_deref() == Some(name)
}

/// 判断响应体是否为 COS `<Error>` XML。
///
/// Copy Object、Complete Multipart Upload、Upload Part - Copy 等接口在耗时较长时，
/// 可能先返回 HTTP 200，再在 body 中写入 `<Error>`。此时不能按成功结果反序列化。
pub(crate) fn is_cos_error_xml(body: &[u8]) -> bool {
    xml_root_is(body, "Error")
}

/// 若 body 为 COS `<Error>` XML，转换为 [`CosError::Server`]。
pub(crate) fn reject_cos_error_xml(body: &[u8], status_code: u16) -> CosResult<()> {
    if is_cos_error_xml(body) {
        Err(ErrorResponse::from_bytes(body, status_code))
    } else {
        Ok(())
    }
}

/// COS 服务端返回的 XML 错误响应
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Error")]
pub struct ErrorResponse {
    /// 错误码
    #[serde(rename = "Code", default)]
    pub code: String,

    /// 错误消息
    #[serde(rename = "Message", default)]
    pub message: String,

    /// 请求的资源
    #[serde(rename = "Resource", default)]
    pub resource: String,

    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: String,

    /// 追踪 ID
    #[serde(rename = "TraceId", default)]
    pub trace_id: String,

    /// HTTP 状态码（非 XML 字段，由 SDK 填充）
    #[serde(skip)]
    pub status_code: u16,
}

impl fmt::Display for ErrorResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Code: {}, Message: {}, RequestId: {}, TraceId: {}",
            self.code, self.message, self.request_id, self.trace_id
        )
    }
}

impl ErrorResponse {
    /// 从 HTTP 响应中解析错误
    pub(crate) async fn from_response(resp: reqwest::Response) -> CosError {
        let status_code = resp.status().as_u16();
        let body = resp.bytes().await.unwrap_or_default();
        Self::from_bytes(&body, status_code)
    }

    /// 从响应体字节和状态码解析错误
    ///
    /// 将 XML 解析逻辑与网络层解耦，便于单元测试。
    /// 若 body 不是合法的 COS 错误 XML，则回退为 `HTTP{status_code}` 错误码。
    pub(crate) fn from_bytes(body: &[u8], status_code: u16) -> CosError {
        let mut error_response = match quick_xml::de::from_reader(body) {
            Ok(er) => er,
            Err(_) => ErrorResponse {
                code: format!("HTTP{}", status_code),
                message: String::from_utf8_lossy(body).to_string(),
                resource: String::new(),
                request_id: String::new(),
                trace_id: String::new(),
                status_code,
            },
        };
        error_response.status_code = status_code;
        CosError::Server(Box::new(error_response))
    }
}

/// 判断错误是否为 404 Not Found
pub fn is_not_found_error(err: &CosError) -> bool {
    match err {
        CosError::Server(resp) => resp.status_code == 404,
        _ => false,
    }
}

/// 判断错误是否为 304 Not Modified
pub fn is_not_modified_error(err: &CosError) -> bool {
    match err {
        CosError::Server(resp) => resp.status_code == 304,
        _ => false,
    }
}

/// 判断是否为 COS 服务端错误，并返回 ErrorResponse 引用
pub fn is_cos_error(err: &CosError) -> Option<&ErrorResponse> {
    match err {
        CosError::Server(resp) => Some(resp.as_ref()),
        _ => None,
    }
}

/// 判断错误是否为 `404 NoSuchUpload`
///
/// Complete Multipart Upload 在服务端合并成功后 UploadId 即失效；客户端若未收到成功响应
/// 再重试会得到该错误，但对象可能已生成。
pub fn is_no_such_upload_error(err: &CosError) -> bool {
    match err {
        CosError::Server(resp) => resp.status_code == 404 && resp.code == "NoSuchUpload",
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 解析标准 COS 错误 XML：各字段应正确填充，且 status_code 取自入参而非 XML。
    #[test]
    fn test_from_bytes_parses_cos_xml_error() {
        let body = br#"<?xml version='1.0' encoding='utf-8' ?>
<Error>
	<Code>AccessDenied</Code>
	<Message>Request has expired</Message>
	<ServerTime>2026-08-31T11:12:48Z</ServerTime>
	<Resource>/demo.txt</Resource>
	<RequestId>NmE5NTYxYjBfMmE0YWMyMWVfMTYwN2ZfZjc3ZDI5MQ==</RequestId>
	<TraceId>OGVmYzZiMmQzYjA2OWNhODk0NTRkMTBiOWVmMDAxODc0OWRkZjk0ZDM1NmI1M2E2MTRlY2MzZDhmNmI5MWI1OTQyYWVlY2QwZTk2MDVmZDQ3MmI2Y2I4ZmI5ZmM4ODFjY2I1Y2NhZTAyMjlhODQ2Y2MyYTJjZTZhNDI3OTI4Yjg=</TraceId>
</Error>"#;

        let err = ErrorResponse::from_bytes(body, 403);

        assert!(!is_not_found_error(&err));
        assert!(!is_no_such_upload_error(&err));
        assert!(is_cos_error(&err).is_some());

        match err {
            CosError::Server(resp) => {
                assert_eq!(resp.code, "AccessDenied");
                assert_eq!(resp.message, "Request has expired");
                assert_eq!(resp.resource, "/demo.txt");
                assert_eq!(
                    resp.request_id,
                    "NmE5NTYxYjBfMmE0YWMyMWVfMTYwN2ZfZjc3ZDI5MQ=="
                );
                assert!(resp.trace_id.starts_with("OGVmYzZiMmQz"));
                // status_code 来自参数而非 XML
                assert_eq!(resp.status_code, 403);
            }
            other => panic!("expected CosError::Server, got {:?}", other),
        }
    }

    /// XML 中包含结构体未定义的字段（如 ServerTime）时应被忽略，不影响解析。
    #[test]
    fn test_from_bytes_ignores_unknown_fields() {
        // ServerTime 不在结构体中，应被忽略而非报错
        let body = br#"<Error><Code>NoSuchKey</Code><Message>Not Found</Message><ServerTime>x</ServerTime></Error>"#;
        let err = ErrorResponse::from_bytes(body, 404);

        assert!(is_not_found_error(&err));
        assert!(!is_no_such_upload_error(&err));

        match err {
            CosError::Server(resp) => {
                assert_eq!(resp.code, "NoSuchKey");
                assert_eq!(resp.status_code, 404);
            }
            other => panic!("expected CosError::Server, got {:?}", other),
        }
    }

    #[test]
    fn test_is_no_such_upload_error() {
        let body = br#"<Error><Code>NoSuchUpload</Code><Message>The specified upload does not exist.</Message></Error>"#;
        let err = ErrorResponse::from_bytes(body, 404);
        assert!(is_no_such_upload_error(&err));
        assert!(is_not_found_error(&err));
    }

    /// 响应体不是合法 XML 时，应回退为 HTTP{status_code} 错误码，并把原文作为 message。
    #[test]
    fn test_from_bytes_non_xml_fallback() {
        // 非 XML 响应体应回退为 HTTP{status_code}
        let body = b"502 Bad Gateway";
        let err = ErrorResponse::from_bytes(body, 502);

        match err {
            CosError::Server(resp) => {
                assert_eq!(resp.code, "HTTP502");
                assert_eq!(resp.message, "502 Bad Gateway");
                assert_eq!(resp.status_code, 502);
            }
            other => panic!("expected CosError::Server, got {:?}", other),
        }
    }

    /// 空响应体应走回退分支，得到 HTTP{status_code} 错误码而非 panic。
    #[test]
    fn test_from_bytes_empty_body_fallback() {
        let err = ErrorResponse::from_bytes(b"", 500);
        match err {
            CosError::Server(resp) => {
                assert_eq!(resp.code, "HTTP500");
                assert_eq!(resp.status_code, 500);
            }
            other => panic!("expected CosError::Server, got {:?}", other),
        }
    }

    /// Display 格式验证：仅输出 code/message/request_id/trace_id，不含 resource 与 status_code。
    #[test]
    fn test_error_response_display() {
        let resp = ErrorResponse {
            code: "AccessDenied".to_string(),
            message: "Request has expired".to_string(),
            resource: "/CourseWare/01.pptx".to_string(),
            request_id: "req-123".to_string(),
            trace_id: "trace-456".to_string(),
            status_code: 403,
        };

        let output = resp.to_string();

        assert_eq!(
            output,
            "Code: AccessDenied, Message: Request has expired, RequestId: req-123, TraceId: trace-456"
        );
        // Display 不包含 resource 与 status_code
        assert!(!output.contains("/CourseWare/01.pptx"));
        assert!(!output.contains("403"));
    }

    /// Display 边界场景：所有字段为空时仍输出固定的骨架格式，不 panic。
    #[test]
    fn test_error_response_display_with_empty_fields() {
        let resp = ErrorResponse {
            code: String::new(),
            message: String::new(),
            resource: String::new(),
            request_id: String::new(),
            trace_id: String::new(),
            status_code: 0,
        };
        assert_eq!(
            resp.to_string(),
            "Code: , Message: , RequestId: , TraceId: "
        );
    }

    /// from_response 端到端：从构造的 reqwest::Response 提取 status/body 并解析出 COS 错误。
    #[tokio::test]
    async fn test_from_response_parses_cos_xml_error() {
        // 借助 reqwest::Response: From<http::Response<T>> 构造响应，无需真实网络
        let body = "<Error><Code>AccessDenied</Code><Message>Request has expired</Message>\
<Resource>/a/b.pptx</Resource><RequestId>req-abc</RequestId><TraceId>trace-xyz</TraceId></Error>";
        let http_resp = http::Response::builder().status(403).body(body).unwrap();
        let resp = reqwest::Response::from(http_resp);

        let err = ErrorResponse::from_response(resp).await;
        match err {
            CosError::Server(e) => {
                assert_eq!(e.code, "AccessDenied");
                assert_eq!(e.message, "Request has expired");
                assert_eq!(e.resource, "/a/b.pptx");
                assert_eq!(e.request_id, "req-abc");
                assert_eq!(e.trace_id, "trace-xyz");
                assert_eq!(e.status_code, 403);
            }
            other => panic!("expected CosError::Server, got {:?}", other),
        }
    }

    /// from_response 非 XML 场景：应把状态码与原始响应体回退成 HTTP{status_code} 错误。
    #[tokio::test]
    async fn test_from_response_non_xml_fallback() {
        let http_resp = http::Response::builder()
            .status(502)
            .body("502 Bad Gateway")
            .unwrap();
        let resp = reqwest::Response::from(http_resp);

        let err = ErrorResponse::from_response(resp).await;
        match err {
            CosError::Server(e) => {
                assert_eq!(e.code, "HTTP502");
                assert_eq!(e.message, "502 Bad Gateway");
                assert_eq!(e.status_code, 502);
            }
            other => panic!("expected CosError::Server, got {:?}", other),
        }
    }

    #[test]
    fn test_none_cos_server_error() {
        let err = CosError::InvalidConfig("Unknown".to_string());
        assert!(is_cos_error(&err).is_none());
        assert!(!is_not_found_error(&err));
        assert!(kms_source(&err).is_none());
    }

    #[test]
    fn kms_source_exposes_request_id() {
        let err = CosError::Kms {
            operation: "Decrypt",
            source: tencent_cloud_common::SdkError::ApiError {
                code: "InvalidParameter".into(),
                message: "bad blob".into(),
                request_id: "rid-decrypt".into(),
            },
        };
        assert_eq!(
            kms_source(&err).and_then(tencent_cloud_common::SdkError::request_id),
            Some("rid-decrypt")
        );
    }

    #[test]
    fn test_is_cos_error_xml_detects_error_root() {
        assert!(is_cos_error_xml(
            br#"<?xml version="1.0" encoding="UTF-8"?>
<Error>
  <Code>InternalError</Code>
  <Message>We encountered an internal error.</Message>
</Error>"#
        ));
        assert!(is_cos_error_xml(br#"<Error/>"#));
        assert!(!is_cos_error_xml(
            br#"<CopyObjectResult><ETag>"abc"</ETag></CopyObjectResult>"#
        ));
        assert!(!is_cos_error_xml(
            br#"<PostResponse><Key>exampleobject</Key></PostResponse>"#
        ));
        assert!(xml_root_is(
            br#"<?xml version="1.0"?><PostResponse><Key>k</Key></PostResponse>"#,
            "PostResponse"
        ));
        assert!(!is_cos_error_xml(b""));
        assert!(!is_cos_error_xml(b"not xml"));
    }

    #[test]
    fn test_reject_cos_error_xml_on_http_200() {
        let body = br#"<Error><Code>InternalError</Code><Message>failed</Message><RequestId>req-200</RequestId></Error>"#;
        let err = reject_cos_error_xml(body, 200).unwrap_err();
        match err {
            CosError::Server(resp) => {
                assert_eq!(resp.status_code, 200);
                assert_eq!(resp.code, "InternalError");
                assert_eq!(resp.request_id, "req-200");
            }
            other => panic!("expected CosError::Server, got {other:?}"),
        }
        assert!(
            reject_cos_error_xml(
                br#"<CopyObjectResult><ETag>"abc"</ETag></CopyObjectResult>"#,
                200
            )
            .is_ok()
        );
    }
}
