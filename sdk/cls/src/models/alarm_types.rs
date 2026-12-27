//! 告警策略、通知渠道组、通知内容模板与告警屏蔽的数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::common::Tag;

/// 告警策略描述
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlarmInfo {
    /// 告警策略名称。
    pub name: Option<String>,
    /// 监控对象列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alarm_targets: Vec<AlarmTargetInfo>,
    /// 监控任务运行时间点。
    pub monitor_time: Option<MonitorTime>,
    /// 是否触发告警的单触发条件。与 `multi_conditions` 互斥。
    pub condition: Option<String>,
    /// 持续周期。持续满足触发条件 `trigger_count` 个周期后，再进行告警；最小值为 1，最大值为 10。
    pub trigger_count: Option<u64>,
    /// 告警重复的周期，单位是分钟。取值范围是 0 ～ 1440。
    pub alarm_period: Option<u64>,
    /// 关联的告警通知渠道组列表，和 `monitor_notice` 互斥。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alarm_notice_ids: Vec<String>,
    /// 开启状态。
    pub status: Option<bool>,
    /// 告警策略 ID。
    pub alarm_id: Option<String>,
    /// 创建时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub create_time: Option<String>,
    /// 最近更新时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub update_time: Option<String>,
    /// 自定义通知模板。
    pub message_template: Option<String>,
    /// 自定义回调模板。
    pub call_back: Option<CallBackInfo>,
    /// 多维分析设置。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub analysis: Vec<AnalysisDimensional>,
    /// 分组触发状态。`true`：开启，`false`：关闭（默认）。
    pub group_trigger_status: Option<bool>,
    /// 分组触发条件。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_trigger_condition: Vec<String>,
    /// 告警策略绑定的标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 监控对象类型。`0`：执行语句共用监控对象；`1`：每个执行语句单独选择监控对象。
    pub monitor_object_type: Option<u64>,
    /// 告警级别。`0`：警告（Warn）；`1`：提醒（Info）；`2`：紧急（Critical）。
    pub alarm_level: Option<u64>,
    /// 告警附加分类字段。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub classifications: Vec<AlarmClassification>,
    /// 多触发条件。与 `condition` 互斥。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub multi_conditions: Vec<MultiCondition>,
    /// 腾讯云可观测平台通知渠道相关信息，和 `alarm_notice_ids` 互斥。
    pub monitor_notice: Option<MonitorNotice>,
    /// AI 分析内容。
    #[serde(rename = "AIAnalysis")]
    pub ai_analysis: Option<AIAnalysis>,
    /// 最后修改人的 uin 信息。
    pub sub_uin: Option<u64>,
}

/// 告警 AI 诊断配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AIAnalysis {
    /// 是否开启告警 AI 诊断。
    pub enable: Option<bool>,
    /// 是否隐藏诊断过程。
    pub hide_process: Option<bool>,
    /// AI 诊断告警时使用的提示词，例如“请详细分析根因”。
    pub user_prompt: Option<String>,
    /// AI 分析的数据范围。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub analysis_data_scope: Vec<AIAnalysisDataScope>,
}

/// AI 分析的数据范围
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AIAnalysisDataScope {
    /// 告警 AI 诊断时查询的数据范围（查询哪些日志主题），其中 `TopicId` 和 `Region` 两类是必有的。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data_scope_entry: Vec<AIAnalysisDataScopeEntry>,
    /// 告警 AI 诊断的数据范围类型。`CLSLogTopic`：日志主题（默认值）。
    pub data_scope_type: Option<String>,
}

/// AI 分析的数据范围条目
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AIAnalysisDataScopeEntry {
    /// 数据范围的键，例如 `TopicId`、`Region`。
    pub key: Option<String>,
    /// 数据范围的值。
    pub value: Option<String>,
}

/// 告警对象（入参）
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlarmTarget {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 查询语句。
    #[builder(into)]
    pub query: String,
    /// 告警对象序号，从 1 开始递增。
    pub number: u64,
    /// 查询范围起始时间相对于告警执行时间的偏移，单位为分钟，取值为非正，最大值为 0，最小值为 -1440。
    pub start_time_offset: i64,
    /// 查询范围终止时间相对于告警执行时间的偏移，单位为分钟，取值为非正，须大于 `start_time_offset`，最大值为 0，最小值为 -1440。
    pub end_time_offset: i64,
    /// 日志集 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub logset_id: String,
    /// 检索语法规则，默认值为 `0`。`0`：Lucene 语法，`1`：CQL 语法。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub syntax_rule: Option<u64>,
}

