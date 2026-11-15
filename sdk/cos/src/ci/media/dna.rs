//! 视频 DNA 库查询
//!
//! 官方文档：
//! - 查询 DNA 库：<https://cloud.tencent.com/document/product/436/115313>
//! - 查询 DNA 库文件：<https://cloud.tencent.com/document/product/436/115312>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

/// 查询 DNA 库选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDnaDbsOptions {
    #[builder(into)]
    #[cos(query = "ids")]
    /// ids
    pub ids: Option<String>,
    #[cos(query = "pageNumber")]
    /// 页码
    pub page_number: Option<i32>,
    #[cos(query = "pageSize")]
    /// 页大小
    pub page_size: Option<i32>,
}

/// DNA 库配置
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DnaDbConfig {
    #[serde(rename = "DnaDbId", default)]
    /// DNA 库 ID
    pub dna_db_id: Option<String>,
    #[serde(rename = "DnaDbName", default)]
    /// DnaDbName
    pub dna_db_name: Option<String>,
    #[serde(rename = "Capacity", default)]
    /// Capacity
    pub capacity: Option<i64>,
    #[serde(rename = "UsedCapacity", default)]
    /// UsedCapacity
    pub used_capacity: Option<i64>,
    #[serde(rename = "CreateTime", default)]
    /// 创建时间
    pub create_time: Option<String>,
    #[serde(rename = "UpdateTime", default)]
    /// 更新时间
    pub update_time: Option<String>,
}

/// 查询 DNA 库响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeDnaDbsResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "TotalCount", default)]
    /// 总数
    pub total_count: Option<i32>,
    #[serde(rename = "PageNumber", default)]
    /// 页码
    pub page_number: Option<i32>,
    #[serde(rename = "PageSize", default)]
    /// 页大小
    pub page_size: Option<i32>,
    #[serde(rename = "DNADbConfig", default)]
    /// DNADbConfig
    pub dna_db_config: Vec<DnaDbConfig>,
    #[serde(rename = "NonExistIDs", default)]
    /// 不存在的 ID
    pub non_exist_ids: Option<String>,
}

/// 查询 DNA 库文件选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDnaDbFilesOptions {
    #[builder(into)]
    #[cos(query = "dnaDbId")]
    /// DNA 库 ID
    pub dna_db_id: String,
    #[builder(into)]
    #[cos(query = "object")]
    /// 对象键
    pub object: Option<String>,
    #[cos(query = "pageNumber")]
    /// 页码
    pub page_number: Option<i32>,
    #[cos(query = "pageSize")]
    /// 页大小
    pub page_size: Option<i32>,
}

/// DNA 库文件
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DnaDbFile {
    #[serde(rename = "Object", default)]
    /// 对象键
    pub object: Option<String>,
    #[serde(rename = "VideoId", default)]
    /// VideoId
    pub video_id: Option<String>,
    #[serde(rename = "Duration", default)]
    /// 时长
    pub duration: Option<i32>,
    #[serde(rename = "CreateTime", default)]
    /// 创建时间
    pub create_time: Option<String>,
}

/// 查询 DNA 库文件响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeDnaDbFilesResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "TotalCount", default)]
    /// 总数
    pub total_count: Option<i32>,
    #[serde(rename = "PageNumber", default)]
    /// 页码
    pub page_number: Option<i32>,
    #[serde(rename = "PageSize", default)]
    /// 页大小
    pub page_size: Option<i32>,
    #[serde(rename = "DNADbFiles", default)]
    /// DNADbFiles
    pub dna_db_files: Vec<DnaDbFile>,
}
