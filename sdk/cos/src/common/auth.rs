use std::time::Duration;

use bon::Builder;
use jiff::Timestamp;

/// 默认签名有效期，1 小时，即 3600 秒
pub const DEFAULT_AUTH_EXPIRE: i64 = 3600;

/// 签名时间范围
///
/// ## 示例
/// ```rust
/// use tencent_cloud_cos::AuthTime;
/// use std::time::Duration;
///
/// // 根据有效期创建签名时间范围，默认生效时间均为当前时间戳
/// let auth_time = AuthTime::new(Duration::from_secs(3600));
///
/// // 以 builder 形式创建签名时间范围，默认生效时间均为当前时间戳，默认有效期为 1 小时
/// let auth_time = AuthTime::builder().build();
///
/// // 以 default 形式创建签名时间范围，有效期也是 1 个小时
/// let auth_time = AuthTime::default();
///
/// // 以 builder 形式自定义创建签名时间范围
/// let auth_time = AuthTime::builder()
///     .sign_start_time(1000)
///     .sign_end_time(2000)
///     .key_start_time(3000)
///     .key_end_time(4000)
///     .build();
/// ```
#[derive(Debug, Clone, Builder)]
pub struct AuthTime {
    /// 签名生效时间（Unix 时间戳）
    #[builder(default = Timestamp::now().as_second())]
    pub sign_start_time: i64,

    /// 签名失效时间（Unix 时间戳）
    #[builder(default = sign_start_time + DEFAULT_AUTH_EXPIRE)]
    pub sign_end_time: i64,

    /// 密钥生效时间（Unix 时间戳）
    #[builder(default = sign_start_time)]
    pub key_start_time: i64,

    /// 密钥失效时间（Unix 时间戳）
    #[builder(default = sign_start_time + DEFAULT_AUTH_EXPIRE)]
    pub key_end_time: i64,
}

impl AuthTime {
    /// 创建新的签名时间范围
    ///
    /// # Arguments
    /// * `expire` - 签名有效期
    pub fn new(expire: Duration) -> Self {
        let now = Timestamp::now().as_second();
        let end = now + expire.as_secs() as i64;
        Self {
            sign_start_time: now,
            sign_end_time: end,
            key_start_time: now,
            key_end_time: end,
        }
    }

    /// 获取签名时间字符串：`{start};{end}`
    pub fn sign_time_str(&self) -> String {
        format!("{};{}", self.sign_start_time, self.sign_end_time)
    }

    /// 获取密钥时间字符串：`{start};{end}`
    pub fn key_time_str(&self) -> String {
        format!("{};{}", self.key_start_time, self.key_end_time)
    }
}

impl Default for AuthTime {
    fn default() -> Self {
        Self::builder().build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// builder 全部走默认值时，start/end 应基于同一时间基准，保持一致。
    #[test]
    fn test_builder_defaults_share_single_now() {
        let t = AuthTime::builder().build();
        // 两个 start 相等、两个 end 相等，且 end = start + 过期时长
        assert_eq!(t.sign_start_time, t.key_start_time);
        assert_eq!(t.sign_end_time, t.key_end_time);
        assert_eq!(t.sign_end_time, t.sign_start_time + DEFAULT_AUTH_EXPIRE);
    }

    /// 显式设置 sign_start_time 后，其余默认字段应基于该值派生。
    #[test]
    fn test_builder_defaults_derive_from_explicit_start() {
        let t = AuthTime::builder().sign_start_time(1000).build();
        assert_eq!(t.key_start_time, 1000);
        assert_eq!(t.sign_end_time, 1000 + DEFAULT_AUTH_EXPIRE);
        assert_eq!(t.key_end_time, 1000 + DEFAULT_AUTH_EXPIRE);
    }

    #[test]
    fn test_default() {
        let t = AuthTime::default();
        assert_eq!(t.sign_start_time, t.key_start_time);
        assert_eq!(t.sign_end_time, t.key_end_time);
        assert_eq!(t.sign_end_time, t.sign_start_time + DEFAULT_AUTH_EXPIRE);
    }

    #[test]
    fn test_sign_time_str() {
        let t = AuthTime::builder()
            .sign_start_time(1)
            .sign_end_time(3601)
            .build();
        assert_eq!(t.sign_time_str(), "1;3601");
    }

    #[test]
    fn test_key_time_str() {
        let t = AuthTime::builder()
            .key_start_time(1)
            .key_end_time(3601)
            .build();
        assert_eq!(t.key_time_str(), "1;3601");
    }

    #[test]
    fn test_new_with_duration() {
        let t = AuthTime::new(Duration::from_secs(10));
        assert_eq!(t.sign_end_time - t.sign_start_time, 10);
        assert_eq!(t.key_end_time - t.key_start_time, 10);
    }
}
