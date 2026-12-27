//! # 腾讯云 DNSPod Rust SDK
//!
//! 本 crate 提供了腾讯云 [DNSPod](https://cloud.tencent.com/document/product/1427)
//! 的 Rust 客户端封装。接口版本固定为 `2021-03-23`，走云 API 3.0（TC3）。
//!
//! 接口清单见：<https://cloud.tencent.com/document/product/1427/56194>
//!
//! ## Region 设计说明
//!
//! DNSPod 接口的公共参数 `Region` 不需要传递。因此：
//!
//! - [`DnspodClient::new`] 默认就近接入 `dnspod.tencentcloudapi.com`，不强制注入 Region
//! - 需要锁定地域节点时使用 [`DnspodClient::new_with_region`]
//! - 自定义接入域名时使用 [`DnspodClient::new_with_endpoint`]
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_dnspod::{DnspodClient, Credential, DescribeDomainListRequest};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = DnspodClient::new(credential)?;
//!     let resp = client
//!         .describe_domain_list(DescribeDomainListRequest::builder().limit(20u64).build())
//!         .await?;
//!     println!("RequestId: {}, domains={}", resp.request_id(), resp.domain_list.len());
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`DnspodClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`DnspodClient::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`DnspodClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`DnspodClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`DnspodClient`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`DnspodClient`]。
//! - **幂等下单**：[`CreateAndPayDealRequest`] 含 `ClientToken`。传入非空 token 后，客户端会按公共内核约定打开网络失败与 5xx 重试。
//!
//! ## 接口分类（与官方概览一致）
//!
//! 源码按 [API 概览](https://cloud.tencent.com/document/product/1427/56194) 分组拆分到 `api/` 与 `models/`：
//! 域名、解析记录、线路、批量操作、域名别名、域名分组、解析量统计、套餐及增值服务、快照、账号信息。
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

/// DNSPod 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type DnspodClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// DNSPod 接口版本，固定值 `"2021-03-23"`。
pub(crate) const API_VERSION: &str = "2021-03-23";

/// 腾讯云 DNSPod service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "dnspod";

/// 构造一个 dnspod 服务的 [`SdkRequest`]，自动填充 service/version。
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
            std::any::TypeId::of::<DnspodClient>(),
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
            "DescribeDomainList",
            DescribeDomainListRequest::builder().limit(20u64).build(),
        );
        assert_eq!(req.action(), "DescribeDomainList");
        assert_eq!(req.service(), "dnspod");
        assert_eq!(req.version(), "2021-03-23");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
    }

    #[test]
    fn bind_request_region_sets_business_region() {
        let mut req = new_sdk_request(
            "CreateDomain",
            CreateDomainRequest::builder().domain("dnspod.cn").build(),
        );
        assert!(req.region().is_none());
        client::bind_request_region(&mut req, &Region::Guangzhou);
        assert_eq!(
            req.region().as_ref().map(Region::as_str),
            Some("ap-guangzhou")
        );
    }

    #[test]
    fn create_record_request_matches_official_sample_shape() {
        let req = CreateRecordRequest::builder()
            .domain("dnspod.cn")
            .record_type("A")
            .record_line("默认")
            .value("200.200.200.200")
            .sub_domain("admin")
            .mx(10u64)
            .ttl(600u64)
            .build();
        let envelope = new_sdk_request("CreateRecord", req);
        let body = serde_json::to_value(envelope.payload().as_ref().unwrap()).unwrap();
        assert_eq!(body["Domain"], "dnspod.cn");
        assert_eq!(body["RecordType"], "A");
        assert_eq!(body["RecordLine"], "默认");
        assert_eq!(body["Value"], "200.200.200.200");
        assert_eq!(body["SubDomain"], "admin");
        assert_eq!(body["MX"], 10);
        assert_eq!(body["TTL"], 600);
        assert!(body.get("Mx").is_none());
        assert!(body.get("Ttl").is_none());
    }

    #[test]
    fn acronym_fields_keep_official_json_names() {
        let req = DescribeDomainAnalyticsRequest::builder()
            .domain("example.com")
            .start_date("2022-06-08")
            .end_date("2022-06-14")
            .dns_format("DATE")
            .build();
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["DNSFormat"], "DATE");
        assert!(body.get("DnsFormat").is_none());

        let item: DomainListItem = serde_json::from_str(
            r#"{"TTL":600,"CNAMESpeedup":"DISABLE","DNSStatus":"DNSERROR","EffectiveDNS":["f1g1ns1.dnspod.net"]}"#,
        )
        .unwrap();
        assert_eq!(item.ttl, Some(600));
        assert_eq!(item.cname_speedup.as_deref(), Some("DISABLE"));
        assert_eq!(item.dns_status.as_deref(), Some("DNSERROR"));
        assert_eq!(item.effective_dns, vec!["f1g1ns1.dnspod.net".to_string()]);

        let vas: DescribeVASStatisticResponse =
            serde_json::from_str(r#"{"VASList":[{"Name":"域名别名","Key":"Name"}]}"#).unwrap();
        assert_eq!(vas.vas_list[0].name.as_deref(), Some("域名别名"));
    }

    #[test]
    fn describe_domain_list_response_treats_missing_and_null_lists_as_empty() {
        let missing: DescribeDomainListResponse = serde_json::from_str("{}").unwrap();
        assert!(missing.domain_list.is_empty());

        let nulls: DescribeDomainListResponse =
            serde_json::from_str(r#"{"DomainList":null}"#).unwrap();
        assert!(nulls.domain_list.is_empty());
    }

    #[test]
    fn create_and_pay_deal_enables_retry_when_client_token_present() {
        let with_token = CreateAndPayDealRequest::builder()
            .deal_type(2u64)
            .goods_type(1u64)
            .goods_child_type("DP_ULTRA")
            .goods_num(1u64)
            .auto_renew(1u64)
            .client_token("4395743543re")
            .build();
        let req = new_sdk_request("CreateAndPayDeal", with_token).with_client_token_retry();
        assert!(*req.retryable());

        let without_token = CreateAndPayDealRequest::builder()
            .deal_type(2u64)
            .goods_type(1u64)
            .goods_child_type("DP_ULTRA")
            .goods_num(1u64)
            .auto_renew(1u64)
            .build();
        let req = new_sdk_request("CreateAndPayDeal", without_token).with_client_token_retry();
        assert!(!*req.retryable());
    }

    #[test]
    fn public_models_are_non_exhaustive() {
        let sources: &[(&str, &str)] = &[
            ("models/account.rs", include_str!("models/account.rs")),
            ("models/alias.rs", include_str!("models/alias.rs")),
            ("models/analytics.rs", include_str!("models/analytics.rs")),
            ("models/batch.rs", include_str!("models/batch.rs")),
            ("models/common.rs", include_str!("models/common.rs")),
            ("models/domain.rs", include_str!("models/domain.rs")),
            ("models/group.rs", include_str!("models/group.rs")),
            ("models/line.rs", include_str!("models/line.rs")),
            ("models/package.rs", include_str!("models/package.rs")),
            ("models/record.rs", include_str!("models/record.rs")),
            ("models/snapshot.rs", include_str!("models/snapshot.rs")),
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
