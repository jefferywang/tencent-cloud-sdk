//! 计费相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 计费数据项。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BillingData {
    /// 数据时间戳。
    pub time: Option<String>,
    /// 数值。
    pub value: Option<u64>,
    /// 数据点所属站点 ID。若使用内容标识符功能，则该项值为内容标识符。
    pub zone_id: Option<String>,
    /// 数据点所属域名。
    pub host: Option<String>,
    /// 数据点所属四层代理实例 ID。
    pub proxy_id: Option<String>,
    /// 数据点所属计费大区 ID。计费大区以实际服务用户客户端的 EdgeOne 节点所在区域为准。取值有： CH：中国大陆境内 AF：非洲 AS1：亚太一区 AS2：亚太二区 AS3：亚太三区
    /// EU：欧洲 MidEast：中东 NA：北美 SA：南美
    pub region_id: Option<String>,
}

/// 计费数据过滤条件。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BillingDataFilter {
    /// 参数名称。
    pub r#type: Option<String>,
    /// 参数值。
    #[builder(into)]
    pub value: Option<String>,
}

/// `BindZoneToPlanRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/83042>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct BindZoneToPlanRequest {
    /// 未绑定套餐的站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 待绑定的目标套餐ID。
    #[builder(into)]
    pub plan_id: String,
}

/// `CreatePlanForZoneRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80607>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePlanForZoneRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 所要购买套餐的类型，取值有： sta: 全球内容分发网络（不包括中国大陆）标准版套餐； sta_with_bot: 全球内容分发网络（不包括中国大陆）标准版套餐附带bot管理； sta_cm:
    /// 中国大陆内容分发网络标准版套餐； sta_cm_with_bot: 中国大陆内容分发网络标准版套餐附带bot管理； sta_global ：全球内容分发网络（包括中国大陆）标准版套餐；
    /// sta_global_with_bot ：全球内容分发网络（包括中国大陆）标准版套餐附带bot管理； ent: 全球内容分发网络（不包括中国大陆）企业版套餐； ent_with_bot:
    /// 全球内容分发网络（不包括中国大陆）企业版套餐附带bot管理； ent_cm: 中国大陆内容分发网络企业版套餐； ent_cm_with_bot: 中国大陆内容分发网络企业版套餐附带bot管理。
    /// ent_global ：全球内容分发网络（包括中国大陆）企业版套餐； ent_global_with_bot ：全球内容分发网络（包括中国大陆）企业版套餐附带bot管理。
    /// 当前账户可购买套餐类型请以 DescribeAvailablePlans 返回为准。
    #[builder(into)]
    pub plan_type: String,
}

/// `CreatePlanForZoneResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80607>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreatePlanForZoneResponse {
    /// 购买的资源名字列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub resource_names: Vec<String>,
    /// 购买的订单号列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deal_names: Vec<String>,
}

/// `CreatePlanRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105771>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePlanRequest {
    /// 订阅的套餐类型，取值有： personal：个人版套餐，预付费套餐； basic：基础版套餐，预付费套餐； standard：标准版套餐，预付费套餐；
    /// enterprise：企业版套餐，后付费套餐。 订阅预付费套餐时，请确保账号内有足够余额，余额不足会产生一个待支付的订单。 计费概述参考 [Edgeone计费概述](https://cloud.tencent.com/document/product/1552/94156) 不同套餐区别参考 [Edgeone计费套餐选型对比](https://cloud.tencent.com/document/product/1552/94165)
    #[builder(into)]
    pub plan_type: String,
    /// 是否自动使用代金券，取值有： true：是； false：否。 该参数仅在 PlanType 为 personal, basic, standard 时有效。 不填写使用默认值 false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_use_voucher: Option<String>,
    /// 订阅预付费套餐参数，PlanType 为 personal, basic, standard 时，可以选填该参数，用于传入套餐的订阅时长和是否开启自动续费。 不填该参数时，默认开通套餐时长为
    /// 1 个月，不开启自动续费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prepaid_plan_param: Option<PrepaidPlanParam>,
}

/// `CreatePlanResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105771>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreatePlanResponse {
    /// 套餐 ID，形如 edgeone-2unuvzjmmn2q。
    pub plan_id: Option<String>,
    /// 订单号。
    pub deal_name: Option<String>,
}

