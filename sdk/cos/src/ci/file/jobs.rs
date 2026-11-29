//! 文件处理异步任务（哈希 / 解压 / 打包）
//!
//! 官方文档：
//! - 哈希任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/121028>
//!   - CI：<https://cloud.tencent.com/document/product/460/83085>
//! - 查询哈希：
//!   - COS：<https://cloud.tencent.com/document/product/436/121029>
//!   - CI：<https://cloud.tencent.com/document/product/460/83086>
//! - 解压任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/116003>
//!   - CI：<https://cloud.tencent.com/document/product/460/83087>
//! - 查询解压：
//!   - COS：<https://cloud.tencent.com/document/product/436/116004>
//!   - CI：<https://cloud.tencent.com/document/product/460/83088>
//! - 打包任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/121031>
//!   - CI：<https://cloud.tencent.com/document/product/460/83091>
//! - 查询打包：
//!   - COS：<https://cloud.tencent.com/document/product/436/121032>
//!   - CI：<https://cloud.tencent.com/document/product/460/83092>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::sync::FileHashCodeResult;
use crate::FromHttpResponse;

/// 文件处理任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct FileProcessJobInput {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object")]
    pub object: String,
}

/// 任务详情中的输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FileProcessJobDetailInput {
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 存储桶
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,
}

// ---------------------------------------------------------------------------
// FileHashCode
// ---------------------------------------------------------------------------

/// 哈希值计算配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct FileHashCodeConfig {
    /// 算法：`MD5` / `SHA1` / `SHA256`
    #[builder(into)]
    #[serde(rename = "Type")]
    pub r#type: String,
    /// 是否写入自定义 header：`true` / `false`
    #[builder(into)]
    #[serde(
        rename = "AddToHeader",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub add_to_header: Option<String>,
}

/// 哈希值计算操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct FileHashCodeOperation {
    /// 哈希配置
    #[serde(rename = "FileHashCodeConfig")]
    pub file_hash_code_config: FileHashCodeConfig,
    /// 透传用户信息
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,
    /// 哈希结果（响应）
    #[serde(rename = "FileHashCodeResult", default, skip_serializing)]
    pub file_hash_code_result: Option<FileHashCodeResult>,
}

/// 提交哈希值计算任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateFileHashCodeJobRequest {
    /// Tag，固定 `FileHashCode`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: FileProcessJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: FileHashCodeOperation,
    /// 回调格式
    #[builder(into)]
    #[serde(
        rename = "CallBackFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_format: Option<String>,
    /// 回调类型
    #[builder(into)]
    #[serde(
        rename = "CallBackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_type: Option<String>,
    /// 回调地址
    #[builder(into)]
    #[serde(rename = "CallBack", default, skip_serializing_if = "Option::is_none")]
    pub call_back: Option<String>,
    /// 回调 TDMQ 配置
    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_mq_config: Option<CallBackMqConfig>,
}

impl Default for CreateFileHashCodeJobRequest {
    fn default() -> Self {
        Self {
            tag: "FileHashCode".into(),
            input: FileProcessJobInput::default(),
            operation: FileHashCodeOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 哈希值计算任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FileHashCodeJobDetail {
    /// 错误码
    #[serde(rename = "Code", default)]
    pub code: Option<String>,
    /// 错误描述
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,
    /// Tag
    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,
    /// 状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 进度
    #[serde(rename = "Progress", default)]
    pub progress: Option<i32>,
    /// 创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 开始时间
    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,
    /// 队列 ID
    #[serde(rename = "QueueId", default)]
    pub queue_id: Option<String>,
    /// 队列类型
    #[serde(rename = "QueueType", default)]
    pub queue_type: Option<String>,
    /// 输入
    #[serde(rename = "Input", default)]
    pub input: Option<FileProcessJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<FileHashCodeOperation>,
}

/// 提交哈希值计算任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateFileHashCodeJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<FileHashCodeJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeFileHashCodeJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<FileHashCodeJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 哈希值计算任务回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct FileHashCodeJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<FileHashCodeJobDetail>,
}

// ---------------------------------------------------------------------------
// FileUncompress
// ---------------------------------------------------------------------------

/// 文件解压配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct FileUncompressConfig {
    /// 输出前缀
    #[builder(into)]
    #[serde(rename = "Prefix")]
    pub prefix: String,
    /// 解压密钥（Base64）
    #[builder(into)]
    #[serde(
        rename = "UnCompressKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub uncompress_key: Option<String>,
    /// 前缀替换方式：`0` / `1` / `2`
    #[builder(into)]
    #[serde(
        rename = "PrefixReplaced",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub prefix_replaced: Option<String>,
    /// 是否输出已解压文件列表：`true` / `false`
    #[builder(into)]
    #[serde(
        rename = "ListingFile",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub listing_file: Option<String>,
}

/// 解压文件清单条目
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct FileUncompressListItem {
    /// 文件名
    #[serde(rename = "Key", default)]
    pub key: Option<String>,
    /// 最近修改时间
    #[serde(rename = "LastModified", default)]
    pub last_modified: Option<String>,
    /// 文件大小
    #[serde(rename = "FileSize", default)]
    pub file_size: Option<i64>,
}

/// 解压文件清单
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct FileUncompressFileList {
    /// 文件记录
    #[serde(rename = "Contents", default)]
    pub contents: Vec<FileUncompressListItem>,
    /// 是否截断
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: Option<String>,
}

/// 文件解压结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct FileUncompressResult {
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 存储桶
    #[serde(rename = "Bucket", default)]
    pub bucket: Option<String>,
    /// 文件数量
    #[serde(rename = "FileCount", default)]
    pub file_count: Option<String>,
    /// 文件清单
    #[serde(rename = "FileList", default)]
    pub file_list: Option<FileUncompressFileList>,
}