/// 告警对象（出参）
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlarmTargetInfo {
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 日志集名称。
    pub logset_name: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志主题名称。
    pub topic_name: Option<String>,
    /// 查询语句。
    pub query: Option<String>,
    /// 告警对象序号。
    pub number: Option<u64>,
    /// 查询范围起始时间相对于告警执行时间的偏移，单位为分钟，取值为非正，最大值为 0，最小值为 -1440。
    pub start_time_offset: Option<i64>,
    /// 查询范围终止时间相对于告警执行时间的偏移，单位为分钟，取值为非正，须大于 `start_time_offset`，最大值为 0，最小值为 -1440。
    pub end_time_offset: Option<i64>,
    /// 检索语法规则，默认值为 `0`。`0`：Lucene 语法，`1`：CQL 语法。
    pub syntax_rule: Option<u64>,
    /// 主题类型。`0`：日志主题，`1`：指标主题。
    pub biz_type: Option<u64>,
}

/// 告警策略中监控任务的执行时间点
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MonitorTime {
    /// 执行周期。`Period`：固定频率；`Fixed`：固定时间；`Cron`：Cron 表达式。
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// 执行的周期，或者定制执行的时间节点。单位为分钟，取值范围为 1 ～ 1440。
    ///
    /// `type` 为 `Period`、`Fixed` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time: Option<u64>,
    /// 执行的周期 cron 表达式，如 `0/1 * * * *`。
    ///
    /// 从左到右依次为分钟、小时、日期、月份、星期，不支持秒级别。`type` 为 `Cron` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cron_expression: Option<String>,
}

/// 多触发条件
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MultiCondition {
    /// 触发条件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub condition: Option<String>,
    /// 告警级别。`0`：警告（Warn，默认）；`1`：提醒（Info）；`2`：紧急（Critical）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_level: Option<u64>,
}

/// 回调配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CallBackInfo {
    /// 回调时的 Body。可将各类告警变量放在请求内容中，例如 `{"AlarmID":"{{.AlarmID}}"}`。
    #[builder(into)]
    pub body: String,
    /// 回调时的 HTTP 请求头部字段，例如 `Content-Type: application/json`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub headers: Option<Vec<String>>,
}

/// 多维分析的分析维度
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AnalysisDimensional {
    /// 分析名称。
    #[builder(into)]
    pub name: String,
    /// 分析类型：`query`（自定义检索分析）、`field`（字段 TOP5 及占比统计）、`original`（相关原始日志）。
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// 分析内容。
    #[builder(into)]
    pub content: String,
    /// 多维分析配置。各分析类型支持的键：
    ///
    /// - `query`：`SyntaxRule`
    /// - `field`：`QueryIndex`、`CustomQuery`、`SyntaxRule`
    /// - `original`：`Fields`、`QueryIndex`、`CustomQuery`、`Format`、`Limit`、`SyntaxRule`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub config_info: Option<Vec<AlarmAnalysisConfig>>,
}

/// 告警多维分析配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlarmAnalysisConfig {
    /// 键。支持 `SyntaxRule`、`QueryIndex`、`CustomQuery`、`Fields`、`Format`、`Limit`。
    #[builder(into)]
    pub key: String,
    /// 值。与键的对应关系：
    ///
    /// - `SyntaxRule`：语法规则。`0`：Lucene 语法；`1`：CQL 语法
    /// - `QueryIndex`：执行语句序号。`-1`：自定义；`1`：执行语句 1；`2`：执行语句 2
    /// - `CustomQuery`：检索语句，`QueryIndex` 为 `-1` 时有效且必填
    /// - `Fields`：字段。支持 `SOURCE`、`FILENAME`、`HOSTNAME`、`TIMESTAMP`、`INDEX_STATUS`、`PKG_LOGID`、`TOPIC`
    /// - `Format`：显示形式。`1`：每条日志一行；`2`：每条日志每个字段一行
    /// - `Limit`：最大日志条数，例如 `5`
    #[builder(into)]
    pub value: String,
}

/// 告警分类信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlarmClassification {
    /// 分类键。
    #[builder(into)]
    pub key: String,
    /// 分类值。
    #[builder(into)]
    pub value: String,
}

/// 腾讯云可观测平台通知信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MonitorNotice {
    /// 通知渠道组信息列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notices: Option<Vec<MonitorNoticeRule>>,
}

