use std::time::Duration;

/// 重试时间间隔函数(The Retry Duration Function)
pub type BackoffFn = fn(u32) -> Duration;

/// 使用固定的重试时间间隔(Use a constant duration)
pub fn constant_backoff(duration: Duration) -> impl Fn(u32) -> Duration {
    move |_: u32| duration
}

/// 指数重试策略，重试时间间隔分别为 1s, 2s, 4s (Use an exponential backoff, 1s, 2s, 4s)
pub fn exponential_backoff(index: u32) -> Duration {
    let base = Duration::from_secs(1);
    base * 2_u32.pow(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constant_backoff() {
        let duration = constant_backoff(Duration::from_secs(1));
        assert_eq!(duration(0), Duration::from_secs(1));
        assert_eq!(duration(1), Duration::from_secs(1));
        assert_eq!(duration(2), Duration::from_secs(1));
    }

    #[test]
    fn test_exponential_backoff() {
        let duration = exponential_backoff(0);
        assert_eq!(duration, Duration::from_secs(1));
        let duration = exponential_backoff(1);
        assert_eq!(duration, Duration::from_secs(2));
        let duration = exponential_backoff(2);
        assert_eq!(duration, Duration::from_secs(4));
    }
}
