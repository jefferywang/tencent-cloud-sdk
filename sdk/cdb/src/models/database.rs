//! 数据库相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 数据库名以及字符集
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DatabasesWithCharacterLists {
    /// 数据库名。
    pub database_name: Option<String>,
    /// 字符集类型。示例值：`utf8`
    pub character_set: Option<String>,
}

/// `CreateDatabase` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/94238>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDatabaseRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 数据库名称，长度不超过 64。
    #[serde(rename = "DBName")]
    #[builder(into)]
    pub db_name: String,
    /// 字符集，可选值：`utf8`、`gbk`、`latin1`、`utf8mb4`。
    #[builder(into)]
    pub character_set_name: String,
}

/// `DeleteDatabase` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/101808>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDatabaseRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 数据库名称，长度不超过 64。
    #[serde(rename = "DBName")]
    #[builder(into)]
    pub db_name: String,
}

/// `DescribeDatabases` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17493>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDatabasesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 偏移量，最小值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 单次请求数量，默认值为 `20`，最小值为 `1`，最大值为 `5000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 匹配数据库库名的正则表达式。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub database_regexp: Option<String>,
}

/// `DescribeDatabases` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17493>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDatabasesResponse {
    /// 符合查询条件的实例总数。
    pub total_count: Option<u64>,
    /// 实例中的数据库名称列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<String>,
    /// 数据库名以及字符集。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub database_list: Vec<DatabasesWithCharacterLists>,
}

/// `DescribeTableColumns` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/115380>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTableColumnsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同，
    /// 可使用查询实例列表接口获取，其值为输出参数中字段 `InstanceId` 的值。
    #[builder(into)]
    pub instance_id: String,
    /// 数据库名称，可使用 `DescribeDatabases` 接口获得。
    #[builder(into)]
    pub database: String,
    /// 数据库中的表的名称。
    #[builder(into)]
    pub table: String,
}

/// `DescribeTableColumns` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/115380>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTableColumnsResponse {
    /// 符合查询条件的实例总数。
    pub total_count: Option<u64>,
    /// 返回的数据库列信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<String>,
}

/// `DescribeTables` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/18727>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTablesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 数据库的名称。
    #[builder(into)]
    pub database: String,
    /// 记录偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 单次请求返回的数量，默认值为 `20`，最大值为 `5000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 匹配数据库表名的正则表达式，规则同 MySQL 官网。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub table_regexp: Option<String>,
}

/// `DescribeTables` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/18727>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTablesResponse {
    /// 符合查询条件的数据库表总数。
    pub total_count: Option<u64>,
    /// 返回的数据库表信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<String>,
}
