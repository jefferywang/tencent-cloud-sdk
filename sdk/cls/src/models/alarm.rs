//! 告警策略相关接口的请求与响应。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::alarm_types::{
    AlarmClassification, AlarmInfo, AlarmNotice, AlarmShieldInfo, AlarmTarget, AlertHistoryRecord,
    AnalysisDimensional, CallBackInfo, DeliverConfig, MonitorNotice, MonitorTime, MultiCondition,
    NoticeContent, NoticeContentTemplate, NoticeReceiver, NoticeRule, WebCallback, WebCallbackInfo,
};
use super::common::{Filter, Tag};
use super::log::{Column, LogInfo, LogItems};

/// `CreateAlarm` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56466>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAlarmRequest {
    /// 告警策略名称。最大支持 255 个字节，不支持 `|`。
    #[builder(into)]
    pub name: String,
    /// 监控对象列表。
    #[builder(into)]
    pub alarm_targets: Vec<AlarmTarget>,
    /// 监控任务运行时间点。
    pub monitor_time: MonitorTime,
    /// 持续周期。持续满足触发条件 `trigger_count` 个周期后，再进行告警；最小值为 1，最大值为 2000。
    pub trigger_count: u64,
    /// 告警重复的周期，单位是分钟。取值范围是 0 ～ 1440。
    pub alarm_period: u64,
    /// 告警发送通知的触发条件。
    ///
    /// `condition` 和 `alarm_level` 是一组配置，`multi_conditions` 是另一组配置，两组配置互斥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub condition: Option<String>,
    /// 告警级别，默认为 `0`。`0`：警告（Warn）；`1`：提醒（Info）；`2`：紧急（Critical）。
    ///
    /// `condition` 和 `alarm_level` 是一组配置，`multi_conditions` 是另一组配置，两组配置互斥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_level: Option<u64>,
    /// 多触发条件。
    ///
    /// `condition` 和 `alarm_level` 是一组配置，`multi_conditions` 是另一组配置，两组配置互斥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub multi_conditions: Option<Vec<MultiCondition>>,
    /// 是否开启告警策略。默认值为 `true`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<bool>,
    /// 用户自定义告警内容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub message_template: Option<String>,
    /// 用户自定义回调。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub call_back: Option<CallBackInfo>,
    /// 多维分析。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub analysis: Option<Vec<AnalysisDimensional>>,
    /// 分组触发状态。默认值 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_trigger_status: Option<bool>,
    /// 分组触发条件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_trigger_condition: Option<Vec<String>>,
    /// 标签描述列表，可以同时绑定标签到相应的告警策略。最大支持 10 个标签键值对，并且不能有重复的键值对。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 监控对象类型，默认为 `0`。`0`：执行语句共用监控对象；`1`：每个执行语句单独选择监控对象。
    ///
    /// 当值为 `1` 时，`alarm_targets` 元素个数不能超过 10 个，其中的 `number` 必须是从 1 开始的连续正整数，不能重复。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub monitor_object_type: Option<u64>,
    /// 告警附加分类信息列表，元素个数不能超过 20 个。
    ///
    /// - `key` 不能为空，不能重复，长度不能超过 50 个字符，字符限制见官方文档
    /// - `value` 长度不能超过 200 个字符
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub classifications: Option<Vec<AlarmClassification>>,
    /// 关联的日志服务告警通知渠道组列表，和 `monitor_notice` 互斥。通过 `DescribeAlarmNotices` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_notice_ids: Option<Vec<String>>,
    /// 关联的可观测平台通知模板，与 `alarm_notice_ids` 互斥，不能同时使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub monitor_notice: Option<MonitorNotice>,
}

/// `CreateAlarm` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56466>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAlarmResponse {
    /// 告警策略 ID。
    pub alarm_id: Option<String>,
}

