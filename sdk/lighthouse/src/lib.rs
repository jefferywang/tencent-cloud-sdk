//! # 腾讯云轻量应用服务器（Lighthouse）Rust SDK
//!
//! 本 crate 提供了腾讯云 [轻量应用服务器 Lighthouse](https://cloud.tencent.com/document/product/1207)
//! 的 Rust 客户端封装。接口版本固定为 `2020-03-24`，走云 API 3.0（TC3）。
//!
//! 接口清单见：<https://cloud.tencent.com/document/product/1207/47579>
//!
//! ## Region 设计说明
//!
//! Lighthouse 资源按地域隔离，公共参数 `Region` 为必填：
//!
//! - 创建 [`LighthouseClient`] 时传入业务 [`Region`]，SDK 会注入每次请求
//! - 默认接入就近域名 `lighthouse.tencentcloudapi.com`
//! - 锁定地域节点时使用 [`LighthouseClient::new_with_region`]
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_lighthouse::{LighthouseClient, Credential, DescribeInstancesRequest, Region};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = LighthouseClient::new(credential, Region::Guangzhou)?;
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
//! - **自定义构造**：通过 [`LighthouseClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`LighthouseClient::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`LighthouseClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`LighthouseClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`LighthouseClient`] 的凭证热更新说明。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`LighthouseClient`]。
//!
//! ## 接口分类（与官方概览一致）
//!
//! 源码按 [API 概览](https://cloud.tencent.com/document/product/1207/47579) 分组拆分到 `api/` 与 `models/`：
//! 镜像、备份点、防火墙、快照、密钥、实例、云联网、云硬盘、询价、使用场景、套餐、
//! Docker、配额、地域、MCP 等。对外类型与方法仍从 crate 根路径导出。
//!
//! ## Feature Flags
//!
//! - `rustls`（默认）：使用 `rustls` 作为 TLS 后端。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - `tracing`：透传 `tencent-cloud-common`，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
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

/// Lighthouse 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type LighthouseClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// Lighthouse 接口版本，固定值 `"2020-03-24"`。
pub(crate) const API_VERSION: &str = "2020-03-24";

/// 腾讯云 Lighthouse service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "lighthouse";

