//! # 腾讯云边缘安全加速平台（EdgeOne / TEO）Rust SDK
//!
//! 本 crate 提供了腾讯云 [边缘安全加速平台 EO](https://cloud.tencent.com/document/product/1552)
//! 的 Rust 客户端封装。接口版本固定为 `2022-09-01`，走云 API 3.0（TC3）。
//!
//! 接口清单见：<https://cloud.tencent.com/document/product/1552/80731>
//!
//! ## Region 设计说明
//!
//! TEO 多数接口的公共参数 `Region` 为可选。因此：
//!
//! - [`Client::new`] 默认就近接入 `teo.tencentcloudapi.com`，不强制注入 Region
//! - 需要锁定地域节点时使用 [`Client::new_with_region`]
//! - 自定义接入域名时使用 [`Client::new_with_endpoint`]
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_common::Credential;
//! use tencent_cloud_teo::{Client, DescribeZonesRequest};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = Client::new(credential)?;
//!     let resp = client
//!         .describe_zones(DescribeZonesRequest::builder().limit(20u64).build())
//!         .await?;
//!     println!("RequestId: {}, total={}", resp.request_id, resp.total_count);
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`Client::builder`] 自定义 `endpoint`、注入自定义 `reqwest::Client`、配置重试/代理（`ClientProfile`）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`Client::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`Client::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`Client::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`Client`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`；如需切换原生 TLS，请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//!
//! ## 接口分类（与官方概览一致）
//!
//! 源码按 [API 概览](https://cloud.tencent.com/document/product/1552/80731) 分组拆分到 `api/` 与 `models/`：
//! 站点、加速域名、站点加速配置、边缘函数、别称域名、安全配置、四层代理、内容管理、
//! 数据分析、日志、计费、证书、源站防护、负载均衡、DNS、版本管理、API 防护、KV 存储、边缘推理等。
//! 对外类型与方法仍从 crate 根路径导出。
//!
//! ## 错误处理
//!
//! 所有 API 返回 [`tencent_cloud_common::SdkResult`]。常见错误：
//!
//! | 错误变体 | 触发场景 |
//! |---|---|
//! | [`SdkError::ApiError`](tencent_cloud_common::SdkError::ApiError) | 云 API 返回 `Error` 字段，带 `RequestId` |
//! | [`SdkError::HttpStatus`](tencent_cloud_common::SdkError::HttpStatus) | 非 2xx HTTP 状态码，且响应无法解析为云 API 错误（含响应体） |
//! | [`SdkError::JsonError`](tencent_cloud_common::SdkError::JsonError) | 请求或响应 JSON 编解码失败；响应侧会尽量带上 `RequestId` |
//! | [`SdkError::HttpError`](tencent_cloud_common::SdkError::HttpError) | 网络 / 超时 / 连接 / 读响应体失败 |
//! | [`SdkError::Unknown`](tencent_cloud_common::SdkError::Unknown) | 响应缺少业务数据 |
//! | [`SdkError::MissingCredential`](tencent_cloud_common::SdkError::MissingCredential) | 签名请求缺少访问凭证 |
//!
//! 创建客户端时，非法接入域名会返回 [`SdkError::InvalidEndpoint`](tencent_cloud_common::SdkError::InvalidEndpoint)。
//! 可用 [`SdkError::request_id`](tencent_cloud_common::SdkError::request_id) 取出已知 `RequestId`，用于腾讯云工单。

mod api;
mod client;
mod domain;
mod models;
mod paginate;

pub use client::*;
pub use models::*;
use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// EdgeOne 接口版本，固定值 `"2022-09-01"`。
pub(crate) const API_VERSION: &str = "2022-09-01";

/// 腾讯云 TEO service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "teo";

