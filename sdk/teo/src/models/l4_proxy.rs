//! 四层应用代理相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateL4ProxyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103417>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateL4ProxyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 四层代理实例名称，可输入 1-50 个字符，允许的字符为 a-z、0-9、-，且 – 不能单独注册或连续使用，不能放在开头或结尾。创建完成后不支持修改。
    #[builder(into)]
    pub proxy_name: String,
    /// 四层代理实例加速区域。 mainland：中国大陆可用区； overseas：全球可用区（不含中国大陆）； global：全球可用区。
    #[builder(into)]
    pub area: String,
    /// 是否开启 IPv6 访问，不填写时默认为 off。该配置仅在部分加速区域和安全防护配置下支持开启，详情请参考 [新建四层代理实例](https://cloud.tencent.com/document/product/1552/90025) 。取值为： on：开启； off：关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ipv6: Option<String>,
    /// 是否开启固定 IP，不填写时默认为 off。该配置仅在部分加速区域和安全防护配置下支持开启，详情请参考 [新建四层代理实例](https://cloud.tencent.com/document/product/1552/90025) 。取值为： on：开启； off：关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub static_ip: Option<String>,
    /// 是否开启中国大陆网络优化，不填写时默认为 off。该配置仅在部分加速区域和安全防护配置下支持开启，详情请参考 [新建四层代理实例](https://cloud.tencent.com/document/product/1552/90025) 。取值为： on：开启； off：关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub accelerate_mainland: Option<String>,
}

/// `CreateL4ProxyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103417>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateL4ProxyResponse {
    /// 四层实例 ID。
    pub proxy_id: Option<String>,
}

/// `CreateL4ProxyRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103416>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateL4ProxyRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 四层代理实例 ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 转发规则列表。单次最多支持 200 条转发规则。 注意：L4ProxyRule
    /// 在此处使用时，Protocol、PortRange、OriginType、OriginValue、OriginPortRange
    /// 为必填字段；ClientIPPassThroughMode、SessionPersist、SessionPersistTime、RuleTag 均为选填字段；RuleId、Status
    /// 请勿填写。
    #[builder(into)]
    pub l4_proxy_rules: Vec<L4ProxyRule>,
}

/// `CreateL4ProxyRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103416>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateL4ProxyRulesResponse {
    /// 新增转发规则的 ID，以数组的形式返回。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub l4_proxy_rule_ids: Vec<String>,
}

/// `DeleteL4ProxyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103415>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteL4ProxyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 四层代理实例 ID。
    #[builder(into)]
    pub proxy_id: String,
}

/// `DeleteL4ProxyRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103414>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteL4ProxyRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 四层代理实例 ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 转发规则 ID 列表。单次最多支持 200 条转发规则。
    #[builder(into)]
    pub rule_ids: Vec<String>,
}

/// `DescribeL4ProxyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103413>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeL4ProxyRequest {
    /// 四层代理实例所属站点的 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询偏移量，不填写时默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values 的上限为 20。该参数不填写时，返回当前 zone-id 下所有四层代理实例信息。详细的过滤条件如下： proxy-id：按照四层代理实例 ID
    /// 进行过滤； ddos-protection-type：按照安全防护类型进行过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeL4ProxyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103413>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeL4ProxyResponse {
    /// 四层代理实例的数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 四层代理实例列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub l4_proxies: Vec<L4Proxy>,
}

/// `DescribeL4ProxyRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103412>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeL4ProxyRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 四层代理实例 ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 分页查询偏移量，不填写时默认为 0。
    #[builder(into)]
    pub offset: u64,
    /// 分页查询限制数目。默认值：20，最大值：1000。
    #[builder(into)]
    pub limit: u64,
    /// 过滤条件，Filters.Values的上限为20。不填写时返回当前四层实例下所有的规则信息，详细的过滤条件如下： rule-id：按照规则 ID 对四层代理实例下的规则进行过滤。规则 ID
    /// 形如：rule-31vv7qig0vjy； rule-tag：按照规则标签对四层代理实例下的规则进行过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeL4ProxyRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103412>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeL4ProxyRulesResponse {
    /// 转发规则总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 转发规则列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub l4_proxy_rules: Vec<L4ProxyRule>,
}

