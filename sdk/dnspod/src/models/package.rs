//! 套餐及增值服务相关接口 — 请求 / 响应。

use bon::Builder;
use serde::{Deserialize, Serialize};
use tencent_cloud_common::GetClientToken;

#[allow(unused_imports)]
use super::common::*;

/// `CreateAndPayDealRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/129754>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAndPayDealRequest {
    /// 询价类型，1 新购，2 续费，3 套餐升级（增值服务暂时只支持新购）。示例值：`2`
    pub deal_type: u64,
    /// 商品类型，1 域名套餐 2 增值服务。示例值：`1`
    pub goods_type: u64,
    /// 套餐类型 或 增值服务类型。枚举值：DP_PLUS、DP_EXPERT、DP_ULTRA、LB、URL、DMONITOR_TASKS、DMONITOR_IP、CUSTOMLINE。升级场景，需传入当前域名绑定的套餐类型。示例值：`DP_ULTRA`
    #[builder(into)]
    pub goods_child_type: String,
    /// 增值服务购买数量，如果是域名套餐固定为1。示例值：`1`
    pub goods_num: u64,
    /// 是否开启自动续费，1 开启，2 不开启（增值服务暂不支持自动续费），默认值为 2 不开启。示例值：`1`
    pub auto_renew: u64,
    /// 需要绑定套餐的域名，如 dnspod.cn，如果是续费或升级，domain 参数必须要传，新购可不传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain: Option<String>,
    /// 套餐时长。套餐以月为单位（按月只能是 3、6 还有 12 的倍数），最大120。升级套餐时不需要传。增值服务的时长单位为年。示例值：`12`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_span: Option<u64>,
    /// 套餐类型，需要升级到的套餐类型，只有升级时需要。示例值：`DP_ULTRA`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub new_package_type: Option<String>,
    /// 可重入ID，避免接口重试场景生成额外订单和实例。入参限制：长度不超过70个字符。示例值：`4395743543re`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
}

/// `CreateAndPayDealResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/129754>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAndPayDealResponse {
    /// 大订单号，一个大订单号下可以有多个子订单，说明是同一次下单。示例值：`20260112880021950185241`
    pub big_deal_id: Option<String>,
    /// 子订单列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deal_list: Vec<Deals>,
}

/// `CreateDealRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/75921>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDealRequest {
    /// 询价类型，1 新购，2 续费，3 套餐升级（增值服务暂时只支持新购）。示例值：`1`
    pub deal_type: u64,
    /// 商品类型，1 域名套餐 2 增值服务。示例值：`1`
    pub goods_type: u64,
    /// 套餐类型 或 增值服务类型。示例值：`DP_PLUS`
    #[builder(into)]
    pub goods_child_type: String,
    /// 增值服务购买数量，如果是域名套餐固定为1。示例值：`1`
    pub goods_num: u64,
    /// 是否开启自动续费，1 开启，2 不开启（增值服务暂不支持自动续费），默认值为 2 不开启。示例值：`1`
    pub auto_renew: u64,
    /// 需要绑定套餐的域名，如 dnspod.cn，如果是续费或升级，domain 参数必须要传，新购可不传。示例值：`dnspod.cn`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain: Option<String>,
    /// 套餐时长。套餐以月为单位（按月只能是 3、6 还有 12 的倍数），最大120。升级套餐时不需要传。增值服务的时长单位为年。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_span: Option<u64>,
    /// 套餐类型，需要升级到的套餐类型，只有升级时需要。示例值：`DP_EXTRA`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub new_package_type: Option<String>,
}

/// `CreateDealResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/75921>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDealResponse {
    /// 大订单号，一个大订单号下可以有多个子订单，说明是同一次下单。示例值：`20170101122341`
    pub big_deal_id: Option<String>,
    /// 子订单列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deal_list: Vec<Deals>,
}

/// `DescribeDomainVipListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/119491>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainVipListRequest {
    /// 偏移量，默认值为0。示例值：`0`
    pub offset: u64,
    /// 限制数量，默认值为20。示例值：`20`
    pub limit: u64,
    /// 通过关键字搜索域名关联的套餐，默认值为空，为空时不作为筛选条件。示例值：`dnspod.cn`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keyword: Option<String>,
    /// 使用资源ID列表查询。示例值：`["f815b34b", "a4ba8c4f"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_id_list: Option<Vec<String>>,
    /// 需要筛选的套餐版本。示例值：`["DP_Plus","DP_Ultra"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub grade_list: Option<Vec<String>>,
    /// 是否只获取未绑定域名套餐。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub get_unbind_resource: Option<bool>,
}

