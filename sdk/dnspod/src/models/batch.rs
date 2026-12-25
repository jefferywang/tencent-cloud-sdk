//! 批量操作相关接口 — 请求 / 响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateDomainsAnalyticsFileRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/117025>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDomainsAnalyticsFileRequest {
    /// 需要查询解析量的域名数组。示例值：`["dnspod.cn","dnspod.com"]`
    #[builder(into)]
    pub domains: Vec<String>,
    /// 查询解析量的时间区间起点。如：2023-01-01。示例值：`2023-01-01`
    #[builder(into)]
    pub start_date: String,
    /// 查询解析量的统计维度。默认为 DATE。DATE：按天统计；HOUR：按小时统计。示例值：`DATE`
    #[serde(rename = "DNSFormat", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_format: Option<String>,
    /// 查询解析量的时间区间终点。如：2023-01-01。默认为当天。示例值：`2023-01-02`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_date: Option<String>,
}

/// `CreateDomainsAnalyticsFileResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/117025>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDomainsAnalyticsFileResponse {
    /// 当前批量任务 id。示例值：`1`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
}

/// `CreateSubDomainsAnalyticsFileRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/117024>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSubDomainsAnalyticsFileRequest {
    /// 需要查询解析量的域名数组。
    #[builder(into)]
    pub domains: Vec<SubDomainsAnalyticsParamsItem>,
    /// 查询解析量的时间区间起点。如：2023-01-01。示例值：`2023-01-01`
    #[builder(into)]
    pub start_date: String,
    /// 查询解析量子域名类型。1：子域名 2：无解析量子域名。示例值：`1`
    pub sub_domain_type: u64,
    /// 查询解析量的统计维度。默认为 DATE。DATE：按天统计；HOUR：按小时统计。示例值：`DATE`
    #[serde(rename = "DNSFormat", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_format: Option<String>,
    /// 查询解析量的时间区间终点。如：2023-01-01。默认为当天。示例值：`2023-01-02`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_date: Option<String>,
}

/// `CreateSubDomainsAnalyticsFileResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/117024>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSubDomainsAnalyticsFileResponse {
    /// 当前批量任务 id。示例值：`1`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
}

/// `CreateDomainBatchRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56182>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDomainBatchRequest {
    /// 域名数组。示例值：`["dnspod1.cn","dnspod2.cn"]`
    #[builder(into)]
    pub domain_list: Vec<String>,
    /// 每个域名添加 @ 和 www 的 A 记录值，记录值为IP，如果不传此参数或者传空，将只添加域名，不添加记录。示例值：`11.22.33.44`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_value: Option<String>,
}

/// `CreateDomainBatchResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56182>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDomainBatchResponse {
    /// 批量添加域名信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_list: Vec<CreateDomainBatchDetail>,
    /// 批量任务的ID。示例值：`10`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
}

/// `CreateRecordBatchRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56179>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRecordBatchRequest {
    /// 域名ID，多个域名ID用英文逗号进行分割。示例值：`["49","53"]`
    #[builder(into)]
    pub domain_id_list: Vec<String>,
    /// 记录数组
    #[builder(into)]
    pub record_list: Vec<AddRecordBatch>,
}

/// `CreateRecordBatchResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56179>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRecordBatchResponse {
    /// 批量添加域名信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_list: Vec<CreateRecordBatchDetail>,
    /// 批量任务的ID。示例值：`101`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
}

/// `DeleteDomainBatchRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86549>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDomainBatchRequest {
    /// 域名数组。示例值：`["domain.com"]`
    #[builder(into)]
    pub domain_list: Vec<String>,
}

/// `DeleteDomainBatchResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86549>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteDomainBatchResponse {
    /// 任务 ID。示例值：`213`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
    /// 任务详情数组
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_list: Vec<DeleteDomainBatchDetail>,
}

/// `ModifyDomainCNAMESpeedupStatusBatchRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/124704>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDomainCNAMESpeedupStatusBatchRequest {
    /// 域名列表。示例值：`["dnspod.com", "dnspod.cn"]`
    #[builder(into)]
    pub domain_list: Vec<String>,
    /// 状态。ENABLE-开启；DISABLE-关闭。示例值：`ENABLE`
    #[builder(into)]
    pub status: String,
}

/// `ModifyDomainCNAMESpeedupStatusBatchResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/124704>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyDomainCNAMESpeedupStatusBatchResponse {
    /// 任务 ID。示例值：`1817413`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
}

/// `ModifyDomainRecursiveStatusBatchRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/124703>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDomainRecursiveStatusBatchRequest {
    /// 域名列表。示例值：`["dnspod.com", "dnspod.cn"]`
    #[builder(into)]
    pub domain_list: Vec<String>,
    /// ENABLE-开启；DISABLE-关闭。示例值：`ENABLE`
    #[builder(into)]
    pub status: String,
}

