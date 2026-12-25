use std::{
    fmt,
    sync::{Arc, RwLock, Weak},
};

use bon::Builder;
use getset::Getters;
use secrecy::{ExposeSecret, SecretString};

/// 可在多个客户端之间共享并热更新的凭证句柄。
///
/// 客户端内部只保存这一份共享槽。之后无论通过哪个持有者调用 `set_credential`，
/// 所有共享该句柄的客户端都会在**下一次签名**时使用新凭证。已经发出的请求继续使用签名当时的快照。
///
/// # 什么时候需要它
///
/// - 临时密钥到期前刷新：STS 返回的临时凭证可转成 [`Credential`] 后写回。
/// - 多个产品客户端共用一套密钥：CVM、SMS、COS 等注入同一个 handle。
/// - 后台任务定期轮换密钥，而不重建客户端。
///
/// 只创建一个客户端、且密钥长期不变时，直接 `Client::new(credential, ...)` 即可，不必手动操作 handle。
///
/// # 如何共享
///
/// 1. 用 [`Credential`] 创建第一个客户端。
/// 2. 调用 `credential_handle()` 取出句柄。
/// 3. 其他客户端通过 builder 的 `credential_handle(...)` 或 `credential(...)` 注入同一句柄。
/// 4. 任意一方 `set_credential` 后，共享方一起生效。
///
/// [`Clone`] 客户端也会共享同一句柄。两次独立的 `Client::new(credential.clone(), ...)`
/// 会各自创建新句柄，彼此不会同步。
///
/// # Examples
///
/// ```
/// use tencent_cloud_common::{Credential, SdkClient};
///
/// # fn demo() -> tencent_cloud_common::SdkResult<()> {
/// let cvm = SdkClient::builder()
///     .credential(Credential::new("AKIDold", "old-key"))
///     .endpoint("cvm.tencentcloudapi.com")
///     .client_name("SDK_RUST_DOC")
///     .build()?;
///
/// // 取出共享句柄，交给另一个客户端
/// let handle = cvm.credential_handle().expect("signed client has a handle");
/// let sms = SdkClient::builder()
///     .credential_handle(handle)
///     .endpoint("sms.tencentcloudapi.com")
///     .client_name("SDK_RUST_DOC")
///     .build()?;
///
/// // 刷新临时密钥：两个客户端的后续请求都会使用新凭证
/// let refreshed = Credential::builder()
///     .secret_id("AKIDtmp")
///     .secret_key("tmp-key")
///     .token("tmp-token")
///     .build();
/// cvm.set_credential(refreshed)?;
/// // `sms` 共享同一 handle，后续请求也会使用新凭证
/// # let _ = sms;
/// # Ok(())
/// # }
/// ```
///
/// 句柄本身不暴露内部锁。读取当前凭证用 [`CredentialHandle::snapshot`]，
/// 热更新用 [`CredentialHandle::replace`]，或直接调用客户端的 `set_credential`。
///
/// 带过期时间的临时凭证在到期后，签名路径会返回 [`crate::SdkError::CredentialExpired`]。
/// 刷新失败原因可通过 [`CredentialHandle::last_refresh_error`] 查看。
#[derive(Clone)]
pub struct CredentialHandle {
    inner: Arc<RwLock<CredentialSlot>>,
}

#[derive(Clone)]
struct CredentialSlot {
    credential: Credential,
    expired_time: Option<i64>,
    last_refresh_error: Option<String>,
    last_refresh_at: Option<i64>,
}

impl CredentialHandle {
    /// 用一份凭证创建独立共享槽。
    pub fn new(credential: Credential) -> Self {
        Self {
            inner: Arc::new(RwLock::new(CredentialSlot {
                credential,
                expired_time: None,
                last_refresh_error: None,
                last_refresh_at: None,
            })),
        }
    }

    /// 读取当前凭证快照。
    ///
    /// 返回克隆后的 [`Credential`]。签名路径也使用快照，因此热更新不会让
    /// 进行中的请求混用新旧密钥。本方法不检查过期时间。
    pub fn snapshot(&self) -> Credential {
        self.read_slot().credential
    }

