//! 站点加速配置相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateL7AccRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/115822>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateL7AccRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 规则内容。
    #[builder(into)]
    pub rules: Vec<RuleEngineItem>,
}

/// `CreateL7AccRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/115822>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateL7AccRulesResponse {
    /// 规则 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rule_ids: Vec<String>,
}

/// `DeleteL7AccRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/115821>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteL7AccRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 需要删除的规则 ID 列表。您可以通过 DescribeL7AccRules 获取 Ruleid。
    #[builder(into)]
    pub rule_ids: Vec<String>,
}

/// `DescribeAvailableCustomActionsForRuleEngineRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/137214>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAvailableCustomActionsForRuleEngineRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 过滤条件，多个条件为且关系，Filters.Values 的上限为 20。该参数不填写时，返回当前站点下所有可用的规则引擎定制配置。详细的过滤条件如下：
    /// action-id：按照定制配置唯一标识 ID 进行过滤； name：按照定制配置名称进行过滤。 模糊查询时仅支持过滤字段名为 name 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
    /// 分页查询限制数目。 取值范围：\[0, 1000\] 默认值：20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页偏移量。 默认值：0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 排序字段，取值有： action-id：按照定制配置唯一标识 ID 排序； create-time：按照定制配置创建时间排序。 默认值： action-id 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<String>,
    /// 排序方式，取值有： asc：升序排序； desc：降序排序。 默认值：desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_order: Option<String>,
}

/// `DescribeAvailableCustomActionsForRuleEngineResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/137214>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAvailableCustomActionsForRuleEngineResponse {
    /// 符合条件的规则引擎定制配置的总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 符合条件的规则引擎定制配置的列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub custom_action_set: Vec<RuleEngineCustomAction>,
}

/// `DescribeL7AccRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/115820>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeL7AccRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 过滤条件，Filters.Values 的上限为 20，不填写此参数时默认按顺序返回站点下的规则。详细的过滤条件如下： rule-id：按照规则 ID 进行过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页查询限制数目，默认值：20，上限：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeL7AccRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/115820>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeL7AccRulesResponse {
    /// 规则总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 规则列表，规则按照从上到下的顺序执行，详情参考[规则生效优先级](https://cloud.tencent.com/document/product/1552/70901#.E4.BC.98.E5.85.88.E7.BA.A7)。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rules: Vec<RuleEngineItem>,
}

/// `DescribeL7AccSettingRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/115819>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeL7AccSettingRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeL7AccSettingResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/115819>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeL7AccSettingResponse {
    /// 站点加速全局配置。
    pub zone_setting: Option<ZoneConfigParameters>,
}

/// `DescribeZoneCustomVariablesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/138549>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeZoneCustomVariablesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeZoneCustomVariablesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/138549>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeZoneCustomVariablesResponse {
    /// 站点级自定义变量列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub custom_variables: Vec<CustomVariable>,
    /// 站点级自定义变量运算规则。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub custom_variable_operations: Vec<CustomVariableOperation>,
}

/// `ModifyL7AccRulePriorityRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/117133>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyL7AccRulePriorityRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 站点 ID 下完整的规则 ID 列表，规则 ID 列表可以通过 [查询七层加速规则](https://cloud.tencent.com/document/product/1552/115820) 获取，最终优先级顺序将调整成规则 ID 列表的顺序，从前往后依次执行。
    #[builder(into)]
    pub rule_ids: Vec<String>,
}

/// `ModifyL7AccRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/115818>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyL7AccRuleRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 需要修改的规则。您可以先通过 DescribeL7AccRules 接口来获取需要修改的规则的 Ruleid，然后传入修改后的规则内容，原规则内容会被覆盖式更新。
    #[builder(into)]
    pub rule: RuleEngineItem,
}

/// `ModifyL7AccSettingRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/115817>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyL7AccSettingRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 站点加速全局配置，该参数中的配置会对站点下的所有域名生效。您只需直接修改所需的配置，未传入的其他配置将保持原有状态。
    #[builder(into)]
    pub zone_config: ZoneConfig,
}

/// `ModifyZoneCustomVariablesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/138548>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyZoneCustomVariablesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 站点级自定义变量列表。CustomVariable.Name 需要使用 user.zone. 作为前缀。变量按照数组顺序依次初始化，InitialValue
    /// 仅支持引用位于当前变量之前的变量，不支持引用当前变量自身或位于当前变量之后的变量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_variables: Option<Vec<CustomVariable>>,
    /// 站点级自定义变量运算规则。运算中支持引用已定义的站点级自定义变量。此列表当前只支持填写一项规则，多填无效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_variable_operations: Option<Vec<CustomVariableOperation>>,
}

