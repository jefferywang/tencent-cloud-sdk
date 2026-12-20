//! 加速域名管理相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 加速域名
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccelerationDomain {
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 加速域名名称。
    pub domain_name: Option<String>,
    /// 加速域名状态 枚举值： online： 已生效 process： 部署中 offline： 已停用 init： 未生效，待激活站点
    pub domain_status: Option<String>,
    /// CNAME 地址。
    pub cname: Option<String>,
    /// IPv6 状态，取值有： follow：遵循站点IPv6配置； on：开启状态； off：关闭状态。
    #[serde(rename = "IPv6Status")]
    pub ipv6_status: Option<String>,
    /// 加速域名归属权验证状态，取值有： pending：待验证； finished：已完成验证。
    pub identification_status: Option<String>,
    /// 加速域名需进行归属权验证才能继续提供服务时，该对象会携带对应验证方式所需要的信息。
    pub ownership_verification: Option<OwnershipVerification>,
    /// 源站信息。
    pub origin_detail: Option<OriginDetail>,
    /// 回源协议，取值有： FOLLOW：协议跟随； HTTP：HTTP协议回源； HTTPS：HTTPS协议回源。
    pub origin_protocol: Option<String>,
    /// HTTP 回源端口。
    pub http_origin_port: Option<u64>,
    /// HTTPS 回源端口。
    pub https_origin_port: Option<u64>,
    /// 加速域名证书信息。
    pub certificate: Option<AccelerationDomainCertificate>,
    /// 创建时间。
    pub created_on: Option<String>,
    /// 修改时间。
    pub modified_on: Option<String>,
    /// 域名因合规问题产生的地区访问限制列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub compliance_restrictions: Vec<ComplianceRestriction>,
}

/// 加速域名所对应的证书信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccelerationDomainCertificate {
    /// 配置服务端证书的模式，取值有： disable：不配置服务端证书； eofreecert：通过自动验证申请免费证书并部署。验证方式详见：[申请免费证书支持的验证方式](https://cloud.tencent.com/document/product/1552/90437) – 在 NS 或者 DNSPod
    /// 托管接入模式下，仅支持自动验证的方式申请免费证书。 – 当免费证书申请失败时会导致证书部署失败，您可以通过 检查免费证书申请结果 接口获取申请失败原因。
    /// eofreecert_manual：部署 DNS 委派验证或者文件验证申请的免费证书。在部署免费证书前，您需要触发 申请免费证书
    /// 接口申请免费证书。在免费证书申请成功后，你可以通过该枚举值对免费证书进行部署； 注意：在对免费证书部署时，需要保证当前已存在申请成功的免费证书。您可以通过 检查免费证书申请结果
    /// 接口检查当前是否已存在申请成功的免费证书。 sslcert：配置 SSL 托管服务端证书。
    pub mode: Option<String>,
    /// 服务端证书列表，相关证书部署在 EO 的入口侧。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub list: Vec<CertificateInfo>,
    /// 在边缘双向认证场景下，该字段为客户端的 CA 证书，部署在 EO 节点内，用于 EO 节点认证客户端证书。
    pub client_cert_info: Option<MutualTLS>,
    /// 用于分别开启/关闭回源双向认证和源站证书校验。回源双向认证的证书用于 EO 回源时携带，源站可选择校验该证书用于确保请求来源于受信任的 EO 节点。源站证书校验开启时，证书配置用于 EO
    /// 节点校验源站证书是否可信。
    pub upstream_cert_info: Option<UpstreamCertInfo>,
}

/// 共享 CNAME 和接入域名的绑定关系
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BindSharedCNAMEMap {
    /// 需要绑定或解绑的共享 CNAME。
    #[builder(into)]
    pub shared_cname: Option<String>,
    /// 加速域名，可传递多个，最多20个。
    #[builder(into)]
    pub domain_names: Option<Vec<String>>,
}

/// `BindSharedCNAMERequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101363>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct BindSharedCNAMERequest {
    /// 加速域名所属站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 绑定类型，取值有： bind：绑定； unbind：解绑。
    #[builder(into)]
    pub bind_type: String,
    /// 接入域名与共享 CNAME 的绑定关系。
    #[builder(into)]
    pub bind_shared_cname_maps: Vec<BindSharedCNAMEMap>,
}

