//! 控制台定制（DataSight 控制台、控制台分享、云产品指标订阅）相关接口的请求、响应与数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::common::{Filter, Tag};
use super::metric_types::{InstanceConfig, InstanceData, MetricConfig, MetricSubscribeInfo};

/// `CreateConsole` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129856>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateConsoleRequest {
    /// 访问方式。`public`：公网；`internal`：内网。
    #[builder(into)]
    pub access_mode: Vec<String>,
    /// 登录方式。`0`：账号密码鉴权；`1`：匿名登录；`2`：第三方认证登录。
    pub login_mode: u64,
    /// 自定义域名前缀。
    #[builder(into)]
    pub domain_prefix: String,
    /// 用户账号信息，“账号密码鉴权”登录方式必传。
    ///
    /// `secret_id` + `secret_key` 或 `role_arn` 需要传其中一种。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub accounts: Option<Vec<ConsoleAccount>>,
    /// 匿名登录账号信息，“匿名登录”登录方式必传。
    ///
    /// `secret_id` + `secret_key` 或 `role_arn` 需要传其中一种。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub anonymous_login: Option<AnonymousLoginInfo>,
    /// 内网类型，默认为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub intranet_type: Option<u64>,
    /// 内网地域，如 `ap-guangzhou`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub intranet_region: Option<String>,
    /// 内网私有网络 VpcId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_id: Option<String>,
    /// 内网子网 SubnetId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// Auth 角色信息，“第三方认证登录”登录方式必传。
    ///
    /// `secret_id` + `secret_key` 或 `role_arn` 需要传其中一种。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auth_roles: Option<Vec<AuthRoleInfo>>,
    /// 标签描述列表。最大支持 10 个标签键值对，同一个资源只能绑定到同一个标签键下。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 自定义隐藏参数，如 `hideTopNav`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hide_params: Option<Vec<String>>,
    /// 访问控制规则。
    ///
    /// “第三方认证登录”登录方式必传 `access_mode` 为 `internal` 且 `action` 为 `ACCEPT` 的规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub access_control_rules: Option<Vec<AccessControlRule>>,
    /// 备注。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remarks: Option<String>,
    /// 自定义显示菜单，如 `/cls/search`、`/cls/dashboard`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub menus: Option<Vec<String>>,
}

/// `CreateConsole` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129856>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateConsoleResponse {
    /// DataSight 控制台 ID。
    pub console_id: Option<String>,
}

/// `DeleteConsole` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129855>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteConsoleRequest {
    /// DataSight 控制台 ID。
    #[builder(into)]
    pub console_id: String,
}

/// `ModifyConsole` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129853>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyConsoleRequest {
    /// DataSight 控制台 ID。
    #[builder(into)]
    pub console_id: String,
    /// 访问方式。`public`：公网；`internal`：内网。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub access_mode: Option<Vec<String>>,
    /// 登录方式。`0`：账号密码鉴权；`1`：匿名登录；`2`：第三方认证登录。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub login_mode: Option<u64>,
    /// 自定义域名前缀。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain_prefix: Option<String>,
    /// 用户账号信息，“账号密码鉴权”登录方式必传。
    ///
    /// 如果 `secret_id`、`secret_key`、`role_arn` 都不传，表示不修改这部分鉴权信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub accounts: Option<Vec<ConsoleAccount>>,
    /// 匿名登录账号信息，“匿名登录”登录方式必传。
    ///
    /// 如果 `secret_id`、`secret_key`、`role_arn` 都不传，表示不修改这部分鉴权信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub anonymous_login: Option<AnonymousLoginInfo>,
    /// 内网类型，默认为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub intranet_type: Option<u64>,
    /// 内网地域，如 `ap-guangzhou`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub intranet_region: Option<String>,
    /// 内网私有网络 VpcId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_id: Option<String>,
    /// 内网子网 SubnetId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// Auth 用户角色信息，“第三方认证登录”登录方式必传。
    ///
    /// 如果 `secret_id`、`secret_key`、`role_arn` 都不传，表示不修改这部分鉴权信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auth_roles: Option<Vec<AuthRoleInfo>>,
    /// 自定义隐藏参数，如 `hideTopNav`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hide_params: Option<Vec<String>>,
    /// 访问控制规则。
    ///
    /// “第三方认证登录”登录方式必传 `access_mode` 为 `internal` 且 `action` 为 `ACCEPT` 的规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub access_control_rules: Option<Vec<AccessControlRule>>,
    /// 备注。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remarks: Option<String>,
    /// 自定义显示菜单，如 `/cls/search`、`/cls/dashboard`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub menus: Option<Vec<String>>,
}

