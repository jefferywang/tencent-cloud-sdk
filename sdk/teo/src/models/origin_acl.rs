//! 源站防护相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `ConfirmOriginACLUpdateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/120409>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ConfirmOriginACLUpdateRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// 当前生效的回源 IP 网段。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CurrentOriginACL {
    /// 回源 IP 网段详情。
    pub entire_addresses: Option<Addresses>,
    /// 版本号。
    pub version: Option<String>,
    /// 版本生效时间，时间是北京时间 UTC+8， 遵循 ISO 8601 标准的日期和时间格式。
    pub active_time: Option<String>,
    /// 本参数用于记录当前版本生效前是否完成「我已更新至最新回源 IP 网段」的确认。取值有： true：版本生效时，已完成更新至最新回源 IP 的确认；
    /// false：版本生效时，仍未完成已更新至最新回源 IP 的确认，回源 IP 网段由后台强制更新至最新版本。 注意：本参数返回 false 时，请及时确认您的源站防火墙配置是否已更新至最新的回源
    /// IP 网段，以避免出现回源失败。
    pub is_planed: Option<String>,
}

/// `DescribeAvailableOriginACLFamilyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/138519>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAvailableOriginACLFamilyRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 过滤条件，Filters.Values 的上限为 20。该参数不填写时，返回当前站点下所有可用版本。源站防护的 IP
    /// 段控制域包含标准控制域和精简控制域。标准控制域和精简控制域主要区别在于提供的回源 IP 网段数量差异，后者数量更少,但是使用上有限制，如需使用请联系技术支持。具体取值说明如下：
    /// 详细的过滤条件如下： OriginACLFamily：按照控制域进行过滤； gaz：标准全球可用区控制域； mlc：标准中国大陆可用区控制域； emc：标准全球(不含中国大陆)可用区控制域；
    /// plat-gaz：精简全球可用区控制域； plat-mlc：精简中国大陆可用区控制域； plat-emc：精简全球(不含中国大陆)可用区控制域；
    /// plat-specific-gaz：定制版控全球可用区制域； plat-specific-mlc：定制版控中国大陆可用区控制域；
    /// plat-specific-emc：定制版控全球（不含中国大陆）可用区控制域。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目，默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeAvailableOriginACLFamilyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/138519>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAvailableOriginACLFamilyResponse {
    /// 源站防护 IP 段详细信息总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 回源 IP 网段详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub origin_acl_family_infos: Vec<OriginACLFamilyInfo>,
}

/// `DescribeOriginACLRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/120408>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeOriginACLRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeOriginACLResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/120408>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeOriginACLResponse {
    /// 七层加速域名/四层代理实例与回源 IP 网段的绑定关系详情。
    pub origin_acl_info: Option<OriginACLInfo>,
}

/// `DisableOriginACLRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/120407>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableOriginACLRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `EnableOriginACLRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/120406>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableOriginACLRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 七层加速域名源站防护模式，默认值: specific。 all： 自动纳入防护模式 ，站点内所有七层加速域名将自动加入到源站防护列表中，包含后续新增的七层加速域名； specific：
    /// 指定加入防护模式 ，需要人工指定期望加入到源站防护的七层加速域名（通过 L7Hosts 参数指定），未指定的资源不会加入到源站防护列表中，后续的防护资源调整可通过
    /// ModifyOriginACL 接口进行。 注意：取值为 all 时，L7Hosts 请保留为空；当站点下七层加速域名数量超过 200 时，请先通过 specific 模式启用，剩余资源通过
    /// ModifyOriginACL 接口启用后，再通过 ModifyOriginACL 接口切换为 all。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub l7_enable_mode: Option<String>,
    /// 需要开启源站防护的七层加速域名列表，仅当参数 L7EnableMode 为 specific 时生效。本字段最多支持一次开启 200 个七层加速域名；当期望开启的域名个数超过 200
    /// 时，请联合使用 ModifyOriginACL 接口进行分片配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub l7_hosts: Option<Vec<String>>,
    /// 四层代理实例源站防护模式，默认值: specific。 all： 自动纳入防护模式 ，站点内所有四层代理实例将自动加入到源站防护列表中，包含后续新增的四层代理实例资源； specific：
    /// 指定加入防护模式 ，需要人工指定期望加入到源站防护的四层代理实例（通过 L4ProxyIds 参数指定），未指定的资源不会加入到源站防护列表中，后续的防护资源调整可通过
    /// ModifyOriginACL 接口进行。 注意：取值为 all 时，L4ProxyIds 请保留为空；当站点下四层代理实例数量超过 100 时，请先通过 specific
    /// 模式启用，剩余资源通过 ModifyOriginACL 接口启用后，再通过 ModifyOriginACL 接口切换为 all。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub l4_enable_mode: Option<String>,
    /// 需要开启源站防护的四层代理实例列表，仅当参数 L4EnableMode 为 specific 时生效。本字段最多支持一次开启 100 个四层代理实例；当期望开启的四层代理实例个数超过 100
    /// 时，请联合使用 ModifyOriginACL 接口进行分片配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub l4_proxy_ids: Option<Vec<String>>,
    /// 源站防护回源ACL控制域，不填则默认用标准全球控制域；可用控制域信息可以通过DescribeAvailableOriginACLFamily接口查询获得。 具体取值说明如下：
    /// gaz：标准全球可用区控制域； mlc：标准中国大陆可用区控制域； emc：标准全球(不含中国大陆)可用区控制域； plat-gaz：精简全球可用区控制域；
    /// plat-mlc：精简中国大陆可用区控制域； plat-emc：精简全球(不含中国大陆)可用区控制域；
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_acl_family: Option<String>,
}

