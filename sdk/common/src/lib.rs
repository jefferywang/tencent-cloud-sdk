//! # 腾讯云 Rust SDK 公共基础设施（`tencent-cloud-common`）
//!
//! 本 crate 为各腾讯云产品 SDK 提供统一的底层能力：
//!
//! 业务侧一般直接使用 SMS、STS、CVM 等产品 crate。需要自行调用云 API 时，可用
//! [`SdkClient`] 发送 [`SdkRequest`]：
//!
//! ```no_run
//! use serde::Deserialize;
//! use tencent_cloud_common::{Credential, Region, SdkClient, SdkRequest};
//!
//! #[derive(Debug, Deserialize)]
//! #[serde(rename_all = "PascalCase")]
//! struct DescribeRegionsResponse {
//!     region_set: Vec<RegionInfo>,
//! }
//!
//! #[derive(Debug, Deserialize)]
//! #[serde(rename_all = "PascalCase")]
//! struct RegionInfo {
//!     region: String,
//! }
//!
//! # async fn example() -> tencent_cloud_common::SdkResult<()> {
//! let client = SdkClient::builder()
//!     .credential(Credential::new("AKIDxxxxxxxx", "xxxxxxxx"))
//!     .endpoint("cvm.tencentcloudapi.com")
//!     .client_name("tencent-cloud-rust-sdk/common/0.2.0")
//!     .region(Region::Guangzhou)
//!     .build()?;
//!
//! let request = SdkRequest::<()>::builder()
//!     .service("cvm")
//!     .action("DescribeRegions")
//!     .version("2017-03-12")
//!     .build();
//! let resp = client.execute::<(), DescribeRegionsResponse>(request).await?;
//! println!("RequestId: {}, regions={}", resp.request_id(), resp.region_set.len());
//! # Ok(())
//! # }
//! ```
//!
//! - **TC3-HMAC-SHA256 签名与请求执行**：[`SdkClient`]（由 [`SdkClientBuilder`] 构造）支持 [`SdkRequest::retryable`] 为 `true` 的网络 / 5xx 重试、
//!   连接失败重放、限流（429 / `RequestLimitExceeded*`）退避重试（优先 `Retry-After`）、
//!   可选 [`ClientProfile::max_elapsed`] 重试预算、
//!   可选地域熔断（打开后后续请求改写到 [`ClientProfile::backup_endpoint`]）、[`HttpProfile::apigw_endpoint`]、`unsigned_payload`、`HttpProfile::proxy` 以及默认 [`Region`] 回退。
//!   带 `client_token` 字段的请求类型可用 [`GetClientToken`] 读取当前 token。
//! - **共享热更新凭证**：用 [`Credential`] 创建客户端后，通过 `credential_handle()` 取出
//!   [`CredentialHandle`] 注入其他客户端；随后任意一方 `set_credential`，共享方的后续请求都会使用新凭证。
//!   详见 [`CredentialHandle`]。
//! - **默认凭证链**：[`Credential::from_env`] 读取环境变量；[`load_default_credentials`] 依次尝试环境变量、
//!   配置文件、CVM 实例角色和 TKE OIDC。CVM / OIDC 临时密钥会在到期前自动刷新。环境变量中的临时密钥不会自动刷新。
//!   配置文件会轮询重载。临时凭证到期后，签名返回 [`SdkError::CredentialExpired`]。
//! - **统一响应与错误**：[`SdkResponse`] 保留 `RequestId`，通过 [`SdkResponse::request_id`] 读取，并实现 `Deref` 透传业务数据；[`SdkError`] 统一封装网络、HTTP 状态码、反序列化与云 API 业务错误，并提供 [`SdkError::request_id`] / [`SdkError::is_retryable`]。
//! - **共享 HTTP 传输构建**：[`HttpClient`]、[`HttpClientOptions`] 与 [`build_http_client`] 供 JSON 与 COS 客户端复用同一套客户端构建逻辑。
//!   产品客户端默认通过 [`shared_http_client`] 按选项复用进程内连接池；需要独立连接池时再注入自定义 [`HttpClient`]。
//! - **云 API 公共 Client**：[`CloudApiClient`] 统一接入域名、凭证转发和 Region 注入。业务侧请继续使用各产品自己的 Client。
//! - **公共枚举**：[`Region`]、[`Language`]、[`Schema`]、[`SignMethod`]。
//! - **敏感字段序列化**：[`serialize_secret`] / [`serialize_option_secret`] 供产品模型把 [`secrecy::SecretString`] 写成官方 JSON 明文。
//!
//! ## Feature Flags
//!
//! - `rustls`（默认）：使用 `rustls` 作为 TLS 后端。
//! - `native-tls`：使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false`。
//! - `tracing`：在 [`SdkClient::execute_raw`] 请求发送链路产生脱敏后的 `tracing` span 与事件；
//!   默认关闭，零开销。使用方需自行初始化 subscriber（如 `tracing-subscriber`）。
//! - `reqwest`：打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client`。
//!   默认关闭。超时、代理和 User-Agent 优先通过 [`HttpClientOptions`] 与 [`build_http_client`] 配置。

#![warn(missing_docs)]

#[cfg(all(feature = "rustls", feature = "native-tls"))]
compile_error!(
    "features `rustls` and `native-tls` are mutually exclusive; enable `native-tls` with `default-features = false`"
);

#[cfg(not(any(feature = "rustls", feature = "native-tls")))]
compile_error!("enable either feature `rustls` or `native-tls`");

mod backoff;
mod breaker;
mod client;
mod client_token;
mod cloud_api;
mod credential;
mod error;
mod event_stream;
mod http;
mod http_transport;
mod language;
mod macros;
mod models;
mod paginate;
mod profile;
mod provider;
mod refresh;
mod region;
mod schema;
mod sign;
mod sign_method;
#[cfg(feature = "tracing")]
mod telemetry;
mod transport_error;
mod utils;