/// `ModifyAlarm` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56459>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAlarmRequest {
    /// 告警策略 ID。通过 `DescribeAlarms` 获取。
    #[builder(into)]
    pub alarm_id: String,
    /// 告警策略名称。最大支持 255 个字节，不支持 `|`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 监控任务运行时间点。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub monitor_time: Option<MonitorTime>,
    /// 告警信息发送的触发条件。
    ///
    /// `condition` 和 `alarm_level` 是一组配置，`multi_conditions` 是另一组配置，两组配置互斥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub condition: Option<String>,
    /// 告警级别。`0`：警告（Warn）；`1`：提醒（Info）；`2`：紧急（Critical）。
    ///
    /// `condition` 和 `alarm_level` 是一组配置，`multi_conditions` 是另一组配置，两组配置互斥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_level: Option<u64>,
    /// 多触发条件。
    ///
    /// `condition` 和 `alarm_level` 是一组配置，`multi_conditions` 是另一组配置，两组配置互斥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub multi_conditions: Option<Vec<MultiCondition>>,
    /// 持续周期。持续满足触发条件 `trigger_count` 个周期后，再进行告警；最小值为 1，最大值为 2000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub trigger_count: Option<u64>,
    /// 告警重复的周期，单位是分钟。取值范围是 0 ～ 1440。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_period: Option<u64>,
    /// 监控对象列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_targets: Option<Vec<AlarmTarget>>,
    /// 是否开启告警策略。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<bool>,
    /// 用户自定义告警内容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub message_template: Option<String>,
    /// 用户自定义回调。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub call_back: Option<CallBackInfo>,
    /// 多维分析。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub analysis: Option<Vec<AnalysisDimensional>>,
    /// 分组触发状态。`true`：开启，`false`：关闭（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_trigger_status: Option<bool>,
    /// 分组触发条件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_trigger_condition: Option<Vec<String>>,
    /// 标签描述列表，可以同时绑定标签到相应的告警策略。最大支持 10 个标签键值对，并且不能有重复的键值对。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 监控对象类型。`0`：执行语句共用监控对象；`1`：每个执行语句单独选择监控对象。
    ///
    /// 当值为 `1` 时，`alarm_targets` 元素个数不能超过 10 个，其中的 `number` 必须是从 1 开始的连续正整数，不能重复。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub monitor_object_type: Option<u64>,
    /// 告警附加分类信息列表，元素个数不能超过 20 个。
    ///
    /// - `key` 不能为空，不能重复，长度不能超过 50 个字符，字符限制见官方文档
    /// - `value` 长度不能超过 200 个字符
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub classifications: Option<Vec<AlarmClassification>>,
    /// 关联的日志服务告警通知渠道组列表，和 `monitor_notice` 互斥。通过 `DescribeAlarmNotices` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_notice_ids: Option<Vec<String>>,
    /// 关联的可观测平台通知模板，与 `alarm_notice_ids` 互斥，不能同时使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub monitor_notice: Option<MonitorNotice>,
}

/// `DeleteAlarm` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56464>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAlarmRequest {
    /// 告警策略 ID。
    #[builder(into)]
    pub alarm_id: String,
}

/// `DescribeAlarms` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56461>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAlarmsRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 5。
    ///
    /// - `name`：按照告警策略名称过滤
    /// - `alarmId`：按照告警策略 ID 过滤
    /// - `topicId`：按照监控对象的日志主题 ID 过滤
    /// - `enable`：按照启用状态过滤，可选值：`1`、`t`、`T`、`TRUE`、`true`、`True`、`0`、`f`、`F`、`FALSE`、`false`、`False`，其它值将返回参数错误信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeAlarms` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56461>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAlarmsResponse {
    /// 告警策略列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alarms: Vec<AlarmInfo>,
    /// 符合查询条件的告警策略数目。
    pub total_count: Option<u64>,
}

