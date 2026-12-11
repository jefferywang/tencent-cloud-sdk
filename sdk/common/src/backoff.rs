use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::{BuildHasher, Hasher};
use std::sync::Arc;
use std::time::Duration;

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
