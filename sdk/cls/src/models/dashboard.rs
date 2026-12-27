//! 仪表盘与仪表盘订阅相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::{Filter, Tag};

/// `CreateDashboard` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127511>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDashboardRequest {
    /// 仪表盘名称。
    #[builder(into)]
    pub dashboard_name: String,
    /// 仪表盘配置数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data: Option<String>,
    /// 标签描述列表。最大支持 10 个标签键值对，同一个资源只能绑定到同一个标签键下。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateDashboard` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127511>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDashboardResponse {
    /// 仪表盘 ID。
    pub dashboard_id: Option<String>,
}

/// `DeleteDashboard` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127510>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDashboardRequest {
    /// 仪表盘 ID。
    #[builder(into)]
    pub dashboard_id: String,
}

/// `ModifyDashboard` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/127509>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDashboardRequest {
    /// 仪表盘 ID。通过 `DescribeDashboards` 获取。
    #[builder(into)]
    pub dashboard_id: String,
    /// 仪表盘名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dashboard_name: Option<String>,
    /// 仪表盘配置数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data: Option<String>,
    /// 标签描述列表。最大支持 10 个标签键值对，同一个资源只能绑定到同一个标签键下。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `DescribeDashboards` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95636>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDashboardsRequest {
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。
    ///
    /// - `dashboardId`：按照仪表盘 ID 过滤
    /// - `dashboardName`：按照仪表盘名字模糊搜索过滤
    /// - `dashboardRegion`：按照仪表盘地域过滤（兼容老的仪表盘），如 `ap-guangzhou`
    /// - `tagKey`：按照标签键过滤
    /// - `tag:tagKey`：按照标签键值对过滤，`tagKey` 使用具体的标签键进行替换
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 按照日志主题 ID 和地域 ID 过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id_region_filter: Option<Vec<TopicIdAndRegion>>,
}

/// `DescribeDashboards` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95636>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDashboardsResponse {
    /// 仪表盘的数量。
    pub total_count: Option<u64>,
    /// 仪表盘详细明细。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dashboard_infos: Vec<DashboardInfo>,
}

/// `CreateDashboardSubscribe` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/105781>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDashboardSubscribeRequest {
    /// 仪表盘订阅名称。不能为空，长度不能超过 128 字节，不能包含字符 `|`。
    #[builder(into)]
    pub name: String,
    /// 仪表盘 ID。通过 `DescribeDashboards` 获取。
    #[builder(into)]
    pub dashboard_id: String,
    /// 订阅时间 cron 表达式，格式为 `{秒数} {分钟} {小时} {日期} {月份} {星期}`，如 `0 40 20 * * ?`。
    ///
    /// 其中有效数据为分钟、小时、日期、月份、星期。
    ///
    /// - 秒数、分钟：0 ～ 59
    /// - 小时：0 ～ 23
    /// - 日期：1 ～ 31，以及 `L`（当月最后一天）
    /// - 月份：1 ～ 12
    /// - 星期：0 ～ 6，`0` 为星期日，`6` 为星期六
    #[builder(into)]
    pub cron: String,
    /// 仪表盘订阅数据。
    pub subscribe_data: DashboardSubscribeData,
}

/// `DeleteDashboardSubscribe` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/105780>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDashboardSubscribeRequest {
    /// 仪表盘订阅记录 ID。通过 `DescribeDashboardSubscribes` 获取。
    pub id: u64,
}

/// `ModifyDashboardSubscribe` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/105778>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDashboardSubscribeRequest {
    /// 仪表盘订阅 ID。通过 `DescribeDashboardSubscribes` 获取。
    pub id: u64,
    /// 仪表盘 ID。通过 `DescribeDashboards` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dashboard_id: Option<String>,
    /// 仪表盘订阅名称。最大支持 128 个字符，且不支持 `|` 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 订阅时间 cron 表达式，格式为 `{秒数} {分钟} {小时} {日期} {月份} {星期}`，如 `0 0 10 * * ?`。
    ///
    /// 其中有效数据为分钟、小时、日期、月份、星期。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cron: Option<String>,
    /// 仪表盘订阅数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subscribe_data: Option<DashboardSubscribeData>,
}

/// `DescribeDashboardSubscribes` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/105779>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDashboardSubscribesRequest {
    /// 过滤条件。`dashboardId`：按照仪表盘 ID 过滤。
    ///
    /// 每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。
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

/// `DescribeDashboardSubscribes` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/105779>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDashboardSubscribesResponse {
    /// 仪表盘订阅列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dashboard_subscribe_infos: Vec<DashboardSubscribeInfo>,
    /// 总数目。
    pub total_count: Option<u64>,
}

/// `SearchDashboardSubscribe` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/105777>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SearchDashboardSubscribeRequest {
    /// 仪表盘 ID。通过 `DescribeDashboards` 获取。
    #[builder(into)]
    pub dashboard_id: String,
    /// 仪表盘订阅数据。
    pub subscribe_data: DashboardSubscribeData,
    /// 仪表盘订阅 ID。通过 `DescribeDashboardSubscribes` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub id: Option<u64>,
    /// 仪表盘订阅名称。通过 `DescribeDashboardSubscribes` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
}

