use hmac::digest::InvalidLength;
use reqwest::header::{InvalidHeaderValue, ToStrError};
use thiserror::Error;

/// SDK error
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SdkError {
    #[error("Unknown error: {0}")]
    Unknown(String),

    /// 签名方法格式化错误（Failed to parse sign method）
    #[error("Failed to parse sign method: {0}")]
    ParseSignMethodError(String),

    /// 请求方法格式化错误（Failed to parse request method）
    #[error("Failed to parse request method: {0}")]
    ParseReqMethodError(String),

    /// 协议格式化错误（Failed to parse schema）
    #[error("Failed to parse schema: {0}")]
    ParseSchemaError(String),

    #[error("Invalid header value: {0}")]
    InvalidHeaderValue(#[from] InvalidHeaderValue),

    #[error("Failed to convert header value to string: {0}")]
    HeaderValueToStrError(#[from] ToStrError),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Digest invalid length: {0}")]
    DigestInvalidLength(#[from] InvalidLength),

    #[error("HTTP error: {0}")]
    HttpError(#[from] reqwest::Error),

    /// 非 2xx HTTP 状态码错误
    #[error("HTTP status error {status}: {body}")]
    HttpStatus { status: u16, body: String },

    #[error("Invalid endpoint: {0}")]
    InvalidEndpoint(String),

    /// 本地参数校验失败（未发往服务端）
    #[error("Invalid parameter `{field}`: {message}")]
    InvalidParameter { field: String, message: String },

    /// 签名请求缺少访问凭证
    #[error("Missing credential for signed request")]
    MissingCredential,

    /// API错误（TencentCloudAPIError）
    #[error("[TencentCloudAPIError] Code={code}, Message={message}, RequestId={request_id}")]
    ApiError {
        code: String,
        message: String,
        request_id: String,
    },
}
