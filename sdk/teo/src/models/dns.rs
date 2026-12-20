//! DNS 记录相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateDnsRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80720>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDnsRecordRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// DNS 记录名，如果是中文、韩文、日文域名，需要转换为 punycode 后输入。
    #[builder(into)]
    pub name: String,
    /// DNS 记录类型，取值有： A：将域名指向一个外网 IPv4 地址，如 8.8.8.8； AAAA：将域名指向一个外网 IPv6 地址； MX：用于邮箱服务器。存在多条 MX
    /// 记录时，优先级越低越优先； CNAME：将域名指向另一个域名，再由该域名解析出最终 IP 地址； TXT：对域名进行标识和说明，常用于域名验证和 SPF 记录（反垃圾邮件）；
    /// NS：如果需要将子域名交给其他 DNS 服务商解析，则需要添加 NS 记录。根域名无法添加 NS 记录； CAA：指定可为本站点颁发证书的 CA；
    /// SRV：标识某台服务器使用了某个服务，常见于微软系统的目录管理。 不同的记录类型呢例如 SRV、CAA
    /// 记录对主机记录名称、记录值格式有不同的要求，各记录类型的详细说明介绍和格式示例请参考：[解析记录类型介绍](https://cloud.tencent.com/document/product/1552/90453#2f681022-91ab-4a9e-ac3d-0a6c454d954e)。
    #[builder(into)]
    pub r#type: String,
    /// DNS 记录内容，根据 Type 值填入与之相对应的内容，如果是中文、韩文、日文域名，需要转换为 punycode 后输入。
    #[builder(into)]
    pub content: String,
    /// DNS 记录解析线路，不指定默认为 Default，表示默认解析线路，代表全部地域生效。 – 解析线路配置仅适用于当 Type（DNS 记录类型）为 A、AAAA、CNAME 时。 –
    /// 解析线路配置仅适用于标准版、企业版套餐使用，取值请参考：[解析线路及对应代码枚举](https://cloud.tencent.com/document/product/1552/112542)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub location: Option<String>,
    /// 缓存时间，用户可指定值范围 60~86400，数值越小，修改记录各地生效时间越快，默认为 300，单位：秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ttl: Option<i64>,
    /// DNS 记录权重，用户可指定值范围 -1~100，设置为 0 时表示不解析，不指定默认为 -1，表示不设置权重。权重配置仅适用于当 Type（DNS 记录类型）为 A、AAAA、CNAME
    /// 时。 注意：同一个子域名下，相同解析线路的不同 DNS 记录，应保持同时设置权重或者同时都不设置权重。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub weight: Option<i64>,
    /// MX 记录优先级，该参数仅在当 Type（DNS 记录类型）为 MX 时生效，值越小优先级越高，用户可指定值范围0~50，不指定默认为0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub priority: Option<i64>,
}

/// `CreateDnsRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80720>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDnsRecordResponse {
    /// DNS 记录 ID。
    pub record_id: Option<String>,
}

/// `DeleteDnsRecordsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80718>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDnsRecordsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 待删除的 DNS 记录 ID 列表，上限：1000。
    #[builder(into)]
    pub record_ids: Vec<String>,
}

/// `DescribeDnsRecordsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80716>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDnsRecordsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目，默认值：20，上限：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values 的上限为20。详细的过滤条件如下： id： 按照 DNS 记录 ID 进行过滤，支持模糊查询； name：按照 DNS 记录名称进行过滤，支持模糊查询；
    /// content：按照 DNS 记录内容进行过滤，支持模糊查询； type：按照 DNS 记录类型进行过滤，不支持模糊查询。可选项： A：将域名指向一个外网 IPv4 地址，如 8.8.8.8；
    /// AAAA：将域名指向一个外网 IPv6 地址； CNAME：将域名指向另一个域名，再由该域名解析出最终 IP 地址； TXT：对域名进行标识和说明，常用于域名验证和 SPF
    /// 记录（反垃圾邮件）； NS：如果需要将子域名交给其他 DNS 服务商解析，则需要添加 NS 记录。根域名无法添加 NS 记录； CAA：指定可为本站点颁发证书的 CA；
    /// SRV：标识某台服务器使用了某个服务，常见于微软系统的目录管理； MX：指定收件人邮件服务器。 ttl：按照解析生效时间进行过滤，不支持模糊查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
    /// 排序依据，取值有： content：DNS 记录内容； created-on：DNS 记录创建时间； name：DNS 记录名称； ttl：缓存时间； type：DNS 记录类型。 默认根据
    /// type, name 属性组合排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<String>,
    /// 列表排序方式，取值有： asc：升序排列； desc：降序排列。 默认值为 asc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_order: Option<String>,
    /// 匹配方式，取值有： all：返回匹配所有查询条件的记录； any：返回匹配任意一个查询条件的记录。 默认值为 all。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#match: Option<String>,
}

