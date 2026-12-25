//! 解析记录相关接口 — 请求 / 响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56180>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRecordRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录类型，可通过接口DescribeRecordType获得，大写英文，比如：A。示例值：`A`
    #[builder(into)]
    pub record_type: String,
    /// 记录线路，可以通过接口DescribeRecordLineList查看当前域名允许的线路信息，中文，比如：默认。示例值：`默认`
    #[builder(into)]
    pub record_line: String,
    /// 记录值，如 IP : 200.200.200.200， CNAME : cname.dnspod.com.， MX : mail.dnspod.com.。示例值：`200.200.200.200`
    #[builder(into)]
    pub value: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 主机记录，如 www，如果不传，默认为 @。示例值：`admin`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
    /// 线路的 ID，比如：10=1。参数RecordLineId优先级高于RecordLine。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line_id: Option<String>,
    /// MX 优先级，当记录类型是 MX、HTTPS、SVCB 时必填，范围0-65535。示例值：`10`
    #[serde(rename = "MX", skip_serializing_if = "Option::is_none")]
    pub mx: Option<u64>,
    /// TTL，范围1-604800（单位：秒），不同套餐域名最小值不同。示例值：`600`
    #[serde(rename = "TTL", skip_serializing_if = "Option::is_none")]
    pub ttl: Option<u64>,
    /// 权重信息，0到100的整数。0 表示关闭，不传该参数，表示不设置权重信息。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<u64>,
    /// 记录初始状态，取值范围为 ENABLE 和 DISABLE。默认为 ENABLE。示例值：`ENABLE`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<String>,
    /// 备注。示例值：`官网主页`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 开启DNSSEC时，强制添加CNAME/URL记录。示例值：`force`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dnssec_conflict_mode: Option<String>,
    /// 记录分组 Id。可以通过接口 DescribeRecordGroupList 接口 GroupId 字段获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<u64>,
}

/// `CreateRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56180>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRecordResponse {
    /// 记录ID。示例值：`162`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_id: u64,
}

/// `CreateTXTRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112178>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateTXTRecordRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录线路。示例值：`默认`
    #[builder(into)]
    pub record_line: String,
    /// 记录值，如 TXT：v=spf1 a mx ~all。
    #[builder(into)]
    pub value: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 主机记录，如 www，如果不传，默认为 @。示例值：`@`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
    /// 线路的 ID，比如：10=1。参数RecordLineId优先级高于RecordLine。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line_id: Option<String>,
    /// TTL，范围1-604800（单位：秒），不同套餐域名最小值不同。示例值：`600`
    #[serde(rename = "TTL", skip_serializing_if = "Option::is_none")]
    pub ttl: Option<u64>,
    /// 记录初始状态，取值范围为 ENABLE 和 DISABLE。默认为 ENABLE。示例值：`ENABLE`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<String>,
    /// 备注。示例值：`官网主页`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 记录分组 Id。示例值：`3430`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<u64>,
}

/// `CreateTXTRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112178>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateTXTRecordResponse {
    /// 记录ID。示例值：`162`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_id: u64,
}

/// `DeleteRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56176>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRecordRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录 ID。可以通过接口DescribeRecordList查到所有的解析记录列表以及对应的RecordId。示例值：`162`
    pub record_id: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `ModifyRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56157>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录类型，可通过接口DescribeRecordType获得，大写英文，比如：A。示例值：`A`
    #[builder(into)]
    pub record_type: String,
    /// 记录线路，可以通过接口DescribeRecordLineList查看当前域名允许的线路信息。比如：默认。示例值：`默认`
    #[builder(into)]
    pub record_line: String,
    /// 记录值，如 IP : 200.200.200.200， CNAME : cname.dnspod.com.， MX : mail.dnspod.com.。示例值：`200.200.200.200`
    #[builder(into)]
    pub value: String,
    /// 记录 ID。可以通过接口DescribeRecordList查到所有的解析记录列表以及对应的RecordId。示例值：`162`
    pub record_id: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 主机记录，如 www，如果不传，默认为 @。示例值：`admin`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
    /// 线路的 ID，比如：10=1。参数RecordLineId优先级高于RecordLine。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line_id: Option<String>,
    /// MX 优先级，当记录类型是 MX、HTTPS、SVCB 时必填，范围0-65535。示例值：`10`
    #[serde(rename = "MX", skip_serializing_if = "Option::is_none")]
    pub mx: Option<u64>,
    /// TTL，范围1-604800（单位：秒），不同等级域名最小值不同。示例值：`600`
    #[serde(rename = "TTL", skip_serializing_if = "Option::is_none")]
    pub ttl: Option<u64>,
    /// 权重信息，0到100的整数。0 表示关闭，不传该参数，表示不设置权重信息。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<u64>,
    /// 记录初始状态，取值范围为 ENABLE 和 DISABLE。默认为 ENABLE。示例值：`ENABLE`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<String>,
    /// 记录的备注信息。传空删除备注。示例值：`这是备注`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 开启DNSSEC时，强制将其它记录修改为CNAME/URL记录。示例值：`force`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dnssec_conflict_mode: Option<String>,
}

/// `ModifyRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56157>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRecordResponse {
    /// 记录ID。示例值：`162`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_id: u64,
}

