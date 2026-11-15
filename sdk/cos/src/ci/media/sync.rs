//! 媒体处理同步接口类型
//!
//! 官方文档：
//! - videoinfo：<https://cloud.tencent.com/document/product/436/115303>
//! - avinfo：<https://cloud.tencent.com/document/product/436/124611>
//! - AIGC 元数据：<https://cloud.tencent.com/document/product/436/124902>
//! - 私有 m3u8：<https://cloud.tencent.com/document/product/436/119459>
//! - 同步转码：<https://cloud.tencent.com/document/product/436/120952>
//! - 播放列表授权：<https://cloud.tencent.com/document/product/436/119469>
//! - 同步截帧：见 [`super::snapshot::GetSnapshotOptions`]

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::params::{MediaAigcMetadata, MediaInfo};
use crate::FromHttpResponse;

/// 同步获取媒体信息响应（`ci-process=videoinfo`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaInfoResult {
    #[serde(rename = "MediaInfo", default)]
    /// 媒体信息
    pub media_info: Option<MediaInfo>,
}

/// 查询 AIGC 元数据响应（JSON）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DescribeMediaAigcMetadataResult {
    #[serde(rename = "AIGC", default)]
    /// AIGC 元数据
    pub aigc: Option<MediaAigcMetadata>,
}

/// 私有 m3u8 选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct GetPrivateM3u8Options {
    /// 凭证有效期（秒），[3600, 43200]
    #[cos(query = "expires")]
    pub expires: i32,
    #[builder(into)]
    #[cos(query = "StartTimeOffset")]
    /// 起始时间偏移（秒）
    pub start_time_offset: Option<String>,
    #[builder(into)]
    #[cos(query = "EndTimeOffset")]
    /// 结束时间偏移（秒）
    pub end_time_offset: Option<String>,
    #[builder(into)]
    #[cos(query = "user-data")]
    /// 透传用户信息
    pub user_data: Option<String>,
}

/// 同步转码选项（Gif/Live → mp4）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct SyncConvertOptions {
    /// 输出格式，当前仅 `mp4`
    #[builder(into)]
    #[cos(query = "format")]
    pub format: String,
    #[cos(query = "width")]
    /// 宽度
    pub width: Option<i32>,
    #[cos(query = "height")]
    /// 高度
    pub height: Option<i32>,
}

/// 获取播放列表下载权限选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct GetPlayListOptions {
    #[cos(query = "expires")]
    /// 凭证有效期（秒）
    pub expires: i32,
    #[cos(query = "exper")]
    /// 试看时长
    pub exper: Option<i32>,
    #[builder(into)]
    #[cos(query = "user-data")]
    /// 透传用户信息
    pub user_data: Option<String>,
}

/// avinfo 选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeAvInfoOptions {
    /// 设为 `1` 时按 video/audio 拆分
    #[builder(into)]
    #[cos(query = "magicvar")]
    pub magicvar: Option<String>,
}
