//! 站点相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 站点归属信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AscriptionInfo {
    /// 主机记录。
    pub subdomain: Option<String>,
    /// 记录类型。
    pub record_type: Option<String>,
    /// 记录值。
    pub record_value: Option<String>,
}

/// CNAME 接入类型站点参数详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CNAMEDetail {
    /// 是否伪站点，取值有： 0：非伪站点； 1：伪站点。
    pub is_fake: Option<i64>,
    /// 归属权验证信息。详情请参考 [站点/域名归属权验证](https://cloud.tencent.com/document/product/1552/70789) 。
    pub ownership_verification: Option<OwnershipVerification>,
}

/// `CheckCnameStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/94491>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckCnameStatusRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 需要检测 CNAME 配置状态的域名列表，可以为： 加速域名; 别称域名。
    #[builder(into)]
    pub record_names: Vec<String>,
}

/// `CheckCnameStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/94491>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckCnameStatusResponse {
    /// 接入域名的 CNAME 配置状态信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cname_status: Vec<CnameStatus>,
}

/// 接入域名 CNAME 配置状态
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CnameStatus {
    /// 接入域名。
    pub record_name: Option<String>,
    /// EdgeOne 分配给接入域名的 CNAME。
    pub cname: Option<String>,
    /// CNAME 配置状态校验结果，取值有： active：表示接入域名已正确配置到 EdgeOne 为其分配的指定 CNAME； moved：表示接入域名未配置到 EdgeOne 为其分配的指定
    /// CNAME； invalid：表示接入域名配置的 CNAME 为 EdgeOne 为其他域名分配的 CNAME，会导致服务异常，请修改为 EdgeOne 为该接入域名提供的指定
    /// CNAME，您可通过本结构体的 Cname 字段获取 EdgeOne 为该接入域名提供的 CNAME。
    pub status: Option<String>,
}

/// `CreateZoneRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80719>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateZoneRequest {
    /// 站点接入类型。该参数取值如下，不填写时默认为 partial： partial：CNAME 接入； full：NS 接入； noDomainAccess：无域名接入；
    /// dnsPodAccess：DNSPod 托管接入，该接入模式要求您的域名已托管在 DNSPod 内； ai：边缘推理接入。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 站点名称。CNAME/NS 接入的时，请传入二级域名（example.com）作为站点名称；无域名接入时，该值请保留为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_name: Option<String>,
    /// Type 取值为 partial/full 时，七层域名的加速区域。以下为该参数取值，不填写时该值默认为 overseas。Type 取值为 noDomainAccess 时该值请保留为空：
    /// global: 全球可用区； mainland: 中国大陆可用区； overseas: 全球可用区（不含中国大陆）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
    /// 待绑定的目标套餐 ID。当您账号下已存在套餐时，可以填写此参数，直接将站点绑定至该套餐。若您当前没有可绑定的套餐时，可通过 [CreatePlan](https://cloud.tencent.com/document/product/1552/105771) 购买套餐。
    /// 注意：如果不填写此参数，将创建一个处于“init”状态的站点，该站点为未激活状态，并不会显示在控制台上。您可以通过访问 [BindZoneToPlan](https://cloud.tencent.com/document/product/1552/83042) 来绑定套餐并激活站点，激活后站点可以正常提供服务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub plan_id: Option<String>,
    /// 同名站点标识。限制输入数字、英文、"." 、"-" 和 "_"，长度 200 个字符以内。详情参考 [同名站点标识](https://cloud.tencent.com/document/product/1552/70202)，无此使用场景时，该字段保留为空即可。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alias_zone_name: Option<String>,
    /// 标签。该参数用于对站点进行分权限管控、分账。需要先前往 [标签控制台](https://console.cloud.tencent.com/tag/taglist) 创建对应的标签才可以在此处传入对应的标签键和标签值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateZoneResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80719>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateZoneResponse {
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 站点归属权验证信息。站点完成创建后，您还需要完成归属权校验，站点才能正常服务。 Type = partial 时，您需要参考 [站点/域名归属权验证](https://cloud.tencent.com/document/product/1552/70789) 前往您的域名解析服务商添加 TXT
    /// 记录或者前往根域名服务器添加文件，再调用接口 \[VerifyOwnership\]() 完成验证； Type = full 时，您需要参考 [修改 DNS 服务器](https://cloud.tencent.com/document/product/1552/90452) 切换 DNS 服务器即可，可通过接口
    /// \[VerifyOwnership\]() 查询 DNS 是否切换成功； Type = noDomainAccess 时，该值为空，不需要进行任何操作。
    pub ownership_verification: Option<OwnershipVerification>,
}