/// `ModifyTXTRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112177>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyTXTRecordRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录线路，通过 API 记录线路获得，中文，比如：默认。示例值：`默认`
    #[builder(into)]
    pub record_line: String,
    /// 记录值。示例值：`200.200.200.200`
    #[builder(into)]
    pub value: String,
    /// 记录 ID。示例值：`162`
    pub record_id: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`1923`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 主机记录，如 www，如果不传，默认为 @。示例值：`m`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
    /// 线路的 ID，比如：10=1。参数RecordLineId优先级高于RecordLine。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line_id: Option<String>,
    /// TTL，范围1-604800，不同等级域名最小值不同。单位：秒。示例值：`600`
    #[serde(rename = "TTL", skip_serializing_if = "Option::is_none")]
    pub ttl: Option<u64>,
    /// 记录初始状态，取值范围为 ENABLE 和 DISABLE。默认为 ENABLE。示例值：`ENABLE`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<String>,
    /// 记录的备注信息。传空删除备注。示例值：`这是备注`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}

/// `ModifyTXTRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112177>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyTXTRecordResponse {
    /// 记录ID。示例值：`162`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_id: u64,
}

/// `DescribeRecordListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56166>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordListRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 获取某种类型的解析记录，如 A，CNAME，NS，AAAA，显性URL，隐性URL，CAA，SPF等。示例值：`A`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_type: Option<String>,
    /// 获取某条线路名称的解析记录。示例值：`默认`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line: Option<String>,
    /// 获取某个线路Id对应的解析记录，如果传RecordLineId，系统会忽略RecordLine参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line_id: Option<String>,
    /// 获取某个分组下的解析记录时，传这个分组Id。示例值：`23`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<u64>,
    /// 通过关键字搜索解析记录，当前支持搜索主机头和记录值。示例值：`book`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keyword: Option<String>,
    /// 排序字段，支持 name,line,type,value,weight,mx,ttl,updated_on 几个字段。示例值：`type`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_field: Option<String>,
    /// 排序方式，正序：ASC，逆序：DESC。默认值为ASC。示例值：`asc`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_type: Option<String>,
    /// 偏移量，默认值为0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 限制数量，当前Limit最大支持3000。默认值为100。示例值：`100`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 查询不到数据时是否报错。枚举值：yes：报错；no：不报错，返回空列表。默认值：yes。示例值：`yes`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub error_on_empty: Option<String>,
    /// 解析记录的主机头，如果传了此参数，则只会返回此主机头对应的解析记录。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
}

/// `DescribeRecordListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56166>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordListResponse {
    /// 记录的数量统计信息
    pub record_count_info: Option<RecordCountInfo>,
    /// 获取的记录列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_list: Vec<RecordListItem>,
}

/// `DescribeRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56168>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录 ID。可以通过接口DescribeRecordList查到所有的解析记录列表以及对应的RecordId。示例值：`162`
    pub record_id: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56168>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordResponse {
    /// 记录信息
    pub record_info: Option<RecordInfo>,
}

/// `DescribeRecordExistExceptDefaultNSRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86548>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordExistExceptDefaultNSRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`1923`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeRecordExistExceptDefaultNSResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86548>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordExistExceptDefaultNSResponse {
    /// true 是 false 否。示例值：`true`
    pub exist: Option<bool>,
}