/// `CreateAlarmNotice` 请求参数
///
/// 提供两种配置模式，二选一：
///
/// - 简易模式：填写 `type`、`notice_receivers`、`web_callbacks`
/// - 高级模式：填写 `notice_rules`，为不同类型的告警分别设定通知渠道，并支持告警升级
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56465>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAlarmNoticeRequest {
    /// 通知渠道组名称。最大支持 255 个字节，不支持 `|`。
    #[builder(into)]
    pub name: String,
    /// 标签描述列表，可以同时绑定标签到相应的通知渠道组。最大支持 50 个标签键值对，并且不能有重复的键值对。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 简易模式：需要发送通知的告警类型。
    ///
    /// `Trigger`：告警触发；`Recovery`：告警恢复；`All`：告警触发和告警恢复。
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 简易模式：通知接收对象。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notice_receivers: Option<Vec<NoticeReceiver>>,
    /// 简易模式：接口回调信息（包括企业微信、钉钉、飞书）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub web_callbacks: Option<Vec<WebCallback>>,
    /// 高级模式：通知规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notice_rules: Option<Vec<NoticeRule>>,
    /// 查询数据链接。`http://` 或者 `https://` 开头，不能以 `/` 结尾。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub jump_domain: Option<String>,
    /// 投递日志开关。`1`：关闭（默认值）；`2`：开启，此时 `deliver_config` 必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deliver_status: Option<u64>,
    /// 投递日志配置参数。当 `deliver_status` 开启时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deliver_config: Option<DeliverConfig>,
    /// 免登录操作告警开关。`1`：关闭；`2`：开启（默认值）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_shield_status: Option<u64>,
    /// 告警详情安全认证跳转开关。`1`：关闭（默认值）；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub secure_detail_status: Option<u64>,
    /// 统一设定自定义回调参数。
    ///
    /// - `true`：使用通知内容模板中的自定义回调参数覆盖告警策略中单独配置的请求头及请求内容
    /// - `false`：优先使用告警策略中单独配置的请求头及请求内容
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub callback_prioritize: Option<bool>,
}

/// `CreateAlarmNotice` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56465>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAlarmNoticeResponse {
    /// 告警模板 ID。
    pub alarm_notice_id: Option<String>,
}

/// `DeleteAlarmNotice` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56463>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAlarmNoticeRequest {
    /// 通知渠道组 ID。通过 `DescribeAlarmNotices` 获取。
    #[builder(into)]
    pub alarm_notice_id: String,
}

/// `ModifyAlarmNotice` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56458>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAlarmNoticeRequest {
    /// 通知渠道组 ID。通过 `DescribeAlarmNotices` 获取。
    #[builder(into)]
    pub alarm_notice_id: String,
    /// 标签描述列表，可以同时绑定标签到相应的通知渠道组。最大支持 10 个标签键值对，并且不能有重复的键值对。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 通知渠道组名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 通知类型。`Trigger`：告警触发；`Recovery`：告警恢复；`All`：告警触发和告警恢复。
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 通知接收对象。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notice_receivers: Option<Vec<NoticeReceiver>>,
    /// 接口回调信息（包括企业微信等）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub web_callbacks: Option<Vec<WebCallback>>,
    /// 通知规则。
    ///
    /// `type`、`notice_receivers` 和 `web_callbacks` 是一组配置，`notice_rules` 是另一组配置，两组配置互斥。
    /// 传其中一组数据，则另一组数据置空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notice_rules: Option<Vec<NoticeRule>>,
    /// 调用链接域名。`http://` 或者 `https://` 开头，不能以 `/` 结尾。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub jump_domain: Option<String>,
    /// 投递日志开关。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deliver_status: Option<u64>,
    /// 投递日志配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deliver_config: Option<DeliverConfig>,
    /// 免登录操作告警开关。`1`：关闭；`2`：开启（默认值）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_shield_status: Option<u64>,
    /// 告警详情安全认证跳转开关。`1`：关闭（默认值）；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub secure_detail_status: Option<u64>,
    /// 统一设定自定义回调参数。
    ///
    /// - `true`：使用通知内容模板中的自定义回调参数覆盖告警策略中单独配置的请求头及请求内容
    /// - `false`：优先使用告警策略中单独配置的请求头及请求内容
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub callback_prioritize: Option<bool>,
}