/// `DescribeAvailablePlansRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80606>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAvailablePlansRequest {}

/// `DescribeAvailablePlansResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80606>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAvailablePlansResponse {
    /// 当前账户可购买套餐类型及相关信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub plan_info: Vec<PlanInfo>,
}

/// `DescribeBillingDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103562>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBillingDataRequest {
    /// 起始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。查询时间范围（`EndTime` – `StartTime`）需小于等于 31 天。
    #[builder(into)]
    pub end_time: String,
    /// 站点 ID 集合，此参数必填。最多传入 100 个站点 ID。若需查询腾讯云主账号下所有站点数据，请用 `*` 代替，查询账号级别数据需具备本接口全部站点资源权限。
    #[builder(into)]
    pub zone_ids: Vec<String>,
    /// 指标列表，取值如下： 四/七层加速流量： acc_flux: 内容加速流量，单位为 Byte； smt_flux: 智能加速流量，单位为 Byte； l4_flux: 四层加速流量，单位为
    /// Byte； sec_flux: 独立防护流量，单位为 Byte； zxctg_flux: 中国大陆网络优化流量，单位为 Byte。 四/七层加速带宽: acc_bandwidth:
    /// 内容加速带宽，单位为 bps； smt_bandwidth: 智能加速带宽，单位为 bps； l4_bandwidth: 四层加速带宽，单位为 bps； sec_bandwidth:
    /// 独立防护带宽，单位为 bps； zxctg_bandwidth: 中国大陆网络优化带宽，单位为 bps。 HTTP/HTTPS 安全请求数： sec_request_clean:
    /// HTTP/HTTPS 请求，单位为次。 增值服务用量： smt_request_clean: 智能加速请求，单位为次； quic_request: QUIC 请求，单位为次；
    /// bot_request_clean: Bot 请求，单位为次； cls_count: 实时日志推送条数，单位为条； ddos_bandwidth: 弹性 DDoS 防护带宽，单位为 bps。
    /// 边缘计算用量： edgefunction_request：边缘函数请求数，单位为次； edgefunction_cpu_time：边缘函数CPU处理时间，单位为毫秒。 媒体处理用量：
    /// total_transcode：所有规格音频，视频即时转码，转封装时长，单位为秒； remux：转封装时长，单位为秒； transcode_audio：音频转码时长，单位为秒；
    /// transcode_H264_SD：H.264 编码方式的标清视频（短边 <= 480 px）时长，单位为秒； transcode_H264_HD：H.264 编码方式的高清视频（短边 <=
    /// 720 px）时长，单位为秒； transcode_H264_FHD：H.264 编码方式的全高清视频（短边 <= 1080 px）时长，单位为秒；
    /// transcode_H264_2K：H.264 编码方式的 2K 视频（短边 <= 1440 px）时长，单位为秒。
    #[builder(into)]
    pub metric_name: String,
    /// 查询时间粒度，取值有： 5min：5 分钟粒度； hour：1 小时粒度； day：1 天粒度。
    #[builder(into)]
    pub interval: String,
    /// 过滤条件，详细的过滤条件取值如下： host：按照域名进行过滤。示例值：test.example.com。 proxy-id：按照四层代理实例 ID
    /// 进行过滤。示例值：sid-2rugn89bkla9。 region-id：按照计费大区进行过滤。可选项如下： CH：中国大陆境内 AF：非洲 AS1：亚太一区 AS2：亚太二区
    /// AS3：亚太三区 EU：欧洲 MidEast：中东 NA：北美 SA：南美 说明：相同 `Type` 的 `BillingDataFilter` 之间为“或”关系，不同 `Type` 的
    /// `BillingDataFilter` 之间为“且”关系。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<BillingDataFilter>>,
    /// 分组聚合维度。最多允许同时按照两种维度进行分组。取值如下： zone-id：按照站点 ID 进行分组，若使用了内容标识符功能，则优先按照内容标识符分组； host：按照域名进行分组；
    /// proxy-id：按照四层代理实例 ID 进行分组； region-id：按照计费大区进行分组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_by: Option<Vec<String>>,
}

/// `DescribeBillingDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/103562>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBillingDataResponse {
    /// 数据点列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<BillingData>,
}

