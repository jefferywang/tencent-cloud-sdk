//! 账号相关接口的请求、响应与数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

/// 账号信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Account {
    /// 账号名称。示例值：`testuser`
    #[builder(into)]
    pub user: String,
    /// 账号的主机地址。示例值：`%`
    #[builder(into)]
    pub host: String,
}

/// 账号详细信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccountInfo {
    /// 账号备注信息。示例值：`your note`
    pub notes: Option<String>,
    /// 账号的域名。示例值：`%`
    pub host: Option<String>,
    /// 账号的名称。示例值：`root`
    pub user: Option<String>,
    /// 账号信息修改时间。示例值：`2020-09-09 16:40:30`
    pub modify_time: Option<String>,
    /// 修改密码的时间。示例值：`2020-09-09 16:40:30`
    pub modify_password_time: Option<String>,
    /// 用户最大可用实例连接数。示例值：`10240`
    pub max_user_connections: Option<u64>,
    /// 用户账号是否开启了密码轮转。示例值：`true`
    pub open_cam: Option<bool>,
    /// 账号锁定状态。MySQL 5.7 版本及以上支持此功能。
    ///
    /// - `locked`：账号已锁定
    /// - `normal`：账号正常
    /// - `not_supported`：此实例的账号不支持锁定
    pub account_lock_status: Option<String>,
}

/// 数据库权限
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DatabasePrivilege {
    /// 权限信息。示例值：`["CREATE","DROP"]`
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub privileges: Vec<String>,
    /// 数据库名。示例值：`db1`
    #[builder(into)]
    pub database: String,
}

/// 数据库表权限
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TablePrivilege {
    /// 数据库名。示例值：`db1`
    #[builder(into)]
    pub database: String,
    /// 数据库表名。示例值：`table1`
    #[builder(into)]
    pub table: String,
    /// 权限信息。示例值：`["SELECT","INSERT"]`
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub privileges: Vec<String>,
}

/// 列权限信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ColumnPrivilege {
    /// 数据库名。示例值：`db1`
    #[builder(into)]
    pub database: String,
    /// 数据库表名。示例值：`andy_table1`
    #[builder(into)]
    pub table: String,
    /// 数据库列名。示例值：`user_email_address`
    #[builder(into)]
    pub column: String,
    /// 权限信息。示例值：`["SELECT","INSERT"]`
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub privileges: Vec<String>,
}

/// 权限组
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrivilegeGroup {
    /// 全局权限。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub global_privileges: Option<Vec<String>>,
    /// 数据库权限。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub database_privileges: Option<Vec<DatabasePrivilege>>,
    /// 表权限。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub table_privileges: Option<Vec<TablePrivilege>>,
    /// 列权限。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub column_privileges: Option<Vec<ColumnPrivilege>>,
}

/// 创建 SSM 账号相关信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SSMCreateAccountInfos {
    /// 是否开启 SSM 托管。`true`：开启托管；`false`：不开启托管。
    #[serde(rename = "IsOpenSSM", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_open_ssm: Option<bool>,
    /// 是否创建轮转账号。`true`：创建轮转账号；`false`：创建非轮转账号。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_rotation_account: Option<bool>,
    /// 凭据名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub secret_name: Option<String>,
    /// KMS CMK ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub kms_key_id: Option<String>,
    /// 密钥类型。`0`：KMS 密码；`1`：软件密钥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encrypt_type: Option<u64>,
    /// 是否开启轮转。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_rotation: Option<bool>,
    /// 轮转周期。示例值：`31`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rotation_frequency: Option<u64>,
    /// 权限列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub privileges_list: Option<PrivilegeGroup>,
    /// 独享版 KMS 集群 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub kms_hsm_cluster_id: Option<String>,
}

/// 创建账号信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDBAccount {
    /// 账号名称。示例值：`user_a`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user: Option<String>,
    /// 主机名。示例值：`%`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host: Option<String>,
    /// 开始 SSM 托管的相关信息。
    #[serde(rename = "SSMInfos", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ssm_infos: Option<SSMCreateAccountInfos>,
}

