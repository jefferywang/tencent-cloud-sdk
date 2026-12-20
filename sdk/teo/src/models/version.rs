//! 版本管理相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 地区策略配置。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConfigGroupFunctionRegionSelection {
    /// 指定执行的函数，取值为函数在站点内的唯一标识。当 TriggerType 为 direct 时生效。
    pub function: Option<String>,
    /// 国家/地区列表。示例值：CN：中国，CN.GD：中国广东。取值请参考： 国家/地区及对应代码枚举 。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub regions: Vec<String>,
}

/// 边缘函数触发规则。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConfigGroupFunctionTrigger {
    /// 匹配条件。
    pub condition: Option<String>,
    /// 函数选择配置类型： 枚举值： direct： 直接指定执行函数 weight： 基于权重比选择函数 region： 基于客户端 IP 的国家/地区选择函数
    pub trigger_type: Option<String>,
    /// 指定执行的函数，取值为函数在站点内的唯一标识。当 TriggerType 为 direct 时生效。
    pub function: Option<String>,
    /// 基于客户端 IP 国家/地区的函数选择配置。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub region_mapping_selections: Vec<ConfigGroupFunctionRegionSelection>,
    /// 基于权重的函数选择配置。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub weighted_selections: Vec<ConfigGroupFunctionWeightedSelection>,
    /// 规则描述。
    pub remark: Option<String>,
}

/// 权重策略配置。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConfigGroupFunctionWeightedSelection {
    /// 指定执行的函数，取值为函数在站点内的唯一标识。当 TriggerType 为 direct 时生效。
    pub function: Option<String>,
    /// 选中权重。取值范围0-100，所有的权重之和需要为100。 选中概率计算方式为： weight/100。例如设置了两个函数 A 和 B ，其中 A 的权重为30，那么 B
    /// 的权重必须为70，最终选中 A 的概率为30%，选中 B 的概率为70%。
    pub weight: Option<u64>,
}

/// 七层加速规则，执行顺序由数组顺序决定。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConfigGroupRuleEngineItem {
    /// 规则名称。名称长度限制不超过 255 个字符。
    pub rule_name: Option<String>,
    /// 规则注释。可以填写多个注释。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub description: Vec<String>,
    /// 子规则分支。此列表当前只支持填写一项规则，多填无效。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub branches: Vec<RuleBranch>,
}

/// 配置组版本信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConfigGroupVersionInfo {
    /// 配置组版本 ID，创建配置组版本时 EdgeOne 分配的唯一资源 ID。 参数格式：ver-2kplomhisdcb 取值参考： CreateConfigGroupVersion 返回值
    /// VersionId DescribeConfigGroupVersions 返回值 ConfigGroupVersionInfos
    #[builder(into)]
    pub version_id: Option<String>,
    /// 配置组版本号。该参数仅作展示使用，配置组每创建一次新版本，该版本号自增加一，初始版本的版本号为 "0"。 取值参考： DescribeConfigGroupVersions 返回值
    /// ConfigGroupVersionInfos
    #[builder(into)]
    pub version_number: Option<String>,
    /// 配置组版本所基于的来源版本 ID，在创建配置组版本时进行指定来源版本 ID，新版本将在该来源版本的配置基础上派生创建。 参数格式：ver-2kplomhisdcb 取值参考：
    /// CreateConfigGroupVersion 返回值 VersionId DescribeConfigGroupVersions 返回值 ConfigGroupVersionInfos
    #[builder(into)]
    pub source_version: Option<String>,
    /// 版本归属的配置组类型。 枚举值： l7_acceleration： 七层加速配置组 edge_functions： 边缘函数配置组 web_security： Web 防护配置组
    #[builder(into)]
    pub group_type: Option<String>,
    /// 版本归属的配置组 ID。 参数格式：cg-2kplomhisdcb
    #[builder(into)]
    pub group_id: Option<String>,
    /// 版本描述。
    #[builder(into)]
    pub description: Option<String>,
    /// 版本生效状态。 枚举值： creating： 版本创建中 inactive： 版本未生效 active： 版本已生效
    #[builder(into)]
    pub status: Option<String>,
    /// 版本创建时间。时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    #[builder(into)]
    pub create_time: Option<String>,
}

