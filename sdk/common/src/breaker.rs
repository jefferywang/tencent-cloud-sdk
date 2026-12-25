//! 地域熔断器。
//!
//! 仅在 [`crate::ClientProfile`] 的 `disable_region_breaker = false` 时由
//! [`crate::SdkClient`] 创建。熔断器跟踪的是**当前地域是否可达**，而不是单次调用的业务成败。
//!
//! 状态机：
//!
//! - **Closed**：请求走原地域。60 秒窗口到期后清空计数并进入下一代。
//!   打开条件满足其一即可：连续失败 5 次；或窗口内失败不少于 5 次且失败率不低于 75%。
//! - **Open**：后续请求改写到备用地域。保持 60 秒后进入 HalfOpen。
//! - **HalfOpen**：同时只放行 1 个主地域探测请求，其余继续走备用地域。
//!   探测连续成功 5 次回到 Closed；任意一次探测失败立刻回到 Open。
//!   备用地域上的请求结果不计入探测。
//!
//! `generation` 用来丢弃跨代结果：请求开始时记下代数，结束时若熔断器已进入下一代，
//! 该次结果不再计入当前计数器。

use std::time::{Duration, Instant};

/// 打开熔断所需的最少失败次数。
const DEFAULT_MAX_FAIL_NUM: u32 = 5;
/// 打开熔断所需的失败率阈值（百分比）。
const DEFAULT_MAX_FAIL_PERCENTAGE: u32 = 75;
/// Closed 状态下计数窗口长度，到期后清空计数并进入下一代。
const DEFAULT_WINDOW: Duration = Duration::from_secs(60);
/// Open 状态保持时长，到期后转为 HalfOpen 开始探测。
const DEFAULT_OPEN_TIMEOUT: Duration = Duration::from_secs(60);
/// HalfOpen 下连续成功多少次后关闭熔断。
const DEFAULT_HALF_OPEN_SUCCESSES: u32 = 5;
/// HalfOpen 下同时打到主地域的探测请求上限。
const DEFAULT_HALF_OPEN_MAX_PROBES: u32 = 1;

/// 熔断器状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BreakerState {
    /// 正常放行，统计当前窗口内的成功与失败。
    Closed,
    /// 熔断打开，请求改写到备用地域。
    Open,
    /// 探测恢复：成功累计到阈值后关闭，失败则重新打开。
    HalfOpen,
}

/// 一次请求在熔断器上的通行凭证。
///
/// [`RegionBreaker::before_request`] 发出，[`RegionBreaker::after_request`] 或
/// [`RegionBreaker::abandon_request`] 交回。
#[derive(Debug, Clone, Copy)]
pub(crate) struct BreakerTicket {
    /// 发出凭证时的代数。
    generation: u64,
    /// 为 `true` 时调用方应把请求改写到备用地域。
    use_backup: bool,
    /// 为 `true` 时本次是 HalfOpen 主地域探测，结束时要归还名额。
    is_probe: bool,
}

impl BreakerTicket {
    /// 是否应把本次请求改写到备用地域。
    pub(crate) fn use_backup(self) -> bool {
        self.use_backup
    }
}

/// 当前这一代的请求计数。
///
/// 本结构自身不做同步，由外层 [`RegionBreaker`] 的调用方（`SdkClient` 上的 `Mutex`）保证互斥。
#[derive(Debug, Clone)]
struct Counter {
    /// 当前代失败次数。
    failures: u32,
    /// 当前代请求总数。
    all: u32,
    /// 当前连续成功次数；失败时清零。
    consecutive_successes: u32,
    /// 当前连续失败次数；成功时清零。
    consecutive_failures: u32,
}

impl Counter {
    fn new() -> Self {
        Self {
            failures: 0,
            all: 0,
            consecutive_successes: 0,
            consecutive_failures: 0,
        }
    }

    /// 记录一次成功：总数加一，连续成功加一，连续失败清零。
    fn on_success(&mut self) {
        self.all += 1;
        self.consecutive_successes += 1;
        self.consecutive_failures = 0;
    }

    /// 记录一次失败：总数与失败数加一，连续失败加一，连续成功清零。
    fn on_failure(&mut self) {
        self.all += 1;
        self.failures += 1;
        self.consecutive_successes = 0;
        self.consecutive_failures += 1;
    }

