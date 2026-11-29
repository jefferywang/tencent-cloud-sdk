//! 文件处理同步接口（哈希 / 压缩包预览）
//!
//! 官方文档：
//! - 哈希值计算：
//!   - COS：<https://cloud.tencent.com/document/product/436/121027>
//!   - CI：<https://cloud.tencent.com/document/product/460/83084>
//! - 压缩包预览：
//!   - COS：<https://cloud.tencent.com/document/product/436/121033>
//!   - CI：<https://cloud.tencent.com/document/product/460/93030>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

/// 哈希值计算同步选项（`ci-process=filehash`）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct FileHashOptions {
    /// 算法：`md5` / `sha1` / `sha256`
    #[builder(into)]
    #[cos(query = "type")]
    pub r#type: String,
    /// 是否写入自定义 header：`true` / `false`
    #[builder(into)]
    #[cos(query = "addtoheader")]
    pub add_to_header: Option<String>,
}

/// 哈希计算结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct FileHashCodeResult {
    /// MD5
    #[serde(rename = "MD5", default)]
    pub md5: Option<String>,
    /// SHA1
    #[serde(rename = "SHA1", default)]
    pub sha1: Option<String>,
    /// SHA256
    #[serde(rename = "SHA256", default)]
    pub sha256: Option<String>,
    /// 文件大小
    #[serde(rename = "FileSize", default)]
    pub file_size: Option<i64>,
    /// 最近修改时间
    #[serde(rename = "LastModified", default)]
    pub last_modified: Option<String>,
    /// ETag
    #[serde(rename = "Etag", default)]
    pub etag: Option<String>,
}

/// 同步哈希输入信息
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FileHashInput {
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 存储桶
    #[serde(rename = "Bucket", default)]
    pub bucket: Option<String>,
    /// 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,
}

/// 同步哈希值计算响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeFileHashResult {
    /// 哈希结果
    #[serde(rename = "FileHashCodeResult", default)]
    pub file_hash_code_result: Option<FileHashCodeResult>,
    /// 输入信息
    #[serde(rename = "Input", default)]
    pub input: Option<FileHashInput>,
}

/// 压缩包预览选项（`ci-process=zippreview`）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ZipPreviewOptions {
    /// 解密密钥（Base64）
    #[builder(into)]
    #[cos(query = "uncompress-key")]
    pub uncompress_key: Option<String>,
}

/// 压缩包内文件条目
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ZipPreviewContent {
    /// 文件名
    #[serde(rename = "Key", default)]
    pub key: Option<String>,
    /// 最近修改时间
    #[serde(rename = "LastModified", default)]
    pub last_modified: Option<String>,
    /// 解压前大小
    #[serde(rename = "UncompressedSize", default)]
    pub uncompressed_size: Option<i64>,
}

/// 压缩包预览响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct ZipPreviewResult {
    /// 文件数量
    #[serde(rename = "FileNumber", default)]
    pub file_number: Option<i32>,
    /// 文件列表
    #[serde(rename = "Contents", default)]
    pub contents: Vec<ZipPreviewContent>,
    /// 是否截断
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: Option<String>,
}
