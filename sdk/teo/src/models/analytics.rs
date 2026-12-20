//! 数据分析相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// DDoS攻击事件对象
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DDoSAttackEvent {
    /// 事件 ID。
    pub event_id: Option<String>,
    /// 攻击类型。
    pub attack_type: Option<String>,
    /// 攻击状态。 枚举值： 0： 观察中 1： 攻击中 2： 攻击结束
    pub attack_status: Option<i64>,
    /// 攻击最大带宽，单位为 bps。
    pub attack_max_band_width: Option<i64>,
    /// 攻击包速率峰值，单位为 pps。
    pub attack_packet_max_rate: Option<i64>,
    /// 攻击开始时间戳。 单位：秒
    pub attack_start_time: Option<i64>,
    /// 攻击结束时间戳。 单位：秒
    pub attack_end_time: Option<i64>,
    /// DDoS 策略组 ID。
    pub policy_id: Option<i64>,
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 攻击事件所属地区。 枚举值： overseas： 全球（除中国大陆地区）数据； mainland： 中国大陆地区数据。
    pub area: Option<String>,
    /// 封禁解封信息。
    #[serde(
        rename = "DDoSBlockData",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ddos_block_data: Vec<DDoSBlockData>,
    /// 被 DDoS 攻击的目的 IP 列表。
    #[serde(
        rename = "DDoSAttackDips",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ddos_attack_dips: Vec<String>,
}

/// DDoS封禁解封信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DDoSBlockData {
    /// 开始时间，采用unix时间戳。
    pub start_time: Option<i64>,
    /// 结束时间，采用unix时间戳, 为0表示还处于封禁中。
    pub end_time: Option<i64>,
    /// 封禁受影响区域。
    pub block_area: Option<String>,
}

/// `DescribeDDoSAttackDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80660>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDDoSAttackDataRequest {
    /// 开始时间。时间为世界标准时间（UTC），遵循 ISO 8601 标准的日期和时间格式。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。时间为世界标准时间（UTC），遵循 ISO 8601 标准的日期和时间格式。查询时间范围（ EndTime – StartTime ）需小于等于 31 天。
    #[builder(into)]
    pub end_time: String,
    /// 统计指标列表，至少填写 1 个，且不允许重复。 枚举值： ddos_attackMaxBandwidth： 攻击带宽峰值，单位 bps； ddos_attackMaxPackageRate：
    /// 攻击包速率峰值，单位 pps； ddos_attackBandwidth： 攻击带宽曲线，单位 bps； ddos_attackPackageRate： 攻击包速率曲线，单位 pps。
    #[builder(into)]
    pub metric_names: Vec<String>,
    /// 站点 ID 集合，此参数将于2024年05月30日后由可选改为必填，详见公告： 【腾讯云 EdgeOne】云 API 变更通知 。最多传入 100 个站点
    /// ID。若需查询腾讯云主账号下所有站点数据，请用 代替，查询账号级别数据需具备本接口全部站点资源权限。
    #[builder(into)]
    pub zone_ids: Vec<String>,
    /// DDoS 策略组 ID 列表，不填默认选择全部策略 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub policy_ids: Option<Vec<i64>>,
    /// 查询时间粒度，不填将根据开始时间与结束时间的间隔自动推算粒度，具体为：1 小时范围内以 min 粒度查询，2 天范围内以 5min 粒度查询，7 天范围内以 hour 粒度查询，超过 7 天以
    /// day 粒度查询。 枚举值： min： 1 分钟； 5min： 5分钟； hour： 1小时； day： 1天。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
    /// 数据归属地区。 枚举值： overseas： 全球（除中国大陆地区）数据； mainland： 中国大陆地区数据； global： 全球数据。 默认值：global
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
    /// 过滤条件，QueryCondition.Value 的集合数量上限为 20，详细的过滤条件 QueryCondition.Key 值如下： ddos-attack-dip：按照 DDoS
    /// 攻击目的 IP 进行过滤，QueryCondition.Operator 仅支持 equals。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<QueryCondition>>,
}

/// `DescribeDDoSAttackDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80660>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDDoSAttackDataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// DDoS 攻击数据内容列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<SecEntry>,
}

/// `DescribeDDoSAttackEventRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80659>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDDoSAttackEventRequest {
    /// 开始时间，时间范围为 30 天。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。查询时间范围（`EndTime` – `StartTime`）需小于等于 31 天。
    #[builder(into)]
    pub end_time: String,
    /// ddos策略组集合，不填默认选择全部策略。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub policy_ids: Option<Vec<i64>>,
    /// 站点 ID 集合，此参数将于2024年05月30日后由可选改为必填，详见公告：[【腾讯云 EdgeOne】云 API 变更通知](https://cloud.tencent.com/document/product/1552/104902)。最多传入 100 个站点 ID。若需查询腾讯云主账号下所有站点数据，请用 `*`
    /// 代替，查询账号级别数据需具备本接口全部站点资源权限。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_ids: Option<Vec<String>>,
    /// 分页查询的限制数目，默认值为20，最大查询条目为1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页的偏移量，默认值为0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 展示攻击详情的参数，若填false，默认只返回攻击次数，不返回攻击详情；若填true，返回攻击详情。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub show_detail: Option<bool>,
    /// 数据归属地区，取值有： overseas：全球（除中国大陆地区）数据； mainland：中国大陆地区数据； global：全球数据； 不填默认取值为global。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
    /// 排序字段，取值有： MaxBandWidth：带宽峰值； AttackStartTime：攻击开始时间。 不填默认值为：AttackStartTime。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_by: Option<String>,
    /// 排序方式，取值有： asc：升序方式； desc：降序方式。 不填默认值为：desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_type: Option<String>,
}

/// `DescribeDDoSAttackEventResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80659>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDDoSAttackEventResponse {
    /// DDOS攻击事件数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<DDoSAttackEvent>,
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeDDoSAttackTopDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80656>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDDoSAttackTopDataRequest {
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。查询时间范围（`EndTime` – `StartTime`）需小于等于 31 天。
    #[builder(into)]
    pub end_time: String,
    /// 查询的统计指标，取值有： ddos_attackFlux_protocol：按各协议的攻击流量排行； ddos_attackPackageNum_protocol：按各协议的攻击包量排行；
    /// ddos_attackNum_attackType：按各攻击类型的攻击数量排行； ddos_attackNum_sregion：按攻击源地区的攻击数量排行；
    /// ddos_attackFlux_sip：按攻击源IP的攻击数量排行； ddos_attackFlux_sregion：按攻击源地区的攻击数量排行。
    #[builder(into)]
    pub metric_name: String,
    /// 站点 ID 集合，此参数将于2024年05月30日后由可选改为必填，详见公告：[【腾讯云 EdgeOne】云 API 变更通知](https://cloud.tencent.com/document/product/1552/104902)。最多传入 100 个站点 ID。若需查询腾讯云主账号下所有站点数据，请用 `*`
    /// 代替，查询账号级别数据需具备本接口全部站点资源权限。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_ids: Option<Vec<String>>,
    /// DDoS策略组ID集合，不填默认选择全部策略ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub policy_ids: Option<Vec<i64>>,
    /// 攻击类型，取值有： flood：洪泛攻击； icmpFlood：icmp洪泛攻击； all：所有的攻击类型。 不填默认为all，表示查询全部攻击类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub attack_type: Option<String>,
    /// 协议类型，取值有： tcp：tcp协议； udp：udp协议； all：所有的协议类型。 不填默认为all，表示查询所有协议。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protocol_type: Option<String>,
    /// 端口号。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub port: Option<i64>,
    /// 查询前多少个数据，不填默认默认为10， 表示查询前top 10的数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 数据归属地区，取值有： overseas：全球（除中国大陆地区）数据； mainland：中国大陆地区数据。 不填将根据用户所在地智能选择地区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
}

/// `DescribeDDoSAttackTopDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80656>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDDoSAttackTopDataResponse {
    /// DDoS攻击Top数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<TopEntry>,
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeOverviewL7DataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80651>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeOverviewL7DataRequest {
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。
    #[builder(into)]
    pub end_time: String,
    /// 查询的指标，取值有： l7Flow_outFlux: Edegone响应流量； l7Flow_inFlux: Edgeone请求流量； l7Flow_outBandwidth:
    /// Edegone响应带宽； l7Flow_inBandwidth: Edegone请求带宽； l7Flow_hit_outFlux: 缓存命中流量； l7Flow_request: 访问请求数；
    /// l7Flow_flux: 访问请求上行+下行流量； l7Flow_bandwidth：访问请求上行+下行带宽。
    #[builder(into)]
    pub metric_names: Vec<String>,
    /// 站点 ID 集合，此参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_ids: Option<Vec<String>>,
    /// 查询的域名集合，此参数已经废弃。
    #[deprecated(note = "此参数已经废弃，请改用 filters 中的 domain 过滤条件")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domains: Option<Vec<String>>,
    /// 查询的协议类型，取值有： http: http协议； https: https协议； http2: http2协议； all: 所有协议。 不填默认为all，此参数暂未生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protocol: Option<String>,
    /// 查询时间粒度，取值有： min：1分钟； 5min：5分钟； hour：1小时； day：1天。
    /// 不填将根据开始时间跟结束时间的间距自动推算粒度，具体为：1小时范围内以min粒度查询，2天范围内以5min粒度查询，7天范围内以hour粒度查询，超过7天以day粒度查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
    /// 过滤条件，详细的过滤条件Key值如下： socket 按照【 HTTP协议类型 】进行过滤。 对应的Value可选项如下： HTTP：HTTP 协议； HTTPS：HTTPS协议；
    /// QUIC：QUIC协议。 domain 按照【 域名 】进行过滤。 tagKey 按照【 标签Key 】进行过滤。 tagValue 按照【 标签Value 】进行过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<QueryCondition>>,
    /// 数据归属地区，取值有： overseas：全球（除中国大陆地区）数据； mainland：中国大陆地区数据； global：全球数据。 不填默认取值为global。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
}

