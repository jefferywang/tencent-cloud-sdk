//! 负载均衡相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 各个健康检查区域下源站的健康状态。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckRegionHealthStatus {
    /// 健康检查区域，ISO-3166-1 两位字母代码。
    pub region: Option<String>,
    /// 单健康检查区域下探测源站的健康状态，取值有： Healthy：健康； Unhealthy：不健康； Undetected：未探测到数据。
    /// 说明：单健康检查区域下所有源站为健康，则状态为健康，否则为不健康。
    pub healthy: Option<String>,
    /// 源站健康状态。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub origin_health_status: Vec<OriginHealthStatus>,
}

/// `CreateLoadBalancerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111970>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateLoadBalancerRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 实例名称，可输入 1-200 个字符，允许字符为 a-z，A-Z，0-9，_，-。
    #[builder(into)]
    pub name: String,
    /// 实例类型，取值有： HTTP_V2：HTTP 专用型（V2），支持添加 HTTP
    /// 专用型和通用型源站组，仅支持被站点加速相关服务引用（如域名服务和规则引擎）。该实例类型支持选择发起探测的区域，可显著降低探测请求量但对源站的健康感知灵敏度更低； HTTP：HTTP
    /// 专用型（V1），支持添加 HTTP 专用型和通用型源站组，仅支持被站点加速相关服务引用（如域名服务和规则引擎）。该实例类型不支持选择发起探测的区域，探测请求量较大但对源站的健康感知灵敏度更高；
    /// GENERAL：通用型，仅支持添加通用型源站组，能被站点加速服务（如域名服务和规则引擎）和四层代理引用。该实例类型不支持选择发起探测的区域，探测请求量较大但对源站的健康感知灵敏度更高。
    #[builder(into)]
    pub r#type: String,
    /// 源站组列表及其对应的容灾调度优先级。详情请参考 快速创建负载均衡实例 中的示例场景。
    #[builder(into)]
    pub origin_groups: Vec<OriginGroupInLoadBalancer>,
    /// 健康检查策略。详情请参考 健康检查策略介绍 。不填写时，默认为不启用健康检查。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub health_checker: Option<HealthChecker>,
    /// 源站组间的流量调度策略，取值有： Pritory：按优先级顺序进行故障转移。 默认值为 Pritory。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub steering_policy: Option<String>,
    /// 实际访问某源站失败时的请求重试策略，详情请参考 请求重试策略介绍 ，取值有： OtherOriginGroup：单次请求失败后，请求优先重试下一优先级源站组；
    /// OtherRecordInOriginGroup：单次请求失败后，请求优先重试同源站组内的其他源站。 默认值为 OtherRecordInOriginGroup。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub failover_policy: Option<String>,
}

/// `CreateLoadBalancerResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111970>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateLoadBalancerResponse {
    /// 负载均衡实例 ID。
    pub instance_id: Option<String>,
}

/// `CreateOriginGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80598>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateOriginGroupRequest {
    /// 站点 ID
    #[builder(into)]
    pub zone_id: String,
    /// 源站记录信息，此参数必填。
    #[builder(into)]
    pub records: Vec<OriginRecord>,
    /// 源站组名称，可输入1 – 200个字符，允许的字符为 a – z, A – Z, 0 – 9, _, – 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 源站组类型，此参数必填，取值有： GENERAL：通用型源站组，仅支持添加 IP/域名 源站，可以被域名服务、规则引擎、四层代理、通用型负载均衡、HTTP 专用型负载均衡引用； HTTP：
    /// HTTP 专用型源站组，支持添加 IP/域名、对象存储源站作为源站，无法被四层代理引用，仅支持被添加加速域名、规则引擎-修改源站、HTTP 专用型负载均衡引用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 回源 Host Header，仅 Type = HTTP 时传入生效，规则引擎修改 Host Header 配置优先级高于源站组的 Host Header。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_header: Option<String>,
}

/// `CreateOriginGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80598>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateOriginGroupResponse {
    /// 源站组ID。
    pub origin_group_id: Option<String>,
}

