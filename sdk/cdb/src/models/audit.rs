//! 数据库审计相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::TagInfoUnit;

/// 审计日志聚合条件
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AggregationCondition {
    /// 聚合字段。目前仅支持 `host` - 源 IP、`user` - 用户名、`dbName` - 数据库名、`sqlType` - SQL 类型。
    #[builder(into)]
    pub aggregation_field: String,
    /// 偏移量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 该聚合字段下要返回聚合桶的数量，最大 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// 审计规则过滤条件
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AuditFilter {
    /// 过滤条件参数名称。目前支持：`SrcIp` – 客户端 IP；`User` – 数据库账户；`DB` – 数据库名称。
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// 过滤条件匹配类型。目前支持：`INC` – 包含；`EXC` – 不包含；`EQ` – 等于；`NEQ` – 不等于。
    #[builder(into)]
    pub compare: String,
    /// 过滤条件匹配值。
    #[builder(into)]
    pub value: String,
}

/// 查询审计实例的过滤条件
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AuditInstanceFilters {
    /// 过滤条件名。支持 `InstanceId` - 实例 ID，`InstanceName` - 实例名称，`ProjectId` - 项目 ID，
    /// `TagKey` - 标签键，`Tag` - 标签（以竖线分割，例：`Tagkey|Tagvalue`）。
    #[builder(into)]
    pub name: String,
    /// `true` 表示精确查找，`false` 表示模糊匹配。
    pub exact_match: bool,
    /// 筛选值。
    #[builder(into)]
    pub values: Vec<String>,
}

/// 审计实例详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AuditInstanceInfo {
    /// 项目 ID。
    pub project_id: Option<u64>,
    /// 标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_list: Vec<TagInfoUnit>,
    /// 数据库内核类型。示例值：`MYSQL`
    pub db_type: Option<String>,
    /// 数据库内核版本。示例值：`5.7`
    pub db_version: Option<String>,
}

/// 审计日志命中规则模板的基本信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogRuleTemplateInfo {
    /// 模板 ID。
    pub rule_template_id: Option<String>,
    /// 规则模板名。
    pub rule_template_name: Option<String>,
    /// 告警等级。`1` - 低风险，`2` - 中风险，`3` - 高风险。
    pub alarm_level: Option<String>,
    /// 规则模板变更状态：`0` - 未变更；`1` - 已变更；`2` - 已删除。
    pub rule_template_status: Option<u64>,
}

/// 审计日志详细信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AuditLog {
    /// 影响行数。
    pub affect_rows: Option<i64>,
    /// 错误码。
    pub err_code: Option<i64>,
    /// SQL 类型。示例值：`SELECT`
    pub sql_type: Option<String>,
    /// 审计策略名称，逐步下线。
    pub policy_name: Option<String>,
    /// 数据库名称。
    #[serde(rename = "DBName")]
    pub db_name: Option<String>,
    /// SQL 语句。
    pub sql: Option<String>,
    /// 客户端地址。
    pub host: Option<String>,
    /// 用户名。
    pub user: Option<String>,
    /// 执行时间，微秒。
    pub exec_time: Option<i64>,
    /// 时间。示例值：`2023-06-17 17:50:05`
    pub timestamp: Option<String>,
    /// 返回行数。
    pub sent_rows: Option<i64>,
    /// 线程 ID。
    pub thread_id: Option<i64>,
    /// 扫描行数。
    pub check_rows: Option<i64>,
    /// CPU 执行时间，微秒。
    pub cpu_time: Option<f64>,
    /// IO 等待时间，微秒。
    pub io_wait_time: Option<u64>,
    /// 锁等待时间，微秒。
    pub lock_wait_time: Option<u64>,
    /// 开始时间，与 `timestamp` 构成一个精确到纳秒的时间。
    pub ns_time: Option<u64>,
    /// 事务持续时间，微秒。
    pub trx_living_time: Option<u64>,
    /// 日志命中规则模板的基本信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub template_info: Vec<LogRuleTemplateInfo>,
    /// 事务 ID。
    pub trx_id: Option<i64>,
    /// 端口。
    pub client_port: Option<u64>,
}