/// 腾讯云可观测平台通知渠道组信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MonitorNoticeRule {
    /// 腾讯云可观测平台通知模板 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notice_id: Option<String>,
    /// 腾讯云可观测平台内容模板 ID，为空时使用默认内容模板。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content_tmpl_id: Option<String>,
    /// 告警级别。`0`：警告（Warn）；`1`：提醒（Info）；`2`：紧急（Critical）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_levels: Option<Vec<u64>>,
}

/// 告警通知渠道组详细配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlarmNotice {
    /// 告警通知渠道组名称。
    pub name: Option<String>,
    /// 告警通知渠道组绑定的标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 告警模板的类型。`Trigger`：告警触发；`Recovery`：告警恢复；`All`：告警触发和告警恢复。
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    /// 告警通知模板接收者信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub notice_receivers: Vec<NoticeReceiver>,
    /// 告警通知模板回调信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub web_callbacks: Vec<WebCallback>,
    /// 告警通知模板 ID。
    pub alarm_notice_id: Option<String>,
    /// 通知规则。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub notice_rules: Vec<NoticeRule>,
    /// 免登录操作告警开关。`1`：关闭；`2`：开启（默认）。
    pub alarm_shield_status: Option<u64>,
    /// 告警详情需要安全认证登录开关。`1`：关闭（默认）；`2`：开启。
    pub secure_detail_status: Option<u64>,
    /// 调用链接域名。`http://` 或者 `https://` 开头，不能以 `/` 结尾。
    pub jump_domain: Option<String>,
    /// 投递相关信息。
    pub alarm_notice_deliver_config: Option<AlarmNoticeDeliverConfig>,
    /// 创建时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub create_time: Option<String>,
    /// 最近更新时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub update_time: Option<String>,
    /// 投递日志开关。`1`：关闭；`2`：开启。
    pub deliver_status: Option<u64>,
    /// 投递日志标识。`1`：未启用；`2`：已启用；`3`：投递异常。
    pub deliver_flag: Option<u64>,
    /// 通知渠道组配置的告警屏蔽统计状态数量信息。
    pub alarm_shield_count: Option<AlarmShieldCount>,
    /// 统一设定自定义回调参数。
    ///
    /// - `true`：使用通知内容模板中的自定义回调参数覆盖告警策略中单独配置的请求头及请求内容
    /// - `false`：优先使用告警策略中单独配置的请求头及请求内容
    pub callback_prioritize: Option<bool>,
}

/// 告警通知接收者信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NoticeReceiver {
    /// 接收者类型。`Uin`：用户 ID；`Group`：用户组 ID。暂不支持其余接收者类型。
    #[builder(into)]
    pub receiver_type: String,
    /// 接收者。`receiver_type` 为 `Uin` 时为用户 uid，为 `Group` 时为用户组 ID。
    #[builder(into)]
    pub receiver_ids: Vec<u64>,
    /// 通知接收渠道。`Email`：邮件；`Sms`：短信；`WeChat`：微信；`Phone`：电话。
    #[builder(into)]
    pub receiver_channels: Vec<String>,
    /// 通知内容模板 ID。`Default-zh` 引用默认模板（中文），`Default-en` 引用 DefaultTemplate（English）。
    ///
    /// 通过 `DescribeNoticeContents` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notice_content_id: Option<String>,
    /// 允许接收信息的开始时间，格式：`15:04:05`。官方说明中注明必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 允许接收信息的结束时间，格式：`15:04:05`。官方说明中注明必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
    /// 位序。入参时无效，出参时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub index: Option<u64>,
}

/// 回调地址
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WebCallback {
    /// 回调的类型。`Http`（自定义接口回调）、`WeCom`（企业微信）、`DingTalk`（钉钉）、`Lark`（飞书）。
    #[builder(into)]
    pub callback_type: String,
    /// 回调地址，最大支持 1024 个字节。
    ///
    /// 也可使用 `web_callback_id` 引用集成配置中的 URL，此时该字段请填写为空字符串。
    #[builder(into)]
    pub url: String,
    /// 集成配置 ID。通过 `DescribeWebCallbacks` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub web_callback_id: Option<String>,
    /// 回调方法，`POST`（默认值）或 `PUT`。`callback_type` 为 `Http` 时必选，其它回调方式无需填写。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub method: Option<String>,
    /// 通知内容模板 ID。`Default-zh` 引用默认模板（中文），`Default-en` 引用 DefaultTemplate（English）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notice_content_id: Option<String>,
    /// 提醒类型。`0`：不提醒；`1`：指定人；`2`：所有人。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remind_type: Option<u64>,
    /// 电话列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mobiles: Option<Vec<String>>,
    /// 用户 ID 列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_ids: Option<Vec<String>>,
    /// 序号。入参无效，出参有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub index: Option<u64>,
}

