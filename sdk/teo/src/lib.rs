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
//! - [`TeoClient::new`] 默认就近接入 `teo.tencentcloudapi.com`，不强制注入 Region
//! - 需要锁定地域节点时使用 [`TeoClient::new_with_region`]
//! - 自定义接入域名时使用 [`TeoClient::new_with_endpoint`]
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_teo::{TeoClient, Credential, DescribeZonesRequest};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = TeoClient::new(credential)?;
//!     let resp = client
//!         .describe_zones(DescribeZonesRequest::builder().limit(20u64).build())
//!         .await?;
//!     println!("RequestId: {}, total={}", resp.request_id(), resp.total_count);
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`TeoClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`TeoClient::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`TeoClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`TeoClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`TeoClient`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **敏感字段**：鉴权密钥、网关接入密钥、对象存储 `SecretAccessKey` 等使用 [`secrecy::SecretString`]，`Debug` 不会输出明文。读取明文时调用对应的暴露方法，或 [`secrecy::ExposeSecret::expose_secret`]。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`TeoClient`]。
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

/// TEO 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type TeoClient = Client;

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
            std::any::TypeId::of::<TeoClient>(),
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
            "DescribeZones",
            DescribeZonesRequest::builder().limit(20u64).build(),
        );
        assert_eq!(req.action(), "DescribeZones");
        assert_eq!(req.service(), "teo");
        assert_eq!(req.version(), "2022-09-01");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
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
        assert!(req.region().is_none());
        client::bind_request_region(&mut req, &Region::Guangzhou);
        assert_eq!(
            req.region().as_ref().map(Region::as_str),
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
        let body = serde_json::to_value(envelope.payload().as_ref().unwrap()).unwrap();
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

    fn collect_actions_from_sources(sources: &[&str]) -> Vec<String> {
        let mut from_source = Vec::new();
        for src in sources {
            for line in src.lines() {
                let Some(idx) = line.find("new_sdk_request(\"") else {
                    continue;
                };
                let rest = &line[idx + "new_sdk_request(\"".len()..];
                let action = rest
                    .split('"')
                    .next()
                    .expect("action string after new_sdk_request(\"");
                from_source.push(action.to_string());
            }
        }
        from_source
    }

    fn offset_limit_page_impls(src: &str) -> Vec<String> {
        let mut impls = Vec::new();
        let mut lines = src.lines().peekable();
        while let Some(line) = lines.next() {
            if !line.contains("OffsetLimitPage") {
                continue;
            }
            let mut header = line.to_string();
            while !header.contains('{') {
                let Some(next) = lines.next() else { break };
                header.push(' ');
                header.push_str(next.trim());
            }
            let mut body = String::new();
            let mut depth = header.chars().filter(|c| *c == '{').count() as i32
                - header.chars().filter(|c| *c == '}').count() as i32;
            while depth > 0 {
                let Some(next) = lines.next() else { break };
                body.push_str(next);
                body.push('\n');
                depth += next.chars().filter(|c| *c == '{').count() as i32;
                depth -= next.chars().filter(|c| *c == '}').count() as i32;
            }
            impls.push(body);
        }
        impls
    }

    /// api/*.rs 中所有 `new_sdk_request("…")` 的 Action，拼写错误时本表与源码对不上会失败。
    const API_ACTIONS: &[&str] = &[
        "BindSharedCNAME",
        "CreateAccelerationDomain",
        "CreateSharedCNAME",
        "DeleteAccelerationDomains",
        "DeleteSharedCNAME",
        "DescribeAccelerationDomains",
        "DescribeSharedCNAME",
        "ModifyAccelerationDomain",
        "ModifyAccelerationDomainStatuses",
        "ModifySharedCNAME",
        "CreateAliasDomain",
        "DeleteAliasDomain",
        "DescribeAliasDomains",
        "ModifyAliasDomain",
        "ModifyAliasDomainStatus",
        "DescribeDDoSAttackData",
        "DescribeDDoSAttackEvent",
        "DescribeDDoSAttackTopData",
        "DescribeOverviewL7Data",
        "DescribeTimingFunctionAnalysisData",
        "DescribeTimingL4Data",
        "DescribeTimingL7AnalysisData",
        "DescribeTimingL7CacheData",
        "DescribeTimingL7OriginPullData",
        "DescribeTopFunctionAnalysisData",
        "DescribeTopL7AnalysisData",
        "DescribeTopL7CacheData",
        "CreateSecurityAPIResource",
        "CreateSecurityAPIService",
        "DeleteSecurityAPIResource",
        "DeleteSecurityAPIService",
        "DescribeSecurityAPIResource",
        "DescribeSecurityAPIService",
        "ModifySecurityAPIResource",
        "ModifySecurityAPIService",
        "BindZoneToPlan",
        "CreatePlan",
        "CreatePlanForZone",
        "DescribeAvailablePlans",
        "DescribeBillingData",
        "DescribePlans",
        "DestroyPlan",
        "IncreasePlanQuota",
        "ModifyPlan",
        "RenewPlan",
        "UpgradePlan",
        "ApplyFreeCertificate",
        "CheckFreeCertificateVerification",
        "ModifyHostsCertificate",
        "CreatePrefetchTask",
        "CreatePurgeTask",
        "DescribeContentQuota",
        "DescribePrefetchOriginLimit",
        "DescribePrefetchTasks",
        "DescribePurgeTasks",
        "ModifyPrefetchOriginLimit",
        "CreateContentIdentifier",
        "DeleteContentIdentifier",
        "DescribeContentIdentifiers",
        "ModifyContentIdentifier",
        "CreateCustomizeErrorPage",
        "DeleteCustomErrorPage",
        "DescribeCustomErrorPages",
        "ModifyCustomErrorPage",
        "DescribeIPRegion",
        "CreateDnsRecord",
        "DeleteDnsRecords",
        "DescribeDnsRecords",
        "ModifyDnsRecords",
        "ModifyDnsRecordsStatus",
        "CreateEdgeKVNamespace",
        "DeleteEdgeKVNamespace",
        "DescribeEdgeKVNamespaces",
        "EdgeKVDelete",
        "EdgeKVGet",
        "EdgeKVList",
        "EdgeKVPut",
        "ModifyEdgeKVNamespace",
        "CreateFunction",
        "CreateFunctionReplica",
        "CreateFunctionRule",
        "DeleteFunction",
        "DeleteFunctionReplica",
        "DeleteFunctionRules",
        "DescribeFunctionComponentBindings",
        "DescribeFunctionReplicas",
        "DescribeFunctionRules",
        "DescribeFunctionRuntimeEnvironment",
        "DescribeFunctions",
        "HandleFunctionRuntimeEnvironment",
        "ModifyFunction",
        "ModifyFunctionComponentBindings",
        "ModifyFunctionReplica",
        "ModifyFunctionRule",
        "ModifyFunctionRulePriority",
        "CreateInferenceAPIToken",
        "CreateInferenceDomain",
        "CreateInferenceService",
        "DeleteInferenceAPIToken",
        "DescribeInferenceAPITokens",
        "DescribeInferenceDomains",
        "DescribeInferenceHardwareSpecifications",
        "DescribeInferenceServiceDeploymentLogs",
        "DescribeInferenceServiceDeploymentRecords",
        "DescribeInferenceServiceMonitorData",
        "DescribeInferenceServices",
        "ModifyInferenceService",
        "OperateInferenceDomain",
        "OperateInferenceService",
        "CreateL4Proxy",
        "CreateL4ProxyRules",
        "DeleteL4Proxy",
        "DeleteL4ProxyRules",
        "DescribeL4Proxy",
        "DescribeL4ProxyRules",
        "ModifyL4Proxy",
        "ModifyL4ProxyRules",
        "ModifyL4ProxyRulesStatus",
        "ModifyL4ProxyStatus",
        "CreateL7AccRules",
        "DeleteL7AccRules",
        "DescribeAvailableCustomActionsForRuleEngine",
        "DescribeL7AccRules",
        "DescribeL7AccSetting",
        "DescribeZoneCustomVariables",
        "ModifyL7AccRule",
        "ModifyL7AccRulePriority",
        "ModifyL7AccSetting",
        "ModifyZoneCustomVariables",
        "CreateApplicationProxy",
        "CreateApplicationProxyRule",
        "CreateRule",
        "DeleteApplicationProxy",
        "DeleteApplicationProxyRule",
        "DeleteRules",
        "DescribeApplicationProxies",
        "DescribeDefaultCertificates",
        "DescribeHostsSetting",
        "DescribeOriginProtection",
        "DescribeRules",
        "DescribeRulesSetting",
        "DescribeZoneSetting",
        "ModifyApplicationProxy",
        "ModifyApplicationProxyRule",
        "ModifyApplicationProxyRuleStatus",
        "ModifyApplicationProxyStatus",
        "ModifyRule",
        "ModifyZoneSetting",
        "CreateLoadBalancer",
        "CreateOriginGroup",
        "DeleteLoadBalancer",
        "DeleteOriginGroup",
        "DescribeLoadBalancerList",
        "DescribeOriginGroup",
        "DescribeOriginGroupHealthStatus",
        "ModifyLoadBalancer",
        "ModifyOriginGroup",
        "CreateCLSIndex",
        "CreateLogAnalysisDownloadTask",
        "CreateRealtimeLogDeliveryTask",
        "DeleteRealtimeLogDeliveryTask",
        "DescribeLogAnalysisDetail",
        "DescribeLogAnalysisDownloadTasks",
        "DescribeLogAnalysisStatistics",
        "DescribeRealtimeLogDeliveryTasks",
        "DownloadL4Logs",
        "DownloadL7Logs",
        "ModifyRealtimeLogDeliveryTask",
        "CreateJustInTimeTranscodeTemplate",
        "DeleteJustInTimeTranscodeTemplates",
        "DescribeJustInTimeTranscodeTemplates",
        "ConfirmMultiPathGatewayOriginACL",
        "CreateMultiPathGateway",
        "CreateMultiPathGatewayLine",
        "CreateMultiPathGatewaySecretKey",
        "DeleteMultiPathGateway",
        "DeleteMultiPathGatewayLine",
        "DescribeMultiPathGateway",
        "DescribeMultiPathGatewayLine",
        "DescribeMultiPathGatewayOriginACL",
        "DescribeMultiPathGatewayRegions",
        "DescribeMultiPathGatewaySecretKey",
        "DescribeMultiPathGateways",
        "ModifyMultiPathGateway",
        "ModifyMultiPathGatewayLine",
        "ModifyMultiPathGatewaySecretKey",
        "ModifyMultiPathGatewayStatus",
        "RefreshMultiPathGatewaySecretKey",
        "ConfirmOriginACLUpdate",
        "DescribeAvailableOriginACLFamily",
        "DescribeOriginACL",
        "DisableOriginACL",
        "EnableOriginACL",
        "ModifyOriginACL",
        "VerifyOwnership",
        "BindSecurityTemplateToEntity",
        "CreateCustomGroup",
        "CreateSecurityClientAttester",
        "CreateSecurityIPGroup",
        "CreateSecurityJSInjectionRule",
        "CreateWebSecurityTemplate",
        "DeleteCustomGroup",
        "DeleteSecurityClientAttester",
        "DeleteSecurityIPGroup",
        "DeleteSecurityJSInjectionRule",
        "DeleteWebSecurityTemplate",
        "DescribeCustomGroup",
        "DescribeCustomGroupReferences",
        "DescribeCustomGroups",
        "DescribeDDoSProtection",
        "DescribeIPGroupReferences",
        "DescribeSecurityClientAttester",
        "DescribeSecurityIPGroup",
        "DescribeSecurityIPGroupContent",
        "DescribeSecurityIPGroupInfo",
        "DescribeSecurityJSInjectionRule",
        "DescribeSecurityPolicy",
        "DescribeSecurityTemplateBindings",
        "DescribeWebSecurityTemplate",
        "DescribeWebSecurityTemplates",
        "ModifyCustomGroup",
        "ModifyDDoSProtection",
        "ModifySecurityClientAttester",
        "ModifySecurityIPGroup",
        "ModifySecurityJSInjectionRule",
        "ModifySecurityPolicy",
        "ModifyWebSecurityTemplate",
        "CreateConfigGroupVersion",
        "DeployConfigGroupVersion",
        "DescribeConfigGroupVersionDetail",
        "DescribeConfigGroupVersions",
        "DescribeDeployHistory",
        "DescribeEnvironments",
        "DummyParseZoneFullConfig",
        "ModifyZoneWorkMode",
        "CheckCnameStatus",
        "CreateZone",
        "DeleteZone",
        "DescribeIdentifications",
        "DescribeZoneConfigImportResult",
        "DescribeZones",
        "ExportZoneConfig",
        "IdentifyZone",
        "ImportZoneConfig",
        "ModifyZone",
        "ModifyZoneStatus",
    ];

    const API_SOURCES: &[&str] = &[
        include_str!("api/acceleration_domain.rs"),
        include_str!("api/alias_domain.rs"),
        include_str!("api/analytics.rs"),
        include_str!("api/api_protection.rs"),
        include_str!("api/billing.rs"),
        include_str!("api/certificate.rs"),
        include_str!("api/content.rs"),
        include_str!("api/content_identifier.rs"),
        include_str!("api/custom_error_page.rs"),
        include_str!("api/diagnostic.rs"),
        include_str!("api/dns.rs"),
        include_str!("api/edge_kv.rs"),
        include_str!("api/function.rs"),
        include_str!("api/inference.rs"),
        include_str!("api/l4_proxy.rs"),
        include_str!("api/l7_acc.rs"),
        include_str!("api/legacy.rs"),
        include_str!("api/load_balancer.rs"),
        include_str!("api/log.rs"),
        include_str!("api/media.rs"),
        include_str!("api/multipath_gateway.rs"),
        include_str!("api/origin_acl.rs"),
        include_str!("api/ownership.rs"),
        include_str!("api/security.rs"),
        include_str!("api/version.rs"),
        include_str!("api/zone.rs"),
    ];

    #[test]
    fn all_api_actions_build_envelope() {
        assert_eq!(API_ACTIONS.len(), 246);
        for action in API_ACTIONS {
            let req = new_sdk_request(action, serde_json::json!({}));
            assert_eq!(&req.action(), action);
            assert_eq!(req.service(), SERVICE_NAME);
            assert_eq!(req.version(), API_VERSION);
            assert!(
                req.region().is_none(),
                "{action}: region must stay unset until Client::execute"
            );
        }
        assert_eq!(SERVICE_NAME, "teo");
        assert_eq!(API_VERSION, "2022-09-01");
    }

    #[test]
    fn api_action_literals_match_registry() {
        let from_source = collect_actions_from_sources(API_SOURCES);
        let expected: Vec<String> = API_ACTIONS.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(
            from_source, expected,
            "api Action 字面量与 API_ACTIONS 不一致，请同步更新"
        );
    }

    #[test]
    fn offset_limit_page_impls_bind_total_count_and_list_len() {
        let src = include_str!("paginate.rs");
        let impls = offset_limit_page_impls(src);
        assert!(!impls.is_empty(), "paginate.rs 应包含 OffsetLimitPage 实现");
        for (idx, body) in impls.iter().enumerate() {
            assert!(
                body.contains("self.total")
                    || body.contains("total_count")
                    || body.contains("total_number")
                    || body.contains("None"),
                "第 {idx} 个 OffsetLimitPage 应读取总数，或在总数未知时返回 None"
            );
            assert!(
                body.contains(".len()"),
                "第 {idx} 个 OffsetLimitPage 的 page_item_count 应统计列表长度"
            );
        }
    }

    #[test]
    fn describe_zones_pagination_uses_official_fields() {
        use tencent_cloud_common::{OffsetLimitPage, OffsetLimitRequest};

        let mut req = DescribeZonesRequest::builder()
            .offset(10u64)
            .limit(20u64)
            .build();
        assert_eq!(req.pagination_offset(), 10);
        assert_eq!(req.pagination_limit(), Some(20));
        req.set_pagination_offset(30);
        req.set_pagination_limit(40);
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["Offset"], 30);
        assert_eq!(body["Limit"], 40);

        let resp: DescribeZonesResponse = serde_json::from_str(
            r#"{"TotalCount":2,"Zones":[{"ZoneId":"zone-1"},{"ZoneId":"zone-2"}]}"#,
        )
        .unwrap();
        assert_eq!(resp.page_total_count(), Some(2));
        assert_eq!(resp.page_item_count(), 2);
    }

    #[test]
    fn secret_fields_redact_debug_and_keep_official_json() {
        let auth = AuthenticationParameters::builder()
            .secret_key("primary-auth-key")
            .backup_secret_key("backup-auth-key")
            .build();
        let auth_json = serde_json::to_value(&auth).unwrap();
        assert_eq!(auth_json["SecretKey"], "primary-auth-key");
        assert_eq!(auth_json["BackupSecretKey"], "backup-auth-key");
        assert_eq!(auth.secret_key(), Some("primary-auth-key"));
        assert_eq!(auth.backup_secret_key(), Some("backup-auth-key"));
        let auth_debug = format!("{auth:?}");
        assert!(!auth_debug.contains("primary-auth-key"));
        assert!(!auth_debug.contains("backup-auth-key"));

        let origin = OriginPrivateParameters::builder()
            .secret_access_key("origin-secret")
            .build();
        let origin_json = serde_json::to_value(&origin).unwrap();
        assert_eq!(origin_json["SecretAccessKey"], "origin-secret");
        let origin_debug = format!("{origin:?}");
        assert!(!origin_debug.contains("origin-secret"));

        let described: DescribeMultiPathGatewaySecretKeyResponse =
            serde_json::from_str(r#"{"SecretKey":"gateway-secret"}"#).unwrap();
        assert_eq!(described.secret_key(), Some("gateway-secret"));
        let described_debug = format!("{described:?}");
        assert!(!described_debug.contains("gateway-secret"));
    }

    #[test]
    fn public_models_are_non_exhaustive() {
        let sources: &[(&str, &str)] = &[
            (
                "models/acceleration_domain.rs",
                include_str!("models/acceleration_domain.rs"),
            ),
            (
                "models/alias_domain.rs",
                include_str!("models/alias_domain.rs"),
            ),
            ("models/analytics.rs", include_str!("models/analytics.rs")),
            (
                "models/api_protection.rs",
                include_str!("models/api_protection.rs"),
            ),
            ("models/billing.rs", include_str!("models/billing.rs")),
            (
                "models/certificate.rs",
                include_str!("models/certificate.rs"),
            ),
            ("models/common.rs", include_str!("models/common.rs")),
            ("models/content.rs", include_str!("models/content.rs")),
            (
                "models/content_identifier.rs",
                include_str!("models/content_identifier.rs"),
            ),
            (
                "models/custom_error_page.rs",
                include_str!("models/custom_error_page.rs"),
            ),
            ("models/diagnostic.rs", include_str!("models/diagnostic.rs")),
            ("models/dns.rs", include_str!("models/dns.rs")),
            ("models/edge_kv.rs", include_str!("models/edge_kv.rs")),
            ("models/function.rs", include_str!("models/function.rs")),
            ("models/inference.rs", include_str!("models/inference.rs")),
            ("models/l4_proxy.rs", include_str!("models/l4_proxy.rs")),
            ("models/l7_acc.rs", include_str!("models/l7_acc.rs")),
            ("models/legacy.rs", include_str!("models/legacy.rs")),
            (
                "models/load_balancer.rs",
                include_str!("models/load_balancer.rs"),
            ),
            ("models/log.rs", include_str!("models/log.rs")),
            ("models/media.rs", include_str!("models/media.rs")),
            (
                "models/multipath_gateway.rs",
                include_str!("models/multipath_gateway.rs"),
            ),
            ("models/origin_acl.rs", include_str!("models/origin_acl.rs")),
            ("models/ownership.rs", include_str!("models/ownership.rs")),
            ("models/security.rs", include_str!("models/security.rs")),
            ("models/version.rs", include_str!("models/version.rs")),
            ("models/zone.rs", include_str!("models/zone.rs")),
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
