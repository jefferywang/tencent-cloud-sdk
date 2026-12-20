//! 边缘函数相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateFunctionReplicaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/132393>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateFunctionReplicaRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数 ID。
    #[builder(into)]
    pub function_id: String,
    /// 边缘函数副本名称。限制可输入 1-50 个字符，允许的字符为a-z、0-9、-，且-不能单独注册或连续使用，不能放在开头或结尾。同一 FunctionId 下副本名称需唯一。
    #[builder(into)]
    pub replica_name: String,
    /// 边缘函数副本内容，当前仅支持 JavaScript 代码，最大支持 5MB。
    #[builder(into)]
    pub content: String,
    /// 边缘函数副本描述。最大支持 50 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}

/// `CreateFunctionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111389>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateFunctionRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数名称，只能包含小写字母、数字、连字符，以数字或字母开头，以数字或字母结尾，最大支持 30 个字符。
    #[builder(into)]
    pub name: String,
    /// 函数内容，当前仅支持 JavaScript 代码，最大支持 5MB 大小。
    #[builder(into)]
    pub content: String,
    /// 函数描述，最大支持 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}

/// `CreateFunctionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111389>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateFunctionResponse {
    /// 函数 ID。
    pub function_id: Option<String>,
}

/// `CreateFunctionRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111388>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateFunctionRuleRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 规则条件列表，相同触发规则的不同条件匹配项之间为或关系。
    #[builder(into)]
    pub function_rule_conditions: Vec<FunctionRuleCondition>,
    /// 函数选择配置类型： direct：直接指定执行函数； weight：基于权重比选择函数； region：基于客户端 IP 的国家/地区选择函数。 不填时默认为 direct 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub trigger_type: Option<String>,
    /// 指定执行的函数 ID。当 TriggerType 为 direct 或 TriggerType 不填时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub function_id: Option<String>,
    /// 基于客户端 IP 国家/地区的函数选择配置，当 TriggerType 为 region 时生效且 RegionMappingSelections
    /// 必填。RegionMappingSelections 中至少包含一项 Regions 为 Default 的配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub region_mapping_selections: Option<Vec<FunctionRegionSelection>>,
    /// 基于权重的函数选择配置，当 TriggerType 为 weight 时生效且 WeightedSelections 必填。WeightedSelections 中的所有权重之和需要为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub weighted_selections: Option<Vec<FunctionWeightedSelection>>,
    /// 规则描述，最大支持 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}

/// `CreateFunctionRuleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111388>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateFunctionRuleResponse {
    /// 规则 ID。
    pub rule_id: Option<String>,
}

/// `DeleteFunctionReplicaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/132392>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteFunctionReplicaRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数 ID。
    #[builder(into)]
    pub function_id: String,
    /// 需要删除的函数的副本名称。支持以列表的形式传入。
    #[builder(into)]
    pub replica_names: Vec<String>,
}

/// `DeleteFunctionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111387>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteFunctionRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数 ID。
    #[builder(into)]
    pub function_id: String,
}

/// `DeleteFunctionRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111386>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteFunctionRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 规则 ID 列表。
    #[builder(into)]
    pub rule_ids: Vec<String>,
}

/// `DescribeFunctionComponentBindingsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130180>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFunctionComponentBindingsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数 ID。
    #[builder(into)]
    pub function_id: String,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values 的上限为 20。详细的过滤条件如下： name：按照绑定的变量名进行过滤，支持模糊查询； type：按照绑定类型进行过滤，不支持模糊查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
}

/// `DescribeFunctionComponentBindingsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130180>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFunctionComponentBindingsResponse {
    /// 符合条件的函数绑定总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 函数组件绑定列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub function_component_bindings: Vec<FunctionComponentBinding>,
}

/// `DescribeFunctionReplicasRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/132391>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFunctionReplicasRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数 ID。
    #[builder(into)]
    pub function_id: String,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：200。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 排序依据，取值有： created-on：创建时间。 默认根据 created-on 属性排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<String>,
    /// 列表排序方式，取值有： asc：升序排列； desc：降序排列。 默认值为 asc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_order: Option<String>,
    /// 过滤条件，Filters.Values 的上限为 20。该参数不填写时，返回函数 ID 下全部函数副本。详细的过滤条件如下： replica-name：按照函数副本名称进行过滤，支持模糊查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
}

/// `DescribeFunctionReplicasResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/132391>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFunctionReplicasResponse {
    /// 边缘函数副本总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 边缘函数副本列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub function_replicas: Vec<FunctionReplica>,
}

/// `DescribeFunctionRulesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111385>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFunctionRulesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 过滤条件列表，多个条件为且关系，Filters.Values 的上限为 20。详细的过滤条件如下： rule-id：按照【规则 ID】进行精确匹配。 function-id：按照【函数
    /// ID】进行精确匹配。 remark：按照【规则描述】进行模糊匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeFunctionRulesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111385>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFunctionRulesResponse {
    /// 规则详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub function_rules: Vec<FunctionRule>,
}

/// `DescribeFunctionRuntimeEnvironmentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111384>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFunctionRuntimeEnvironmentRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数 ID。
    #[builder(into)]
    pub function_id: String,
}

/// `DescribeFunctionRuntimeEnvironmentResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111384>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFunctionRuntimeEnvironmentResponse {
    /// 环境变量列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub environment_variables: Vec<FunctionEnvironmentVariable>,
}

/// `DescribeFunctionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111383>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFunctionsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 按照函数 ID 列表过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub function_ids: Option<Vec<String>>,
    /// 过滤条件列表，多个条件为且关系，Filters.Values 的上限为 20。详细的过滤条件如下： name：按照【函数名称】进行模糊匹配。 remark：按照【函数描述】进行模糊匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：200。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeFunctionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111383>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFunctionsResponse {
    /// 符合查询条件的函数总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 符合查询条件的所有函数信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub functions: Vec<Function>,
}

/// 边缘函数详情
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Function {
    /// 函数 ID。
    pub function_id: Option<String>,
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 函数名字。
    pub name: Option<String>,
    /// 函数描述。
    pub remark: Option<String>,
    /// 函数内容。
    pub content: Option<String>,
    /// 函数默认域名。
    pub domain: Option<String>,
    /// 边缘函数默认域名因合规问题产生的地区访问限制列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domain_compliance_restrictions: Vec<ComplianceRestriction>,
    /// 创建时间。时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub create_time: Option<String>,
    /// 修改时间。时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub update_time: Option<String>,
}

/// 边缘函数组件绑定配置，用于建立边缘函数与组件（如 KV 命名空间）的关联关系。通过绑定配置，边缘函数代码可在运行时通过指定的变量名访问绑定的资源。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FunctionComponentBinding {
    /// 绑定的组件类型。取值有： kv_namespace：KV 命名空间。
    pub r#type: Option<String>,
    /// 用于绑定的变量名。限制 1-50 个字符，允许的字符为字母、数字和下划线，其中数字不能在开头。在边缘函数代码中通过该变量名访问绑定的组件。根据 Type 的取值不同，使用方式如下： 当
    /// Type 为 kv_namespace 时：在代码中可通过该变量名访问 KV 命名空间，例如设置为 "MY_KV" 时，可通过 MY_KV.get("key") 进行读写操作。
    #[builder(into)]
    pub variable_name: Option<String>,
    /// KV 命名空间配置参数。用于指定绑定的 KV 命名空间详情。当 Type 为 kv_namespace 时，此字段必填。
    #[builder(into)]
    pub kv_namespace_parameters: Option<KVNamespaceParameters>,
}