/// 通知规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NoticeRule {
    /// 匹配规则，内容为规则树的 JSON 字符串。节点格式、可取值与业务参数含义见官方文档。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule: Option<String>,
    /// 告警通知接收者信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notice_receivers: Option<Vec<NoticeReceiver>>,
    /// 告警通知模板回调信息，包括企业微信、钉钉、飞书。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub web_callbacks: Option<Vec<WebCallback>>,
    /// 告警升级开关。`true`：开启；`false`：关闭（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub escalate: Option<bool>,
    /// 告警升级条件，默认为 `1`。
    ///
    /// - `1`：无人认领且未恢复，告警没有恢复并且没有人认领则升级
    /// - `2`：未恢复，当前告警持续未恢复则升级
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<u64>,
    /// 告警升级间隔，单位：分钟，范围 `[1, 14400]`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<u64>,
    /// 告警升级后下一个环节的通知渠道配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub escalate_notice: Option<EscalateNoticeInfo>,
}

/// 升级通知
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EscalateNoticeInfo {
    /// 告警通知模板接收者信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub notice_receivers: Vec<NoticeReceiver>,
    /// 告警通知模板回调信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub web_callbacks: Vec<WebCallback>,
    /// 告警升级开关。`true`：开启；`false`：关闭（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub escalate: Option<bool>,
    /// 告警升级间隔，单位：分钟，范围 `[1, 14400]`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<u64>,
    /// 升级条件，默认为 `1`。
    ///
    /// - `1`：无人认领且未恢复，告警没有恢复并且没有人认领则升级
    /// - `2`：未恢复，当前告警持续未恢复则升级
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<u64>,
    /// 告警升级后下一个环节的通知渠道配置，最多可配置 5 个环节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub escalate_notice: Option<Box<EscalateNoticeInfo>>,
}

/// 告警日志投递配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeliverConfig {
    /// 地域信息，如 `ap-guangzhou`、`ap-nanjing`。
    #[builder(into)]
    pub region: String,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 投递数据范围。
    ///
    /// - `0`：全部日志，包括告警策略日常周期执行的所有日志，也包括告警策略变更产生的日志，默认值
    /// - `1`：仅告警触发及恢复日志
    pub scope: u64,
}

/// 通知渠道投递日志配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlarmNoticeDeliverConfig {
    /// 通知渠道投递日志配置信息。
    pub deliver_config: Option<DeliverConfig>,
    /// 投递失败原因。
    pub err_msg: Option<String>,
}

/// 告警屏蔽统计信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlarmShieldCount {
    /// 符合检索条件的告警屏蔽总数量。
    pub total_count: Option<u64>,
    /// 告警屏蔽未生效数量。
    pub invalid_count: Option<u64>,
    /// 告警屏蔽生效中数量。
    pub valid_count: Option<u64>,
    /// 告警屏蔽已过期数量。
    pub expire_count: Option<u64>,
}

/// 告警屏蔽任务配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlarmShieldInfo {
    /// 通知渠道组 ID。
    pub alarm_notice_id: Option<String>,
    /// 屏蔽规则 ID。
    pub task_id: Option<String>,
    /// 屏蔽开始时间，秒级时间戳。
    pub start_time: Option<i64>,
    /// 屏蔽结束时间，秒级时间戳。
    pub end_time: Option<i64>,
    /// 屏蔽类型。`1`：屏蔽所有通知；`2`：按照 `rule` 屏蔽匹配规则的通知。
    #[serde(rename = "Type")]
    pub r#type: Option<u64>,
    /// 屏蔽规则，`type` 为 `2` 时必填。
    pub rule: Option<String>,
    /// 屏蔽原因。
    pub reason: Option<String>,
    /// 规则创建来源。`1`：控制台；`2`：API；`3`：告警通知。
    pub source: Option<u64>,
    /// 操作者。
    pub operator: Option<String>,
    /// 规则状态。`0`：暂未生效；`1`：生效中；`2`：已失效。
    pub status: Option<u64>,
    /// 规则创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 规则更新时间，秒级时间戳。
    pub update_time: Option<i64>,
}