/// 文件解压操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct FileUncompressOperation {
    /// 解压配置
    #[serde(rename = "FileUncompressConfig")]
    pub file_uncompress_config: FileUncompressConfig,
    /// 输出（仅 Region / Bucket）
    #[serde(rename = "Output")]
    pub output: CiMediaOutput,
    /// 透传用户信息
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,
    /// 解压结果（响应）
    #[serde(rename = "FileUncompressResult", default, skip_serializing)]
    pub file_uncompress_result: Option<FileUncompressResult>,
}

/// 提交文件解压任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateFileUncompressJobRequest {
    /// Tag，固定 `FileUncompress`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: FileProcessJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: FileUncompressOperation,
    /// 回调格式
    #[builder(into)]
    #[serde(
        rename = "CallBackFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_format: Option<String>,
    /// 回调类型
    #[builder(into)]
    #[serde(
        rename = "CallBackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_type: Option<String>,
    /// 回调地址
    #[builder(into)]
    #[serde(rename = "CallBack", default, skip_serializing_if = "Option::is_none")]
    pub call_back: Option<String>,
    /// 回调 TDMQ 配置
    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_mq_config: Option<CallBackMqConfig>,
}

impl Default for CreateFileUncompressJobRequest {
    fn default() -> Self {
        Self {
            tag: "FileUncompress".into(),
            input: FileProcessJobInput::default(),
            operation: FileUncompressOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 文件解压任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FileUncompressJobDetail {
    /// 错误码
    #[serde(rename = "Code", default)]
    pub code: Option<String>,
    /// 错误描述
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,
    /// Tag
    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,
    /// 状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 进度
    #[serde(rename = "Progress", default)]
    pub progress: Option<i32>,
    /// 创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 开始时间
    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,
    /// 队列 ID
    #[serde(rename = "QueueId", default)]
    pub queue_id: Option<String>,
    /// 队列类型
    #[serde(rename = "QueueType", default)]
    pub queue_type: Option<String>,
    /// 输入
    #[serde(rename = "Input", default)]
    pub input: Option<FileProcessJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<FileUncompressOperation>,
}

/// 提交文件解压任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateFileUncompressJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<FileUncompressJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeFileUncompressJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<FileUncompressJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 文件解压任务回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct FileUncompressJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<FileUncompressJobDetail>,
}

// ---------------------------------------------------------------------------
// FileCompress
// ---------------------------------------------------------------------------

/// 打包压缩单文件配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct FileCompressKeyConfig {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// 重命名
    #[builder(into)]
    #[serde(rename = "Rename", default, skip_serializing_if = "Option::is_none")]
    pub rename: Option<String>,
    /// 图片处理参数
    #[builder(into)]
    #[serde(
        rename = "ImageParams",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub image_params: Option<String>,
}

/// 多文件打包压缩配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct FileCompressConfig {
    /// 格式：`zip` / `tar` / `tar.gz`
    #[builder(into)]
    #[serde(rename = "Format")]
    pub format: String,
    /// 压缩类型：`faster` / `better` / `default`
    #[builder(into)]
    #[serde(rename = "Type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// 压缩包密钥（Base64）
    #[builder(into)]
    #[serde(
        rename = "CompressKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub compress_key: Option<String>,
    /// 索引文件对象地址
    #[builder(into)]
    #[serde(rename = "UrlList", default, skip_serializing_if = "Option::is_none")]
    pub url_list: Option<String>,
    /// 前缀打包
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// 文件列表（最多 1000）
    #[builder(default)]
    #[serde(rename = "KeyConfig", default, skip_serializing_if = "Vec::is_empty")]
    pub key_config: Vec<FileCompressKeyConfig>,
    /// 目录结构：`0` / `1` / `2` / `3`
    #[builder(into)]
    #[serde(rename = "Flatten")]
    pub flatten: String,
    /// 是否忽略单文件错误：`true` / `false`
    #[builder(into)]
    #[serde(
        rename = "IgnoreError",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub ignore_error: Option<String>,
}

