//! 参数相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 数据库实例参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct Parameter {
    /// 参数名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 参数值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub current_value: Option<String>,
}

/// 实例参数的详细描述
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ParameterDetail {
    /// 参数名称。
    pub name: Option<String>,
    /// 参数类型：`integer`、`enum`、`float`、`string`、`func`。
    pub param_type: Option<String>,
    /// 参数默认值。
    pub default: Option<String>,
    /// 参数描述。
    pub description: Option<String>,
    /// 参数当前值。
    pub current_value: Option<String>,
    /// 修改参数后，是否需要重启数据库以使参数生效。`0` - 不需要重启；`1` - 需要重启。
    pub need_reboot: Option<u64>,
    /// 参数允许的最大值。
    pub max: Option<i64>,
    /// 参数允许的最小值。
    pub min: Option<i64>,
    /// 参数的可选枚举值。如果为非枚举参数，则为空。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub enum_value: Vec<String>,
    /// 参数是公式类型时，该字段有效，表示公式类型最大值。
    pub max_func: Option<String>,
    /// 参数是公式类型时，该字段有效，表示公式类型最小值。
    pub min_func: Option<String>,
    /// 参数是否不支持修改。
    pub is_not_support_edit: Option<bool>,
}

/// 参数修改记录
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ParamRecord {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 参数名称。
    pub param_name: Option<String>,
    /// 参数修改前的值。
    pub old_value: Option<String>,
    /// 参数修改后的值。
    pub new_value: Option<String>,
    /// 修改时间。示例值：`2020-09-09 16:40:30`
    pub modify_time: Option<String>,
    /// 参数是否修改成功。
    pub is_success: Option<bool>,
}

/// 参数模板信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ParamTemplateInfo {
    /// 参数模板 ID。
    pub template_id: Option<i64>,
    /// 参数模板名称。
    pub name: Option<String>,
    /// 参数模板描述。
    pub description: Option<String>,
    /// 实例引擎版本，值为：`5.5`、`5.6`、`5.7`、`8.0`。
    pub engine_version: Option<String>,
    /// 参数模板类型，值为：`HIGH_STABILITY`、`HIGH_PERFORMANCE`。
    pub template_type: Option<String>,
    /// 参数模板引擎，值为：`InnoDB`、`RocksDB`。
    pub engine_type: Option<String>,
}

/// `CreateParamTemplate` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32663>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateParamTemplateRequest {
    /// 参数模板名称。支持输入最大 60 个字符。
    #[builder(into)]
    pub name: String,
    /// 参数模板描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// MySQL 版本号。可选值：`5.6`、`5.7`、`8.0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_version: Option<String>,
    /// 源参数模板 ID。可通过 `DescribeParamTemplates` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_id: Option<i64>,
    /// 参数列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_list: Option<Vec<Parameter>>,
    /// 默认参数模板类型。`HIGH_STABILITY` - 高稳定模板，`HIGH_PERFORMANCE` - 高性能模板。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_type: Option<String>,
    /// 实例引擎类型，默认为 `InnoDB`，支持值包括：`InnoDB`、`RocksDB`。
    ///
    /// 数据库版本 MySQL 5.7、MySQL 8.0 才支持 RocksDB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_type: Option<String>,
}

/// `CreateParamTemplate` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32663>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateParamTemplateResponse {
    /// 参数模板 ID。
    pub template_id: Option<i64>,
}

/// `DeleteParamTemplate` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32824>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteParamTemplateRequest {
    /// 参数模板 ID。可通过 `DescribeParamTemplates` 接口获取。
    pub template_id: i64,
}

/// `DescribeInstanceParamRecords` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32661>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstanceParamRecordsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同，
    /// 可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 分页偏移量，默认值：`0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页大小，默认值：`20`，最大值为 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeInstanceParamRecords` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32661>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstanceParamRecordsResponse {
    /// 符合条件的记录数。
    pub total_count: Option<u64>,
    /// 参数修改记录。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ParamRecord>,
}

/// `DescribeInstanceParams` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/20411>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstanceParamsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同，
    /// 可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeInstanceParams` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/20411>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstanceParamsResponse {
    /// 实例的参数总数。
    pub total_count: Option<u64>,
    /// 参数详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ParameterDetail>,
}

/// `DescribeInstancePasswordComplexity` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/124417>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancePasswordComplexityRequest {
    /// 实例 ID。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeInstancePasswordComplexity` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/124417>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancePasswordComplexityResponse {
    /// 密码复杂度相关参数总数。
    pub total_count: Option<u64>,
    /// 密码复杂度参数详情。
    ///
    /// `policy` 为空或者 `LOW` 表示密码复杂度关，`MEDIUM` 表示密码复杂度开。
    /// 当 `policy` 参数值是 `MEDIUM` 时，以下参数才有意义：
    ///
    /// - `length`：取值范围 `[8-64]`，表示最少字符数
    /// - `mixed_case_count`：取值范围 `[1-16]`，表示大写字母和小写字母的最少个数
    /// - `number_count`：取值范围 `[1-16]`，表示数字字符的最少个数
    /// - `special_char_count`：取值范围 `[1-16]`，表示特殊字符的最少个数
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ParameterDetail>,
}

/// `ModifyInstanceDestroyProtect` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/135817>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstanceDestroyProtectRequest {
    /// 实例 ID 列表。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 开启或关闭实例销毁保护。示例值：`on`
    #[builder(into)]
    pub destroy_protect: String,
}

/// `DescribeParamTemplateInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32660>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeParamTemplateInfoRequest {
    /// 参数模板 ID。可通过 `DescribeParamTemplates` 接口获取。
    pub template_id: i64,
}