/// 四层代理实例。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct L4Proxy {
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 四层代理实例 ID。
    pub proxy_id: Option<String>,
    /// 四层代理实例名称。
    pub proxy_name: Option<String>,
    /// 四层代理实例的加速区域。 mainland：中国大陆可用区； overseas： 全球可用区（不含中国大陆）； global：全球可用区。
    pub area: Option<String>,
    /// 接入 CNAME。
    pub cname: Option<String>,
    /// 开启固定 IP 后，该值会返回对应的接入 IP；未开启时，该值为空。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ips: Vec<String>,
    /// 四层代理实例状态。 online：已启用； offline：已停用； progress：部署中； stopping：停用中； banned：已封禁； fail：部署失败/停用失败。
    pub status: Option<String>,
    /// 是否开启 IPv6 访问。 on：开启； off：关闭。
    pub ipv6: Option<String>,
    /// 是否开启固定 IP。 on：开启； off：关闭。
    pub static_ip: Option<String>,
    /// 是否开启中国大陆网络优化。 on：开启 off：关闭
    pub accelerate_mainland: Option<String>,
    /// 四层代理实例下的转发规则数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub l4_proxy_rule_count: i64,
    /// 最新变更时间。
    pub update_time: Option<String>,
}

/// 四层远程鉴权信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct L4ProxyRemoteAuth {
    /// 四层远程鉴权开关，取值有： on：表示开启; off：表示关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 远程鉴权服务地址，格式为: domain/ip:port。例：example.auth.com:8888
    #[builder(into)]
    pub address: Option<String>,
    /// 远程鉴权服务不可访问后，经过四层转发规则默认回源行为，取值有： reject：表示进行拦截，拒绝访问; allow：表示允许通过。
    #[builder(into)]
    pub server_faulty_behavior: Option<String>,
}

/// 四层代理转发规则详情。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct L4ProxyRule {
    /// 转发规则 ID。 注意：L4ProxyRule 在 CreateL4ProxyRules 作为入参使用时，该参数请勿填写；在 ModifyL4ProxyRules 作为入参使用时，该参数必填。
    #[builder(into)]
    pub rule_id: Option<String>,
    /// 转发协议。取值有： TCP：TCP 协议； UDP：UDP 协议。 注意：L4ProxyRule 在 CreateL4ProxyRules 作为入参使用时，该参数必填；在
    /// ModifyL4ProxyRules 作为入参使用时，该参数选填，不填写时表示不修改。
    #[builder(into)]
    pub protocol: Option<String>,
    /// 转发端口，支持按照以下形式填写： 单端口，如：80； 端口段，如：81-85。表示 81、82、83、84、85 五个端口。 注意：L4ProxyRule 在
    /// CreateL4ProxyRules 作为入参使用时，该参数必填；在 ModifyL4ProxyRules 作为入参使用时，该参数选填，不填写时表示不修改。
    #[builder(into)]
    pub port_range: Option<Vec<String>>,
    /// 源站类型，取值有： IP_DOMAIN：IP/域名源站； ORIGIN_GROUP：源站组； LB：负载均衡，当前仅白名单开放。 注意：L4ProxyRule 在
    /// CreateL4ProxyRules 作为入参使用时，该参数必填；在 ModifyL4ProxyRules 作为入参使用时，该参数选填，不填写时表示不修改。
    #[builder(into)]
    pub origin_type: Option<String>,
    /// 源站地址： 当 OriginType 为 IP_DOMAIN 时，填写 IP 或域名，如 8.8.8.8 或 test.com ； 当 OriginType 为 ORIGIN_GROUP
    /// 时，填写源站组 ID，如 og-537y24vf5b41；如果引用了其它站点的源站组，格式为{源站组
    /// ID}@{ZoneID}。例如：og-testorigin@zone-38moq1z10wwwy； 当 OriginType 为 LB 时，填写负载均衡实例 ID，如
    /// lb-2qwk30xf7s9g；如果引用了其它站点的负载均衡，格式为{负载均衡 ID}@{ZoneID}。例如：lb-2rxpamcyqfzg@zone-38moq1z10wwwy。
    /// 注意：L4ProxyRule 在 CreateL4ProxyRules 作为入参使用时，该参数必填；在 ModifyL4ProxyRules 作为入参使用时，该参数选填，不填写时表示不修改。
    #[builder(into)]
    pub origin_value: Option<Vec<String>>,
    /// 源站端口，支持按照以下形式填写： 单端口，如：80； 端口段，如：81-85，表示 81、82、83、84、85
    /// 五个端口。填写端口段时，则需要与转发端口段长度保持一致，例如转发端口：80-90，则转发端口：90-100。 注意：L4ProxyRule 在 CreateL4ProxyRules
    /// 作为入参使用时，该参数必填；在 ModifyL4ProxyRules 作为入参使用时，该参数选填，不填写时表示不修改。
    #[builder(into)]
    pub origin_port_range: Option<String>,
    /// 传递客户端 IP 的形式，取值有： TOA：TOA（仅 Protocol = TCP 时可选）； PPV1：Proxy Protocol 传递，协议版本 V1（仅 Protocol = TCP
    /// 时可选）； PPV2：Proxy Protocol 传递，协议版本 V2； SPP：Simple Proxy Protocol 传递，（仅 Protocol = UDP 时可选）；
    /// OFF：不传递。 注意：L4ProxyRule 在 CreateL4ProxyRules 作为入参使用时，该参数选填，不填写时默认为 OFF；在 ModifyL4ProxyRules
    /// 作为入参使用时，该参数选填，不填写表示不修改。
    #[builder(into)]
    pub client_ip_pass_through_mode: Option<String>,
    /// 是否开启会话保持，取值有： on：开启； off：关闭。 注意：L4ProxyRule 在 CreateL4ProxyRules 作为入参使用时，该参数选填，不填写时默认为 off；在
    /// ModifyL4ProxyRules 作为入参使用时，该参数选填，不填写表示不修改。
    #[builder(into)]
    pub session_persist: Option<String>,
    /// 会话保持时间，取值范围为 30-3600，单位为秒。 注意：L4ProxyRule 在 CreateL4ProxyRules 作为入参使用时，该参数选填，仅当 SessionPersist =
    /// on 时，该值才会生效，且当 SessionPersist = on ，该值不填写默认为 3600；在 ModifyL4ProxyRules 作为入参使用时，该参数选填，不填写表示不修改。
    #[builder(into)]
    pub session_persist_time: Option<u64>,
    /// 规则标签。可输入1-50 个任意字符。 注意：L4ProxyRule 在 CreateL4ProxyRules 作为入参使用时，该参数选填；在 ModifyL4ProxyRules
    /// 作为入参使用时，该参数选填，不填写表示不修改。
    #[builder(into)]
    pub rule_tag: Option<String>,
    /// 规则状态，取值有： online：已启用； offline：已停用； progress：部署中； stopping：停用中； fail：部署失败/停用失败。 注意：L4ProxyRule 在
    /// CreateL4ProxyRules、ModifyL4ProxyRules 作为入参使用时，该参数请勿填写。
    #[builder(into)]
    pub status: Option<String>,
    /// BuID。
    #[builder(into)]
    pub bu_id: Option<String>,
    /// 远程鉴权信息。 注意：RemoteAuth 在 CreateL4ProxyRules 或 ModifyL4ProxyRules 不可作为入参使用，如有传此参数，会忽略。在
    /// DescribeL4ProxyRules 返回为空时，表示没有开启远程鉴权。
    #[builder(into)]
    pub remote_auth: Option<L4ProxyRemoteAuth>,
}