/// 仪表盘 topic 与地域信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopicIdAndRegion {
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 日志主题所在的地域 ID，如 `1`（广州）、`4`（上海）、`8`（北京），完整对应关系见官方文档。
    pub region_id: u64,
}

/// 仪表盘信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DashboardInfo {
    /// 仪表盘 ID。
    pub dashboard_id: Option<String>,
    /// 仪表盘名字。
    pub dashboard_name: Option<String>,
    /// 仪表盘数据。
    pub data: Option<String>,
    /// 创建仪表盘的时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub create_time: Option<String>,
    /// 非空则表示创建该日志主题的服务方 Uin。
    pub assumer_uin: Option<u64>,
    /// 非空则表示创建该日志主题的服务方使用的角色。
    pub role_name: Option<String>,
    /// 非空则表示创建该日志主题的服务方名称。
    pub assumer_name: Option<String>,
    /// 日志主题绑定的标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 仪表盘所在地域，为了兼容老的地域。
    pub dashboard_region: Option<String>,
    /// 修改仪表盘的时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub update_time: Option<String>,
    /// 仪表盘对应的 topic 相关信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dashboard_topic_infos: Vec<DashboardTopicInfo>,
}

/// 仪表盘关联的 topic 信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DashboardTopicInfo {
    /// 主题 ID。
    pub topic_id: Option<String>,
    /// topic 所在的地域，如 `ap-guangzhou`。
    pub region: Option<String>,
}

/// 仪表盘订阅信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DashboardSubscribeInfo {
    /// 仪表盘订阅 ID。
    pub id: Option<u64>,
    /// 仪表盘订阅名称。
    pub name: Option<String>,
    /// 仪表盘 ID。
    pub dashboard_id: Option<String>,
    /// 仪表盘订阅时间，如 `0 0 10 * * ?`。
    pub cron: Option<String>,
    /// 仪表盘订阅数据。
    pub subscribe_data: Option<DashboardSubscribeData>,
    /// 仪表盘订阅记录创建时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub create_time: Option<String>,
    /// 仪表盘订阅记录更新时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub update_time: Option<String>,
    /// 仪表盘订阅记录最后一次发送成功时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub last_time: Option<String>,
    /// 腾讯云主账号 ID。
    pub uin: Option<u64>,
    /// 腾讯云主账号下的子账号 ID。
    pub sub_uin: Option<u64>,
    /// 仪表盘订阅记录最后一次发送的状态。
    ///
    /// `success`：全部发送成功；`fail`：未发送；`partialSuccess`：部分发送成功。
    pub last_status: Option<String>,
}

/// 仪表盘订阅相关数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DashboardSubscribeData {
    /// 仪表盘订阅通知方式。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub notice_modes: Vec<DashboardNoticeMode>,
    /// 仪表盘订阅时间，如 `["now-5m", "now"]`，为空表示取仪表盘默认的时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dashboard_time: Option<Vec<String>>,
    /// 仪表盘订阅模板变量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_variables: Option<Vec<DashboardTemplateVariable>>,
    /// 时区，如 `Asia/Shanghai`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub timezone: Option<String>,
    /// 语言。`zh`：中文；`en`：英文。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subscribe_language: Option<String>,
    /// 调用链接域名。`http://` 或者 `https://` 开头，不能以 `/` 结尾。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub jump_domain: Option<String>,
    /// 自定义跳转链接。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub jump_url: Option<String>,
}

/// 仪表盘订阅通知方式
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DashboardNoticeMode {
    /// 仪表盘通知方式。
    ///
    /// - `Uin`：腾讯云用户
    /// - `Group`：腾讯云用户组
    /// - `WeCom`：企业微信回调
    /// - `Email`：自定义邮件
    /// - `DingTalk`：钉钉
    /// - `Lark`：飞书
    #[builder(into)]
    pub receiver_type: String,
    /// 通知方式对应的值。
    ///
    /// - `WeCom`、`DingTalk`、`Lark`：必须为空，且 `url` 必填
    /// - `Uin`：用户 ID；`Group`：用户组 ID；`Email`：用户邮箱。均为必填，且 `url` 必须为空
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub values: Option<Vec<String>>,
    /// 仪表盘通知渠道，支持 `Email`、`Sms`、`WeChat`、`Phone`。
    ///
    /// `receiver_type` 为 `Email` 或 `WeCom` 时无效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub receiver_channels: Option<Vec<String>>,
    /// 回调地址。
    ///
    /// `receiver_type` 为 `WeCom`、`DingTalk`、`Lark` 时必填，为 `Uin`、`Group`、`Email` 时必须为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub url: Option<String>,
}

/// 仪表盘订阅模板变量
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DashboardTemplateVariable {
    /// key 的值。
    #[builder(into)]
    pub key: String,
    /// key 对应的取值。
    #[builder(into)]
    pub values: Vec<String>,
}