/// 负载均衡实例 HTTP/HTTPS 健康检查策略下可配置的自定义头部。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomizedHeader {
    /// 自定义头部 Key。
    #[builder(into)]
    pub key: Option<String>,
    /// 自定义头部 Value。
    #[builder(into)]
    pub value: Option<String>,
}

/// `DeleteLoadBalancerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111973>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteLoadBalancerRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 负载均衡实例 ID。
    #[builder(into)]
    pub instance_id: String,
}

/// `DeleteOriginGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80596>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteOriginGroupRequest {
    /// 站点 ID
    #[builder(into)]
    pub zone_id: String,
    /// 源站组 ID，此参数必填。
    #[builder(into)]
    pub group_id: String,
}

/// `DescribeLoadBalancerListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111972>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLoadBalancerListRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目，默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values 的上限为 20。该参数不填写时，返回当前 zone-id 下所有负载均衡实例信息。详细的过滤条件如下：
    /// InstanceName：按照负载均衡实例名称进行过滤； InstanceId：按照负载均衡实例 ID 进行过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeLoadBalancerListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111972>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLoadBalancerListResponse {
    /// 负载均衡实例总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 负载均衡实例列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub load_balancer_list: Vec<LoadBalancer>,
}

/// `DescribeOriginGroupHealthStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111971>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeOriginGroupHealthStatusRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 负载均衡实例 ID。
    #[builder(into)]
    pub lb_instance_id: String,
    /// 源站组 ID。不填写时默认获取负载均衡下所有源站组的健康状态。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_group_ids: Option<Vec<String>>,
}

/// `DescribeOriginGroupHealthStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111971>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeOriginGroupHealthStatusResponse {
    /// 源站组下源站的健康状态。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub origin_group_health_status_list: Vec<OriginGroupHealthStatusDetail>,
}

/// `DescribeOriginGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80594>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeOriginGroupRequest {
    /// 站点ID，此参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_id: Option<String>,
    /// 分页查询偏移量，不填默认为0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目，不填默认为20，取值：1-1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values的上限为20。详细的过滤条件如下： origin-group-id：按照源站组 ID 进行过滤，不支持模糊查询。源站组 ID
    /// 形如：origin-2ccgtb24-7dc5-46s2-9r3e-95825d53dwe3a； origin-group-name：
    /// 按照源站组名称进行过滤，使用模糊查询时，仅支持填写一个源站组名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
}

/// `DescribeOriginGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80594>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeOriginGroupResponse {
    /// 记录总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 源站组信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub origin_groups: Vec<OriginGroup>,
}

