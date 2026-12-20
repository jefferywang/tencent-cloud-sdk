//! 旧版相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 中国大陆加速优化配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccelerateMainland {
    /// 是否开启中国大陆加速优化配置，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 加速类型
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccelerateType {
    /// 加速开关。取值范围： on：打开; off：关闭。
    pub switch: Option<String>,
}

/// 规则引擎功能项操作，对于一种功能只对应下面三种类型的其中一种，RuleAction 数组中的每一项只能是其中一个类型，更多功能项的填写规范可调用接口 查询规则引擎的设置参数 查看。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Action {
    /// 常规功能操作，选择该类型的功能项有： 访问URL 重写（AccessUrlRedirect）； 回源 URL 重写 （UpstreamUrlRedirect）； QUIC（QUIC）；
    /// WebSocket （WebSocket）； 视频拖拽（VideoSeek）； Token 鉴权（Authentication）； 自定义CacheKey（CacheKey）； 节点缓存
    /// TTL （Cache）； 浏览器缓存 TTL（MaxAge）； 离线缓存（OfflineCache）； 智能加速（SmartRouting）； 分片回源（RangeOriginPull）；
    /// HTTP/2 回源（UpstreamHttp2）； Host Header 重写（HostHeader）； 强制 HTTPS（ForceRedirect）； 回源
    /// HTTPS（OriginPullProtocol）； 单连接下载限速（ResponseSpeedLimit）； 缓存预刷新（CachePrefresh）； 智能压缩（Compression）；
    /// Hsts； ClientIpHeader； SslTlsSecureConf； OcspStapling； HTTP/2 访问（Http2）；
    /// 回源跟随重定向(UpstreamFollowRedirect)； 修改源站(Origin)。 七层回源超时(HTTPUpstreamTimeout)。
    /// Http应答（HttpResponse）。
    #[builder(into)]
    pub normal_action: Option<NormalAction>,
    /// 带有请求头/响应头的功能操作，选择该类型的功能项有： 修改 HTTP 请求头（RequestHeader）； 修改HTTP响应头（ResponseHeader）。
    #[builder(into)]
    pub rewrite_action: Option<RewriteAction>,
    /// 带有状态码的功能操作，选择该类型的功能项有： 自定义错误页面（ErrorPage）； 状态码缓存 TTL（StatusCodeCache）。
    #[builder(into)]
    pub code_action: Option<CodeAction>,
}

/// 应用代理实例
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ApplicationProxy {
    /// 站点ID。
    pub zone_id: Option<String>,
    /// 站点名称。
    pub zone_name: Option<String>,
    /// 代理ID。
    pub proxy_id: Option<String>,
    /// 当ProxyType=hostname时，表示域名或子域名； 当ProxyType=instance时，表示代理名称。
    pub proxy_name: Option<String>,
    /// 四层代理模式，取值有： hostname：表示子域名模式； instance：表示实例模式。
    pub proxy_type: Option<String>,
    /// 调度模式，取值有： ip：表示Anycast IP调度； domain：表示CNAME调度。
    pub plat_type: Option<String>,
    /// 加速区域，取值有： mainland：中国大陆境内; overseas：全球（不含中国大陆）。 默认值：overseas
    pub area: Option<String>,
    /// 是否开启安全，取值有： 0：关闭安全； 1：开启安全。
    pub security_type: Option<i64>,
    /// 是否开启加速，取值有： 0：关闭加速； 1：开启加速。
    pub accelerate_type: Option<i64>,
    /// 会话保持时间，单位为秒。
    pub session_persist_time: Option<u64>,
    /// 状态，取值有： online：启用； offline：停用； progress：部署中； stopping：停用中； fail：部署失败/停用失败。
    pub status: Option<String>,
    /// 封禁状态，取值有： banned：已封禁; banning：封禁中； recover：已解封； recovering：解封禁中。
    pub ban_status: Option<String>,
    /// 调度信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub schedule_value: Vec<String>,
    /// 当ProxyType=hostname时： 表示代理加速唯一标识。
    pub host_id: Option<String>,
    /// Ipv6访问配置。
    pub ipv6: Option<Ipv6>,
    /// 更新时间。
    pub update_time: Option<String>,
    /// 规则列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub application_proxy_rules: Vec<ApplicationProxyRule>,
    /// 中国大陆加速优化配置。
    pub accelerate_mainland: Option<AccelerateMainland>,
}

/// 应用代理规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ApplicationProxyRule {
    /// 协议，取值有： TCP：TCP协议； UDP：UDP协议。
    #[builder(into)]
    pub proto: Option<String>,
    /// 端口，支持格式： 单个端口，如：80。 端口段，如：81-82。表示81，82两个端口。 注意：一条规则最多可填写20个端口。
    #[builder(into)]
    pub port: Option<Vec<String>>,
    /// 源站类型，取值有： custom：手动添加； loadbalancer：负载均衡； origins：源站组。
    #[builder(into)]
    pub origin_type: Option<String>,
    /// 源站信息： 当 OriginType 为 custom 时，表示一个或多个源站，如`\["8.8.8.8","9.9.9.9"\]` 或
    /// `OriginValue=\["test.com"\]`； 当 OriginType 为 loadbalancer
    /// 时，表示一个负载均衡，如`\["lb-3pbiw4d9iqz0"\]`； 当 OriginType 为 origins
    /// 时，要求有且仅有一个元素，表示源站组ID，如`\["origin-537f5b41-162a-11ed-abaa-525400c5da15"\]`。
    #[builder(into)]
    pub origin_value: Option<Vec<String>>,
    /// 规则ID。
    #[builder(into)]
    pub rule_id: Option<String>,
    /// 状态，取值有： online：启用； offline：停用； progress：部署中； stopping：停用中； fail：部署失败/停用失败。
    #[builder(into)]
    pub status: Option<String>,
    /// 传递客户端IP，取值有： TOA：TOA（仅Proto=TCP时可选）； PPV1：Proxy Protocol传递，协议版本V1（仅Proto=TCP时可选）； PPV2：Proxy
    /// Protocol传递，协议版本V2； OFF：不传递。 默认值：OFF。
    #[builder(into)]
    pub forward_client_ip: Option<String>,
    /// 是否开启会话保持，取值有： true：开启； false：关闭。 默认值：false。
    #[builder(into)]
    pub session_persist: Option<bool>,
    /// 会话保持的时间，单位为秒，只有当SessionPersist为true时，该值才会生效。
    #[builder(into)]
    pub session_persist_time: Option<u64>,
    /// 源站端口，支持格式： 单端口，如：80。 端口段：81-82，表示81，82两个端口。
    #[builder(into)]
    pub origin_port: Option<String>,
    /// 规则标签。
    #[builder(into)]
    pub rule_tag: Option<String>,
}