    /// 清空当前代计数，进入下一代时调用。
    fn clear(&mut self) {
        *self = Self::new();
    }
}

/// 地域熔断器。
///
/// 克隆 [`crate::SdkClient`] 时共享同一份熔断状态。
#[derive(Debug, Clone)]
pub(crate) struct RegionBreaker {
    /// 当前状态。
    state: BreakerState,
    /// 状态到期时间。
    ///
    /// Closed 为窗口结束时刻，Open 为转为 HalfOpen 的时刻，HalfOpen 为 `None`。
    expiry: Option<Instant>,
    /// 当前代数。状态切换或 Closed 窗口到期时递增，用于丢弃跨代结果。
    generation: u64,
    /// 当前代计数。
    counter: Counter,
    /// HalfOpen 下尚未结束的主地域探测数。
    half_open_inflight: u32,
}

impl Default for RegionBreaker {
    fn default() -> Self {
        Self {
            state: BreakerState::Closed,
            expiry: Some(Instant::now() + DEFAULT_WINDOW),
            generation: 0,
            counter: Counter::new(),
            half_open_inflight: 0,
        }
    }
}

impl RegionBreaker {
    /// 按当前时间刷新状态。
    ///
    /// Closed 且窗口到期时进入下一代并保持 Closed；Open 且超时到期时转为 HalfOpen。
    fn refresh(&mut self, now: Instant) {
        match self.state {
            BreakerState::Closed => {
                if self.expiry.is_some_and(|expiry| expiry <= now) {
                    self.start_new_generation(now);
                }
            }
            BreakerState::Open => {
                if self.expiry.is_some_and(|expiry| expiry <= now) {
                    self.set_state(BreakerState::HalfOpen, now);
                }
            }
            BreakerState::HalfOpen => {}
        }
    }

    /// 切换到 `new_state` 并开启下一代。目标状态与当前相同时不做任何事。
    fn set_state(&mut self, new_state: BreakerState, now: Instant) {
        if self.state == new_state {
            return;
        }
        self.state = new_state;
        self.start_new_generation(now);
    }

    /// 代数加一、清空计数，并按当前状态重置到期时间。
    fn start_new_generation(&mut self, now: Instant) {
        self.generation += 1;
        self.counter.clear();
        self.half_open_inflight = 0;
        self.expiry = match self.state {
            BreakerState::Closed => Some(now + DEFAULT_WINDOW),
            BreakerState::Open => Some(now + DEFAULT_OPEN_TIMEOUT),
            BreakerState::HalfOpen => None,
        };
    }

    /// 请求开始前调用。
    ///
    /// HalfOpen 下若探测名额已满，返回的凭证会要求走备用地域。
    pub(crate) fn before_request(&mut self) -> BreakerTicket {
        let now = Instant::now();
        self.refresh(now);
        match self.state {
            BreakerState::Closed => BreakerTicket {
                generation: self.generation,
                use_backup: false,
                is_probe: false,
            },
            BreakerState::Open => BreakerTicket {
                generation: self.generation,
                use_backup: true,
                is_probe: false,
            },
            BreakerState::HalfOpen => {
                if self.half_open_inflight < DEFAULT_HALF_OPEN_MAX_PROBES {
                    self.half_open_inflight += 1;
                    BreakerTicket {
                        generation: self.generation,
                        use_backup: false,
                        is_probe: true,
                    }
                } else {
                    BreakerTicket {
                        generation: self.generation,
                        use_backup: true,
                        is_probe: false,
                    }
                }
            }
        }
    }

    /// 请求结束后调用。
    ///
    /// `success` 表示地域是否可达，由 [`is_breaker_success`] 判定，与业务是否成功无关。
    /// HalfOpen 下只有主地域探测结果会改变状态；备用地域请求只归还流量、不记账。
    pub(crate) fn after_request(&mut self, ticket: BreakerTicket, success: bool) {
        let now = Instant::now();
        self.refresh(now);
        self.release_probe(ticket);
        if self.generation != ticket.generation {
            return;
        }
        if self.state == BreakerState::HalfOpen && !ticket.is_probe {
            return;
        }
        if success {
            self.on_success(now);
        } else {
            self.on_failure(now);
        }
    }

