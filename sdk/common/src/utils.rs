use hmac::{Hmac, KeyInit, Mac};
use reqwest::Url;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::{SdkError, SdkResult};

type HmacSha256 = Hmac<Sha256>;

// 计算 SHA256 哈希值
pub(crate) fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

pub(crate) fn hmac_sha256(key: &[u8], data: &[u8]) -> SdkResult<Zeroizing<Vec<u8>>> {
    let mut mac = HmacSha256::new_from_slice(key)?;
    mac.update(data);
    Ok(Zeroizing::new(mac.finalize().into_bytes().to_vec()))
}

/// 从 URL 中提取 host 部分。
///
/// 行为：
/// - 自动补 scheme（裸 host 输入也能解析）
/// - 标准端口（http/80, https/443）会被剥离
/// - **非标准端口会保留**（如 mock server 的随机端口）
///
/// 例子：
/// - `"https://cvm.tencentcloudapi.com"` → `"cvm.tencentcloudapi.com"`
/// - `"https://cvm.tencentcloudapi.com:443"` → `"cvm.tencentcloudapi.com"`（标准端口剥离）
/// - `"http://127.0.0.1:65535"` → `"127.0.0.1:65535"`（非标准端口保留）
/// - `"cvm.tencentcloudapi.com"`（无 scheme） → `"cvm.tencentcloudapi.com"`
pub(crate) fn get_host(url: &str) -> SdkResult<String> {
    let normalized = if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else {
        format!("https://{url}")
    };

    let parsed = normalized
        .parse::<Url>()
        .map_err(|e| SdkError::InvalidEndpoint(format!("{url}: {e}")))?;

    let host = parsed
        .host_str()
        .ok_or_else(|| SdkError::InvalidEndpoint(format!("{url}: host not found")))?;

    // 仅在非标准端口时保留 :port
    let result = match (parsed.scheme(), parsed.port()) {
        (_, None) => host.to_string(),
        ("http", Some(80)) | ("https", Some(443)) => host.to_string(),
        (_, Some(port)) => format!("{host}:{port}"),
    };

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_hex() {
        let data = br#"{"Limit": 1, "Filters": [{"Values": ["\u672a\u547d\u540d"], "Name": "instance-name"}]}"#;
        let hex = sha256_hex(data);
        assert_eq!(
            hex,
            "35e9c5b0e3ae67532d3c9f17ead6c90222632e5b1ff7f6e89887f1398934f064"
        );
    }

    /// RFC 4231 HMAC-SHA256 用例 1，锁定 helper 返回值与算法结果。
    #[test]
    fn test_hmac_sha256_rfc4231_case1() {
        let key = [0x0b; 20];
        let mac = hmac_sha256(&key, b"Hi There").unwrap();
        assert_eq!(
            hex::encode(&*mac),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    #[test]
    fn test_get_host() {
        // 带 scheme（标准端口隐含，无端口标识）
        assert_eq!(get_host("https://www.baidu.com").unwrap(), "www.baidu.com");
        assert_eq!(get_host("http://www.baidu.com").unwrap(), "www.baidu.com");
        // 标准端口被剥离
        assert_eq!(
            get_host("https://www.baidu.com:443").unwrap(),
            "www.baidu.com"
        );
        assert_eq!(
            get_host("http://www.baidu.com:80").unwrap(),
            "www.baidu.com"
        );
        // 非标准端口保留
        assert_eq!(
            get_host("http://127.0.0.1:65535").unwrap(),
            "127.0.0.1:65535"
        );
        assert_eq!(
            get_host("https://www.baidu.com:8080").unwrap(),
            "www.baidu.com:8080"
        );
        // 裸 host
        assert_eq!(
            get_host("cvm.tencentcloudapi.com").unwrap(),
            "cvm.tencentcloudapi.com"
        );
        // 裸 host + 非标准端口
        assert_eq!(
            get_host("cvm.tencentcloudapi.com:8080").unwrap(),
            "cvm.tencentcloudapi.com:8080"
        );
        // 非法
        assert!(matches!(get_host("   "), Err(SdkError::InvalidEndpoint(_))));
    }
}
