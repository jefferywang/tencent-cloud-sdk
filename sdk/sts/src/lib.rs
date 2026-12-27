//! # 腾讯云安全凭证服务（STS）Rust SDK
//!
//! 本 crate 提供了腾讯云 [安全凭证服务 STS](https://cloud.tencent.com/document/product/1312)
//! 的 Rust 客户端封装，覆盖身份信息查询、API 密钥拉取、以及各类临时访问凭证的申请接口。
//!
//! ## Region 设计说明
//!
//! 腾讯云 STS 所有接口都要求公共参数 `Region`，实现上写入 `X-TC-Region` 请求头，但**凭证服务资源本身不区分地域**。
//! 因此本 SDK 把 region 收敛到客户端：
//!
//! - 创建 [`StsClient`] 时**强制**传入一个 [`Region`] 作为
//!   **业务 region**，会自动写入每次请求的 `X-TC-Region`
//! - 默认服务节点 endpoint 使用**就近节点**（`sts.tencentcloudapi.com`，
//!   由腾讯云 DNS 智能解析到延迟最低的集群）
//! - 如需把流量锁定到具体地域节点（金融区合规、专线、灰度等），可使用
//!   [`StsClient::new_with_region`] 让 endpoint 跟随业务 region
//! - API 方法调用时**无需再传** region
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_sts::{StsClient, Credential, Region};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = StsClient::new(credential, Region::Guangzhou)?;
//!
//!     let resp = client.get_caller_identity().await?;
//!     println!(
//!         "RequestId: {}, ARN: {}, AccountId: {}",
//!         resp.request_id(), resp.arn, resp.account_id
//!     );
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`StsClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：带凭证的客户端在 [`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`StsClient::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`StsClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`StsClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   匿名客户端没有凭证槽。详见 [`StsClient`] 的凭证热更新说明。
//! - **免签名匿名客户端**：调用 [`StsClient::assume_role_with_saml`] / [`StsClient::assume_role_with_web_identity`] 时，可使用 [`StsClient::new_anonymous`]，无需传入长期 `Credential`。
//! - **临时凭证转换**：接口返回的 [`Credentials`] 实现了 `Into<tencent_cloud_common::Credential>`，可直接用于构造 COS、KMS 等其他产品客户端，也可交给已有客户端的 `set_credential` 做热更新。
//! - **自动刷新**：[`StsClient::assume_role_refreshing`] / [`StsClient::get_federation_token_refreshing`] 会在临时凭证到期前自动重新申请，并把新密钥写入共享 [`RefreshingCredential::handle`]。当前线程没有 Tokio runtime 时返回错误。刷新失败会记到 handle 上；到期后签名返回 [`SdkError::CredentialExpired`](tencent_cloud_common::SdkError::CredentialExpired)。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，除通过 `Deref` 直接访问业务字段外，还可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`StsClient`]。
//!
//! ## 接口分类
//!
//! ### 身份信息
//! - [`StsClient::get_caller_identity`]：获取当前调用者的身份信息
//! - [`StsClient::query_api_key`]：拉取 API 密钥列表
//!
//! ### 临时访问凭证
//! - [`StsClient::get_federation_token`]：获取联合身份临时访问凭证
//! - [`StsClient::get_session_token`]：获取 MFA 临时证书
//!
//! ### 扮演角色
//! - [`StsClient::assume_role`]：申请扮演角色临时访问凭证
//! - [`StsClient::assume_role_with_saml`]：根据 SAML 断言申请角色临时访问凭证
//! - [`StsClient::assume_role_with_web_identity`]：申请 OIDC 角色临时访问凭证
//!
//! ## 联合身份接口的特殊签名方式
//!
//! [`StsClient::assume_role_with_saml`] 与 [`StsClient::assume_role_with_web_identity`] 属于
//! **联合身份（SSO）**接口，其鉴权不依赖腾讯云长期密钥，而是通过请求体里的 SAML 断言 /
//! OIDC 令牌完成。因此这两个接口发送请求时会使用 `Authorization: SKIP` 跳过标准 TC3 签名，
//! 且**不会**携带 `X-TC-Token`（文档要求，详见
//! [根据 SAML 断言申请角色临时访问凭证](https://cloud.tencent.com/document/product/1312/48196)）。
//!
//! 推荐直接使用 [`StsClient::new_anonymous`]（或 [`StsClient::builder`] 不传 `credential`）构造匿名客户端来调用这两个接口，
//! 无需构造占位 [`Credential`]；若通过匿名客户端调用其他需要签名的接口，
//! 会返回 [`SdkError::MissingCredential`](tencent_cloud_common::SdkError::MissingCredential)。
//!
//! ## 错误处理
//!
//! 所有 API 返回 [`SdkResult`]。常见错误：
//!
//! | 错误变体 | 触发场景 |
//! |---|---|
//! | [`SdkError::ApiError`](tencent_cloud_common::SdkError::ApiError) | 云 API 返回 `Error` 字段，带 `RequestId` |
//! | [`SdkError::HttpStatus`](tencent_cloud_common::SdkError::HttpStatus) | 非 2xx HTTP 状态码，且响应无法解析为云 API 错误（含响应体） |
//! | [`SdkError::JsonError`](tencent_cloud_common::SdkError::JsonError) | 请求或响应 JSON 编解码失败；响应侧会尽量带上 `RequestId` |
//! | [`SdkError::HttpError`](tencent_cloud_common::SdkError::HttpError) | 网络 / 超时 / 连接 / 读响应体失败 |
//! | [`SdkError::Unknown`](tencent_cloud_common::SdkError::Unknown) | 响应缺少业务数据 |
//! | [`SdkError::MissingCredential`](tencent_cloud_common::SdkError::MissingCredential) | 签名请求缺少访问凭证 |
//! | [`SdkError::CredentialExpired`](tencent_cloud_common::SdkError::CredentialExpired) | 临时凭证已过期，签名前拒绝继续使用旧密钥 |
//!
//! 创建客户端时，非法接入域名会返回 [`SdkError::InvalidEndpoint`](tencent_cloud_common::SdkError::InvalidEndpoint)。
//! 可用 [`SdkError::request_id`](tencent_cloud_common::SdkError::request_id) 取出已知 `RequestId`，用于腾讯云工单。
//! 匿名客户端调用需要签名的接口时，返回 `MissingCredential`。

#![warn(missing_docs)]

mod api;
mod client;
mod domain;
mod models;
mod refresh;

pub use client::*;
pub use models::*;
pub use refresh::RefreshingCredential;
/// 重新导出 common 公共类型。这些类型与 [`tencent_cloud_common`] 中的定义是同一类型。
pub use tencent_cloud_common::{
    ClientProfile, Credential, CredentialHandle, HttpClient, HttpProfile, Region, SdkError,
    SdkResponse, SdkResult,
};

/// STS 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type StsClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// 安全凭证服务接口版本，固定值 `2018-08-13`。
const API_VERSION: &str = "2018-08-13";

/// 安全凭证服务 service 名称（用于 TC3 签名）。
const SERVICE_NAME: &str = "sts";

/// 构造一个 sts 服务的 [`SdkRequest`]，自动填充 service/version。
///
/// 注意：`region` 不在此处填写，由 [`StsClient::execute`](crate::StsClient) 在发送前
/// 用客户端自身绑定的 region 统一注入。
pub(crate) fn new_sdk_request<T: Serialize>(action: &str, payload: T) -> SdkRequest<T> {
    SdkRequest::builder()
        .action(action)
        .service(SERVICE_NAME)
        .version(API_VERSION)
        .payload(payload)
        .build()
}

/// 构造免签名 STS 请求。`skip_sign` 只在 builder 上打开。
pub(crate) fn new_skip_sign_request<T: Serialize>(action: &str, payload: T) -> SdkRequest<T> {
    SdkRequest::builder()
        .action(action)
        .service(SERVICE_NAME)
        .version(API_VERSION)
        .payload(payload)
        .skip_sign(true)
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reexports_common_types_and_prefixed_client_alias() {
        fn same_credential(credential: Credential) -> tencent_cloud_common::Credential {
            credential
        }
        fn same_region(region: Region) -> tencent_cloud_common::Region {
            region
        }
        fn same_error(error: SdkError) -> tencent_cloud_common::SdkError {
            error
        }

        let _ = same_credential(Credential::new("id", "key"));
        let _ = same_region(Region::Guangzhou);
        let _ = same_error(SdkError::Unknown("x".into()));
        assert_eq!(
            std::any::TypeId::of::<StsClient>(),
            std::any::TypeId::of::<Client>()
        );
        assert_eq!(
            std::any::TypeId::of::<Credential>(),
            std::any::TypeId::of::<tencent_cloud_common::Credential>()
        );
        assert_eq!(
            std::any::TypeId::of::<Region>(),
            std::any::TypeId::of::<tencent_cloud_common::Region>()
        );
        assert_eq!(
            std::any::TypeId::of::<SdkResult<()>>(),
            std::any::TypeId::of::<tencent_cloud_common::SdkResult<()>>()
        );
    }

    /// api.rs 中所有 `new_sdk_request("…")` / `new_skip_sign_request("…")` 的 Action，
    /// 拼写错误时本表与源码对不上会失败。
    const API_ACTIONS: &[&str] = &[
        "GetCallerIdentity",
        "QueryApiKey",
        "GetFederationToken",
        "AssumeRoleWithSAML",
        "AssumeRole",
        "GetSessionToken",
        "AssumeRoleWithWebIdentity",
    ];

    #[test]
    fn new_sdk_request_fills_service_version_action() {
        let req = new_sdk_request("GetCallerIdentity", serde_json::json!({}));
        assert_eq!(req.action(), "GetCallerIdentity");
        assert_eq!(req.service(), "sts");
        assert_eq!(req.version(), "2018-08-13");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
        assert!(!*req.skip_sign());
    }

    #[test]
    fn skip_sign_request_sets_flag_in_builder() {
        let req = new_skip_sign_request("AssumeRoleWithSAML", serde_json::json!({}));
        assert_eq!(req.action(), "AssumeRoleWithSAML");
        assert!(*req.skip_sign());
    }

    #[test]
    fn all_api_actions_build_sts_envelope() {
        assert_eq!(API_ACTIONS.len(), 7);
        for action in API_ACTIONS {
            let req = new_sdk_request(action, serde_json::json!({}));
            assert_eq!(&req.action(), action);
            assert_eq!(req.service(), SERVICE_NAME);
            assert_eq!(req.version(), API_VERSION);
            assert!(req.region().is_none());
        }
    }

    #[test]
    fn api_rs_action_literals_match_registry() {
        let api_src = include_str!("api.rs");
        let mut from_source = Vec::new();
        for line in api_src.lines() {
            let marker = if line.contains("new_skip_sign_request(\"") {
                "new_skip_sign_request(\""
            } else if line.contains("new_sdk_request(\"") {
                "new_sdk_request(\""
            } else {
                continue;
            };
            let idx = line.find(marker).expect("marker already matched");
            let rest = &line[idx + marker.len()..];
            let action = rest
                .split('"')
                .next()
                .expect("action string after request helper");
            from_source.push(action);
        }
        assert_eq!(
            from_source, API_ACTIONS,
            "api.rs Action 字面量与 tests::API_ACTIONS 不一致，请同步更新"
        );
    }

    #[test]
    fn get_caller_identity_response_keeps_official_json_names() {
        let resp: GetCallerIdentityResponse = serde_json::from_str(
            r#"{"Arn":"qcs::cam::uin/10001:uin/10001","AccountId":"10001","UserId":"10001"}"#,
        )
        .unwrap();
        assert_eq!(resp.account_id, "10001");
        assert_eq!(resp.user_id, "10001");
        assert!(resp.arn.contains("10001"));
    }

    #[test]
    fn public_models_are_non_exhaustive() {
        let sources: &[(&str, &str)] = &[("models.rs", include_str!("models.rs"))];
        for (name, src) in sources {
            assert_public_models_are_non_exhaustive(src);
            let _ = name;
        }
    }

    fn assert_public_models_are_non_exhaustive(src: &str) {
        let lines: Vec<&str> = src.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            let Some(rest) = trimmed.strip_prefix("pub struct ") else {
                continue;
            };
            let name = rest
                .split([' ', '<', '{', '('])
                .next()
                .expect("struct name");
            let mut found = false;
            let mut j = i;
            while j > 0 {
                j -= 1;
                let attr = lines[j].trim();
                if attr.is_empty() || attr.starts_with("///") || attr.starts_with("#[") {
                    if attr == "#[non_exhaustive]" {
                        found = true;
                        break;
                    }
                    continue;
                }
                break;
            }
            assert!(found, "{name} 缺少 #[non_exhaustive]");
        }
    }
}