/// `ModifyOriginACLRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/120405>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyOriginACLRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 七层加速域名源站防护模式，默认值: specific。 all： 自动纳入防护模式 ，站点内所有七层加速域名将自动加入到源站防护列表中，包含后续新增的七层加速域名； specific：
    /// 指定加入防护模式 ，需要人工指定期望加入到源站防护的七层加速域名（通过 L7Hosts 参数指定），未指定的资源不会加入到源站防护列表中，后续的防护资源调整可通过
    /// ModifyOriginACL 接口进行。 注意：取值为 all 时，L7Hosts 请保留为空；当站点下七层加速域名数量超过 200 时，请先通过 specific 模式启用，剩余资源通过
    /// ModifyOriginACL 接口启用后，再通过 ModifyOriginACL 接口切换为 all。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub l7_enable_mode: Option<String>,
    /// 四层代理实例源站防护模式，默认值: specific。 all： 自动纳入防护模式 ，站点内所有四层代理实例将自动加入到源站防护列表中，包含后续新增的四层代理实例资源； specific：
    /// 指定加入防护模式 ，需要人工指定期望加入到源站防护的四层代理实例（通过 L4ProxyIds 参数指定），未指定的资源不会加入到源站防护列表中，后续的防护资源调整可通过
    /// ModifyOriginACL 接口进行。 注意：取值为 all 时，L4ProxyIds 请保留为空；当站点下四层代理实例数量超过 100 时，请先通过 specific
    /// 模式启用，剩余资源通过 ModifyOriginACL 接口启用后，再通过 ModifyOriginACL 接口切换为 all。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub l4_enable_mode: Option<String>,
    /// 需要启用/关闭特定回源 IP 网段回源的实例。 注意：本参数仅适用于 指定加入防护模式 下的资源调整；当对应层级的源站防护模式为 all
    /// 时，该类型的资源列表由系统自动维护，本参数中请勿包含该类型的资源，如需手动调整，请先通过 L7EnableMode/L4EnableMode 将对应层级切换为 specific。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_acl_entities: Option<Vec<OriginACLEntity>>,
    /// 源站防护回源ACL控制域，不填则默认不变；控制域信息可以通过DescribeAvailableOriginACLFamily接口查询获得。 具体取值说明如下： gaz：标准全球可用区控制域；
    /// mlc：标准中国大陆可用区控制域； emc：标准全球(不含中国大陆)可用区控制域； plat-gaz：精简全球可用区控制域； plat-mlc：精简中国大陆可用区控制域；
    /// plat-emc：精简全球(不含中国大陆)可用区控制域；
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_acl_family: Option<String>,
}