/// `DescribeRecordFilterListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/95521>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordFilterListRequest {
    /// 要获取的解析记录所属的域名。示例值：`shenjianing.com`
    #[builder(into)]
    pub domain: String,
    /// 要获取的解析记录所属的域名 Id，如果传了 DomainId，系统将会忽略 Domain 参数。示例值：`81345824`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 根据解析记录的主机头获取解析记录。默认模糊匹配。示例值：`www`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
    /// 获取某些类型的解析记录。示例值：`["A"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_type: Option<Vec<String>>,
    /// 获取某些线路ID的解析记录。示例值：`["0"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line: Option<Vec<String>>,
    /// 获取某些分组下的解析记录时，传这个分组 Id。示例值：`[23]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_id: Option<Vec<u64>>,
    /// 通过关键字搜索解析记录，当前支持搜索主机头和记录值。示例值：`book`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keyword: Option<String>,
    /// 排序字段，支持 NAME，LINE，TYPE，VALUE，WEIGHT，MX，TTL，UPDATED_ON。示例值：`NAME`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_field: Option<String>,
    /// 排序方式，升序：ASC，降序：DESC。默认值为ASC。示例值：`ASC`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_type: Option<String>,
    /// 偏移量，默认值为0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 限制数量，当前Limit最大支持3000。默认值为100。示例值：`100`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 根据解析记录的值获取解析记录。示例值：`1.1.1.1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_value: Option<String>,
    /// 根据解析记录的状态获取解析记录。可取值为 ENABLE，DISABLE。示例值：`["ENABLE"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_status: Option<Vec<String>>,
    /// 要获取解析记录权重查询区间起点。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight_begin: Option<u64>,
    /// 要获取解析记录权重查询区间终点。示例值：`100`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight_end: Option<u64>,
    /// 要获取解析记录 MX 优先级查询区间起点。示例值：`1`
    #[serde(rename = "MXBegin", skip_serializing_if = "Option::is_none")]
    pub mx_begin: Option<u64>,
    /// 要获取解析记录 MX 优先级查询区间终点。示例值：`10`
    #[serde(rename = "MXEnd", skip_serializing_if = "Option::is_none")]
    pub mx_end: Option<u64>,
    /// 要获取解析记录 TTL 查询区间起点。示例值：`60`
    #[serde(rename = "TTLBegin", skip_serializing_if = "Option::is_none")]
    pub ttl_begin: Option<u64>,
    /// 要获取解析记录 TTL 查询区间终点。示例值：`600`
    #[serde(rename = "TTLEnd", skip_serializing_if = "Option::is_none")]
    pub ttl_end: Option<u64>,
    /// 要获取解析记录更新时间查询区间起点。示例值：`2023-01-16 00:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub updated_at_begin: Option<String>,
    /// 要获取解析记录更新时间查询区间终点。示例值：`2023-01-17 00:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub updated_at_end: Option<String>,
    /// 根据解析记录的备注获取解析记录。示例值：`解析记录备注`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 是否根据 Subdomain 参数进行精确查找。示例值：`false`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_exact_sub_domain: Option<bool>,
    /// 项目ID。示例值：`-1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<i64>,
}

/// `DescribeRecordFilterListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/95521>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordFilterListResponse {
    /// 记录的数量统计信息
    pub record_count_info: Option<RecordCountInfo>,
    /// 获取的记录列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_list: Vec<RecordListItem>,
}

/// `DescribeRecordTypeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56165>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordTypeRequest {
    /// 域名等级。旧套餐：D_FREE、D_PLUS、D_EXTRA、D_EXPERT、D_ULTRA。新套餐：DP_FREE、DP_PLUS、DP_EXPERT、DP_ULTRA。
    #[builder(into)]
    pub domain_grade: String,
}

/// `DescribeRecordTypeResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56165>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordTypeResponse {
    /// 记录类型列表。示例值：`["A","CNAME","MX"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub type_list: Vec<String>,
}

/// `ModifyDynamicDNSRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56158>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDynamicDNSRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录ID。可以通过接口DescribeRecordList查到所有的解析记录列表以及对应的RecordId。示例值：`16411867`
    pub record_id: u64,
    /// 记录线路，中文，比如：默认。示例值：`联通`
    #[builder(into)]
    pub record_line: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`12620688`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 主机记录，如 www，如果不传，默认为 @。示例值：`admin`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
    /// 线路的 ID，英文字符串，比如：10=1。参数RecordLineId优先级高于RecordLine。示例值：`10=1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_line_id: Option<String>,
    /// IP 地址，支持 IPv4、IPv6，例如 119.29.29.29 或者 2402:4e00::。示例值：`119.29.29.29`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<String>,
    /// TTL值，如果不传，默认为域名的TTL值。示例值：`600`
    #[serde(rename = "TTL", skip_serializing_if = "Option::is_none")]
    pub ttl: Option<u64>,
}

/// `ModifyDynamicDNSResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56158>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyDynamicDNSResponse {
    /// 记录ID。示例值：`16411867`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_id: u64,
}

/// `ModifyRecordFieldsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83364>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordFieldsRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录 ID。示例值：`162`
    pub record_id: u64,
    /// 要修改的记录属性和值，支持：sub_domain，record_line，record_line_id，record_type，value，ttl，status，mx，weight，remark。
    #[builder(into)]
    pub field_list: Vec<KeyValue>,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`1923`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `ModifyRecordFieldsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/83364>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRecordFieldsResponse {
    /// 记录ID。示例值：`162`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_id: u64,
}

/// `ModifyRecordRemarkRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56155>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordRemarkRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录 ID。可以通过接口DescribeRecordList查到所有的解析记录列表以及对应的RecordId。示例值：`162`
    pub record_id: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 解析记录备注，删除备注请提交空内容。示例值：`这是解析记录的备注`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}

/// `ModifyRecordStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56154>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordStatusRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录 ID。可以通过接口DescribeRecordList查到所有的解析记录列表以及对应的RecordId。示例值：`162`
    pub record_id: u64,
    /// 记录的状态。取值范围为 ENABLE 和 DISABLE。示例值：`ENABLE`
    #[builder(into)]
    pub status: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `ModifyRecordStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56154>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRecordStatusResponse {
    /// 记录ID。示例值：`161`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_id: u64,
}