/// `ModifyConsole` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129853>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyConsoleResponse {
    /// DataSight 控制台 ID。
    pub console_id: Option<String>,
}

/// `DescribeConsoles` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129854>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConsolesRequest {
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `100`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件。
    ///
    /// - `DomainPrefix`：按照域名前缀过滤
    /// - `ConsoleId`：按照 DataSight 实例 ID 过滤
    /// - `tagKey`：按照标签键过滤
    /// - `tag:tagKey`：按照标签键值对过滤，`tagKey` 使用具体的标签键进行替换，例如 `tag:exampleKey`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeConsoles` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129854>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConsolesResponse {
    /// DataSight 控制台实例列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub consoles: Vec<Console>,
    /// 实例总数。
    pub total_count: Option<u64>,
}

/// `CreateConsoleSharing` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/109800>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateConsoleSharingRequest {
    /// 免密分享配置。
    pub sharing_config: ConsoleSharingConfig,
}

/// `CreateConsoleSharing` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/109800>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateConsoleSharingResponse {
    /// 免密分享链接。
    pub sharing_url: Option<String>,
    /// 免密分享链接 ID。
    pub sharing_id: Option<String>,
}

/// `DeleteConsoleSharing` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/109799>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteConsoleSharingRequest {
    /// 免密分享 ID。通过 `DescribeConsoleSharingList` 或 `CreateConsoleSharing` 获取。
    #[builder(into)]
    pub sharing_id: String,
}

/// `DescribeConsoleSharingList` 请求参数
///
/// 官方接口无业务入参。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/109798>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConsoleSharingListRequest {}

/// `DescribeConsoleSharingList` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/109798>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConsoleSharingListResponse {
    /// 分页的总数目。
    pub total_count: Option<u64>,
    /// 控制台免密分享列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub console_sharing_infos: Vec<ConsoleSharingInfo>,
}

/// `ModifyConsoleSharing` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/109797>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyConsoleSharingRequest {
    /// 免密分享 ID。通过 `DescribeConsoleSharingList` 或 `CreateConsoleSharing` 获取。
    #[builder(into)]
    pub sharing_id: String,
    /// 指定分享链接有效期，单位：毫秒，最长可设定有效期为 30 天。
    pub duration_milliseconds: u64,
}

/// `CreateMetricSubscribe` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126723>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateMetricSubscribeRequest {
    /// 名称，长度不超过 64 字符，以字母开头，接受 `0-9`、`a-z`、`A-Z`、`_`、`-` 和中文字符。
    #[builder(into)]
    pub name: String,
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 云产品命名空间，如 `QCE/CVM`。
    #[builder(into)]
    pub namespace: String,
    /// 指标配置信息。
    #[builder(into)]
    pub metrics: Vec<MetricConfig>,
    /// 实例配置。
    pub instance_info: InstanceConfig,
}

/// `CreateMetricSubscribe` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126723>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateMetricSubscribeResponse {
    /// 配置 ID。
    pub task_id: Option<String>,
}

/// `DeleteMetricSubscribe` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126722>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteMetricSubscribeRequest {
    /// 指标采集任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 指标采集任务配置的日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
}

/// `DescribeMetricSubscribePreview` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126720>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMetricSubscribePreviewRequest {
    /// 云产品命名空间，如 `QCE/CVM`。
    #[builder(into)]
    pub namespace: String,
    /// 指标配置信息。
    #[builder(into)]
    pub metrics: Vec<MetricConfig>,
    /// 实例配置。
    pub instance_info: InstanceConfig,
}

/// `DescribeMetricSubscribePreview` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126720>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMetricSubscribePreviewResponse {
    /// 总数量。
    pub total_count: Option<u64>,
    /// 成功数量。
    pub success_count: Option<u64>,
    /// 失败数量。
    pub fail_count: Option<u64>,
    /// 成功实例数据。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub success_instances: Vec<InstanceData>,
    /// 失败实例数据。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub fail_instances: Vec<InstanceData>,
}

/// `ModifyMetricSubscribe` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126718>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMetricSubscribeRequest {
    /// 指标采集任务的日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 指标采集任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 名称，长度不超过 64 字符，以字母开头，接受 `0-9`、`a-z`、`A-Z`、`_`、`-` 和中文字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 云产品命名空间，如 `QCE/CVM`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub namespace: Option<String>,
    /// 指标配置信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metrics: Option<Vec<MetricConfig>>,
    /// 实例配置信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_info: Option<InstanceConfig>,
    /// 任务状态。`1`：未启用；`2`：启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable: Option<u64>,
}