/// `DescribeParamTemplateInfo` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32660>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeParamTemplateInfoResponse {
    /// 参数模板 ID。
    pub template_id: Option<i64>,
    /// 参数模板名称。
    pub name: Option<String>,
    /// 参数模板对应实例版本，可取值：`5.5`、`5.6`、`5.7`、`8.0`。
    pub engine_version: Option<String>,
    /// 参数模板中的参数数量。
    pub total_count: Option<u64>,
    /// 参数详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ParameterDetail>,
    /// 参数模板描述。
    pub description: Option<String>,
    /// 参数模板类型。`HIGH_STABILITY` - 高稳定模板，`HIGH_PERFORMANCE` - 高性能模板。
    pub template_type: Option<String>,
    /// 参数模板引擎。支持值包括：`InnoDB`、`RocksDB`。
    pub engine_type: Option<String>,
}

/// `DescribeParamTemplates` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32659>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeParamTemplatesRequest {
    /// 引擎版本，缺省则查询所有。可取值为：`5.5`、`5.6`、`5.7`、`8.0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_versions: Option<Vec<String>>,
    /// 引擎类型，缺省则查询所有。可取值为：`InnoDB`、`RocksDB`，不区分大小写。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_types: Option<Vec<String>>,
    /// 模板名称，缺省则查询所有。支持模糊匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_names: Option<Vec<String>>,
    /// 模板 ID，缺省则查询所有。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_ids: Option<Vec<i64>>,
}

/// `DescribeParamTemplates` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32659>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeParamTemplatesResponse {
    /// 该用户的参数模板数量。
    pub total_count: Option<u64>,
    /// 参数模板详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ParamTemplateInfo>,
}

/// `ModifyInstanceParam` 请求参数
///
/// `param_list` 和 `template_id` 必须至少传其中之一。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15860>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstanceParamRequest {
    /// 实例 ID 列表。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 要修改的参数列表。每一个元素是 `name`（参数名）和 `current_value`（要修改成的值）的组合。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_list: Option<Vec<Parameter>>,
    /// 模板 ID。可通过 `DescribeParamTemplates` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_id: Option<i64>,
    /// 执行参数调整任务的方式，默认为 `0`。`0` - 立刻执行，`1` - 时间窗执行。
    ///
    /// 当该值为 `1` 时，每次只能传一个实例（`instance_ids` 数量为 1）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub wait_switch: Option<u64>,
    /// 参数是否同步到主实例下的只读实例。`true` 为不同步，`false` 为同步。默认为 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub not_sync_ro: Option<bool>,
    /// 参数是否同步到主实例下的灾备实例。`true` 为不同步，`false` 为同步。默认为 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub not_sync_dr: Option<bool>,
}

/// `ModifyInstanceParam` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15860>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyInstanceParamResponse {
    /// 异步任务 ID，可用于查询任务进度。
    pub async_request_id: Option<String>,
}

/// `ModifyInstancePasswordComplexity` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/78162>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstancePasswordComplexityRequest {
    /// 要修改密码复杂度的实例 ID。可通过 `DescribeDBInstances` 接口获取。支持输入多个实例 ID 进行修改。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 要修改的密码复杂度的选项。每一个选项由 `name`（参数名）和 `current_value`（参数值）组合而成。
    ///
    /// 例如：`[{"Name": "validate_password.length", "CurrentValue": "10"}]`，
    /// 表示将密码的最小字符数修改为 10。
    ///
    /// MySQL 8.0 支持的选项：
    ///
    /// - `validate_password.policy`：密码复杂度的开关，`LOW` 表示关闭，`MEDIUM` 表示开启
    /// - `validate_password.length`：密码总长度的最小字符数
    /// - `validate_password.mixed_case_count`：小写和大写字母的最小字符数
    /// - `validate_password.number_count`：数字的最小字符数
    /// - `validate_password.special_char_count`：特殊字符的最小字符数
    ///
    /// MySQL 5.6、MySQL 5.7 支持的选项含义相同，名称为 `validate_password_policy`、
    /// `validate_password_length`、`validate_password_mixed_case_count`、
    /// `validate_password_number_count`、`validate_password_special_char_count`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_list: Option<Vec<Parameter>>,
}

/// `ModifyInstancePasswordComplexity` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/78162>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyInstancePasswordComplexityResponse {
    /// 异步任务 ID，可用于查询任务进度。
    pub async_request_id: Option<String>,
}

/// `ModifyParamTemplate` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32658>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyParamTemplateRequest {
    /// 模板 ID。可通过 `DescribeParamTemplates` 接口获取。
    pub template_id: i64,
    /// 模板名称，长度不能超过 60。
    ///
    /// 仅支持数字、英文大小写字母、中文以及特殊字符 `_-./()（）[]+=：:@`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述，长度不超过 255。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 参数列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_list: Option<Vec<Parameter>>,
}

/// `DescribeDefaultParams` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32662>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDefaultParamsRequest {
    /// 引擎版本，目前支持 `5.1`、`5.5`、`5.6`、`5.7`、`8.0`。
    ///
    /// 官方参数表标注为非必选，但描述中说明“引擎版本为必填”，调用时请务必传入。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_version: Option<String>,
    /// 默认参数模板类型，默认值为：`HIGH_STABILITY`。
    ///
    /// 支持值包括：`HIGH_STABILITY` - 高稳定模板，`HIGH_PERFORMANCE` - 高性能模板。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_type: Option<String>,
    /// 参数模板引擎，默认值：`InnoDB`，可取值：`InnoDB`、`RocksDB`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_type: Option<String>,
}

/// `DescribeDefaultParams` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32662>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDefaultParamsResponse {
    /// 参数个数。
    pub total_count: Option<u64>,
    /// 参数详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ParameterDetail>,
}
