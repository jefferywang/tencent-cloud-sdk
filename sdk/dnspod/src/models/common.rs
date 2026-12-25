//! 跨接口分组共享的数据类型。
//!
//! 官方文档：<https://cloud.tencent.com/document/product/1427/56185>

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 批量添加的记录。
///
/// 被 `CreateRecordBatch` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AddRecordBatch {
    /// 记录类型, 详见 DescribeRecordType 接口。示例值：`A`
    #[builder(into)]
    pub record_type: String,
    /// 记录值。示例值：`129.23.32.32`
    #[builder(into)]
    pub value: String,
    /// 子域名(主机记录)，默认为@。示例值：`www`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
    /// 解析记录的线路，详见 DescribeRecordLineList 接口，RecordLine和RecordLineId都未填时，默认为「默认」线路。示例值：`百度`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line: Option<String>,
    /// 解析记录的线路 ID，RecordLine和RecordLineId都有时，系统优先取 RecordLineId。示例值：`90=0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line_id: Option<String>,
    /// 记录的 MX 记录值，非 MX 记录类型，默认为 0，MX记录则必选。示例值：`20`
    #[serde(rename = "MX", skip_serializing_if = "Option::is_none")]
    pub mx: Option<u64>,
    /// 记录的 TTL 值，默认600。示例值：`600`
    #[serde(rename = "TTL", skip_serializing_if = "Option::is_none")]
    pub ttl: Option<u64>,
}

/// 批量任务中的记录信息。
///
/// 被 `DescribeBatchTask`、`ModifyRecordBatch` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BatchRecordInfo {
    /// 记录 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`158`
    pub record_id: Option<u64>,
    /// 子域名(主机记录)。注意：此字段可能返回 null，表示取不到有效值。示例值：`www`
    pub sub_domain: Option<String>,
    /// 记录类型, 详见 DescribeRecordType 接口。注意：此字段可能返回 null，表示取不到有效值。示例值：`A`
    pub record_type: Option<String>,
    /// 解析记录的线路，详见 DescribeRecordLineList 接口。注意：此字段可能返回 null，表示取不到有效值。示例值：`百度`
    pub record_line: Option<String>,
    /// 记录值。注意：此字段可能返回 null，表示取不到有效值。示例值：`129.23.32.32`
    pub value: Option<String>,
    /// 记录的 TTL 值。注意：此字段可能返回 null，表示取不到有效值。示例值：`600`
    #[serde(rename = "TTL")]
    pub ttl: Option<u64>,
    /// 记录添加状态。注意：此字段可能返回 null，表示取不到有效值。示例值：`waiting`
    pub status: Option<String>,
    /// 操作类型。注意：此字段可能返回 null，表示取不到有效值。示例值：`plus`
    pub operation: Option<String>,
    /// 错误信息。注意：此字段可能返回 null，表示取不到有效值。
    pub err_msg: Option<String>,
    /// 此条记录在列表中的ID。示例值：`1`
    pub id: Option<u64>,
    /// 记录生效状态。注意：此字段可能返回 null，表示取不到有效值。示例值：`1`
    pub enabled: Option<u64>,
    /// 记录的MX权重。注意：此字段可能返回 null，表示取不到有效值。示例值：`12`
    #[serde(rename = "MX")]
    pub mx: Option<u64>,
    /// 记录权重。注意：此字段可能返回 null，表示取不到有效值。示例值：`20`
    pub weight: Option<u64>,
    /// 备注信息。注意：此字段可能返回 null，表示取不到有效值。示例值：`备注`
    pub remark: Option<String>,
}

/// 批量操作筛选域名信息。
///
/// 被 `DescribeDomainAndRecordList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BatchSearchDomainInfo {
    /// 域名。示例值：`example.com`
    pub domain: Option<String>,
    /// 域名 ID。示例值：`12620698`
    pub domain_id: Option<u64>,
    /// 域名套餐等级。示例值：`DP_Free`
    pub domain_grade: Option<String>,
    /// 记录信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_list: Vec<BatchSearchRecordInfo>,
}

/// 批量操作筛选记录信息。
///
/// 被 `DescribeDomainAndRecordList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BatchSearchRecordInfo {
    /// 解析记录 ID。示例值：`15689601`
    pub record_id: Option<u64>,
    /// 解析线路。示例值：`默认`
    pub area: Option<String>,
    /// 记录备注。示例值：`首页`
    pub remark: Option<String>,
    /// TTL(秒)。示例值：`600`
    #[serde(rename = "TTL")]
    pub ttl: Option<u64>,
    /// 记录类型。示例值：`A`
    pub record_type: Option<String>,
    /// 记录是否启用。示例值：`1`
    pub enabled: Option<u64>,
    /// 权重。注意：此字段可能返回 null，表示取不到有效值。示例值：`20`
    pub weight: Option<u64>,
    /// 记录分组 ID。示例值：`0`
    pub group_id: Option<u64>,
    /// 子域名。示例值：`www`
    pub sub_domain: Option<String>,
    /// 解析值。示例值：`0.0.0.0`
    pub value: Option<String>,
    /// MX优先级。注意：此字段可能返回 null，表示取不到有效值。示例值：`0`
    #[serde(rename = "MX")]
    pub mx: Option<u64>,
}

/// 批量添加域名返回结构。
///
/// 被 `CreateDomainBatch` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDomainBatchDetail {
    /// 见RecordInfoBatch
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_list: Vec<CreateDomainBatchRecord>,
    /// 任务编号。示例值：`1`
    pub id: Option<u64>,
    /// 域名。示例值：`test.com`
    pub domain: Option<String>,
    /// 域名等级。示例值：`DP_FREE`
    pub domain_grade: Option<String>,
    /// 错误信息。注意：此字段可能返回 null，表示取不到有效值。
    pub err_msg: Option<String>,
    /// 该条任务运行状态。示例值：`waiting`
    pub status: Option<String>,
    /// 操作类型。示例值：`plus`
    pub operation: Option<String>,
}

/// 批量添加域名任务中的记录信息。
///
/// 被 `CreateDomainBatch` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDomainBatchRecord {
    /// 子域名(主机记录)。示例值：`www`
    pub sub_domain: Option<String>,
    /// 记录类型, 详见 DescribeRecordType 接口。示例值：`A`
    pub record_type: Option<String>,
    /// 解析记录的线路，详见 DescribeRecordLineList 接口。示例值：`百度`
    pub record_line: Option<String>,
    /// 记录值。示例值：`129.23.32.32`
    pub value: Option<String>,
    /// 记录的 TTL 值。示例值：`600`
    #[serde(rename = "TTL")]
    pub ttl: Option<u64>,
    /// 记录添加状态。示例值：`waiting`
    pub status: Option<String>,
    /// 操作类型。示例值：`plus`
    pub operation: Option<String>,
    /// 错误信息。注意：此字段可能返回 null，表示取不到有效值。
    pub err_msg: Option<String>,
    /// 此条记录在列表中的ID。示例值：`1`
    pub id: Option<u64>,
}

