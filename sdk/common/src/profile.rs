use std::time::Duration;

use bon::Builder;
use getset::Getters;

use crate::{
    BackoffFn, Language, ReqMethod, Schema, SignMethod, backoff::default_exponential_backoff,
};

/// 客户端配置(Client Profile)
#[derive(Debug, Clone, Builder, Getters)]
#[getset(get = "pub")]
pub struct ClientProfile {
    /// 签名方式(Sign Method)
    #[builder(default)]
    sign_method: SignMethod,

    /// 是否开启无负载签名(Unsigned Payload)
    #[builder(default)]
    unsigned_payload: bool,

    /// 语言(Language)
    #[builder(default)]
    language: Language,

    /// 是否禁用区域_breaker
    #[builder(default)]
    disable_region_breaker: bool,

    /// 网络失败最大重试次数(Network Failure Max Retries)
    #[builder(default = 0)]
    network_failure_max_retries: u32,

    /// 网络失败重试间隔(Network Failure Retry Duration)
    #[builder(default = default_exponential_backoff(), into)]
    network_failure_retry_duration: BackoffFn,

    /// 限流超过最大重试次数(Rate Limit Exceeded Max Retries)
    #[builder(default = 0)]
    rate_limit_exceeded_max_retries: u32,

    /// 限流超过重试间隔(Rate Limit Exceeded Retry Duration)
    #[builder(default = default_exponential_backoff(), into)]
    rate_limit_exceeded_retry_duration: BackoffFn,

    /// 配置此客户端：当遭遇连接问题时，是否进行重试。
    /// 此设置与 network_failure_max_retries 不同之处在于，它会对**所有**请求无差别地进行重试。
    /// 而 network_failure_max_retries 仅针对包含“ClientToken”字段的请求进行重试。
    #[builder(default)]
    unsafe_retry_on_connection_failure: bool,
}

/// HTTP 配置(Http Profile)
#[derive(Debug, Clone, Builder, Getters)]
#[getset(get = "pub")]
pub struct HttpProfile {
    /// 请求方式(Request Method)
    #[builder(default)]
    req_method: ReqMethod,

    /// 请求超时时间(Request Timeout)
    #[builder(default = Duration::from_secs(60))]
    req_timeout: Duration,

    /// 请求协议(Schema)
    #[builder(default)]
    schema: Schema,

    /// 代理(Proxy)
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
        assert!(!profile.disable_region_breaker);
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
        assert!(!profile.disable_region_breaker);
        assert_eq!(profile.network_failure_max_retries, 0);
        assert_eq!(profile.rate_limit_exceeded_max_retries, 0);
        assert!(!profile.unsafe_retry_on_connection_failure);
    }

    #[test]
    fn test_default_builder_http_profile() {
        let profile = HttpProfile::builder().build();
        assert_eq!(profile.req_method, ReqMethod::Post);
        assert_eq!(profile.req_timeout, Duration::from_secs(60));
        assert_eq!(profile.schema, Schema::Https);
        assert_eq!(profile.proxy, None);
    }

    #[test]
    fn test_default_http_profile() {
        let profile = HttpProfile::default();
        assert_eq!(profile.req_method, ReqMethod::Post);
        assert_eq!(profile.req_timeout, Duration::from_secs(60));
        assert_eq!(profile.schema, Schema::Https);
        assert_eq!(profile.proxy, None);
    }
}