/// `CreateAccelerationDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/86338>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAccelerationDomainRequest {
    /// 加速域名所属站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 加速域名。
    #[builder(into)]
    pub domain_name: String,
    /// 源站信息。
    #[builder(into)]
    pub origin_info: OriginInfo,
    /// 回源协议，取值有： FOLLOW：协议跟随； HTTP：HTTP 协议回源； HTTPS：HTTPS 协议回源。 不填默认为：FOLLOW。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_protocol: Option<String>,
    /// HTTP 回源端口，默认值80，取值：1～65535。 当 OriginProtocol = FOLLOW 或 HTTP 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub http_origin_port: Option<u64>,
    /// HTTPS 回源端口，默认值443，取值：1～65535。 当 OriginProtocol = FOLLOW 或 HTTPS 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub https_origin_port: Option<u64>,
    /// IPv6 状态，取值有： follow：遵循站点 IPv6 配置； on：开启状态； off：关闭状态。 不填默认为：follow。
    #[serde(rename = "IPv6Status", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ipv6_status: Option<String>,
    /// 指定域名绑定的共享 CNAME 地址，不传时使用默认 CNAME。 绑定共享 CNAME 要求所有域名的调度策略保持一致，以下配置将影响调度策略，在不一致时绑定共享 CNAME
    /// 将按照以下方式处理： – IPv6 访问：不允许创建域名，请修改 IPv6Status 已保持与共享 CNAME 绑定的其余域名配置一致； – DDoS 防护：如果选择的共享 CNAME
    /// 已启用 DDoS 防护，则创建域名时，将默认为该域名启用 DDoS 防护。 – 中国大陆网络优化（国际加速）：不允许创建域名，请保持当前域名的中国大陆网络优化（国际加速）配置与共享 CNAME
    /// 绑定的其余域名一致后重试。 注：共享 CNAME 当前仍在内测中，如需使用，请联系我们开通。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub shared_cname: Option<String>,
}

/// `CreateAccelerationDomainResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/86338>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAccelerationDomainResponse {
    /// 当您的站点未进行归属权验证时，您可通过该参数返回的信息单独对域名进行归属权校验。详情参考 [站点/域名归属权验证](https://cloud.tencent.com/document/product/1552/70789)。
    pub ownership_verification: Option<OwnershipVerification>,
}

/// `CreateSharedCNAMERequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/97762>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSharedCNAMERequest {
    /// 共享 CNAME 所属站点的 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 共享 CNAME 前缀。请输入合法的域名前缀，例如"test-api"、"test-api.com"，限制输入 50 个字符。 共享 CNAME 完整格式为：`<自定义前缀\>+
    /// +share.dnse\[0-5\].com`。 例如前缀传入 example.com，EO 会为您创建共享
    /// CNAME：example.com.sai2ig51kaa5.share.dnse2.com。
    #[builder(into)]
    pub shared_cname_prefix: String,
    /// 描述。可输入 1-50 个任意字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}

/// `CreateSharedCNAMEResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/97762>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSharedCNAMEResponse {
    /// 共享 CNAME。格式为：`<自定义前缀\>+ +share.dnse\[0-5\].com`。
    pub shared_cname: Option<String>,
}

/// `DeleteAccelerationDomainsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/86337>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAccelerationDomainsRequest {
    /// 加速域名所属站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 需要删除的加速域名ID列表。
    #[builder(into)]
    pub domain_names: Vec<String>,
    /// 是否强制删除。当域名存在关联资源（如马甲域名、流量调度功能）时，是否强制删除该域名，取值有： true：删除该域名及所有关联资源； false：当该加速域名存在关联资源时，不允许删除。
    /// 不填写，默认值为：false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force: Option<bool>,
}

/// `DeleteSharedCNAMERequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101362>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSharedCNAMERequest {
    /// 共享 CNAME 所属站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 需要删除的共享 CNAME。
    #[builder(into)]
    pub shared_cname: String,
}

/// `DescribeAccelerationDomainsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/86336>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAccelerationDomainsRequest {
    /// 加速域名所属站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目，默认值：20，上限：200。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values 的上限为 20。该参数不填写时，返回当前 zone-id 下所有域名信息。详细的过滤条件如下： domain-name：按照加速域名进行过滤；
    /// origin-type：按照源站类型进行过滤； origin：按照主源站地址进行过滤； backup-origin： 按照备用源站地址进行过滤； domain-cname：按照 CNAME
    /// 进行过滤； share-cname：按照共享 CNAME 进行过滤；
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
    /// 可根据该字段对返回结果进行排序，取值有： created_on：加速域名创建时间； domain-name：加速域名。 不填写时，默认对返回结果按照 domain-name 排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
    /// 排序方向，如果是字段值为数字，则根据数字大小排序；如果字段值为文本，则根据 ASCII 码的大小排序。取值有： asc：升序排列； desc：降序排列。 不填写使用默认值 asc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub direction: Option<String>,
    /// 匹配方式，取值有： all：返回匹配所有查询条件的加速域名； any：返回匹配任意一个查询条件的加速域名。 不填写时默认值为 all。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#match: Option<String>,
}

/// `DescribeAccelerationDomainsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/86336>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAccelerationDomainsResponse {
    /// 符合查询条件的加速域名个数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 符合查询条件的所有加速域名的信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub acceleration_domains: Vec<AccelerationDomain>,
}

/// `DescribeSharedCNAMERequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130048>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSharedCNAMERequest {
    /// 共享CNAME所属站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 过滤条件，Filters.Values的上限为20。详细的过滤条件如下： shared-cname 按照【 共享CNAME 】进行过滤。 类型：String 必选：否 type 按照【
    /// 共享canme类型 】进行过滤。 类型：String 必选：否 description 按照【 描述 】进行过滤。 类型：String 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
    /// 列表排序方式，取值有： asc：升序排列； desc：降序排列。 默认值为asc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub direction: Option<String>,
    /// 匹配方式，取值有： all：返回匹配所有查询条件的共享CNAME； any：返回匹配任意一个查询条件的共享CNAME。 默认值为all。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#match: Option<String>,
    /// 排序依据，取值有： create-time：创建时间； shared-cname：共享CNAME； 默认根据shared-cname属性排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目，默认值：20，上限：200。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeSharedCNAMEResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130048>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSharedCNAMEResponse {
    /// 符合过滤条件的共享CNAME总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 共享CNAME列表明细。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub shared_cname_info: Vec<SharedCNAMEInfo>,
}

/// IP SSL相关信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPSSLConfig {
    /// IP SSL 关联域名所属站点ID。如果Status值为 unbound 时，该字段为空值。
    pub zone_id: Option<String>,
    /// IP SSL关联的域名。如果Status值为 unbound 时，该字段为空值。
    pub associated_domain: Option<String>,
    /// 关联状态， 取值如下： bound：IP SSL配置已绑定 binding：IP SSL配置绑定中 unbinding：IP SSL配置解绑中 unbound：IP SSL配置未绑定
    pub status: Option<String>,
}

/// IP SSL 配置信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPSSLSetting {
    /// 操作类型， 取值如下： bind：绑定 unbind：解绑
    #[builder(into)]
    pub operation: Option<String>,
    /// 要绑定的IP SSL的所属域名。
    #[builder(into)]
    pub associated_domain: Option<String>,
}

/// `ModifyAccelerationDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/86335>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAccelerationDomainRequest {
    /// 加速域名所属站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 加速域名名称。
    #[builder(into)]
    pub domain_name: String,
    /// 源站信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_info: Option<OriginInfo>,
    /// 回源协议，取值有： FOLLOW: 协议跟随； HTTP: HTTP协议回源； HTTPS: HTTPS协议回源。 不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub origin_protocol: Option<String>,
    /// HTTP回源端口，取值为1-65535，当OriginProtocol=FOLLOW/HTTP时生效, 不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub http_origin_port: Option<u64>,
    /// HTTPS回源端口，取值为1-65535，当OriginProtocol=FOLLOW/HTTPS时生效，不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub https_origin_port: Option<u64>,
    /// IPv6状态，取值有： follow：遵循站点IPv6配置； on：开启状态； off：关闭状态。 不填保持原有配置。
    #[serde(rename = "IPv6Status", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ipv6_status: Option<String>,
}

/// `ModifyAccelerationDomainStatusesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/86334>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAccelerationDomainStatusesRequest {
    /// 加速域名所属站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 要执行状态变更的加速域名列表。
    #[builder(into)]
    pub domain_names: Vec<String>,
    /// 加速域名状态，取值有： online：启用； offline：停用。
    #[builder(into)]
    pub status: String,
    /// 是否强制停用。当域名存在关联资源（如马甲域名、流量调度功能）时，是否强制停用该域名，取值有： true：停用该域名及所有关联资源； false：当该加速域名存在关联资源时，不允许停用。
    /// 不填写，默认值为：false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force: Option<bool>,
}