/// 批量添加记录返回结构。
///
/// 被 `CreateRecordBatch` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRecordBatchDetail {
    /// 见RecordInfoBatch
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_list: Vec<CreateRecordBatchRecord>,
    /// 任务编号。示例值：`1`
    pub id: Option<u64>,
    /// 域名。示例值：`test.com`
    pub domain: Option<String>,
    /// 域名等级。示例值：`DP_FREE`
    pub domain_grade: Option<String>,
    /// 错误信息。注意：此字段可能返回 null，表示取不到有效值。
    pub err_msg: Option<String>,
    /// 该条任务运行状态。示例值：`waiting`
    pub status: Option<String>,
    /// 操作类型。注意：此字段可能返回 null，表示取不到有效值。示例值：`plus`
    pub operation: Option<String>,
    /// 域名ID。示例值：`142123`
    pub domain_id: Option<u64>,
}

/// 批量添加记录任务中的记录信息。
///
/// 被 `CreateRecordBatch` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRecordBatchRecord {
    /// 子域名(主机记录)。示例值：`www`
    pub sub_domain: Option<String>,
    /// 记录类型, 详见 DescribeRecordType 接口。示例值：`A`
    pub record_type: Option<String>,
    /// 解析记录的线路，详见 DescribeRecordLineList 接口。示例值：`百度`
    pub record_line: Option<String>,
    /// 记录值。示例值：`129.23.32.32`
    pub value: Option<String>,
    /// 记录的 TTL 值。示例值：`600`
    #[serde(rename = "TTL")]
    pub ttl: Option<u64>,
    /// 记录添加状态。示例值：`waiting`
    pub status: Option<String>,
    /// 操作类型。注意：此字段可能返回 null，表示取不到有效值。示例值：`plus`
    pub operation: Option<String>,
    /// 错误信息。注意：此字段可能返回 null，表示取不到有效值。
    pub err_msg: Option<String>,
    /// 此条记录在列表中的ID。示例值：`1`
    pub id: Option<u64>,
    /// 记录的MX权重。示例值：`12`
    #[serde(rename = "MX")]
    pub mx: Option<u64>,
    /// 记录的权重。示例值：`10`
    pub weight: Option<u64>,
}

/// 自定义线路详情。
///
/// 被 `DescribeDomainCustomLineList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomLineInfo {
    /// 域名ID。示例值：`1009`
    pub domain_id: Option<u64>,
    /// 自定义线路名称。示例值：`testline1`
    pub name: Option<String>,
    /// 自定义线路IP段。示例值：`1.1.1.4-1.1.1.6`
    pub area: Option<String>,
    /// 已使用IP段个数。示例值：`10`
    pub use_count: Option<u64>,
    /// 允许使用IP段最大个数。示例值：`5000`
    pub max_count: Option<u64>,
}

/// 子订单号列表。
///
/// 被 `CreateAndPayDeal`、`CreateDeal` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Deals {
    /// 子订单ID。示例值：`238112403`
    pub deal_id: Option<String>,
    /// 子订单号。示例值：`2021042313242309098981923090934`
    pub deal_name: Option<String>,
    /// 资源ID。示例值：`d89780cd`
    pub resource_id: Option<String>,
}

/// 批量删除域名详情。
///
/// 被 `DeleteDomainBatch` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteDomainBatchDetail {
    /// 域名 ID。示例值：`12124`
    pub domain_id: Option<u64>,
    /// 域名。示例值：`domain.com`
    pub domain: Option<String>,
    /// 错误信息。注意：此字段可能返回 null，表示取不到有效值。示例值：`error`
    pub error: Option<String>,
    /// 删除状态。示例值：`waiting`
    pub status: Option<String>,
    /// 操作。示例值：`remove`
    pub operation: Option<String>,
}

/// 批量删除解析记录详情。
///
/// 被 `DeleteRecordBatch` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteRecordBatchDetail {
    /// 域名 ID。示例值：`12124`
    pub domain_id: Option<u64>,
    /// 域名。示例值：`domain.com`
    pub domain: Option<String>,
    /// 错误信息。注意：此字段可能返回 null，表示取不到有效值。示例值：`error`
    pub error: Option<String>,
    /// 删除状态。示例值：`waiting`
    pub status: Option<String>,
    /// 操作。示例值：`remove`
    pub operation: Option<String>,
    /// 解析记录列表，json 序列化之后的字符串形式。
    pub record_list: Option<String>,
}

/// 批量任务详情。
///
/// 被 `DescribeBatchTask` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBatchTaskDetail {
    /// 见BatchRecordInfo
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_list: Vec<BatchRecordInfo>,
    /// 任务编号。示例值：`1`
    pub id: Option<u64>,
    /// 域名。注意：此字段可能返回 null，表示取不到有效值。示例值：`test.com`
    pub domain: Option<String>,
    /// 域名等级。示例值：`DP_FREE`
    pub domain_grade: Option<String>,
    /// 错误信息。注意：此字段可能返回 null，表示取不到有效值。
    pub err_msg: Option<String>,
    /// 该条任务运行状态。示例值：`waiting`
    pub status: Option<String>,
    /// 操作类型。注意：此字段可能返回 null，表示取不到有效值。示例值：`plus`
    pub operation: Option<String>,
    /// 域名ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`142123`
    pub domain_id: Option<u64>,
}

/// 域名别名解析量统计信息。
///
/// 被 `DescribeDomainAnalytics` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainAliasAnalyticsItem {
    /// 域名解析量统计查询信息
    pub info: Option<DomainAnalyticsInfo>,
    /// 当前统计维度解析量小计
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<DomainAnalyticsDetail>,
}

/// 域名别名信息。
///
/// 被 `DescribeDomainAliasList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainAliasInfo {
    /// 域名别名ID。示例值：`1`
    pub id: Option<u64>,
    /// 域名别名。示例值：`mm.com`
    pub domain_alias: Option<String>,
    /// 别名状态：1-DNS不正确；2-正常；3-封禁。示例值：`1`
    pub status: Option<u64>,
}

/// 当前统计维度解析量小计。
///
/// 被 `DescribeDomainAnalytics`、`DescribeSubdomainAnalytics` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainAnalyticsDetail {
    /// 当前统计维度解析量小计。示例值：`1000`
    pub num: Option<u64>,
    /// 按天统计时，为统计日期。示例值：`2022-05-16`
    pub date_key: Option<String>,
    /// 按小时统计时，为统计的当前时间的小时数(0-23)。注意：此字段可能返回 null，表示取不到有效值。示例值：`0`
    pub hour_key: Option<u64>,
}

