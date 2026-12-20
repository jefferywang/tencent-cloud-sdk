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
#[derive(Debug, Builder, Getters)]
#[getset(get = "pub")]
#[builder(builder_type(doc {
    /// [`SdkRequest`] 构建器。
    ///
    /// 必填 `service`、`action` 与 `version`。`payload` 省略时发送空 JSON 对象 `{}`。
}))]
pub struct SdkRequest<T: Serialize> {
    /// 请求地域。写入 `X-TC-Region`；未设置时使用客户端默认地域。
    pub region: Option<Region>,

    /// 产品名，例如 `cvm`、`sms`。用于 TC3 签名的 credential scope，以及默认接入域名。
    #[builder(into)]
    pub service: String,

    /// 接口名，例如 `DescribeInstances`。写入 `X-TC-Action`。
    #[builder(into)]
    pub action: String,

    /// 接口版本，例如 `2017-03-12`。写入 `X-TC-Version`。
    #[builder(into)]
    pub version: String,

    /// JSON 请求体。`None` 时发送 `{}`。
    pub payload: Option<T>,

    /// 是否跳过 TC3 签名。为 `true` 时发送 `Authorization: SKIP`。
    #[builder(default = false)]
    pub skip_sign: bool,
}