/// `DescribeOverviewL7DataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80651>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeOverviewL7DataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 七层监控类时序流量数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<TimingDataRecord>,
}

/// `DescribeTimingFunctionAnalysisDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/140652>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTimingFunctionAnalysisDataRequest {
    /// 站点 ID 集合，至少填入1个站点 ID。
    #[builder(into)]
    pub zone_ids: Vec<String>,
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。查询时间范围（ EndTime – StartTime ）需小于等于 7 天。
    #[builder(into)]
    pub end_time: String,
    /// 指标列表，取值有: function_requestCount: 边缘函数请求数，为累计值； function_cpuCostTime: 边缘函数执行的平均 CPU 耗时，单位为微秒；
    /// function_wallClockTime: 边缘函数执行的平均墙上时钟耗时，单位为微秒。
    #[builder(into)]
    pub metric_names: Vec<String>,
    /// 查询时间粒度，取值有： min: 1分钟； 5min: 5分钟； hour: 1小时； day: 1天。 不填将根据开始时间跟结束时间的间距自动推算粒度，具体为：2 小时范围内以 min
    /// 粒度查询，2 天范围内以 5min 粒度查询，7 天范围内以 hour 粒度查询，超过 7 天以 day 粒度查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
    /// 过滤条件，Filters.Value 的集合数量上限为20，详细的过滤条件 Key 值如下： domain：按照子域名进行过滤，示例值： www.example.com。
    /// function-name：按照边缘函数名称进行过滤，示例值： test051301-zone-2r2fdoxxxx-130000000。
    /// function-result：按照边缘函数执行结果进行过滤。对应 Value 的可选项如下： success：成功； fail：失败。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<QueryCondition>>,
    /// 数据归属地区，取值有： overseas：全球（除中国大陆地区）数据； mainland：中国大陆地区数据； global：全球数据。 不填默认取值为 global。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
}

/// `DescribeTimingFunctionAnalysisDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/140652>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTimingFunctionAnalysisDataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 时序数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<TimingDataRecord>,
}

/// `DescribeTimingL4DataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80649>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTimingL4DataRequest {
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。查询时间范围（`EndTime` – `StartTime`）需小于等于 31 天。
    #[builder(into)]
    pub end_time: String,
    /// 查询指标，取值有： **l4Flow_flux**: 访问总流量，单位：Byte，指标值类型：Integer； **l4Flow_inFlux**:
    /// 访问入流量，单位：Byte，指标值类型：Integer； **l4Flow_outFlux**: 访问出流量，单位：Byte，指标值类型：Integer；
    /// **l4Flow_inBandwidth**: 访问入向带宽峰值，单位：bps，指标值类型：Integer； **l4Flow_outBandwidth**:
    /// 访问出向带宽峰值，单位：bps，指标值类型：Integer； **l4Flow_connections**: 访问并发连接数，单位：个，指标值类型：Integer ；
    /// **l4Flow_newConnectionsRate**: 新建连接数速率，单位：个/秒，指标值类型： Float，保留两位小数。 **注意**： Integer 值类型的指标将从
    /// Data.N.TypeValue 返回对应时序数据； Float 值类型的指标将从 Data.N.FloatTypeValue 返回对应时序数据。
    #[builder(into)]
    pub metric_names: Vec<String>,
    /// 站点ID，此参数将于2024年05月30日后由可选改为必填，详见公告：[【腾讯云 EdgeOne】云 API 变更通知](https://cloud.tencent.com/document/product/1552/104902)。 最多传入 100 个站点 ID。若需查询腾讯云主账号下所有站点数据，请用 `*`
    /// 代替，查询账号级别数据需具备本接口全部站点资源权限。
    #[builder(into)]
    pub zone_ids: Vec<String>,
    /// 四层实例列表, 不填表示选择全部实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_ids: Option<Vec<String>>,
    /// 查询时间粒度，取值有： **min**: 1分钟 ； **5min**: 5分钟 ； **hour**: 1小时 ； **day**: 1天 。
    /// 不填将根据开始时间跟结束时间的间距自动推算粒度，具体为：1小时范围内以 min 粒度查询，2天范围内以 5min 粒度查询，7天范围内以 hour 粒度查询，超过7天以 day 粒度查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
    /// 过滤条件，详细的过滤条件Key值如下： **ruleId**：按照转发规则 ID 进行过滤。 **proxyId**：按照四层代理实例 ID 进行过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<QueryCondition>>,
}