/// `ModifyDomainRecursiveStatusBatchResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/124703>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyDomainRecursiveStatusBatchResponse {
    /// 任务 ID。示例值：`1817425`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
}

/// `DeleteRecordBatchRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/94422>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRecordBatchRequest {
    /// 解析记录 ID 数组。示例值：`[111, 101]`
    #[builder(into)]
    pub record_id_list: Vec<u64>,
}

/// `DeleteRecordBatchResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/94422>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteRecordBatchResponse {
    /// 批量任务 ID。示例值：`1212`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
    /// 任务详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_list: Vec<DeleteRecordBatchDetail>,
}

/// `DescribeBatchTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56174>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBatchTaskRequest {
    /// 任务ID。操作批量接口时会返回JobId。示例值：`21`
    pub job_id: u64,
}

/// `DescribeBatchTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56174>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBatchTaskResponse {
    /// 批量任务详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_list: Vec<DescribeBatchTaskDetail>,
    /// 总任务条数。示例值：`2`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 成功条数。示例值：`2`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub success_count: u64,
    /// 失败条数。示例值：`0`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub fail_count: u64,
    /// 批量任务类型。示例值：`record_modify`
    pub job_type: Option<String>,
    /// 任务创建时间。示例值：`2021-04-02 15:57:14`
    pub created_at: Option<String>,
}

/// `ModifyRecordBatchRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56156>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordBatchRequest {
    /// 记录ID数组。单次最多修改5000条记录。示例值：`[15736895]`
    #[builder(into)]
    pub record_id_list: Vec<u64>,
    /// 要修改的字段，可选值为 ["sub_domain"、"record_type"、"area"、"value"、"mx"、"ttl"、"status"] 中的某一个。示例值：`record_type`
    #[builder(into)]
    pub change: String,
    /// 修改为，具体依赖 change 字段，必填参数。示例值：`MX`
    #[builder(into)]
    pub change_to: String,
    /// 要修改到的记录值，仅当 change 字段为 "record_type" 时为必填参数。示例值：`mail.dnspod.cn`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<String>,
    /// MX 优先级，当记录类型是 MX、HTTPS、SVCB 时必填，范围0-65535。官方类型为 String。示例值：`5`
    #[serde(rename = "MX", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mx: Option<String>,
}

/// `ModifyRecordBatchResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56156>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRecordBatchResponse {
    /// 批量任务ID。示例值：`1808535`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
    /// 见ModifyRecordBatchDetail
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_list: Vec<ModifyRecordBatchDetail>,
}

/// `DescribeDomainAndRecordListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/118478>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainAndRecordListRequest {
    /// 搜索所有域名。AllDomain、GroupIdList、DomainList、DomainIdList 参数传任一个即可。优先级为：AllDomain > GroupIdList > DomainList > DomainIdList。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub all_domain: Option<String>,
    /// 要搜索的域名列表。示例值：`["dnspod.cn","dnspod.com"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain_list: Option<Vec<String>>,
    /// 要搜索的域名 ID 列表。示例值：`[72203,72204]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain_id_list: Option<Vec<u64>>,
    /// 要搜索的域名分组 ID 列表。示例值：`[9,10]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_id_list: Option<Vec<u64>>,
    /// 记录类型筛选。示例值：`A`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub record_type: Option<String>,
    /// 子域名筛选。示例值：`create-with-remark`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_keyword: Option<String>,
    /// 记录值筛选。示例值：`127.0.0.1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value_keyword: Option<String>,
    /// 线路筛选。示例值：`默认`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
    /// 备注筛选。示例值：`备注`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 记录状态筛选 1：正常 0：暂停。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enabled: Option<String>,
}

/// `DescribeDomainAndRecordListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/118478>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainAndRecordListResponse {
    /// 域名列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_list: Vec<BatchSearchDomainInfo>,
}

/// `DescribeFileInfoByJobIdRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/117023>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFileInfoByJobIdRequest {
    /// 任务ID。示例值：`1808638`
    pub job_id: u64,
}

/// `DescribeFileInfoByJobIdResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/117023>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFileInfoByJobIdResponse {
    /// 生成文件相关信息
    pub file_info: Option<FileInfo>,
}

/// `ModifyRecordBatchV3Request` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/130371>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRecordBatchV3Request {
    /// 需要修改的记录列表
    #[builder(into)]
    pub modify_record_list: Vec<ModifyRecordItem>,
}

/// `ModifyRecordBatchV3Response` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/130371>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRecordBatchV3Response {
    /// 批量任务ID。示例值：`123`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub job_id: u64,
}