/// cc配置项。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CC {
    /// Waf开关，取值为： on：开启； off：关闭。
    pub switch: Option<String>,
    /// 策略ID。
    pub policy_id: Option<i64>,
}

/// 缓存时间设置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Cache {
    /// 缓存配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 缓存过期时间设置。 单位为秒，最大可设置为 365 天。
    #[builder(into)]
    pub cache_time: Option<i64>,
}

/// 缓存规则配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheConfig {
    /// 缓存配置。
    #[builder(into)]
    pub cache: Option<Cache>,
    /// 不缓存配置。
    #[builder(into)]
    pub no_cache: Option<NoCache>,
    /// 遵循源站配置。
    #[builder(into)]
    pub follow_origin: Option<FollowOrigin>,
}

/// 缓存键配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheKey {
    /// 是否开启全路径缓存，取值有： on：开启全路径缓存（即关闭参数忽略）； off：关闭全路径缓存（即开启参数忽略）。
    #[builder(into)]
    pub full_url_cache: Option<String>,
    /// 是否忽略大小写缓存，取值有： on：忽略； off：不忽略。
    #[builder(into)]
    pub ignore_case: Option<String>,
    /// CacheKey 中包含请求参数。
    #[builder(into)]
    pub query_string: Option<QueryString>,
}

/// 缓存预刷新
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CachePrefresh {
    /// 缓存预刷新配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 缓存预刷新百分比，取值范围：1-99。
    #[builder(into)]
    pub percent: Option<i64>,
}

/// 回源时携带客户端IP所属地域信息，值的格式为ISO-3166-1两位字母代码。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClientIpCountry {
    /// 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 存放客户端 IP 所属地域信息的请求头名称，当 Switch=on 时有效。 为空则使用默认值：EO-Client-IPCountry。
    #[builder(into)]
    pub header_name: Option<String>,
}

/// 存储客户端请求IP的头部信息配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClientIpHeader {
    /// 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 回源时，存放客户端 IP 的请求头名称。当 Switch 为 on 时，该参数必填。该参数不允许填写 X-Forwarded-For。
    #[builder(into)]
    pub header_name: Option<String>,
}

/// 规则引擎带有状态码的动作
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CodeAction {
    /// 功能名称，功能名称填写规范可调用接口 [查询规则引擎的设置参数](https://cloud.tencent.com/document/product/1552/80618) 查看。
    #[builder(into)]
    pub action: Option<String>,
    /// 操作参数。
    #[builder(into)]
    pub parameters: Option<Vec<RuleCodeActionParams>>,
}

/// 智能压缩配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Compression {
    /// 智能压缩配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 支持的压缩算法列表，取值有： brotli：brotli算法； gzip：gzip算法。
    #[builder(into)]
    pub algorithms: Option<Vec<String>>,
}

/// `CreateApplicationProxyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80694>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateApplicationProxyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 当 ProxyType=hostname 时，表示域名或子域名； 当 ProxyType=instance 时，表示代理名称。
    #[builder(into)]
    pub proxy_name: String,
    /// 调度模式，取值有： ip：表示Anycast IP调度； domain：表示CNAME调度。
    #[builder(into)]
    pub plat_type: String,
    /// 是否开启安全，取值有： 0：关闭安全； 1：开启安全。
    #[builder(into)]
    pub security_type: i64,
    /// 是否开启加速，取值有： 0：关闭加速； 1：开启加速。
    #[builder(into)]
    pub accelerate_type: i64,
    /// 四层代理模式，取值有： instance：表示实例模式。 不填写使用默认值instance。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_type: Option<String>,
    /// 会话保持时间，取值范围：30-3600，单位：秒。 不填写使用默认值600。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_persist_time: Option<u64>,
    /// Ipv6 访问配置。 不填写表示关闭 Ipv6 访问。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ipv6: Option<Ipv6>,
    /// 规则详细信息。 不填写则不创建规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub application_proxy_rules: Option<Vec<ApplicationProxyRule>>,
    /// 中国大陆加速优化配置。不填写表示关闭中国大陆加速优化。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub accelerate_mainland: Option<AccelerateMainland>,
}

/// `CreateApplicationProxyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80694>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateApplicationProxyResponse {
    /// 新增的四层代理应用ID。
    pub proxy_id: Option<String>,
}