/// 域名解析量统计查询信息。
///
/// 被 `DescribeDomainAnalytics` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainAnalyticsInfo {
    /// 当前查询的域名。示例值：`example.com`
    pub domain: Option<String>,
    /// 当前统计周期开始时间。示例值：`2022-06-08`
    pub start_date: Option<String>,
    /// 当前统计周期结束时间。示例值：`2022-06-14`
    pub end_date: Option<String>,
    /// 解析量数据格式。枚举值：DATE：按天维度统计；HOUR：按小时维度统计。示例值：`DATE`
    #[serde(rename = "DNSFormat")]
    pub dns_format: Option<String>,
    /// 当前统计周期解析量总计。示例值：`10000`
    #[serde(rename = "DNSTotal")]
    pub dns_total: Option<u64>,
}

/// 列表页分页统计信息。
///
/// 被 `DescribeDomainFilterList`、`DescribeDomainList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainCountInfo {
    /// 符合条件的域名数量。示例值：`1`
    pub domain_total: Option<u64>,
    /// 用户可以查看的所有域名数量。示例值：`1`
    pub all_total: Option<u64>,
    /// 用户账号添加的域名数量。示例值：`1`
    pub mine_total: Option<u64>,
    /// 共享给用户的域名数量。示例值：`1`
    pub share_total: Option<u64>,
    /// 付费域名数量。示例值：`1`
    pub vip_total: Option<u64>,
    /// 暂停的域名数量。示例值：`1`
    pub pause_total: Option<u64>,
    /// dns设置错误的域名数量。示例值：`1`
    pub error_total: Option<u64>,
    /// 锁定的域名数量。示例值：`1`
    pub lock_total: Option<u64>,
    /// 封禁的域名数量。示例值：`1`
    pub spam_total: Option<u64>,
    /// 30天内即将到期的域名数量。示例值：`1`
    pub vip_expire: Option<u64>,
    /// 分享给其它人的域名数量。示例值：`1`
    pub share_out_total: Option<u64>,
    /// 指定分组内的域名数量。示例值：`1`
    pub group_total: Option<u64>,
}

/// 域名信息（创建域名时返回）。
///
/// 被 `CreateDomain` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainCreateInfo {
    /// 域名ID。示例值：`61`
    pub id: Option<u64>,
    /// 域名。示例值：`dnspod.cn`
    pub domain: Option<String>,
    /// 域名的punycode。示例值：`dnspod.cn`
    pub punycode: Option<String>,
    /// 域名的NS列表。示例值：`["source.dnspod.net","low.dnspod.net"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub grade_ns_list: Vec<String>,
}

/// 域名信息。
///
/// 被 `DescribeDomain` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainInfo {
    /// 域名ID。示例值：`65456`
    pub domain_id: Option<u64>,
    /// 域名状态，正常：ENABLE，暂停：PAUSE，封禁：SPAM。示例值：`enable`
    pub status: Option<String>,
    /// 域名套餐等级。示例值：`DP_EXTRA`
    pub grade: Option<String>,
    /// 域名分组ID。示例值：`1`
    pub group_id: Option<u64>,
    /// 是否星标域名。示例值：`no`
    pub is_mark: Option<String>,
    /// TTL(DNS记录缓存时间)，单位：秒。示例值：`600`
    #[serde(rename = "TTL")]
    pub ttl: Option<u64>,
    /// 域名备注。示例值：`firstdomain`
    pub remark: Option<String>,
    /// 域名Punycode。示例值：`dnspod.cn`
    pub punycode: Option<String>,
    /// 域名的NS列表。示例值：`["ns3.dnsv3.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dnspod_ns_list: Vec<String>,
    /// 域名。示例值：`dnspod.cn`
    pub domain: Option<String>,
    /// 域名等级代号。示例值：`2`
    pub grade_level: Option<u64>,
    /// 域名所属的用户ID。示例值：`12342`
    pub user_id: Option<u64>,
    /// 是否为付费域名。示例值：`yes`
    pub is_vip: Option<String>,
    /// 域名所有者的账号。示例值：`dnspod@dnspod.cn`
    pub owner: Option<String>,
    /// 域名等级的描述。示例值：`免费版`
    pub grade_title: Option<String>,
    /// 域名创建时间。示例值：`2020-03-24 15:43:35`
    pub created_on: Option<String>,
    /// 最后操作时间。示例值：`2020-03-24 15:43:35`
    pub updated_on: Option<String>,
    /// 腾讯云账户Uin。示例值：`100000014226`
    pub uin: Option<String>,
    /// 域名实际使用的NS列表。示例值：`["ns3.dnsv3.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub actual_ns_list: Vec<String>,
    /// 域名的记录数量。示例值：`1`
    pub record_count: Option<u64>,
    /// 域名所有者的账户昵称。示例值：`lili`
    pub owner_nick: Option<String>,
    /// 是否在付费套餐宽限期。示例值：`yes`
    pub is_grace_period: Option<String>,
    /// 是否在付费套餐缓冲期。示例值：`yes`
    pub vip_buffered: Option<String>,
    /// VIP套餐有效期开始时间。注意：此字段可能返回 null，表示取不到有效值。示例值：`2022-11-28 11:54:57`
    pub vip_start_at: Option<String>,
    /// VIP套餐有效期结束时间。注意：此字段可能返回 null，表示取不到有效值。示例值：`2023-11-28 11:54:57`
    pub vip_end_at: Option<String>,
    /// VIP套餐自动续费标识。可能的值为：default-默认；no-不自动续费；yes-自动续费。注意：此字段可能返回 null，表示取不到有效值。示例值：`Default`
    pub vip_auto_renew: Option<String>,
    /// VIP套餐资源ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`43111772`
    pub vip_resource_id: Option<String>,
    /// 是否是子域名。示例值：`true`
    pub is_sub_domain: Option<bool>,
    /// 域名关联的标签列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_list: Vec<TagItem>,
    /// 是否启用搜索引擎推送。示例值：`no`
    pub search_engine_push: Option<String>,
    /// 是否开启辅助 DNS。示例值：`yes`
    #[serde(rename = "SlaveDNS")]
    pub slave_dns: Option<String>,
    /// 域名DNS状态，错误：dnserror，正常：空字符串。示例值：`dnserror`
    #[serde(rename = "DNSStatus")]
    pub dns_status: Option<String>,
    /// CNAME加速启用状态。示例值：`disable`
    #[serde(rename = "CNAMESpeedup")]
    pub cname_speedup: Option<String>,
}

