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
    ///   [`post`](crate::object::ObjectService::post) /
    ///   [`post_file`](crate::object::ObjectService::post_file) /
    ///   [`append`](crate::object::ObjectService::append)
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

    /// 建立连接（含 TLS）的超时（默认 `10` 秒）
    #[builder(default = Duration::from_secs(10))]
    pub connect_timeout: Duration,

    /// 读超时（默认 `100` 秒）
    ///
    /// 作用于每一次读取响应体；成功读到数据后重新计时。下载过程中只要持续收到数据，
    /// 大文件 `get` / `download` 就不会因为总耗时超过该值而失败。
    #[builder(default = Duration::from_secs(100))]
    pub read_timeout: Duration,

    /// 整次请求超时（从开始连接到读完整个响应体）
    ///
    /// 默认 `None`，避免大文件传输被总时长截断。需要限制单次调用总耗时时再设置。
    pub timeout: Option<Duration>,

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
        assert_eq!(config.connect_timeout, Duration::from_secs(10));
        assert_eq!(config.read_timeout, Duration::from_secs(100));
        assert_eq!(config.timeout, None);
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
        assert_eq!(config.connect_timeout, Duration::from_secs(10));
        assert_eq!(config.read_timeout, Duration::from_secs(100));
        assert_eq!(config.timeout, None);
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

        let config = CosConfig::builder()
            .connect_timeout(Duration::from_secs(3))
            .read_timeout(Duration::from_secs(30))
            .timeout(Duration::from_secs(60))
            .build();
        assert_eq!(config.connect_timeout, Duration::from_secs(3));
        assert_eq!(config.read_timeout, Duration::from_secs(30));
        assert_eq!(config.timeout, Some(Duration::from_secs(60)));
    }
}