/// 当回源 IP 网段发生更新时，该字段会返回下一个版本将要生效的回源 IP 网段，包含与当前生效的回源 IP 网段的对比。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NextOriginACL {
    /// 版本号。
    pub version: Option<String>,
    /// 版本生效时间，时间是北京时间 UTC+8， 遵循 ISO 8601 标准的日期和时间格式。
    pub planned_active_time: Option<String>,
    /// 回源 IP 网段详情。
    pub entire_addresses: Option<Addresses>,
    /// 最新回源 IP 网段相较于 CurrentOrginACL 中回源 IP 网段新增的部分。
    pub added_addresses: Option<Addresses>,
    /// 最新回源 IP 网段相较于 CurrentOrginACL 中回源 IP 网段删减的部分。
    pub removed_addresses: Option<Addresses>,
    /// 最新回源 IP 网段相较于 CurrentOrginACL 中回源 IP 网段无变化的部分。
    pub no_change_addresses: Option<Addresses>,
}

/// 需要配置特定回源 IP 网段回源的实例。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginACLEntity {
    /// 实例类型，取值有： – l7：七层加速域名； – l4：四层代理实例。
    pub r#type: Option<String>,
    /// 实例详情，取值有： – 当 Type = l7 时，请填写七层加速域名； – 当 Type = l4 时，请填写四层代理实例 ID。
    #[builder(into)]
    pub instances: Option<Vec<String>>,
    /// 操作模式，取值有： enable：启用； disable：停用。
    #[builder(into)]
    pub operation_mode: Option<String>,
}

/// 回源 IP 网段版本信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginACLFamilyInfo {
    /// 源站防护版本号。 格式说明： 标准版本： gaz-xxxxx：全球； mlc-xxxxx：中国； emc-xxxxx：海外(全球不含中国)； 精简版(平台级版本)：
    /// plat-gaz-xxxxxx：精简全球版； plat-mlc-xxxxxx：精简中国版； plat-emc-xxxxxx：精简海外(全球不含中国)版； 缩写说明： gaz：Global AZ
    /// Availability Zone; mlc：mainlandChina; emc：Exclude mainlandChina.
    pub version: Option<String>,
    /// 版本生效时间，时间是北京时间 UTC+8， 遵循 ISO 8601 标准的日期和时间格式。
    pub active_time: Option<String>,
    /// 回源 IP 网段详情。
    pub entire_addresses: Option<Addresses>,
    /// 源站防护回源ACL控制域。取值说明如下： gaz：标准全球可用区控制域； mlc：标准中国大陆可用区控制域； emc：标准全球(不含中国大陆)可用区控制域；
    /// plat-gaz：精简全球可用区控制域； plat-mlc：精简中国大陆可用区控制域； plat-emc：精简全球(不含中国大陆)可用区控制域；
    pub origin_acl_family: Option<String>,
}

/// 七层加速域名/四层代理实例与回源 IP 网段的绑定关系，同时包含回源 IP 网段详情和选择可切换的回源 IP 网段列表。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginACLInfo {
    /// 七层加速域名源站防护模式，取值有： all：自动纳入防护模式，站点内所有七层加速域名已纳入源站防护列表，包含后续新增的七层加速域名；
    /// specific：指定加入防护模式，仅防护已绑定的七层加速域名。
    pub l7_enable_mode: Option<String>,
    /// 启用了特定回源 IP 网段回源的七层加速域名列表。源站防护未开启时为空。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub l7_hosts: Vec<String>,
    /// 四层代理实例源站防护模式，取值有： all：自动纳入防护模式，站点内所有四层代理实例已纳入源站防护列表，包含后续新增的四层代理实例；
    /// specific：指定加入防护模式，仅防护已绑定的四层代理实例。
    pub l4_enable_mode: Option<String>,
    /// 启用了特定回源 IP 网段回源的四层代理实例列表。源站防护未开启时为空。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub l4_proxy_ids: Vec<String>,
    /// 当前生效的回源 IP 网段。源站防护未开启时为空。
    pub current_origin_acl: Option<CurrentOriginACL>,
    /// 当回源 IP 网段发生更新时，该字段会返回下一个版本将要生效的回源 IP 网段，包含与当前回源 IP 网段的对比。无更新或者源站防护未开启时该字段为空。
    pub next_origin_acl: Option<NextOriginACL>,
    /// 源站防护状态，取值有： online：已生效； offline：已停用； updating: 配置部署中。
    pub status: Option<String>,
    /// 源站防护回源ACL控制域。
    pub origin_acl_family: Option<String>,
}
