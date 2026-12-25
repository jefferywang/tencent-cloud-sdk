//! 临时凭证自动刷新。

use std::{
    future::Future,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::{Credential, CredentialHandle, SdkError, SdkResult};

/// 到期前多少秒开始刷新临时凭证。
pub const REFRESH_AHEAD_SECS: i64 = 300;

/// 刷新失败后的重试间隔。
const REFRESH_RETRY_SECS: u64 = 30;

/// 在 Tokio 运行时中后台刷新共享凭证槽。
///
/// 当所有 [`CredentialHandle`] 引用都被释放后，刷新任务自动结束。
/// 刷新失败时保留当前凭证，把错误记到句柄上，并在 30 秒后重试。
/// 凭证到期后，签名路径会返回 [`SdkError::CredentialExpired`]。
///
/// 当前线程没有 Tokio runtime 时返回 [`SdkError::CredentialLoad`]。
pub fn spawn_auto_refresh<F, Fut>(
    handle: &CredentialHandle,
    expired_time: i64,
    fetcher: F,
) -> SdkResult<()>
where
    F: Fn() -> Fut + Send + 'static,
    Fut: Future<Output = SdkResult<(Credential, i64)>> + Send + 'static,
{
    let runtime = current_runtime("automatic credential refresh")?;
    handle.set_expired_time(expired_time);
    let weak = handle.downgrade();
    runtime.spawn(async move {
        let mut expired_time = expired_time;
        loop {
            let wait = refresh_wait_secs(expired_time, unix_now());
            tokio::time::sleep(Duration::from_secs(wait)).await;
            let Some(handle) = weak.upgrade() else {
                break;
            };
            match fetcher().await {
                Ok((credential, next_expired)) => {
                    handle.replace_expiring(credential, next_expired);
                    expired_time = next_expired;
                }
                Err(err) => {
                    let message = err.to_string();
                    #[cfg(feature = "tracing")]
                    tracing::warn!(error = %message, "temporary credential refresh failed");
                    handle.record_refresh_error(message);
                    tokio::time::sleep(Duration::from_secs(REFRESH_RETRY_SECS)).await;
                }
            }
        }
    });
    Ok(())
}

pub(crate) fn current_runtime(action: &str) -> SdkResult<tokio::runtime::Handle> {
    tokio::runtime::Handle::try_current()
        .map_err(|_| SdkError::CredentialLoad(format!("{action} requires a Tokio runtime")))
}

pub(crate) fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn refresh_wait_secs(expired_time: i64, now: i64) -> u64 {
    let refresh_at = expired_time.saturating_sub(REFRESH_AHEAD_SECS);
    refresh_at.saturating_sub(now).max(5) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_until_refresh_window() {
        assert_eq!(refresh_wait_secs(1_000, 100), 600);
        assert_eq!(refresh_wait_secs(200, 100), 5);
    }

    #[test]
    fn spawn_auto_refresh_requires_runtime() {
        let handle = Credential::new("id", "key").into_handle();
        let err = spawn_auto_refresh(&handle, unix_now() + 3600, || async {
            Ok((Credential::new("id", "key"), unix_now() + 3600))
        })
        .expect_err("missing runtime should fail");
        match err {
            SdkError::CredentialLoad(message) => {
                assert!(message.contains("Tokio runtime"), "{message}");
            }
            other => panic!("expected CredentialLoad, got {other:?}"),
        }
        assert!(handle.expired_time().is_none());
    }

    #[tokio::test]
    async fn refresh_success_updates_handle_and_expiry() {
        let handle = Credential::new("id-old", "key-old").into_handle();
        let next_expired = unix_now() + 3600;
        spawn_auto_refresh(&handle, unix_now() + 1, move || async move {
            Ok((Credential::new("id-new", "key-new"), next_expired))
        })
        .expect("spawn");
        tokio::time::sleep(Duration::from_secs(6)).await;
        assert_eq!(handle.snapshot().secret_id(), "id-new");
        assert_eq!(handle.expired_time(), Some(next_expired));
        assert!(handle.last_refresh_error().is_none());
        assert!(handle.valid_snapshot().is_ok());
    }

    #[tokio::test]
    async fn refresh_failure_records_error_and_keeps_credential() {
        let handle = Credential::new("id-old", "key-old").into_handle();
        spawn_auto_refresh(&handle, unix_now() + 1, || async {
            Err(SdkError::CredentialLoad("metadata timeout".into()))
        })
        .expect("spawn");
        tokio::time::sleep(Duration::from_secs(6)).await;
        assert_eq!(handle.snapshot().secret_id(), "id-old");
        let error = handle
            .last_refresh_error()
            .expect("refresh failure should be recorded");
        assert!(error.contains("metadata timeout"), "{error}");
        assert!(handle.last_refresh_at().is_some());
    }
}