/// 域名列表元素。
///
/// 被 `DescribeDomainFilterList`、`DescribeDomainList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainListItem {
    /// 系统分配给域名的唯一标识。示例值：`12`
    pub domain_id: Option<u64>,
    /// 域名的原始格式。示例值：`qq.com`
    pub name: Option<String>,
    /// 域名的状态，正常：ENABLE，暂停：PAUSE，封禁：SPAM。示例值：`ENABLE`
    pub status: Option<String>,
    /// 域名默认的解析记录默认TTL值，单位：秒。示例值：`600`
    #[serde(rename = "TTL")]
    pub ttl: Option<u64>,
    /// 是否开启CNAME加速，开启：ENABLE，未开启：DISABLE。示例值：`DISABLE`
    #[serde(rename = "CNAMESpeedup")]
    pub cname_speedup: Option<String>,
    /// DNS 设置状态，错误：DNSERROR，正常：空字符串。示例值：`DNSERROR`
    #[serde(rename = "DNSStatus")]
    pub dns_status: Option<String>,
    /// 域名的套餐等级代码。示例值：`DP_FREE`
    pub grade: Option<String>,
    /// 域名所属的分组Id。示例值：`1`
    pub group_id: Option<u64>,
    /// 是否开启搜索引擎推送优化，是：YES，否：NO。示例值：`NO`
    pub search_engine_push: Option<String>,
    /// 域名备注说明。示例值：`重要域名`
    pub remark: Option<String>,
    /// 经过punycode编码后的域名格式。示例值：`xn--a9.com`
    pub punycode: Option<String>,
    /// 系统为域名分配的有效DNS。示例值：`["f1g1ns1.dnspod.net","f1g1ns2.dnspod.net"]`
    #[serde(
        rename = "EffectiveDNS",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub effective_dns: Vec<String>,
    /// 域名套餐等级对应的序号。示例值：`5`
    pub grade_level: Option<u64>,
    /// 套餐名称。示例值：`免费版`
    pub grade_title: Option<String>,
    /// 是否是付费套餐。示例值：`YES`
    pub is_vip: Option<String>,
    /// 付费套餐开通时间。示例值：`2021-04-07 13:34:20`
    pub vip_start_at: Option<String>,
    /// 付费套餐到期时间。示例值：`2022-04-07 13:34:20`
    pub vip_end_at: Option<String>,
    /// 域名是否开通VIP自动续费，是：YES，否：NO，默认：DEFAULT。示例值：`YES`
    pub vip_auto_renew: Option<String>,
    /// 域名下的记录数量。示例值：`20`
    pub record_count: Option<u64>,
    /// 域名添加时间。示例值：`2020-05-21 16:08:29`
    pub created_on: Option<String>,
    /// 域名更新时间。示例值：`2021-04-01 18:09:58`
    pub updated_on: Option<String>,
    /// 域名所属账号。示例值：`abc@tencent.com`
    pub owner: Option<String>,
    /// 域名关联的标签列表。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_list: Vec<TagItem>,
}

/// 域名共享信息。
///
/// 被 `DescribeDomainShareInfo` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainShareInfo {
    /// 域名共享对象的账号。示例值：`qcloud_uin_100000014227@qcloud.com`
    pub share_to: Option<String>,
    /// 共享模式，“rw”：可读写。“r”：只读。示例值：`r`
    pub mode: Option<String>,
    /// 共享状态“enabled”：共享成功。“pending”：共享到的账号不存在, 等待注册。示例值：`enabled`
    pub status: Option<String>,
}

/// 域名共享用户信息。
///
/// 被 `DescribeDomainShareUserList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainShareUserInfo {
    /// 共享记录ID。示例值：`21253`
    pub domain_share_id: Option<u64>,
    /// 共享模式。r-只读；rw-可读写。示例值：`rw`
    pub mode: Option<String>,
    /// 共享到的用户昵称。示例值：`张三`
    pub nickname: Option<String>,
    /// 共享到的用户UIN。示例值：`700000283316`
    #[serde(rename = "QCloudUIN")]
    pub q_cloud_uin: Option<String>,
    /// 共享状态。enabled-有效；pause-无效。示例值：`enabled`
    pub status: Option<String>,
    /// 共享的子域名。示例值：`api`
    pub sub_domain: Option<String>,
}

/// 生成的文件信息。
///
/// 被 `DescribeFileInfoByJobId` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FileInfo {
    /// 文件 id。示例值：`10`
    pub file_id: Option<u64>,
    /// 文件生成时间。示例值：`2023-01-17 14:54:06`
    pub created_on: Option<String>,
    /// 文件最后更新时间。示例值：`2023-01-17 14:54:07`
    pub updated_on: Option<String>,
    /// 文件涉及到的域名。示例值：`["dnspod.cn"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domains: Vec<String>,
    /// 文件名称。示例值：`xxxx.xlsx`
    pub name: Option<String>,
    /// 文件下载链接。注意：此字段可能返回 null，表示取不到有效值。示例值：`https://xxxx.xxx.xx`
    pub file_url: Option<String>,
    /// 生成文件的任务 id。示例值：`11`
    pub job_id: Option<u64>,
    /// 生成文件的进度。100 表示 完成度为100%。示例值：`100`
    pub progress: Option<u64>,
    /// 文件状态。OK：已完成；RUNNING：正在生成中；ERROR：生成失败；CANCELED：文件已取消生成；CANCELING：文件正在取消生成；EXPIRED：文件已过期。示例值：`OK`
    pub status: Option<String>,
    /// 生成文件的任务类型。RECORD_LOG：解析量数据；RECORD_EXPORT：导出解析记录；DOMAIN_EXPORT：导出域名列表。示例值：`RECORD_LOG`
    pub r#type: Option<String>,
    /// 剩余时间
    pub left_time: Option<LeftTime>,
}

/// 域名分组列表。
///
/// 被 `DescribeDomainGroupList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GroupInfo {
    /// 分组ID。示例值：`1`
    pub group_id: Option<u64>,
    /// 分组名称。示例值：`很少修改`
    pub group_name: Option<String>,
    /// 分组类型。示例值：`system`
    pub group_type: Option<String>,
    /// 该分组中域名个数。示例值：`1`
    pub size: Option<u64>,
}

/// 键值对。
///
/// 被 `ModifyRecordFields` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct KeyValue {
    /// 键。示例值：`ttl`
    #[builder(into)]
    pub key: String,
    /// 值。示例值：`600`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<String>,
}

/// 批量生成文件剩余时间。
///
/// 被 `DescribeFileInfoByJobId` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LeftTime {
    /// 剩余天数。示例值：`2`
    pub days: Option<u64>,
    /// 剩余小时数。示例值：`4`
    pub hours: Option<u64>,
    /// 剩余分钟数。示例值：`49`
    pub mins: Option<u64>,
}

/// 自定义线路分组详细信息。
///
/// 被 `CreateLineGroup` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LineGroupDetail {
    /// 自定义线路分组ID。示例值：`10`
    pub id: Option<u64>,
    /// 自定线路分组名称。示例值：`testgroup99`
    pub name: Option<String>,
    /// 自定义线路分组包含的线路列表。示例值：`["铁通","奇虎"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub lines: Vec<String>,
}

/// 线路分组信息。
///
/// 被 `DescribeRecordLineList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LineGroupInfo {
    /// 线路分组ID。示例值：`15=0`
    pub line_id: Option<String>,
    /// 线路分组名称。示例值：`华北`
    pub name: Option<String>,
    /// 分组类型。示例值：`system`
    pub r#type: Option<String>,
    /// 线路分组包含的线路列表。示例值：`["电信","安徽电信","北京电信"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub line_list: Vec<String>,
}