/// `CreateApplicationProxyRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80693>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateApplicationProxyRuleRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 代理ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 协议，取值有： TCP：TCP协议； UDP：UDP协议。
    #[builder(into)]
    pub proto: String,
    /// 端口，支持格式： 80：80端口； 81-90：81至90端口。
    #[builder(into)]
    pub port: Vec<String>,
    /// 源站类型，取值有： custom：手动添加； loadbalancer：负载均衡； origins：源站组。
    #[builder(into)]
    pub origin_type: String,
    /// 源站信息： 当 OriginType 为 custom 时，表示一个或多个源站，如`\["8.8.8.8","9.9.9.9"\]` 或
    /// `OriginValue=\["test.com"\]`； 当 OriginType 为 loadbalancer
    /// 时，表示一个负载均衡，如`\["lb-xdffsfasdfs"\]`； 当 OriginType 为 origins
    /// 时，要求有且仅有一个元素，表示源站组ID，如`\["origin-537f5b41-162a-11ed-abaa-525400c5da15"\]`。
    #[builder(into)]
    pub origin_value: Vec<String>,
    /// 传递客户端IP，取值有： TOA：TOA（仅Proto=TCP时可选）； PPV1：Proxy Protocol传递，协议版本V1（仅Proto=TCP时可选）； PPV2：Proxy
    /// Protocol传递，协议版本V2； OFF：不传递。 默认值：OFF。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub forward_client_ip: Option<String>,
    /// 是否开启会话保持，取值有： true：开启； false：关闭。 默认值：false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_persist: Option<bool>,
    /// 会话保持的时间，单位为秒，只有当SessionPersist为true时，该值才会生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_persist_time: Option<u64>,
    /// 源站端口，支持格式： 单端口：80； 端口段：81-90，81至90端口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_port: Option<String>,
    /// 规则标签。默认值为空字符串。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_tag: Option<String>,
}

/// `CreateApplicationProxyRuleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80693>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateApplicationProxyRuleResponse {
    /// 规则ID
    pub rule_id: Option<String>,
}

/// `CreateRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80622>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRuleRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 规则名称，名称字符串长度 1～255。
    #[builder(into)]
    pub rule_name: String,
    /// 规则状态，取值有： enable: 启用； disable: 未启用。
    #[builder(into)]
    pub status: String,
    /// 规则内容。
    #[builder(into)]
    pub rules: Vec<Rule>,
    /// 规则标签。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<String>>,
}

/// `CreateRuleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80622>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRuleResponse {
    /// 规则 ID。
    pub rule_id: Option<String>,
}

/// DDoS配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DDoS {
    /// 开关，取值有： on：开启； off：关闭。
    pub switch: Option<String>,
}

/// https 服务端证书配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DefaultServerCertInfo {
    /// 服务器证书 ID。
    pub cert_id: Option<String>,
    /// 证书备注名。
    pub alias: Option<String>,
    /// 证书类型，取值有： default: 默认证书; upload:用户上传; managed:腾讯云托管。
    pub r#type: Option<String>,
    /// 证书过期时间。
    pub expire_time: Option<String>,
    /// 证书生效时间。
    pub effective_time: Option<String>,
    /// 证书公用名。
    pub common_name: Option<String>,
    /// 证书SAN域名。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subject_alt_name: Vec<String>,
    /// 部署状态，取值有： processing: 部署中； deployed: 已部署； failed: 部署失败。
    pub status: Option<String>,
    /// Status为失败时,此字段返回失败原因。
    pub message: Option<String>,
    /// 证书算法。
    pub sign_algo: Option<String>,
}

/// `DeleteApplicationProxyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80692>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteApplicationProxyRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 代理ID。
    #[builder(into)]
    pub proxy_id: String,
}

/// `DeleteApplicationProxyRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80691>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteApplicationProxyRuleRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 代理ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 规则ID。
    #[builder(into)]
    pub rule_id: String,
}

/// `DeleteRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80621>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 指定删除的规则 ID 列表。
    #[builder(into)]
    pub rule_ids: Vec<String>,
}

/// `DescribeApplicationProxiesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80690>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeApplicationProxiesRequest {
    /// 站点ID。该参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_id: Option<String>,
    /// 过滤条件，Filters.Values的上限为20。详细的过滤条件如下： proxy-id 按照【 代理ID 】进行过滤。代理ID形如：proxy-ev2sawbwfd。 类型：String
    /// 必选：否 zone-id 按照【 站点ID 】进行过滤。站点ID形如：zone-vawer2vadg。 类型：String 必选：否 rule-tag 按照【 规则标签
    /// 】对应用代理下的规则进行过滤。规则标签形如：rule-service-1。 类型：String 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页查询偏移量。默认为0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeApplicationProxiesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80690>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeApplicationProxiesResponse {
    /// 应用代理列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub application_proxies: Vec<ApplicationProxy>,
    /// 记录总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeDefaultCertificatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80603>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDefaultCertificatesRequest {
    /// 站点 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_id: Option<String>,
    /// 过滤条件，Filters.Values的上限为5。详细的过滤条件如下： zone-id 按照【 站点ID 】进行过滤。站点ID形如：zone-xxx。 类型：String 必选：是
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeDefaultCertificatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80603>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDefaultCertificatesResponse {
    /// 证书总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 默认证书列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub default_server_cert_info: Vec<DefaultServerCertInfo>,
}

/// `DescribeHostsSettingRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80620>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostsSettingRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询偏移量。默认值： 0，最小值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值： 100，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values的上限为20。详细的过滤条件如下： host：按照域名进行过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeHostsSettingResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80620>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostsSettingResponse {
    /// 域名列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_hosts: Vec<DetailHost>,
    /// 域名数量。
    pub total_number: Option<i64>,
}

