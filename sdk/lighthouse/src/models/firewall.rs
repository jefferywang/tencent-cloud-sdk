//! 防火墙相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `ApplyFirewallTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96883>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ApplyFirewallTemplateRequest {
    /// 防火墙模板ID。可通过[DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874)接口返回值字段TemplateSet获取。
    #[builder(into)]
    pub template_id: String,
    /// 应用防火墙模板的实例列表。列表长度最大值是100。
    #[builder(into)]
    pub apply_instances: Vec<InstanceIdentifier>,
}

/// `ApplyFirewallTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96883>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ApplyFirewallTemplateResponse {
    /// 任务ID。
    pub task_id: Option<String>,
}

/// `CreateFirewallRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/48254>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateFirewallRulesRequest {
    /// 实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/1207/47573) 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_id: String,
    /// 防火墙规则列表。
    #[builder(into)]
    pub firewall_rules: Vec<FirewallRule>,
    /// 防火墙当前版本。用户每次更新防火墙规则时版本会自动加1，防止规则已过期，不填不考虑冲突。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub firewall_version: Option<u64>,
}

/// `CreateFirewallTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96882>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateFirewallTemplateRequest {
    /// 模板名称。
    #[builder(into)]
    pub template_name: String,
    /// 防火墙规则列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_rules: Option<Vec<FirewallRule>>,
}

/// `CreateFirewallTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96882>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateFirewallTemplateResponse {
    /// 防火墙模板ID。
    pub template_id: Option<String>,
}

/// `CreateFirewallTemplateRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96881>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateFirewallTemplateRulesRequest {
    /// 防火墙模板ID。可通过[DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874)接口返回值字段TemplateSet获取。
    #[builder(into)]
    pub template_id: String,
    /// 防火墙模板规则列表。
    #[builder(into)]
    pub template_rules: Vec<FirewallRule>,
}

/// `CreateFirewallTemplateRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96881>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateFirewallTemplateRulesResponse {
    /// 规则ID列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub template_rule_id_set: Vec<String>,
}

/// `DeleteFirewallRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/48253>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteFirewallRulesRequest {
    /// 实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/1207/47573) 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_id: String,
    /// 防火墙规则列表。
    #[builder(into)]
    pub firewall_rules: Vec<FirewallRule>,
    /// 防火墙当前版本。用户每次更新防火墙规则时版本会自动加1，防止规则已过期，不填不考虑冲突。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub firewall_version: Option<u64>,
}

/// `DeleteFirewallTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96880>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteFirewallTemplateRequest {
    /// 防火墙模板ID。可通过[DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874)接口返回值字段TemplateSet获取。
    #[builder(into)]
    pub template_id: String,
}

/// `DeleteFirewallTemplateRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96879>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteFirewallTemplateRulesRequest {
    /// 防火墙模板ID。可通过[DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874)接口返回值字段TemplateSet获取。
    #[builder(into)]
    pub template_id: String,
    /// 防火墙模板规则ID列表。可通过[DescribeFirewallTemplateRules](https://cloud.tencent.com/document/product/1207/96875)接口返回值字段TemplateRuleSet获取。
    #[builder(into)]
    pub template_rule_ids: Vec<String>,
}

/// `DescribeFirewallRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/48252>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFirewallRulesRequest {
    /// 实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/1207/47573) 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_id: String,
    /// 偏移量，默认为 0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeFirewallRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/48252>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFirewallRulesResponse {
    /// 符合条件的防火墙规则数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 防火墙规则详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub firewall_rule_set: Vec<FirewallRuleInfo>,
    /// 防火墙版本号。
    pub firewall_version: Option<u64>,
}

/// `DescribeFirewallRulesTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55530>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFirewallRulesTemplateRequest {}

/// `DescribeFirewallRulesTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55530>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFirewallRulesTemplateResponse {
    /// 符合条件的防火墙规则数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 防火墙规则详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub firewall_rule_set: Vec<FirewallRuleInfo>,
}

/// `DescribeFirewallTemplateApplyRecordsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFirewallTemplateApplyRecordsRequest {
    /// 防火墙模板ID。可通过[DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874)接口返回值字段TemplateSet获取。
    #[builder(into)]
    pub template_id: String,
    /// 应用防火墙模板任务ID列表。可通过[ApplyFirewallTemplate](https://cloud.tencent.com/document/product/1207/96883)接口返回值TaskId字段获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_ids: Option<Vec<String>>,
}

/// `DescribeFirewallTemplateApplyRecordsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFirewallTemplateApplyRecordsResponse {
    /// 防火墙模板应用记录列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub apply_record_set: Vec<FirewallTemplateApplyRecord>,
}

/// `DescribeFirewallTemplateQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96877>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFirewallTemplateQuotaRequest {}

/// `DescribeFirewallTemplateQuotaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96877>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFirewallTemplateQuotaResponse {
    /// 当前可用配额。
    pub available: Option<i64>,
    /// 总配额。
    pub total: Option<i64>,
}

/// `DescribeFirewallTemplateRuleQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96876>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFirewallTemplateRuleQuotaRequest {
    /// 防火墙模板ID。可通过[DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874)接口返回值字段TemplateSet获取。
    #[builder(into)]
    pub template_id: String,
}

/// `DescribeFirewallTemplateRuleQuotaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96876>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFirewallTemplateRuleQuotaResponse {
    /// 当前可用配额。
    pub available: Option<i64>,
    /// 总配额。
    pub total: Option<i64>,
}

/// `DescribeFirewallTemplateRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96875>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFirewallTemplateRulesRequest {
    /// 防火墙模板ID列表。可通过[DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874)接口返回值字段TemplateSet获取。列表长度最大值为100。
    #[builder(into)]
    pub template_id: String,
    /// 防火墙模板规则ID列表。可通过[DescribeFirewallTemplateRules](https://cloud.tencent.com/document/product/1207/96875)接口返回值字段TemplateRuleSet获取。列表长度最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_rule_ids: Option<Vec<String>>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeFirewallTemplateRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96875>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFirewallTemplateRulesResponse {
    /// 防火墙模板规则总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 防火墙模板规则信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub template_rule_set: Vec<FirewallTemplateRuleInfo>,
}

/// `DescribeFirewallTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96874>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFirewallTemplatesRequest {
    /// 防火墙模板ID列表。可通过[DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874)接口返回值字段TemplateSet获取。列表长度最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_ids: Option<Vec<String>>,
    /// 过滤器列表。 template-id 按照【防火墙模板所属的ID】进行过滤。 类型：String 必选：否 template-name 按照【防火墙模板所属的名称】进行过滤。
    /// 类型：String 必选：否 template-type 按照【防火墙模板的类型】进行过滤。 类型：String 必选：否 取值: "PRIVATE"(个人模板) 每次请求的 Filters
    /// 的上限为 10，Filter.Values 的上限为 100。参数不支持同时指定 TemplateIds 和 Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeFirewallTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96874>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFirewallTemplatesResponse {
    /// 模板总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 防火墙模板列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub template_set: Vec<FirewallTemplate>,
}

/// 描述防火墙规则信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FirewallRule {
    /// 协议，取值：TCP，UDP，ICMP，ALL，ICMPv6。 – 使用ICMP协议时，只支持CidrBlock，不支持使用Port、Ipv6CidrBlock参数； –
    /// 使用ICMPv6协议时，只支持Ipv6CidrBlock，不支持使用Port、Ipv6CidrBlock参数；
    #[builder(into)]
    pub protocol: Option<String>,
    /// 端口，取值：ALL，单独的端口，逗号分隔的离散端口，减号分隔的端口范围。注意：单独的端口与离散端口不能同时存在。
    #[builder(into)]
    pub port: Option<String>,
    /// IPv4网段或 IPv4地址(互斥)。 示例值：0.0.0.0/0。 和Ipv6CidrBlock互斥，两者都不指定时，如果Protocol不是ICMPv6，则取默认值0.0.0.0/0。
    #[builder(into)]
    pub cidr_block: Option<String>,
    /// IPv6网段或IPv6地址(互斥)。 示例值：::/0。 和CidrBlock互斥，两者都不指定时，如果Protocol是ICMPv6，则取默认值::/0。
    #[builder(into)]
    pub ipv6_cidr_block: Option<String>,
    /// 取值：ACCEPT（允许），DROP（拒绝）。默认为 ACCEPT。
    #[builder(into)]
    pub action: Option<String>,
    /// 防火墙规则描述。
    #[builder(into)]
    pub firewall_rule_description: Option<String>,
}

/// 描述防火墙规则详细信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FirewallRuleInfo {
    /// 应用类型，取值：自定义，HTTP(80)，HTTPS(443)，Linux登录(22)，Windows登录(3389)，MySQL(3306)，SQL
    /// Server(1433)，全部TCP，全部UDP，Ping-ICMP，Windows登录优化 (3389)，FTP (21)，Ping，Ping (IPv6)，ALL。
    pub app_type: Option<String>,
    /// 协议，取值：TCP，UDP，ICMP，ICMPv6，ALL。
    pub protocol: Option<String>,
    /// 端口，取值：ALL，单独的端口，逗号分隔的离散端口，减号分隔的端口范围。
    pub port: Option<String>,
    /// IPv4网段或 IPv4地址(互斥)。 示例值：0.0.0.0/0。 和Ipv6CidrBlock互斥，两者都不指定时，如果Protocol不是ICMPv6，则取默认值0.0.0.0/0。
    pub cidr_block: Option<String>,
    /// IPv6网段或IPv6地址(互斥)。 示例值：::/0。 和CidrBlock互斥，两者都不指定时，如果Protocol是ICMPv6，则取默认值::/0。
    pub ipv6_cidr_block: Option<String>,
    /// 取值：ACCEPT，DROP。默认为 ACCEPT。
    pub action: Option<String>,
    /// 防火墙规则描述。
    pub firewall_rule_description: Option<String>,
}