/// 自定义线路分组元素。
///
/// 被 `DescribeLineGroupList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LineGroupItem {
    /// 域名ID。示例值：`1254`
    pub domain_id: Option<u64>,
    /// 自定义线路分组ID。示例值：`213`
    pub id: Option<u64>,
    /// 自定义线路分组名称。示例值：`testgroup4`
    pub name: Option<String>,
    /// 自定义线路分组包含的线路。示例值：`["百度","必应","谷歌"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub lines: Vec<String>,
    /// 创建时间。示例值：`2021-04-07 13:34:20`
    pub created_on: Option<String>,
    /// 更新时间。示例值：`2022-04-07 13:34:20`
    pub updated_on: Option<String>,
}

/// 自定义线路数量信息。
///
/// 被 `DescribeLineGroupList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LineGroupSum {
    /// 本次请求返回自定义线路分组个数。示例值：`3`
    pub now_total: Option<u64>,
    /// 自定义线路分组总数。示例值：`5`
    pub total: Option<u64>,
    /// 还可允许添加的自定义线路分组个数。示例值：`1`
    pub available_count: Option<u64>,
}

/// 解析线路信息。
///
/// 被 `DescribeRecordLineList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LineInfo {
    /// 线路名称。示例值：`电信`
    pub name: Option<String>,
    /// 线路ID。示例值：`10=0`
    pub line_id: Option<String>,
}

/// 域名解析记录线路信息。
///
/// 被 `DescribeRecordLineCategoryList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LineItem {
    /// 解析线路名称。示例值：`电信`
    pub line_name: Option<String>,
    /// 解析线路 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`10=0`
    pub line_id: Option<String>,
    /// 当前线路在当前域名下是否可用。示例值：`true`
    pub useful: Option<bool>,
    /// 当前线路最低套餐等级要求。注意：此字段可能返回 null，表示取不到有效值。示例值：`DP_Free`
    pub grade: Option<String>,
    /// 当前线路分类下的子线路列表。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sub_group: Vec<LineItem>,
    /// 自定义线路分组内包含的线路。注意：此字段可能返回 null，表示取不到有效值。示例值：`["电信","安徽电信","北京电信"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub lines: Vec<String>,
}

/// 域名锁定信息。
///
/// 被 `ModifyDomainLock` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LockInfo {
    /// 域名 ID。示例值：`62`
    pub domain_id: Option<u64>,
    /// 域名解锁码。示例值：`M3xkbnNwb2Quc2l0ZXwxNjE3MzMwODMwfDhlMTkyODZlOGJjMjU4MDBlNjVlZDA1`
    pub lock_code: Option<String>,
    /// 域名自动解锁日期。示例值：`2021-05-02`
    pub lock_end: Option<String>,
}

/// 批量修改记录返回结构。
///
/// 被 `ModifyRecordBatch` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRecordBatchDetail {
    /// 见RecordInfoBatchModify
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_list: Vec<BatchRecordInfo>,
    /// 任务编号。示例值：`1`
    pub id: Option<u64>,
    /// 域名。示例值：`test.com`
    pub domain: Option<String>,
    /// 域名等级。示例值：`DP_FREE`
    pub domain_grade: Option<String>,
    /// 错误信息。注意：此字段可能返回 null，表示取不到有效值。
    pub err_msg: Option<String>,
    /// 该条任务运行状态。示例值：`waiting`
    pub status: Option<String>,
    /// 操作类型。注意：此字段可能返回 null，表示取不到有效值。示例值：`plus`
    pub operation: Option<String>,
    /// 域名ID。示例值：`142123`
    pub domain_id: Option<u64>,
}

/// 批量修改记录入参，指定修改的记录ID和记录内容。
///
/// 被 `ModifyRecordBatchV3` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordItem {
    /// 记录 ID。示例值：`123`
    pub record_id: u64,
    /// 主机记录。示例值：`www`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
    /// 记录类型。示例值：`A`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_type: Option<String>,
    /// 记录线路。示例值：`默认`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line: Option<String>,
    /// 记录值。示例值：`119.29.29.29`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<String>,
    /// 解析记录状态 1：开启 0：暂停。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enabled: Option<String>,
    /// 备注信息。示例值：`备注`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 权重。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<u64>,
    /// MX优先级。示例值：`5`
    #[serde(rename = "MX", skip_serializing_if = "Option::is_none")]
    pub mx: Option<u64>,
    /// TTL缓存时间。示例值：`600`
    #[serde(rename = "TTL", skip_serializing_if = "Option::is_none")]
    pub ttl: Option<u64>,
}

/// 套餐配置明细。
///
/// 被 `DescribePackageDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PackageDetailItem {
    /// 套餐原价。示例值：`188`
    pub real_price: Option<u64>,
    /// 可更换域名次数。示例值：`10`
    pub changed_times: Option<u64>,
    /// 允许设置的最小 TTL 值。示例值：`120`
    pub min_ttl: Option<u64>,
    /// 负载均衡数量。示例值：`4`
    pub record_roll: Option<u64>,
    /// 子域名级数。示例值：`3`
    pub sub_domain_level: Option<u64>,
    /// 泛解析级数。示例值：`5`
    pub max_wildcard: Option<u64>,
    /// DNS 服务集群个数。示例值：`8 个`
    pub dns_server_region: Option<String>,
    /// 套餐名称。示例值：`免费版`
    pub domain_grade_cn: Option<String>,
    /// 套餐代号。示例值：`1`
    pub grade_level: Option<u64>,
    /// 套餐对应的 NS。示例值：`["s4g2m.dnspod.net","g8y9f.dnspod.net"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ns: Vec<String>,
    /// 套餐代码。示例值：`DP_Free`
    pub domain_grade: Option<String>,
}

/// 套餐列表元素。
///
/// 被 `DescribeDomainVipList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PackageListItem {
    /// 域名ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`12`
    pub domain_id: Option<u64>,
    /// 域名的原始格式。注意：此字段可能返回 null，表示取不到有效值。示例值：`zhaodapian.com`
    pub domain: Option<String>,
    /// 套餐等级代码。示例值：`DP_FREE`
    pub grade: Option<String>,
    /// 套餐名称。示例值：`免费版`
    pub grade_title: Option<String>,
    /// 付费套餐开通时间。示例值：`2021-04-07 13:34:20`
    pub vip_start_at: Option<String>,
    /// 付费套餐到期时间。示例值：`2022-04-07 13:34:20`
    pub vip_end_at: Option<String>,
    /// 域名是否开通VIP自动续费，是：YES，否：NO，默认：DEFAULT。示例值：`YES`
    pub vip_auto_renew: Option<String>,
    /// 套餐剩余换绑/绑定域名次数。示例值：`2`
    pub remain_times: Option<u64>,
    /// 套餐资源ID。示例值：`bb355194`
    pub resource_id: Option<String>,
    /// 域名等级代号。示例值：`9`
    pub grade_level: Option<u64>,
    /// 套餐绑定的域名的状态。示例值：`enable`
    pub status: Option<String>,
    /// 套餐是否处于宽限期。示例值：`yes`
    pub is_grace_period: Option<String>,
    /// 是否降级。示例值：`true`
    pub downgrade: Option<bool>,
    /// 关联安全防护信息。注意：此字段可能返回 null，表示取不到有效值。
    pub security_info: Option<SecurityInfo>,
    /// 套餐绑定的域名是否为子域名。注意：此字段可能返回 null，表示取不到有效值。示例值：`true`
    pub is_sub_domain: Option<bool>,
}