/// `DescribeOriginProtectionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/84664>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeOriginProtectionRequest {
    /// 查询的站点ID集合。该参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_ids: Option<Vec<String>>,
    /// 过滤条件，Filters.Values的上限为20。详细的过滤条件如下： need-update 按照【 站点是否需要更新源站防护IP白名单 】进行过滤。 类型：String 必选：否
    /// 可选项： true：需要更新 false：无需更新 plan-support 按照【 站点套餐是否支持源站防护 】进行过滤。 类型：String 必选：否 可选项： true：支持
    /// false：不支持
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页查询偏移量，默认为0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeOriginProtectionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/84664>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeOriginProtectionResponse {
    /// 源站防护信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub origin_protection_info: Vec<OriginProtectionInfo>,
}

/// `DescribeRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80619>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 过滤条件，Filters.Values的上限为20。详细的过滤条件如下： rule-id：按照规则 ID 进行过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80619>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRulesResponse {
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 规则列表，按规则执行顺序从先往后排序。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rule_items: Vec<RuleItem>,
}

/// `DescribeRulesSettingRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80618>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRulesSettingRequest {}

/// `DescribeRulesSettingResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80618>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRulesSettingResponse {
    /// 规则引擎可应用匹配请求的设置列表及其详细建议配置信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub actions: Vec<RulesSettingAction>,
}

/// `DescribeZoneSettingRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80617>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeZoneSettingRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeZoneSettingResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80617>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeZoneSettingResponse {
    /// 站点配置。
    pub zone_setting: Option<ZoneSetting>,
}

/// 域名配置信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DetailHost {
    /// 站点ID。
    pub zone_id: Option<String>,
    /// 加速服务状态，取值为： process：部署中； online：已启动； offline：已关闭。
    pub status: Option<String>,
    /// 域名。
    pub host: Option<String>,
    /// 站点名称。
    pub zone_name: Option<String>,
    /// 分配的Cname域名
    pub cname: Option<String>,
    /// 资源ID。
    pub id: Option<String>,
    /// 实例ID。
    pub instance_id: Option<String>,
    /// 锁状态。
    pub lock: Option<i64>,
    /// 域名状态类型。
    pub mode: Option<i64>,
    /// 域名加速地域，取值有： global：全球； mainland：中国大陆； overseas：境外区域。
    pub area: Option<String>,
    /// 加速类型配置项。
    pub accelerate_type: Option<AccelerateType>,
    /// Https配置项。
    pub https: Option<Https>,
    /// 缓存配置项。
    pub cache_config: Option<CacheConfig>,
    /// 源站配置项。
    pub origin: Option<Origin>,
    /// 安全类型。
    pub security_type: Option<SecurityType>,
    /// 缓存键配置项。
    pub cache_key: Option<CacheKey>,
    /// 智能压缩配置项。
    pub compression: Option<Compression>,
    /// Waf防护配置项。
    pub waf: Option<Waf>,
    /// CC防护配置项。
    pub cc: Option<CC>,
    /// DDoS防护配置。
    #[serde(rename = "DDoS")]
    pub ddos: Option<DDoS>,
    /// 智能路由配置项。
    pub smart_routing: Option<SmartRouting>,
    /// Ipv6访问配置项。
    pub ipv6: Option<Ipv6>,
    /// 回源时是否携带客户端IP所属地域信息的配置。
    pub client_ip_country: Option<ClientIpCountry>,
}

/// 最新IP白名单列表相比于当前IP白名单列表的区别
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiffIPWhitelist {
    /// 最新IP白名单列表。
    pub latest_ip_whitelist: Option<IPWhitelist>,
    /// 最新IP白名单列表相比于当前IP白名单列表，新增部分。
    pub added_ip_whitelist: Option<IPWhitelist>,
    /// 最新IP白名单列表相比于当前IP白名单列表，删减部分。
    pub removed_ip_whitelist: Option<IPWhitelist>,
    /// 最新IP白名单列表相比于当前IP白名单列表，不变部分。
    pub no_change_ip_whitelist: Option<IPWhitelist>,
}

/// 访问协议强制 HTTPS 跳转配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ForceRedirect {
    /// 访问强制跳转配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 重定向状态码，取值有： 301：301跳转； 302：302跳转。
    #[builder(into)]
    pub redirect_status_code: Option<i64>,
}

/// Grpc配置项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Grpc {
    /// 是否开启 Grpc 配置，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// Hsts配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Hsts {
    /// 是否开启，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// MaxAge 数值。单位为秒，最大值为1天。
    #[builder(into)]
    pub max_age: Option<i64>,
    /// 是否包含子域名，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub include_sub_domains: Option<String>,
    /// 是否开启预加载，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub preload: Option<String>,
}

/// 域名 https 加速配置，默认为关闭状态
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Https {
    /// http2 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub http2: Option<String>,
    /// OCSP 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub ocsp_stapling: Option<String>,
    /// Tls 版本设置，取值有： TLSv1：TLSv1版本； TLSv1.1：TLSv1.1版本； TLSv1.2：TLSv1.2版本； TLSv1.3：TLSv1.3版本。
    /// 修改时必须开启连续的版本。
    #[builder(into)]
    pub tls_version: Option<Vec<String>>,
    /// HSTS 配置。
    #[builder(into)]
    pub hsts: Option<Hsts>,
    /// 证书配置。
    #[builder(into)]
    pub cert_info: Option<Vec<ServerCertInfo>>,
    /// 申请类型，取值有： apply：托管EdgeOne； none：不托管EdgeOne。 不填，默认取值为none。
    #[builder(into)]
    pub apply_type: Option<String>,
    /// 密码套件，取值有： loose-v2023：提供高兼容性，安全性一般，支持 TLS 1.0-1.3 密码套件； general-v2023：提供较高兼容性，安全性中等，支持 TLS
    /// 1.2-1.3 密码套件； strict-v2023：提供高安全性能，禁用所有含不安全隐患的加密套件，支持 TLS 1.2-1.3 密码套件。
    #[builder(into)]
    pub cipher_suite: Option<String>,
}