/// 负载均衡实例健康检查策略。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HealthChecker {
    /// 健康检查策略，取值有： HTTP； HTTPS； TCP； UDP； ICMP Ping； NoCheck。 注意：NoCheck 表示不启用健康检查策略。
    pub r#type: Option<String>,
    /// 检查端口。当 Type=HTTP 或 Type=HTTPS 或 Type=TCP 或 Type=UDP 时为必填。
    #[builder(into)]
    pub port: Option<u64>,
    /// 检查频率，表示多久发起一次健康检查任务，单位为秒。可配置 10-600 秒。
    #[builder(into)]
    pub interval: Option<u64>,
    /// 每一次健康检查的超时时间，若健康检查消耗时间大于此值，则检查结果判定为“不健康”， 单位为秒，默认值为 5s，取值必须小于 Interval。
    #[builder(into)]
    pub timeout: Option<u64>,
    /// 健康阈值，表示连续几次健康检查结果为"健康"，则判断源站为"健康"，单位为次，默认 3 次，最小取值 1 次。
    #[builder(into)]
    pub health_threshold: Option<u64>,
    /// 不健康阈值，表示连续几次健康检查结果为"不健康"，则判断源站为"不健康"，单位为次，默认 2 次。
    #[builder(into)]
    pub critical_threshold: Option<u64>,
    /// 该参数仅当 Type=HTTP 或 Type=HTTPS 时有效，表示探测路径，需要填写完整的 host/path，不包含协议部分，例如：www.example.com/test。
    #[builder(into)]
    pub path: Option<String>,
    /// 探测请求 Host Header 策略，仅当 Type=HTTP 或 Type=HTTPS ，且实例类型为 HTTP 专用型（V2）时生效。取值有： FollowCheckURL：遵循探测
    /// URL 指定的 Host，即 HealthChecker.Path 字段中的 Host 部分将作为探测的 Host 地址； FollowOriginGroup：遵循源站组配置的回源 Host
    /// Header，即探测时使用本次探测源站所在源站组的 OriginGroup.HostHeader 字段值作为探测 Host 地址，若该源站组未配置 HostHeader，则使用
    /// HealthChecker.Path 字段中的 Host 部分作为探测的 Host 地址； FollowOrigin：遵循源站地址，即探测时使用本次探测源站所在源站组中对应源站记录的
    /// OriginGroup.Records\[N\].Record 字段值（即源站本身地址）作为探测的 Host 地址。 默认为 FollowCheckURL。
    #[builder(into)]
    pub host_header_policy: Option<String>,
    /// 该参数仅当 Type=HTTP 或 Type=HTTPS 时有效，表示请求方法，取值有： GET； HEAD。
    #[builder(into)]
    pub method: Option<String>,
    /// 该参数仅当 Type=HTTP 或 Type=HTTPS 时有效，表示探测节点向源站发起健康检查时，响应哪些状态码可用于认定探测结果为健康。
    #[builder(into)]
    pub expected_codes: Option<Vec<String>>,
    /// 该参数仅当 Type=HTTP 或 Type=HTTPS 时有效，表示探测请求携带的自定义 HTTP 请求头，至多可配置 10 个。
    #[builder(into)]
    pub headers: Option<Vec<CustomizedHeader>>,
    /// 该参数仅当 Type=HTTP 或 Type=HTTPS 时有效，表示是否启用遵循 301/302 重定向。启用后，301/302 默认为"健康"的状态码，默认跳转 3 次。
    #[builder(into)]
    pub follow_redirect: Option<String>,
    /// 该参数仅当 Type=UDP 时有效，表示健康检查发送的内容。只允许 ASCII 可见字符，最大长度限制 500 个字符。
    #[builder(into)]
    pub send_context: Option<String>,
    /// 该参数仅当 Type=UDP 时有效，表示健康检查期望源站返回结果。只允许 ASCII 可见字符，最大长度限制 500 个字符。
    #[builder(into)]
    pub recv_context: Option<String>,
    /// 健康检查探测集群。指定本负载均衡实例发起健康探测的集群区域范围，探测集群地区分布详见 健康检查策略介绍 ，仅 HTTP 专用型（V2）版本负载均衡实例支持设置。取值有：
    /// global：由全球所有区域的探测集群发起探测，包括中国大陆区域以及非中国大陆区域，各个区域的集群独立维护各自的探测结果；
    /// mainland_china：仅由中国大陆区域的探测集群发起探测，当前中国大陆区域共用一个探测集群，探测结果由中国大陆区域的探测集群维护，其他区域跟随中国大陆区域的集群的探测结果；
    /// overseas：仅由非中国大陆区域的探测集群发起探测，当前非中国大陆区域包含多个地区的探测集群，探测结果由各个地区的探测集群独立维护，中国大陆区域的探测结果由所有其他地区的探测集群的探测结果汇总生成。
    /// 默认为 global。
    #[builder(into)]
    pub probe_cluster: Option<String>,
}

