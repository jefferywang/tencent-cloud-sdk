//! # 腾讯云 SSL 证书 Rust SDK
//!
//! 本 crate 提供了腾讯云 [SSL 证书](https://cloud.tencent.com/document/product/400)
//! 的 Rust 客户端封装。接口版本固定为 `2019-12-05`，走云 API 3.0（TC3）。
//!
//! 接口清单见：<https://cloud.tencent.com/document/product/400/41681>
//!
//! ## Region 设计说明
//!
//! SSL 多数接口的公共参数 `Region` 不需要传递。因此：
//!
//! - [`SslClient::new`] 默认就近接入 `ssl.tencentcloudapi.com`，不强制注入 Region
//! - 需要锁定地域节点时使用 [`SslClient::new_with_region`]
//! - 自定义接入域名时使用 [`SslClient::new_with_endpoint`]
//! - `DeployCertificateInstance` 在部署 `clb`、`waf`、`apigateway`、`cos`、`lighthouse`、`tke`、`tse`、`tcb`、`mqtt` 时，文档要求传入公共参数 Region
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_ssl::{SslClient, Credential, DescribeCertificatesRequest};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = SslClient::new(credential)?;
//!     let resp = client
//!         .describe_certificates(DescribeCertificatesRequest::builder().limit(20u64).build())
//!         .await?;
//!     println!("RequestId: {}, total={}", resp.request_id(), resp.total_count.unwrap_or(0));
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`SslClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`SslClient::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`SslClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`SslClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`SslClient`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **敏感字段**：证书私钥、CSR 私钥、私钥密码使用 [`secrecy::SecretString`]，`Debug` 不会输出明文。读取明文时调用 [`secrecy::ExposeSecret::expose_secret`]。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`SslClient`]。
//!
//! ## 接口分类（与官方概览一致）
//!
//! 源码按 [API 概览](https://cloud.tencent.com/document/product/400/41681) 分组拆分到 `api/` 与 `models/`：
//! 其他接口、证书相关接口、CSR 相关接口。
//! 对外类型与方法仍从 crate 根路径导出。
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

#![warn(missing_docs)]

mod api;
mod client;
mod domain;
mod models;
mod paginate;

pub use client::*;
pub use models::*;
/// 重新导出 common 公共类型。这些类型与 [`tencent_cloud_common`] 中的定义是同一类型。
pub use tencent_cloud_common::{
    ClientProfile, Credential, CredentialHandle, HttpClient, HttpProfile, Region, SdkError,
    SdkResponse, SdkResult,
};

/// SSL 证书客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type SslClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// SSL 证书接口版本，固定值 `"2019-12-05"`。
pub(crate) const API_VERSION: &str = "2019-12-05";

/// 腾讯云 SSL 证书 service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "ssl";

