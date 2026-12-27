use hmac::digest::InvalidLength;
use reqwest::header::{HeaderMap, InvalidHeaderValue, ToStrError};
use thiserror::Error;

/// SDK 统一错误。
///
/// 产品 crate 的 API 均返回 [`crate::SdkResult`]。可用 [`SdkError::request_id`]
/// 取出已知 `RequestId`，用 [`SdkError::is_retryable`] 判断是否属于默认可重试类别。
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SdkError {
    /// 无法归入其他变体的错误，例如响应缺少业务数据。
    #[error("Unknown error: {0}")]
    Unknown(String),

    /// 签名方法格式化错误（Failed to parse sign method）
    #[error("Failed to parse sign method: {0}")]
    ParseSignMethodError(String),

    /// 协议格式化错误（Failed to parse schema）
    #[error("Failed to parse schema: {0}")]
    ParseSchemaError(String),

    /// HTTP 头值非法，无法写入请求。
    #[error("Invalid header value: {0}")]
    InvalidHeaderValue(#[from] InvalidHeaderValue),

    /// HTTP 头值无法转成字符串。
    #[error("Failed to convert header value to string: {0}")]
    HeaderValueToStrError(#[from] ToStrError),

    /// JSON 编解码失败。HTTP 200 但业务字段缺失时，会尽量带上响应里的 `RequestId`。
    #[error("JSON error: {source}")]
    JsonError {
        /// serde_json 原始错误。
        #[source]
        source: serde_json::Error,
        /// 若响应里能解析到 `RequestId`，则一并带上。
        request_id: Option<String>,
    },

    /// HMAC 密钥长度非法。
    #[error("Digest invalid length: {0}")]
    DigestInvalidLength(#[from] InvalidLength),

    /// 传输层错误（连接、超时、读响应体失败等）。
    #[error("HTTP error: {source}")]
    HttpError {
        /// 传输层错误。
        #[source]
        source: crate::TransportError,
        /// 若响应头或响应体里能解析到 `RequestId`，则一并带上。
        request_id: Option<String>,
    },

    /// 非 2xx HTTP 状态码错误
    #[error("HTTP status error {status}: {body}")]
    HttpStatus {
        /// HTTP 状态码。
        status: u16,
        /// 响应体原文。
        body: String,
        /// 若响应头或响应体里能解析到 `RequestId`，则一并带上。
        request_id: Option<String>,
    },

    /// 接入域名非法，例如缺少 host 或含有无法解析的字符。
    #[error("Invalid endpoint: {0}")]
    InvalidEndpoint(String),

    /// 本地参数校验失败（未发往服务端）
    #[error("Invalid parameter `{field}`: {message}")]
    InvalidParameter {
        /// 出错的参数名。
        field: String,
        /// 失败原因。
        message: String,
    },

    /// 签名请求缺少访问凭证
    #[error("Missing credential for signed request")]
    MissingCredential,

    /// 默认凭证链或环境变量中找不到可用凭证
    #[error("Credential not found: {0}")]
    CredentialNotFound(String),

    /// 读取或刷新凭证失败
    #[error("Failed to load credential: {0}")]
    CredentialLoad(String),

    /// 临时凭证已过期，签名前拒绝继续使用旧密钥。
    #[error("Temporary credential expired at unix time {expired_time}{}", .last_refresh_error.as_deref().map(|err| format!(": {err}")).unwrap_or_default())]
    CredentialExpired {
        /// 过期时间（Unix 秒）。
        expired_time: i64,
        /// 最近一次刷新失败原因；没有刷新记录时为 `None`。
        last_refresh_error: Option<String>,
    },

    /// API错误（TencentCloudAPIError）
    #[error("[TencentCloudAPIError] Code={code}, Message={message}, RequestId={request_id}")]
    ApiError {
        /// 腾讯云业务错误码，例如 `AuthFailure.SignatureFailure`。
        code: String,
        /// 腾讯云业务错误信息。
        message: String,
        /// 服务端 `RequestId`，提交工单时需要带上。
        request_id: String,
    },
}

impl SdkError {
    /// 返回错误关联的腾讯云 `RequestId`（若已知）。
    ///
    /// 业务错误 [`ApiError`](Self::ApiError) 始终携带；`JsonError` / `HttpStatus` /
    /// `HttpError` 在响应头 `X-TC-RequestId` 或 JSON `Response.RequestId` 可解析时返回。
    pub fn request_id(&self) -> Option<&str> {
        match self {
            Self::ApiError { request_id, .. } => Some(request_id.as_str()),
            Self::JsonError { request_id, .. }
            | Self::HttpError { request_id, .. }
            | Self::HttpStatus { request_id, .. } => request_id.as_deref(),
            _ => None,
        }
    }

    /// 判断该错误是否属于 SDK 默认可重试类别。
    ///
    /// 包括传输层失败、HTTP 429 / 5xx，以及业务码 `RequestLimitExceeded*` / `InternalError*`。
    /// 调用方仍需自行确认接口幂等；客户端仅对 [`crate::SdkRequest::retryable`] 为 `true` 的请求自动重试网络失败与 5xx。
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::HttpError { source, .. } => source.is_retryable(),
            Self::HttpStatus { status, .. } => *status == 429 || (500..600).contains(status),
            Self::ApiError { code, .. } => {
                is_rate_limit_code(code)
                    || code == "InternalError"
                    || code.starts_with("InternalError.")
            }
            _ => false,
        }
    }

    pub(crate) fn json(source: serde_json::Error, request_id: Option<String>) -> Self {
        Self::JsonError { source, request_id }
    }

    pub(crate) fn http(source: reqwest::Error, request_id: Option<String>) -> Self {
        Self::HttpError {
            source: source.into(),
            request_id,
        }
    }

    pub(crate) fn elapsed(
        message: &str,
        source: tokio::time::error::Elapsed,
        request_id: Option<String>,
    ) -> Self {
        Self::HttpError {
            source: crate::TransportError::elapsed(message, source),
            request_id,
        }
    }

    pub(crate) fn http_status(status: u16, body: String, request_id: Option<String>) -> Self {
        Self::HttpStatus {
            status,
            body,
            request_id,
        }
    }
}

impl From<serde_json::Error> for SdkError {
    fn from(source: serde_json::Error) -> Self {
        Self::json(source, None)
    }
}

impl From<crate::TransportError> for SdkError {
    fn from(source: crate::TransportError) -> Self {
        Self::HttpError {
            source,
            request_id: None,
        }
    }
}

pub(crate) fn is_rate_limit_code(code: &str) -> bool {
    code == "RequestLimitExceeded" || code.starts_with("RequestLimitExceeded.")
}

pub(crate) fn request_id_from_response(headers: &HeaderMap, body: &[u8]) -> Option<String> {
    request_id_from_headers(headers).or_else(|| request_id_from_json(body))
}

pub(crate) fn request_id_from_headers(headers: &HeaderMap) -> Option<String> {
    headers
        .get("X-TC-RequestId")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

pub(crate) fn request_id_from_json(body: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    value
        .get("Response")
        .and_then(|response| response.get("RequestId"))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_id_from_json_body() {
        let body = br#"{"Response":{"RequestId":"rid-1","TotalCount":1}}"#;
        assert_eq!(request_id_from_json(body).as_deref(), Some("rid-1"));
        assert_eq!(request_id_from_json(b"not-json"), None);
    }

    #[test]
    fn api_error_exposes_request_id_and_retry_flag() {
        let err = SdkError::ApiError {
            code: "RequestLimitExceeded".into(),
            message: "slow down".into(),
            request_id: "rid-limit".into(),
        };
        assert_eq!(err.request_id(), Some("rid-limit"));
        assert!(err.is_retryable());

        let auth = SdkError::ApiError {
            code: "AuthFailure.SignatureFailure".into(),
            message: "bad sign".into(),
            request_id: "rid-auth".into(),
        };
        assert_eq!(auth.request_id(), Some("rid-auth"));
        assert!(!auth.is_retryable());
    }

    #[test]
    fn http_status_retryable_for_429_and_5xx() {
        let too_many = SdkError::http_status(429, "limit".into(), Some("rid-429".into()));
        assert_eq!(too_many.request_id(), Some("rid-429"));
        assert!(too_many.is_retryable());

        let server = SdkError::http_status(503, "down".into(), None);
        assert!(server.is_retryable());

        let bad_request = SdkError::http_status(400, "bad".into(), Some("rid-400".into()));
        assert!(!bad_request.is_retryable());
    }

    #[test]
    fn json_error_keeps_request_id() {
        let source = serde_json::from_str::<u32>("\"x\"").unwrap_err();
        let err = SdkError::json(source, Some("rid-json".into()));
        assert_eq!(err.request_id(), Some("rid-json"));
        assert!(!err.is_retryable());
    }

    #[test]
    fn credential_expired_is_not_retryable() {
        let err = SdkError::CredentialExpired {
            expired_time: 1,
            last_refresh_error: Some("refresh failed".into()),
        };
        assert!(!err.is_retryable());
        assert!(err.to_string().contains("refresh failed"));
    }
}