/// 负载均衡实例信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LoadBalancer {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 实例名称，可输入 1-200 个字符，允许字符为 a-z，A-Z，0-9，_，-。
    pub name: Option<String>,
    /// 实例类型，取值有： HTTP_V2：HTTP 专用型（V2），支持添加 HTTP
    /// 专用型和通用型源站组，仅支持被站点加速相关服务引用（如域名服务和规则引擎）。该实例类型支持选择发起探测的区域，可显著降低探测请求量但对源站的健康感知灵敏度更低； HTTP：HTTP
    /// 专用型（V1），支持添加 HTTP 专用型和通用型源站组，仅支持被站点加速相关服务引用（如域名服务和规则引擎）。该实例类型不支持选择发起探测的区域，探测请求量较大但对源站的健康感知灵敏度更高；
    /// GENERAL：通用型，仅支持添加通用型源站组，能被站点加速服务（如域名服务和规则引擎）和四层代理引用。该实例类型不支持选择发起探测的区域，探测请求量较大但对源站的健康感知灵敏度更高。
    pub r#type: Option<String>,
    /// 健康检查策略。详情请参考 健康检查策略介绍 。
    pub health_checker: Option<HealthChecker>,
    /// 源站组间的流量调度策略，取值有： Pritory：按优先级顺序进行故障转移 。
    pub steering_policy: Option<String>,
    /// 实际访问某源站失败时的请求重试策略，详情请参考 请求重试策略介绍 ，取值有： OtherOriginGroup：单次请求失败后，请求优先重试下一优先级源站组；
    /// OtherRecordInOriginGroup：单次请求失败后，请求优先重试同源站组内的其他源站。
    pub failover_policy: Option<String>,
    /// 源站组健康状态。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub origin_group_health_status: Vec<OriginGroupHealthStatus>,
    /// 负载均衡状态，取值有： Pending：部署中； Deleting：删除中； Running：已生效。
    pub status: Option<String>,
    /// 该负载均衡实例绑的四层代理实例的列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub l4_used_list: Vec<String>,
    /// 该负载均衡实例绑定的七层域名列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub l7_used_list: Vec<String>,
    /// 负载均衡被引用实例的列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub references: Vec<OriginGroupReference>,
}

/// `ModifyLoadBalancerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111969>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyLoadBalancerRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 负载均衡实例 ID。
    #[builder(into)]
    pub instance_id: String,
    /// 实例名称，可输入 1-200 个字符，允许字符为 a-z，A-Z，0-9，_，-。不填写表示维持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 源站组列表及其对应的容灾调度优先级。详情请参考 [快速创建负载均衡实例](https://cloud.tencent.com/document/product/1552/104223) 中的示例场景。不填写表示维持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_groups: Option<Vec<OriginGroupInLoadBalancer>>,
    /// 健康检查策略。详情请参考 [健康检查策略介绍](https://cloud.tencent.com/document/product/1552/104228)。不填写表示维持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub health_checker: Option<HealthChecker>,
    /// 源站组间的流量调度策略，取值有： Pritory：按优先级顺序进行故障转移 。 不填写表示维持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub steering_policy: Option<String>,
    /// 实际访问某源站失败时的请求重试策略，详情请参考 [请求重试策略介绍](https://cloud.tencent.com/document/product/1552/104227)，取值有： OtherOriginGroup：单次请求失败后，请求优先重试下一优先级源站组；
    /// OtherRecordInOriginGroup：单次请求失败后，请求优先重试同源站组内的其他源站。 不填写表示维持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub failover_policy: Option<String>,
}

/// `ModifyOriginGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80592>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyOriginGroupRequest {
    /// 站点 ID
    #[builder(into)]
    pub zone_id: String,
    /// 源站组 ID，此参数必填。
    #[builder(into)]
    pub group_id: String,
    /// 源站组名称，不填保持原有配置，可输入1 – 200个字符，允许的字符为 a – z, A – Z, 0 – 9, _, – 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 源站组类型，取值有： GENERAL：通用型源站组，仅支持添加 IP/域名 源站，可以被域名服务、规则引擎、四层代理、通用型负载均衡引用； HTTP： HTTP专用型源站组，支持添加
    /// IP/域名、对象存储源站，无法被四层代理引用。 不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 源站记录信息，不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub records: Option<Vec<OriginRecord>>,
    /// 回源 Host Header，仅 Type = HTTP 时生效， 不填或者填空表示不配置回源Host，规则引擎修改 Host Header 配置优先级高于源站组的 Host Header。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_header: Option<String>,
}

/// 源站组信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginGroup {
    /// 源站组ID。
    pub group_id: Option<String>,
    /// 源站组名称。
    pub name: Option<String>,
    /// 源站组类型，取值有： GENERAL：通用型源站组； HTTP： HTTP专用型源站组。
    pub r#type: Option<String>,
    /// 源站记录信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub records: Vec<OriginRecord>,
    /// 源站组被引用实例列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub references: Vec<OriginGroupReference>,
    /// 源站组创建时间。
    pub create_time: Option<String>,
    /// 源站组更新时间。
    pub update_time: Option<String>,
    /// 回源Host Header。
    pub host_header: Option<String>,
}