/// `DescribeTimingL4DataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80649>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTimingL4DataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 四层时序流量数据列表。 对于不同的查询指标，根据指标值类型的不同，会从不同的参数返回时序数据。 目前存在的值类型有以下两种： Integer ： Integer 值类型的指标将从
    /// Data.N.TypeValue 返回对应时序数据。 对应的查询指标 MetricName 有： l4Flow_flux ：访问总流量； l4Flow_inFlux ：访问入流量；
    /// l4Flow_outFlux ：访问出流量； l4Flow_inBandwidth ：访问入向带宽峰值； l4Flow_outBandwidth ：访问出向带宽峰值；
    /// l4Flow_connections ：访问并发连接数。 Float ： Float 值类型的指标将从 Data.N.FloatTypeValue 返回对应时序数据。 对应的查询指标
    /// MetricName 有： l4Flow_newConnectionsRate ：新建连接数速率。 本接口暂不支持指定维度查询，默认按主账号汇总返回数据，即 Data.N.TypeKey =
    /// AppId ，AppId 是腾讯云主账号唯一标识，N 恒等于 1。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<TimingDataRecord>,
}

/// `DescribeTimingL7AnalysisDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80648>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTimingL7AnalysisDataRequest {
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。查询时间范围（ EndTime – StartTime ）需小于等于 31 天。
    #[builder(into)]
    pub end_time: String,
    /// 指标列表，取值有: l7Flow_outFlux: L7 EdgeOne 响应流量，单位：Byte； l7Flow_inFlux: L7 客户端请求流量，单位：Byte；
    /// l7Flow_flux: L7 访问总流量（EdgeOne 响应+客户端请求），单位：Byte； l7Flow_outBandwidth: L7 EdgeOne 响应带宽，单位：bps；
    /// l7Flow_inBandwidth：L7 客户端请求带宽，单位：bps； l7Flow_bandwidth：L7 访问总带宽（EdgeOne 响应+客户端请求），单位：bps；
    /// l7Flow_request: L7 访问请求数，单位：次； l7Flow_avgResponseTime: L7 访问平均响应耗时，单位：ms；
    /// l7Flow_avgFirstByteResponseTime: L7 访问平均首字节响应耗时，单位：ms； l7Flow_requestRate: L7 访问请求速率，单位：qps。
    #[builder(into)]
    pub metric_names: Vec<String>,
    /// 站点 ID 集合，此参数将于2024年05月30日后由可选改为必填，详见公告： 【腾讯云 EdgeOne】云 API 变更通知 。最多传入 100 个站点
    /// ID。若需查询腾讯云主账号下所有站点数据，请用 代替，查询账号级别数据需具备本接口全部站点资源权限。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_ids: Option<Vec<String>>,
    /// 查询时间粒度。 枚举值： min： 1分钟 5min： 5分钟 hour： 1小时 day： 1天 不填将根据开始时间跟结束时间的间距自动推算粒度，具体为：2 小时范围内以 min
    /// 粒度查询，2 天范围内以 5min 粒度查询，7 天范围内以 hour 粒度查询，超过 7 天以 day 粒度查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
    /// 筛选数据时使用的过滤条件，取值参考 指标分析筛选条件说明 中针对 L7 访问流量、带宽、请求数的可用筛选项。 如需限定站点或内容标识符，请在 ZoneIds.N 参数中另行传入对应的值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<QueryCondition>>,
}

/// `DescribeTimingL7AnalysisDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80648>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTimingL7AnalysisDataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 七层时序流量数据列表。 对于不同的查询指标，根据指标值类型的不同，会从不同的参数返回时序数据。 目前存在的值类型有以下两种： Integer ： Integer 值类型的指标将从
    /// Data.N.TypeValue 返回对应时序数据。 对应的查询指标 MetricName 有： l7Flow_outFlux ：L7 EdgeOne 响应流量，单位：Byte；
    /// l7Flow_inFlux ：L7 客户端请求流量，单位：Byte； l7Flow_flux ：L7 访问总流量（EdgeOne 响应+客户端请求），单位：Byte；
    /// l7Flow_outBandwidth ：L7 EdgeOne 响应带宽，单位：bps； l7Flow_inBandwidth ：L7 客户端请求带宽，单位：bps；
    /// l7Flow_bandwidth ：L7 访问总带宽（EdgeOne 响应+客户端请求），单位：bps； l7Flow_request ：L7 访问请求数，单位：次；
    /// l7Flow_avgResponseTime ：L7 访问平均响应耗时，单位：ms； l7Flow_avgFirstByteResponseTime ：L7
    /// 访问平均首字节响应耗时，单位：ms。 Float ： Float 值类型的指标将从 Data.N.FloatTypeValue 返回对应时序数据。 对应的查询指标 MetricName 有：
    /// l7Flow_requestRate ：L7 访问请求速率，单位：qps。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<TimingDataRecord>,
}