/// DNSPod 托管类型站点参数详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DNSPodDetail {
    /// 是否伪站点，取值有： 0：非伪站点； 1：伪站点。
    pub is_fake: Option<i64>,
}

/// `DeleteZoneRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80717>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteZoneRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeIdentificationsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80714>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeIdentificationsRequest {
    /// 过滤条件，Filters.Values的上限为20。详细的过滤条件如下： zone-name：按照站点名称进行过滤。
    #[builder(into)]
    pub filters: Vec<Filter>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeIdentificationsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80714>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeIdentificationsResponse {
    /// 符合条件的站点个数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 站点验证信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub identifications: Vec<Identification>,
}

/// `DescribeZoneConfigImportResultRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/113231>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeZoneConfigImportResultRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 表示需要查询结果的导入配置任务 Id，导入任务 Id 仅支持查询最近 7 天的导入任务。
    #[builder(into)]
    pub task_id: String,
}

/// `DescribeZoneConfigImportResultResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/113231>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeZoneConfigImportResultResponse {
    /// 本次导入任务的导入状态。取值有： success：表示配置项导入成功； failure：表示配置项导入失败； doing：表示配置项正在导入中。
    pub status: Option<String>,
    /// 本次导入任务的状态的提示信息。当配置项导入失败时，可通过本字段查看失败原因。
    pub message: Option<String>,
    /// 本次导入任务的配置内容。
    pub content: Option<String>,
    /// 本次导入任务的开始时间。
    pub import_time: Option<String>,
    /// 本次导入任务的结束时间。
    pub finish_time: Option<String>,
}

/// `DescribeZonesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80713>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeZonesRequest {
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values 的上限为 20。该参数不填写时，返回当前 appid 下有权限的所有站点信息。详细的过滤条件如下： zone-name：按照站点名称进行过滤；
    /// zone-type：按照站点类型进行过滤。可选项： full：NS 接入类型； partial：CNAME 接入类型； partialComposite：无域名接入类型；
    /// dnsPodAccess：DNSPod 托管接入类型； pages：Pages 接入类型； ai：边缘推理接入类型。 zone-id：按照站点 ID 进行过滤，站点 ID
    /// 形如：zone-2noz78a8ev6k； status：按照站点状态进行过滤。可选项： active：NS 已切换； pending：NS 待切换； deleted：已删除。
    /// tag-key：按照标签键进行过滤； tag-value： 按照标签值进行过滤； alias-zone-name： 按照同名站点标识进行过滤。 模糊查询时支持过滤字段名为 zone-name
    /// 或 alias-zone-name。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
    /// 可根据该字段对返回结果进行排序，取值有： type：接入类型； area：加速区域； create-time：创建时间； zone-name：站点名称； use-time：最近使用时间；
    /// active-status：生效状态。 不填写时对返回结果默认按照 create-time 排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
    /// 排序方向，如果是字段值为数字，则根据数字大小排序；如果字段值为文本，则根据 ascill 码的大小排序。取值有： asc：从小到大排序； desc：从大到小排序。 不填写使用默认值 desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub direction: Option<String>,
}

/// `DescribeZonesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80713>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeZonesResponse {
    /// 符合条件的站点个数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 站点列表详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub zones: Vec<Zone>,
}

/// `ExportZoneConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/113230>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ExportZoneConfigRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 导出配置项的类型列表，不填表示导出所有类型的配置，当前支持的取值有：
    /// L7AccelerationConfig：表示导出七层加速配置，对应控制台「站点加速-全局加速配置」和「站点加速-规则引擎」。 WebSecurity：表示导出 Web 防护配置。
    /// AccelerationDomain：表示导出加速域名配置，对应控制台「域名服务-域名管理」和「域名服务-共享 CNAME 管理」。
    /// Origin：表示导出源站配置，对应控制台「源站配置-源站组」和「源站配置-负载均衡」。
    /// 需注意：后续支持导出的类型会随着迭代增加，导出所有类型时需要注意导出文件大小，建议使用时指定需要导出的配置类型，以便控制请求响应包负载大小。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub types: Option<Vec<String>>,
}