/// `DescribeMetricCorrectDimension` 请求参数
///
/// 官方文档的输入、输出参数表均未列出业务字段。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126721>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMetricCorrectDimensionRequest {}

/// `DescribeMetricSubscribes` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126719>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMetricSubscribesRequest {
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。
    ///
    /// - `taskId`：按照配置 ID 过滤
    /// - `name`：按照配置名称过滤
    /// - `status`：按照配置状态标记过滤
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

/// `DescribeMetricSubscribes` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126719>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMetricSubscribesResponse {
    /// 总数目。
    pub total_count: Option<u64>,
    /// 指标订阅配置信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub datas: Vec<MetricSubscribeInfo>,
}

/// DataSight 控制台用户账号信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConsoleAccount {
    /// 用户名。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub user_name: String,
    /// 用户密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        serialize_with = "tencent_cloud_common::serialize_secret",
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    #[builder(into)]
    pub password: SecretString,
    /// 腾讯云账号 SecretId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub secret_id: Option<String>,
    /// 腾讯云账号 SecretKey。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub secret_key: Option<SecretString>,
    /// 电子邮箱，用于发送验证码。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub email: Option<String>,
    /// 角色的资源描述，可在访问管理中点击角色名获取。
    ///
    /// DataSight 将扮演此角色，使用此角色的临时密钥来发起 API 请求。格式如 `qcs::cam::uin/12345678:roleName/testRoleName`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_arn: Option<String>,
}

impl ConsoleAccount {
    /// 暴露用户密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> &str {
        self.password.expose_secret()
    }

    /// 暴露 SecretKey 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn secret_key(&self) -> Option<&str> {
        self.secret_key.as_ref().map(|v| v.expose_secret())
    }
}

/// DataSight 内网匿名登录账号信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AnonymousLoginInfo {
    /// 匿名登录账号 SecretId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub secret_id: Option<String>,
    /// 匿名登录账号 SecretKey。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub secret_key: Option<SecretString>,
    /// 角色的资源描述，可在访问管理中点击角色名获取。
    ///
    /// DataSight 将扮演此角色，使用此角色的临时密钥来发起 API 请求。格式如 `qcs::cam::uin/12345678:roleName/testRoleName`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_arn: Option<String>,
}

impl AnonymousLoginInfo {
    /// 暴露 SecretKey 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn secret_key(&self) -> Option<&str> {
        self.secret_key.as_ref().map(|v| v.expose_secret())
    }
}

/// DataSight 第三方验证登录角色配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AuthRoleInfo {
    /// Auth 角色名称。
    #[builder(into)]
    pub role_name: String,
    /// Auth 角色对应权限 SecretId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub secret_id: Option<String>,
    /// Auth 角色对应权限 SecretKey。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub secret_key: Option<SecretString>,
    /// 角色的资源描述，可在访问管理中点击角色名获取。
    ///
    /// DataSight 将扮演此角色，使用此角色的临时密钥来发起 API 请求。格式如 `qcs::cam::uin/12345678:roleName/testRoleName`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_arn: Option<String>,
}

impl AuthRoleInfo {
    /// 暴露 SecretKey 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn secret_key(&self) -> Option<&str> {
        self.secret_key.as_ref().map(|v| v.expose_secret())
    }
}

/// DataSight 访问控制规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccessControlRule {
    /// 网段或 IP，支持 IPv4 或 IPv6，如 `0.0.0.0/16`。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub cidr_blocks: Vec<String>,
    /// `ACCEPT` 或 `DROP`。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub action: String,
    /// 访问方式。`public`：公网；`internal`：内网。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub access_mode: String,
}