    /// 读取可用于签名的凭证快照。
    ///
    /// 若句柄记录了过期时间且当前时间已到期，返回 [`crate::SdkError::CredentialExpired`]。
    pub fn valid_snapshot(&self) -> crate::SdkResult<Credential> {
        let slot = self.read_slot();
        if let Some(expired_time) = slot.expired_time
            && crate::refresh::unix_now() >= expired_time
        {
            return Err(crate::SdkError::CredentialExpired {
                expired_time,
                last_refresh_error: slot.last_refresh_error,
            });
        }
        Ok(slot.credential)
    }

    /// 写入新凭证。共享该句柄的客户端会在下一次签名时使用新凭证。
    ///
    /// 手动写入会清除过期时间和最近一次刷新错误，避免沿用上一份临时密钥的到期点。
    pub fn replace(&self, credential: Credential) {
        let mut guard = self.write_slot();
        guard.credential = credential;
        guard.expired_time = None;
        guard.last_refresh_error = None;
    }

    /// 临时凭证过期时间（Unix 秒）。长期密钥或未记录到期点时为 `None`。
    pub fn expired_time(&self) -> Option<i64> {
        self.read_slot().expired_time
    }

    /// 最近一次自动刷新失败原因。刷新成功或手动 [`replace`](Self::replace) 后清空。
    pub fn last_refresh_error(&self) -> Option<String> {
        self.read_slot().last_refresh_error
    }

    /// 最近一次自动刷新尝试时间（Unix 秒）。
    pub fn last_refresh_at(&self) -> Option<i64> {
        self.read_slot().last_refresh_at
    }

    /// 两个句柄是否指向同一共享槽。
    pub fn is_same_slot(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    /// 写入带过期时间的临时凭证。
    ///
    /// 到期后 [`valid_snapshot`](Self::valid_snapshot) 以及客户端签名会返回
    /// [`crate::SdkError::CredentialExpired`]。自动刷新成功时也会走这条路径。
    pub fn replace_expiring(&self, credential: Credential, expired_time: i64) {
        let mut guard = self.write_slot();
        guard.credential = credential;
        guard.expired_time = Some(expired_time);
        guard.last_refresh_error = None;
        guard.last_refresh_at = Some(crate::refresh::unix_now());
    }

    pub(crate) fn set_expired_time(&self, expired_time: i64) {
        self.write_slot().expired_time = Some(expired_time);
    }

    pub(crate) fn record_refresh_error(&self, error: String) {
        let mut guard = self.write_slot();
        guard.last_refresh_error = Some(error);
        guard.last_refresh_at = Some(crate::refresh::unix_now());
    }

    pub(crate) fn downgrade(&self) -> WeakCredentialHandle {
        WeakCredentialHandle {
            inner: Arc::downgrade(&self.inner),
        }
    }

    fn read_slot(&self) -> CredentialSlot {
        self.inner
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    fn write_slot(&self) -> std::sync::RwLockWriteGuard<'_, CredentialSlot> {
        self.inner
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl fmt::Debug for CredentialHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let slot = self.read_slot();
        f.debug_struct("CredentialHandle")
            .field("credential", &slot.credential)
            .field("expired_time", &slot.expired_time)
            .field("last_refresh_error", &slot.last_refresh_error)
            .field("last_refresh_at", &slot.last_refresh_at)
            .finish()
    }
}

/// [`CredentialHandle`] 的弱引用，供后台刷新任务在句柄全部释放后退出。
#[derive(Clone)]
pub(crate) struct WeakCredentialHandle {
    inner: Weak<RwLock<CredentialSlot>>,
}

impl WeakCredentialHandle {
    pub(crate) fn upgrade(&self) -> Option<CredentialHandle> {
        self.inner.upgrade().map(|inner| CredentialHandle { inner })
    }
}

/// 腾讯云 API 请求凭证。
///
/// 包含永久密钥，或带 `token` 的临时密钥。把它交给客户端后，内部会保存为
/// [`CredentialHandle`]。之后若要轮换密钥，调用客户端的 `set_credential`；
/// 需要多个客户端一起刷新时，先共享同一个 handle。
///
/// `secret_key` / `token` 使用 [`secrecy::SecretString`] 存放，读取明文请走
/// [`Credential::secret_key`] / [`Credential::token`]。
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
    /// 用永久密钥构造凭证。临时密钥请再用 builder 设置 `token`。
    pub fn new(secret_id: impl Into<String>, secret_key: impl Into<String>) -> Self {
        Self::builder()
            .secret_id(secret_id)
            .secret_key(secret_key.into())
            .build()
    }