/// `DescribeTimingL7CacheDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80647>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTimingL7CacheDataRequest {
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。
    #[builder(into)]
    pub end_time: String,
    /// 查询的指标，取值有： l7Cache_outFlux：响应流量； l7Cache_request：响应请求数； l7Cache_outBandwidth：响应带宽。
    #[builder(into)]
    pub metric_names: Vec<String>,
    /// 站点 ID 集合，此参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_ids: Option<Vec<String>>,
    /// 过滤条件，详细的过滤条件如下： domain 按照【 子域名 】进行过滤，子域名形如： test.example.com。 类型：String 必选：否 url 按照【 URL
    /// 】进行过滤，此参数只支持30天的时间范围，URL形如：/content。 类型：String 必选：否 resourceType 按照【 资源类型
    /// 】进行过滤，此参数只支持30天的时间范围，资源类型形如：jpg，png。 类型：String 必选：否 cacheType 按照【 缓存类型 】进行过滤。 类型：String 必选：否
    /// 可选项： hit：命中缓存； dynamic：资源不可缓存； miss：未命中缓存。 statusCode 按照【 状态码 】进行过滤，此参数只支持30天的时间范围。 类型：String
    /// 必选：否 可选项： 1XX：1xx类型的状态码； 100：100状态码； 101：101状态码； 102：102状态码； 2XX：2xx类型的状态码； 200：200状态码；
    /// 201：201状态码； 202：202状态码； 203：203状态码； 204：204状态码； 100：100状态码； 206：206状态码； 207：207状态码；
    /// 3XX：3xx类型的状态码； 300：300状态码； 301：301状态码； 302：302状态码； 303：303状态码； 304：304状态码； 305：305状态码；
    /// 307：307状态码； 4XX：4xx类型的状态码； 400：400状态码； 401：401状态码； 402：402状态码； 403：403状态码； 404：404状态码；
    /// 405：405状态码； 406：406状态码； 407：407状态码； 408：408状态码； 409：409状态码； 410：410状态码； 411：411状态码； 412：412状态码；
    /// 412：413状态码； 414：414状态码； 415：415状态码； 416：416状态码； 417：417状态码； 422：422状态码； 423：423状态码； 424：424状态码；
    /// 426：426状态码； 451：451状态码； 5XX：5xx类型的状态码； 500：500状态码； 501：501状态码； 502：502状态码； 503：503状态码；
    /// 504：504状态码； 505：505状态码； 506：506状态码； 507：507状态码； 510：510状态码； 514：514状态码； 544：544状态码。 tagKey 按照【
    /// 标签Key 】进行过滤。 类型：String 必选：否 tagValue 按照【 标签Value 】进行过滤。 类型：String 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<QueryCondition>>,
    /// 查询时间粒度，可选的值有： min：1分钟的时间粒度； 5min：5分钟的时间粒度； hour：1小时的时间粒度； day：1天的时间粒度。
    /// 不填将根据开始时间跟结束时间的间距自动推算粒度，具体为：一小时范围内以min粒度查询，两天范围内以5min粒度查询，七天范围内以hour粒度查询，超过七天以day粒度查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
    /// 数据归属地区，取值有： overseas：全球（除中国大陆地区）数据； mainland：中国大陆地区数据； global：全球数据。 不填默认取值为global。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
}

/// `DescribeTimingL7CacheDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80647>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTimingL7CacheDataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 七层缓存分析时序类流量数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<TimingDataRecord>,
}