/// `ExportZoneConfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/113230>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExportZoneConfigResponse {
    /// 导出的配置的具体内容。以 JSON 格式返回，按照 UTF-8 方式进行编码。配置内容可参考下方示例。
    pub content: Option<String>,
}

/// 站点归属权校验——文件校验信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FileAscriptionInfo {
    /// 文件校验目录。
    pub identify_path: Option<String>,
    /// 文件校验内容。
    pub identify_content: Option<String>,
}

/// 站点验证信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Identification {
    /// 站点名称。
    pub zone_name: Option<String>,
    /// 验证子域名。验证站点时，该值为空。验证子域名是为具体子域名。
    pub domain: Option<String>,
    /// 验证状态，取值有： pending：验证中； finished：验证完成。
    pub status: Option<String>,
    /// 站点归属权校验：Dns校验信息。
    pub ascription: Option<AscriptionInfo>,
    /// 域名当前的 NS 记录。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub original_name_servers: Vec<String>,
    /// 站点归属权校验：文件校验信息。
    pub file_ascription: Option<FileAscriptionInfo>,
}

/// `IdentifyZoneRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80712>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct IdentifyZoneRequest {
    /// 站点名称。
    #[builder(into)]
    pub zone_name: String,
    /// 站点下的子域名。如果验证站点下的子域名，则传该值，否则为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain: Option<String>,
}

/// `IdentifyZoneResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80712>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IdentifyZoneResponse {
    /// 站点归属校验：Dns校验信息。
    pub ascription: Option<AscriptionInfo>,
    /// 站点归属权校验：文件校验信息。
    pub file_ascription: Option<FileAscriptionInfo>,
}

/// `ImportZoneConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/113229>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ImportZoneConfigRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 待导入的配置内容。要求采用 JSON 格式，按照 UTF-8
    /// 方式进行编码。配置内容可通过站点配置导出接口（ExportZoneConfig）获取。您可以单独导入「站点加速-全局加速配置」或「站点加速-规则引擎」，传入对应的字段即可，详情可以参考下方示例。
    /// 注意：ExportZoneConfig 导出的 AccelerationDomain（加速域名配置）、Origin（源站配置）暂不支持通过本接口导入，若 Content
    /// 中包含上述配置内容，将导致导入失败。
    #[builder(into)]
    pub content: String,
}

/// `ImportZoneConfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/113229>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportZoneConfigResponse {
    /// 表示该次导入配置的任务 Id，通过查询站点配置导入结果接口（DescribeZoneConfigImportResult）获取本次导入任务执行的结果。注意：导入任务 Id 仅支持查询最近 7
    /// 天的导入任务。
    pub task_id: Option<String>,
}

/// `ModifyZoneRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80709>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyZoneRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 站点接入方式，取值有： full：NS 接入； partial：CNAME 接入，如果站点当前是无域名接入，仅支持切换到 CNAME 接入； dnsPodAccess：DNSPod
    /// 托管接入，该接入模式要求您的域名已托管在 DNSPod 内。 不填写保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 自定义站点信息，以替代系统默认分配的名称服务器。不填写保持原有配置。当站点是无域名接入方式时不允许传此参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vanity_name_servers: Option<VanityNameServers>,
    /// 同名站点标识。限制输入数字、英文、"." 、"-" 和 "_"，长度 200 个字符以内。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alias_zone_name: Option<String>,
    /// 站点接入地域，取值有： global：全球； mainland：中国大陆； overseas：境外区域。 当站点是无域名接入方式时，不允许传此参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
    /// 站点名称。仅当站点由无域名接入方式切换到CNAME接入方式的场景下有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_name: Option<String>,
}

/// `ModifyZoneStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80707>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyZoneStatusRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 站点状态，取值有： false：开启站点； true：关闭站点。
    #[builder(into)]
    pub paused: bool,
}