/// 打包压缩错误详情
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct FileCompressErrorDetail {
    /// 出错文件数
    #[serde(rename = "ErrorCount", default)]
    pub error_count: Option<String>,
    /// 出错文件名列表
    #[serde(rename = "ErrorFile", default)]
    pub error_file: Vec<String>,
}

/// 多文件打包压缩结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct FileCompressResult {
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 存储桶
    #[serde(rename = "Bucket", default)]
    pub bucket: Option<String>,
    /// 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,
    /// 打包文件总数
    #[serde(rename = "CompressFileCount", default)]
    pub compress_file_count: Option<String>,
    /// 错误详情
    #[serde(rename = "ErrorDetail", default)]
    pub error_detail: Option<FileCompressErrorDetail>,
}

/// 多文件打包压缩操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct FileCompressOperation {
    /// 打包配置
    #[serde(rename = "FileCompressConfig")]
    pub file_compress_config: FileCompressConfig,
    /// 输出
    #[serde(rename = "Output")]
    pub output: CiMediaOutput,
    /// 透传用户信息
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,
    /// 打包结果（响应）
    #[serde(rename = "FileCompressResult", default, skip_serializing)]
    pub file_compress_result: Option<FileCompressResult>,
}

/// 提交多文件打包压缩任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateFileCompressJobRequest {
    /// Tag，固定 `FileCompress`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: FileCompressOperation,
    /// 回调格式
    #[builder(into)]
    #[serde(
        rename = "CallBackFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_format: Option<String>,
    /// 回调类型
    #[builder(into)]
    #[serde(
        rename = "CallBackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_type: Option<String>,
    /// 回调地址
    #[builder(into)]
    #[serde(rename = "CallBack", default, skip_serializing_if = "Option::is_none")]
    pub call_back: Option<String>,
    /// 回调 TDMQ 配置
    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_mq_config: Option<CallBackMqConfig>,
}

impl Default for CreateFileCompressJobRequest {
    fn default() -> Self {
        Self {
            tag: "FileCompress".into(),
            operation: FileCompressOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 多文件打包压缩任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FileCompressJobDetail {
    /// 错误码
    #[serde(rename = "Code", default)]
    pub code: Option<String>,
    /// 错误描述
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,
    /// Tag
    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,
    /// 状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 进度
    #[serde(rename = "Progress", default)]
    pub progress: Option<i32>,
    /// 创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 开始时间
    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,
    /// 队列 ID
    #[serde(rename = "QueueId", default)]
    pub queue_id: Option<String>,
    /// 队列类型
    #[serde(rename = "QueueType", default)]
    pub queue_type: Option<String>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<FileCompressOperation>,
}

/// 提交多文件打包压缩任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateFileCompressJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<FileCompressJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeFileCompressJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<FileCompressJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 多文件打包压缩任务回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct FileCompressJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<FileCompressJobDetail>,
}

// ---------------------------------------------------------------------------
// 通用查询（GET /file_jobs/{id}）
// ---------------------------------------------------------------------------

/// 文件处理任务操作（查询响应，兼容三种 Tag）
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FileProcessJobOperation {
    /// 透传用户信息
    #[serde(rename = "UserData", default)]
    pub user_data: Option<String>,
    /// 输出
    #[serde(rename = "Output", default)]
    pub output: Option<CiMediaOutput>,
    /// 哈希配置
    #[serde(rename = "FileHashCodeConfig", default)]
    pub file_hash_code_config: Option<FileHashCodeConfig>,
    /// 哈希结果
    #[serde(rename = "FileHashCodeResult", default)]
    pub file_hash_code_result: Option<FileHashCodeResult>,
    /// 解压配置
    #[serde(rename = "FileUncompressConfig", default)]
    pub file_uncompress_config: Option<FileUncompressConfig>,
    /// 解压结果
    #[serde(rename = "FileUncompressResult", default)]
    pub file_uncompress_result: Option<FileUncompressResult>,
    /// 打包配置
    #[serde(rename = "FileCompressConfig", default)]
    pub file_compress_config: Option<FileCompressConfig>,
    /// 打包结果
    #[serde(rename = "FileCompressResult", default)]
    pub file_compress_result: Option<FileCompressResult>,
}

/// 文件处理任务详情（查询响应）
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FileProcessJobDetail {
    /// 错误码
    #[serde(rename = "Code", default)]
    pub code: Option<String>,
    /// 错误描述
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,
    /// Tag
    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,
    /// 状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 进度
    #[serde(rename = "Progress", default)]
    pub progress: Option<i32>,
    /// 创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 开始时间
    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,
    /// 队列 ID
    #[serde(rename = "QueueId", default)]
    pub queue_id: Option<String>,
    /// 队列类型
    #[serde(rename = "QueueType", default)]
    pub queue_type: Option<String>,
    /// 输入
    #[serde(rename = "Input", default)]
    pub input: Option<FileProcessJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<FileProcessJobOperation>,
}

/// 查询文件处理任务响应（`GET /file_jobs/{jobId}`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeFileProcessJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<FileProcessJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}