/// `DescribePlansRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/118485>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePlansRequest {
    /// 过滤条件，Filters.Values 的上限为 20。详细的过滤条件如下： plan-type 按照【 套餐类型 】进行过滤。 可选的类型有： plan-trial：试用版套餐；
    /// plan-personal：个人版套餐； plan-basic：基础版套餐； plan-standard：标准版套餐； plan-enterprise：企业版套餐。 plan-id 按照【
    /// 套餐 ID 】进行过滤。套餐 ID 形如：edgeone-268z103ob0sx。 area 按照【 套餐加速地域 】进行过滤。 服务区域，可选的类型有： mainland: 中国大陆；
    /// overseas: 全球（不包括中国大陆)； global: 全球（包括中国大陆)。 status 按照【 套餐状态 】进行过滤。 可选的状态有： normal：正常状态；
    /// expiring-soon：即将过期； expired：已到期; isolated：已隔离。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 排序字段，取值有： enable-time：生效时间； expire-time：过期时间。 不填写使用默认值 enable-time。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
    /// 排序方向，取值有： asc：从小到大排序； desc：从大到小排序。 不填写使用默认值 desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub direction: Option<String>,
    /// 分页查询限制数目。默认值：20，最大值：200。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribePlansResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/118485>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePlansResponse {
    /// 符合条件的套餐个数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 套餐信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub plans: Vec<Plan>,
}

/// `DestroyPlanRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105770>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DestroyPlanRequest {
    /// 套餐 ID，形如 edgeone-2wdo315m2y4c。
    #[builder(into)]
    pub plan_id: String,
}

/// `IncreasePlanQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105769>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct IncreasePlanQuotaRequest {
    /// 套餐 ID, 形如 edgeone-2unuvzjmmn2q。
    #[builder(into)]
    pub plan_id: String,
    /// 新增的套餐配额类型，取值有： site：站点数； precise_access_control_rule：Web 防护 – 自定义规则 – 精准匹配策略的规则配额；
    /// rate_limiting_rule：Web 防护 – 速率限制 – 精准速率限制模块的规则配额。
    #[builder(into)]
    pub quota_type: String,
    /// 新增的配额个数。单次新增的配额个数上限为 100。
    #[builder(into)]
    pub quota_number: i64,
}

/// `IncreasePlanQuotaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105769>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IncreasePlanQuotaResponse {
    /// 订单号。
    pub deal_name: Option<String>,
}

/// `ModifyPlanRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105768>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPlanRequest {
    /// 套餐 ID，形如 edgeone-2unuvzjmmn2q。
    #[builder(into)]
    pub plan_id: String,
    /// 预付费套餐自动续费配置。若开启了自动续费，则会在套餐到期前一天自动续费，仅支持个人版，基础版，标准版套餐。不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_flag: Option<RenewFlag>,
}