/// `ModifyL4ProxyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103411>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyL4ProxyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 应用 ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 是否开启 IPv6 访问。 不填该参数时，表示不修改该配置。该配置仅在部分加速区域和安全防护配置下支持开启，详情请参考 [新建四层代理实例](https://cloud.tencent.com/document/product/1552/90025) 。取值为： on：开启； off：关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ipv6: Option<String>,
    /// 是否开启中国大陆网络优化。不填该参数时，表示不修改该配置。该配置仅在部分加速区域和安全防护配置下支持开启，详情请参考 [新建四层代理实例](https://cloud.tencent.com/document/product/1552/90025) 。取值为： on：开启； off：关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub accelerate_mainland: Option<String>,
}

/// `ModifyL4ProxyRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103410>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyL4ProxyRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 四层代理实例 ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 转发规则列表。单次最多支持 200 条转发规则。 注意：L4ProxyRule 在此处使用时，RuleId
    /// 为必填字段；Protocol、PortRange、OriginType、OriginValue、OriginPortRange、ClientIPPassThroughMode、SessionPersist、SessionPersistTime、RuleTag
    /// 均为选填字段，不填写表示不修改；Status 请勿填写。
    #[builder(into)]
    pub l4_proxy_rules: Vec<L4ProxyRule>,
}

/// `ModifyL4ProxyRulesStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103409>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyL4ProxyRulesStatusRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 四层代理实例 ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 转发规则 ID 列表。单次最多支持 200 条转发规则。
    #[builder(into)]
    pub rule_ids: Vec<String>,
    /// 转发规则状态，取值有： online：启用； offline：停用。
    #[builder(into)]
    pub status: String,
}

/// `ModifyL4ProxyStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103408>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyL4ProxyStatusRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 四层代理实例 ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 四层代理实例状态，取值有： online：启用； offline：停用。
    #[builder(into)]
    pub status: String,
}