/// 源站防护IP白名单
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPWhitelist {
    /// IPv4列表。
    #[serde(
        rename = "IPv4",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ipv4: Vec<String>,
    /// IPv6列表。
    #[serde(
        rename = "IPv6",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ipv6: Vec<String>,
}

/// 图片优化配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageOptimize {
    /// 开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// Ipv6访问配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Ipv6 {
    /// Ipv6 访问功能配置，取值有： on：开启Ipv6访问功能； off：关闭Ipv6访问功能。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频即时处理配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct JITVideoProcess {
    /// 视频即时处理配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 浏览器缓存规则配置，用于设置 MaxAge 默认值，默认为关闭状态
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MaxAge {
    /// 是否遵循源站，取值有： on：遵循源站，忽略MaxAge 时间设置； off：不遵循源站，使用MaxAge 时间设置。
    #[builder(into)]
    pub follow_origin: Option<String>,
    /// MaxAge 时间设置，单位为秒，取值：0～315360000。 注意：时间为0，即不缓存。
    #[builder(into)]
    pub max_age_time: Option<i64>,
}

/// `ModifyApplicationProxyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80689>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyApplicationProxyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 代理 ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 当 ProxyType=hostname 时，表示域名或子域名； 当 ProxyType=instance 时，表示代理名称。
    #[builder(into)]
    pub proxy_name: String,
    /// 会话保持时间，取值范围：30-3600，单位：秒。 不填写保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_persist_time: Option<u64>,
    /// 四层代理模式，取值有： instance：表示实例模式。 不填写使用默认值instance。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_type: Option<String>,
    /// Ipv6 访问配置，不填写保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ipv6: Option<Ipv6>,
    /// 中国大陆加速优化配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub accelerate_mainland: Option<AccelerateMainland>,
}

/// `ModifyApplicationProxyRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80688>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyApplicationProxyRuleRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 代理ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 规则ID。
    #[builder(into)]
    pub rule_id: String,
    /// 源站类型，取值有： custom：手动添加； origins：源站组。
    #[builder(into)]
    pub origin_type: String,
    /// 端口，支持格式： 80：80端口； 81-90：81至90端口。
    #[builder(into)]
    pub port: Vec<String>,
    /// 协议，取值有： TCP：TCP协议； UDP：UDP协议。 不填保持原有值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proto: Option<String>,
    /// 源站信息： 当 OriginType 为 custom 时，表示一个或多个源站，如`\["8.8.8.8","9.9.9.9"\]` 或
    /// `OriginValue=\["test.com"\]`； 当 OriginType 为 origins
    /// 时，要求有且仅有一个元素，表示源站组ID，如`\["origin-537f5b41-162a-11ed-abaa-525400c5da15"\]`。 不填保持原有值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_value: Option<Vec<String>>,
    /// 传递客户端IP，取值有： TOA：TOA（仅Proto=TCP时可选）； PPV1：Proxy Protocol传递，协议版本V1（仅Proto=TCP时可选）； PPV2：Proxy
    /// Protocol传递，协议版本V2； OFF：不传递。 不填保持原有值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub forward_client_ip: Option<String>,
    /// 是否开启会话保持，取值有： true：开启； false：关闭。 不填为false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_persist: Option<bool>,
    /// 会话保持的时间，单位为秒，只有当SessionPersist为true时，该值才会生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_persist_time: Option<u64>,
    /// 源站端口，支持格式： 单端口：80； 端口段：81-90，81至90端口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_port: Option<String>,
    /// 规则标签。不填保持原有值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_tag: Option<String>,
}

/// `ModifyApplicationProxyRuleStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80687>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyApplicationProxyRuleStatusRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 代理ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 规则ID。
    #[builder(into)]
    pub rule_id: String,
    /// 状态，取值有： offline: 停用； online: 启用。
    #[builder(into)]
    pub status: String,
}

/// `ModifyApplicationProxyStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80686>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyApplicationProxyStatusRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 代理ID。
    #[builder(into)]
    pub proxy_id: String,
    /// 状态，取值有： offline: 停用； online: 启用。
    #[builder(into)]
    pub status: String,
}

/// `ModifyRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80616>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRuleRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 规则名称，字符串名称长度 1~255。
    #[builder(into)]
    pub rule_name: String,
    /// 规则内容。
    #[builder(into)]
    pub rules: Vec<Rule>,
    /// 规则 ID。
    #[builder(into)]
    pub rule_id: String,
    /// 规则状态，取值有： enable: 启用； disable: 未启用。
    #[builder(into)]
    pub status: String,
    /// 规则标签。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<String>>,
}

/// `ModifyRuleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80616>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRuleResponse {
    /// 规则 ID。
    pub rule_id: Option<String>,
}