/// 聚合桶的信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Bucket {
    /// 聚合维度的取值。示例值：`10.0.0.8`
    pub key: Option<String>,
    /// `key` 值出现的次数。
    pub count: Option<u64>,
}

/// 审计日志分析结果
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AuditLogAggregationResult {
    /// 聚合维度。示例值：`host`
    pub aggregation_field: Option<String>,
    /// 聚合桶的结果集。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub buckets: Vec<Bucket>,
}

/// 审计日志文件
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AuditLogFile {
    /// 审计日志文件名称。
    pub file_name: Option<String>,
    /// 审计日志文件创建时间。格式为：`2019-03-20 17:09:13`。
    pub create_time: Option<String>,
    /// 文件状态值。`creating` - 生成中；`failed` - 创建失败；`success` - 已生成。
    pub status: Option<String>,
    /// 文件大小，单位为 KB。
    pub file_size: Option<u64>,
    /// 审计日志下载地址。
    pub download_url: Option<String>,
    /// 错误信息。
    pub err_msg: Option<String>,
}

/// 审计策略
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AuditPolicy {
    /// 审计策略 ID。
    pub policy_id: Option<String>,
    /// 审计策略的状态。`creating` - 创建中；`running` - 运行中；`paused` - 暂停中；`failed` - 创建失败。
    pub status: Option<String>,
    /// 数据库实例 ID。
    pub instance_id: Option<String>,
    /// 审计策略创建时间。格式为：`2019-03-20 17:09:13`。
    pub create_time: Option<String>,
    /// 审计策略最后修改时间。格式为：`2019-03-20 17:09:13`。
    pub modify_time: Option<String>,
    /// 审计策略名称。
    pub policy_name: Option<String>,
    /// 审计规则 ID。
    pub rule_id: Option<String>,
    /// 审计规则名称。
    pub rule_name: Option<String>,
    /// 数据库实例名称。
    pub instance_name: Option<String>,
}

/// 审计规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AuditRule {
    /// 审计规则 ID。
    pub rule_id: Option<String>,
    /// 审计规则创建时间。格式为：`2019-03-20 17:09:13`。
    pub create_time: Option<String>,
    /// 审计规则最后修改时间。格式为：`2019-03-20 17:09:13`。
    pub modify_time: Option<String>,
    /// 审计规则名称。
    pub rule_name: Option<String>,
    /// 审计规则描述。
    pub description: Option<String>,
    /// 审计规则过滤条件。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rule_filters: Vec<AuditFilter>,
    /// 是否开启全审计。
    pub audit_all: Option<bool>,
}

/// 审计规则的规则过滤条件
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleFilters {
    /// 审计规则过滤条件的参数名称。
    ///
    /// 可选值：`host` – 客户端 IP；`user` – 数据库账户；`dbName` – 数据库名称；`sqlType` - SQL 类型；
    /// `sql` - SQL 语句；`affectRows` - 影响行数；`sentRows` - 返回行数；`checkRows` - 扫描行数；
    /// `execTime` - 执行时间。
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// 审计规则过滤条件的匹配类型。
    ///
    /// 可选值：`INC` – 包含；`EXC` – 不包含；`EQS` – 等于；`NEQ` – 不等于；`REG` - 正则；
    /// `GT` - 大于；`LT` - 小于。
    #[builder(into)]
    pub compare: String,
    /// 审计规则过滤条件的匹配值。
    ///
    /// `sqlType` 条件的值需在以下选择：`alter`、`changeuser`、`create`、`delete`、`drop`、`execute`、
    /// `insert`、`login`、`logout`、`other`、`replace`、`select`、`set`、`update`。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub value: Vec<String>,
}

/// 审计规则模板的详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AuditRuleTemplateInfo {
    /// 规则模板 ID。
    pub rule_template_id: Option<String>,
    /// 规则模板名称。
    pub rule_template_name: Option<String>,
    /// 规则模板的过滤条件。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rule_filters: Vec<RuleFilters>,
    /// 规则模板描述。
    pub description: Option<String>,
    /// 规则模板创建时间。
    pub create_at: Option<String>,
    /// 告警等级。`1` - 低风险，`2` - 中风险，`3` - 高风险。
    pub alarm_level: Option<u64>,
    /// 告警策略。`0` - 不告警，`1` - 告警。
    pub alarm_policy: Option<u64>,
    /// 规则模板应用在哪些实例。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub affected_instances: Vec<String>,
    /// 模板状态。`0` - 无任务，`1` - 修改中。
    pub status: Option<u64>,
    /// 模板更新时间。
    pub update_at: Option<String>,
}