/// `DescribeTimingL7OriginPullDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/123320>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTimingL7OriginPullDataRequest {
    /// 站点 ID 集合，此参数必填。最多传入 100 个站点 ID。若需查询腾讯云主账号下所有站点数据，请用 `*` 代替，查询账号级别数据需具备本接口全部站点资源权限。
    #[builder(into)]
    pub zone_ids: Vec<String>,
    /// 指标列表，取值有: l7Flow_outFlux_hy: EdgeOne 节点至源站方向的请求流量，单位：Byte； l7Flow_outBandwidth_hy: EdgeOne
    /// 节点至源站方向的请求带宽，单位：bps； l7Flow_request_hy: EdgeOne 节点至源站方向的请求数，单位：次。 l7Flow_inFlux_hy: 源站至 EdgeOne
    /// 节点方向的响应流量，单位：Byte； l7Flow_inBandwidth_hy: 源站至 EdgeOne 节点方向的响应带宽，单位：bps。
    #[builder(into)]
    pub metric_names: Vec<String>,
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。查询时间范围（`EndTime` – `StartTime`）需小于等于 31 天。
    #[builder(into)]
    pub end_time: String,
    /// 查询时间粒度，取值有： min: 1分钟； 5min: 5分钟； hour: 1小时； day: 1天。 不填将根据开始时间跟结束时间的间距自动推算粒度，具体为：2 小时范围内以 min
    /// 粒度查询，2 天范围内以 5min 粒度查询，7 天范围内以 hour 粒度查询，超过 7 天以 day 粒度查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
    /// 过滤条件，详细的过滤条件如下： domain ：客户端请求的域名。若按泛域名接入 EdgeOne，则数据中记录为泛域名，而不是具体域名。 originStatusCode ：回源状态码，仅当
    /// MetricNames = \["l7Flow_request_hy"\] 时支持本过滤项。 对应的 Value 可选项如下： 1xx ：1xx 类型的状态码； 2xx ：2xx
    /// 类型的状态码； 3xx ：3xx 类型的状态码； 4xx ：4xx 类型的状态码； 5xx ：5xx 类型的状态码； 在 \[0, 600) 范围内的整数（不包括 600）。 **注意**：当
    /// DimensionName 不为空时，仅支持 equals 运算符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<QueryCondition>>,
    /// 查询维度名称，取值有： domain ：客户端请求的域名。若按泛域名接入 EdgeOne，则数据中记录为泛域名。 使用 domain 维度时必须在 Filters 中包含 domain
    /// 过滤项，指定总数不超过 100 个需要查询的域名列表； origin-status-code ：回源状态码，如 200、404， 仅当 MetricNames =
    /// \["l7Flow_request_hy"\] 时支持本维度； origin-status-code-category ：回源状态码类别，如 2xx、4xx， 仅当 MetricNames
    /// =\["l7Flow_request_hy"\] 时支持本维度。 若 DimensionName 入参为空，默认按 AppId 维度汇总，只返回一组数据。 若 DimensionName
    /// 入参不为空，则按照传入的查询维度分组返回对应的时序数据。例如： 当 DimensionName = origin-status-code 时： 返回数据中
    /// TimingDataRecords.TypeKey 为具体回源状态码，例如 200。 返回数据中 TimingDataRecords.TypeValue 是该状态码对应的时序数据。 注意
    /// ：当指定 DimensionName 查询时，禁止并发调用。若超出查询频率限制，会返回错误 InvalidParameter.ActionInProgress 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dimension_name: Option<String>,
}

/// `DescribeTimingL7OriginPullDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/123320>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTimingL7OriginPullDataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 回源时序数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub timing_data_records: Vec<TimingDataRecord>,
}

/// `DescribeTopFunctionAnalysisDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/140651>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTopFunctionAnalysisDataRequest {
    /// 站点 ID 集合，至少填入1个站点 ID。
    #[builder(into)]
    pub zone_ids: Vec<String>,
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。查询时间范围（ EndTime – StartTime ）需小于等于 7 天。
    #[builder(into)]
    pub end_time: String,
    /// 查询的指标，取值有： function_requestCount_functionResult: 按照执行结果的维度统计边缘函数的请求数；
    /// function_requestCount_functionName: 按照函数名称的维度统计边缘函数的请求数； function_requestCount_domain:
    /// 按照域名的维度统计边缘函数的请求数。
    #[builder(into)]
    pub metric_name: String,
    /// 查询前多少个 top 数据，最大值为1000。不填默认为10，表示查询 top10 的数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Value 的集合数量上限为20，详细的过滤条件 Key 值如下： domain：按照子域名进行过滤，示例值： www.example.com。
    /// function-name：按照边缘函数名称进行过滤，示例值： test051301-zone-2r2fdoxxxx-130000000。
    /// function-result：按照边缘函数执行结果进行过滤。对应 Value 的可选项如下： success：成功； fail：失败。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<QueryCondition>>,
    /// 查询时间粒度，取值有： min: 1分钟； 5min: 5分钟； hour: 1小时； day: 1天。 不填将根据开始时间跟结束时间的间距自动推算粒度，具体为：2 小时范围内以 min
    /// 粒度查询，2 天范围内以 5min 粒度查询，7 天范围内以 hour 粒度查询，超过 7 天以 day 粒度查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
    /// 数据归属地区，取值有： overseas：全球（除中国大陆地区）数据； mainland：中国大陆地区数据； global：全球数据。 不填默认取值为global。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
}

/// `DescribeTopFunctionAnalysisDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/140651>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTopFunctionAnalysisDataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 按照 MetricName 指定统计维度的前 topN 数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<TopDataRecord>,
}

