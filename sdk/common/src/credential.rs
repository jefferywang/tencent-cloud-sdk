use std::sync::{Arc, RwLock};

use bon::Builder;
use getset::Getters;
use secrecy::{ExposeSecret, SecretString};

/// 可在多个客户端之间共享并热更新的凭证句柄。
///
/// 通过任一持有者写入新 [`Credential`] 后，共享同一句柄的所有客户端都会立即生效。
pub type CredentialHandle = Arc<RwLock<Credential>>;

/// 腾讯云 API 请求凭证
#[derive(Debug, Clone, Builder, Getters)]
pub struct Credential {
    /// 腾讯云 Secret ID（公开标识，非敏感）
    #[builder(into)]
    #[getset(get = "pub")]
    secret_id: String,

    /// 腾讯云 Secret Key（敏感，受 SecretString 保护）
    #[builder(into)]
    secret_key: SecretString,

    /// 临时凭证 Token（敏感，受 SecretString 保护）
    #[builder(into)]
    token: Option<SecretString>,
}

impl Credential {
    pub fn new(secret_id: impl Into<String>, secret_key: impl Into<String>) -> Self {
        Self::builder()
            .secret_id(secret_id)
            .secret_key(secret_key.into())
            .build()
    }

    /// 暴露 SecretKey 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn secret_key(&self) -> &str {
        self.secret_key.expose_secret()
    }

    /// 暴露 Token 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn token(&self) -> Option<&str> {
        self.token.as_ref().map(ExposeSecret::expose_secret)
    }

    /// 包装为可跨客户端共享热更新的 [`CredentialHandle`]。
    pub fn into_handle(self) -> CredentialHandle {
        Arc::new(RwLock::new(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_none_token_credential() {
        let secret_id = "SECRET ID";
        let secret_key = "SECRET KEY";
        let credential = Credential::builder()
            .secret_id(secret_id)
            .secret_key(secret_key)
            .build();
        assert_eq!(credential.secret_id(), secret_id);
        assert_eq!(credential.secret_key(), secret_key);
        assert!(credential.token().is_none());
    }

    #[test]
    fn test_with_token_credential() {
        let secret_id = "SECRET ID";
        let secret_key = "SECRET KEY";
        let token = "TOKEN";
        let credential = Credential::builder()
            .secret_id(secret_id)
            .secret_key(secret_key)
            .token(token)
            .build();
        assert_eq!(credential.secret_id(), secret_id);
        assert_eq!(credential.secret_key(), secret_key);
        assert_eq!(credential.token(), Some(token));
    }

    /// 验证 Debug 不会打印明文，避免日志泄漏。
    #[test]
    fn test_debug_does_not_leak_secret() {
        let credential = Credential::builder()
            .secret_id("PUBLIC_ID")
            .secret_key("VERY_SENSITIVE_KEY")
            .token("VERY_SENSITIVE_TOKEN")
            .build();
        let debug_repr = format!("{credential:?}");
        assert!(!debug_repr.contains("VERY_SENSITIVE_KEY"));
        assert!(!debug_repr.contains("VERY_SENSITIVE_TOKEN"));
        // secret_id 是非敏感的，可以出现
        assert!(debug_repr.contains("PUBLIC_ID"));
    }
}
