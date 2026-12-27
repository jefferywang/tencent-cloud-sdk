use bon::Builder;
use getset::Getters;
use serde::Serialize;

use crate::Region;

/// 非 JSON 的原始请求体。
///
/// 绝大多数云 API 使用 JSON 请求体，直接填写 [`SdkRequest`] 的 `payload` 即可。
/// 少数接口要求二进制请求体，例如 CLS 的 `UploadLog` 使用 `application/octet-stream`，
/// 此时用本类型指定内容类型、字节内容和接口要求的附加请求头。
///
/// `content_type` 会参与 TC3 签名；附加请求头不参与签名。
#[derive(Clone)]
pub struct RawBody {
    content_type: String,
    headers: Vec<(String, String)>,
    data: Vec<u8>,
}

impl RawBody {
    /// 用内容类型和字节内容创建请求体。
    pub fn new(content_type: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        Self {
            content_type: content_type.into(),
            headers: Vec::new(),
            data: data.into(),
        }
    }

    /// 附加一个请求头。同名请求头以最后一次设置为准。
    ///
    /// `Authorization`、`Host`、`Content-Type` 及 `X-TC-*` 由 SDK 生成，不能在这里覆盖。
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// 内容类型。
    pub fn content_type(&self) -> &str {
        &self.content_type
    }

    /// 附加请求头。
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// 字节内容。
    pub fn data(&self) -> &[u8] {
        &self.data
    }
}

impl std::fmt::Debug for RawBody {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RawBody")
            .field("content_type", &self.content_type)
            .field("headers", &self.headers)
            .field("data_len", &self.data.len())
            .finish()
    }
}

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

    /// 本次请求单独使用的接入域名。未设置时使用客户端的接入域名。
    ///
    /// 用于少数与产品默认域名不同的接口，例如 CLS 的 AI 接口。签名与 `Host` 同步使用该域名，
    /// 且该请求不参与地域熔断，不会被改写到 `backup_endpoint`。
    #[builder(into)]
    endpoint: Option<String>,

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

    /// 非 JSON 的原始请求体。设置后忽略 `payload`，并使用其内容类型签名和发送。
    raw_body: Option<RawBody>,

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

    /// 本次请求的内容类型。未设置 [`RawBody`] 时为 `application/json`。
    pub(crate) fn content_type(&self) -> &str {
        self.raw_body
            .as_ref()
            .map_or(crate::sign::CONTENT_TYPE_JSON, RawBody::content_type)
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