/// 构造一个 lighthouse 服务的 [`SdkRequest`]，自动填充 service/version。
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
            std::any::TypeId::of::<LighthouseClient>(),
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
        assert_eq!(req.service(), "lighthouse");
        assert_eq!(req.version(), "2020-03-24");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
    }

    #[test]
    fn bind_request_region_sets_business_region() {
        let mut req = new_sdk_request(
            "StartInstances",
            StartInstancesRequest::builder()
                .instance_ids(vec!["lhins-xxxxxxxx".into()])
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
            .instance_ids(vec!["lhins-a".into(), "lhins-b".into()])
            .build();
        let envelope = new_sdk_request("StartInstances", req);
        let body = serde_json::to_value(envelope.payload().as_ref().unwrap()).unwrap();
        assert_eq!(
            body["InstanceIds"],
            serde_json::json!(["lhins-a", "lhins-b"])
        );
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
            r#"{"TotalCount":1,"InstanceSet":[{"InstanceId":"lhins-1"}],"FutureField":true}"#,
        )
        .unwrap();
        assert_eq!(extra.total_count, 1);
        assert_eq!(
            extra.instance_set[0].instance_id.as_deref(),
            Some("lhins-1")
        );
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
    fn nested_filter_supports_builder() {
        let filter = Filter::builder()
            .name("instance-name")
            .values(vec!["demo".to_string()])
            .build();
        assert_eq!(filter.name.as_deref(), Some("instance-name"));
        assert_eq!(
            filter.values.as_deref(),
            Some(["demo".to_string()].as_slice())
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
        "ApplyDiskBackup",
        "CreateDiskBackup",
        "DeleteDiskBackups",
        "DescribeDiskBackups",
        "DescribeDiskBackupsDeniedActions",
        "ModifyDiskBackupsAttribute",
        "DescribeBlueprintBundles",
        "DescribeBundleDiscount",
        "DescribeBundles",
        "AttachCcn",
        "DescribeCcnAttachedInstances",
        "DetachCcn",
        "ResetAttachCcn",
        "AttachDisks",
        "CreateDisks",
        "DescribeDiskConfigs",
        "DescribeDiskDiscount",
        "DescribeDisks",
        "DescribeDisksDeniedActions",
        "DescribeDisksReturnable",
        "DetachDisks",
        "InquirePriceCreateDisks",
        "InquirePriceRenewDisks",
        "IsolateDisks",
        "ModifyDisksAttribute",
        "ModifyDisksBackupQuota",
        "ModifyDisksRenewFlag",
        "RenewDisks",
        "ResizeDisks",
        "TerminateDisks",
        "DescribeDockerActivities",
        "DescribeDockerContainerConfiguration",
        "DescribeDockerContainerDetail",
        "DescribeDockerContainers",
        "ModifyDockerContainer",
        "RemoveDockerContainers",
        "RenameDockerContainer",
        "RerunDockerContainer",
        "RestartDockerContainers",
        "RunDockerContainers",
        "StartDockerContainers",
        "StopDockerContainers",
        "ApplyFirewallTemplate",
        "CreateFirewallRules",
        "CreateFirewallTemplate",
        "CreateFirewallTemplateRules",
        "DeleteFirewallRules",
        "DeleteFirewallTemplate",
        "DeleteFirewallTemplateRules",
        "DescribeFirewallRules",
        "DescribeFirewallRulesTemplate",
        "DescribeFirewallTemplateApplyRecords",
        "DescribeFirewallTemplateQuota",
        "DescribeFirewallTemplateRuleQuota",
        "DescribeFirewallTemplateRules",
        "DescribeFirewallTemplates",
        "ModifyFirewallRuleDescription",
        "ModifyFirewallRules",
        "ModifyFirewallTemplate",
        "ReplaceFirewallTemplateRule",
        "ResetFirewallTemplateRules",
        "CancelShareBlueprintAcrossAccounts",
        "CreateBlueprint",
        "DeleteBlueprints",
        "DescribeBlueprintInstances",
        "DescribeBlueprints",
        "DescribeBlueprintsShareAcrossAccountInfos",
        "DescribeImagesToShare",
        "InquirePriceCreateBlueprint",
        "ModifyBlueprintAttribute",
        "ModifyImageSharePermission",
        "ShareBlueprintAcrossAccounts",
        "SyncBlueprint",
        "CreateInstances",
        "DescribeInstanceVncUrl",
        "DescribeInstances",
        "DescribeInstancesDeniedActions",
        "DescribeInstancesDiskNum",
        "DescribeInstancesReturnable",
        "DescribeInstancesTrafficPackages",
        "DescribeModifyInstanceBundles",
        "DescribeResetInstanceBlueprints",
        "IsolateInstances",
        "ModifyInstancesAttribute",
        "ModifyInstancesBundle",
        "ModifyInstancesRenewFlag",
        "RebootInstances",
        "RenewInstances",
        "ResetInstance",
        "ResetInstancesPassword",
        "StartInstances",
        "StopInstances",
        "TerminateInstances",
        "AssociateInstancesKeyPairs",
        "CreateKeyPair",
        "DeleteKeyPairs",
        "DescribeKeyPairs",
        "DisassociateInstancesKeyPairs",
        "ImportKeyPair",
        "CreateMcpServer",
        "DescribeMcpServerTemplates",
        "DescribeMcpServers",
        "ModifyMcpServer",
        "RemoveMcpServers",
        "RestartMcpServers",
        "StartMcpServers",
        "StopMcpServers",
        "InquirePriceCreateInstances",
        "InquirePriceRenewInstances",
        "DescribeGeneralResourceQuotas",
        "DescribeRegions",
        "DescribeZones",
        "DescribeAllScenes",
        "DescribeScenes",
        "ApplyInstanceSnapshot",
        "CreateInstanceSnapshot",
        "DeleteSnapshots",
        "DescribeSnapshots",
        "DescribeSnapshotsDeniedActions",
        "ModifySnapshotAttribute",
    ];

    const API_SOURCES: &[&str] = &[
        include_str!("api/backup.rs"),
        include_str!("api/bundle.rs"),
        include_str!("api/ccn.rs"),
        include_str!("api/disk.rs"),
        include_str!("api/docker.rs"),
        include_str!("api/firewall.rs"),
        include_str!("api/image.rs"),
        include_str!("api/instance.rs"),
        include_str!("api/keypair.rs"),
        include_str!("api/mcp.rs"),
        include_str!("api/other.rs"),
        include_str!("api/quota.rs"),
        include_str!("api/region.rs"),
        include_str!("api/scene.rs"),
        include_str!("api/snapshot.rs"),
    ];

    #[test]
    fn all_api_actions_build_envelope() {
        assert_eq!(API_ACTIONS.len(), 120);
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
        assert_eq!(SERVICE_NAME, "lighthouse");
        assert_eq!(API_VERSION, "2020-03-24");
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
        use tencent_cloud_common::{OffsetLimitPage, OffsetLimitRequest};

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
            r#"{"TotalCount":2,"InstanceSet":[{"InstanceId":"lhins-1"},{"InstanceId":"lhins-2"}]}"#,
        )
        .unwrap();
        assert_eq!(resp.page_total_count(), Some(2));
        assert_eq!(resp.page_item_count(), 2);
    }

    #[test]
    fn acronym_fields_keep_official_json_names() {
        let instance: Instance = serde_json::from_str(
            r#"{"PublicIpv6Addresses":["2402:4e00::2"],"SupportIpv6Detail":{"IsSupport":true}}"#,
        )
        .unwrap();
        assert_eq!(
            instance.public_ipv6_addresses,
            vec!["2402:4e00::2".to_string()]
        );
        assert_eq!(instance.support_ipv6_detail.unwrap().is_support, Some(true));

        let rule = FirewallRule::builder().ipv6_cidr_block("::/0").build();
        let body = serde_json::to_value(&rule).unwrap();
        assert_eq!(body["Ipv6CidrBlock"], "::/0");
        assert!(body.get("IPv6CidrBlock").is_none());
    }

    #[test]
    fn public_models_are_non_exhaustive() {
        let sources: &[(&str, &str)] = &[
            ("models/backup.rs", include_str!("models/backup.rs")),
            ("models/bundle.rs", include_str!("models/bundle.rs")),
            ("models/ccn.rs", include_str!("models/ccn.rs")),
            ("models/common.rs", include_str!("models/common.rs")),
            ("models/disk.rs", include_str!("models/disk.rs")),
            ("models/docker.rs", include_str!("models/docker.rs")),
            ("models/firewall.rs", include_str!("models/firewall.rs")),
            ("models/image.rs", include_str!("models/image.rs")),
            ("models/instance.rs", include_str!("models/instance.rs")),
            ("models/keypair.rs", include_str!("models/keypair.rs")),
            ("models/mcp.rs", include_str!("models/mcp.rs")),
            ("models/other.rs", include_str!("models/other.rs")),
            ("models/quota.rs", include_str!("models/quota.rs")),
            ("models/region.rs", include_str!("models/region.rs")),
            ("models/scene.rs", include_str!("models/scene.rs")),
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