/// 审计日志搜索过滤器
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceAuditLogFilters {
    /// 过滤项。目前支持以下搜索条件：
    ///
    /// - 包含、不包含、包含（分词维度）、不包含（分词维度）：`sql` - SQL 详情；`alarmLevel` - 告警等级；
    ///   `ruleTemplateId` - 规则模板 ID
    /// - 等于、不等于、包含、不包含：`host` - 客户端地址；`user` - 用户名；`dbName` - 数据库名称
    /// - 等于、不等于：`sqlType` - SQL 类型；`errCode` - 错误码；`threadId` - 线程 ID
    /// - 范围搜索（时间类型统一为微秒）：`execTime` - 执行时间；`lockWaitTime` - 锁等待时间；
    ///   `ioWaitTime` - IO 等待时间；`trxLivingTime` - 事务持续时间；`cpuTime` - CPU 时间；
    ///   `checkRows` - 扫描行数；`affectRows` - 影响行数；`sentRows` - 返回行数
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 过滤条件。
    ///
    /// `WINC` - 包含（分词维度），`WEXC` - 不包含（分词维度），`INC` - 包含，`EXC` - 不包含，
    /// `EQS` - 等于，`NEQ` - 不等于，`RA` - 范围。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compare: Option<String>,
    /// 过滤的值。反向查询时，多个值之间是且的关系，正向查询多个值是或的关系。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<Vec<String>>,
}

/// 投递信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeliverSummary {
    /// 投递类型，`store`（存储类），`mq`（消息通道）。
    pub deliver_type: Option<String>,
    /// 投递子类型：`cls`，`ckafka`。
    pub deliver_sub_type: Option<String>,
    /// 投递者。
    pub deliver_consumer: Option<String>,
    /// 投递者名称。
    pub deliver_consumer_name: Option<String>,
    /// 投递异常错误。
    pub deliver_error: Option<String>,
}

/// 实例审计详情信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceDbAuditStatus {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 审计状态。`ON` - 表示审计已开启，`OFF` - 表示审计关闭。
    pub audit_status: Option<String>,
    /// 任务状态。`0` - 无任务；`1` - 审计开启中，`2` - 审计关闭中。
    pub audit_task: Option<u64>,
    /// 日志保留时长，单位：天。支持值包括：`7`、`30`、`90`、`180`、`365`、`1095`、`1825`。
    pub log_expire_day: Option<u64>,
    /// 高频存储时长，单位：天。支持值包括：`3`、`7`、`30`、`90`、`180`、`365`、`1095`、`1825`。
    pub high_log_expire_day: Option<u64>,
    /// 低频存储时长，单位：天，等于日志保存时长减去高频存储时长。
    pub low_log_expire_day: Option<u64>,
    /// 日志存储量（单位：GB）。
    pub billing_amount: Option<f64>,
    /// 高频存储量（单位：GB）。
    pub high_real_storage: Option<f64>,
    /// 低频存储量（单位：GB）。
    pub low_real_storage: Option<f64>,
    /// 是否为全审计。`true` - 表示全审计。
    pub audit_all: Option<bool>,
    /// 审计开通时间。
    pub create_at: Option<String>,
    /// 实例相关信息。
    pub instance_info: Option<AuditInstanceInfo>,
    /// 总存储量（单位：GB）。
    pub real_storage: Option<f64>,
    /// 是否包含审计策略。
    pub old_rule: Option<bool>,
    /// 实例所应用的规则模板。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rule_template_ids: Vec<String>,
    /// 限免状态。示例值：`TRIAL`/`EXPIRED`/`NONE`
    pub trial_status: Option<String>,
    /// 限免开启时间。
    pub trial_start_time: Option<u64>,
    /// 限免持续时间。
    pub trial_duration: Option<u64>,
    /// 限免关闭时间。
    pub trial_close_time: Option<u64>,
    /// 限免期查询日志时长。
    pub trial_describe_log_hours: Option<u64>,
    /// 投递信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deliver_summary: Vec<DeliverSummary>,
    /// 是否开启了投递，`ON`：开启，`OFF`：关闭。
    pub deliver: Option<String>,
}