/// DataSight 控制台实例
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Console {
    /// DataSight 控制台 ID。
    pub console_id: Option<String>,
    /// 访问方式。`public`：公网；`internal`：内网。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub access_mode: Vec<String>,
    /// 登录方式。`0`：账号密码鉴权；`1`：匿名登录；`2`：第三方认证登录。
    pub login_mode: Option<u64>,
    /// 自定义域名前缀。
    pub domain_prefix: Option<String>,
    /// 用户账号信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub accounts: Vec<ConsoleAccount>,
    /// 内网类型，默认为 `0`。
    pub intranet_type: Option<u64>,
    /// 内网地域。
    pub intranet_region: Option<String>,
    /// 内网私有网络 VpcId。
    pub vpc_id: Option<String>,
    /// 内网子网 SubnetId。
    pub subnet_id: Option<String>,
    /// 匿名登录账号信息。
    pub anonymous_login: Option<AnonymousLoginInfo>,
    /// Auth 用户角色信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub auth_roles: Vec<AuthRoleInfo>,
    /// 绑定的标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 自定义隐藏参数。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub hide_params: Vec<String>,
    /// 访问控制规则。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub access_control_rules: Vec<AccessControlRule>,
    /// 备注。
    pub remarks: Option<String>,
    /// 自定义显示菜单。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub menus: Vec<String>,
    /// 公网访问域名。
    pub domain: Option<String>,
    /// 内网访问域名。
    pub intranet_domain: Option<String>,
}

/// 控制台分享配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConsoleSharingConfig {
    /// 分享链接名称。
    #[builder(into)]
    pub name: String,
    /// 分享类型。`1`：仪表盘；`2`：检索页。
    #[serde(rename = "Type")]
    pub r#type: u64,
    /// 分享链接有效期，单位：毫秒，最长支持 30 天。
    pub duration_milliseconds: u64,
    /// 允许访问的资源列表，目前仅支持一个 Resource，如 `qcs::cls::uin/10000xxxxx:dashboard/dashboard-xx`。
    #[builder(into)]
    pub resources: Vec<String>,
    /// 分享链接域名。
    ///
    /// - 公网匿名分享：填写 `clsshare.com`
    /// - DataSight 内网匿名分享（若开启）：DataSight 内网域名
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain: Option<String>,
    /// 分享链接加密访问验证码，敏感字段，受 [`SecretString`] 保护。
    ///
    /// 支持 `0-9` 和 `a-z`（不区分大小写）在内的 6 个字符，可为空，代表免验证码访问。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub verify_code: Option<SecretString>,
    /// 默认查询范围的开始时间点，支持绝对时间（13 位 Unix 时间戳）或相对时间表达式，如 `now-7d`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 默认查询范围的结束时间点，支持绝对时间（13 位 Unix 时间戳）或相对时间表达式，如 `now`。需大于开始时间点。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
    /// 仅当 `start_time` / `end_time` 为相对时间时使用，基于该值计算绝对时间，默认为创建时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub now_time: Option<i64>,
    /// 默认的检索分析语句，仅当 `type` 为 `2` 时使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub params: Option<Vec<ConsoleSharingParam>>,
    /// 是否锁定检索分析时间范围，不允许访问者自行修改。默认不锁定（`false`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_lock_time_range: Option<bool>,
    /// 是否锁定日志检索语句，不允许访问者自行修改。默认不锁定（`false`）。
    ///
    /// 在检索页分享中表示检索语句锁定状态；在仪表盘中表示过滤变量锁定状态。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_lock_query: Option<bool>,
    /// 检索页分享是否允许访问者下载日志，默认不允许（`false`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_support_log_export: Option<bool>,
}

impl ConsoleSharingConfig {
    /// 暴露分享链接验证码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn verify_code(&self) -> Option<&str> {
        self.verify_code.as_ref().map(|v| v.expose_secret())
    }
}

/// 控制台分享链接参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConsoleSharingParam {
    /// 名称，如 `query`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<String>,
}

/// 控制台分享信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConsoleSharingInfo {
    /// 分享 ID。
    pub sharing_id: Option<String>,
    /// 分享链接。
    pub sharing_url: Option<String>,
    /// 匿名分享配置信息。
    pub sharing_config: Option<ConsoleSharingConfig>,
    /// 过期时间，毫秒级时间戳。
    pub expired_time: Option<i64>,
    /// 创建时间，毫秒级时间戳。
    pub create_time: Option<i64>,
    /// 修改时间，毫秒级时间戳。
    pub update_time: Option<i64>,
    /// 分享链接状态。
    ///
    /// - `1`：正常
    /// - `-1`：因内容安全审查异常导致被封禁（存在于使用公网域名分享时）
    pub status: Option<i64>,
    /// 内容安全审查结果码。
    ///
    /// `10001`：广告；`20001`：政治；`20002`：色情；`20004`：社会事件；`20011`：暴力；`20012`：低俗；
    /// `20006`：违法犯罪；`20007`：谩骂；`20008`：欺诈；`20013`：版权；`20104`：谣言；`21000`：其他；
    /// `10086`：聚合；`24001`：暴恐；`20472`：违法；`24005`：社会。
    pub content_safety_code: Option<u64>,
}
