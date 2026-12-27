//! # 腾讯云容器服务（TKE）Rust SDK
//!
//! 本 crate 提供了腾讯云 [容器服务 TKE](https://cloud.tencent.com/document/product/457)
//! 的 Rust 客户端封装。接口版本固定为 `2018-05-25`，走云 API 3.0（TC3）。
//!
//! 接口清单见：<https://cloud.tencent.com/document/product/457/31853>
//!
//! ## Region 设计说明
//!
//! TKE 资源按地域隔离，公共参数 `Region` 为必填：
//!
//! - 创建 [`TkeClient`] 时传入业务 [`Region`]，SDK 会注入每次请求
//! - 默认接入就近域名 `tke.tencentcloudapi.com`
//! - 锁定地域节点时使用 [`TkeClient::new_with_region`]
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_tke::{TkeClient, Credential, DescribeClustersRequest, Region};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = TkeClient::new(credential, Region::Guangzhou)?;
//!     let resp = client
//!         .describe_clusters(DescribeClustersRequest::builder().limit(20u64).build())
//!         .await?;
//!     println!("RequestId: {}, total={}", resp.request_id(), resp.total_count);
//!     Ok(())
//! }
//! ```
//!
//! ## 接口分类（与官方概览一致）
//!
//! 源码按 [API 概览](https://cloud.tencent.com/document/product/457/31853) 分组拆分到 `api/` 与 `models/`：
//! 集群巡检、弹性集群、资源预留券、弹性容器实例、集群、注册节点、Addon、网络、节点、
//! 节点池、边缘计算集群、应用市场、云原生监控、伸缩组、超级节点、权限管理、升级任务等。
//! 对外类型与方法仍从 crate 根路径导出。
//!
//! ## Feature Flags
//!
//! - `rustls`（默认）：使用 `rustls` 作为 TLS 后端。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - `tracing`：透传 `tencent-cloud-common`，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **敏感字段**：`kubeconfig`、`password`、集群 Token 使用 [`secrecy::SecretString`]，`Debug` 不会输出明文。读取明文时调用对应的暴露方法，或 [`secrecy::ExposeSecret::expose_secret`]。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`TkeClient`]。
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`TkeClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`TkeClient::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`TkeClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`TkeClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`TkeClient`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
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

/// TKE 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type TkeClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// TKE 接口版本，固定值 `"2018-05-25"`。
pub(crate) const API_VERSION: &str = "2018-05-25";

/// 腾讯云 TKE service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "tke";