/// NS 接入类型站点参数详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NSDetail {
    /// 是否开启 CNAME 加速，取值有： enabled：开启； disabled：关闭。
    pub cname_speed_up: Option<String>,
    /// 是否存在同名站点，取值有： 0：不存在同名站点； 1：已存在同名站点。
    pub is_fake: Option<i64>,
    /// 归属权验证信息。针对 NS 接入类型的站点，将当前的 NS 服务器切换至腾讯云 EdgeOne 指定的 NS 服务器，即视为通过归属权验证。详情请参考 [站点/域名归属权验证](https://cloud.tencent.com/document/product/1552/70789) 。
    pub ownership_verification: Option<OwnershipVerification>,
    /// 由 EdgeOne 检测到的站点当前正在使用的 NS 服务器列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub original_name_servers: Vec<String>,
    /// 腾讯云 EdgeOne 分配的 NS 服务器列表。需要将当前站点 NS 服务器指向该地址，站点才能生效。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub name_servers: Vec<String>,
    /// 用户自定义 NS 服务器域名信息。如果启用了自定义 NS 服务，需要在域名注册厂商内将 NS 指向该地址。
    pub vanity_name_servers: Option<VanityNameServers>,
    /// 用户自定义 NS 服务器对应的 IP 地址信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub vanity_name_servers_ips: Vec<VanityNameServersIps>,
}

/// 计费资源
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Resource {
    /// 资源 ID。
    pub id: Option<String>,
    /// 付费模式，取值有： 0：后付费。
    pub pay_mode: Option<i64>,
    /// 创建时间。
    pub create_time: Option<String>,
    /// 生效时间。
    pub enable_time: Option<String>,
    /// 失效时间。
    pub expire_time: Option<String>,
    /// 套餐状态，取值有： normal：正常； isolated：隔离； destroyed：销毁。
    pub status: Option<String>,
    /// 询价参数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sv: Vec<Sv>,
    /// 是否自动续费，取值有： 0：默认状态； 1：自动续费； 2：不自动续费。
    pub auto_renew_flag: Option<i64>,
    /// 套餐关联资源 ID。
    pub plan_id: Option<String>,
    /// 地域，取值有： mainland：中国大陆境内； overseas：中国大陆境外。 global：全球。
    pub area: Option<String>,
    /// 资源类型，取值有： plan：套餐类型； pay-as-you-go：后付费类型。 value-added：增值服务类型。
    pub group: Option<String>,
    /// 当前资源绑定的站点数量。
    pub zone_number: Option<i64>,
    /// 资源标记类型，取值有： vodeo：vodeo资源。
    pub r#type: Option<String>,
}

/// 询价参数
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Sv {
    /// 询价参数键。
    pub key: Option<String>,
    /// 询价参数值。
    pub value: Option<String>,
    /// 询价参数映射的配额，取值有： zone：站点数； custom-rule：自定义规则数； rate-limiting-rule：速率限制规则数；
    /// l4-proxy-instance：四层代理实例数。
    pub pack: Option<String>,
    /// 询价参数映射的四层代理实例Id。
    pub instance_id: Option<String>,
    /// 询价参数对应的防护等级。 取值有： cm_30G：中国大陆加速区域保底防护30Gbps； cm_60G：中国大陆加速区域保底防护60Gbps；
    /// cm_100G：中国大陆加速区域保底防护100Gbps； anycast_300G：全球加速区域（除中国大陆）Anycast联防300Gbps；
    /// anycast_unlimited：全球加速区域（除中国大陆）Anycast无上限全力防护；
    /// cm_30G_anycast_300G：中国大陆加速区域保底防护30Gbps，全球加速区域（除中国大陆）Anycast联防300Gbps；
    /// cm_30G_anycast_unlimited：中国大陆加速区域保底防护30Gbps，全球加速区域（除中国大陆）Anycast无上限全力防护；
    /// cm_60G_anycast_300G：中国大陆加速区域保底防护60Gbps，全球加速区域（除中国大陆）Anycast联防300Gbps；
    /// cm_60G_anycast_unlimited：中国大陆加速区域保底防护60Gbps，全球加速区域（除中国大陆）Anycast无上限全力防护；
    /// cm_100G_anycast_300G：中国大陆加速区域保底防护100Gbps，全球加速区域（除中国大陆）Anycast联防300Gbps；
    /// cm_100G_anycast_unlimited：中国大陆加速区域保底防护100Gbps，全球加速区域（除中国大陆）Anycast无上限全力防护。
    pub protection_specs: Option<String>,
}