/// `DescribeTopL7AnalysisDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80646>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTopL7AnalysisDataRequest {
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。查询时间范围（`EndTime` – `StartTime`）需小于等于 31 天。
    #[builder(into)]
    pub end_time: String,
    /// 查询的指标，取值有： l7Flow_outFlux_country：按国家/地区维度统计 L7 EdgeOne 响应流量指标；
    /// l7Flow_outFlux_province：按中国大陆境内省份维度统计 L7 EdgeOne 响应流量指标； l7Flow_outFlux_statusCode：按状态码维度统计 L7
    /// EdgeOne 响应流量指标； l7Flow_outFlux_domain：按域名维度统计 L7 EdgeOne 响应流量指标； l7Flow_outFlux_url：按 URL Path
    /// 维度统计 L7 EdgeOne 响应流量指标; l7Flow_outFlux_resourceType：按资源类型维度统计 L7 EdgeOne 响应流量指标；
    /// l7Flow_outFlux_sip：按客户端 IP 维度统计 L7 EdgeOne 响应流量指标； l7Flow_outFlux_referers：按 Referer 维度统计 L7
    /// EdgeOne 响应流量指标； l7Flow_outFlux_ua_device：按设备类型维度统计 L7 EdgeOne 响应流量指标;
    /// l7Flow_outFlux_ua_browser：按浏览器类型维度统计 L7 EdgeOne 响应流量指标； l7Flow_outFlux_ua_os：按操作系统类型维度统计 L7
    /// EdgeOne 响应流量指标； l7Flow_outFlux_ua：按 User-Agent 维度统计 L7 EdgeOne 响应流量指标；
    /// l7Flow_request_country：按国家/地区维度统计 L7 访问请求数指标； l7Flow_request_province：按中国大陆境内省份维度统计 L7 访问请求数指标；
    /// l7Flow_request_statusCode：按状态码维度统计 L7 访问请求数指标； l7Flow_request_domain：按域名维度统计 L7 访问请求数指标；
    /// l7Flow_request_url：按 URL Path 维度统计 L7 访问请求数指标; l7Flow_request_resourceType：按资源类型维度统计 L7 访问请求数指标；
    /// l7Flow_request_sip：按客户端 IP 维度统计 L7 访问请求数指标； l7Flow_request_referers：按 Referer 维度统计 L7 访问请求数指标；
    /// l7Flow_request_ua_device：按设备类型维度统计 L7 访问请求数指标; l7Flow_request_ua_browser：按浏览器类型维度统计 L7 访问请求数指标；
    /// l7Flow_request_ua_os：按操作系统类型维度统计 L7 访问请求数指标； l7Flow_request_ua：按 User-Agent 维度统计 L7 访问请求数指标。
    #[builder(into)]
    pub metric_name: String,
    /// 站点 ID 集合，此参数将于2024年05月30日后由可选改为必填，详见公告：[【腾讯云 EdgeOne】云 API 变更通知](https://cloud.tencent.com/document/product/1552/104902)。最多传入 100 个站点 ID。若需查询腾讯云主账号下所有站点数据，请用 `*`
    /// 代替，查询账号级别数据需具备本接口全部站点资源权限。
    #[builder(into)]
    pub zone_ids: Vec<String>,
    /// 查询前多少个 top 数据，最大值为1000。不填默认为10，表示查询 top10 的数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 筛选数据时使用的过滤条件，取值参考 [指标分析筛选条件说明](https://cloud.tencent.com/document/product/1552/98219#1aaf1150-55a4-4b4d-b103-3a8317ac7945) 中针对 L7 访问流量、带宽、请求数的可用筛选项。 如需限定站点或内容标识符，请在 `ZoneIds.N` 参数中另行传入对应的值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<QueryCondition>>,
}

/// `DescribeTopL7AnalysisDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80646>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTopL7AnalysisDataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 七层访问数据按照 MetricName 指定统计维度的前 topN 数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<TopDataRecord>,
}