/// 边缘函数环境变量
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FunctionEnvironmentVariable {
    /// 变量的名称，限制只能包含大小写字母、数字，特殊字符仅支持 @ . – _ ，最大 64 个字节，不支持重复。
    #[builder(into)]
    pub key: Option<String>,
    /// 变量的值，限制最大 5000 字节，默认值为空。
    #[builder(into)]
    pub value: Option<String>,
    /// 变量的类型，取值有： string：字符串类型； json：json 对象类型。 secret：密钥类型。 默认值为：string。
    pub r#type: Option<String>,
}

/// 地区策略配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FunctionRegionSelection {
    /// 函数 ID 。
    #[builder(into)]
    pub function_id: Option<String>,
    /// 国家/地区列表。示例值：CN：中国，CN.GD：中国广东。取值请参考：[国家/地区及对应代码枚举](https://cloud.tencent.com/document/product/1552/112542)。
    #[builder(into)]
    pub regions: Option<Vec<String>>,
}

/// 边缘函数副本。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FunctionReplica {
    /// 函数 ID。
    pub function_id: Option<String>,
    /// 边缘函数副本名称。
    pub replica_name: Option<String>,
    /// 边缘函数副本内容。格式为 JavaScript 代码。
    pub content: Option<String>,
    /// 边缘函数副本描述。
    pub remark: Option<String>,
    /// 边缘函数副本创建时间。
    pub created_on: Option<String>,
    /// 边缘函数副本更新时间。
    pub modified_on: Option<String>,
}

/// 边缘函数触发规则。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FunctionRule {
    /// 规则ID。
    pub rule_id: Option<String>,
    /// 规则条件列表，列表项之间为或关系。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub function_rule_conditions: Vec<FunctionRuleCondition>,
    /// 函数选择配置类型： direct：直接指定执行函数； weight：基于权重比选择函数； region：基于客户端 IP 的国家/地区选择函数。
    pub trigger_type: Option<String>,
    /// 指定执行的函数 ID。当 TriggerType 为 direct 时有效。
    pub function_id: Option<String>,
    /// 指定执行的函数名称。
    pub function_name: Option<String>,
    /// 基于客户端 IP 国家/地区的函数选择配置。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub region_mapping_selections: Vec<FunctionRegionSelection>,
    /// 基于权重的函数选择配置。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub weighted_selections: Vec<FunctionWeightedSelection>,
    /// 函数触发规则优先级，数值越大，优先级越高。
    pub priority: Option<i64>,
    /// 规则描述。
    pub remark: Option<String>,
    /// 创建时间。时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub create_time: Option<String>,
    /// 更新时间。时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub update_time: Option<String>,
}

/// 边缘函数触发规则条件。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FunctionRuleCondition {
    /// 边缘函数触发规则条件，该列表内所有项全部满足即判断该条件满足。
    #[builder(into)]
    pub rule_conditions: Option<Vec<RuleCondition>>,
}

/// 权重策略配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FunctionWeightedSelection {
    /// 函数 ID 。
    #[builder(into)]
    pub function_id: Option<String>,
    /// 选中权重。取值范围0-100，所有的权重之和需要为100。 选中概率计算方式为： weight/100。例如设置了两个函数 A 和 B ，其中 A 的权重为30，那么 B
    /// 的权重必须为70，最终选中 A 的概率为30%，选中 B 的概率为70%。
    #[builder(into)]
    pub weight: Option<u64>,
}

/// `HandleFunctionRuntimeEnvironmentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111382>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct HandleFunctionRuntimeEnvironmentRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数 ID。
    #[builder(into)]
    pub function_id: String,
    /// 操作类型，取值有： setEnvironmentVariable：设置环境变量，当环境变量存在时为修改行为，否则为添加行为；
    /// deleteEnvironmentVariable：删除环境变量变量； clearEnvironmentVariable：清空环境变量变量；
    /// resetEnvironmentVariable：重置环境变量变量。
    #[builder(into)]
    pub operation: String,
    /// 环境变量列表，函数运行环境最多支持 64 个变量。当 Operation 取值为
    /// setEnvironmentVariable、deleteEnvironmentVariable、resetEnvironmentVariable 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub environment_variables: Option<Vec<FunctionEnvironmentVariable>>,
}