/// 套餐信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Plan {
    /// 套餐类型。取值有： plan-trial: 试用版套餐； plan-personal: 个人版套餐； plan-basic: 基础版套餐； plan-standard: 标准版套餐；
    /// plan-enterprise-v2: 企业版套餐； plan-enterprise-model-a: 企业版 Model A 套餐； plan-enterprise: 旧企业版套餐；
    /// plan-makers-pro: Makers 专业版套餐； plan-makers-business: Makers 商业版套餐； 枚举值： plan-trial： 试用版套餐
    /// plan-personal： 个人版套餐 plan-basic： 基础版套餐 plan-standard： 标准版套餐 plan-enterprise-v2： 企业版套餐
    /// plan-enterprise-model-a： 企业版 Model A 套餐 plan-enterprise： 旧企业版套餐 plan-makers-pro： Makers 专业版套餐
    /// plan-makers-business： Makers 商业版套餐
    pub plan_type: Option<String>,
    /// 套餐 ID。形如 edgeone-2y041pblwaxe。
    pub plan_id: Option<String>,
    /// 服务区域，取值有： mainland: 中国大陆； overseas: 全球（不包括中国大陆）； global: 全球（包括中国大陆）。
    pub area: Option<String>,
    /// 自动续费开关。取值有： true: 已开启自动续费； false: 未开启自动续费。
    pub auto_renewal: Option<bool>,
    /// 套餐状态，取值有： normal：正常状态； expiring-soon：即将到期状态； expired：到期状态； isolated：隔离状态；
    /// overdue-isolated：欠费隔离状态。
    pub status: Option<String>,
    /// 付费类型，取值有： 0: 后付费； 1: 预付费。
    pub pay_mode: Option<i64>,
    /// 套餐绑定的站点信息，包括站点id和站点名称，站点状态。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub zones_info: Vec<ZoneInfo>,
    /// 套餐内智能加速请求数规格，单位：次。
    pub smart_request_capacity: Option<i64>,
    /// 套餐内VAU规格，单位：个。
    pub vau_capacity: Option<i64>,
    /// 套餐内内容加速流量规格，单位：字节。
    pub acc_traffic_capacity: Option<i64>,
    /// 套餐内客户端认证流量规格，单位：字节。
    pub client_auth_traffic_capacity: Option<i64>,
    /// 套餐内智能加速流量规格，单位：字节。
    pub smart_traffic_capacity: Option<i64>,
    /// 套餐内DDoS防护流量规格，单位：字节。
    #[serde(rename = "DDoSTrafficCapacity")]
    pub ddos_traffic_capacity: Option<i64>,
    /// 套餐内安全流量规格，单位：字节。
    pub sec_traffic_capacity: Option<i64>,
    /// 套餐内安全请求数规格，单位：次。
    pub sec_request_capacity: Option<i64>,
    /// 套餐内四层加速流量规格，单位：字节。
    pub l4_traffic_capacity: Option<i64>,
    /// 套餐内中国大陆网络优化流量规格，单位：字节。
    pub cross_mlc_traffic_capacity: Option<i64>,
    /// 套餐是否允许绑定新站点，取值有： true: 允许绑定新站点； false: 不允许绑定新站点。
    pub bindable: Option<String>,
    /// 套餐生效时间。
    pub enabled_time: Option<String>,
    /// 套餐过期时间。
    pub expired_time: Option<String>,
    /// 套餐所支持的功能，取值有： ContentAcceleration：内容加速功能； SmartAcceleration：智能加速功能； L4：四层加速功能； Waf：高级 Web 防护；
    /// QUIC：QUIC功能； CrossMLC：中国大陆网络优化功能； ProcessMedia：媒体处理功能； L4DDoS：四层DDoS防护功能； L7DDoS功能只会出现以下所有规格中的一项
    /// L7DDoS.CM30G；七层DDoS防护功能-中国大陆30G保底带宽规格； L7DDoS.CM60G；七层DDoS防护功能-中国大陆60G保底带宽规格；
    /// L7DDoS.CM100G；七层DDoS防护功能-中国大陆100G保底带宽规格； L7DDoS.Anycast300G；七层DDoS防护功能-中国大陆以外Anycast300G保底带宽规格；
    /// L7DDoS.AnycastUnlimited；七层DDoS防护功能-中国大陆以外Anycast无上限全力防护规格；
    /// L7DDoS.CM30G_Anycast300G；七层DDoS防护功能-中国大陆30G保底带宽规格，中国大陆以外Anycast300G保底带宽规格；
    /// L7DDoS.CM60G_Anycast300G；七层DDoS防护功能-中国大陆60G保底带宽规格，中国大陆以外Anycast300G保底带宽规格；
    /// L7DDoS.CM100G_Anycast300G；七层DDoS防护功能-中国大陆100G保底带宽规格，中国大陆以外Anycast300G保底带宽规格；
    /// L7DDoS.CM30G_AnycastUnlimited；七层DDoS防护功能-中国大陆30G保底带宽规格，中国大陆以外Anycast无上限全力防护规格；
    /// L7DDoS.CM60G_AnycastUnlimited；七层DDoS防护功能-中国大陆60G保底带宽规格，中国大陆以外Anycast无上限全力防护规格；
    /// L7DDoS.CM100G_AnycastUnlimited；七层DDoS防护功能-中国大陆100G保底带宽规格，中国大陆以外Anycast无上限全力防护规格；
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub features: Vec<String>,
}