/// `DescribeDnsRecordsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80716>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDnsRecordsResponse {
    /// DNS 记录总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// DNS 记录列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dns_records: Vec<DnsRecord>,
}

/// DNS 记录
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DnsRecord {
    /// 站点 ID。 注意：ZoneId 仅做出参使用，在 ModifyDnsRecords 不可作为入参使用，如有传此参数，会忽略。
    #[builder(into)]
    pub zone_id: Option<String>,
    /// DNS 记录 ID。
    #[builder(into)]
    pub record_id: Option<String>,
    /// DNS 记录名。
    #[builder(into)]
    pub name: Option<String>,
    /// DNS 记录类型，取值有： A：将域名指向一个外网 IPv4 地址，如 8.8.8.8； AAAA：将域名指向一个外网 IPv6 地址； MX：用于邮箱服务器。存在多条 MX
    /// 记录时，优先级越低越优先； CNAME：将域名指向另一个域名，再由该域名解析出最终 IP 地址； TXT：对域名进行标识和说明，常用于域名验证和 SPF 记录（反垃圾邮件）；
    /// NS：如果需要将子域名交给其他 DNS 服务商解析，则需要添加 NS 记录。根域名无法添加 NS 记录； CAA：指定可为本站点颁发证书的 CA；
    /// SRV：标识某台服务器使用了某个服务，常见于微软系统的目录管理。
    pub r#type: Option<String>,
    /// DNS 记录解析线路，不指定默认为 Default，表示默认解析线路，代表全部地域生效。 解析线路配置仅适用于当 Type（DNS 记录类型）为 A、AAAA、CNAME 时。
    /// 取值请参考：[解析线路及对应代码枚举](https://cloud.tencent.com/document/product/1552/112542)。
    #[builder(into)]
    pub location: Option<String>,
    /// DNS 记录内容。根据 Type 值填入与之相对应的内容。
    #[builder(into)]
    pub content: Option<String>,
    /// 缓存时间，取值范围 60~86400，数值越小，修改记录各地生效时间越快，单位：秒。
    #[builder(into)]
    pub ttl: Option<i64>,
    /// DNS 记录权重，取值范围 -1~100，为 -1 时表示不分配权重，为 0 时表示不解析。权重配置仅适用于当 Type（DNS 记录类型）为 A、AAAA、CNAME 时。
    #[builder(into)]
    pub weight: Option<i64>,
    /// MX 记录优先级，取值范围 0~50，数值越小越优先。
    #[builder(into)]
    pub priority: Option<i64>,
    /// DNS 记录解析状态，取值有： enable：已生效； disable：已停用。 注意：Status 仅做出参使用，在 ModifyDnsRecords
    /// 不可作为入参使用，如有传此参数，会忽略。
    #[builder(into)]
    pub status: Option<String>,
    /// 创建时间。 注意：CreatedOn 仅做出参使用，在 ModifyDnsRecords 不可作为入参使用，如有传此参数，会忽略。
    #[builder(into)]
    pub created_on: Option<String>,
    /// 修改时间。 注意：ModifiedOn 仅做出参使用，在 ModifyDnsRecords 不可作为入参使用，如有传此参数，会忽略。
    #[builder(into)]
    pub modified_on: Option<String>,
}

/// `ModifyDnsRecordsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/114252>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDnsRecordsRequest {
    /// 站点 ID 。
    #[builder(into)]
    pub zone_id: String,
    /// DNS 记录修改数据列表，一次最多修改100条。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_records: Option<Vec<DnsRecord>>,
}

/// `ModifyDnsRecordsStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/114251>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDnsRecordsStatusRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 待启用的 DNS 记录 ID 列表，上限：200。 注意：同个 DNS 记录 ID 不能同时存在于 RecordsToEnable 和 RecordsToDisable。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub records_to_enable: Option<Vec<String>>,
    /// 待停用的 DNS 记录 ID 列表，上限：200。 注意：同个 DNS 记录 ID 不能同时存在于 RecordsToEnable 和 RecordsToDisable。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub records_to_disable: Option<Vec<String>>,
}