/// 边缘函数绑定 KV 命名空间时所需的详细配置参数，用于指定绑定的命名空间来源。通过此配置，边缘函数可操作指定站点下的 KV 命名空间。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KVNamespaceParameters {
    /// KV 命名空间所属的站点 ID。指定要绑定的 KV 命名空间所在的站点，支持跨站点绑定。
    #[builder(into)]
    pub zone_id: Option<String>,
    /// KV 命名空间名称。指定要绑定的具体命名空间，可通过 DescribeKVNamespace 接口获取站点下的命名空间列表。
    #[builder(into)]
    pub namespace: Option<String>,
}

/// `ModifyFunctionComponentBindingsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130179>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyFunctionComponentBindingsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数 ID。
    #[builder(into)]
    pub function_id: String,
    /// 操作类型，取值有： bind：绑定组件； bind-override：绑定组件。若绑定已存在则为重绑定行为，否则为绑定行为； unbind：解绑组件；
    /// rebind：重置绑定关系。清空所有现有绑定，并设置为传入的绑定列表。若传入空列表，则清空所有绑定。
    #[builder(into)]
    pub operation: String,
    /// 操作的函数组件绑定列表。当 Operation 为 rebind 且传入空列表时，表示清空所有绑定。
    #[builder(into)]
    pub function_component_bindings: Vec<FunctionComponentBinding>,
}

/// `ModifyFunctionReplicaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/132390>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyFunctionReplicaRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数 ID。
    #[builder(into)]
    pub function_id: String,
    /// 需要修改的边缘函数副本名称。
    #[builder(into)]
    pub replica_name: String,
    /// 边缘函数副本内容，当前仅支持 JavaScript 代码，最大支持 5MB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<String>,
    /// 边缘函数副本描述。最大支持 50 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}

/// `ModifyFunctionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111381>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyFunctionRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 函数 ID。
    #[builder(into)]
    pub function_id: String,
    /// 函数描述，最大支持 60 个字符，不填写保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 函数内容，当前仅支持 JavaScript 代码，最大支持 5MB 大小，不填写保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<String>,
}

/// `ModifyFunctionRulePriorityRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111379>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyFunctionRulePriorityRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 规则 ID 列表，必须填入调整优先级后的所有规则 ID，多条规则执行顺序依次从上往下，不填写保持原优先级顺序。
    #[builder(into)]
    pub rule_ids: Vec<String>,
}

/// `ModifyFunctionRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/111380>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyFunctionRuleRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 规则 ID。您可以先通过 DescribeFunctionRules 接口来获取需要修改的规则的 RuleId，然后传入修改后的规则内容，原规则内容会被覆盖式更新。
    #[builder(into)]
    pub rule_id: String,
    /// 规则条件列表，相同触发规则的不同条件匹配项之间为或关系，不填写保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub function_rule_conditions: Option<Vec<FunctionRuleCondition>>,
    /// 函数选择配置类型： direct：直接指定执行函数； weight：基于权重比选择函数； region：基于客户端 IP 的国家/地区选择函数。 不填时默认为 direct 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub trigger_type: Option<String>,
    /// 指定执行的函数 ID。当 TriggerType 为 direct 或 TriggerType 不填时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub function_id: Option<String>,
    /// 基于客户端 IP 国家/地区的函数选择配置，当 TriggerType 为 region 时生效且 RegionMappingSelections
    /// 必填。RegionMappingSelections 中必须包含一项 Regions 为 Default 的配置，同时还需至少配置一项其他具体的 Region。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub region_mapping_selections: Option<Vec<FunctionRegionSelection>>,
    /// 基于权重的函数选择配置，当 TriggerType 为 weight 时生效且 WeightedSelections 必填。WeightedSelections 中的所有权重之和需要为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub weighted_selections: Option<Vec<FunctionWeightedSelection>>,
    /// 规则描述，最大支持 60 个字符，不填写保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}