/// 规则模板内容
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleTemplateInfo {
    /// 规则模板 ID。
    pub rule_template_id: Option<String>,
    /// 规则模板名称。
    pub rule_template_name: Option<String>,
    /// 规则内容。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rule_filters: Vec<RuleFilters>,
    /// 告警等级。`1` - 低风险，`2` - 中风险，`3` - 高风险。
    pub alarm_level: Option<u64>,
    /// 告警策略。`0` - 不告警，`1` - 告警。
    pub alarm_policy: Option<u64>,
    /// 规则描述。
    pub description: Option<String>,
}

/// 规则模板变更记录信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleTemplateRecordInfo {
    /// 任务 ID。
    pub task_id: Option<u64>,
    /// 修改前规则模板的详情。
    pub modify_before_info: Option<RuleTemplateInfo>,
    /// 修改后规则模板的详情。
    pub modify_after_info: Option<RuleTemplateInfo>,
    /// 影响的实例。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub affected_instances: Vec<String>,
    /// 操作人，账号 uin。
    pub operator: Option<String>,
    /// 变更的时间。
    pub update_time: Option<String>,
}

/// `OpenAuditService` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/76408>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OpenAuditServiceRequest {
    /// CDB 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 审计日志保存时长，单位：天。
    ///
    /// 枚举值：`7`（一周）、`30`（一个月）、`90`（三个月）、`180`（六个月）、`365`（一年）、
    /// `1095`（三年）、`1825`（五年）。
    pub log_expire_day: u64,
    /// 高频审计日志保存时长，单位：天，默认值：`7`。枚举值同 `log_expire_day`，且需小于等于 `log_expire_day`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub high_log_expire_day: Option<u64>,
    /// 规则模板 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_template_ids: Option<Vec<String>>,
    /// 审计类型。`true` - 全审计；默认 `false` - 规则审计。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audit_all: Option<bool>,
}

/// `CloseAuditService` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101816>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CloseAuditServiceRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeAuditConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45455>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAuditConfigRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeAuditConfig` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45455>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAuditConfigResponse {
    /// 审计日志保存时长。目前支持的值包括：`0`、`7`、`30`、`180`、`365`、`1095`、`1825`。
    pub log_expire_day: Option<u64>,
    /// 审计日志存储类型。目前支持的值包括：`storage` - 存储型。
    pub log_type: Option<String>,
    /// 是否正在关闭审计。目前支持的值包括：`false` - 否，`true` - 是。
    pub is_closing: Option<String>,
    /// 是否正在开启审计。目前支持的值包括：`false` - 否，`true` - 是。
    pub is_opening: Option<String>,
    /// 审计服务开通时间。
    pub create_time: Option<String>,
}

/// `CreateAuditRuleTemplate` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101815>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAuditRuleTemplateRequest {
    /// 审计规则。
    #[builder(into)]
    pub rule_filters: Vec<RuleFilters>,
    /// 规则模板名称。最多支持输入 30 个字符。
    #[builder(into)]
    pub rule_template_name: String,
    /// 规则模板描述。最多支持输入 200 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 告警等级。`1` - 低风险，`2` - 中风险，`3` - 高风险。默认值为 `1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_level: Option<u64>,
    /// 告警策略。`0` - 不告警，`1` - 告警。默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_policy: Option<u64>,
}

/// `CreateAuditRuleTemplate` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101815>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAuditRuleTemplateResponse {
    /// 生成的规则模板 ID。
    pub rule_template_id: Option<String>,
}

/// `DeleteAuditRuleTemplates` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101814>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAuditRuleTemplatesRequest {
    /// 审计规则模板 ID，可通过 `DescribeAuditRuleTemplates` 接口获取，单次允许最多删除 5 个规则模板。
    #[builder(into)]
    pub rule_template_ids: Vec<String>,
}

