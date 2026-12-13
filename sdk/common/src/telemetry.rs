//! 日志辅助（仅在启用 `tracing` feature 时编译）。

use std::collections::BTreeMap;

use reqwest::header::HeaderMap;

/// 判断请求头名称是否属于敏感头（需在日志中脱敏）。
fn is_sensitive_header(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "authorization" | "proxy-authorization" | "x-tc-token"
    )
}

/// 生成脱敏后的请求头映射，避免日志泄漏 TC3 签名与临时凭证 Token。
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

/// 判断 Content-Type 是否为 JSON。
pub(crate) fn is_json(content_type: Option<&str>) -> bool {
    content_type
        .map(|ct| ct.to_ascii_lowercase().contains("json"))
        .unwrap_or(false)
}

/// 根据 Content-Type 生成 body 的日志值。
///
/// 云 API 3.0 请求/响应均为 JSON：记录文本预览；其他类型只给出占位说明，
/// 避免二进制/大文件刷屏。注意：业务 payload 中的口令等敏感字段不会自动脱敏，
/// 请仅在可信环境开启 `RUST_LOG=trace`。
pub(crate) fn body_log(content_type: Option<&str>, body: &[u8]) -> String {
    if body.is_empty() {
        return "<empty>".to_string();
    }
    if !is_json(content_type) {
        return "<skipped: non-json body>".to_string();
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
    fn test_is_json() {
        assert!(is_json(Some("application/json")));
        assert!(is_json(Some("application/json; charset=utf-8")));
        assert!(is_json(Some("APPLICATION/JSON")));
        assert!(!is_json(Some("application/xml")));
        assert!(!is_json(Some("application/octet-stream")));
        assert!(!is_json(None));
    }

    #[test]
    fn test_body_log_empty() {
        assert_eq!(body_log(Some("application/json"), b""), "<empty>");
    }

    #[test]
    fn test_body_log_json() {
        assert_eq!(
            body_log(Some("application/json"), br#"{"Limit":20}"#),
            r#"{"Limit":20}"#
        );
    }

    #[test]
    fn test_body_log_non_json() {
        assert_eq!(
            body_log(Some("application/xml"), b"<A/>"),
            "<skipped: non-json body>"
        );
        assert_eq!(body_log(None, b"raw"), "<skipped: non-json body>");
    }

    #[test]
    fn test_body_log_json_truncated() {
        let body = format!(r#"{{"Data":"{}"}}"#, "a".repeat(2048)).into_bytes();
        let preview = body_log(Some("application/json"), &body);
        assert!(preview.starts_with('{'));
        assert!(preview.ends_with(&format!("(<{} bytes total>)", body.len())));
    }

    #[test]
    fn test_redact_headers() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "authorization",
            "TC3-HMAC-SHA256 Credential=AKID/2026".parse().unwrap(),
        );
        headers.insert("x-tc-token", "sts-secret-token".parse().unwrap());
        headers.insert("x-tc-action", "DescribeInstances".parse().unwrap());
        headers.insert("content-type", "application/json".parse().unwrap());

        let redacted = redact_headers(&headers);
        assert_eq!(
            redacted.get("authorization").map(String::as_str),
            Some("<REDACTED>")
        );
        assert_eq!(
            redacted.get("x-tc-token").map(String::as_str),
            Some("<REDACTED>")
        );
        assert_eq!(
            redacted.get("x-tc-action").map(String::as_str),
            Some("DescribeInstances")
        );
        assert_eq!(
            redacted.get("content-type").map(String::as_str),
            Some("application/json")
        );
    }
}
