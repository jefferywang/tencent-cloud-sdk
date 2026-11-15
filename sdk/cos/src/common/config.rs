use std::time::Duration;

use bon::Builder;

/// COS 客户端配置
///
/// # 示例：
/// ```
/// use tencent_cloud_cos::CosConfig;
///
/// // 创建默认配置
/// let config = CosConfig::default();
///
/// // 创建默认配置
/// let config = CosConfig::builder().build();
///
/// // 基于默认配置修改
/// let config = CosConfig::builder().enable_crc(false).build();
/// ```
#[derive(Debug, Clone, Builder)]
pub struct CosConfig {
    /// 是否启用 CRC64 校验（默认 `true`）
    ///
    /// 开启后，SDK 会在以下路径将本地计算的 CRC64-ECMA 与响应头
    /// `x-cos-hash-crc64ecma` 比对（服务端未返回该头时跳过，例如旧对象）：
    ///
    /// - [`ObjectService::put`](crate::object::ObjectService::put) /
    ///   [`put_file`](crate::object::ObjectService::put_file) /
    ///   [`post`](crate::object::ObjectService::post)
    /// - [`ObjectService::upload_part`](crate::object::ObjectService::upload_part)
    /// - [`ObjectService::complete_multipart_upload`](crate::object::ObjectService::complete_multipart_upload)
    ///   （各 [`CompletedPart`](crate::object::CompletedPart) 需带齐 CRC / size）
    /// - [`ObjectService::get`](crate::object::ObjectService::get) /
    ///   [`get_to_file`](crate::object::ObjectService::get_to_file)
    ///   （带 `Range` 时跳过，因部分内容无法与整对象 CRC 比对；`get` 需通过
    ///   [`ObjectGetResponse`](crate::object::ObjectGetResponse) 的 `bytes`/`text`/`write_to` 消费）
    #[builder(default = true)]
    pub enable_crc: bool,

    /// 重试次数（默认 `3`）
    #[builder(default = 3)]
    pub retry_count: u32,

    /// 重试间隔（默认 `1` 秒）
    #[builder(default = Duration::from_secs(1))]
    pub retry_interval: Duration,

    /// 请求超时（默认 `100` 秒）
    #[builder(default = Duration::from_secs(100))]
    pub timeout: Duration,

    /// 签名有效期（默认 `3600` 秒）
    #[builder(default = Duration::from_secs(3600))]
    pub sign_expire: Duration,

    /// User-Agent 头，默认为 `cos-rust-sdk/{pkg_version}`
    #[builder(default = format!("cos-rust-sdk/{}", env!("CARGO_PKG_VERSION")))]
    pub user_agent: String,

    /// 是否启用 ObjectKey 简化检查（防止路径遍历，默认 true）
    ///
    /// 当启用时，如果对象键名包含 `/../` 等路径遍历字符，会将其简化
    #[builder(default = true)]
    pub object_key_simplify_check: bool,
}

impl Default for CosConfig {
    fn default() -> Self {
        Self::builder().build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default() {
        let config = CosConfig::default();
        assert!(config.enable_crc);
        assert_eq!(config.retry_count, 3);
        assert_eq!(config.retry_interval, Duration::from_secs(1));
        assert_eq!(config.timeout, Duration::from_secs(100));
        assert_eq!(config.sign_expire, Duration::from_secs(3600));
        assert_eq!(
            config.user_agent,
            format!("cos-rust-sdk/{}", env!("CARGO_PKG_VERSION"))
        );
        assert!(config.object_key_simplify_check);

        let config = CosConfig::builder().build();
        assert!(config.enable_crc);
        assert_eq!(config.retry_count, 3);
        assert_eq!(config.retry_interval, Duration::from_secs(1));
        assert_eq!(config.timeout, Duration::from_secs(100));
        assert_eq!(config.sign_expire, Duration::from_secs(3600));
        assert_eq!(
            config.user_agent,
            format!("cos-rust-sdk/{}", env!("CARGO_PKG_VERSION"))
        );
        assert!(config.object_key_simplify_check);
    }

    #[test]
    fn test_modify() {
        let config = CosConfig::builder().enable_crc(false).build();
        assert!(!config.enable_crc);
    }
}
