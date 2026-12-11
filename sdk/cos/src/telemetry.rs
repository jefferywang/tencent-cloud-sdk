//! 日志辅助（仅在启用 `tracing` feature 时编译）。

use std::collections::BTreeMap;

use http::HeaderMap;

/// 判断请求头名称是否属于敏感头（需在日志中脱敏）。
fn is_sensitive_header(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "authorization"
            | "proxy-authorization"
            | "x-cos-security-token"
            | "x-cos-server-side-encryption-customer-key"
            | "x-cos-server-side-encryption-customer-key-md5"
            | "x-cos-copy-source-server-side-encryption-customer-key"
            | "x-cos-copy-source-server-side-encryption-customer-key-md5"
            | "x-cos-server-side-encryption-context"
            | "x-cos-meta-client-side-encryption-key"
            | "x-cos-meta-client-side-encryption-start"
    )
}

/// 生成脱敏后的请求头映射，避免日志泄漏签名、临时凭证与 SSE-C/客户端加密密钥。
pub(crate) fn redact_headers(headers: &HeaderMap) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (name, value) in headers {
        let key = name.as_str().to_string();
        let val = if is_sensitive_header(&key) {
            "<REDACTED>".to_string()
        } else {
            value
                .to_str()
                .map(str::to_owned)
                .unwrap_or_else(|_| "<non-utf8>".to_string())
        };
        out.insert(key, val);
    }
    out
}

/// 判断 Content-Type 是否为 XML，如 `application/xml`、`text/xml`、`application/atom+xml`。
pub(crate) fn is_xml(content_type: Option<&str>) -> bool {
    content_type
        .map(|ct| ct.to_ascii_lowercase().contains("xml"))
        .unwrap_or(false)
}

/// 根据 Content-Type 生成 body 的日志值。
///
/// 仅当 body 为 XML 时记录其内容预览；其他类型（JSON、二进制、大文件等）暂不记录，
/// 只给出占位说明，避免二进制/大文件刷屏与无结构化价值的噪声。
pub(crate) fn body_log(content_type: Option<&str>, body: &[u8]) -> String {
    if body.is_empty() {
        return "<empty>".to_string();
    }
    if !is_xml(content_type) {
        return "<skipped: non-xml body>".to_string();
    }
    body_preview(body)
}

/// 文本预览：按字节上限截断（UTF-8 lossy 处理截断边界），超限时附总字节数。
fn body_preview(body: &[u8]) -> String {
    /// 文本预览的最大字节数。
    const MAX: usize = 1024;

    let head = &body[..body.len().min(MAX)];
    let text = String::from_utf8_lossy(head);
    if body.len() > MAX {
        format!("{text}… (<{} bytes total>)", body.len())
    } else {
        text.into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_xml() {
        assert!(is_xml(Some("application/xml")));
        assert!(is_xml(Some("text/xml")));
        assert!(is_xml(Some("application/xml; charset=utf-8")));
        assert!(is_xml(Some("APPLICATION/XML")));
        assert!(!is_xml(Some("application/json")));
        assert!(!is_xml(Some("application/octet-stream")));
        assert!(!is_xml(None));
    }

    #[test]
    fn test_body_log_empty() {
        assert_eq!(body_log(Some("application/xml"), b""), "<empty>");
    }

    #[test]
    fn test_body_log_xml() {
        assert_eq!(
            body_log(Some("application/xml"), b"<Demo><Name>x</Name></Demo>"),
            "<Demo><Name>x</Name></Demo>"
        );
    }

    #[test]
    fn test_body_log_non_xml() {
        assert_eq!(
            body_log(Some("application/json"), b"{\"k\":1}"),
            "<skipped: non-xml body>"
        );
        // 无 Content-Type 也视为非 XML
        assert_eq!(body_log(None, b"raw bytes"), "<skipped: non-xml body>");
    }

    #[test]
    fn test_body_log_xml_truncated() {
        let body = format!("<A>{}</A>", "a".repeat(2048)).into_bytes();
        let preview = body_log(Some("text/xml"), &body);
        assert!(preview.starts_with("<A>"));
        assert!(preview.ends_with(&format!("(<{} bytes total>)", body.len())));
    }

    #[test]
    fn test_redact_headers() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "authorization",
            "q-sign-algorithm=sha1&q-signature=secret".parse().unwrap(),
        );
        headers.insert("x-cos-security-token", "sts-secret-token".parse().unwrap());
        headers.insert(
            "x-cos-server-side-encryption-customer-key",
            "base64-ssec-key".parse().unwrap(),
        );
        headers.insert(
            "x-cos-copy-source-server-side-encryption-customer-key",
            "base64-copy-ssec-key".parse().unwrap(),
        );
        headers.insert("content-type", "application/xml".parse().unwrap());

        let redacted = redact_headers(&headers);
        assert_eq!(
            redacted.get("authorization").map(String::as_str),
            Some("<REDACTED>")
        );
        assert_eq!(
            redacted.get("x-cos-security-token").map(String::as_str),
            Some("<REDACTED>")
        );
        assert_eq!(
            redacted
                .get("x-cos-server-side-encryption-customer-key")
                .map(String::as_str),
            Some("<REDACTED>")
        );
        assert_eq!(
            redacted
                .get("x-cos-copy-source-server-side-encryption-customer-key")
                .map(String::as_str),
            Some("<REDACTED>")
        );
        assert_eq!(
            redacted.get("content-type").map(String::as_str),
            Some("application/xml")
        );
    }
}
