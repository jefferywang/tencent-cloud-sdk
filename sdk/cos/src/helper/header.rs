use reqwest::header::HeaderValue;

use crate::{CosError, CosResult};

/// 安全创建 HeaderValue，将无效值转换为 CosError 而非 panic
///
/// 替代 `HeaderValue::from_str(v).unwrap()` 模式
pub(crate) fn header_value(v: &str) -> CosResult<HeaderValue> {
    HeaderValue::from_str(v)
        .map_err(|e| CosError::InvalidConfig(format!("invalid header value '{}': {}", v, e)))
}

/// 格式化 RFC 2616 单一字节 Range（`bytes=first-last`）。
///
/// COS 仅支持单一范围：`start` 为含端点起始偏移；`end` 为含端点结束偏移，
/// `None` 表示一直读到对象末尾（`bytes=start-`）。
///
/// 用于 [`ObjectGetOptions::range`](crate::object::ObjectGetOptions::range) /
/// [`UploadPartCopyOptions::copy_source_range`](crate::object::UploadPartCopyOptions::copy_source_range)
/// 等字符串字段。
pub fn format_range(start: u64, end: Option<u64>) -> String {
    match end {
        Some(e) => format!("bytes={start}-{e}"),
        None => format!("bytes={start}-"),
    }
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
    fn test_header_value() {
        let v = "1234567890";
        assert_eq!(header_value(v).unwrap(), HeaderValue::from_static(v));
        assert!(header_value("\n").is_err());
    }
}