/// `DescribeAlarmNotices` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56462>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAlarmNoticesRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 5。
    ///
    /// - `name`：按照通知渠道组名称过滤
    /// - `alarmNoticeId`：按照通知渠道组 ID 过滤
    /// - `uid`：按照接收用户 ID 过滤
    /// - `groupId`：按照接收用户组 ID 过滤
    /// - `deliverFlag`：按照投递状态过滤。`1`：未启用；`2`：已启用；`3`：投递异常
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 是否需要返回通知渠道组配置的告警屏蔽统计状态数量信息，默认 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_alarm_shield_count: Option<bool>,
}

/// `DescribeAlarmNotices` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56462>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAlarmNoticesResponse {
    /// 告警通知模板列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alarm_notices: Vec<AlarmNotice>,
    /// 符合条件的告警通知模板总数。
    pub total_count: Option<u64>,
}

/// `CreateAlarmShield` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/103652>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAlarmShieldRequest {
    /// 通知渠道组 ID。通过 `DescribeAlarmNotices` 获取。
    #[builder(into)]
    pub alarm_notice_id: String,
    /// 屏蔽规则开始时间，秒级时间戳。
    pub start_time: i64,
    /// 屏蔽规则结束时间，秒级时间戳。需要大于当前时间。
    pub end_time: i64,
    /// 屏蔽类型。`1`：屏蔽所有通知；`2`：按照 `rule` 屏蔽匹配规则的通知。
    #[serde(rename = "Type")]
    pub r#type: u64,
    /// 屏蔽原因。
    #[builder(into)]
    pub reason: String,
    /// 屏蔽规则，`type` 为 `2` 时必填。规则填写方式详见产品文档。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule: Option<String>,
}

/// `CreateAlarmShield` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/103652>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAlarmShieldResponse {
    /// 屏蔽规则 ID。
    pub task_id: Option<String>,
}

/// `DeleteAlarmShield` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/103651>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAlarmShieldRequest {
    /// 屏蔽规则 ID。通过 `DescribeAlarmShields` 获取。
    #[builder(into)]
    pub task_id: String,
    /// 通知渠道组 ID。通过 `DescribeAlarmShields` 获取。
    #[builder(into)]
    pub alarm_notice_id: String,
}

/// `ModifyAlarmShield` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/103649>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAlarmShieldRequest {
    /// 屏蔽规则 ID。通过 `DescribeAlarmShields` 获取。
    #[builder(into)]
    pub task_id: String,
    /// 通知渠道组 ID。通过 `DescribeAlarmShields` 获取。
    #[builder(into)]
    pub alarm_notice_id: String,
    /// 屏蔽开始时间，秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<i64>,
    /// 屏蔽结束时间，秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<i64>,
    /// 屏蔽类型。`1`：屏蔽所有通知；`2`：按照 `rule` 屏蔽匹配规则的通知。
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<u64>,
    /// 屏蔽规则，`type` 为 `2` 时必填。规则填写方式详见产品文档。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule: Option<String>,
    /// 屏蔽原因。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub reason: Option<String>,
    /// 规则状态。`0`：未生效；`1`：生效中；`2`：已失效。
    ///
    /// 只有规则状态为生效中（`1`）时，才能将其修改为已失效（`2`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<u64>,
}

