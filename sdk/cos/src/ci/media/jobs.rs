//! 媒体处理异步任务共享类型
//!
//! 具体 Tag 任务类型见同目录 `transcode_job` / `media_info_job` / `segment_job`，
//! DNA 任务类型见 [`super::dna`]。

use bon::Builder;

/// 媒体处理任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaProcessJobInput {
    #[builder(into)]
    #[serde(rename = "Object")]
    /// 对象键
    pub object: String,
}

/// 媒体任务详情输入（响应）
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaJobDetailInput {
    #[serde(rename = "Region", default)]
    /// 地域
    pub region: Option<String>,
    #[serde(rename = "BucketId", default)]
    /// 所属存储桶
    pub bucket_id: Option<String>,
    #[serde(rename = "Object", default)]
    /// 对象键
    pub object: Option<String>,
}