/// 构造一个 teo 服务的 [`SdkRequest`]，自动填充 service/version。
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
    fn new_sdk_request_fills_service_version_action() {
        let req = new_sdk_request(
            "DescribeZones",
            DescribeZonesRequest::builder().limit(20u64).build(),
        );
        assert_eq!(req.action, "DescribeZones");
        assert_eq!(req.service, "teo");
        assert_eq!(req.version, "2022-09-01");
        assert!(req.region.is_none());
        assert!(req.payload.is_some());
    }

    #[test]
    fn bind_request_region_sets_business_region() {
        let mut req = new_sdk_request(
            "CreateZone",
            CreateZoneRequest::builder()
                .zone_name("example.com")
                .r#type("partial")
                .build(),
        );
        assert!(req.region.is_none());
        client::bind_request_region(&mut req, &Region::Guangzhou);
        assert_eq!(
            req.region.as_ref().map(Region::as_str),
            Some("ap-guangzhou")
        );
    }

    #[test]
    fn create_zone_request_matches_official_sample_shape() {
        let req = CreateZoneRequest::builder()
            .r#type("partial")
            .zone_name("example.com")
            .area("overseas")
            .plan_id("edgeone-xxxxx")
            .build();
        let envelope = new_sdk_request("CreateZone", req);
        let body = serde_json::to_value(envelope.payload.as_ref().unwrap()).unwrap();
        assert_eq!(body["Type"], "partial");
        assert_eq!(body["ZoneName"], "example.com");
        assert_eq!(body["Area"], "overseas");
        assert_eq!(body["PlanId"], "edgeone-xxxxx");
        assert!(body.get("AliasZoneName").is_none());
    }

    #[test]
    fn acronym_fields_keep_official_json_names() {
        let addresses = Addresses {
            ipv4: vec!["1.1.1.1".into()],
            ipv6: vec!["2402:4e00::1".into()],
        };
        let body = serde_json::to_value(&addresses).unwrap();
        assert_eq!(body["IPv4"], serde_json::json!(["1.1.1.1"]));
        assert_eq!(body["IPv6"], serde_json::json!(["2402:4e00::1"]));
        assert!(body.get("Ipv4").is_none());
        assert!(body.get("Ipv6").is_none());

        let req = DescribeIPRegionRequest::builder()
            .ips(vec!["1.1.1.1".into()])
            .build();
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["IPs"], serde_json::json!(["1.1.1.1"]));
        assert!(body.get("Ips").is_none());

        let protection: DDoSProtection = serde_json::from_str(
            r#"{
                "ProtectionOption":"protect_specified_domains",
                "DomainDDoSProtections":[{"Domain":"www.example.com","Switch":"on"}],
                "SharedCNAMEDDoSProtections":[{"Domain":"a.example.com","Switch":"off"}]
            }"#,
        )
        .unwrap();
        assert_eq!(
            protection.protection_option.as_deref(),
            Some("protect_specified_domains")
        );
        assert_eq!(
            protection.domain_ddos_protections.as_ref().unwrap()[0]
                .domain
                .as_deref(),
            Some("www.example.com")
        );
        assert_eq!(
            protection.shared_cname_ddos_protections.as_ref().unwrap()[0]
                .domain
                .as_deref(),
            Some("a.example.com")
        );

        let legacy: DetailHost =
            serde_json::from_str(r#"{"DDoS":{"Switch":"on"},"Ipv6":{"Switch":"off"}}"#).unwrap();
        assert_eq!(legacy.ddos.unwrap().switch.as_deref(), Some("on"));
        assert_eq!(legacy.ipv6.unwrap().switch.as_deref(), Some("off"));
    }

    #[test]
    fn describe_zones_response_treats_missing_and_null_lists_as_empty() {
        let missing: DescribeZonesResponse = serde_json::from_str("{}").unwrap();
        assert_eq!(missing.total_count, 0);
        assert!(missing.zones.is_empty());

        let nulls: DescribeZonesResponse =
            serde_json::from_str(r#"{"TotalCount":null,"Zones":null}"#).unwrap();
        assert_eq!(nulls.total_count, 0);
        assert!(nulls.zones.is_empty());

        let extra: DescribeZonesResponse = serde_json::from_str(
            r#"{"TotalCount":1,"Zones":[{"ZoneId":"zone-1","ZoneName":"example.com"}],"FutureField":true}"#,
        )
        .unwrap();
        assert_eq!(extra.total_count, 1);
        assert_eq!(extra.zones[0].zone_id.as_deref(), Some("zone-1"));
        assert_eq!(extra.zones[0].zone_name.as_deref(), Some("example.com"));
    }

    #[test]
    fn describe_zones_pages_keeps_request_pagination() {
        let client = Client::new(tencent_cloud_common::Credential::new("id", "key")).unwrap();
        let request = DescribeZonesRequest::builder().limit(20u64).build();
        let _pages = client.describe_zones_pages(request);
    }

    #[test]
    fn nested_advanced_filter_supports_builder() {
        let filter = AdvancedFilter::builder()
            .name("zone-name")
            .values(vec!["example.com".to_string()])
            .build();
        assert_eq!(filter.name.as_deref(), Some("zone-name"));
        assert_eq!(
            filter.values.as_deref(),
            Some(["example.com".to_string()].as_slice())
        );
    }
}
