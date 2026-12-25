//! 线路相关接口 — 请求 / 响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeRecordLineCategoryListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/104320>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordLineCategoryListRequest {
    /// 要查询线路列表的域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 要查询线路列表的域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`97213027`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeRecordLineCategoryListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/104320>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordLineCategoryListResponse {
    /// 按分类返回的线路列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub line_list: Vec<LineItem>,
}

/// `CreateDomainCustomLineRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/101085>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDomainCustomLineRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 自定义线路名称。示例值：`testline8`
    #[builder(into)]
    pub name: String,
    /// 自定义线路IP段，用-分割。示例值：`6.6.6.1-6.6.6.3`
    #[builder(into)]
    pub area: String,
    /// 域名ID，如果传了DomainId，系统将会忽略Domain参数，优先使用DomainId。示例值：`1009`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `CreateLineGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112219>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateLineGroupRequest {
    /// 自定义线路分组的名称。示例值：`testgroup99`
    #[builder(into)]
    pub name: String,
    /// 自定义线路分组包含的线路列表，包含多个线路时用英文逗号分隔。例如，铁通,奇虎。示例值：`电信,移动`
    #[builder(into)]
    pub lines: String,
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名ID，如果传了DomainId，系统将会忽略Domain参数，优先使用DomainId。示例值：`1009`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `CreateLineGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112219>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateLineGroupResponse {
    /// 自定义线路分组详情
    pub data: Option<LineGroupDetail>,
}

/// `CreateLineGroupCopyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112218>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateLineGroupCopyRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 要复制的域名ID。要从多个域名复制线路分组时，用英文逗号分隔，例如1002,1005。示例值：`1002`
    #[builder(into)]
    pub domain_ids: String,
    /// 域名ID，如果传了DomainId，系统将会忽略Domain参数，优先使用DomainId。示例值：`1009`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DeleteDomainCustomLineRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/101084>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDomainCustomLineRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 自定义线路名称。示例值：`testline8`
    #[builder(into)]
    pub name: String,
    /// 域名ID，如果传了DomainId，系统将会忽略Domain参数，优先使用DomainId。示例值：`1009`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DeleteLineGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112217>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteLineGroupRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 自定义线路分组ID。示例值：`10`
    pub line_group_id: u64,
    /// 域名ID，如果传了DomainId，系统将会忽略Domain参数，优先使用DomainId。示例值：`1009`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainCustomLineListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/101083>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainCustomLineListRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainCustomLineListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/101083>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainCustomLineListResponse {
    /// 自定义线路列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub line_list: Vec<CustomLineInfo>,
    /// 可添加的自定义线路条数。示例值：`4395`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub available_count: u64,
}

/// `DescribeLineGroupListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112216>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLineGroupListRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 偏移量，默认值为0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 限制数量，传0或不传会返回所有。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u64>,
    /// 按自定义线路分组名称排序的方向。升序传asc，降序传desc。示例值：`desc`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_type: Option<String>,
    /// 域名ID，如果传了DomainId，系统将会忽略Domain参数，优先使用DomainId。示例值：`1009`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeLineGroupListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112216>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLineGroupListResponse {
    /// 自定义线路分组列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub line_groups: Vec<LineGroupItem>,
    /// 自定义线路分组数量信息
    pub info: Option<LineGroupSum>,
}

/// `DescribeRecordLineListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56167>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRecordLineListRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 域名套餐等级。旧套餐：D_FREE、D_PLUS、D_EXTRA、D_EXPERT、D_ULTRA、DP_EXTRA。新套餐：DP_FREE、DP_PLUS、DP_EXPERT、DP_ULTRA。示例值：`DP_PLUS`
    #[builder(into)]
    pub domain_grade: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`1923`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeRecordLineListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56167>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRecordLineListResponse {
    /// 线路列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub line_list: Vec<LineInfo>,
    /// 线路分组列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub line_group_list: Vec<LineGroupInfo>,
}

/// `ModifyDomainCustomLineRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/101082>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDomainCustomLineRequest {
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 修改后的自定义线路名称，如果不修改名称，需要和PreName保持一致。示例值：`testline8`
    #[builder(into)]
    pub name: String,
    /// 自定义线路IP段，用-分割。示例值：`6.6.6.1-6.6.6.3`
    #[builder(into)]
    pub area: String,
    /// 修改前的自定义线路名称。示例值：`testline8`
    #[builder(into)]
    pub pre_name: String,
    /// 域名ID，如果传了DomainId，系统将会忽略Domain参数，优先使用DomainId。示例值：`1009`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `ModifyLineGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/112215>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyLineGroupRequest {
    /// 自定义线路分组的名称。示例值：`testgroup99`
    #[builder(into)]
    pub name: String,
    /// 自定义线路分组包含的线路列表，包含多个线路时用英文逗号分隔。例如，铁通,奇虎。示例值：`电信,移动`
    #[builder(into)]
    pub lines: String,
    /// 域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 自定义线路分组ID。示例值：`10`
    pub line_group_id: u64,
    /// 域名ID，如果传了DomainId，系统将会忽略Domain参数，优先使用DomainId。示例值：`1009`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}
