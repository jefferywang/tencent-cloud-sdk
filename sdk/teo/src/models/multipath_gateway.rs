//! 多通道安全网关相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `ConfirmMultiPathGatewayOriginACLRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/123860>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ConfirmMultiPathGatewayOriginACLRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 网关 ID。
    #[builder(into)]
    pub gateway_id: String,
    /// 回源 IP 版本号。
    #[builder(into)]
    pub origin_acl_version: i64,
}

/// `CreateMultiPathGatewayLineRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121342>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateMultiPathGatewayLineRequest {
    /// 站点 ID 。
    #[builder(into)]
    pub zone_id: String,
    /// 多通道安全网关 ID 。
    #[builder(into)]
    pub gateway_id: String,
    /// 线路类型，取值有： direct ：直连线路，不支持修改和删除。 proxy ：EdgeOne 四层代理线路，支持修改实例 ID 和规则 ID，不支持删除。 custom
    /// ：自定义线路，支持修改、删除实例 ID 和规则 ID。
    #[builder(into)]
    pub line_type: String,
    /// 线路地址，格式为 ip:port。
    #[builder(into)]
    pub line_address: String,
    /// 四层代理实例 ID，当线路类型 LineType 取值为 proxy（EdgeOne 四层代理）必传，可由接口 [DescribeL4Proxy](https://cloud.tencent.com/document/api/1552/103413) 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_id: Option<String>,
    /// 转发规则 ID ，当线路类型 LineType 取值为 proxy（EdgeOne 四层代理）必传，可以从接口 [DescribeL4ProxyRules](https://cloud.tencent.com/document/api/1552/103412) 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_id: Option<String>,
}

/// `CreateMultiPathGatewayLineResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121342>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateMultiPathGatewayLineResponse {
    /// 线路 ID ， 取值有: line-1： EdgeOne 四层代理线路，支持修改实例和规则，不支持删除； line-2 及以上：EdgeOne
    /// 四层代理线路或者自定义线路，支持修改、删除实例和规则。
    pub line_id: Option<String>,
}

/// `CreateMultiPathGatewayRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121343>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateMultiPathGatewayRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 网关类型，取值有： cloud：云上网关，腾讯云创建和管理的网关； private：自有网关，用户部署的私有网关。
    #[builder(into)]
    pub gateway_type: String,
    /// 网关名称，16 个字符以内，可用字符（a-z,A-Z,0-9,-,_）。
    #[builder(into)]
    pub gateway_name: String,
    /// 网关端口，范围 1～65535（除去 8888 ）。
    #[builder(into)]
    pub gateway_port: i64,
    /// 网关地域，GatewayType 取值为 cloud（云上网关）必填。可以从接口 DescribeMultiPathGatewayRegions 获取 RegionId 列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub region_id: Option<String>,
    /// 网关地址，GatewayType 取值为 private（自有网关）必填，使用该地址时，请确保该地址已录入腾讯云多通道安全加速网关系统。如未录入，需要在本接口调用前通过工单或者联系架构师把网关
    /// IP 地址提前录入腾讯云多通道安全加速网关系统。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub gateway_ip: Option<String>,
}

/// `CreateMultiPathGatewayResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121343>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateMultiPathGatewayResponse {
    /// 网关 ID。
    pub gateway_id: Option<String>,
}

/// `CreateMultiPathGatewaySecretKeyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121341>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateMultiPathGatewaySecretKeyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 多通道安全加速网关接入密钥，base64字符串，编码前字符串长度为 32-48 个字符，非必填，不填系统自动生成，可通过接口 DescribeMultiPathGatewaySecretKey
    /// 查询。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub secret_key: Option<SecretString>,
}

/// `DeleteMultiPathGatewayLineRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121339>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteMultiPathGatewayLineRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 网关 ID。
    #[builder(into)]
    pub gateway_id: String,
    /// 线路 ID。
    #[builder(into)]
    pub line_id: String,
}

/// `DeleteMultiPathGatewayRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121340>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteMultiPathGatewayRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 网关 ID。
    #[builder(into)]
    pub gateway_id: String,
}

/// `DescribeMultiPathGatewayLineRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121337>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMultiPathGatewayLineRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 网关 ID。
    #[builder(into)]
    pub gateway_id: String,
    /// 线路 ID。
    #[builder(into)]
    pub line_id: String,
}

/// `DescribeMultiPathGatewayLineResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121337>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMultiPathGatewayLineResponse {
    /// 线路信息。
    pub line: Option<MultiPathGatewayLine>,
}

/// `DescribeMultiPathGatewayOriginACLRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/123859>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMultiPathGatewayOriginACLRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 网关 ID。
    #[builder(into)]
    pub gateway_id: String,
}

/// `DescribeMultiPathGatewayOriginACLResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/123859>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMultiPathGatewayOriginACLResponse {
    /// 多通道网关实例与回源 IP 网段的绑定关系详情。
    pub multi_path_gateway_origin_acl_info: Option<MultiPathGatewayOriginACLInfo>,
}

/// `DescribeMultiPathGatewayRegionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121336>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMultiPathGatewayRegionsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeMultiPathGatewayRegionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121336>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMultiPathGatewayRegionsResponse {
    /// 网关可用地域列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub gateway_regions: Vec<GatewayRegion>,
}

/// `DescribeMultiPathGatewayRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121338>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMultiPathGatewayRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 网关 ID。
    #[builder(into)]
    pub gateway_id: String,
}

/// `DescribeMultiPathGatewayResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121338>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMultiPathGatewayResponse {
    /// 网关详情。
    pub gateway_detail: Option<MultiPathGateway>,
}

/// `DescribeMultiPathGatewaySecretKeyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121335>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMultiPathGatewaySecretKeyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeMultiPathGatewaySecretKeyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121335>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMultiPathGatewaySecretKeyResponse {
    /// 接入密钥。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub secret_key: Option<SecretString>,
}

impl DescribeMultiPathGatewaySecretKeyResponse {
    /// 暴露接入密钥明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn secret_key(&self) -> Option<&str> {
        self.secret_key
            .as_ref()
            .map(secrecy::ExposeSecret::expose_secret)
    }
}

/// `DescribeMultiPathGatewaysRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121334>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMultiPathGatewaysRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 网关列表的过滤字段，该参数不填写时，返回当前 appid 下所有网关信息，详细的过滤条件如下： gateway-type：按照网关类型进行过滤，支持取值 cloud 和
    /// private，分别代表过滤云上网关和自由网关； keyword：按照网关名的关键字进行过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeMultiPathGatewaysResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121334>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMultiPathGatewaysResponse {
    /// 网关详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub gateways: Vec<MultiPathGateway>,
    /// 总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// 多通道安全网关可用地域
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GatewayRegion {
    /// 地域 ID 。
    pub region_id: Option<String>,
    /// 中文地域名称。
    pub cn_name: Option<String>,
    /// 英文地域名称。
    pub en_name: Option<String>,
}

/// `ModifyMultiPathGatewayLineRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121332>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMultiPathGatewayLineRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 多通道安全加速网关 ID 。
    #[builder(into)]
    pub gateway_id: String,
    /// 线路 ID ， 取值有: line-1： EdgeOne 四层代理线路，支持修改实例和规则，不支持删除； line-2 及以上：EdgeOne
    /// 四层代理线路或者自定义线路，支持修改、删除实例和规则。
    #[builder(into)]
    pub line_id: String,
    /// 线路类型，取值有： proxy ：EdgeOne 四层代理线路，支持修改实例和规则，不支持删除； custom ：自定义线路，支持编辑、删除实例和规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub line_type: Option<String>,
    /// 线路地址，格式为 host:port，直连线路（ LineType 取值为 direct ）不允许修改，其余类型支持修改。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub line_address: Option<String>,
    /// 四层代理实例 ID ，当线路类型 LineType 取值为 proxy（EdgeOne 四层代理）可传入，进行修改。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_id: Option<String>,
    /// 转发规则 ID ，当线路类型 LineType 取值为 proxy（EdgeOne 四层代理）可传入，进行修改。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_id: Option<String>,
}

/// `ModifyMultiPathGatewayRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121333>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMultiPathGatewayRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 网关 ID。
    #[builder(into)]
    pub gateway_id: String,
    /// 网关名称，16 个字符以内，可用字符（a-z,A-Z,0-9,-,_）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub gateway_name: Option<String>,
    /// 网关地址，GatewayType 取值为
    /// private（自有网关）可填入进行修改，使用该地址时，请确保该地址已录入腾讯云多通道安全加速网关系统。如未录入，需要在本接口调用前通过工单或者联系架构师把网关 IP
    /// 地址提前录入腾讯云多通道安全加速网关系统。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub gateway_ip: Option<String>,
    /// 网关端口，范围 1～65535（除去 8888 ），只支持修改 GatewayType 取值为 private 的自有网关。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub gateway_port: Option<i64>,
}

/// `ModifyMultiPathGatewaySecretKeyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121331>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMultiPathGatewaySecretKeyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 多通道安全加速网关接入密钥，base64 字符串，编码前字符串长度为 32-48 个字符。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub secret_key: SecretString,
}

/// `ModifyMultiPathGatewayStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/123858>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMultiPathGatewayStatusRequest {
    /// 网关 ID。
    #[builder(into)]
    pub gateway_id: String,
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 修改网关的启用停用状态，取值有： offline：停用； online：启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub gateway_status: Option<String>,
}