/// `DescribeAlarmShields` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/103650>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAlarmShieldsRequest {
    /// 通知渠道组 ID。通过 `DescribeAlarmNotices` 获取。
    #[builder(into)]
    pub alarm_notice_id: String,
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。
    ///
    /// - `taskId`：按照规则 ID 过滤
    /// - `status`：按照规则状态过滤。`0`：暂未生效；`1`：生效中；`2`：已失效
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeAlarmShields` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/103650>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAlarmShieldsResponse {
    /// 符合条件的规则总数目。
    pub total_count: Option<u64>,
    /// 告警屏蔽规则详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alarm_shields: Vec<AlarmShieldInfo>,
}

/// `CreateNoticeContent` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/111716>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateNoticeContentRequest {
    /// 模板名称。最大支持 255 个字节。
    #[builder(into)]
    pub name: String,
    /// 模板内容语言。`0`：中文；`1`：英文。
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<u64>,
    /// 模板详细配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notice_contents: Option<Vec<NoticeContent>>,
}

/// `CreateNoticeContent` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/111716>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateNoticeContentResponse {
    /// 通知内容配置 ID。
    pub notice_content_id: Option<String>,
}

/// `DeleteNoticeContent` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/111715>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteNoticeContentRequest {
    /// 通知内容模板 ID。通过 `DescribeNoticeContents` 获取。
    #[builder(into)]
    pub notice_content_id: String,
}

/// `ModifyNoticeContent` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/111713>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyNoticeContentRequest {
    /// 通知内容模板 ID。通过 `DescribeNoticeContents` 获取。
    #[builder(into)]
    pub notice_content_id: String,
    /// 通知内容模板名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 通知内容语言。`0`：中文；`1`：英文。
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<u64>,
    /// 通知内容模板详细信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notice_contents: Option<Vec<NoticeContent>>,
}

/// `DescribeNoticeContents` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/111714>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeNoticeContentsRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。
    ///
    /// - `name`：按照通知内容模板名称过滤
    /// - `noticeContentId`：按照通知内容模板 ID 过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeNoticeContents` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/111714>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeNoticeContentsResponse {
    /// 通知内容模板列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub notice_contents: Vec<NoticeContentTemplate>,
    /// 符合条件的通知内容模板总数。
    pub total_count: Option<u64>,
}

/// `CreateWebCallback` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/115231>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateWebCallbackRequest {
    /// 通知内容名称。最大支持 255 个字节。
    #[builder(into)]
    pub name: String,
    /// 渠道类型。`WeCom`：企业微信；`DingTalk`：钉钉；`Lark`：飞书；`Http`：自定义回调。
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// Webhook 地址。
    #[builder(into)]
    pub webhook: String,
    /// 请求方式，支持 `POST`、`PUT`。`type` 为 `Http` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub method: Option<String>,
    /// 密钥，最大支持 1024 个字节。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub key: Option<SecretString>,
}

impl CreateWebCallbackRequest {
    /// 暴露密钥明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn key(&self) -> Option<&str> {
        self.key.as_ref().map(|v| v.expose_secret())
    }
}

/// `CreateWebCallback` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/115231>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateWebCallbackResponse {
    /// 回调配置 ID。
    pub web_callback_id: Option<String>,
}

/// `DeleteWebCallback` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/115230>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteWebCallbackRequest {
    /// 告警渠道回调配置 ID。通过 `DescribeWebCallbacks` 获取。
    #[builder(into)]
    pub web_callback_id: String,
}

/// `ModifyWebCallback` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/115228>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyWebCallbackRequest {
    /// 告警渠道回调配置 ID。通过 `DescribeWebCallbacks` 获取。
    #[builder(into)]
    pub web_callback_id: String,
    /// 告警渠道回调配置名称。最大支持 255 个字节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 渠道类型。`WeCom`：企业微信；`DingTalk`：钉钉；`Lark`：飞书；`Http`：自定义回调。
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 回调地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub webhook: Option<String>,
    /// 请求方式，支持 `POST`、`PUT`。`type` 为 `Http` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub method: Option<String>,
    /// 密钥信息，最大支持 1024 个字节。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub key: Option<SecretString>,
}

impl ModifyWebCallbackRequest {
    /// 暴露密钥明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn key(&self) -> Option<&str> {
        self.key.as_ref().map(|v| v.expose_secret())
    }
}

/// `DescribeWebCallbacks` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/115229>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeWebCallbacksRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。
    ///
    /// - `name`：按照告警渠道回调配置名称过滤
    /// - `webCallbackId`：按照告警渠道回调配置 ID 过滤
    /// - `type`：按照渠道类型过滤，可选值：`WeCom`、`DingTalk`、`Lark`、`Http`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeWebCallbacks` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/115229>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWebCallbacksResponse {
    /// 告警渠道回调配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub web_callbacks: Vec<WebCallbackInfo>,
    /// 符合条件的通知内容配置总数。
    pub total_count: Option<u64>,
}

