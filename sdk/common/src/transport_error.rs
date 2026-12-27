use std::error::Error;
use std::fmt;

/// HTTP 传输失败的类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TransportErrorKind {
    /// 连接、读取或整次请求超时。
    Timeout,
    /// 建立连接失败。
    Connect,
    /// 请求构造或发送失败。
    Request,
    /// 读取响应体失败。
    Body,
    /// 构建 HTTP 客户端失败，例如代理 URL 非法。
    Builder,
    /// 跟随重定向失败。
    Redirect,
    /// 响应解码失败。
    Decode,
    /// 其他传输层失败。
    Other,
}

/// SDK 公开的传输层错误。
///
/// 内部仍由 HTTP 客户端产生，但公开字段不再暴露底层实现类型。可用
/// [`kind`](Self::kind)、[`is_timeout`](Self::is_timeout) 判断失败原因。
#[derive(Debug)]
pub struct TransportError {
    kind: TransportErrorKind,
    message: String,
    source: Box<dyn Error + Send + Sync>,
}

impl TransportError {
    /// SDK 自行计时得到的超时。
    pub(crate) fn elapsed(message: impl Into<String>, source: tokio::time::error::Elapsed) -> Self {
        Self {
            kind: TransportErrorKind::Timeout,
            message: message.into(),
            source: Box::new(source),
        }
    }

    /// 返回失败类别。
    pub fn kind(&self) -> TransportErrorKind {
        self.kind
    }

    /// 返回错误说明。
    pub fn message(&self) -> &str {
        &self.message
    }

    /// 是否为超时。
    pub fn is_timeout(&self) -> bool {
        self.kind == TransportErrorKind::Timeout
    }

    /// 是否为连接失败。
    pub fn is_connect(&self) -> bool {
        self.kind == TransportErrorKind::Connect
    }

    /// 是否为客户端构建失败。
    pub fn is_builder(&self) -> bool {
        self.kind == TransportErrorKind::Builder
    }

    /// 是否属于 SDK 默认可重试的传输失败。
    pub fn is_retryable(&self) -> bool {
        matches!(
            self.kind,
            TransportErrorKind::Timeout
                | TransportErrorKind::Connect
                | TransportErrorKind::Request
                | TransportErrorKind::Body
        )
    }
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for TransportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}

impl From<reqwest::Error> for TransportError {
    fn from(err: reqwest::Error) -> Self {
        let kind = if err.is_timeout() {
            TransportErrorKind::Timeout
        } else if err.is_connect() {
            TransportErrorKind::Connect
        } else if err.is_builder() {
            TransportErrorKind::Builder
        } else if err.is_body() {
            TransportErrorKind::Body
        } else if err.is_decode() {
            TransportErrorKind::Decode
        } else if err.is_redirect() {
            TransportErrorKind::Redirect
        } else if err.is_request() {
            TransportErrorKind::Request
        } else {
            TransportErrorKind::Other
        };
        Self {
            kind,
            message: err.to_string(),
            source: Box::new(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_error_maps_to_builder_kind() {
        let proxy_err = reqwest::Proxy::all("not a url").unwrap_err();
        let transport = TransportError::from(proxy_err);
        assert!(transport.is_builder());
        assert_eq!(transport.kind(), TransportErrorKind::Builder);
        assert!(!transport.is_retryable());
        assert!(!transport.message().is_empty());
    }
}
