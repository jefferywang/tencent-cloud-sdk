//! 域名相关接口 — 请求 / 响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56184>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDomainRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名分组ID。可以通过接口DescribeDomainGroupList查看当前域名分组信息。示例值：`2`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<u64>,
    /// 是否星标域名，"yes"、"no" 分别代表是和否。示例值：`no`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_mark: Option<String>,
    /// 添加子域名时，是否迁移相关父域名的解析记录。不传默认为 true。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_sub_domain: Option<bool>,
    /// 域名绑定的标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<TagItem>>,
}

/// `CreateDomainResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56184>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDomainResponse {
    /// 域名信息
    pub domain_info: Option<DomainCreateInfo>,
}

/// `CreateSubdomainValidateTXTValueRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/113012>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSubdomainValidateTXTValueRequest {
    /// 要添加的子域名 Zone 域。示例值：`sub.dnspod.cn`
    #[builder(into)]
    pub domain_zone: String,
}

/// `CreateSubdomainValidateTXTValueResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/113012>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSubdomainValidateTXTValueResponse {
    /// 需要添加 TXT 记录的主域名。示例值：`dnspod.cn`
    pub domain: Option<String>,
    /// 需要添加记录类型。示例值：`TXT`
    pub record_type: Option<String>,
    /// 需要添加 TXT 记录的记录值。示例值：`3D015C717021A7A639D53673DB781317`
    pub value: Option<String>,
    /// 需要添加 TXT 记录的上级域名(可选，主域名和上级域名任选一个添加即可)。示例值：`sub`
    pub parent_domain: Option<String>,
    /// 需要添加 TXT 记录的主机记录。示例值：`_dnspodcheck`
    pub sub_domain: Option<String>,
    /// TXT 记录到期时间。参数格式：Y-m-d H:i。示例值：`2026-07-28 11:35`
    pub expire_time: Option<String>,
}

/// `DescribeSubdomainValidateStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/113011>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSubdomainValidateStatusRequest {
    /// 要查看 TXT 记录校验状态的子域名 Zone 域。示例值：`sub.dnspod.cn`
    #[builder(into)]
    pub domain_zone: String,
}

/// `DeleteDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56178>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDomainRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DeleteShareDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56175>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteShareDomainRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名共享的账号。示例值：`qcloud_uin_100000014227@qcloud.com`
    #[builder(into)]
    pub account: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainLogListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56171>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainLogListRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 记录开始的偏移，第一条记录为 0，依次类推，默认为0。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 共要获取的日志条数，比如获取20条，则为20，默认为500条，单次最多获取500条。示例值：`100`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
}

/// `DescribeDomainLogListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56171>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainLogListResponse {
    /// 域名日志信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub log_list: Vec<String>,
    /// 分页大小。示例值：`100`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub page_size: u64,
    /// 日志总条数。示例值：`1`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeDomainPreviewRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86553>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainPreviewRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainPreviewResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86553>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainPreviewResponse {
    /// 域名概览信息
    pub domain: Option<PreviewDetail>,
}

/// `DescribeDomainPurviewRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56170>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainPurviewRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainPurviewResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56170>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainPurviewResponse {
    /// 域名权限列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub purview_list: Vec<PurviewInfo>,
}

/// `DescribeDomainShareInfoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56169>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainShareInfoRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainShareInfoResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56169>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainShareInfoResponse {
    /// 域名共享信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub share_list: Vec<DomainShareInfo>,
    /// 域名拥有者账号。示例值：`qcloud_uin_100000014226@qcloud.com`
    pub owner: Option<String>,
}

/// `DescribeDomainShareUserListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/110866>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainShareUserListRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`61`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainShareUserListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/110866>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainShareUserListResponse {
    /// 域名共享列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domain_share_list: Vec<DomainShareUserInfo>,
}

/// `DescribeDomainWhoisRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86552>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainWhoisRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
}

/// `DescribeDomainWhoisResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86552>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainWhoisResponse {
    /// 域名Whois信息
    pub info: Option<WhoisInfo>,
}

/// `ModifyDomainLockRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56163>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDomainLockRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名要锁定的天数，最多可锁定的天数可以通过DescribeDomainPurview接口获取。示例值：`30`
    pub lock_days: u64,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `ModifyDomainLockResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56163>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyDomainLockResponse {
    /// 域名锁定信息
    pub lock_info: Option<LockInfo>,
}

/// `ModifyDomainOwnerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56162>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDomainOwnerRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名需要转入的账号Uin。示例值：`100000000328`
    #[builder(into)]
    pub account: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `ModifyDomainRemarkRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56161>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDomainRemarkRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 域名备注，删除备注请提交空内容。示例值：`这是XXX专用域名`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}

/// `ModifyDomainStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56160>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDomainStatusRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名状态，"enable"、"disable" 分别代表启用和暂停。示例值：`enable`
    #[builder(into)]
    pub status: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `ModifyDomainUnlockRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56159>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDomainUnlockRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名解锁码，锁定的时候会返回。
    #[builder(into)]
    pub lock_code: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `ModifySubdomainStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/61272>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySubdomainStatusRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 记录类型。允许的值为A、CNAME、MX、TXT、NS、AAAA、SPF、SRV、CAA、URL、URL1。若要传多个，用英文逗号分隔。示例值：`A,TXT,CNAME`
    #[builder(into)]
    pub record_type: String,
    /// 记录状态。允许的值为disable。示例值：`disable`
    #[builder(into)]
    pub status: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`1923`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 主机记录，如 www，如果不传，默认为 @。示例值：`www`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
}

