use base64::Engine;
use hmac::{Hmac, KeyInit, Mac};
use sha1::{Digest, Sha1};

type HmacSha1 = Hmac<Sha1>;

/// 计算 HMAC-SHA1
pub(crate) fn hmac_sha1(key: &[u8], message: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha1::new_from_slice(key).expect("HMAC can take key of any size");
    mac.update(message);
    mac.finalize().into_bytes().to_vec()
}

/// HMAC-SHA1 签名并返回 Base64 编码
#[allow(dead_code)]
pub(crate) fn hmac_sha1_base64(key: &[u8], message: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(hmac_sha1(key, message))
}

/// 计算 HMAC-SHA1 并返回十六进制字符串
pub(crate) fn hmac_sha1_hex(key: &[u8], message: &[u8]) -> String {
    hex::encode(hmac_sha1(key, message))
}

/// 计算 SHA1 哈希并返回十六进制字符串
pub(crate) fn sha1_hex(data: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

/// 计算 MD5 哈希并返回 Base64 编码（用于 Content-MD5 请求头）
pub(crate) fn md5_base64(data: &[u8]) -> String {
    use md5::{Digest as _, Md5};
    let digest = Md5::digest(data);
    base64::engine::general_purpose::STANDARD.encode(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hmac_sha1_hex() {
        let result = hmac_sha1_hex(b"key", b"message");
        assert!(!result.is_empty());
        assert_eq!(result.len(), 40); // SHA1 hex = 20 bytes * 2
    }

    #[test]
    fn test_sha1_hex() {
        let result = sha1_hex(b"hello");
        assert_eq!(result, "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d");
    }

    #[test]
    fn test_hmac_sha1_base64() {
        let result = hmac_sha1_base64(b"key", b"message");
        assert!(!result.is_empty());
        // HmacSHA1 产生 20 字节，Base64 编码后 28 字符
        assert_eq!(result.len(), 28);
    }

    #[test]
    fn test_md5_base64() {
        // MD5("hello") = 5d41402abc4b2a76b9719d911017c592
        // Base64 = XUFAKrxLKna5cZ2REBfFkg==
        assert_eq!(md5_base64(b"hello"), "XUFAKrxLKna5cZ2REBfFkg==");
    }
}