/// `ModifyZoneSettingRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80614>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyZoneSettingRequest {
    /// 待变更的站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 缓存过期时间配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cache_config: Option<CacheConfig>,
    /// 节点缓存键配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cache_key: Option<CacheKey>,
    /// 浏览器缓存配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_age: Option<MaxAge>,
    /// 离线缓存配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offline_cache: Option<OfflineCache>,
    /// Quic 访问配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub quic: Option<Quic>,
    /// Post 请求传输配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub post_max_size: Option<PostMaxSize>,
    /// 智能压缩配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compression: Option<Compression>,
    /// Http2 回源配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub upstream_http2: Option<UpstreamHttp2>,
    /// 访问协议强制 Https 跳转配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_redirect: Option<ForceRedirect>,
    /// Https 加速配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub https: Option<Https>,
    /// 源站配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin: Option<Origin>,
    /// 智能加速配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub smart_routing: Option<SmartRouting>,
    /// WebSocket 配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub web_socket: Option<WebSocket>,
    /// 客户端 IP 回源请求头配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_ip_header: Option<ClientIpHeader>,
    /// 缓存预刷新配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cache_prefresh: Option<CachePrefresh>,
    /// Ipv6 访问配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ipv6: Option<Ipv6>,
    /// 回源时是否携带客户端 IP 所属地域信息的配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_ip_country: Option<ClientIpCountry>,
    /// Grpc 协议支持配置。 不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub grpc: Option<Grpc>,
    /// 网络错误日志记录配置。不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub network_error_logging: Option<NetworkErrorLogging>,
    /// 图片优化配置。 不填写表示关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_optimize: Option<ImageOptimize>,
    /// 标准 Debug 配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub standard_debug: Option<StandardDebug>,
    /// 视频即时处理配置。不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub jit_video_process: Option<JITVideoProcess>,
}

/// 网络错误日志记录配置项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NetworkErrorLogging {
    /// 是否开启网络错误日志记录配置，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 规则引擎常规类型的动作
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NormalAction {
    /// 功能名称，功能名称填写规范可调用接口 [查询规则引擎的设置参数](https://cloud.tencent.com/document/product/1552/80618) 查看。
    #[builder(into)]
    pub action: Option<String>,
    /// 参数。
    #[builder(into)]
    pub parameters: Option<Vec<RuleNormalActionParams>>,
}

/// 离线缓存是否开启
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OfflineCache {
    /// 离线缓存是否开启，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 源站配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Origin {
    /// 主源站列表。
    #[builder(into)]
    pub origins: Option<Vec<String>>,
    /// 备源站列表。
    #[builder(into)]
    pub backup_origins: Option<Vec<String>>,
    /// 回源协议配置，取值有： http：强制 http 回源； follow：协议跟随回源； https：强制 https 回源。
    #[builder(into)]
    pub origin_pull_protocol: Option<String>,
    /// 源站为腾讯云 COS 时，是否为私有访问 bucket，取值有： on：私有访问； off：公共访问。
    #[builder(into)]
    pub cos_private_access: Option<String>,
}

/// 源站防护信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginProtectionInfo {
    /// 站点ID。
    pub zone_id: Option<String>,
    /// 域名列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub hosts: Vec<String>,
    /// 代理ID列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub proxy_ids: Vec<String>,
    /// 当前版本的IP白名单。
    pub current_ip_whitelist: Option<IPWhitelist>,
    /// 该站点是否需要更新源站白名单，取值有： true ：需要更新IP白名单 ； false ：无需更新IP白名单。
    pub need_update: Option<bool>,
    /// 源站防护状态，取值有： online ：源站防护启用中 ； offline ：源站防护已停用 ； nonactivate ：源站防护未激活，仅在从未使用过源站防护功能的站点调用中返回。
    pub status: Option<String>,
    /// 站点套餐是否支持源站防护，取值有： true ：支持 ； false ：不支持。
    pub plan_support: Option<bool>,
    /// 最新IP白名单与当前IP白名单的对比。
    pub diff_ip_whitelist: Option<DiffIPWhitelist>,
}

/// POST请求上传文件流式传输最大限制
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PostMaxSize {
    /// 是否开启 POST 请求上传文件限制，平台默认为限制为32MB，取值有： on：开启限制； off：关闭限制。
    #[builder(into)]
    pub switch: Option<String>,
    /// 最大限制，该字段仅在 Switch 为 on 时生效，取值在 1MB 和 800MB 之间，单位字节。
    #[builder(into)]
    pub max_size: Option<i64>,
}

/// CacheKey中包含请求参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QueryString {
    /// CacheKey是否由QueryString组成，取值有： on：是； off：否。
    #[builder(into)]
    pub switch: Option<String>,
    /// CacheKey使用QueryString的方式，取值有： includeCustom：使用部分url参数； excludeCustom：排除部分url参数。
    #[builder(into)]
    pub action: Option<String>,
    /// 使用/排除的url参数数组。
    #[builder(into)]
    pub value: Option<Vec<String>>,
}

/// Quic配置项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Quic {
    /// 是否开启 Quic 配置，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 规则引擎HTTP请求头/响应头类型的动作
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RewriteAction {
    /// 功能名称，功能名称填写规范可调用接口 [查询规则引擎的设置参数](https://cloud.tencent.com/document/product/1552/80618) 查看。
    #[builder(into)]
    pub action: Option<String>,
    /// 参数。
    #[builder(into)]
    pub parameters: Option<Vec<RuleRewriteActionParams>>,
}

/// 规则引擎规则项，Conditions 数组内多个项的关系为 或，内层 Conditions 列表内多个项的关系为 且。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Rule {
    /// 执行功能判断条件。 注意：满足该数组内任意一项条件，功能即可执行。
    #[builder(into)]
    pub conditions: Option<Vec<RuleAndConditions>>,
    /// 执行的功能。注意：Actions 和 SubRules 不可都为空
    #[builder(into)]
    pub actions: Option<Vec<Action>>,
    /// 嵌套规则。注意：SubRules 和 Actions 不可都为空
    #[builder(into)]
    pub sub_rules: Option<Vec<SubRuleItem>>,
}

/// 规则引擎条件且关系条件列表
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleAndConditions {
    /// 规则引擎条件，该数组内所有项全部满足即判断该条件满足。
    #[builder(into)]
    pub conditions: Option<Vec<RuleCondition>>,
}