/// `ModifySharedCNAMERequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130047>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySharedCNAMERequest {
    /// 共享 CNAME 所属站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 共享 CNAME。
    #[builder(into)]
    pub shared_cname: String,
    /// 请输入调整后的描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 设置IP SSL 类型的共享CNAME 的 IP SSL 信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ipssl_setting: Option<IPSSLSetting>,
}

/// 加速域名源站信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginDetail {
    /// 源站类型，取值有： IP_DOMAIN：IPV4、IPV6 或域名类型源站； COS：腾讯云 COS 对象存储源站； AWS_S3：AWS S3 对象存储源站；
    /// ORIGIN_GROUP：源站组类型源站； VOD：云点播； SPACE：源站卸载，当前仅白名单开放； LB：负载均衡，当前仅白名单开放。
    pub origin_type: Option<String>,
    /// 源站地址，根据 OriginType 的取值分为以下情况： 当 OriginType = IP_DOMAIN 时，该参数为 IPv4、IPv6 地址或域名； 当 OriginType =
    /// COS 时，该参数为 COS 桶的访问域名； 当 OriginType = AWS_S3，该参数为 S3 桶的访问域名； 当 OriginType = ORIGIN_GROUP
    /// 时，该参数为源站组 ID；如果引用了其它站点的源站组，格式为{源站组 ID}@{ZoneID}。例如：og-testorigin@zone-38moq1z10wwwy 当 OriginType
    /// = VOD 时，该参数请填写云点播应用 ID ； 当 OriginType = LB 时，该参数请填写负载均衡实例 ID，该功能当前仅白名单开放；如果引用了其它站点的负载均衡，格式为{负载均衡
    /// ID}@{ZoneID}。例如：lb-2rxpamcyqfzg@zone-38moq1z10wwwy 当 OriginType = SPACE 时，该参数请填写源站卸载空间
    /// ID，该功能当前仅白名单开放。
    pub origin: Option<String>,
    /// 备用源站组 ID，该参数仅在 OriginType = ORIGIN_GROUP 且配置了备源站组时会生效。
    pub backup_origin: Option<String>,
    /// 主源源站组名称，当 OriginType = ORIGIN_GROUP 时该参数会返回值。
    pub origin_group_name: Option<String>,
    /// 备用源站组名称，该参数仅当 OriginType = ORIGIN_GROUP 且配置了备用源站组时会生效。
    pub back_origin_group_name: Option<String>,
    /// 指定是否允许访问私有对象存储源站，该参数仅当源站类型OriginType = COS 或 AWS_S3 时会生效，取值有： on：使用私有鉴权； off：不使用私有鉴权。 不填写，默认值为
    /// off。
    pub private_access: Option<String>,
    /// 私有鉴权使用参数，该参数仅当源站类型 PrivateAccess = on 时会生效。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub private_parameters: Vec<PrivateParameter>,
    /// 当前配置的回源 HOST 头。
    pub host_header: Option<String>,
    /// 云点播回源范围，当 OriginType = VOD 时该参数会返回值。取值有: all：当前源站对应的云点播应用内所有文件，默认值为 all；
    /// bucket：当前源站对应的云点播应用下指定某一个存储桶内的文件。通过参数 VodBucketId 来指定存储桶。
    pub vod_origin_scope: Option<String>,
    /// 云点播存储桶 ID，该参数当 OriginType = VOD 且 VodOriginScope = bucket 时必填。数据来源：云点播专业版应用下存储桶的存储 ID 。
    pub vod_bucket_id: Option<String>,
}