/// `DescribeDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56173>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56173>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainResponse {
    /// 域名信息
    pub domain_info: Option<DomainInfo>,
}

/// `DescribeDomainFilterListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/93276>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainFilterListRequest {
    /// 根据域名分组类型获取域名。可取值为 ALL，MINE，SHARE，RECENT。示例值：`ALL`
    #[builder(into)]
    pub r#type: String,
    /// 记录开始的偏移, 第一条记录为 0, 依次类推。默认值为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 要获取的域名数量。默认值为 5000。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 根据域名分组 id 获取域名。示例值：`[1]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_id: Option<Vec<u64>>,
    /// 根据关键字获取域名。示例值：`qq`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keyword: Option<String>,
    /// 排序字段。可取值为 NAME，STATUS，RECORDS，GRADE，UPDATED_ON。示例值：`NAME`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_field: Option<String>,
    /// 排序类型，升序：ASC，降序：DESC。示例值：`ASC`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_type: Option<String>,
    /// 根据域名状态获取域名。可取值为 ENABLE，LOCK，PAUSE，SPAM。示例值：`["ENABLE"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<Vec<String>>,
    /// 根据套餐获取域名。示例值：`["DP_FREE"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub package: Option<Vec<String>>,
    /// 根据备注信息获取域名。示例值：`备注`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 要获取域名的更新时间起始时间点。示例值：`2021-05-01 03:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub updated_at_begin: Option<String>,
    /// 要获取域名的更新时间终止时间点。示例值：`2021-05-10 20:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub updated_at_end: Option<String>,
    /// 要获取域名的记录数查询区间起点。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_count_begin: Option<u64>,
    /// 要获取域名的记录数查询区间终点。示例值：`100`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_count_end: Option<u64>,
    /// 项目ID。示例值：`-1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<i64>,
    /// 标签过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<TagItemFilter>>,
}

/// `DescribeDomainFilterListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/93276>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainFilterListResponse {
    /// 列表页统计信息
    pub domain_count_info: Option<DomainCountInfo>,
    /// 域名列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domain_list: Vec<DomainListItem>,
}

/// `DescribeDomainListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56172>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainListRequest {
    /// 域名分组类型，默认为ALL。可取值为ALL，MINE，SHARE，ISMARK，PAUSE，VIP，RECENT，SHARE_OUT，FREE。示例值：`ALL`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 记录开始的偏移, 第一条记录为 0, 依次类推。默认值为0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 要获取的域名数量, 比如获取20个, 则为20。默认值为3000。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 分组ID, 获取指定分组的域名。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<u64>,
    /// 根据关键字搜索域名。示例值：`qq`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keyword: Option<String>,
    /// 标签过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<TagItemFilter>>,
}

/// `DescribeDomainListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56172>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainListResponse {
    /// 列表页统计信息
    pub domain_count_info: Option<DomainCountInfo>,
    /// 域名列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domain_list: Vec<DomainListItem>,
}

/// `DescribeDomainLogFilterFileRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/133101>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainLogFilterFileRequest {
    /// 要获取操作日志的域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 要获取操作日志的域名 Id，如果传了 DomainId，系统将会忽略 Domain 参数。示例值：`81345824`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 通过关键字搜索，支持搜索字段：账户 UIN、操作 IP、操作内容。示例值：`keyword`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keyword: Option<String>,
    /// 操作时间范围起始时间(仅支持近6个月的日志查询)。示例值：`2023-01-01 00:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub operate_begin: Option<String>,
    /// 操作时间范围截止时间(仅支持近6个月的日志查询)。示例值：`2023-02-01 00:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub operate_end: Option<String>,
    /// 操作账号 UIN 精确匹配。示例值：`123123123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operate_uin: Option<u64>,
    /// 操作 IP 精确匹配。示例值：`127.0.0.1`
    #[serde(rename = "OperateClientIP", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub operate_client_ip: Option<String>,
    /// 操作内容 模糊匹配。示例值：`操作内容`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub operate_content: Option<String>,
}

/// `DescribeDomainLogFilterFileResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/133101>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainLogFilterFileResponse {
    /// 文件下载地址。
    #[serde(rename = "DownloadURL")]
    pub download_url: Option<String>,
}