/// `DescribeDomainVipListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/119491>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainVipListResponse {
    /// 符合筛选条件的套餐总数。示例值：`1`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 套餐信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub package_list: Vec<PackageListItem>,
}

/// `DescribePackageDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86551>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePackageDetailRequest {}

/// `DescribePackageDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86551>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePackageDetailResponse {
    /// 套餐配置详情
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub info: Vec<PackageDetailItem>,
    /// 套餐代码列表。示例值：`["D_Free","DP_Free","DP_Plus"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub level_map: Vec<String>,
}

/// `DescribeVASStatisticRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86550>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeVASStatisticRequest {
    /// 域名ID。示例值：`54863243`
    pub domain_id: u64,
}

/// `DescribeVASStatisticResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/86550>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeVASStatisticResponse {
    /// 增值服务用量列表
    #[serde(
        rename = "VASList",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub vas_list: Vec<VASStatisticItem>,
}

/// `ModifyPackageAutoRenewRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/75920>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPackageAutoRenewRequest {
    /// 计费资源ID。示例值：`a0bed80e`
    #[builder(into)]
    pub resource_id: String,
    /// enable 开启自动续费；disable 关闭自动续费。示例值：`enable`
    #[builder(into)]
    pub status: String,
}

/// `ModifyPackageDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/126200>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPackageDomainRequest {
    /// 操作类型：change: 套餐换域名；unbind: 解绑套餐域名；bind: 套餐绑定域名。示例值：`change`
    #[builder(into)]
    pub operation: String,
    /// 域名ID。Operation为change时必传，代表更换前的域名。示例值：`49372`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 域名ID。Operation为change或bind时必传，代表更换后或要绑定的域名。示例值：`548874`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_domain_id: Option<u64>,
    /// 套餐资源ID。Operation为bind或unbind时必传，代表将要操作的套餐资源。示例值：`4f83dbe5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_id: Option<String>,
}

/// `ModifyVasAutoRenewStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/75919>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyVasAutoRenewStatusRequest {
    /// 资源ID。可以从控制台查看所有的资源。示例值：`a0bed80e`
    #[builder(into)]
    pub resource_id: String,
    /// enable 开启自动续费；disable 关闭自动续费。示例值：`enable`
    #[builder(into)]
    pub status: String,
}

/// `PayOrderWithBalanceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/75918>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PayOrderWithBalanceRequest {
    /// 需要支付的大订单号数组。示例值：`["20251105290113163237071"]`
    #[builder(into)]
    pub big_deal_id_list: Vec<String>,
    /// 代金券ID数组。可以从控制台查到拥有的代金券。示例值：`["BBTXCCOBCBJFKBYNNPVY3E"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub voucher_id_list: Option<Vec<String>>,
}

/// `PayOrderWithBalanceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/75918>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PayOrderWithBalanceResponse {
    /// 此次操作支付成功的订单id数组。示例值：`["236674026"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deal_id_list: Vec<String>,
    /// 此次操作支付成功的大订单号数组。示例值：`["2020111161300016142108"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub big_deal_id_list: Vec<String>,
    /// 此次操作支付成功的订单号数组。示例值：`["2020111161300016142141"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deal_name_list: Vec<String>,
}

/// `DescribeVasListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/119490>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeVasListRequest {
    /// 偏移量，默认值为0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 限制数量，默认值为20。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 域名ID。示例值：`12`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 使用资源 ID 列表查询。示例值：`["f815b34b", "a4ba8c4f"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_id_list: Option<Vec<String>>,
    /// 增值服务类型。示例值：`D_URLCOUNT`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit_type: Option<String>,
}

/// `DescribeVasListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/119490>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeVasListResponse {
    /// 符合筛选条件的套餐总数。示例值：`1`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 增值服务信息列表
    #[serde(
        rename = "VASList",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub vas_list: Vec<VasListItem>,
}