/// 多通道安全网关详情
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MultiPathGateway {
    /// 网关 ID。
    pub gateway_id: Option<String>,
    /// 网关名。
    pub gateway_name: Option<String>,
    /// 网关类型，取值有： cloud：云上网关，腾讯云创建和管理的网关。 private：自有网关，用户部署的私有网关。
    pub gateway_type: Option<String>,
    /// 网关端口，范围 1～65535（除去 8888 ）。
    pub gateway_port: Option<i64>,
    /// 网关状态，取值有： creating : 创建中； online : 在线； offline : 离线； disable : 已停用。
    pub status: Option<String>,
    /// 网关 IP， 格式为 IPv4。
    pub gateway_ip: Option<String>,
    /// 网关地域 Id，可以从接口 DescribeMultiPathGatewayRegions 获取 RegionId 列表。
    pub region_id: Option<String>,
    /// 线路信息，当查询网关信息详情 DescribeMultiPathGateway 的时候会返回，当查询网关列表 DescribeMultiPathGateways 的时候不会返回。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub lines: Vec<MultiPathGatewayLine>,
    /// 网关回源 IP 列表发生了变化是否需要重新确认，取值有： true：回源 IP 列表发生了变化，需要确认； false：回源 IP 列表未发生变化，无需确认。
    pub need_confirm: Option<String>,
}

/// 当前生效的回源 IP 网段。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MultiPathGatewayCurrentOriginACL {
    /// 回源 IP 网段详情。
    pub entire_addresses: Option<Addresses>,
    /// 版本号。
    pub version: Option<i64>,
    /// 本参数用于记录当前版本生效前是否完成「我已更新至最新回源 IP 网段」的确认。取值有： true：已完成更新至最新回源 IP 的确认； false：未完成更新至最新回源 IP 的确认；
    /// 注意：本参数返回 false 时，请及时确认您的源站防火墙配置是否已更新至最新的回源 IP 网段，以避免出现回源失败。
    pub is_planed: Option<String>,
}

/// 多通道安全网关线路信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MultiPathGatewayLine {
    /// 线路 ID ， 其中 line-0 和 line-1 为系统内置线路 ID，取值有: line-0：直连线路，不支持添加、编辑和删除； line-1： EdgeOne
    /// 四层代理线路，支持修改实例和规则，不支持删除； line-2 及以上：EdgeOne 四层代理线路或者自定义线路，支持修改、删除实例和规则。
    pub line_id: Option<String>,
    /// 线路类型，取值有： direct ：直连线路，不支持编辑、不支持删除； proxy ：EdgeOne 四层代理线路，支持编辑修改实例和规则，不支持删除； custom
    /// ：自定义线路，支持编辑、支持删除。
    pub line_type: Option<String>,
    /// 线路地址，格式为 host:port 。
    pub line_address: Option<String>,
    /// 四层代理实例 ID ，当线路类型 LineType 取值为 proxy（EdgeOne 四层代理）返回。
    pub proxy_id: Option<String>,
    /// 转发规则 ID ，当线路类型 LineType 取值为 proxy（EdgeOne 四层代理）返回。
    pub rule_id: Option<String>,
}

/// 当回源 IP 网段发生更新时，该字段会返回下一个版本将要生效的回源 IP 网段，包含与当前生效的回源 IP 网段的对比。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MultiPathGatewayNextOriginACL {
    /// 版本号。
    pub version: Option<i64>,
    /// 回源 IP 网段详情。
    pub entire_addresses: Option<Addresses>,
    /// 最新回源 IP 网段相较于 MultiPathGatewayCurrentOrginACL 中回源 IP 网段新增的部分。
    pub added_addresses: Option<Addresses>,
    /// 最新回源 IP 网段相较于 MultiPathGatewayCurrentOrginACL 中回源 IP 网段删减的部分。
    pub removed_addresses: Option<Addresses>,
    /// 最新回源 IP 网段相较于 MultiPathGatewayCurrentOrginACL 中回源 IP 网段无变化的部分。
    pub no_change_addresses: Option<Addresses>,
}

/// 多通道网关示例实例与回源 IP 网段的绑定关系，以及回源 IP 网段详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MultiPathGatewayOriginACLInfo {
    /// 当前生效的回源 IP 网段。
    pub multi_path_gateway_current_origin_acl: Option<MultiPathGatewayCurrentOriginACL>,
    /// 当回源 IP 网段发生更新时，该字段会返回下一个版本将要生效的回源 IP 网段，包含与当前回源 IP 网段的对比。无更新时该字段为空。
    pub multi_path_gateway_next_origin_acl: Option<MultiPathGatewayNextOriginACL>,
}

/// `RefreshMultiPathGatewaySecretKeyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121330>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RefreshMultiPathGatewaySecretKeyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `RefreshMultiPathGatewaySecretKeyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121330>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RefreshMultiPathGatewaySecretKeyResponse {
    /// 多通道安全加速网关接入密钥。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub secret_key: Option<SecretString>,
}

impl RefreshMultiPathGatewaySecretKeyResponse {
    /// 暴露接入密钥明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn secret_key(&self) -> Option<&str> {
        self.secret_key
            .as_ref()
            .map(secrecy::ExposeSecret::expose_secret)
    }
}