/// `CreateConfigGroupVersionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101867>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateConfigGroupVersionRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 待新建版本的配置组 ID。您可以通过查询环境信息接口（DescribeEnvironments）获取完整的环境信息，环境信息中包含了每个配置组类型的配置组 ID。 取值参考：
    /// DescribeEnvironments 返回值 EnvInfos
    #[builder(into)]
    pub group_id: String,
    /// 待导入的配置内容。要求采用 JSON 格式，按照 UTF-8 方式进行编码。配置文件内容可参考下方示例和 配置组语法说明 。
    #[builder(into)]
    pub content: String,
    /// 版本描述，可输入最大长度为 50 个字符，可以通过本字段填写该版本的使用场景等。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 新版本所基于的来源版本 ID。新版本将在该来源版本的配置基础上派生创建。该字段可选，未传入时默认采用当前生产环境正在生效的版本作为来源版本。 取值参考：
    /// CreateConfigGroupVersion 返回值 VersionId DescribeConfigGroupVersions 返回值 ConfigGroupVersionInfos
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_version: Option<String>,
}

/// `CreateConfigGroupVersionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101867>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateConfigGroupVersionResponse {
    /// 版本 ID。
    pub version_id: Option<String>,
}

/// `DeployConfigGroupVersionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101866>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeployConfigGroupVersionRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 环境 ID。请填写版本需要发布到的环境 ID。
    #[builder(into)]
    pub env_id: String,
    /// 需要发布的版本信息。可以同时变更多个不同配置组的版本，每个配置组一次仅支持变更一个版本。
    #[builder(into)]
    pub config_group_version_infos: Vec<ConfigGroupVersionInfo>,
    /// 变更说明。用于描述此次变更的内容、原因，最大支持 100 个字符。
    #[builder(into)]
    pub description: String,
}

/// `DeployConfigGroupVersionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101866>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployConfigGroupVersionResponse {
    /// 发布记录 ID。
    pub record_id: Option<String>,
}

/// 配置组版本发布记录详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployRecord {
    /// 发布版本的详细信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub config_group_version_infos: Vec<ConfigGroupVersionInfo>,
    /// 发布时间。时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub deploy_time: Option<String>,
    /// 发布状态，取值有： deploying ：发布中； failure ：发布失败； success： 发布成功。
    pub status: Option<String>,
    /// 发布结果信息。
    pub message: Option<String>,
    /// 发布记录 ID。
    pub record_id: Option<String>,
    /// 变更说明。
    pub description: Option<String>,
}

/// `DescribeConfigGroupVersionDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101865>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConfigGroupVersionDetailRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 版本 ID。
    #[builder(into)]
    pub version_id: String,
}

/// `DescribeConfigGroupVersionDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101865>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConfigGroupVersionDetailResponse {
    /// 版本信息。
    pub config_group_version_info: Option<ConfigGroupVersionInfo>,
    /// 版本文件的内容。以 JSON 格式返回。
    pub content: Option<String>,
}

/// `DescribeConfigGroupVersionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101864>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConfigGroupVersionsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 配置组 ID。
    #[builder(into)]
    pub group_id: String,
    /// 过滤条件，Filters.Values 的上限为 20，该参数不填写时，返回所选配置组下的所有版本信息。详细的过滤条件如下： version-id：按照版本 ID 进行过滤；
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
    /// 分页查询偏移量。默认值为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeConfigGroupVersionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101864>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConfigGroupVersionsResponse {
    /// 版本总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 版本信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub config_group_version_infos: Vec<ConfigGroupVersionInfo>,
}

/// `DescribeDeployHistoryRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101863>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDeployHistoryRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 环境 ID。
    #[builder(into)]
    pub env_id: String,
    /// 过滤条件，Filters.Values 的上限为 20，详细的过滤条件如下： record-id：按照发布记录 ID 进行过滤进行过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
}

/// `DescribeDeployHistoryResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101863>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDeployHistoryResponse {
    /// 发布记录总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 发布记录详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub records: Vec<DeployRecord>,
}

/// `DescribeEnvironmentsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101862>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEnvironmentsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeEnvironmentsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/101862>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEnvironmentsResponse {
    /// 环境总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 环境列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub env_infos: Vec<EnvInfo>,
}

/// `DummyParseZoneFullConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/135905>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DummyParseZoneFullConfigRequest {}

/// `DummyParseZoneFullConfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/135905>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DummyParseZoneFullConfigResponse {
    /// 站点完整配置结构。
    pub zone_full_config: Option<ZoneFullConfig>,
}