    /// 请求在发出前失败时调用，只归还 HalfOpen 探测名额，不把本地错误记成地域故障。
    pub(crate) fn abandon_request(&mut self, ticket: BreakerTicket) {
        self.release_probe(ticket);
    }

    fn release_probe(&mut self, ticket: BreakerTicket) {
        if ticket.is_probe && self.generation == ticket.generation {
            self.half_open_inflight = self.half_open_inflight.saturating_sub(1);
        }
    }

    /// 按当前状态处理一次成功。
    ///
    /// Closed 只累加计数；HalfOpen 在成功次数达到 [`DEFAULT_HALF_OPEN_SUCCESSES`] 后关闭熔断。
    fn on_success(&mut self, now: Instant) {
        match self.state {
            BreakerState::Closed => self.counter.on_success(),
            BreakerState::HalfOpen => {
                self.counter.on_success();
                if self.counter.all - self.counter.failures >= DEFAULT_HALF_OPEN_SUCCESSES {
                    self.set_state(BreakerState::Closed, now);
                }
            }
            BreakerState::Open => {}
        }
    }

    /// Closed 状态下是否达到打开条件。
    ///
    /// 满足其一即可：连续失败不少于 5 次；或失败不少于 5 次且失败率不低于 75%。
    fn ready_to_open(&self) -> bool {
        if self.counter.all == 0 {
            return false;
        }
        let fail_pct = self.counter.failures * 100 / self.counter.all;
        (self.counter.failures >= DEFAULT_MAX_FAIL_NUM && fail_pct >= DEFAULT_MAX_FAIL_PERCENTAGE)
            || self.counter.consecutive_failures >= DEFAULT_MAX_FAIL_NUM
    }

    /// 按当前状态处理一次失败。
    ///
    /// Closed 在达到打开条件后进入 Open；HalfOpen 任意一次失败立刻回到 Open。
    fn on_failure(&mut self, now: Instant) {
        match self.state {
            BreakerState::Closed => {
                self.counter.on_failure();
                if self.ready_to_open() {
                    self.set_state(BreakerState::Open, now);
                }
            }
            BreakerState::HalfOpen => self.set_state(BreakerState::Open, now),
            BreakerState::Open => {}
        }
    }
}

/// 熔断打开后使用的备用域名。
///
/// - 未配置 `backup_endpoint` 时：`{service}.ap-guangzhou.tencentcloudapi.com`
/// - 配置为地域后缀（如 `ap-beijing.tencentcloudapi.com`）时：`{service}.{backup}`
/// - 其它完整 host（含 mock 地址）原样使用
pub(crate) fn breaker_backup_endpoint(service: &str, backup_endpoint: Option<&str>) -> String {
    match backup_endpoint {
        Some(backup) if backup.starts_with("ap-") && backup.ends_with(".tencentcloudapi.com") => {
            format!("{service}.{backup}")
        }
        Some(backup) => backup.to_string(),
        None => format!("{service}.ap-guangzhou.tencentcloudapi.com"),
    }
}

/// 判定这次调用对熔断器来说是否算“地域可达”。
///
/// - `None`：请求往返并解析成功，地域健康。
/// - 带非空 `request_id` 且 `code != "InternalError"`：地域已返回结构化错误
///   （例如 `AuthFailure`）。业务调用失败，但地域本身可用。
/// - 其余情况（传输失败、没有 `RequestId`、或 `InternalError`）：视为地域不可达。
pub(crate) fn is_breaker_success(api_error: Option<(&str, &str)>) -> bool {
    match api_error {
        None => true,
        Some((code, request_id)) => !request_id.is_empty() && code != "InternalError",
    }
}

#[cfg(test)]
impl RegionBreaker {
    fn open_after_failures(&mut self) {
        for _ in 0..DEFAULT_MAX_FAIL_NUM {
            let ticket = self.before_request();
            assert!(!ticket.use_backup());
            self.after_request(ticket, false);
        }
        let ticket = self.before_request();
        assert!(ticket.use_backup());
        self.abandon_request(ticket);
    }

