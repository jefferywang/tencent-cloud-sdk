use reqwest::header::{HeaderMap, HeaderValue};

use crate::{CosError, CosResult};

/// 安全创建 HeaderValue，将无效值转换为 CosError 而非 panic
///
/// 替代 `HeaderValue::from_str(v).unwrap()` 模式
pub(crate) fn header_value(v: &str) -> CosResult<HeaderValue> {
    HeaderValue::from_str(v)
        .map_err(|e| CosError::InvalidConfig(format!("invalid header value '{}': {}", v, e)))
}

/// 格式化 Range 头
///
/// # Arguments
/// * `start` - 起始字节（包含）
/// * `end` - 结束字节（包含，None 表示到末尾）
pub fn format_range(start: u64, end: Option<u64>) -> String {
    match end {
        Some(e) => format!("bytes={}-{}", start, e),
        None => format!("bytes={}-", start),
    }
}

/// 从响应头中获取 Content-Length
pub fn get_content_length(headers: &HeaderMap) -> Option<u64> {
    headers
        .get(reqwest::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok())
}

/// 从响应头中获取 ETag
pub fn get_etag(headers: &HeaderMap) -> Option<String> {
    headers
        .get(reqwest::header::ETAG)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim_matches('"').to_string())
}

/// 从响应头中获取 x-cos-request-id
pub fn get_request_id(headers: &HeaderMap) -> String {
    headers
        .get("x-cos-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string()
}

/// 从响应头中获取 x-cos-hash-crc64ecma
pub fn get_crc64(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-cos-hash-crc64ecma")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    #[test]
    fn test_format_range() {
        assert_eq!(format_range(0, Some(100)), "bytes=0-100");
        assert_eq!(format_range(100, None), "bytes=100-");
    }

    #[test]
    fn test_get_content_length() {
        let headers = HeaderMap::new();
        assert_eq!(get_content_length(&headers), None);
        let mut headers = HeaderMap::new();
        headers.insert("content-length", HeaderValue::from_static("100"));
        assert_eq!(get_content_length(&headers), Some(100));
    }

    #[test]
    fn test_get_etag() {
        let headers = HeaderMap::new();
        assert_eq!(get_etag(&headers), None);
        let mut headers = HeaderMap::new();
        headers.insert("etag", HeaderValue::from_static("1234567890"));
        assert_eq!(get_etag(&headers), Some("1234567890".to_string()));
    }

    #[test]
    fn test_get_request_id() {
        let headers = HeaderMap::new();
        assert_eq!(get_request_id(&headers), "");
        let mut headers = HeaderMap::new();
        headers.insert("x-cos-request-id", HeaderValue::from_static("1234567890"));
        assert_eq!(get_request_id(&headers), "1234567890");
    }

    #[test]
    fn test_get_crc64() {
        let headers = HeaderMap::new();
        assert_eq!(get_crc64(&headers), None);
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-cos-hash-crc64ecma",
            HeaderValue::from_static("1234567890"),
        );
        assert_eq!(get_crc64(&headers), Some("1234567890".to_string()));
    }

    #[test]
    fn test_header_value() {
        let v = "1234567890";
        assert_eq!(header_value(v).unwrap(), HeaderValue::from_static(v));
        assert!(header_value("\n").is_err());
    }
}