/// 域名概览明细。
///
/// 被 `DescribeDomainPreview` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PreviewDetail {
    /// 域名。示例值：`zhaodapian.com`
    pub name: Option<String>,
    /// 域名套餐代码。示例值：`DP_Expert`
    pub grade: Option<String>,
    /// 域名套餐名称。示例值：`企业版`
    pub grade_title: Option<String>,
    /// 域名记录数。示例值：`108`
    pub records: Option<u64>,
    /// 域名停靠状态。0 未开启 1 已开启 2 已暂停。示例值：`0`
    pub domain_parking_status: Option<u64>,
    /// 自定义线路数量。示例值：`12`
    pub line_count: Option<u64>,
    /// 自定义线路分组数量。示例值：`20`
    pub line_group_count: Option<u64>,
    /// 域名别名数量。示例值：`5`
    pub alias_count: Option<u64>,
    /// 允许添加的最大域名别名数量。示例值：`20`
    pub max_alias_count: Option<u64>,
    /// 昨天的解析量。示例值：`5439`
    pub resolve_count: Option<u64>,
    /// 增值服务数量。示例值：`15`
    #[serde(rename = "VASCount")]
    pub vas_count: Option<u64>,
}

/// 域名权限项。
///
/// 被 `DescribeDomainPurview` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PurviewInfo {
    /// 权限名称。示例值：`分省线路类型`
    pub name: Option<String>,
    /// 权限值。示例值：`yes`
    pub value: Option<String>,
}

/// 查询记录列表的数量统计信息。
///
/// 被 `DescribeRecordFilterList`、`DescribeRecordList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RecordCountInfo {
    /// 子域名数量。示例值：`2`
    pub subdomain_count: Option<u64>,
    /// 列表返回的记录数。示例值：`2`
    pub list_count: Option<u64>,
    /// 总的记录数。示例值：`10`
    pub total_count: Option<u64>,
}

/// 解析记录分组信息。
///
/// 被 `DescribeRecordGroupList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RecordGroupInfo {
    /// 分组 ID。示例值：`1344`
    pub group_id: Option<u64>,
    /// 分组名称。示例值：`分组1`
    pub group_name: Option<String>,
    /// 分组类型：system-系统；user-用户。示例值：`user`
    pub group_type: Option<String>,
}

/// 记录信息。
///
/// 被 `DescribeRecord` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RecordInfo {
    /// 记录 ID。示例值：`158`
    pub id: Option<u64>,
    /// 子域名(主机记录)。示例值：`www`
    pub sub_domain: Option<String>,
    /// 记录类型, 详见 DescribeRecordType 接口。示例值：`A`
    pub record_type: Option<String>,
    /// 解析记录的线路，详见 DescribeRecordLineList 接口。示例值：`百度`
    pub record_line: Option<String>,
    /// 解析记录的线路 ID，详见 DescribeRecordLineList 接口。示例值：`90=0`
    pub record_line_id: Option<String>,
    /// 记录值。示例值：`129.23.32.32`
    pub value: Option<String>,
    /// 记录权重值。注意：此字段可能返回 null，表示取不到有效值。示例值：`10`
    pub weight: Option<u64>,
    /// 记录的 MX 记录值，非 MX 记录类型，默认为 0。示例值：`20`
    #[serde(rename = "MX")]
    pub mx: Option<u64>,
    /// 记录的 TTL 值。示例值：`600`
    #[serde(rename = "TTL")]
    pub ttl: Option<u64>,
    /// 记录状态。0表示禁用，1表示启用。示例值：`1`
    pub enabled: Option<u64>,
    /// 该记录的 D 监控状态。"Ok"：服务器正常。"Warn"：该记录有报警, 服务器返回 4XX。"Down"：服务器宕机。""：该记录未开启 D 监控。示例值：`Ok`
    pub monitor_status: Option<String>,
    /// 记录的备注。示例值：`这是解析记录的备注`
    pub remark: Option<String>,
    /// 记录最后更新时间。示例值：`2021-03-31 11:38:02`
    pub updated_on: Option<String>,
    /// 域名 ID。示例值：`62`
    pub domain_id: Option<u64>,
}

/// 记录列表元素。
///
/// 被 `DescribeRecordFilterList`、`DescribeRecordList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RecordListItem {
    /// 记录Id。示例值：`1`
    pub record_id: Option<u64>,
    /// 记录值。示例值：`1.1.1.1`
    pub value: Option<String>,
    /// 记录状态，启用：ENABLE，暂停：DISABLE。示例值：`ENABLE`
    pub status: Option<String>,
    /// 更新时间。示例值：`2021-03-28 11:27:09`
    pub updated_on: Option<String>,
    /// 主机名。示例值：`m`
    pub name: Option<String>,
    /// 记录线路。示例值：`默认`
    pub line: Option<String>,
    /// 线路Id。示例值：`0`
    pub line_id: Option<String>,
    /// 记录类型。示例值：`A`
    pub r#type: Option<String>,
    /// 记录权重，用于负载均衡记录。注意：此字段可能返回 null，表示取不到有效值。示例值：`20`
    pub weight: Option<u64>,
    /// 记录监控状态，正常：OK，告警：WARN，宕机：DOWN，未设置监控或监控暂停则为空。示例值：`OK`
    pub monitor_status: Option<String>,
    /// 记录备注说明。示例值：`用于api`
    pub remark: Option<String>,
    /// 记录缓存时间，单位：秒。示例值：`600`
    #[serde(rename = "TTL")]
    pub ttl: Option<u64>,
    /// MX值。示例值：`10`
    #[serde(rename = "MX")]
    pub mx: Option<u64>,
    /// 是否是默认的ns记录。示例值：`true`
    #[serde(rename = "DefaultNS")]
    pub default_ns: Option<bool>,
}

/// 域名别名解析量统计信息。
///
/// 被 `DescribeResolveCount` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResolveCountAliasItem {
    /// 域名解析量统计信息
    pub info: Option<ResolveCountInfo>,
    /// 解析量明细
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<ResolveCountDataItem>,
}

/// 解析量小计。
///
/// 被 `DescribeResolveCount` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResolveCountDataItem {
    /// 解析量。示例值：`1000`
    pub num: Option<u64>,
    /// 统计的时间点。示例值：`2024-11-11 02:00:00`
    pub date_key: Option<String>,
}