/// 规则引擎操作定制配置。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleEngineCustomAction {
    /// 定制配置唯一 ID。
    pub action_id: Option<String>,
    /// 定制配置名称。
    pub name: Option<String>,
    /// 定制配置描述。
    pub description: Option<String>,
    /// 定制配置参数定义列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub parameters: Vec<RuleEngineCustomActionParameterSchema>,
    /// 定制配置支持的匹配条件。 支持匹配条件参考官方文档 通用参考-配置语法-变量 。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub supported_conditions: Vec<String>,
}

/// 规则引擎操作定制配置参数结构定义。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleEngineCustomActionParameterSchema {
    /// 参数字段名称。
    pub name: Option<String>,
    /// 参数字段类型，取值有： Boolean：布尔； Integer：整型； Float：浮点型； String：字符串； ArrayOfInteger：整型数组；
    /// ArrayOfFloat：浮点型数组； ArrayOfString：字符串数组。
    pub value_type: Option<String>,
    /// 参数字段描述。
    pub description: Option<String>,
    /// 参数字段默认值。
    pub default: Option<String>,
    /// 参数字段单位。
    pub unit: Option<String>,
    /// 参数字段是否必填。 默认值：false 若填充，则适用于所有参数字段类型校验；若不填充则不校验。
    pub required: Option<bool>,
    /// 参数字段最小值。 若填充，适用于整数、浮点数、整数数组、浮点数数组类型参数的数值校验；若不填充则不校验。
    pub min_value: Option<f64>,
    /// 参数字段最大值。 若填充，适用于整数、浮点数、整数数组、浮点数数组类型参数的数值校验；若不填充则不校验。
    pub max_value: Option<f64>,
    /// 参数字段最小长度。 若填充，适用于字符串、字符串数组类型参数的数值校验；若不填充则不校验。
    pub min_length: Option<i64>,
    /// 参数字段最大长度。 若填充，适用于字符串、字符串数组类型参数的数值校验；若不填充则不校验。
    pub max_length: Option<i64>,
    /// 参数字段最小项数。 若填充，适用于各类数组类型参数的数值校验；若不填充则不校验。
    pub min_items: Option<i64>,
    /// 参数字段最大项数。 若填充，适用于各类数组类型参数的数值校验；若不填充则不校验。
    pub max_items: Option<i64>,
    /// 参数字段项是否唯一。 默认值：false 若填充，适用于各类数组类型参数的数值校验；若不填充则不校验。
    pub unique_items: Option<bool>,
    /// 参数字段允许的格式。 若填充，需要校验字符串或者字符串数组内容合适；若不填充则不校验。
    pub allowed_pattern: Option<String>,
    /// 参数字段允许的取值，若为空则不校验。 若本参数填充，则说明对应参数为枚举类型，仅允许填充本参数数组中的值；若不填充则不校验。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub allowed_values: Vec<String>,
    /// 参数字段最小步长。若填充，适用于浮点型和浮点型数组类型参数的数值校验；若不填充则不校验。
    pub multiple_of: Option<String>,
}

/// 规则引擎规则详情。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleEngineItem {
    /// 规则状态。取值有： enable: 启用； disable: 未启用。
    #[builder(into)]
    pub status: Option<String>,
    /// 规则 ID。规则的唯一性标识，当调用 ModifyL7AccRule 时，该参数必填。
    #[builder(into)]
    pub rule_id: Option<String>,
    /// 规则名称。名称长度限制不超过 255 个字符。
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 规则注释。可以填写多个注释。
    #[builder(into)]
    pub description: Option<Vec<String>>,
    /// 规则级自定义变量列表。CustomVariable.Name 需要使用 user.rule. 作为前缀。变量按照数组顺序依次初始化，InitialValue
    /// 支持引用站点级自定义变量，以及位于当前变量之前的规则级自定义变量，不支持引用当前变量自身或位于其后的规则级自定义变量。站点级自定义变量可通过
    /// DescribeZoneCustomVariables 接口查询。当 Branches 为空时 CustomVariable 不允许填写，填写无效。
    #[builder(into)]
    pub custom_variables: Option<Vec<CustomVariable>>,
    /// 规则级自定义变量运算详情。运算中支持引用站点级自定义变量和当前规则已定义的规则级自定义变量。站点级自定义变量可通过 DescribeZoneCustomVariables
    /// 接口查询。此列表当前只支持填写一项规则，多填无效。当 Branches 为空时 CustomVariableOperations 不允许填写，填写无效。
    #[builder(into)]
    pub custom_variable_operations: Option<Vec<CustomVariableOperation>>,
    /// 子规则分支。此列表当前只支持填写一项规则，多填无效。
    #[builder(into)]
    pub branches: Option<Vec<RuleBranch>>,
    /// 规则优先级。仅作为出参使用。
    #[builder(into)]
    pub rule_priority: Option<i64>,
}

/// 站点配置相关信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ZoneConfigParameters {
    /// 站点名称。
    pub zone_name: Option<String>,
    /// 站点配置信息。
    pub zone_config: Option<ZoneConfig>,
}