/// 构造一个 ssl 服务的 [`SdkRequest`]，自动填充 service/version。
pub(crate) fn new_sdk_request<T: Serialize>(action: &str, payload: T) -> SdkRequest<T> {
    SdkRequest::builder()
        .action(action)
        .service(SERVICE_NAME)
        .version(API_VERSION)
        .payload(payload)
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tencent_cloud_common::Region;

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
            std::any::TypeId::of::<SslClient>(),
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

    #[test]
    fn new_sdk_request_fills_service_version_action() {
        let req = new_sdk_request(
            "DescribeCertificates",
            DescribeCertificatesRequest::builder().limit(20u64).build(),
        );
        assert_eq!(req.action(), "DescribeCertificates");
        assert_eq!(req.service(), "ssl");
        assert_eq!(req.version(), "2019-12-05");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
    }

    #[test]
    fn bind_request_region_sets_business_region() {
        let mut req = new_sdk_request(
            "DeployCertificateInstance",
            DeployCertificateInstanceRequest::builder()
                .certificate_id("FvuXExOA")
                .instance_id_list(vec!["lb-bid2fs4g|lbl-1c6rp5eo".to_string()])
                .build(),
        );
        assert!(req.region().is_none());
        client::bind_request_region(&mut req, &Region::Guangzhou);
        assert_eq!(
            req.region().as_ref().map(Region::as_str),
            Some("ap-guangzhou")
        );
    }

    #[test]
    fn acronym_fields_keep_official_json_names() {
        let req = DescribeCertificatesRequest::builder()
            .is_sm(1u64)
            .limit(10u64)
            .build();
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["IsSM"], 1);
        assert!(body.get("IsSm").is_none());

        let req = BatchDeleteCSRRequest::builder()
            .csr_ids(vec![6737973u64, 8839494u64])
            .build();
        let body = serde_json::to_value(&req).unwrap();
        assert!(body.get("CSRIds").is_some());
        assert!(body.get("CsrIds").is_none());

        let req = DescribeCSRRequest::builder().csr_id(17993u64).build();
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["CSRId"], 17993);
        assert!(body.get("CsrId").is_none());

        let req = ReplaceCertificateRequest::builder()
            .certificate_id("heysh**heh")
            .valid_type("DNS")
            .csrkey_password("password")
            .cert_csr_encrypt_algo("RSA")
            .cert_csr_key_parameter("2048")
            .build();
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["CsrkeyPassword"], "password");
        assert_eq!(body["CertCSREncryptAlgo"], "RSA");
        assert_eq!(body["CertCSRKeyParameter"], "2048");
        assert!(body.get("CsrKeyPassword").is_none());
        assert!(body.get("CertCsrEncryptAlgo").is_none());

        let req = SubmitCertificateInformationRequest::builder()
            .certificate_id("LqQxgqUe")
            .is_dv(false)
            .build();
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["IsDV"], false);
        assert!(body.get("IsDv").is_none());

        let req = CertificateInfoSubmitRequest::builder()
            .cert_id("LrmeMvQr")
            .gen_csr_type("parse")
            .cert_common_name("tencent.com")
            .company_type(2u64)
            .company_id("11772")
            .csr("-----BEGIN CERTIFICATE REQUEST-----")
            .build();
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["Csr"], "-----BEGIN CERTIFICATE REQUEST-----");
        assert!(body.get("CSR").is_none());

        let item: Certificates = serde_json::from_str(
            r#"{"IsSM":true,"IsDNSPODResolve":true,"DVAuthDeadline":"2018-09-18 20:00:00","CertSANs":["www.***.com"],"CAEncryptAlgorithms":["RSA"],"CAEndTimes":["2018-09-18 20:00:00"],"CACommonNames":["RootCa"],"SupportDownloadType":{"NGINX":true,"APACHE":false}}"#,
        )
        .unwrap();
        assert_eq!(item.is_sm, Some(true));
        assert_eq!(item.is_dnspod_resolve, Some(true));
        assert_eq!(
            item.dv_auth_deadline.as_deref(),
            Some("2018-09-18 20:00:00")
        );
        assert_eq!(item.cert_sans, vec!["www.***.com".to_string()]);
        assert_eq!(item.ca_encrypt_algorithms, vec!["RSA".to_string()]);
        assert_eq!(
            item.support_download_type.as_ref().and_then(|t| t.nginx),
            Some(true)
        );

        let extra: CertificateExtra = serde_json::from_str(r#"{"SMCert":1}"#).unwrap();
        assert_eq!(extra.sm_cert, Some(1));

        let detail: DescribeCertificateBindResourceTaskDetailResponse = serde_json::from_str(
            r#"{"CLB":[],"CDN":[],"APIGATEWAY":[],"TKE":[],"COS":[],"TSE":[],"TCB":[],"TDMQ":[],"MQTT":[],"GAAP":[],"SCF":[]}"#,
        )
        .unwrap();
        assert!(detail.clb.is_empty());
        assert!(detail.apigateway.is_empty());

        let chain: CheckCertificateChainResponse =
            serde_json::from_str(r#"{"IsValid":true,"IsTrustedCA":true,"Chains":["qcloud.com"]}"#)
                .unwrap();
        assert_eq!(chain.is_trusted_ca, Some(true));
    }

    #[test]
    fn describe_certificates_response_treats_missing_and_null_lists_as_empty() {
        let missing: DescribeCertificatesResponse = serde_json::from_str("{}").unwrap();
        assert!(missing.certificates.is_empty());

        let nulls: DescribeCertificatesResponse =
            serde_json::from_str(r#"{"Certificates":null}"#).unwrap();
        assert!(nulls.certificates.is_empty());
    }

    #[test]
    fn secret_fields_debug_redacts_plaintext() {
        let req = UploadCertificateRequest::builder()
            .certificate_public_key("-----BEGIN CERTIFICATE-----")
            .certificate_private_key("-----BEGIN RSA PRIVATE KEY-----secret")
            .key_password("plain-password")
            .build();
        let debug = format!("{req:?}");
        assert!(!debug.contains("secret"));
        assert!(!debug.contains("plain-password"));
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(
            body["CertificatePrivateKey"],
            "-----BEGIN RSA PRIVATE KEY-----secret"
        );
        assert_eq!(body["KeyPassword"], "plain-password");
    }

    #[test]
    fn public_models_are_non_exhaustive() {
        let sources: &[(&str, &str)] = &[
            (
                "models/certificate.rs",
                include_str!("models/certificate.rs"),
            ),
            ("models/common.rs", include_str!("models/common.rs")),
            ("models/csr.rs", include_str!("models/csr.rs")),
            ("models/manager.rs", include_str!("models/manager.rs")),
        ];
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