/// 告警历史详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlertHistoryRecord {
    /// 告警历史 ID。
    pub record_id: Option<String>,
    /// 告警策略 ID。
    pub alarm_id: Option<String>,
    /// 告警策略名称。
    pub alarm_name: Option<String>,
    /// 监控对象 ID。
    pub topic_id: Option<String>,
    /// 监控对象名称。
    pub topic_name: Option<String>,
    /// 监控对象所属地域。
    pub region: Option<String>,
    /// 触发条件。
    pub trigger: Option<String>,
    /// 持续周期，持续满足触发条件 `trigger_count` 个周期后，再进行告警。
    pub trigger_count: Option<u64>,
    /// 告警通知发送频率，单位为分钟。
    pub alarm_period: Option<u64>,
    /// 通知渠道组。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub notices: Vec<AlertHistoryNotice>,
    /// 告警持续时间，单位为分钟。
    pub duration: Option<u64>,
    /// 告警状态。`0`：未恢复；`1`：已恢复；`2`：已失效。
    pub status: Option<u64>,
    /// 告警发生时间，毫秒级 Unix 时间戳。
    pub create_time: Option<i64>,
    /// 告警分组触发时对应的分组信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_trigger_condition: Vec<GroupTriggerConditionInfo>,
    /// 告警级别。`0`：警告（Warn）；`1`：提醒（Info）；`2`：紧急（Critical）。
    pub alarm_level: Option<u64>,
    /// 监控对象类型。`0`：执行语句共用监控对象；`1`：每个执行语句单独选择监控对象。
    pub monitor_object_type: Option<u64>,
    /// 通知渠道类型。`0`：CLS 内部通知渠道（默认）；`1`：腾讯云可观测平台通知渠道。
    pub send_type: Option<u64>,
}

/// 告警通知渠道组详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlertHistoryNotice {
    /// 通知渠道组名称。
    pub name: Option<String>,
    /// 通知渠道组 ID。
    pub alarm_notice_id: Option<String>,
}

/// 分组触发条件
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GroupTriggerConditionInfo {
    /// 分组触发字段名称。
    pub key: Option<String>,
    /// 分组触发字段值。
    pub value: Option<String>,
}

/// 通知内容模板信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NoticeContentTemplate {
    /// 通知内容模板 ID。
    pub notice_content_id: Option<String>,
    /// 通知内容模板名称。
    pub name: Option<String>,
    /// 语言类型。`0`：中文；`1`：英文。
    #[serde(rename = "Type")]
    pub r#type: Option<u64>,
    /// 通知内容模板信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub notice_contents: Vec<NoticeContent>,
    /// 通知内容模板标记。`0`：用户自定义；`1`：系统内置。
    pub flag: Option<u64>,
    /// 创建者主账号。
    pub uin: Option<u64>,
    /// 创建/修改者子账号。
    pub sub_uin: Option<u64>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
}

/// 通知内容模板详细配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NoticeContent {
    /// 渠道类型。
    ///
    /// `Email`：邮件；`Sms`：短信；`WeChat`：微信；`Phone`：电话；`WeCom`：企业微信；
    /// `DingTalk`：钉钉；`Lark`：飞书；`Http`：自定义回调。
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// 告警触发通知内容模板。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub trigger_content: Option<NoticeContentInfo>,
    /// 告警恢复通知内容模板。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub recovery_content: Option<NoticeContentInfo>,
}

/// 通知模板内容
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NoticeContentInfo {
    /// 通知内容模板标题信息。部分通知渠道类型不支持“标题”，请参照腾讯云控制台页面。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub title: Option<String>,
    /// 通知内容模板正文信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<String>,
    /// 请求头，例如 `Content-Type:application/json`。仅“自定义回调”支持该配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub headers: Option<Vec<String>>,
}

/// 告警渠道回调配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WebCallbackInfo {
    /// 告警渠道回调配置 ID。
    pub web_callback_id: Option<String>,
    /// 告警渠道回调配置名称。
    pub name: Option<String>,
    /// 渠道类型。`WeCom`：企业微信；`DingTalk`：钉钉；`Lark`：飞书；`Http`：自定义回调。
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    /// 回调地址。
    pub webhook: Option<String>,
    /// 请求方式。
    pub method: Option<String>,
    /// 密钥信息。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub key: Option<SecretString>,
    /// 主账号。
    pub uin: Option<u64>,
    /// 子账号。
    pub sub_uin: Option<u64>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
}

impl WebCallbackInfo {
    /// 暴露密钥明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn key(&self) -> Option<&str> {
        self.key.as_ref().map(|v| v.expose_secret())
    }
}