/// 源站组健康状态。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginGroupHealthStatus {
    /// 源站组 ID。
    pub origin_group_id: Option<String>,
    /// 源站组名。
    pub origin_group_name: Option<String>,
    /// 源站组类型，取值有： HTTP：HTTP 专用型； GENERAL：通用型。
    pub origin_type: Option<String>,
    /// 优先级。
    pub priority: Option<String>,
    /// 源站组里各源站的健康状态。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub origin_health_status: Vec<OriginHealthStatus>,
}

/// 源站组健康状态详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginGroupHealthStatusDetail {
    /// 源站组 ID。
    pub origin_group_id: Option<String>,
    /// 根据所有探测区域的结果综合决策出来的源站组下各个源站的健康状态。超过一半的地域判定该源站不健康，则对应状态为不健康，否则为健康。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub origin_health_status: Vec<OriginHealthStatus>,
    /// 各个健康检查区域下源站的健康状态。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub check_region_health_status: Vec<CheckRegionHealthStatus>,
}

/// 负载均衡实例中需要绑定的源站组和优先级关系。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginGroupInLoadBalancer {
    /// 优先级，填写格式为 "priority_" "数字"，最高优先级为 "priority_1"。参考取值有： priority_1：第一优先级； priority_2：第二优先级；
    /// priority_3：第三优先级。 其他优先级可以将数字递增，最多可以递增至 "priority_10"。
    #[builder(into)]
    pub priority: Option<String>,
    /// 源站组 ID。
    #[builder(into)]
    pub origin_group_id: Option<String>,
}

/// 源站组引用服务。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginGroupReference {
    /// 引用服务类型，取值有： acceleration-domain: 加速域名； rule-engine: 规则引擎； load-balancer: 负载均衡；
    /// application-proxy: 四层代理。
    pub instance_type: Option<String>,
    /// 引用类型的实例ID。
    pub instance_id: Option<String>,
    /// 引用类型的实例名称。
    pub instance_name: Option<String>,
    /// 引用站点ID。
    pub zone_id: Option<String>,
    /// 引用站点名称。
    pub zone_name: Option<String>,
    /// 引用站点别名。
    pub alias_zone_name: Option<String>,
}

/// 源站组里的源站健康状态。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginHealthStatus {
    /// 源站。
    pub origin: Option<String>,
    /// 源站健康状态，取值有： Healthy：健康； Unhealthy：不健康； Undetected：未探测到数据。
    pub healthy: Option<String>,
}

/// 源站组记录
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginRecord {
    /// 源站记录值，不包含端口信息，可以为：IPv4，IPv6，域名格式。
    #[builder(into)]
    pub record: Option<String>,
    /// 源站类型，取值有： IP_DOMAIN：IPV4、IPV6、域名类型源站； COS：COS源。 AWS_S3：AWS S3对象存储源站。
    pub r#type: Option<String>,
    /// 源站记录ID。
    #[builder(into)]
    pub record_id: Option<String>,
    /// 【源站权重】：用于控制流量分配优先级的参数，取值范围：0-100（整数）： 空值：不设置权重，系统按默认策略调度； 0
    /// 值：明确设置权重为0，流量将不会分配到该源站，注意事项：必须确保至少有一个源站的权重值大于0； 正常值：数值越大分配流量越多 ；
    #[builder(into)]
    pub weight: Option<u64>,
    /// 是否私有鉴权，当源站类型 RecordType=COS/AWS_S3 时生效，取值有： true：使用私有鉴权； false：不使用私有鉴权。 不填写，默认值为：false。
    #[builder(into)]
    pub private: Option<bool>,
    /// 私有鉴权参数，当源站类型Private=true时有效。
    #[builder(into)]
    pub private_parameters: Option<Vec<PrivateParameter>>,
}