    fn enter_half_open(&mut self) {
        self.open_after_failures();
        self.expiry = Some(Instant::now() - Duration::from_secs(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 连续 5 次失败后熔断打开。
    #[test]
    fn opens_after_five_consecutive_failures() {
        let mut breaker = RegionBreaker::default();
        breaker.open_after_failures();
        let ticket = breaker.before_request();
        assert!(ticket.use_backup());
    }

    /// HalfOpen 同时只放行一个主地域探测，其余请求继续走备用地域。
    #[test]
    fn half_open_allows_only_one_primary_probe() {
        let mut breaker = RegionBreaker::default();
        breaker.enter_half_open();

        let probe = breaker.before_request();
        assert!(!probe.use_backup());
        assert!(probe.is_probe);

        let overflow = breaker.before_request();
        assert!(overflow.use_backup());
        assert!(!overflow.is_probe);

        breaker.after_request(overflow, true);
        let still_overflow = breaker.before_request();
        assert!(still_overflow.use_backup());

        breaker.after_request(probe, true);
        let next_probe = breaker.before_request();
        assert!(!next_probe.use_backup());
        assert!(next_probe.is_probe);
    }

    /// 备用地域上的成功不能让 HalfOpen 提前关闭。
    #[test]
    fn half_open_backup_success_does_not_close() {
        let mut breaker = RegionBreaker::default();
        breaker.enter_half_open();

        let probe = breaker.before_request();
        assert!(probe.is_probe);
        for _ in 0..DEFAULT_HALF_OPEN_SUCCESSES {
            let overflow = breaker.before_request();
            assert!(overflow.use_backup());
            breaker.after_request(overflow, true);
        }

        breaker.after_request(probe, true);
        let next = breaker.before_request();
        assert!(
            next.is_probe,
            "backup successes should leave the breaker in HalfOpen"
        );
    }

    /// 连续 5 次探测成功后关闭熔断，后续请求回到主地域。
    #[test]
    fn half_open_closes_after_probe_successes() {
        let mut breaker = RegionBreaker::default();
        breaker.enter_half_open();

        for _ in 0..DEFAULT_HALF_OPEN_SUCCESSES {
            let probe = breaker.before_request();
            assert!(probe.is_probe);
            breaker.after_request(probe, true);
        }

        let ticket = breaker.before_request();
        assert!(!ticket.use_backup());
        assert!(!ticket.is_probe);
    }

    /// HalfOpen 探测失败后立刻重新打开，后续请求回到备用地域。
    #[test]
    fn half_open_probe_failure_reopens() {
        let mut breaker = RegionBreaker::default();
        breaker.enter_half_open();

        let probe = breaker.before_request();
        assert!(probe.is_probe);
        breaker.after_request(probe, false);

        let ticket = breaker.before_request();
        assert!(ticket.use_backup());
        assert!(!ticket.is_probe);
    }

    /// 探测请求在发出前放弃时归还名额，后续请求可以继续探测。
    #[test]
    fn abandon_probe_releases_slot() {
        let mut breaker = RegionBreaker::default();
        breaker.enter_half_open();

        let probe = breaker.before_request();
        assert!(probe.is_probe);
        breaker.abandon_request(probe);

        let next = breaker.before_request();
        assert!(next.is_probe);
        assert!(!next.use_backup());
    }

    /// 备用域名：默认广州、地域后缀拼接、完整 host 原样返回。
    #[test]
    fn backup_endpoint_rules() {
        assert_eq!(
            breaker_backup_endpoint("cvm", None),
            "cvm.ap-guangzhou.tencentcloudapi.com"
        );
        assert_eq!(
            breaker_backup_endpoint("cvm", Some("ap-beijing.tencentcloudapi.com")),
            "cvm.ap-beijing.tencentcloudapi.com"
        );
        assert_eq!(
            breaker_backup_endpoint("cvm", Some("127.0.0.1:9")),
            "127.0.0.1:9"
        );
    }

    /// 业务错误但地域可达记成功；`InternalError` 或缺少 `RequestId` 记失败。
    #[test]
    fn breaker_success_rules() {
        assert!(is_breaker_success(None));
        assert!(is_breaker_success(Some((
            "AuthFailure.SignatureFailure",
            "rid"
        ))));
        assert!(!is_breaker_success(Some(("InternalError", "rid"))));
        assert!(!is_breaker_success(Some(("InternalError", ""))));
    }
}
