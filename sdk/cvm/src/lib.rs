//! # 腾讯云云服务器（CVM）Rust SDK
//!
//! 本 crate 提供了腾讯云 [云服务器 CVM](https://cloud.tencent.com/document/product/213)
//! 的 Rust 客户端封装。接口版本固定为 `2017-03-12`，走云 API 3.0（TC3）。
//!
//! 接口清单见：<https://cloud.tencent.com/document/product/213/15689>
//!
//! ## Region 设计说明
//!
//! CVM 资源按地域隔离，公共参数 `Region` 为必填：
//!
//! - 创建 [`CvmClient`] 时传入业务 [`Region`]，SDK 会注入每次请求
//! - 默认接入就近域名 `cvm.tencentcloudapi.com`（仅非金融区）
//! - 锁定地域节点或访问金融区时使用 [`CvmClient::new_with_region`]
//!
//! 请求结构见：<https://cloud.tencent.com/document/product/213/15691>
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_cvm::{CvmClient, Credential, DescribeInstancesRequest, Region};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = CvmClient::new(credential, Region::Guangzhou)?;
//!     let resp = client
//!         .describe_instances(DescribeInstancesRequest::builder().limit(20u64).build())
//!         .await?;
//!     println!("RequestId: {}, total={}", resp.request_id(), resp.total_count);
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`CvmClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`CvmClient::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`CvmClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`CvmClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`CvmClient`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **敏感字段**：实例登录密码、救援模式密码、BMC 密码、`UserData` 使用 [`secrecy::SecretString`]，`Debug` 不会输出明文。读取明文时调用对应的暴露方法，或 [`secrecy::ExposeSecret::expose_secret`]。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`CvmClient`]。
//!
//! ## 接口分类（与官方概览一致）
//!
//! 源码按 [API 概览](https://cloud.tencent.com/document/product/213/15689) 分组拆分到 `api/` 与 `models/`：
//! 地域、实例、专用宿主机（CDH）、云托付物理服务器（CHC）、置放群组、镜像、密钥、安全组、
//! 网络、实例启动模板、维修任务、高性能计算集群等。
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

/// CVM 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type CvmClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// CVM 接口版本，固定值 `"2017-03-12"`。
pub(crate) const API_VERSION: &str = "2017-03-12";

/// 腾讯云 CVM service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "cvm";