/// `DescribeAuditRuleTemplates` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101811>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAuditRuleTemplatesRequest {
    /// 规则模板 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_template_ids: Option<Vec<String>>,
    /// 规则模板名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_template_names: Option<Vec<String>>,
    /// 单次请求返回的数量。默认值 `20`，最大值为 `1000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 告警等级。`1` - 低风险，`2` - 中风险，`3` - 高风险。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_level: Option<u64>,
    /// 告警策略。`0` - 不告警，`1` - 告警。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_policy: Option<u64>,
}

/// `DescribeAuditRuleTemplates` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101811>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAuditRuleTemplatesResponse {
    /// 符合查询条件的实例总数。
    pub total_count: Option<u64>,
    /// 规则模板详细信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<AuditRuleTemplateInfo>,
}

/// `ModifyAuditRuleTemplates` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101810>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAuditRuleTemplatesRequest {
    /// 审计规则模板 ID。可通过 `DescribeAuditRuleTemplates` 接口获取。
    #[builder(into)]
    pub rule_template_ids: Vec<String>,
    /// 修改后的审计规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_filters: Option<Vec<RuleFilters>>,
    /// 修改后的规则模板名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_template_name: Option<String>,
    /// 修改后的规则模板描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 告警等级。`1` - 低风险，`2` - 中风险，`3` - 高风险。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_level: Option<u64>,
    /// 告警策略。`0` - 不告警，`1` - 告警。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_policy: Option<u64>,
}

/// `DescribeAuditLogs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/95032>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAuditLogsRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 开始时间（建议开始到结束时间区间最大 7 天）。示例值：`2023-06-18 00:00:00`
    #[builder(into)]
    pub start_time: String,
    /// 结束时间（建议开始到结束时间区间最大 7 天）。示例值：`2023-06-19 00:00:00`
    #[builder(into)]
    pub end_time: String,
    /// 分页参数，单次返回的数据条数。默认值为 `100`，最大值为 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 日志偏移量，最多支持偏移查询 65535 条日志。可填写范围：0 - 65535。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 排序方式。支持值包括：`ASC` - 升序，`DESC` - 降序，默认降序排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
    /// 排序字段，默认按照时间戳排序。
    ///
    /// 支持值包括：`timestamp` - 时间戳；`affectRows` - 影响行数；`execTime` - 执行时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_by: Option<String>,
    /// 过滤条件。多个值之间是且的关系。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_filter: Option<Vec<InstanceAuditLogFilters>>,
}

/// `DescribeAuditLogs` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/95032>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAuditLogsResponse {
    /// 符合条件的审计日志条数。
    pub total_count: Option<u64>,
    /// 审计日志详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<AuditLog>,
}

/// `CreateAuditLogFile` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45461>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAuditLogFileRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 开始时间（建议开始到结束时间区间最大 7 天）。示例值：`2023-06-07 15:59:45`
    #[builder(into)]
    pub start_time: String,
    /// 结束时间（建议开始到结束时间区间最大 7 天）。示例值：`2023-06-16 14:27:00`
    #[builder(into)]
    pub end_time: String,
    /// 排序方式。支持值包括：`ASC` - 升序，`DESC` - 降序，默认降序排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
    /// 排序字段，默认按照时间戳排序。
    ///
    /// 支持值包括：`timestamp` - 时间戳；`affectRows` - 影响行数；`execTime` - 执行时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_by: Option<String>,
    /// 过滤条件。可按设置的过滤条件过滤日志。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_filter: Option<Vec<InstanceAuditLogFilters>>,
    /// 下载筛选列。
    ///
    /// 官方示例：`AffectRows`、`ErrCode`、`SqlType`、`TableName`、`DBName`、`Sql`、`Host`、`User`、
    /// `ExecTime`、`CheckRows`、`SentRows`、`ThreadId`、`NsTime`、`IoWaitTime`、`TrxLivingTime`、
    /// `Timestamp`、`Result`、`RiskLevel`、`TrxId`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub column_filter: Option<Vec<String>>,
}

/// `CreateAuditLogFile` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45461>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAuditLogFileResponse {
    /// 审计日志文件名称。
    pub file_name: Option<String>,
}

/// `DescribeAuditLogFiles` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45454>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAuditLogFilesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 分页大小参数。默认值为 `20`，最小值为 `1`，最大值为 `300`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页偏移量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 审计日志文件名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_name: Option<String>,
}