/// 规则引擎可应用于匹配请求的设置详细信息，可选参数配置项
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleChoicePropertiesItem {
    /// 参数名称。
    pub name: Option<String>,
    /// 参数值类型。 CHOICE：参数值只能在 ChoicesValue 中选择； TOGGLE：参数值为开关类型，可在 ChoicesValue 中选择；
    /// CUSTOM_NUM：参数值用户自定义，整型类型； CUSTOM_STRING：参数值用户自定义，字符串类型。
    pub r#type: Option<String>,
    /// 参数值的可选值。 注意：若参数值为用户自定义则该数组为空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub choices_value: Vec<String>,
    /// 数值参数的最小值，非数值参数或 Min 和 Max 值都为 0 则此项无意义。
    pub min: Option<i64>,
    /// 数值参数的最大值，非数值参数或 Min 和 Max 值都为 0 则此项无意义。
    pub max: Option<i64>,
    /// 参数值是否支持多选或者填写多个。
    pub is_multiple: Option<bool>,
    /// 是否允许为空。
    pub is_allow_empty: Option<bool>,
    /// 特殊参数。 为 NULL：RuleAction 选择 NormalAction； 成员参数 Id 为 Action：RuleAction 选择 RewirteAction； 成员参数 Id 为
    /// StatusCode：RuleAction 选择 CodeAction。
    pub extra_parameter: Option<RuleExtraParameter>,
}

/// 规则引擎条件使用StatusCode字段动作参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleCodeActionParams {
    /// 状态 Code。
    #[builder(into)]
    pub status_code: Option<i64>,
    /// 参数名称，参数填写规范可调用接口 [查询规则引擎的设置参数](https://cloud.tencent.com/document/product/1552/80618) 查看。
    #[builder(into)]
    pub name: Option<String>,
    /// 参数值。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 规则引擎参数详情信息，特殊参数类型。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleExtraParameter {
    /// 参数名，取值有： Action：修改 HTTP 头部所需参数，RuleAction 选择 RewirteAction； StatusCode：状态码相关功能所需参数，RuleAction 选择
    /// CodeAction。
    pub id: Option<String>,
    /// 参数值类型。 CHOICE：参数值只能在 Values 中选择； CUSTOM_NUM：参数值用户自定义，整型类型； CUSTOM_STRING：参数值用户自定义，字符串类型。
    pub r#type: Option<String>,
    /// 可选参数值。 注意：当 Id 的值为 StatusCode 时数组中的值为整型，填写参数值时请填写字符串的整型数值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub choices: Vec<String>,
}

/// 规则引擎规则详情
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleItem {
    /// 规则ID。
    pub rule_id: Option<String>,
    /// 规则名称，名称字符串长度 1~255。
    pub rule_name: Option<String>,
    /// 规则状态，取值有: enable: 启用； disable: 未启用。
    pub status: Option<String>,
    /// 规则内容。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rules: Vec<Rule>,
    /// 规则优先级, 值越大优先级越高，最小为 1。
    pub rule_priority: Option<i64>,
    /// 规则标签。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<String>,
}

/// 规则引擎条件常规动作参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleNormalActionParams {
    /// 参数名称，参数填写规范可调用接口 [查询规则引擎的设置参数](https://cloud.tencent.com/document/product/1552/80618) 查看。
    #[builder(into)]
    pub name: Option<String>,
    /// 参数值。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 规则引擎条件 HTTP 请求/响应头操作动作参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleRewriteActionParams {
    /// 功能参数名称，参数填写规范可调用接口 [查询规则引擎的设置参数](https://cloud.tencent.com/document/product/1552/80618) 查看。现在只有三种取值： add：添加 HTTP 头部； set：重写 HTTP 头部； del：删除 HTTP 头部。
    #[builder(into)]
    pub action: Option<String>,
    /// 参数名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 参数值。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 规则引擎可应用于匹配请求的设置详细信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RulesProperties {
    /// 值为参数名称。
    pub name: Option<String>,
    /// 数值参数的最小值，非数值参数或 Min 和 Max 值都为 0 则此项无意义。
    pub min: Option<i64>,
    /// 参数值的可选值。 注意：若参数值为用户自定义则该数组为空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub choices_value: Vec<String>,
    /// 参数值类型。 CHOICE：参数值只能在 ChoicesValue 中选择； TOGGLE：参数值为开关类型，可在 ChoicesValue 中选择；
    /// OBJECT：参数值为对象类型，ChoiceProperties 为改对象类型关联的属性； CUSTOM_NUM：参数值用户自定义，整型类型；
    /// CUSTOM_STRING：参数值用户自定义，字符串类型。 注意：当参数类型为 OBJECT 类型时，请注意参考 [示例2 参数为 OBJECT 类型的创建](https://cloud.tencent.com/document/product/1552/80622#.E7.A4.BA.E4.BE.8B2-.E4.BF.AE.E6.94.B9.E6.BA.90.E7.AB.99.E4.B8.BAIP.E5.9F.9F.E5.90.8D)
    pub r#type: Option<String>,
    /// 数值参数的最大值，非数值参数或 Min 和 Max 值都为 0 则此项无意义。
    pub max: Option<i64>,
    /// 参数值是否支持多选或者填写多个。
    pub is_multiple: Option<bool>,
    /// 是否允许为空。
    pub is_allow_empty: Option<bool>,
    /// 该参数对应的关联配置参数，属于调用接口的必填参数。 注意：如果可选参数无特殊新增参数则该数组为空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub choice_properties: Vec<RuleChoicePropertiesItem>,
    /// 为 NULL：无特殊参数，RuleAction 选择 NormalAction；
    pub extra_parameter: Option<RuleExtraParameter>,
}