/// 构造一个 cvm 服务的 [`SdkRequest`]，自动填充 service/version。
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
            std::any::TypeId::of::<CvmClient>(),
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
            "DescribeInstances",
            DescribeInstancesRequest::builder().limit(20u64).build(),
        );
        assert_eq!(req.action(), "DescribeInstances");
        assert_eq!(req.service(), "cvm");
        assert_eq!(req.version(), "2017-03-12");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
        assert!(!*req.retryable());
    }

    #[test]
    fn run_instances_sets_retryable_when_client_token_present() {
        let without_token = new_sdk_request("RunInstances", RunInstancesRequest::builder().build())
            .with_client_token_retry();
        assert!(!*without_token.retryable());

        let with_token = new_sdk_request(
            "RunInstances",
            RunInstancesRequest::builder().client_token("tok").build(),
        )
        .with_client_token_retry();
        assert!(*with_token.retryable());
    }

    #[test]
    fn bind_request_region_sets_business_region() {
        let mut req = new_sdk_request(
            "StartInstances",
            StartInstancesRequest::builder()
                .instance_ids(vec!["ins-xxxxxxxx".into()])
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
    fn start_instances_request_required_fields_serialize() {
        let req = StartInstancesRequest::builder()
            .instance_ids(vec!["ins-a".into(), "ins-b".into()])
            .build();
        let envelope = new_sdk_request("StartInstances", req);
        let body = serde_json::to_value(envelope.payload().as_ref().unwrap()).unwrap();
        assert_eq!(body["InstanceIds"], serde_json::json!(["ins-a", "ins-b"]));
    }

    #[test]
    fn describe_instances_response_treats_missing_and_null_lists_as_empty() {
        let missing: DescribeInstancesResponse = serde_json::from_str("{}").unwrap();
        assert_eq!(missing.total_count, 0);
        assert!(missing.instance_set.is_empty());

        let nulls: DescribeInstancesResponse =
            serde_json::from_str(r#"{"TotalCount":null,"InstanceSet":null}"#).unwrap();
        assert_eq!(nulls.total_count, 0);
        assert!(nulls.instance_set.is_empty());

        let extra: DescribeInstancesResponse = serde_json::from_str(
            r#"{"TotalCount":1,"InstanceSet":[{"InstanceId":"ins-1"}],"FutureField":true}"#,
        )
        .unwrap();
        assert_eq!(extra.total_count, 1);
        assert_eq!(extra.instance_set[0].instance_id.as_deref(), Some("ins-1"));
    }

    #[test]
    fn describe_instances_pages_keeps_request_pagination() {
        let client = Client::new(
            tencent_cloud_common::Credential::new("id", "key"),
            tencent_cloud_common::Region::Guangzhou,
        )
        .unwrap();
        let request = DescribeInstancesRequest::builder().limit(20u64).build();
        let _pages = client.describe_instances_pages(request);
    }

    #[test]
    fn nested_filter_and_data_disk_support_builder() {
        let filter = Filter::builder()
            .name("zone")
            .values(vec!["ap-guangzhou-6".to_string()])
            .build();
        assert_eq!(filter.name.as_deref(), Some("zone"));
        assert_eq!(
            filter.values.as_deref(),
            Some(["ap-guangzhou-6".to_string()].as_slice())
        );

        let disk = DataDisk::builder()
            .disk_size(50)
            .disk_type("CLOUD_PREMIUM")
            .build();
        assert_eq!(disk.disk_size, Some(50));
        assert_eq!(disk.disk_type.as_deref(), Some("CLOUD_PREMIUM"));
    }

    #[test]
    fn acronym_fields_keep_official_json_names() {
        let accessible = InternetAccessible::builder()
            .ipv4_address_type("WanIP")
            .ipv6_address_type("EIPv6")
            .anti_ddos_package_id("bgp-xxxxx")
            .build();
        let body = serde_json::to_value(&accessible).unwrap();
        assert_eq!(body["IPv4AddressType"], "WanIP");
        assert_eq!(body["IPv6AddressType"], "EIPv6");
        assert_eq!(body["AntiDDoSPackageId"], "bgp-xxxxx");
        assert!(body.get("Ipv4AddressType").is_none());
        assert!(body.get("AntiDdosPackageId").is_none());

        let instance: Instance = serde_json::from_str(
            r#"{"IPv6Addresses":["2402:4e00::1"],"PublicIPv6Addresses":["2402:4e00::2"]}"#,
        )
        .unwrap();
        assert_eq!(instance.ipv6_addresses, vec!["2402:4e00::1".to_string()]);
        assert_eq!(
            instance.public_ipv6_addresses,
            vec!["2402:4e00::2".to_string()]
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
        "AllocateHosts",
        "DescribeHosts",
        "InquiryPriceRenewHosts",
        "ModifyHostsAttribute",
        "RenewHosts",
        "ConfigureChcAssistVpc",
        "ConfigureChcDeployVpc",
        "DescribeChcDeniedActions",
        "DescribeChcHosts",
        "DescribeChcImportTask",
        "ImportChcHosts",
        "ModifyChcAttribute",
        "ModifyChcNetworkMode",
        "RemoveChcAssistVpc",
        "RemoveChcDeployVpc",
        "CreateHpcCluster",
        "DeleteHpcClusters",
        "DescribeHpcClusters",
        "ModifyHpcClusterAttribute",
        "ConvertOperatingSystems",
        "CreateImage",
        "DeleteImages",
        "DescribeImageFromFamily",
        "DescribeImageQuota",
        "DescribeImageSharePermission",
        "DescribeImages",
        "DescribeImportImageOs",
        "ExportImages",
        "ImportImage",
        "ModifyImageAttribute",
        "ModifyImageSharePermission",
        "SyncImages",
        "DeleteInstancesActionTimer",
        "DescribeAccountQuota",
        "DescribeInstanceFamilyConfigs",
        "DescribeInstanceTypeConfigs",
        "DescribeInstanceVncUrl",
        "DescribeInstances",
        "DescribeInstancesActionTimer",
        "DescribeInstancesAttributes",
        "DescribeInstancesModification",
        "DescribeInstancesOperationLimit",
        "DescribeInstancesStatus",
        "DescribeResourcePoolPackInstances",
        "DescribeResourcePoolPackTypeConfigs",
        "DescribeResourcePoolPacks",
        "DescribeZoneInstanceConfigInfos",
        "EnterRescueMode",
        "ExitRescueMode",
        "ImportInstancesActionTimer",
        "InquirePricePurchaseResourcePoolPacks",
        "InquiryPriceModifyInstancesChargeType",
        "InquiryPriceRenewInstances",
        "InquiryPriceResetInstance",
        "InquiryPriceResetInstancesType",
        "InquiryPriceResizeInstanceDisks",
        "InquiryPriceRunInstances",
        "InquiryPriceTerminateInstances",
        "ModifyInstanceDiskType",
        "ModifyInstancesAttribute",
        "ModifyInstancesChargeType",
        "ModifyInstancesDisasterRecoverGroup",
        "ModifyInstancesProject",
        "ModifyInstancesRenewFlag",
        "ProgramFpgaImage",
        "PurchaseResourcePoolPacks",
        "RebootInstances",
        "RenewInstances",
        "ResetInstance",
        "ResetInstancesPassword",
        "ResetInstancesType",
        "ResizeInstanceDisks",
        "RunInstances",
        "StartInstances",
        "StopInstances",
        "TerminateInstances",
        "TerminateResourcePoolPacks",
        "AssociateInstancesKeyPairs",
        "CreateKeyPair",
        "DeleteKeyPairs",
        "DescribeKeyPairs",
        "DisassociateInstancesKeyPairs",
        "ImportKeyPair",
        "ModifyKeyPairAttribute",
        "CreateLaunchTemplate",
        "CreateLaunchTemplateVersion",
        "DeleteLaunchTemplate",
        "DeleteLaunchTemplateVersions",
        "DescribeLaunchTemplateVersions",
        "DescribeLaunchTemplates",
        "ModifyLaunchTemplateDefaultVersion",
        "DescribeInstanceInternetBandwidthConfigs",
        "DescribeInternetChargeTypeConfigs",
        "InquiryPriceResetInstancesInternetMaxBandwidth",
        "ModifyInstancesVpcAttribute",
        "ResetInstancesInternetMaxBandwidth",
        "CreateDisasterRecoverGroup",
        "DeleteDisasterRecoverGroups",
        "DeleteInstancesDisasterRecoverGroups",
        "DescribeDisasterRecoverGroupQuota",
        "DescribeDisasterRecoverGroups",
        "ModifyDisasterRecoverGroupAttribute",
        "DescribeRegions",
        "DescribeZones",
        "DescribeTaskInfo",
        "RepairTaskControl",
        "AssociateSecurityGroups",
        "DisassociateSecurityGroups",
    ];

    const API_SOURCES: &[&str] = &[
        include_str!("api/cdh.rs"),
        include_str!("api/chc.rs"),
        include_str!("api/hpc.rs"),
        include_str!("api/image.rs"),
        include_str!("api/instance.rs"),
        include_str!("api/keypair.rs"),
        include_str!("api/launch_template.rs"),
        include_str!("api/network.rs"),
        include_str!("api/placement.rs"),
        include_str!("api/region.rs"),
        include_str!("api/repair.rs"),
        include_str!("api/security_group.rs"),
    ];

    #[test]
    fn all_api_actions_build_envelope() {
        assert_eq!(API_ACTIONS.len(), 108);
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
        assert_eq!(SERVICE_NAME, "cvm");
        assert_eq!(API_VERSION, "2017-03-12");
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
    fn describe_instances_pagination_uses_official_fields() {
        use tencent_cloud_common::{OffsetLimitPage, OffsetLimitRequest, TokenPage, TokenRequest};

        let mut req = DescribeInstancesRequest::builder()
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

        let resp: DescribeInstancesResponse = serde_json::from_str(
            r#"{"TotalCount":2,"InstanceSet":[{"InstanceId":"ins-1"},{"InstanceId":"ins-2"}]}"#,
        )
        .unwrap();
        assert_eq!(resp.page_total_count(), Some(2));
        assert_eq!(resp.page_item_count(), 2);

        let mut token_req = DescribeResourcePoolPacksRequest::builder()
            .next_token("tok-1")
            .build();
        assert_eq!(token_req.pagination_token(), Some("tok-1"));
        token_req.set_pagination_token(Some("tok-2".into()));
        let body = serde_json::to_value(&token_req).unwrap();
        assert_eq!(body["NextToken"], "tok-2");

        let token_resp: DescribeResourcePoolPacksResponse =
            serde_json::from_str(r#"{"DedicatedResourcePackSet":[{}],"NextToken":"tok-next"}"#)
                .unwrap();
        assert_eq!(token_resp.page_next_token(), Some("tok-next"));
        assert_eq!(token_resp.dedicated_resource_pack_set.len(), 1);
    }

    #[test]
    fn secret_fields_redact_debug_and_keep_official_json() {
        let login = LoginSettings::builder()
            .password("CvmLoginPassword!")
            .build();
        let login_json = serde_json::to_value(&login).unwrap();
        assert_eq!(login_json["Password"], "CvmLoginPassword!");
        assert_eq!(login.password(), Some("CvmLoginPassword!"));
        let login_debug = format!("{login:?}");
        assert!(!login_debug.contains("CvmLoginPassword!"));

        let reset = ResetInstancesPasswordRequest::builder()
            .instance_ids(vec!["ins-xxxxxxxx".into()])
            .password("CvmResetPassword!")
            .build();
        let reset_json = serde_json::to_value(&reset).unwrap();
        assert_eq!(reset_json["Password"], "CvmResetPassword!");
        assert_eq!(reset.password(), "CvmResetPassword!");
        let reset_debug = format!("{reset:?}");
        assert!(!reset_debug.contains("CvmResetPassword!"));

        let rescue = EnterRescueModeRequest::builder()
            .instance_id("ins-xxxxxxxx")
            .password("CvmRescuePassword!")
            .build();
        let rescue_json = serde_json::to_value(&rescue).unwrap();
        assert_eq!(rescue_json["Password"], "CvmRescuePassword!");
        assert_eq!(rescue.password(), "CvmRescuePassword!");
        let rescue_debug = format!("{rescue:?}");
        assert!(!rescue_debug.contains("CvmRescuePassword!"));

        let run = RunInstancesRequest::builder()
            .user_data("IyEvYmluL2Jhc2gKZWNobyBoZWxsbw==")
            .build();
        let run_json = serde_json::to_value(&run).unwrap();
        assert_eq!(run_json["UserData"], "IyEvYmluL2Jhc2gKZWNobyBoZWxsbw==");
        assert_eq!(run.user_data(), Some("IyEvYmluL2Jhc2gKZWNobyBoZWxsbw=="));
        let run_debug = format!("{run:?}");
        assert!(!run_debug.contains("IyEvYmluL2Jhc2gKZWNobyBoZWxsbw=="));

        let attr: Attribute =
            serde_json::from_str(r#"{"UserData":"IyEvYmluL2Jhc2gKZWNobyBoZWxsbw=="}"#).unwrap();
        assert_eq!(attr.user_data(), Some("IyEvYmluL2Jhc2gKZWNobyBoZWxsbw=="));
        let attr_debug = format!("{attr:?}");
        assert!(!attr_debug.contains("IyEvYmluL2Jhc2gKZWNobyBoZWxsbw=="));

        let chc = ImportChcHost::builder().password("CvmBmcPassword!").build();
        let chc_json = serde_json::to_value(&chc).unwrap();
        assert_eq!(chc_json["Password"], "CvmBmcPassword!");
        assert_eq!(chc.password(), Some("CvmBmcPassword!"));
        let chc_debug = format!("{chc:?}");
        assert!(!chc_debug.contains("CvmBmcPassword!"));
    }

    #[test]
    fn public_models_are_non_exhaustive() {
        let sources: &[(&str, &str)] = &[
            ("models/cdh.rs", include_str!("models/cdh.rs")),
            ("models/chc.rs", include_str!("models/chc.rs")),
            ("models/common.rs", include_str!("models/common.rs")),
            ("models/hpc.rs", include_str!("models/hpc.rs")),
            ("models/image.rs", include_str!("models/image.rs")),
            ("models/instance.rs", include_str!("models/instance.rs")),
            ("models/keypair.rs", include_str!("models/keypair.rs")),
            (
                "models/launch_template.rs",
                include_str!("models/launch_template.rs"),
            ),
            ("models/network.rs", include_str!("models/network.rs")),
            ("models/placement.rs", include_str!("models/placement.rs")),
            ("models/region.rs", include_str!("models/region.rs")),
            ("models/repair.rs", include_str!("models/repair.rs")),
            (
                "models/security_group.rs",
                include_str!("models/security_group.rs"),
            ),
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