/// 删除账号信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteDBAccount {
    /// 用户名。示例值：`account_a`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user: Option<String>,
    /// 主机名。示例值：`%`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host: Option<String>,
    /// 凭据名称。示例值：`sec-testa`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub secret_name: Option<String>,
    /// 保留时间，`0` 表示立即删除（最大 30 天）。示例值：`2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub recovery_window_in_days: Option<u64>,
    /// 删除模式。`0`：仅删除凭据；`1`：删除凭据和账号。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_mode: Option<u64>,
}

/// `CreateAccounts` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17502>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAccountsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 云数据库账号。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub accounts: Option<Vec<Account>>,
    /// 新账户的密码。敏感字段，受 [`SecretString`] 保护。
    ///
    /// - 在 8 ～ 64 位字符数以内（推荐 12 位以上）。
    /// - 至少包含其中两项：小写字母 a ~ z 或大写字母 A ～ Z；数字 0 ～ 9；`_+-,&=!@#$%^*()./`。
    /// - 不能包含非法字符。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 备注信息。最多支持输入 255 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 新账户最大可用连接数，默认值为 `10240`，最大可设置值为 `10240`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_user_connections: Option<u64>,
    /// 创建账号时的完整信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub create_accounts: Option<Vec<CreateDBAccount>>,
}

impl CreateAccountsRequest {
    /// 暴露新账户密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        self.password.as_ref().map(|v| v.expose_secret())
    }
}

/// `CreateAccounts` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17502>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAccountsResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `DeleteAccounts` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17501>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAccountsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 云数据库账号。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub accounts: Option<Vec<Account>>,
    /// 待删除账号的完整信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_accounts: Option<Vec<DeleteDBAccount>>,
}

/// `DeleteAccounts` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17501>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteAccountsResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `DescribeAccountPrivileges` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17500>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAccountPrivilegesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 数据库的账号名称。可通过 `DescribeAccounts` 接口获取。
    #[builder(into)]
    pub user: String,
    /// 数据库的账号域名。可通过 `DescribeAccounts` 接口获取。
    #[builder(into)]
    pub host: String,
}

/// `DescribeAccountPrivileges` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17500>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAccountPrivilegesResponse {
    /// 全局权限数组。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub global_privileges: Vec<String>,
    /// 数据库权限数组。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub database_privileges: Vec<DatabasePrivilege>,
    /// 数据库中的表权限数组。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub table_privileges: Vec<TablePrivilege>,
    /// 数据库表中的列权限数组。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub column_privileges: Vec<ColumnPrivilege>,
}

/// `DescribeAccounts` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17499>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAccountsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 记录偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 单次请求返回的数量，默认值为 `20`，最小值为 `1`，最大值为 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 匹配账号名的正则表达式，规则同 MySQL 官网。示例值：`^[a-zA-Z0-9_]{3,20}$`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub account_regexp: Option<String>,
    /// 默认无排序，支持：`ASC`、`DESC`、`asc`、`desc`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<String>,
    /// 待排序的时间字段，可选：`CreateTime`（账号创建时间）、`ModifyTime`（账号更新时间）、
    /// `ModifyPasswordTime`（密码修改时间）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_by: Option<String>,
    /// 匹配账号主机地址（Host）的正则表达式，规则同 MySQL 官网。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_regexp: Option<String>,
}

/// `DescribeAccounts` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17499>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAccountsResponse {
    /// 符合查询条件的账号数量。
    pub total_count: Option<u64>,
    /// 符合查询条件的账号详细信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<AccountInfo>,
    /// 用户可设置实例最大连接数。
    pub max_user_connections: Option<u64>,
}

/// `DescribeSupportedPrivileges` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32825>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSupportedPrivilegesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeSupportedPrivileges` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32825>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSupportedPrivilegesResponse {
    /// 实例支持的全局权限。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub global_supported_privileges: Vec<String>,
    /// 实例支持的数据库权限。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub database_supported_privileges: Vec<String>,
    /// 实例支持的数据库表权限。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub table_supported_privileges: Vec<String>,
    /// 实例支持的数据库列权限。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub column_supported_privileges: Vec<String>,
}