/// edgeone套餐信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PlanInfo {
    /// 结算货币类型，取值有： CNY ：人民币结算； USD ：美元结算。
    pub currency: Option<String>,
    /// 套餐所含流量，该流量数值为安全加速流量，内容加速流量和智能加速流量的总和（单位：字节）。
    pub flux: Option<u64>,
    /// 结算周期，取值有： y ：按年结算； m ：按月结算； h ：按小时结算； M ：按分钟结算； s ：按秒结算。
    pub frequency: Option<String>,
    /// 套餐类型，取值有： sta ：全球内容分发网络（不包括中国大陆）标准版套餐； sta_with_bot ：全球内容分发网络（不包括中国大陆）标准版套餐附带bot管理； sta_cm
    /// ：中国大陆内容分发网络标准版套餐； sta_cm_with_bot ：中国大陆内容分发网络标准版套餐附带bot管理； sta_global ：全球内容分发网络（包括中国大陆）标准版套餐；
    /// sta_global_with_bot ：全球内容分发网络（包括中国大陆）标准版套餐附带bot管理； ent ：全球内容分发网络（不包括中国大陆）企业版套餐； ent_with_bot ：
    /// 全球内容分发网络（不包括中国大陆）企业版套餐附带bot管理； ent_cm ：中国大陆内容分发网络企业版套餐； ent_cm_with_bot ：中国大陆内容分发网络企业版套餐附带bot管理；
    /// ent_global ：全球内容分发网络（包括中国大陆）企业版套餐； ent_global_with_bot ：全球内容分发网络（包括中国大陆）企业版套餐附带bot管理。
    pub plan_type: Option<String>,
    /// 套餐价格（单位：分）。
    pub price: Option<f64>,
    /// 套餐所含请求次数，该请求次数为安全加速请求次数。（单位：次）。
    pub request: Option<u64>,
    /// 套餐所能绑定的站点个数。
    pub site_number: Option<u64>,
    /// 套餐加速区域类型，取值有： mainland ：中国大陆； overseas ：全球（不包括中国大陆）； global ：全球（包括中国大陆）。
    pub area: Option<String>,
}

/// 预付费套餐计费参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrepaidPlanParam {
    /// 订阅预付费套餐的周期，单位：月，取值有：1，2，3，4，5，6，7，8，9，10，11，12，24，36。 不填写使用默认值 1。
    #[builder(into)]
    pub period: Option<i64>,
    /// 预付费套餐的自动续费标志，取值有： on：开启自动续费； off：不开启自动续费。 不填写使用默认值 off，自动续费时，默认续费1个月。
    #[builder(into)]
    pub renew_flag: Option<String>,
}

/// 预付费套餐自动续费配置项。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RenewFlag {
    /// 预付费套餐的自动续费标志，取值有： on：开启自动续费； off：不开启自动续费。
    #[builder(into)]
    pub switch: Option<String>,
}

/// `RenewPlanRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105767>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RenewPlanRequest {
    /// 套餐 ID，形如 edgeone-2unuvzjmmn2q。
    #[builder(into)]
    pub plan_id: String,
    /// 续费套餐的时长，单位：月，取值有：1，2，3，4，5，6，7，8，9，10，11，12，24，36。
    #[builder(into)]
    pub period: i64,
    /// 是否自动使用代金券，取值有： true：是； false：否。 不填写使用默认值 false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_use_voucher: Option<String>,
}

/// `RenewPlanResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105767>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RenewPlanResponse {
    /// 订单号。
    pub deal_name: Option<String>,
}

/// `UpgradePlanRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105766>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpgradePlanRequest {
    /// 套餐 ID，形如 edgeone-2unuvzjmmn2q。
    #[builder(into)]
    pub plan_id: String,
    /// 需要升级到的目标套餐版本，取值有： basic：基础版套餐； standard：标准版套餐。
    #[builder(into)]
    pub plan_type: String,
    /// 是否自动使用代金券，取值有： true：是； false：否。 不填写使用默认值 false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_use_voucher: Option<String>,
}

/// `UpgradePlanResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105766>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradePlanResponse {
    /// 订单号。
    pub deal_name: Option<String>,
}

/// 返回站点信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ZoneInfo {
    /// 站点id。
    pub zone_id: Option<String>,
    /// 站点名称。
    pub zone_name: Option<String>,
    /// 站点是否停用。取值有： false：非停用； true：停用。
    pub paused: Option<bool>,
}
