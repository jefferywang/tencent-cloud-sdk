use bon::Builder;
use getset::Getters;
use serde::Serialize;

use crate::Region;

/// 云 API 3.0 请求。
///
/// 产品 crate 会填好 `service` / `action` / `version` 和业务 payload。
/// 直接使用 [`SdkClient`](crate::SdkClient) 时需要自行构造本类型。
///
/// `region` 会写入 `X-TC-Region`。未设置时回退到客户端默认 [`Region`]。
/// `skip_sign` 为 `true` 时不计算 TC3 签名，并发送 `Authorization: SKIP`，用于免签名接口。
/// `retryable` 为 `true` 时，网络失败与 HTTP 5xx 可按 [`ClientProfile`](crate::ClientProfile)
/// 的 `network_failure_max_retries` 重试。产品 API 会在 payload 含非空 `ClientToken` 时自动打开。
/// 这些字段只通过 builder 写入，构造完成后用 getter 读取。
#[derive(Debug, Builder, Getters)]
#[getset(get = "pub")]
#[builder(builder_type(doc {
    /// [`SdkRequest`] 构建器。
    ///
    /// 必填 `service`、`action` 与 `version`。`payload` 省略时发送空 JSON 对象 `{}`。
    /// 免签名接口通过 `.skip_sign(true)` 打开。`retryable` 默认关闭。
    /// 构造完成后可用 [`SdkRequest::with_client_token_retry`] 按 payload 更新 `retryable`。
}))]
pub struct SdkRequest<T: Serialize> {
    /// 请求地域。写入 `X-TC-Region`；未设置时使用客户端默认地域。
    region: Option<Region>,

    /// 产品名，例如 `cvm`、`sms`。用于 TC3 签名的 credential scope，以及默认接入域名。
    #[builder(into)]
    service: String,

    /// 接口名，例如 `DescribeInstances`。写入 `X-TC-Action`。
    #[builder(into)]
    action: String,

    /// 接口版本，例如 `2017-03-12`。写入 `X-TC-Version`。
    #[builder(into)]
    version: String,

    /// JSON 请求体。`None` 时发送 `{}`。
    payload: Option<T>,

    /// 是否跳过 TC3 签名。为 `true` 时发送 `Authorization: SKIP`。
    #[builder(default = false)]
    skip_sign: bool,

    /// 是否允许网络失败与 HTTP 5xx 自动重试。
    ///
    /// 产品 API 在 payload 含非空 `ClientToken` 时设为 `true`。
    /// 直接构造 [`SdkRequest`] 时，需要自行打开，或在 payload 实现
    /// [`GetClientToken`](crate::GetClientToken) 后调用
    /// [`with_client_token_retry`](Self::with_client_token_retry)。
    #[builder(default = false)]
    retryable: bool,
}

impl<T: Serialize> SdkRequest<T> {
    /// 写入请求地域。供产品客户端在发送前注入业务 [`Region`]。
    pub(crate) fn set_region(&mut self, region: Option<Region>) {
        self.region = region;
    }

    /// 按 payload 当前的 `ClientToken` 设置 [`retryable`](Self::retryable)。
    ///
    /// 非空 token 时打开网络失败与 5xx 自动重试；否则关闭。
    pub fn with_client_token_retry(mut self) -> Self
    where
        T: crate::GetClientToken,
    {
        self.retryable = self
            .payload
            .as_ref()
            .is_some_and(crate::GetClientToken::has_nonempty_client_token);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_sign_is_set_only_through_builder() {
        let signed = SdkRequest::<()>::builder()
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .build();
        assert!(!*signed.skip_sign());
        assert!(!*signed.retryable());
        assert_eq!(signed.action(), "DescribeRegions");
        assert!(signed.payload().is_none());

        let skipped = SdkRequest::<()>::builder()
            .service("sts")
            .action("AssumeRoleWithWebIdentity")
            .version("2018-08-13")
            .skip_sign(true)
            .build();
        assert!(*skipped.skip_sign());
    }

    #[test]
    fn set_region_updates_request_region() {
        let mut req = SdkRequest::<()>::builder()
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .build();
        assert!(req.region().is_none());
        req.set_region(Some(Region::Guangzhou));
        assert_eq!(
            req.region().as_ref().map(Region::as_str),
            Some("ap-guangzhou")
        );
    }

    #[test]
    fn with_client_token_retry_follows_payload_value() {
        #[derive(crate::GetClientToken, Serialize)]
        struct TokenPayload {
            client_token: Option<String>,
        }

        let empty = SdkRequest::builder()
            .service("cvm")
            .action("RunInstances")
            .version("2017-03-12")
            .payload(TokenPayload { client_token: None })
            .build()
            .with_client_token_retry();
        assert!(!*empty.retryable());

        let filled = SdkRequest::builder()
            .service("cvm")
            .action("RunInstances")
            .version("2017-03-12")
            .payload(TokenPayload {
                client_token: Some("tok".into()),
            })
            .build()
            .with_client_token_retry();
        assert!(*filled.retryable());
    }
}