/// `ModifyAccountDescription` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17498>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAccountDescriptionRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 云数据库账号。可通过 `DescribeAccounts` 接口获取。
    #[builder(into)]
    pub accounts: Vec<Account>,
    /// 数据库账号的备注信息。最多支持输入 255 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}

/// `ModifyAccountDescription` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17498>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyAccountDescriptionResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `ModifyAccountHost` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/60617>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAccountHostRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 账户的名称。可通过 `DescribeAccounts` 接口获取。
    #[builder(into)]
    pub user: String,
    /// 账户的旧主机。格式：IP 形式，支持单个 IP 地址或者 `%`。
    #[builder(into)]
    pub host: String,
    /// 账户的新主机。格式：IP 形式，支持单个 IP 地址或者 `%`。
    #[builder(into)]
    pub new_host: String,
}

/// `ModifyAccountHost` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/60617>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyAccountHostResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `ModifyAccountMaxUserConnections` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/56200>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAccountMaxUserConnectionsRequest {
    /// 云数据库账号。可通过 `DescribeAccounts` 接口获取。
    #[builder(into)]
    pub accounts: Vec<Account>,
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 设置账户最大可用连接数，最大可设置值为 `10240`。
    pub max_user_connections: u64,
}

/// `ModifyAccountMaxUserConnections` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/56200>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyAccountMaxUserConnectionsResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `ModifyAccountPassword` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17497>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAccountPasswordRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 数据库账号的新密码。敏感字段，受 [`SecretString`] 保护。
    ///
    /// 密码应至少包含字母、数字和字符（`_+-&=!@#$%^*()`）中的两种，长度为 8-64 个字符。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub new_password: SecretString,
    /// 云数据库账号。可通过 `DescribeAccounts` 接口获取。
    #[builder(into)]
    pub accounts: Vec<Account>,
}

impl ModifyAccountPasswordRequest {
    /// 暴露新密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn new_password(&self) -> &str {
        self.new_password.expose_secret()
    }
}

/// `ModifyAccountPassword` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17497>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyAccountPasswordResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `ModifyAccountPrivileges` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17496>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAccountPrivilegesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 数据库的账号，包括用户名和域名。可通过 `DescribeAccounts` 接口获取。
    #[builder(into)]
    pub accounts: Vec<Account>,
    /// 全局权限。`modify_action` 为空时，不传该参数表示清除该权限。
    ///
    /// 可选值：`SELECT`、`INSERT`、`UPDATE`、`DELETE`、`CREATE`、`PROCESS`、`DROP`、`REFERENCES`、
    /// `INDEX`、`ALTER`、`SHOW DATABASES`、`CREATE TEMPORARY TABLES`、`LOCK TABLES`、`EXECUTE`、
    /// `CREATE VIEW`、`SHOW VIEW`、`CREATE ROUTINE`、`ALTER ROUTINE`、`EVENT`、`TRIGGER`、
    /// `CREATE USER`、`RELOAD`、`REPLICATION CLIENT`、`REPLICATION SLAVE`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub global_privileges: Option<Vec<String>>,
    /// 数据库的权限。`modify_action` 为空时，不传该参数表示清除该权限。
    ///
    /// `Privileges` 可选值：`SELECT`、`INSERT`、`UPDATE`、`DELETE`、`CREATE`、`DROP`、`REFERENCES`、
    /// `INDEX`、`ALTER`、`CREATE TEMPORARY TABLES`、`LOCK TABLES`、`EXECUTE`、`CREATE VIEW`、
    /// `SHOW VIEW`、`CREATE ROUTINE`、`ALTER ROUTINE`、`EVENT`、`TRIGGER`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub database_privileges: Option<Vec<DatabasePrivilege>>,
    /// 数据库中表的权限。`modify_action` 为空时，不传该参数表示清除该权限。
    ///
    /// `Privileges` 可选值：`SELECT`、`INSERT`、`UPDATE`、`DELETE`、`CREATE`、`DROP`、`REFERENCES`、
    /// `INDEX`、`ALTER`、`CREATE VIEW`、`SHOW VIEW`、`TRIGGER`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub table_privileges: Option<Vec<TablePrivilege>>,
    /// 数据库表中列的权限。`modify_action` 为空时，不传该参数表示清除该权限。
    ///
    /// `Privileges` 可选值：`SELECT`、`INSERT`、`UPDATE`、`REFERENCES`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub column_privileges: Option<Vec<ColumnPrivilege>>,
    /// 该参数不为空时，为批量修改权限。可选值：`grant` - 授予权限，`revoke` - 回收权限。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub modify_action: Option<String>,
}