/// `DescribeTopL7CacheDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80645>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTopL7CacheDataRequest {
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。
    #[builder(into)]
    pub end_time: String,
    /// 查询的指标，取值有： l7Cache_outFlux_domain：host/域名； l7Cache_outFlux_url：url地址；
    /// l7Cache_outFlux_resourceType：资源类型； l7Cache_outFlux_statusCode：状态码。
    #[builder(into)]
    pub metric_name: String,
    /// 站点 ID 集合，此参数必填。
    #[builder(into)]
    pub zone_ids: Vec<String>,
    /// 查询前多少个数据，最大值为1000，不填默认为10， 表示查询前top 10的数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，详细的过滤条件如下： domain 按照【 子域名 】进行过滤，子域名形如： test.example.com。 类型：String 必选：否 url 按照【 URL
    /// 】进行过滤，此参数只支持30天的时间范围，URL形如：/content。 类型：String 必选：否 resourceType 按照【 资源类型
    /// 】进行过滤，此参数只支持30天的时间范围，资源类型形如：jpg，png。 类型：String 必选：否 cacheType 按照【 缓存类型 】进行过滤。 类型：String 必选：否
    /// 可选项： hit：命中缓存； dynamic：资源不可缓存； miss：未命中缓存。 statusCode 按照【 状态码 】进行过滤，此参数只支持30天的时间范围。 类型：String
    /// 必选：否 可选项： 1XX：1xx类型的状态码； 100：100状态码； 101：101状态码； 102：102状态码； 2XX：2xx类型的状态码； 200：200状态码；
    /// 201：201状态码； 202：202状态码； 203：203状态码； 204：204状态码； 100：100状态码； 206：206状态码； 207：207状态码；
    /// 3XX：3xx类型的状态码； 300：300状态码； 301：301状态码； 302：302状态码； 303：303状态码； 304：304状态码； 305：305状态码；
    /// 307：307状态码； 4XX：4xx类型的状态码； 400：400状态码； 401：401状态码； 402：402状态码； 403：403状态码； 404：404状态码；
    /// 405：405状态码； 406：406状态码； 407：407状态码； 408：408状态码； 409：409状态码； 410：410状态码； 411：411状态码； 412：412状态码；
    /// 412：413状态码； 414：414状态码； 415：415状态码； 416：416状态码； 417：417状态码； 422：422状态码； 423：423状态码； 424：424状态码；
    /// 426：426状态码； 451：451状态码； 5XX：5xx类型的状态码； 500：500状态码； 501：501状态码； 502：502状态码； 503：503状态码；
    /// 504：504状态码； 505：505状态码； 506：506状态码； 507：507状态码； 510：510状态码； 514：514状态码； 544：544状态码。 tagKey 按照【
    /// 标签Key 】进行过滤。 类型：String 必选：否 tagValue 按照【 标签Value 】进行过滤。 类型：String 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<QueryCondition>>,
    /// 查询时间粒度，取值有： min: 1分钟； 5min: 5分钟； hour: 1小时； day: 1天。
    /// 不填将根据开始时间跟结束时间的间距自动推算粒度，具体为：一小时范围内以min粒度查询，两天范围内以5min粒度查询，七天范围内以hour粒度查询，超过七天以day粒度查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
    /// 数据归属地区，取值有： overseas：全球（除中国大陆地区）数据； mainland：中国大陆地区数据； global：全球数据。 不填默认取值为global。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
}

/// `DescribeTopL7CacheDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80645>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTopL7CacheDataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 七层缓存TopN流量数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<TopDataRecord>,
}

/// 统计曲线数据项
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FloatTimingDataItem {
    /// 返回数据对应时间点，采用 unix 秒级时间戳。
    pub timestamp: Option<i64>,
    /// 具体数值。
    pub value: Option<f64>,
}

/// 时序类型详细数据
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FloatTimingTypeValue {
    /// 数据和。
    pub sum: Option<f64>,
    /// 最大值。
    pub max: Option<f64>,
    /// 平均值。
    pub avg: Option<f64>,
    /// 指标名。
    pub metric_name: Option<String>,
    /// 详细数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail: Vec<FloatTimingDataItem>,
}

/// 安全数据Entry返回值
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecEntry {
    /// 查询维度值。
    pub key: Option<String>,
    /// 查询维度下详细数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub value: Vec<SecEntryValue>,
}

/// 安全数据维度值信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecEntryValue {
    /// 指标名称。
    pub metric: Option<String>,
    /// 时序数据详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail: Vec<TimingDataItem>,
    /// 最大值。
    pub max: Option<i64>,
    /// 平均值。
    pub avg: Option<f64>,
    /// 数据总和。
    pub sum: Option<f64>,
}

/// 统计曲线数据项
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TimingDataItem {
    /// 返回数据对应时间点，采用 unix 秒级时间戳。
    pub timestamp: Option<i64>,
    /// 具体数值。
    pub value: Option<i64>,
}

/// 时序数据信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TimingDataRecord {
    /// 查询维度值。
    pub type_key: Option<String>,
    /// Integer 类型的详细时序数据，查询指标值类型为 Integer 指标会由本字段返回对应时序数据。 **注意**：若查询指标未明确说明指标值类型，默认由本字段返回数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub type_value: Vec<TimingTypeValue>,
    /// Float 类型的详细时序数据，查询指标值类型为 Float 指标会由本字段返回对应时序数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub float_type_value: Vec<FloatTimingTypeValue>,
}

/// 时序类型详细数据
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TimingTypeValue {
    /// 数据和。
    pub sum: Option<i64>,
    /// 最大值。
    pub max: Option<i64>,
    /// 平均值。
    pub avg: Option<i64>,
    /// 指标名。
    pub metric_name: Option<String>,
    /// 详细数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail: Vec<TimingDataItem>,
}

/// Top类数据记录
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopDataRecord {
    /// 查询维度值。
    pub type_key: Option<String>,
    /// top数据排行。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_data: Vec<TopDetailData>,
}

/// Top数据的详细信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopDetailData {
    /// 字段名。
    pub key: Option<String>,
    /// 字段值。
    pub value: Option<i64>,
}

/// TopN的Entry数据
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopEntry {
    /// top查询维度值。
    pub key: Option<String>,
    /// 查询具体数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub value: Vec<TopEntryValue>,
}

/// TopN数据Entry
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopEntryValue {
    /// 排序实体名。
    pub name: Option<String>,
    /// 排序实体数量。
    pub count: Option<i64>,
}