/// `DescribeAlertRecordHistory` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/90291>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAlertRecordHistoryRequest {
    /// 查询时间范围起始时间，毫秒级 Unix 时间戳。
    pub from: i64,
    /// 查询时间范围结束时间，毫秒级 Unix 时间戳。
    pub to: i64,
    /// 分页的偏移量，默认值为 `0`。
    pub offset: u64,
    /// 分页单页限制数目，最大值 `100`。
    pub limit: u64,
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。
    ///
    /// - `alertId`：按照告警策略 ID 过滤
    /// - `topicId`：按照监控对象 ID 过滤
    /// - `status`：按照告警状态过滤。`0`：未恢复；`1`：已恢复；`2`：已失效
    /// - `alarmLevel`：按照告警等级过滤。`0`：警告；`1`：提醒；`2`：紧急
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeAlertRecordHistory` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/90291>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAlertRecordHistoryResponse {
    /// 告警历史总数。
    pub total_count: Option<u64>,
    /// 告警历史详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub records: Vec<AlertHistoryRecord>,
}

/// `GetAlarmLog` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56460>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetAlarmLogRequest {
    /// 要查询的执行详情的起始时间，Unix 时间戳，单位 ms。
    pub from: i64,
    /// 要查询的执行详情的结束时间，Unix 时间戳，单位 ms。
    pub to: i64,
    /// 查询过滤条件，支持 SQL 语句。例如：
    ///
    /// - 按告警策略 ID 查询：`alert_id:"alarm-0745ec00-e605-xxxx-b50b-xxxxxxxxxxxx"`
    /// - 按监控对象 ID 查询：`monitored_object:"823d8bfa-76a7-xxxx-8399-8cda74d4009b"`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub query_string: Option<String>,
    /// 单次查询返回的执行详情条数，最大值为 `1000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 透传上次接口返回的 `context` 值，可获取后续更多日志，总计最多可获取 1 万条原始日志，过期时间 1 小时。
    ///
    /// - 透传该参数时，请勿修改除该参数外的其它参数
    /// - 仅当检索分析语句不包含 SQL 时有效
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub context: Option<String>,
    /// 原始日志是否按时间排序返回，可选值：`asc`（升序）、`desc`（降序），默认为 `desc`。
    ///
    /// 仅当检索分析语句不包含 SQL 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort: Option<String>,
    /// 检索结果返回方式。两种返回方式在编码格式上有少量区别，建议使用 `true`。
    ///
    /// - `true`：使用新的返回方式，输出参数 `analysis_records` 和 `columns` 有效
    /// - `false`：使用老的返回方式，输出参数 `analysis_results` 和 `col_names` 有效
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub use_new_analysis: Option<bool>,
}

/// `GetAlarmLog` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56460>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetAlarmLogResponse {
    /// 加载后续详情的 Context。
    pub context: Option<String>,
    /// 指定时间范围内的告警执行详情是否完整返回。
    pub list_over: Option<bool>,
    /// 返回的结果是否为 SQL 分析结果。
    pub analysis: Option<bool>,
    /// 分析结果的列名。如果查询语句有 SQL 查询，则返回查询字段的列名，否则为空。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub col_names: Vec<String>,
    /// 执行详情查询结果。查询语句有 SQL 时可能为空。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub results: Vec<LogInfo>,
    /// 执行详情统计分析结果。查询语句有 SQL 时返回统计结果，否则可能为空。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub analysis_results: Vec<LogItems>,
    /// 执行详情统计分析结果，`use_new_analysis` 为 `true` 时有效。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub analysis_records: Vec<String>,
    /// 分析结果的列属性，`use_new_analysis` 为 `true` 时有效。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub columns: Vec<Column>,
}