/// `ModifyAccountPrivileges` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17496>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyAccountPrivilegesResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `ResetRootAccount` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/72551>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetRootAccountRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `VerifyRootAccount` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17495>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct VerifyRootAccountRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 实例 ROOT 账号的密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub password: SecretString,
}

impl VerifyRootAccountRequest {
    /// 暴露 ROOT 账号密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> &str {
        self.password.expose_secret()
    }
}

/// `VerifyRootAccount` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17495>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VerifyRootAccountResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `CreateRotationPassword` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/108310>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRotationPasswordRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 当前需开启密码轮转的账号信息，包含账户名与主机名。
    #[builder(into)]
    pub accounts: Vec<Account>,
}

/// `DeleteRotationPassword` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/108309>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRotationPasswordRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 关闭密码轮转的实例账户名，例如 `root`。
    #[builder(into)]
    pub user: String,
    /// 关闭密码轮转的实例账户域名，例如 `%`。
    #[builder(into)]
    pub host: String,
    /// 关闭密码轮转后实例账户的最新密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub password: SecretString,
    /// 传入不为空则对密码进行了加密处理。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encrypt_method: Option<String>,
}

impl DeleteRotationPasswordRequest {
    /// 暴露账户最新密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> &str {
        self.password.expose_secret()
    }
}

/// `ResetPassword` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/108308>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetPasswordRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 手动刷新轮转密码的实例账户名，例如 `root`。
    #[builder(into)]
    pub user: String,
    /// 手动刷新轮转密码的实例账户域名，例如 `%`。
    #[builder(into)]
    pub host: String,
}

/// `LockAccount` 请求参数
///
/// 官方文档目前没有列出业务参数，请求体为空对象。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/142361>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct LockAccountRequest {}

/// `UnlockAccount` 请求参数
///
/// 官方文档目前没有列出业务参数，请求体为空对象。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/142360>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UnlockAccountRequest {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_is_serialized_but_redacted_in_debug() {
        let request = ModifyAccountPasswordRequest::builder()
            .instance_id("cdb-c1nl9rpv")
            .new_password("S3cret-Value")
            .accounts(vec![Account::builder().user("app").host("%").build()])
            .build();
        assert!(!format!("{request:?}").contains("S3cret-Value"));
        assert_eq!(request.new_password(), "S3cret-Value");
        assert_eq!(
            serde_json::to_value(&request).unwrap(),
            serde_json::json!({
                "InstanceId": "cdb-c1nl9rpv",
                "NewPassword": "S3cret-Value",
                "Accounts": [{"User": "app", "Host": "%"}],
            })
        );
    }

    #[test]
    fn ssm_fields_keep_official_names() {
        let account = CreateDBAccount::builder()
            .user("app")
            .ssm_infos(SSMCreateAccountInfos::builder().is_open_ssm(true).build())
            .build();
        assert_eq!(
            serde_json::to_value(&account).unwrap(),
            serde_json::json!({"User": "app", "SSMInfos": {"IsOpenSSM": true}})
        );
    }

    #[test]
    fn lock_account_sends_empty_object() {
        let request = LockAccountRequest::builder().build();
        assert_eq!(serde_json::to_string(&request).unwrap(), "{}");
    }
}