/// 域名解析量统计信息。
///
/// 被 `DescribeResolveCount` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResolveCountInfo {
    /// 当前查询的域名。示例值：`example.com`
    pub domain: Option<String>,
    /// 当前统计周期开始时间。示例值：`2022-06-08`
    pub start_date: Option<String>,
    /// 当前统计周期结束时间。示例值：`2022-06-14`
    pub end_date: Option<String>,
    /// 当前统计的子域名。示例值：`admin`
    pub sub_domain: Option<String>,
    /// 当前统计周期解析量总计。示例值：`10000`
    #[serde(rename = "DNSTotal")]
    pub dns_total: Option<u64>,
    /// 数据统计格式，取值为minute、hour、day，分别表示按十分钟、小时、天统计数据。示例值：`hour`
    #[serde(rename = "DNSFormat")]
    pub dns_format: Option<String>,
}

/// 套餐中安全防护信息。
///
/// 被 `DescribeDomainVipList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityInfo {
    /// 是否是免费赠送：yes-是；no-不是。示例值：`yes`
    pub is_defend_free: Option<String>,
    /// 防护类型。示例值：`security_almighty`
    pub key: Option<String>,
    /// 资源 ID。示例值：`sd12fgs12`
    pub resource_id: Option<String>,
}

/// 域名解析快照配置。
///
/// 被 `DescribeSnapshotConfig` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SnapshotConfig {
    /// 配置类型：空字符串-不备份，half_hour-每半小时，hourly-每小时，daily-每天，monthly-每月。示例值：`half_hour`
    pub config: Option<String>,
    /// 添加时间。示例值：`2022-09-19 15:01:35`
    pub created_on: Option<String>,
    /// 所属域名 ID。示例值：`13452`
    pub domain_id: Option<String>,
    /// 配置 ID。示例值：`21`
    pub id: Option<String>,
    /// 快照数量。示例值：`2`
    pub snapshot_count: Option<u64>,
    /// 状态：enable-启用，disable-禁用。示例值：`enable`
    pub status: Option<String>,
    /// 更新时间。示例值：`2022-09-19 15:01:35`
    pub updated_on: Option<String>,
}

/// 快照信息。
///
/// 被 `DescribeSnapshotList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SnapshotInfo {
    /// 快照的对象存储地址。示例值：`https://xx.cos.xx.com/xx.csv`
    pub cos_url: Option<String>,
    /// 添加时间。示例值：`2022-09-20 14:03:13`
    pub created_on: Option<String>,
    /// 所属域名。示例值：`xxyy.com`
    pub domain: Option<String>,
    /// 快照记录 ID。示例值：`957A1A5B`
    pub id: Option<String>,
    /// 域名解析记录数。示例值：`2`
    pub record_count: Option<String>,
    /// 状态：normal-正常，create-备份中。示例值：`normal`
    pub status: Option<String>,
}

/// 快照列表分页信息。
///
/// 被 `DescribeSnapshotList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SnapshotPageInfo {
    /// 快照总数。示例值：`10`
    pub total: Option<u64>,
}

/// 快照解析记录。
///
/// 被快照回滚相关接口引用。官方文档中 TTL / MX / Weight / RecordId 均为字符串。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SnapshotRecord {
    /// 子域名。示例值：`www`
    #[builder(into)]
    pub sub_domain: String,
    /// 记录类型。示例值：`A`
    #[builder(into)]
    pub record_type: String,
    /// 解析线路。示例值：`默认`
    #[builder(into)]
    pub record_line: String,
    /// 解析值。示例值：`0.0.0.0`
    #[builder(into)]
    pub value: String,
    /// TTL(秒)。示例值：`600`
    #[serde(rename = "TTL")]
    #[builder(into)]
    pub ttl: String,
    /// 解析记录 ID。示例值：`15689601`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_id: Option<String>,
    /// MX优先级。注意：此字段可能返回 null，表示取不到有效值。示例值：`0`
    #[serde(rename = "MX", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mx: Option<String>,
    /// 权重。注意：此字段可能返回 null，表示取不到有效值。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub weight: Option<String>,
    /// 失败原因。注意：此字段可能返回 null，表示取不到有效值。示例值：`线路不存在`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub reason: Option<String>,
}

/// 批量导出子域名解析量查询条件。
///
/// 被 `CreateSubDomainsAnalyticsFile` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SubDomainsAnalyticsParamsItem {
    /// 要查询解析量的主域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 要查询解析量的子域名主机头。示例值：`www`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
    /// 查询子域名列表的偏移量。没有指定查询的 Subdomain 参数时，根据分页参数返回每页子域名解析量。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 查询子域名列表的每页条数。没有指定查询的 Subdomain 参数时，根据分页参数返回每页子域名解析量。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
}

/// 子域名别名解析量统计信息。
///
/// 被 `DescribeSubdomainAnalytics` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubdomainAliasAnalyticsItem {
    /// 子域名解析量统计查询信息
    pub info: Option<SubdomainAnalyticsInfo>,
    /// 当前统计维度解析量小计
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<DomainAnalyticsDetail>,
}

/// 子域名解析量统计查询信息。
///
/// 被 `DescribeSubdomainAnalytics` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubdomainAnalyticsInfo {
    /// 当前查询的域名。示例值：`example.com`
    pub domain: Option<String>,
    /// 当前统计周期开始时间。示例值：`2022-06-08`
    pub start_date: Option<String>,
    /// 当前统计周期结束时间。示例值：`2022-06-14`
    pub end_date: Option<String>,
    /// 解析量数据格式。枚举值：DATE：按天维度统计；HOUR：按小时维度统计。示例值：`DATE`
    #[serde(rename = "DNSFormat")]
    pub dns_format: Option<String>,
    /// 当前统计周期解析量总计。示例值：`10000`
    #[serde(rename = "DNSTotal")]
    pub dns_total: Option<u64>,
    /// 当前统计的子域名。示例值：`admin`
    pub sub_domain: Option<String>,
}

/// 标签项。
///
/// 被 `CreateDomain`、`DescribeDomain`、`DescribeDomainFilterList`、`DescribeDomainList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TagItem {
    /// 标签键。示例值：`key1`
    #[builder(into)]
    pub tag_key: String,
    /// 标签值。示例值：`value1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_value: Option<String>,
}

/// 标签过滤条件。
///
/// 被 `DescribeDomainFilterList`、`DescribeDomainList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TagItemFilter {
    /// 标签键。示例值：`test1`
    #[builder(into)]
    pub tag_key: String,
    /// 标签值。示例值：`val1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_value: Option<Vec<String>>,
}