    /// 从环境变量读取凭证。
    ///
    /// 读取 `TENCENTCLOUD_SECRET_ID`、`TENCENTCLOUD_SECRET_KEY`，以及可选的
    /// `TENCENTCLOUD_TOKEN`（未设置时再尝试 `TENCENTCLOUD_SESSION_TOKEN`）。
    ///
    /// 环境变量里的临时密钥没有过期时间，SDK 不会自动刷新。token 轮换后需要重新
    /// 调用本方法，或通过 [`CredentialHandle::replace`] / 客户端 `set_credential` 写入新密钥。
    ///
    /// 需要配置文件、CVM 角色或 TKE OIDC 时，使用 [`crate::load_default_credentials`]。
    ///
    /// ```no_run
    /// use tencent_cloud_common::Credential;
    ///
    /// let credential = Credential::from_env()?;
    /// # Ok::<(), tencent_cloud_common::SdkError>(())
    /// ```
    pub fn from_env() -> crate::SdkResult<Self> {
        crate::provider::credential_from_env()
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
    ///
    /// 适合先创建 handle，再分别注入多个客户端：
    ///
    /// ```
    /// use tencent_cloud_common::Credential;
    ///
    /// let handle = Credential::new("AKIDxxx", "xxx").into_handle();
    /// let shared = handle.clone();
    /// # let _ = shared;
    /// ```
    pub fn into_handle(self) -> CredentialHandle {
        CredentialHandle::new(self)
    }
}

/// 可转换为 [`CredentialHandle`] 的凭证输入。
///
/// 客户端 builder 的 `credential(...)` 接受本 trait 的实现：
///
/// - [`Credential`]：创建一份新的独立句柄
/// - [`CredentialHandle`] 或其引用：共享已有槽位，后续热更新会同步
///
/// 共享场景也可以调用 builder 的 `credential_handle(...)`，语义相同。
pub trait IntoCredentialHandle {
    /// 转换为共享凭证句柄。
    fn into_credential_handle(self) -> CredentialHandle;
}

impl IntoCredentialHandle for Credential {
    fn into_credential_handle(self) -> CredentialHandle {
        self.into_handle()
    }
}

impl IntoCredentialHandle for CredentialHandle {
    fn into_credential_handle(self) -> CredentialHandle {
        self
    }
}

impl IntoCredentialHandle for &CredentialHandle {
    fn into_credential_handle(self) -> CredentialHandle {
        self.clone()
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

    #[test]
    fn credential_converts_into_new_handle() {
        let handle = Credential::new("id", "key").into_credential_handle();
        assert_eq!(handle.snapshot().secret_id(), "id");
    }

    #[test]
    fn handle_reference_shares_slot() {
        let handle = Credential::new("id", "key").into_handle();
        let shared = (&handle).into_credential_handle();
        assert!(handle.is_same_slot(&shared));
    }

    #[test]
    fn replace_updates_shared_snapshot() {
        let handle = Credential::new("id-1", "key-1").into_handle();
        let shared = handle.clone();
        handle.replace(Credential::new("id-2", "key-2"));
        assert_eq!(shared.snapshot().secret_id(), "id-2");
        assert_eq!(shared.snapshot().secret_key(), "key-2");
    }

    #[test]
    fn expired_handle_rejects_valid_snapshot() {
        let handle = Credential::new("id", "key").into_handle();
        handle.replace_expiring(Credential::new("id", "key"), 1);
        handle.record_refresh_error("metadata timeout".into());
        let err = handle
            .valid_snapshot()
            .expect_err("expired credential should fail");
        match err {
            crate::SdkError::CredentialExpired {
                expired_time,
                last_refresh_error,
            } => {
                assert_eq!(expired_time, 1);
                assert_eq!(last_refresh_error.as_deref(), Some("metadata timeout"));
            }
            other => panic!("expected CredentialExpired, got {other:?}"),
        }
        assert_eq!(handle.snapshot().secret_id(), "id");
    }

    #[test]
    fn replace_clears_expiry_and_refresh_error() {
        let handle = Credential::new("id", "key").into_handle();
        handle.replace_expiring(Credential::new("id", "key"), 1);
        handle.record_refresh_error("refresh failed".into());
        handle.replace(Credential::new("id-2", "key-2"));
        assert!(handle.expired_time().is_none());
        assert!(handle.last_refresh_error().is_none());
        assert_eq!(handle.valid_snapshot().unwrap().secret_id(), "id-2");
    }
}