/// 防火墙模板信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FirewallTemplate {
    /// 模板ID。
    pub template_id: Option<String>,
    /// 模板名称。
    pub template_name: Option<String>,
    /// 模板类型。取值: "PRIVATE"(个人模板)
    pub template_type: Option<String>,
    /// 模板状态。取值: "NORMAL"(正常)
    pub template_state: Option<String>,
    /// 模板创建时间。
    pub created_time: Option<String>,
}

/// 防火墙模板应用记录。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FirewallTemplateApplyRecord {
    /// 任务ID。
    pub task_id: Option<String>,
    /// 应用模板的时间。
    pub apply_time: Option<String>,
    /// 模板规则列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub template_rule_set: Vec<FirewallTemplateRule>,
    /// 应用模板的执行状态。 – SUCCESS：成功 – RUNNING：运行中 – FAILED：失败
    pub apply_state: Option<String>,
    /// 应用成功的实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub success_count: i64,
    /// 应用失败的实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_count: i64,
    /// 正在应用中的实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub running_count: i64,
    /// 应用模板的执行细节。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub apply_detail_set: Vec<FirewallTemplateApplyRecordDetail>,
}

/// 防火墙模板应用记录详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FirewallTemplateApplyRecordDetail {
    /// 实例标识信息。
    pub instance: Option<InstanceIdentifier>,
    /// 防火墙模板应用状态。 – SUCCESS：成功 – FAILED：失败 – RUNNING：运行中
    pub apply_state: Option<String>,
    /// 防火墙模板应用错误信息。
    pub error_message: Option<String>,
}

/// 防火墙模板规则信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FirewallTemplateRule {
    /// 防火墙模板规则ID。
    pub template_rule_id: Option<String>,
    /// 防火墙规则。
    pub firewall_rule: Option<FirewallRule>,
}

/// 防火墙模板规则信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FirewallTemplateRuleInfo {
    /// 防火墙模板规则ID。
    pub template_rule_id: Option<String>,
    /// 防火墙规则信息。
    pub firewall_rule_info: Option<FirewallRuleInfo>,
}

/// 实例标识信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceIdentifier {
    /// 实例ID。
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 实例地域。
    #[builder(into)]
    pub region: Option<String>,
}

/// `ModifyFirewallRuleDescriptionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55529>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyFirewallRuleDescriptionRequest {
    /// 实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/1207/47573) 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_id: String,
    /// 防火墙规则。
    #[builder(into)]
    pub firewall_rule: FirewallRule,
    /// 防火墙当前版本。用户每次更新防火墙规则时版本会自动加1，防止规则已过期，不填不考虑冲突。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub firewall_version: Option<u64>,
}

/// `ModifyFirewallRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55528>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyFirewallRulesRequest {
    /// 实例 ID。实例的ID可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 防火墙规则列表。列表长度最大值是100。
    #[builder(into)]
    pub firewall_rules: Vec<FirewallRule>,
    /// 防火墙当前版本。用户每次更新防火墙规则时版本会自动加1，防止规则已过期，不填不考虑冲突。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub firewall_version: Option<u64>,
}

/// `ModifyFirewallTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96873>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyFirewallTemplateRequest {
    /// 防火墙模板ID。可通过[DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874)接口返回值字段TemplateSet获取。
    #[builder(into)]
    pub template_id: String,
    /// 防火墙模板名称。可通过[DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874)接口返回值字段TemplateSet获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_name: Option<String>,
}

/// `ReplaceFirewallTemplateRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96872>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ReplaceFirewallTemplateRuleRequest {
    /// 防火墙模板ID。可通过 [DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874) 接口返回值中的 TemplateId 获取。
    #[builder(into)]
    pub template_id: String,
    /// 防火墙模板规则ID。可通过 [DescribeFirewallTemplateRules](https://cloud.tencent.com/document/product/1207/96875) 接口返回值中的 TemplateRuleId 获取。
    #[builder(into)]
    pub template_rule_id: String,
    /// 替换后的防火墙模板规则。
    #[builder(into)]
    pub template_rule: FirewallRule,
}

/// `ResetFirewallTemplateRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96871>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetFirewallTemplateRulesRequest {
    /// 防火墙模板ID。可通过 [DescribeFirewallTemplates](https://cloud.tencent.com/document/product/1207/96874) 接口返回值中的 TemplateId 获取。
    #[builder(into)]
    pub template_id: String,
    /// 重置后的防火墙模板规则列表。每次请求批量防火墙规则的上限为 100。
    #[builder(into)]
    pub template_rules: Vec<FirewallRule>,
}

/// `ResetFirewallTemplateRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/96871>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResetFirewallTemplateRulesResponse {
    /// 重置后的规则ID列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub template_rule_id_set: Vec<String>,
}
