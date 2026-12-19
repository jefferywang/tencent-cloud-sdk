//! 临时凭证自动刷新。

use std::{
    future::Future,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::{Credential, CredentialHandle, SdkResult};

/// 到期前多少秒开始刷新临时凭证。
pub const REFRESH_AHEAD_SECS: i64 = 300;

/// 在 Tokio 运行时中后台刷新共享凭证槽。
///
/// 当所有 [`CredentialHandle`] 引用都被释放后，刷新任务自动结束。
/// 刷新失败时保留当前凭证，并在 30 秒后重试。
pub fn spawn_auto_refresh<F, Fut>(handle: &CredentialHandle, expired_time: i64, fetcher: F)
where
    F: Fn() -> Fut + Send + 'static,
    Fut: Future<Output = SdkResult<(Credential, i64)>> + Send + 'static,
{
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    let weak = Arc::downgrade(handle);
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
                    let mut guard = handle
                        .write()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    *guard = credential;
                    expired_time = next_expired;
                }
                Err(_) => {
                    tokio::time::sleep(Duration::from_secs(30)).await;
                }
            }
        }
    });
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
}