/// 自定义 nameservers
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VanityNameServers {
    /// 自定义 ns 开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 自定义 ns 列表。
    #[builder(into)]
    pub servers: Option<Vec<String>>,
}

/// 自定义名字服务器 IP 信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VanityNameServersIps {
    /// 自定义名字服务器名称。
    pub name: Option<String>,
    /// 自定义名字服务器 IPv4 地址。
    #[serde(rename = "IPv4")]
    pub ipv4: Option<String>,
}

/// 站点详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Zone {
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 站点名称。
    pub zone_name: Option<String>,
    /// 同名站点标识。允许输入数字、英文、"." 、"-" 和 "_" 组合，长度 200 个字符以内。
    pub alias_zone_name: Option<String>,
    /// 站点加速区域，取值有： global：全球可用区； mainland：中国大陆可用区； overseas：全球可用区（不含中国大陆）。
    pub area: Option<String>,
    /// 站点接入类型，取值有： full：NS 接入类型； partial：CNAME 接入类型； noDomainAccess：无域名接入类型； dnsPodAccess：DNSPod
    /// 托管类型，该类型要求您的域名已托管在腾讯云 DNSPod； pages：Pages 类型； ai：边缘推理接入类型。
    pub r#type: Option<String>,
    /// 站点关联的标签。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 计费资源列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub resources: Vec<Resource>,
    /// NS 类型站点详情。仅当 Type = full 时返回值。
    pub ns_detail: Option<NSDetail>,
    /// CNAME 类型站点详情。仅当 Type = partial 时返回值。
    pub cname_detail: Option<CNAMEDetail>,
    /// DNSPod 托管类型站点详情。仅当 Type = dnsPodAccess 时返回值。
    pub dns_pod_detail: Option<DNSPodDetail>,
    /// 站点创建时间。
    pub created_on: Option<String>,
    /// 站点修改时间。
    pub modified_on: Option<String>,
    /// 站点状态，取值有： active：NS 已切换； pending：NS 未切换； moved：NS 已切走； deactivated：被封禁。 initializing：待绑定套餐。
    pub status: Option<String>,
    /// CNAME 接入状态，取值有： finished：站点已验证； pending：站点验证中。
    pub cname_status: Option<String>,
    /// 展示状态，取值有： active：已启用； inactive：未生效； paused：已停用。
    pub active_status: Option<String>,
    /// 锁定状态，取值有： enable：正常，允许进行修改操作； disable：锁定中，不允许进行修改操作； plan_migrate：套餐迁移中，不允许进行修改操作。
    pub lock_status: Option<String>,
    /// 站点是否关闭。
    pub paused: Option<bool>,
    /// 是否伪站点（该字段为历史保留字段，已不再维护，请根据站点类型参考对应字段），取值有： 0：非伪站点； 1：伪站点。
    pub is_fake: Option<i64>,
    /// 是否开启 CNAME 加速（该字段为历史保留字段，已不再维护，请根据站点类型参考对应字段），取值有： enabled：开启； disabled：关闭。
    pub cname_speed_up: Option<String>,
    /// 归属权验证信息。（该字段为历史保留字段，已不再维护，请根据站点类型参考对应字段）
    pub ownership_verification: Option<OwnershipVerification>,
    /// 站点当前使用的 NS 列表。（该字段为历史保留字段，已不再维护，请根据站点类型参考对应字段）
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub original_name_servers: Vec<String>,
    /// 腾讯云分配的 NS 列表。（该字段为历史保留字段，已不再维护，请根据站点类型参考对应字段）
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub name_servers: Vec<String>,
    /// 用户自定义 NS 信息。（该字段为历史保留字段，已不再维护，请根据站点类型参考对应字段）
    pub vanity_name_servers: Option<VanityNameServers>,
    /// 用户自定义 NS IP 信息。（该字段为历史保留字段，已不再维护，请根据站点类型参考对应字段）
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub vanity_name_servers_ips: Vec<VanityNameServersIps>,
    /// 版本管理配置组工作模式。站点各配置模块可按照配置组维度开启「版本管理模式」或「即时生效模式」，详情请参考 [版本管理](https://cloud.tencent.com/document/product/1552/113690)。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub work_mode_infos: Vec<ConfigGroupWorkModeInfo>,
}