/// 构造一个 tke 服务的 [`SdkRequest`]，自动填充 service/version。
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
            std::any::TypeId::of::<TkeClient>(),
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
            "DescribeClusters",
            DescribeClustersRequest::builder().limit(20u64).build(),
        );
        assert_eq!(req.action(), "DescribeClusters");
        assert_eq!(req.service(), "tke");
        assert_eq!(req.version(), "2018-05-25");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
    }

    #[test]
    fn bind_request_region_sets_business_region() {
        let mut req = new_sdk_request(
            "DeleteCluster",
            DeleteClusterRequest::builder()
                .cluster_id("cls-xxxxxxxx")
                .instance_delete_mode("terminate")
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
    fn delete_cluster_request_required_fields_serialize() {
        let req = DeleteClusterRequest::builder()
            .cluster_id("cls-a")
            .instance_delete_mode("terminate")
            .build();
        let envelope = new_sdk_request("DeleteCluster", req);
        let body = serde_json::to_value(envelope.payload().as_ref().unwrap()).unwrap();
        assert_eq!(body["ClusterId"], serde_json::json!("cls-a"));
        assert_eq!(body["InstanceDeleteMode"], serde_json::json!("terminate"));
    }

    #[test]
    fn acronym_fields_keep_official_json_names() {
        let instance: ExistedInstance =
            serde_json::from_str(r#"{"IPv6Addresses":["2402:4e00::1"]}"#).unwrap();
        assert_eq!(instance.ipv6_addresses, vec!["2402:4e00::1".to_string()]);
    }

    #[test]
    fn describe_clusters_response_treats_missing_and_null_lists_as_empty() {
        let missing: DescribeClustersResponse = serde_json::from_str("{}").unwrap();
        assert_eq!(missing.total_count, 0);
        assert!(missing.clusters.is_empty());

        let nulls: DescribeClustersResponse =
            serde_json::from_str(r#"{"TotalCount":null,"Clusters":null}"#).unwrap();
        assert_eq!(nulls.total_count, 0);
        assert!(nulls.clusters.is_empty());

        let extra: DescribeClustersResponse = serde_json::from_str(
            r#"{"TotalCount":1,"Clusters":[{"ClusterId":"cls-1"}],"FutureField":true}"#,
        )
        .unwrap();
        assert_eq!(extra.total_count, 1);
        assert_eq!(extra.clusters[0].cluster_id.as_deref(), Some("cls-1"));
    }

    #[test]
    fn describe_clusters_pages_keeps_request_pagination() {
        let client = Client::new(
            tencent_cloud_common::Credential::new("id", "key"),
            tencent_cloud_common::Region::Guangzhou,
        )
        .unwrap();
        let request = DescribeClustersRequest::builder().limit(20u64).build();
        let _pages = client.describe_clusters_pages(request);
    }

    #[test]
    fn nested_filter_supports_builder() {
        let filter = Filter::builder()
            .name("ClusterName")
            .values(vec!["demo".to_string()])
            .build();
        assert_eq!(filter.name.as_deref(), Some("ClusterName"));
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
        "DeleteAddon",
        "DescribeAddon",
        "DescribeAddonValues",
        "GetTkeAppChartList",
        "InstallAddon",
        "UpdateAddon",
        "CancelClusterRelease",
        "CreateClusterRelease",
        "DescribeClusterPendingReleases",
        "DescribeClusterReleaseDetails",
        "DescribeClusterReleaseHistory",
        "DescribeClusterReleases",
        "RollbackClusterRelease",
        "UninstallClusterRelease",
        "UpgradeClusterRelease",
        "DeleteClusterAsGroups",
        "DescribeClusterAsGroups",
        "ModifyClusterAsGroupAttribute",
        "AcquireClusterAdminRole",
        "CreateBackupStorageLocation",
        "CreateCluster",
        "CreateClusterEndpoint",
        "CreateClusterEndpointVip",
        "DeleteBackupStorageLocation",
        "DeleteCluster",
        "DeleteClusterEndpoint",
        "DeleteClusterEndpointVip",
        "DescribeAvailableClusterVersion",
        "DescribeBackupStorageLocations",
        "DescribeBatchModifyTagsStatus",
        "DescribeClusterAuthenticationOptions",
        "DescribeClusterAvailableExtraArgs",
        "DescribeClusterCommonNames",
        "DescribeClusterControllers",
        "DescribeClusterEndpointStatus",
        "DescribeClusterEndpointVipStatus",
        "DescribeClusterEndpoints",
        "DescribeClusterExtraArgs",
        "DescribeClusterKubeconfig",
        "DescribeClusterLevelAttribute",
        "DescribeClusterLevelChangeRecords",
        "DescribeClusterSchedulerPolicy",
        "DescribeClusterSecurity",
        "DescribeClusterStatus",
        "DescribeClusters",
        "DescribeEdgeAvailableExtraArgs",
        "DescribeEdgeClusterExtraArgs",
        "DescribeEncryptionStatus",
        "DescribeOpenPolicyList",
        "DescribeResourceUsage",
        "DescribeSupportedRuntime",
        "DescribeTasks",
        "DisableClusterAudit",
        "DisableClusterDeletionProtection",
        "DisableEncryptionProtection",
        "EnableClusterAudit",
        "EnableClusterDeletionProtection",
        "EnableEncryptionProtection",
        "GetClusterLevelPrice",
        "GetUpgradeInstanceProgress",
        "ModifyClusterAttribute",
        "ModifyClusterAuthenticationOptions",
        "ModifyClusterEndpointSP",
        "ModifyClusterExtraArgs",
        "ModifyClusterExtraArgsTaskState",
        "ModifyClusterImage",
        "ModifyClusterRuntimeConfig",
        "ModifyClusterSchedulerPolicy",
        "ModifyClusterTags",
        "ModifyOpenPolicyList",
        "RotateClusterToken",
        "ScaleInClusterMaster",
        "ScaleOutClusterMaster",
        "SwitchClusterEndpoint",
        "UpdateClusterKubeconfig",
        "UpdateClusterVersion",
        "UpgradeClusterInstances",
        "CreateEKSContainerInstances",
        "CreateImageCache",
        "DeleteEKSContainerInstances",
        "DeleteImageCaches",
        "DescribeEKSContainerInstanceEvent",
        "DescribeEKSContainerInstanceRegions",
        "DescribeEKSContainerInstances",
        "DescribeEksContainerInstanceLog",
        "DescribeImageCaches",
        "GetMostSuitableImageCache",
        "RestartEKSContainerInstances",
        "UpdateEKSContainerInstance",
        "UpdateImageCache",
        "CheckEdgeClusterCIDR",
        "CreateECMInstances",
        "CreateEdgeCVMInstances",
        "CreateEdgeLogConfig",
        "CreateTKEEdgeCluster",
        "DeleteECMInstances",
        "DeleteEdgeCVMInstances",
        "DeleteEdgeClusterInstances",
        "DeleteTKEEdgeCluster",
        "DescribeAvailableTKEEdgeVersion",
        "DescribeECMInstances",
        "DescribeEdgeCVMInstances",
        "DescribeEdgeClusterInstances",
        "DescribeEdgeClusterUpgradeInfo",
        "DescribeEdgeLogSwitches",
        "DescribeTKEEdgeClusterCredential",
        "DescribeTKEEdgeClusterStatus",
        "DescribeTKEEdgeClusters",
        "DescribeTKEEdgeExternalKubeconfig",
        "DescribeTKEEdgeScript",
        "ForwardTKEEdgeApplicationRequestV3",
        "InstallEdgeLogAgent",
        "UninstallEdgeLogAgent",
        "UpdateEdgeClusterVersion",
        "UpdateTKEEdgeCluster",
        "CreateEKSCluster",
        "CreateEksLogConfig",
        "DeleteEKSCluster",
        "DescribeEKSClusterCredential",
        "DescribeEKSClusters",
        "DescribePostNodeResources",
        "EnableEksEventPersistence",
        "UpdateEKSCluster",
        "CreateExternalNodePool",
        "DeleteExternalNode",
        "DeleteExternalNodePool",
        "DescribeExternalNode",
        "DescribeExternalNodePools",
        "DescribeExternalNodeScript",
        "DescribeExternalNodeSupportConfig",
        "DrainExternalNode",
        "EnableExternalNodeSupport",
        "ModifyExternalNodePool",
        "DescribeClusterInspectionResultsOverview",
        "ListClusterInspectionResults",
        "ListClusterInspectionResultsItems",
        "AddClusterCIDR",
        "AddVpcCniSubnets",
        "CreateClusterRoute",
        "CreateClusterRouteTable",
        "DeleteClusterRoute",
        "DeleteClusterRouteTable",
        "DescribeClusterRouteTables",
        "DescribeClusterRoutes",
        "DescribeEnableVpcCniProgress",
        "DescribeIPAMD",
        "DescribeRouteTableConflicts",
        "DescribeVpcCniPodLimits",
        "DisableVpcCniNetworkType",
        "EnableVpcCniNetworkType",
        "AddExistedInstances",
        "CheckInstancesUpgradeAble",
        "CreateClusterInstances",
        "DeleteClusterInstances",
        "DescribeClusterInstances",
        "DescribeExistedInstances",
        "AddNodeToNodePool",
        "CreateClusterNodePool",
        "DeleteClusterNodePool",
        "DescribeClusterAsGroupOption",
        "DescribeClusterNodePoolDetail",
        "DescribeClusterNodePools",
        "ModifyClusterAsGroupOptionAttribute",
        "ModifyClusterNodePool",
        "ModifyNodePoolDesiredCapacityAboutAsg",
        "ModifyNodePoolInstanceTypes",
        "RemoveNodeFromNodePool",
        "SetNodePoolNodeProtection",
        "CreateCLSLogConfig",
        "DeleteLogConfigs",
        "DescribeControlPlaneLogs",
        "DescribeImages",
        "DescribeLogConfigs",
        "DescribeLogSwitches",
        "DescribeMasterComponent",
        "DescribeOSImages",
        "DescribeRegions",
        "DescribeVersions",
        "DisableControlPlaneLogs",
        "DisableEventPersistence",
        "EnableControlPlaneLogs",
        "EnableEventPersistence",
        "InstallLogAgent",
        "ModifyLogConfig",
        "ModifyMasterComponent",
        "UninstallLogAgent",
        "CreatePrometheusAlertPolicy",
        "CreatePrometheusAlertRule",
        "CreatePrometheusClusterAgent",
        "CreatePrometheusConfig",
        "CreatePrometheusDashboard",
        "CreatePrometheusGlobalNotification",
        "CreatePrometheusRecordRuleYaml",
        "CreatePrometheusTemp",
        "CreatePrometheusTemplate",
        "DeletePrometheusAlertPolicy",
        "DeletePrometheusAlertRule",
        "DeletePrometheusClusterAgent",
        "DeletePrometheusConfig",
        "DeletePrometheusRecordRuleYaml",
        "DeletePrometheusTemp",
        "DeletePrometheusTempSync",
        "DeletePrometheusTemplate",
        "DeletePrometheusTemplateSync",
        "DescribePrometheusAgentInstances",
        "DescribePrometheusAgents",
        "DescribePrometheusAlertHistory",
        "DescribePrometheusAlertPolicy",
        "DescribePrometheusAlertRule",
        "DescribePrometheusClusterAgents",
        "DescribePrometheusConfig",
        "DescribePrometheusGlobalConfig",
        "DescribePrometheusGlobalNotification",
        "DescribePrometheusInstance",
        "DescribePrometheusInstanceInitStatus",
        "DescribePrometheusInstancesOverview",
        "DescribePrometheusOverviews",
        "DescribePrometheusRecordRules",
        "DescribePrometheusTargets",
        "DescribePrometheusTemp",
        "DescribePrometheusTempSync",
        "DescribePrometheusTemplateSync",
        "DescribePrometheusTemplates",
        "ModifyPrometheusAgentExternalLabels",
        "ModifyPrometheusAlertPolicy",
        "ModifyPrometheusAlertRule",
        "ModifyPrometheusConfig",
        "ModifyPrometheusGlobalNotification",
        "ModifyPrometheusRecordRuleYaml",
        "ModifyPrometheusTemp",
        "ModifyPrometheusTemplate",
        "RunPrometheusInstance",
        "SyncPrometheusTemp",
        "SyncPrometheusTemplate",
        "DeleteUserPermissions",
        "DescribeUserPermissions",
        "GrantUserPermissions",
        "CreateReservedInstances",
        "DeleteReservedInstances",
        "DescribePodDeductionRate",
        "DescribePodsBySpec",
        "DescribeRIUtilizationDetail",
        "DescribeReservedInstanceUtilizationRate",
        "DescribeReservedInstances",
        "ModifyReservedInstanceScope",
        "RenewReservedInstances",
        "CancelUpgradePlan",
        "CreateClusterMaintenanceWindowAndExclusions",
        "CreateGlobalMaintenanceWindowAndExclusions",
        "CreateRollOutSequence",
        "DeleteClusterMaintenanceWindowAndExclusion",
        "DeleteGlobalMaintenanceWindowAndExclusion",
        "DeleteRollOutSequence",
        "DescribeClusterMaintenanceWindowAndExclusions",
        "DescribeClusterRollOutSequenceTags",
        "DescribeGlobalMaintenanceWindowAndExclusions",
        "DescribeRollOutSequences",
        "DescribeUpgradeTaskDetail",
        "DescribeUpgradeTasks",
        "ModifyClusterMaintenanceWindowAndExclusions",
        "ModifyClusterRollOutSequenceTags",
        "ModifyGlobalMaintenanceWindowAndExclusions",
        "ModifyRollOutSequence",
        "CreateClusterVirtualNode",
        "CreateClusterVirtualNodePool",
        "DeleteClusterVirtualNode",
        "DeleteClusterVirtualNodePool",
        "DescribeClusterVirtualNode",
        "DescribeClusterVirtualNodePools",
        "DescribePodChargeInfo",
        "DrainClusterVirtualNode",
        "ModifyClusterVirtualNodePool",
    ];

    const API_SOURCES: &[&str] = &[
        include_str!("api/addon.rs"),
        include_str!("api/app_market.rs"),
        include_str!("api/asg.rs"),
        include_str!("api/cluster.rs"),
        include_str!("api/eci.rs"),
        include_str!("api/edge.rs"),
        include_str!("api/eks.rs"),
        include_str!("api/external_node.rs"),
        include_str!("api/inspection.rs"),
        include_str!("api/network.rs"),
        include_str!("api/node.rs"),
        include_str!("api/node_pool.rs"),
        include_str!("api/other.rs"),
        include_str!("api/prometheus.rs"),
        include_str!("api/rbac.rs"),
        include_str!("api/reserved.rs"),
        include_str!("api/upgrade.rs"),
        include_str!("api/virtual_node.rs"),
    ];

    #[test]
    fn all_api_actions_build_envelope() {
        assert_eq!(API_ACTIONS.len(), 272);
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
        assert_eq!(SERVICE_NAME, "tke");
        assert_eq!(API_VERSION, "2018-05-25");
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
    fn describe_clusters_pagination_uses_official_fields() {
        use tencent_cloud_common::{OffsetLimitPage, OffsetLimitRequest};

        let mut req = DescribeClustersRequest::builder()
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

        let resp: DescribeClustersResponse = serde_json::from_str(
            r#"{"TotalCount":2,"Clusters":[{"ClusterId":"cls-1"},{"ClusterId":"cls-2"}]}"#,
        )
        .unwrap();
        assert_eq!(resp.page_total_count(), Some(2));
        assert_eq!(resp.page_item_count(), 2);
    }

    #[test]
    fn secret_fields_redact_debug_and_keep_official_json() {
        let login = LoginSettings::builder()
            .password("TkeLoginPassword!")
            .build();
        let login_json = serde_json::to_value(&login).unwrap();
        assert_eq!(login_json["Password"], "TkeLoginPassword!");
        let login_debug = format!("{login:?}");
        assert!(!login_debug.contains("TkeLoginPassword!"));

        let kube: DescribeClusterKubeconfigResponse =
            serde_json::from_str(r#"{"Kubeconfig":"apiVersion: v1\nkind: Config"}"#).unwrap();
        assert_eq!(kube.kubeconfig(), Some("apiVersion: v1\nkind: Config"));
        let kube_debug = format!("{kube:?}");
        assert!(!kube_debug.contains("apiVersion: v1"));
        let kube_json = serde_json::to_value(&kube).unwrap();
        assert_eq!(kube_json["Kubeconfig"], "apiVersion: v1\nkind: Config");

        let security: DescribeClusterSecurityResponse =
            serde_json::from_str(r#"{"Password":"cluster-secret","Kubeconfig":"kind: Config"}"#)
                .unwrap();
        assert_eq!(security.password(), Some("cluster-secret"));
        assert_eq!(security.kubeconfig(), Some("kind: Config"));
        let security_debug = format!("{security:?}");
        assert!(!security_debug.contains("cluster-secret"));
        assert!(!security_debug.contains("kind: Config"));
    }

    #[test]
    fn public_models_are_non_exhaustive() {
        let sources: &[(&str, &str)] = &[
            ("models/addon.rs", include_str!("models/addon.rs")),
            ("models/app_market.rs", include_str!("models/app_market.rs")),
            ("models/asg.rs", include_str!("models/asg.rs")),
            ("models/cluster.rs", include_str!("models/cluster.rs")),
            ("models/common.rs", include_str!("models/common.rs")),
            ("models/eci.rs", include_str!("models/eci.rs")),
            ("models/edge.rs", include_str!("models/edge.rs")),
            ("models/eks.rs", include_str!("models/eks.rs")),
            (
                "models/external_node.rs",
                include_str!("models/external_node.rs"),
            ),
            ("models/inspection.rs", include_str!("models/inspection.rs")),
            ("models/network.rs", include_str!("models/network.rs")),
            ("models/node.rs", include_str!("models/node.rs")),
            ("models/node_pool.rs", include_str!("models/node_pool.rs")),
            ("models/other.rs", include_str!("models/other.rs")),
            ("models/prometheus.rs", include_str!("models/prometheus.rs")),
            ("models/rbac.rs", include_str!("models/rbac.rs")),
            ("models/reserved.rs", include_str!("models/reserved.rs")),
            ("models/upgrade.rs", include_str!("models/upgrade.rs")),
            (
                "models/virtual_node.rs",
                include_str!("models/virtual_node.rs"),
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