/// 加速域名源站信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginInfo {
    /// 源站类型，取值有： IP_DOMAIN：IPV4、IPV6 或域名类型源站； COS：腾讯云 COS 对象存储源站； AWS_S3：AWS S3 对象存储源站；
    /// ORIGIN_GROUP：源站组类型源站； VOD：云点播； SPACE：源站卸载，当前仅白名单开放； LB：负载均衡，当前仅白名单开放。
    #[builder(into)]
    pub origin_type: Option<String>,
    /// 源站地址，根据 OriginType 的取值分为以下情况： 当 OriginType = IP_DOMAIN 时，该参数为 IPv4、IPv6 地址或域名； 当 OriginType =
    /// COS 时，该参数为 COS 桶的访问域名； 当 OriginType = AWS_S3，该参数为 S3 桶的访问域名； 当 OriginType = ORIGIN_GROUP
    /// 时，该参数为源站组 ID；如果引用了其它站点的源站组，格式为{源站组 ID}@{ZoneID}。例如：og-testorigin@zone-38moq1z10wwwy； 当
    /// OriginType = VOD 时，该参数为云点播应用 ID； 当 OriginType = LB 时，该参数为负载均衡实例
    /// ID，该功能当前仅白名单开放；如果引用了其它站点的负载均衡，格式为{负载均衡 ID}@{ZoneID}。例如：lb-2rxpamcyqfzg@zone-38moq1z10wwwy； 当
    /// OriginType = SPACE 时，该参数为源站卸载空间 ID，该功能当前仅白名单开放。
    #[builder(into)]
    pub origin: Option<String>,
    /// 备用源站组 ID，该参数仅在 OriginType = ORIGIN_GROUP 时生效，该字段为旧版能力，调用后控制台无法进行配置修改，如需使用请提交工单咨询。
    #[builder(into)]
    pub backup_origin: Option<String>,
    /// 指定是否允许访问私有对象存储源站，该参数仅当源站类型 OriginType = COS 或 AWS_S3 时会生效，取值有： on：使用私有鉴权； off：不使用私有鉴权。
    /// 不填写时，默认值为off。
    #[builder(into)]
    pub private_access: Option<String>,
    /// 私有鉴权使用参数，该参数仅当源站类型 PrivateAccess = on 时会生效。
    #[builder(into)]
    pub private_parameters: Option<Vec<PrivateParameter>>,
    /// 自定义回源 HOST 头，该参数仅当 OriginType = IP_DOMAIN 时生效。当 OriginType 是其它类型源站时，不需要传入该参数，否则会报错。 当 OriginType
    /// = COS 或 AWS_S3 时，回源 HOST 头将与源站域名保持一致。 当 OriginType = ORIGIN_GROUP 时，回源 HOST
    /// 头遵循源站组内配置，如果没有配置则默认为加速域名。 当 OriginType = VOD 或 SPACE 时，无需配置该头部，按对应的回源域名生效。
    #[builder(into)]
    pub host_header: Option<String>,
    /// 云点播回源范围，该参数当 OriginType = VOD 时生效。取值有： all：当前源站对应的云点播应用内所有文件；
    /// bucket：当前源站对应的云点播应用下指定某一个存储桶内的文件，通过参数 VodBucketId 来指定存储桶。 不填写时，默认值为 all。
    #[builder(into)]
    pub vod_origin_scope: Option<String>,
    /// VOD 存储桶 ID，该参数当 OriginType = VOD 且 VodOriginScope = bucket 时必填。数据来源：云点播专业版应用下存储桶的存储 ID 。
    #[builder(into)]
    pub vod_bucket_id: Option<String>,
}

/// 引用/被引用的实例信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReferenceHolder {
    /// 站点ID。
    pub zone_id: Option<String>,
    /// 实例类型，取值如下： acceleration-domain：加速域名；
    pub r#type: Option<String>,
    /// 被引用/引用的实例信息。
    pub instance: Option<String>,
}

/// 共享CNAME明细
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SharedCNAMEInfo {
    /// 共享CNAME类型：取值范围如下： custom：由用户创建的自定义共享CNAME ip-ssl：IP SSL类型的共享CNAME zero-rating：免流类型的共享CNAME
    /// preset：预置资源类型的共享CNAME
    pub r#type: Option<String>,
    /// 共享CNAME名称。
    pub shared_cname: Option<String>,
    /// 描述。
    pub description: Option<String>,
    /// 当type为ip-ssl时，展示该共享CNAME关联的 IP SSL 配置信息。
    pub ipssl_config: Option<IPSSLConfig>,
    /// 共享CNAME绑定的加速域名数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub bind_domain_count: i64,
    /// 加入该共享CNAME的加速域名列表。当加入的域名数量超过100个时，只返回前100个加速域名。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub acceleration_domains: Vec<ReferenceHolder>,
}
