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
    /// 未配置 [`backup_endpoint`](Self::backup_endpoint) 时，备用域名为 `{service}.ap-guangzhou.tencentcloudapi.com`。
    #[builder(default = true)]
    disable_region_breaker: bool,

    /// 备份地址(Backup Endpoint)
    ///
    /// 仅在地域熔断打开后用于改写后续请求的接入域名。单次请求失败不会立刻切到该地址。
    /// 可写成地域后缀（如 `ap-beijing.tencentcloudapi.com`），SDK 会拼上服务名；
    /// 完整 host（含测试地址）则原样使用。
    /// 未配置时，熔断打开后的备用域名为 `{service}.ap-guangzhou.tencentcloudapi.com`。
    #[builder(into)]
    backup_endpoint: Option<String>,

    /// 网络失败与 5xx 的最大重试次数(Network Failure Max Retries)
    ///
    /// 仅作用于 [`crate::SdkRequest::retryable`] 为 `true` 的请求，避免对非幂等 POST 重复提交。
    /// 产品 API 会在 payload 含非空 `ClientToken` 时打开该标记。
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
    /// 用于 keep-alive 连接被对端关闭后的 reset / EOF。开启后，请求会带上
    /// `X-Idempotency-Key: x`，并在连接错误时立即重放一次。该请求头只表示这次
    /// POST 允许在连接失败时重放，云 API 服务端仍以请求体中的 `ClientToken`
    /// 作为幂等键。请确认接口本身可以安全重试。
    /// `network_failure_max_retries` 只作用于 [`crate::SdkRequest::retryable`] 为 `true` 的请求。
    #[builder(default)]
    unsafe_retry_on_connection_failure: bool,

    /// 整次调用的重试预算。
    ///
    /// 默认 `None`，只按重试次数停止。设置后，重试等待会受剩余时间限制；预算耗尽后不再发起下一次尝试。
    /// 当前正在进行的请求仍按 [`crate::HttpProfile::req_timeout`] 执行，不会被该预算中途打断。
    max_elapsed: Option<Duration>,
}

/// HTTP 配置(Http Profile)
#[derive(Debug, Clone, Builder, Getters)]
#[getset(get = "pub")]
pub struct HttpProfile {
    /// 请求超时时间(Request Timeout)
    ///
    /// 每次请求都会带上该超时，并覆盖注入的 [`HttpClient`](crate::HttpClient) 自身 timeout。
    #[builder(default = Duration::from_secs(60))]
    req_timeout: Duration,

    /// 请求协议(Schema)
    #[builder(default)]
    schema: Schema,

    /// 代理(Proxy)
    ///
    /// 仅在 SDK 自行构建 HTTP 客户端时生效。若同时注入自定义 `http_client`，
    /// [`SdkClient::builder`](crate::SdkClient) 的 `build()` 会返回参数错误。
    /// 自定义客户端请在构造 [`HttpClient`](crate::HttpClient) 前配好代理。
    #[builder(into)]
    proxy: Option<String>,

    /// API 网关地址(API Gateway Endpoint)
    ///
    /// 签名仍使用业务域名，实际连接改写到该地址，并覆盖请求 `Host`。
    #[builder(into)]
    apigw_endpoint: Option<String>,
}

impl ClientProfile {
    /// 构建客户端时剥离备用地址的协议前缀。
    pub(crate) fn normalize_backup_endpoint(&mut self) -> crate::SdkResult<()> {
        if let Some(backup) = self.backup_endpoint.as_mut() {
            *backup = crate::utils::get_host(backup)?;
        }
        Ok(())
    }
}

impl HttpProfile {
    /// 构建客户端时剥离 API 网关地址的协议前缀。
    pub(crate) fn normalize_apigw_endpoint(&mut self) -> crate::SdkResult<()> {
        if let Some(apigw) = self.apigw_endpoint.as_mut() {
            *apigw = crate::utils::get_host(apigw)?;
        }
        Ok(())
    }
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
        assert_eq!(profile.backup_endpoint, None);
        assert_eq!(profile.network_failure_max_retries, 0);
        assert_eq!(profile.rate_limit_exceeded_max_retries, 0);
        assert!(!profile.unsafe_retry_on_connection_failure);
        assert_eq!(profile.max_elapsed, None);
    }

    #[test]
    fn test_default_client_profile() {
        let profile = ClientProfile::default();
        assert_eq!(profile.sign_method, SignMethod::Tc3HmacSha256);
        assert!(!profile.unsigned_payload);
        assert_eq!(profile.language, Language::ZhCN);
        assert!(profile.disable_region_breaker);
        assert_eq!(profile.backup_endpoint, None);
        assert_eq!(profile.network_failure_max_retries, 0);
        assert_eq!(profile.rate_limit_exceeded_max_retries, 0);
        assert!(!profile.unsafe_retry_on_connection_failure);
        assert_eq!(profile.max_elapsed, None);
    }

    #[test]
    fn test_default_builder_http_profile() {
        let profile = HttpProfile::builder().build();
        assert_eq!(profile.req_timeout, Duration::from_secs(60));
        assert_eq!(profile.schema, Schema::Https);
        assert_eq!(profile.proxy, None);
        assert_eq!(profile.apigw_endpoint, None);
    }

    #[test]
    fn test_default_http_profile() {
        let profile = HttpProfile::default();
        assert_eq!(profile.req_timeout, Duration::from_secs(60));
        assert_eq!(profile.schema, Schema::Https);
        assert_eq!(profile.proxy, None);
        assert_eq!(profile.apigw_endpoint, None);
    }
}
