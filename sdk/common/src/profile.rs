use std::time::Duration;

use bon::Builder;
use getset::Getters;

use crate::{BackoffFn, Language, Schema, SignMethod, backoff::default_exponential_backoff};

/// 客户端配置(Client Profile)
#[derive(Debug, Clone, Builder, Getters)]
#[getset(get = "pub")]
pub struct ClientProfile {
    /// 签名方式(Sign Method)
    #[builder(default)]
    sign_method: SignMethod,

    /// 是否开启无负载签名(Unsigned Payload)
    ///
    /// 开启后规范请求串使用 `SHA256("UNSIGNED-PAYLOAD")`，并设置
    /// `X-TC-Content-SHA256: UNSIGNED-PAYLOAD`。请求体仍按原样发送。
    #[builder(default)]
    unsigned_payload: bool,

    /// 语言(Language)
    #[builder(default)]
    language: Language,

    /// 是否禁用地域熔断。默认 `true`。
    ///
    /// 设为 `false` 后，连续地域故障会打开熔断，后续请求改写到备用地域。
    /// 未配置 `backup_endpoint` 时，备用域名为 `{service}.ap-guangzhou.tencentcloudapi.com`。
    #[builder(default = true)]
    disable_region_breaker: bool,

    /// 网络失败与 5xx 的最大重试次数(Network Failure Max Retries)
    ///
    /// 仅作用于 payload 含非空 `ClientToken` 的请求，避免对非幂等 POST 重复提交。
    /// HTTP 429 与业务码 `RequestLimitExceeded*` 走 [`rate_limit_exceeded_max_retries`](Self::rate_limit_exceeded_max_retries)。
    #[builder(default = 0)]
    network_failure_max_retries: u32,

    /// 网络失败重试间隔(Network Failure Retry Duration)
    #[builder(default = default_exponential_backoff(), into)]
    network_failure_retry_duration: BackoffFn,

    /// 限流超过最大重试次数(Rate Limit Exceeded Max Retries)
    #[builder(default = 0)]
    rate_limit_exceeded_max_retries: u32,

    /// 限流超过重试间隔(Rate Limit Exceeded Retry Duration)
    ///
    /// 若响应带 `Retry-After`（秒），优先使用该等待时间，并限制不超过 60 秒。
    #[builder(default = default_exponential_backoff(), into)]
    rate_limit_exceeded_retry_duration: BackoffFn,

    /// 连接失败时是否重试。
    ///
    /// 用于 keep-alive 连接被对端关闭后的 reset / EOF。开启后会对所有请求重试一次连接错误，
    /// 请确认接口幂等。`network_failure_max_retries` 只作用于 payload 含 `ClientToken` 的请求。
    #[builder(default)]
    unsafe_retry_on_connection_failure: bool,
}

/// HTTP 配置(Http Profile)
#[derive(Debug, Clone, Builder, Getters)]
#[getset(get = "pub")]
pub struct HttpProfile {
    /// 请求超时时间(Request Timeout)
    ///
    /// 每次请求都会带上该超时，并覆盖注入的 [`reqwest::Client`] 自身 timeout。
    #[builder(default = Duration::from_secs(60))]
    req_timeout: Duration,

    /// 请求协议(Schema)
    #[builder(default)]
    schema: Schema,

    /// 代理(Proxy)
    ///
    /// 仅在 SDK 自行构建 HTTP 客户端时生效。若同时注入自定义 `http_client`，
    /// [`SdkClient::builder`](crate::SdkClient) 的 `build()` 会返回参数错误。
    /// 自定义客户端请直接在该 `reqwest::Client` 上配置代理。
    #[builder(into)]
    proxy: Option<String>,
}

impl Default for ClientProfile {
    fn default() -> Self {
        Self::builder().build()
    }
}

impl Default for HttpProfile {
    fn default() -> Self {
        Self::builder().build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_builder_client_profile() {
        let profile = ClientProfile::builder().build();
        assert_eq!(profile.sign_method, SignMethod::Tc3HmacSha256);
        assert!(!profile.unsigned_payload);
        assert_eq!(profile.language, Language::ZhCN);
        assert!(profile.disable_region_breaker);
        assert_eq!(profile.network_failure_max_retries, 0);
        assert_eq!(profile.rate_limit_exceeded_max_retries, 0);
        assert!(!profile.unsafe_retry_on_connection_failure);
    }

    #[test]
    fn test_default_client_profile() {
        let profile = ClientProfile::default();
        assert_eq!(profile.sign_method, SignMethod::Tc3HmacSha256);
        assert!(!profile.unsigned_payload);
        assert_eq!(profile.language, Language::ZhCN);
        assert!(profile.disable_region_breaker);
        assert_eq!(profile.network_failure_max_retries, 0);
        assert_eq!(profile.rate_limit_exceeded_max_retries, 0);
        assert!(!profile.unsafe_retry_on_connection_failure);
    }

    #[test]
    fn test_default_builder_http_profile() {
        let profile = HttpProfile::builder().build();
        assert_eq!(profile.req_timeout, Duration::from_secs(60));
        assert_eq!(profile.schema, Schema::Https);
        assert_eq!(profile.proxy, None);
    }

    #[test]
    fn test_default_http_profile() {
        let profile = HttpProfile::default();
        assert_eq!(profile.req_timeout, Duration::from_secs(60));
        assert_eq!(profile.schema, Schema::Https);
        assert_eq!(profile.proxy, None);
    }
}