/// `DescribeAuditLogFiles` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45454>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAuditLogFilesResponse {
    /// 符合条件的审计日志文件个数。
    pub total_count: Option<u64>,
    /// 审计日志文件详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<AuditLogFile>,
}

/// `DeleteAuditLogFile` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45458>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAuditLogFileRequest {
    /// 审计日志文件名称。可通过 `DescribeAuditLogFiles` 接口获取。
    #[builder(into)]
    pub file_name: String,
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `CreateAuditRule` 请求参数
///
/// 该接口处于官方“预下线”状态。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45459>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAuditRuleRequest {
    /// 审计规则名称。
    #[builder(into)]
    pub rule_name: String,
    /// 审计规则描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 审计规则过滤条件。若设置了过滤条件，则不会开启全审计。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_filters: Option<Vec<AuditFilter>>,
    /// 是否开启全审计。`false` – 不开启全审计，`true` – 开启全审计。
    /// 用户未设置审计规则过滤条件时，默认开启全审计。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audit_all: Option<bool>,
}

/// `CreateAuditRule` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45459>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAuditRuleResponse {
    /// 审计规则 ID。
    pub rule_id: Option<String>,
}

/// `DeleteAuditRule` 请求参数
///
/// 该接口处于官方“预下线”状态。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45456>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAuditRuleRequest {
    /// 审计规则 ID。
    #[builder(into)]
    pub rule_id: String,
}

/// `DescribeAuditRules` 请求参数
///
/// 该接口处于官方“预下线”状态。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45452>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAuditRulesRequest {
    /// 审计规则 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_id: Option<String>,
    /// 审计规则名称。支持按审计规则名称进行模糊匹配查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 分页大小参数。默认值为 `20`，最小值为 `1`，最大值为 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页偏移量。默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeAuditRules` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45452>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAuditRulesResponse {
    /// 符合条件的审计规则个数。
    pub total_count: Option<u64>,
    /// 审计规则详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<AuditRule>,
}

/// `ModifyAuditRule` 请求参数
///
/// 该接口处于官方“预下线”状态。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45450>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAuditRuleRequest {
    /// 审计规则 ID。
    #[builder(into)]
    pub rule_id: String,
    /// 审计规则名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 审计规则描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 审计规则过滤条件。若设置了过滤条件，则不会开启全审计。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_filters: Option<Vec<AuditFilter>>,
    /// 是否开启全审计。`false` – 不开启全审计，`true` – 开启全审计。
    /// 用户未设置审计规则过滤条件时，默认开启全审计。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audit_all: Option<bool>,
}

/// `CreateAuditPolicy` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45460>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAuditPolicyRequest {
    /// 审计策略名称。
    #[builder(into)]
    pub name: String,
    /// 审计规则 ID。
    #[builder(into)]
    pub rule_id: String,
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 审计日志保存时长，单位：天，默认为 `30`。
    ///
    /// 支持值包括：`7`（一周）、`30`（一个月）、`180`（六个月）、`365`（一年）、`1095`（三年）、`1825`（五年）。
    /// 实例首次开通审计策略时可传该值；若实例已存在审计策略，则此参数无效，
    /// 可使用 `ModifyAuditConfig` 修改日志存储时长。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_expire_day: Option<u64>,
}

/// `CreateAuditPolicy` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45460>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAuditPolicyResponse {
    /// 审计策略 ID。
    pub policy_id: Option<String>,
}

/// `DescribeAuditPolicies` 请求参数
///
/// `rule_id`、`instance_id`、`policy_id`、`policy_name` 必须至少传一个。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45453>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAuditPoliciesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 审计策略 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub policy_id: Option<String>,
    /// 审计策略名称。支持按审计策略名称进行模糊匹配查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub policy_name: Option<String>,
    /// 分页大小参数。默认值为 `20`，最小值为 `1`，最大值为 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页偏移量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 审计规则 ID。可使用该审计规则 ID 查询到其关联的审计策略。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_id: Option<String>,
    /// 实例名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
}

/// `DescribeAuditPolicies` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45453>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAuditPoliciesResponse {
    /// 符合条件的审计策略个数。
    pub total_count: Option<u64>,
    /// 审计策略详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<AuditPolicy>,
}

