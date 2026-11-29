//! Base64 编解码辅助（KMS 线上字段多为 Base64 字符串）。

use base64::{Engine as _, engine::general_purpose::STANDARD};
use tencent_cloud_common::{SdkError, SdkResult};

/// 标准 Base64 编码。
pub fn encode_standard(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

/// 标准 Base64 解码。
pub fn decode_standard(s: &str) -> SdkResult<Vec<u8>> {
    STANDARD
        .decode(s.trim())
        .map_err(|e| SdkError::InvalidParameter {
            field: "Base64".into(),
            message: e.to_string(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let s = encode_standard(b"test\n");
        assert_eq!(s, "dGVzdAo=");
        assert_eq!(decode_standard(&s).unwrap(), b"test\n");
    }
}