/// 用户信息。
///
/// 被 `DescribeUserDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UserInfo {
    /// 用户昵称。示例值：`myfm`
    pub nick: Option<String>,
    /// 用户ID。示例值：`1000`
    pub id: Option<u64>,
    /// 用户账号, 邮箱格式。示例值：`qcloud_uin_1000@qcloud.com`
    pub email: Option<String>,
    /// 账号状态: "enabled": 正常; "disabled": 被封禁。示例值：`enabled`
    pub status: Option<String>,
    /// 电话号码。示例值：`188****8888`
    pub telephone: Option<String>,
    /// 邮箱是否通过验证："yes": 通过; "no": 未通过。示例值：`yes`
    pub email_verified: Option<String>,
    /// 手机是否通过验证："yes": 通过； "no": 未通过。示例值：`yes`
    pub telephone_verified: Option<String>,
    /// 账号等级, 按照用户账号下域名等级排序, 选取一个最高等级为账号等级。示例值：`DP_Free`
    pub user_grade: Option<String>,
    /// 用户名称, 企业用户对应为公司名称。示例值：`王小云`
    pub real_name: Option<String>,
    /// 是否绑定微信："yes": 通过； "no": 未通过。示例值：`yes`
    pub wechat_binded: Option<String>,
    /// 用户UIN。示例值：`1000`
    pub uin: Option<u64>,
    /// 所属 DNS 服务器。示例值：`["r6i9m.dnspod.net","a6i6c.dnspod.net"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub free_ns: Vec<String>,
    /// 用户是否允许任何人转移域名到本账号。示例值：`true`
    pub allow_transfer_in: Option<bool>,
}

/// 域名增值服务用量。
///
/// 被 `DescribeVASStatistic` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VASStatisticItem {
    /// 增值服务名称。示例值：`域名别名`
    pub name: Option<String>,
    /// 增值服务标识。示例值：`Name`
    pub key: Option<String>,
    /// 增值服务最大用量。示例值：`999`
    pub limit_count: Option<u64>,
    /// 增值服务已使用的用量。示例值：`2`
    pub use_count: Option<u64>,
}

/// 增值服务信息。
///
/// 被 `DescribeVasList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VasListItem {
    /// 规格总数。示例值：`5`
    pub limit_number: Option<u64>,
    /// 购买时间。示例值：`2022-08-22`
    pub started_at: Option<String>,
    /// 到期时间。示例值：`2023-08-22`
    pub ended_at: Option<String>,
    /// 资源唯一 ID。示例值：`33d4e22f`
    pub resource_id: Option<String>,
    /// 自动续费标识。示例值：`default`
    pub auto_renew: Option<String>,
    /// 已绑定的域名。示例值：`xxx.com`
    pub domain: Option<String>,
    /// 绑定类型。示例值：`user`
    pub bind_type: Option<String>,
    /// 增值服务类型。示例值：`ptr`
    pub key: Option<String>,
    /// 增值服务名。示例值：`PTR 反解析记录`
    pub name: Option<String>,
    /// 是否可续费。示例值：`true`
    pub can_renew: Option<bool>,
    /// 是否只允许付费套餐域名可购买。示例值：`true`
    pub vip_domain: Option<bool>,
}

/// Whois联系信息。
///
/// 被 `DescribeDomainWhois` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WhoisContact {
    /// 管理员联系信息。注意：此字段可能返回 null，表示取不到有效值。
    pub admin: Option<WhoisContactAddress>,
    /// 账单联系信息。注意：此字段可能返回 null，表示取不到有效值。
    pub billing: Option<WhoisContactAddress>,
    /// 注册人联系信息。注意：此字段可能返回 null，表示取不到有效值。
    pub registrant: Option<WhoisContactAddress>,
    /// 技术联系信息。注意：此字段可能返回 null，表示取不到有效值。
    pub tech: Option<WhoisContactAddress>,
}

/// Whois联系信息地址。
///
/// 被 `DescribeDomainWhois` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WhoisContactAddress {
    /// 城市。注意：此字段可能返回 null，表示取不到有效值。示例值：`Changsha`
    pub city: Option<String>,
    /// 国家。注意：此字段可能返回 null，表示取不到有效值。示例值：`CN`
    pub country: Option<String>,
    /// 电子邮箱。注意：此字段可能返回 null，表示取不到有效值。示例值：`testuser@dnspod.cn`
    pub email: Option<String>,
    /// 传真。注意：此字段可能返回 null，表示取不到有效值。示例值：`0434-439752`
    pub fax: Option<String>,
    /// 传真分机号。注意：此字段可能返回 null，表示取不到有效值。示例值：`324`
    pub fax_ext: Option<String>,
    /// Handle。注意：此字段可能返回 null，表示取不到有效值。示例值：`REDACTED FOR PRIVACY`
    pub handle: Option<String>,
    /// 名称。注意：此字段可能返回 null，表示取不到有效值。示例值：`Jerry`
    pub name: Option<String>,
    /// 组织机构。注意：此字段可能返回 null，表示取不到有效值。示例值：`测试的组织`
    pub organization: Option<String>,
    /// 电话。注意：此字段可能返回 null，表示取不到有效值。示例值：`189XXXX435`
    pub phone: Option<String>,
    /// 邮编。注意：此字段可能返回 null，表示取不到有效值。示例值：`4253006`
    pub postal_code: Option<String>,
    /// 省份/州。注意：此字段可能返回 null，表示取不到有效值。示例值：`Hu Nan`
    pub state: Option<String>,
    /// 街道地址。注意：此字段可能返回 null，表示取不到有效值。示例值：`Zhong Jian Zhi Hui Gu`
    pub street: Option<String>,
}

/// Whois信息。
///
/// 被 `DescribeDomainWhois` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WhoisInfo {
    /// 联系信息。注意：此字段可能返回 null，表示取不到有效值。
    pub contacts: Option<WhoisContact>,
    /// 域名注册时间。注意：此字段可能返回 null，表示取不到有效值。示例值：`2021-11-07 14:42:55`
    pub creation_date: Option<String>,
    /// 域名到期时间。注意：此字段可能返回 null，表示取不到有效值。示例值：`2023-11-07 14:42:55`
    pub expiration_date: Option<String>,
    /// 是否是在腾讯云注册的域名。注意：此字段可能返回 null，表示取不到有效值。示例值：`true`
    pub is_qcloud: Option<bool>,
    /// 是否当前操作账号注册的域名。注意：此字段可能返回 null，表示取不到有效值。示例值：`true`
    pub is_qcloud_owner: Option<bool>,
    /// 域名配置的NS。注意：此字段可能返回 null，表示取不到有效值。示例值：`["ns3.dnsv5.com","ns4.dnsv5.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub name_servers: Vec<String>,
    /// Whois原始信息。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub raw: Vec<String>,
    /// 域名注册商。注意：此字段可能返回 null，表示取不到有效值。示例值：`["DNSPod, Inc."]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub registrar: Vec<String>,
    /// 状态。注意：此字段可能返回 null，表示取不到有效值。示例值：`["ok https://icann.org/epp#ok"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub status: Vec<String>,
    /// 更新日期。注意：此字段可能返回 null，表示取不到有效值。示例值：`2022-11-17 14:42:55`
    pub updated_date: Option<String>,
    /// dnssec。注意：此字段可能返回 null，表示取不到有效值。示例值：`unsigned`
    pub dnssec: Option<String>,
    /// 腾讯注册商资质。示例值：`epp`
    pub registrar_type: Option<String>,
}