/// `DeleteAuditPolicy` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45457>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAuditPolicyRequest {
    /// 审计策略 ID。
    #[builder(into)]
    pub policy_id: String,
    /// 实例 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
}

/// `ModifyAuditConfig` 请求参数
///
/// `close_audit`、`log_expire_day` 必须至少提供一个，如果两个都提供则按照 `close_audit` 优先的逻辑处理。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/45451>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAuditConfigRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 审计日志保存时长，单位：天。
    ///
    /// 支持值包括：`7`（一周）、`30`（一个月）、`180`（六个月）、`365`（一年）、`1095`（三年）、`1825`（五年）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_expire_day: Option<u64>,
    /// 是否关闭审计服务。`true` - 关闭审计服务；`false` - 不关闭审计服务。默认值为 `false`。
    ///
    /// 关闭审计服务时，会删除用户的审计日志和文件，并删除该实例的所有审计策略。
    /// 关闭后不能通过此接口来开启审计服务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub close_audit: Option<bool>,
    /// 高频审计日志保存时长，单位：天。支持值同 `log_expire_day`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub high_log_expire_day: Option<u64>,
}

/// `DescribeAuditInstanceList` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101813>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAuditInstanceListRequest {
    /// 实例审计开启的状态。`1` - 已开启审计；`0` - 未开启审计。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audit_switch: Option<u64>,
    /// 查询实例列表的过滤条件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AuditInstanceFilters>>,
    /// 实例的审计规则模式。`1` - 规则审计；`0` - 全审计。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audit_mode: Option<u64>,
    /// 单次请求返回的数量。默认值为 `30`，最大值为 `20000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeAuditInstanceList` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101813>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAuditInstanceListResponse {
    /// 符合查询条件的实例总数。
    pub total_count: Option<u64>,
    /// 审计实例详细信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<InstanceDbAuditStatus>,
}

/// `AnalyzeAuditLogs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/89112>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AnalyzeAuditLogsRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 要分析的日志开始时间，格式为：`2023-02-16 00:00:20`。
    #[builder(into)]
    pub start_time: String,
    /// 要分析的日志结束时间，格式为：`2023-02-16 00:10:20`。
    #[builder(into)]
    pub end_time: String,
    /// 聚合维度的排序条件。
    #[builder(into)]
    pub aggregation_conditions: Vec<AggregationCondition>,
    /// 该过滤条件下的审计日志结果集作为分析日志。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_filter: Option<Vec<InstanceAuditLogFilters>>,
}

/// `AnalyzeAuditLogs` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/89112>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AnalyzeAuditLogsResponse {
    /// 返回的聚合桶信息集。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<AuditLogAggregationResult>,
    /// 扫描的日志条数。
    pub total_count: Option<u64>,
}

/// `ModifyAuditService` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101809>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAuditServiceRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 审计日志保存时长，单位：天。
    ///
    /// 枚举值：`7`（一周）、`30`（一个月）、`90`（三个月）、`180`（六个月）、`365`（一年）、
    /// `1095`（三年）、`1825`（五年）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_expire_day: Option<u64>,
    /// 高频审计日志保存时长，单位：天。枚举值同 `log_expire_day`，且需小于等于 `log_expire_day`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub high_log_expire_day: Option<u64>,
    /// 修改实例审计规则为全审计。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audit_all: Option<bool>,
    /// 规则模板 ID。可通过 `DescribeAuditRuleTemplates` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_template_ids: Option<Vec<String>>,
}

/// `DescribeAuditRuleTemplateModifyHistory` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101812>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAuditRuleTemplateModifyHistoryRequest {
    /// 审计规则模板 ID，可通过 `DescribeAuditRuleTemplates` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule_template_ids: Option<Vec<String>>,
    /// 查询范围的开始时间。示例值：`2023-08-01 00:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 查询范围的结束时间。示例值：`2023-08-02 00:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
    /// 返回条数，默认值 `20`，最大值 `1000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 排序方式，`DESC` - 按修改时间倒排，`ASC` - 正序，默认：`DESC`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
}

/// `DescribeAuditRuleTemplateModifyHistory` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101812>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAuditRuleTemplateModifyHistoryResponse {
    /// 总的条数。
    pub total_count: Option<u64>,
    /// 变更详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<RuleTemplateRecordInfo>,
}