/// 规则引擎可应用于匹配请求的设置列表及其详细信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RulesSettingAction {
    /// 功能名称，取值有： 访问URL 重写（AccessUrlRedirect）； 回源 URL 重写 （UpstreamUrlRedirect）； 自定义错误页面 (ErrorPage)；
    /// QUIC（QUIC）； WebSocket （WebSocket）； 视频拖拽（VideoSeek）； Token 鉴权（Authentication）；
    /// 自定义CacheKey（CacheKey）； 节点缓存 TTL （Cache）； 浏览器缓存 TTL（MaxAge）； 离线缓存（OfflineCache）；
    /// 智能加速（SmartRouting）； 分片回源（RangeOriginPull）； HTTP/2 回源（UpstreamHttp2）； Host Header 重写（HostHeader）；
    /// 强制 HTTPS（ForceRedirect）； 回源 HTTPS（OriginPullProtocol）； 缓存预刷新（CachePrefresh）； 智能压缩（Compression）；
    /// 修改 HTTP 请求头（RequestHeader）； 修改HTTP响应头（ResponseHeader）; 状态码缓存 TTL（StatusCodeCache）; Hsts；
    /// ClientIpHeader； TlsVersion； OcspStapling。
    pub action: Option<String>,
    /// 参数信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub properties: Vec<RulesProperties>,
}

/// 安全类型配置项。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityType {
    /// 安全类型开关，取值为： on：开启； off：关闭。
    pub switch: Option<String>,
}

/// 智能加速配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SmartRouting {
    /// 智能加速配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 支持标准debug结构体
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StandardDebug {
    /// Debug 功能开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 允许的客户端来源。支持填写 IPv4 以及 IPv6 的 IP/IP 段。0.0.0.0/0 表示允许所有 IPv4 客户端进行调试，::/0 表示允许所有 IPv6 客户端进行调试。
    #[builder(into)]
    pub allow_client_ip_list: Option<Vec<String>>,
    /// Debug 功能到期时间。超出设置的时间，则功能失效。
    #[builder(into)]
    pub expire_time: Option<String>,
}

/// 嵌套规则信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubRule {
    /// 执行功能判断条件。 注意：满足该数组内任意一项条件，功能即可执行。
    #[builder(into)]
    pub conditions: Option<Vec<RuleAndConditions>>,
    /// 执行的功能。
    #[builder(into)]
    pub actions: Option<Vec<Action>>,
}

/// 规则引擎嵌套规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubRuleItem {
    /// 嵌套规则信息。
    #[builder(into)]
    pub rules: Option<Vec<SubRule>>,
    /// 规则标签。
    #[builder(into)]
    pub tags: Option<Vec<String>>,
}

/// Http2回源配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpstreamHttp2 {
    /// http2 回源配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 无
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Waf {
    /// Waf开关，取值为： on：开启； off：关闭。
    pub switch: Option<String>,
    /// 策略ID。
    pub policy_id: Option<i64>,
}

/// WebSocket配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WebSocket {
    /// WebSocket 超时时间配置开关，取值有： on：使用Timeout作为WebSocket超时时间； off：平台仍支持WebSocket连接，此时使用系统默认的15秒为超时时间。
    #[builder(into)]
    pub switch: Option<String>,
    /// 超时时间，单位为秒，最大超时时间120秒。
    #[builder(into)]
    pub timeout: Option<i64>,
}

/// 站点配置。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ZoneSetting {
    /// 站点名称。
    pub zone_name: Option<String>,
    /// 站点加速区域信息，取值有： mainland：中国境内加速； overseas：中国境外加速。
    pub area: Option<String>,
    /// 节点缓存键配置。
    pub cache_key: Option<CacheKey>,
    /// Quic访问配置。
    pub quic: Option<Quic>,
    /// POST请求传输配置。
    pub post_max_size: Option<PostMaxSize>,
    /// 智能压缩配置。
    pub compression: Option<Compression>,
    /// Http2回源配置。
    pub upstream_http2: Option<UpstreamHttp2>,
    /// 访问协议强制Https跳转配置。
    pub force_redirect: Option<ForceRedirect>,
    /// 缓存过期时间配置。
    pub cache_config: Option<CacheConfig>,
    /// 源站配置。
    pub origin: Option<Origin>,
    /// 智能加速配置。
    pub smart_routing: Option<SmartRouting>,
    /// 浏览器缓存配置。
    pub max_age: Option<MaxAge>,
    /// 离线缓存配置。
    pub offline_cache: Option<OfflineCache>,
    /// WebSocket配置。
    pub web_socket: Option<WebSocket>,
    /// 客户端IP回源请求头配置。
    pub client_ip_header: Option<ClientIpHeader>,
    /// 缓存预刷新配置。
    pub cache_prefresh: Option<CachePrefresh>,
    /// Ipv6访问配置。
    pub ipv6: Option<Ipv6>,
    /// Https 加速配置。
    pub https: Option<Https>,
    /// 回源时是否携带客户端IP所属地域信息的配置。
    pub client_ip_country: Option<ClientIpCountry>,
    /// Grpc协议支持配置。
    pub grpc: Option<Grpc>,
    /// 网络错误日志记录配置。
    pub network_error_logging: Option<NetworkErrorLogging>,
    /// 图片优化相关配置。
    pub image_optimize: Option<ImageOptimize>,
    /// 中国大陆加速优化配置。
    pub accelerate_mainland: Option<AccelerateMainland>,
    /// 标准 Debug 配置。
    pub standard_debug: Option<StandardDebug>,
    /// 视频即时处理配置。
    pub jit_video_process: Option<JITVideoProcess>,
}