pub use backoff::{BackoffFn, constant_backoff, exponential_backoff};
pub use client::{SdkClient, SdkClientBuilder};
pub use client_token::GetClientToken;
pub use cloud_api::{
    CloudApiClient, CloudApiConnect, RegionBinding, bind_request_region, cloud_api_domain,
    normalize_endpoint,
};
pub use credential::{Credential, CredentialHandle, IntoCredentialHandle};
pub use error::SdkError;
pub use event_stream::EventStream;
pub use http::{ApiError, ApiResponse, BaseResponse, RawBody, SdkRequest, SdkResponse};
pub use http_transport::{HttpClient, HttpClientOptions, build_http_client, shared_http_client};
pub use language::Language;
pub use models::{EmptyData, null_to_default, serialize_option_secret, serialize_secret};
pub use paginate::{
    OffsetLimitPage, OffsetLimitPaginator, OffsetLimitRequest, TokenPage, TokenPaginator,
    TokenRequest,
};
pub use profile::{ClientProfile, HttpProfile};
pub use provider::{
    CredentialSource, LoadedCredential, load_default_credential_handle, load_default_credentials,
};
pub use refresh::{REFRESH_AHEAD_SECS, spawn_auto_refresh};
pub use region::Region;
pub use schema::Schema;
pub use sign_method::SignMethod;
pub use tencent_cloud_common_derive::GetClientToken;
pub use transport_error::{TransportError, TransportErrorKind};

/// SDK 统一结果类型。成功时为业务数据，失败时为 [`SdkError`]。
pub type SdkResult<T> = Result<T, SdkError>;

/// 将 [`BaseResponse`] 转为 [`SdkResult`]：有 `Error` 则失败，否则取出业务数据。
impl<T> From<BaseResponse<T>> for SdkResult<SdkResponse<T>> {
    fn from(response: BaseResponse<T>) -> Self {
        let inner = response.response;
        let request_id = inner.request_id;
        if let Some(error) = inner.error {
            Err(SdkError::ApiError {
                code: error.code,
                message: error.message,
                request_id,
            })
        } else if let Some(data) = inner.data {
            Ok(SdkResponse::new(data, request_id))
        } else {
            Err(SdkError::Unknown(format!(
                "BaseResponse No data, request_id={request_id}"
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, Deserialize)]
    #[serde(rename_all = "PascalCase")]
    #[allow(unused)]
    struct TestResponse {
        total_count: u32,
        instance_status_set: Vec<String>,
    }

    #[test]
    fn test_error_response_into() -> Result<()> {
        let json = r#"{"Response":{"Error":{"Code":"AuthFailure.SignatureFailure","Message":"The provided credentials could not be validated. Please check your signature is correct."},"RequestId":"ed93f3cb-f35e-473f-b9f3-0d451b8b79c6"}}"#;
        let response: BaseResponse<TestResponse> = serde_json::from_str(json)?;

        let result: SdkResult<SdkResponse<TestResponse>> = response.into();
        assert!(result.is_err());

        Ok(())
    }

    #[test]
    fn test_success_response_into() -> Result<()> {
        let json = r#"{"Response":{"TotalCount":0,"InstanceStatusSet":[],"RequestId":"b5b41468-520d-4192-b42f-595cc34b6c1c"}}"#;
        let response: BaseResponse<TestResponse> = serde_json::from_str(json)?;

        let result: SdkResult<SdkResponse<TestResponse>> = response.into();
        let resp = result?;
        assert_eq!(resp.total_count, 0);
        assert_eq!(resp.request_id(), "b5b41468-520d-4192-b42f-595cc34b6c1c");

        Ok(())
    }

    /// 覆盖缺少业务必填字段时直接返回真实 serde_json::Error（不再吞错）。
    #[test]
    fn test_empty_response_into() -> Result<()> {
        let json = r#"{"Response":{"RequestId":"00000000-0000-0000-0000-000000000000"}}"#;
        let err = serde_json::from_str::<BaseResponse<TestResponse>>(json).unwrap_err();
        assert!(err.to_string().contains("TotalCount"));
        Ok(())
    }

    #[test]
    fn empty_data_ignores_request_id_only_response() -> Result<()> {
        let json = r#"{"Response":{"RequestId":"00000000-0000-0000-0000-000000000000"}}"#;
        let response: BaseResponse<EmptyData> = serde_json::from_str(json)?;
        let result: SdkResult<SdkResponse<EmptyData>> = response.into();
        let resp = result?;
        assert_eq!(resp.request_id(), "00000000-0000-0000-0000-000000000000");
        Ok(())
    }

    /// 外部调用方看不到包装字段，`resp.data` 经 Deref 落到业务类型自己的 `data`。
    #[test]
    fn sdk_response_deref_exposes_business_data_field() {
        #[derive(Debug)]
        struct Payload {
            data: Vec<u32>,
        }

        let resp = SdkResponse::new(Payload { data: vec![1, 2] }, "rid-deref".to_string());
        assert_eq!(resp.request_id(), "rid-deref");
        assert_eq!(resp.data, vec![1, 2]);
        assert_eq!(resp.data().data, vec![1, 2]);
    }

    /// `SdkClientBuilder` 必须能从 crate 根命名，rustdoc 才能把它当成独立类型链接。
    #[test]
    fn sdk_client_builder_is_exported() {
        let builder: SdkClientBuilder = SdkClient::builder();
        builder
            .endpoint("cvm.tencentcloudapi.com")
            .client_name("SDK_RUST_TEST")
            .build()
            .expect("exported builder should construct SdkClient");
    }
}
