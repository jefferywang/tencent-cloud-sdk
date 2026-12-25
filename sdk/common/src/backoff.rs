use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::{BuildHasher, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// 指数退避最大等待上限
pub const MAX_EXPONENTIAL_BACKOFF: Duration = Duration::from_secs(60);

/// 重试时间间隔策略函数（支持普通函数指针与捕获状态的闭包，可 [`Clone`] / [`Debug`]）
#[derive(Clone)]
pub struct BackoffFn(Arc<dyn Fn(u32) -> Duration + Send + Sync>);

impl BackoffFn {
    /// 从任意函数或闭包构造退避策略
    pub fn new<F>(f: F) -> Self
    where
        F: Fn(u32) -> Duration + Send + Sync + 'static,
    {
        Self(Arc::new(f))
    }

    /// 计算第 `attempt` 次重试（从 0 开始）的等待时间
    pub fn delay(&self, attempt: u32) -> Duration {
        (self.0)(attempt)
    }
}

impl fmt::Debug for BackoffFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BackoffFn(..)")
    }
}

impl<F> From<F> for BackoffFn
where
    F: Fn(u32) -> Duration + Send + Sync + 'static,
{
    fn from(f: F) -> Self {
        Self::new(f)
    }
}

/// 使用固定的重试时间间隔(Use a constant duration)
pub fn constant_backoff(duration: Duration) -> BackoffFn {
    BackoffFn::new(move |_: u32| duration)
}

/// 指数重试策略：基础间隔 `min(1s * 2^index, MAX_EXPONENTIAL_BACKOFF)`，
/// 防溢出并施加 Equal Jitter（`[base / 2, base]`）。
pub fn exponential_backoff(index: u32) -> Duration {
    let shift = index.min(31);
    let factor = 1u32.checked_shl(shift).unwrap_or(u32::MAX);
    let capped = Duration::from_secs(1)
        .saturating_mul(factor)
        .min(MAX_EXPONENTIAL_BACKOFF);
    let half = capped / 2;
    let span_nanos = (capped - half).as_nanos() as u64;
    if span_nanos == 0 {
        return capped;
    }
    let rand_u64 = RandomState::new().build_hasher().finish();
    half + Duration::from_nanos(rand_u64 % (span_nanos + 1))
}

/// 默认指数退避 [`BackoffFn`]
pub fn default_exponential_backoff() -> BackoffFn {
    BackoffFn::new(exponential_backoff)
}

/// 解析 `Retry-After`（十进制秒），并限制不超过 [`MAX_EXPONENTIAL_BACKOFF`]。
pub(crate) fn parse_retry_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    let raw = headers
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim();
    let secs = raw.parse::<u64>().ok()?;
    Some(Duration::from_secs(secs).min(MAX_EXPONENTIAL_BACKOFF))
}

/// 服务端给出 `Retry-After` 时优先采用，否则使用配置的退避间隔。
pub(crate) fn retry_delay(configured: Duration, retry_after: Option<Duration>) -> Duration {
    retry_after.unwrap_or(configured)
}

/// 按整次调用预算截断重试等待。
///
/// `max_elapsed` 为 `None` 时不限制。预算已耗尽时返回 `None`，调用方应停止重试。
/// 等待时间超过剩余预算时，截成剩余时间。当前正在进行的请求不受该预算打断。
pub(crate) fn cap_retry_delay(
    started: Instant,
    max_elapsed: Option<Duration>,
    delay: Duration,
) -> Option<Duration> {
    let Some(max_elapsed) = max_elapsed else {
        return Some(delay);
    };
    let elapsed = started.elapsed();
    if elapsed >= max_elapsed {
        return None;
    }
    Some(delay.min(max_elapsed - elapsed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cap_retry_delay_unlimited_when_unset() {
        let started = Instant::now();
        assert_eq!(
            cap_retry_delay(started, None, Duration::from_secs(8)),
            Some(Duration::from_secs(8))
        );
    }

    #[test]
    fn cap_retry_delay_stops_when_budget_exhausted() {
        let started = Instant::now() - Duration::from_secs(2);
        assert_eq!(
            cap_retry_delay(
                started,
                Some(Duration::from_secs(1)),
                Duration::from_millis(10)
            ),
            None
        );
    }

    #[test]
    fn cap_retry_delay_truncates_to_remaining_budget() {
        let started = Instant::now();
        let capped = cap_retry_delay(
            started,
            Some(Duration::from_millis(200)),
            Duration::from_secs(8),
        )
        .expect("budget remaining");
        assert!(capped <= Duration::from_millis(200));
    }

    #[test]
    fn test_constant_backoff() {
        let backoff = constant_backoff(Duration::from_secs(1));
        assert_eq!(backoff.delay(0), Duration::from_secs(1));
        assert_eq!(backoff.delay(1), Duration::from_secs(1));
        assert_eq!(backoff.delay(2), Duration::from_secs(1));
    }

    #[test]
    fn test_exponential_backoff() {
        for _ in 0..32 {
            let d0 = exponential_backoff(0);
            assert!(d0 >= Duration::from_millis(500) && d0 <= Duration::from_secs(1));

            let d1 = exponential_backoff(1);
            assert!(d1 >= Duration::from_secs(1) && d1 <= Duration::from_secs(2));

            let d2 = exponential_backoff(2);
            assert!(d2 >= Duration::from_secs(2) && d2 <= Duration::from_secs(4));

            // 极大 index 不会溢出且不超过 MAX_EXPONENTIAL_BACKOFF
            let d_huge = exponential_backoff(100);
            assert!(d_huge >= MAX_EXPONENTIAL_BACKOFF / 2 && d_huge <= MAX_EXPONENTIAL_BACKOFF);
        }
    }

    #[test]
    fn parse_retry_after_seconds_and_cap() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(reqwest::header::RETRY_AFTER, "2".parse().unwrap());
        assert_eq!(parse_retry_after(&headers), Some(Duration::from_secs(2)));

        headers.insert(reqwest::header::RETRY_AFTER, "120".parse().unwrap());
        assert_eq!(parse_retry_after(&headers), Some(MAX_EXPONENTIAL_BACKOFF));

        headers.insert(
            reqwest::header::RETRY_AFTER,
            "Wed, 21 Oct 2015 07:28:00 GMT".parse().unwrap(),
        );
        assert_eq!(parse_retry_after(&headers), None);
    }

    #[test]
    fn retry_delay_prefers_retry_after() {
        assert_eq!(
            retry_delay(Duration::from_secs(8), Some(Duration::ZERO)),
            Duration::ZERO
        );
        assert_eq!(
            retry_delay(Duration::from_secs(8), None),
            Duration::from_secs(8)
        );
    }
}
