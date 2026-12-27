//! 数据导入相关接口的请求、响应与数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

/// 导入任务记录
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportRecord {
    /// 状态值。`0` - 初始化中，`1` - 运行中，`2` - 运行成功，`3` - 运行失败。
    pub status: Option<i64>,
    /// 状态值，为负数时任务异常。
    pub code: Option<i64>,
    /// 执行时间，单位：秒。
    pub cost_time: Option<i64>,
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 后端任务 ID。
    pub work_id: Option<String>,
    /// 导入文件名。
    pub file_name: Option<String>,
    /// 执行进度，单位：百分比。
    pub process: Option<i64>,
    /// 任务创建时间。
    pub create_time: Option<String>,
    /// 文件大小，单位：byte。
    pub file_size: Option<String>,
    /// 任务执行信息。
    pub message: Option<String>,
    /// 任务 ID。
    pub job_id: Option<i64>,
    /// 导入库表名。
    pub db_name: Option<String>,
    /// 异步任务的请求 ID。
    pub async_request_id: Option<String>,
}

/// 文件上传描述
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UploadInfo {
    /// 文件所有分片数。
    pub all_slice_num: Option<u64>,
    /// 已完成分片数。
    pub complete_num: Option<u64>,
}

/// SQL 文件信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SqlFileInfo {
    /// 上传时间。
    pub upload_time: Option<String>,
    /// 上传进度。
    pub upload_info: Option<UploadInfo>,
    /// 文件名。
    pub file_name: Option<String>,
    /// 文件大小，单位为 Bytes。
    pub file_size: Option<u64>,
    /// 上传是否完成标志，可选值：`0` - 未完成，`1` - 已完成。
    pub is_upload_finished: Option<u64>,
    /// 文件 ID。
    pub file_id: Option<String>,
}

/// `CreateDBImportJob` 请求参数
///
/// `file_name` 与 `cos_url` 需要指定其中一个。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15858>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDBImportJobRequest {
    /// 实例的 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 云数据库的用户名。
    #[builder(into)]
    pub user: String,
    /// 文件名称。该文件是指用户已上传到腾讯云的文件，仅支持 `.sql` 文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_name: Option<String>,
    /// 云数据库实例 User 账号的密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 导入的目标数据库名，不传表示不指定数据库。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub db_name: Option<String>,
    /// 腾讯云 COS 文件链接。COS 文件需要是 `.sql` 文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cos_url: Option<String>,
}

impl CreateDBImportJobRequest {
    /// 暴露账号密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        self.password.as_ref().map(|v| v.expose_secret())
    }
}

/// `CreateDBImportJob` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15858>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDBImportJobResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `DescribeDBImportRecords` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15856>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBImportRecordsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 开始时间，时间格式如：`2016-01-01 00:00:01`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 结束时间，时间格式如：`2016-01-01 23:59:59`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
    /// 分页参数，偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页参数，单次请求返回的数量，默认值为 `20`，最小值为 `1`，最大值为 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeDBImportRecords` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15856>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBImportRecordsResponse {
    /// 符合查询条件的导入任务操作日志总数。
    pub total_count: Option<u64>,
    /// 返回的导入操作记录列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ImportRecord>,
}

/// `DescribeUploadedFiles` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/30161>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeUploadedFilesRequest {
    /// 文件路径。该字段应填用户主账号的 OwnerUin 信息。
    #[builder(into)]
    pub path: String,
    /// 记录偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 单次请求返回的数量，默认值为 `20`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeUploadedFiles` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/30161>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeUploadedFilesResponse {
    /// 符合查询条件的 SQL 文件总数。
    pub total_count: Option<u64>,
    /// 返回的 SQL 文件列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<SqlFileInfo>,
}

/// `StopDBImportJob` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15857>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StopDBImportJobRequest {
    /// 异步任务的请求 ID。
    #[builder(into)]
    pub async_request_id: String,
}