/// 环境信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EnvInfo {
    /// 环境 ID。
    pub env_id: Option<String>,
    /// 环境类型，取值有： production: 生产环境； staging: 测试环境。
    pub env_type: Option<String>,
    /// 环境状态，取值有： creating：创建中； running：稳定运行中，可进行版本变更； version_deploying：版本部署中，不能进行新的变更。
    pub status: Option<String>,
    /// 当前环境的配置生效范围： 当 EnvType 取值为 production 时，该参数值为 \["ALL"\]，代表全网生效； 当 EnvType 取值为 staging 时，会返回测试节点
    /// IP，可用于绑定 host 测试。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub scope: Vec<String>,
    /// 当前环境中各配置组实际生效的版本，根据 Status 的取值有以下两种情况： 当 Status 取值为 version_deploying
    /// 时，本字段返回的值为执行变更动作之前生效的版本，即新版本部署期间，实际生效的版本为执行变更动作之前的版本； 当 Status 取值为 running 时，本字段返回的值即为当前实际生效的版本。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub current_config_group_version_infos: Vec<ConfigGroupVersionInfo>,
    /// 创建时间。时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub create_time: Option<String>,
    /// 更新时间。时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub update_time: Option<String>,
}

/// 域名级策略。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostPolicy {
    /// 站点级策略，针对站点下所有域名生效的策略，详情见 站点级策略。
    pub host: Option<String>,
    /// 当前域名使用的策略类型。取值有： ZoneDefault：使用站点级策略，即 ZoneDefaultPolicy 中定义的策略配置。 Custom：使用域名级策略。使用该选项时，必须同时配置
    /// Policy 字段，指定详细策略配置。 Template：使用策略模板。使用该选项时，必须同时配置 TemplateId 字段，指定当前域名使用的策略模板。
    pub policy_type: Option<String>,
    /// 可选。当 PolicyType 为 Custom 时，该字段为当前域名的详细策略配置，对当前域名生效。
    pub policy: Option<SecurityPolicy>,
    /// 可选。当 PolicyType 为 Template 时，该字段用于指定当前域名所使用的策略模板的 Id。
    pub template_id: Option<String>,
}

/// `ModifyZoneWorkModeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/127806>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyZoneWorkModeRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 版本管理配置组工作模式。站点各配置模块可按照配置组维度开启「版本管理模式」或「即时生效模式」，详情请参考 [版本管理](https://cloud.tencent.com/document/product/1552/113690)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub work_mode_infos: Option<Vec<ConfigGroupWorkModeInfo>>,
}

/// 序列化的安全结构
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WebSecurity {
    /// 站点级策略的配置详情。
    pub zone_default_policy: Option<SecurityPolicy>,
    /// 域名级策略的配置详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub host_policy: Vec<HostPolicy>,
    /// 策略模板的配置详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub templates: Vec<WebSecurityTemplates>,
}

/// 模板的安全配置。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WebSecurityTemplates {
    /// 策略模板的 ID
    pub template_id: Option<String>,
    /// 策略模板名称。由中文、英文、数字和下划线组成，不能以下划线开头，且长度不能超过 32 个字符。
    pub template_name: Option<String>,
    /// 策略模板的策略配置，配置对所有关联了该策略模板的域名生效。
    pub policy: Option<SecurityPolicy>,
}

/// 站点级自定义变量配置，包括变量定义和变量运算。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ZoneCustomVariables {
    /// 站点级自定义变量列表。CustomVariable.Name 需要使用 user.zone. 作为前缀。变量按照数组顺序依次初始化，InitialValue
    /// 仅支持引用位于当前变量之前的变量，不支持引用当前变量自身或位于当前变量之后的变量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub custom_variables: Vec<CustomVariable>,
    /// 站点级自定义变量运算规则。运算中支持引用已定义的站点级自定义变量。此列表当前只支持填写一项规则，多填无效。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub custom_variable_operations: Vec<CustomVariableOperation>,
}

/// 站点完整配置结构。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ZoneFullConfig {
    /// 语法版本，当前默认为 1.0，输入其他值将会报错。
    pub format_version: Option<String>,
    /// 站点级配置，包含「站点加速」中所有配置项，且所有项均为必选，否则配置无效。
    pub zone_config: Option<ZoneConfig>,
    /// 站点级自定义变量配置，包括变量定义和变量运算。
    pub zone_custom_variables: Option<ZoneCustomVariables>,
    /// 规则级配置，包含「规则引擎」中所有规则，且数组可为空，表示不启用任何规则。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rules: Vec<ConfigGroupRuleEngineItem>,
    /// Web 安全防护配置，对应控制台中「安全防护 – Web 防护」里支持的功能。
    pub web_security: Option<WebSecurity>,
    /// 边缘函数触发规则配置，包含触发「边缘函数」中所有规则，且数组可为空，表示不启用任何规则。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub function_triggers: Vec<ConfigGroupFunctionTrigger>,
}
