//! 轮播相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::TimeRange;

/// 轮播播放节目信息。
///
/// 被如下接口引用：CreateRoundPlay, DescribeRoundPlays, HandleCurrentPlaylist, ModifyRoundPlay。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RoundPlayListItemInfo {
    /// 媒体文件标识。示例值：`424135347803183092`
    #[builder(into)]
    pub file_id: Option<String>,
    /// 播放的音视频类型，Type 对应的格式必须为 HLS 格式。枚举值：`Transcode`、`Original`、`JustInTimeTranscode`。示例值：`Transcode`
    #[builder(into)]
    pub audio_video_type: Option<String>,
    /// 播放节目的 ID，由系统分配。示例值：`a01`
    #[builder(into)]
    pub item_id: Option<String>,
    /// 指定播放的转码模板，当 AudioVideoType 为 Transcode 时必须指定。示例值：`10`
    #[builder(into)]
    pub definition: Option<u64>,
}

/// 轮播任务信息。
///
/// 被如下接口引用：DescribeRoundPlays。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RoundPlayInfo {
    /// 轮播播单标识。示例值：`bffb15f07530b57bc1aabb01fac74bca`
    pub round_play_id: Option<String>,
    /// 启播时间，格式按照 ISO 8601 标准表示。示例值：`2018-12-01T00:00:00+08:00`
    pub start_time: Option<String>,
    /// 轮播列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub round_playlist: Vec<RoundPlayListItemInfo>,
    /// 轮播播单名称，长度限制：64 个字符。示例值：`Shift`
    pub name: Option<String>,
    /// 轮播播单描述信息，长度限制：256 个字符。示例值：`roundplay`
    pub desc: Option<String>,
    /// 播放状态，可选值：`Enabled`、`Disabled`。默认值：`Enabled`。示例值：`Enabled`
    pub status: Option<String>,
    /// 播放模式，可选值：`Loop`、`Linear`。默认值：`Loop`。示例值：`Loop`
    pub play_back_mode: Option<String>,
    /// 轮播播放地址。示例值：`http://example.com/rplay/v1/xxxx/playlist.m3u8`
    pub url: Option<String>,
    /// 创建时间，格式按照 ISO 8601 标准表示。示例值：`2018-12-01T00:00:00+08:00`
    pub create_time: Option<String>,
    /// 更新时间，格式按照 ISO 8601 标准表示。示例值：`2018-12-01T00:00:00+08:00`
    pub update_time: Option<String>,
    /// 过期时间，格式按照 ISO 8601 标准表示。过期后将停止播单的播放。`9999-12-31T23:59:59+08:00` 表示永不过期。示例值：`2025-02-01T00:00:00+08:00`
    pub expired_time: Option<String>,
}

/// 轮播节目播放信息。
///
/// 被如下接口引用：DescribeCurrentPlaylist。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RoundPlayFilePlayInfo {
    /// 播单节目的 ID，由系统分配。示例值：`a123`
    pub item_id: Option<String>,
    /// 媒体文件标识。示例值：`424135347803183092`
    pub file_id: Option<String>,
    /// 启播时间，格式按照 ISO 8601 标准表示。示例值：`2024-07-25T10:12:00+08:00`
    pub start_play_time: Option<String>,
    /// 播放时长，单位为秒。示例值：`100`
    pub duration: Option<f64>,
    /// 播放进度，单位为秒。示例值：`50`
    pub progress: Option<f64>,
}

/// `CreateRoundPlayRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/86175>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRoundPlayRequest {
    /// 启播时间，格式按照 ISO 8601 标准表示。示例值：`2018-12-01T00:00:00+08:00`
    #[builder(into)]
    pub start_time: String,
    /// 轮播列表。数组长度限制：100。
    #[builder(into)]
    pub round_playlist: Vec<RoundPlayListItemInfo>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 轮播播单名称，长度限制：64 个字符。示例值：`MyRound`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 轮播播单描述信息，长度限制：256 个字符。示例值：`my first round`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub desc: Option<String>,
    /// 播放模式，可选值：`Loop`、`Linear`。默认值：`Loop`。示例值：`Loop`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub play_back_mode: Option<String>,
    /// 播单唯一标识 ID，长度限制为 64 个字符，只允许包含大小写英文字母、数字和连字符。默认取值为空，表示由系统分配。示例值：`0127ce97935d43a0aaaf7a6caf10776d`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub round_play_id: Option<String>,
    /// 过期时间，格式按照 ISO 8601 标准表示。过期后的播单将停止播放。默认值：`9999-12-31T23:59:59+08:00`。示例值：`2025-03-01T00:00:00+08:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expired_time: Option<String>,
}

/// `CreateRoundPlayResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/86175>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRoundPlayResponse {
    /// 轮播播单唯一标识。示例值：`100`
    pub round_play_id: Option<String>,
    /// 轮播播放地址。示例值：`domain/round-play/bffb15f07530b57bc1aabb01fac74bca/playlist.m3u8`
    pub url: Option<String>,
}

/// `DeleteRoundPlayRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/86174>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRoundPlayRequest {
    /// 轮播播单唯一标识。示例值：`id123`
    #[builder(into)]
    pub round_play_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeRoundPlaysRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/86173>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRoundPlaysRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 过滤条件：轮播播单标识，数组长度限制：100。示例值：`["562256"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub round_play_ids: Option<Vec<String>>,
    /// 过滤条件，轮播播单状态，可选值：`Enabled`、`Disabled`。示例值：`Enabled`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<String>,
    /// 过滤条件：轮播播单创建时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub create_time: Option<TimeRange>,
    /// 过滤条件：轮播播单更新时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub update_time: Option<TimeRange>,
    /// 翻页标识，分批拉取时使用。示例值：`scrolltoken`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scroll_token: Option<String>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeRoundPlaysResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/86173>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRoundPlaysResponse {
    /// 轮播播单详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub round_play_set: Vec<RoundPlayInfo>,
    /// 翻页标识，当请求未返回所有数据，该字段表示下一条记录的 ID。当该字段为空，说明已无更多数据。示例值：`scrolltoken`
    pub scroll_token: Option<String>,
}

/// `ModifyRoundPlayRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/86172>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRoundPlayRequest {
    /// 轮播播单唯一标识。示例值：`58759c60aceb`
    #[builder(into)]
    pub round_play_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 启播时间，格式按照 ISO 8601 标准表示。示例值：`2018-12-01T00:00:00+08:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 轮播列表。数组长度限制：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub round_playlist: Option<Vec<RoundPlayListItemInfo>>,
    /// 轮播播单名称，长度限制：64 个字符。示例值：`MyRound`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 轮播播单描述信息，长度限制：256 个字符。示例值：`my first round`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub desc: Option<String>,
    /// 播放状态，可选值：`Disabled`、`Enabled`。示例值：`Disabled`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<String>,
    /// 播放模式，可选值：`Loop`、`Linear`。示例值：`Loop`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub play_back_mode: Option<String>,
    /// 过期时间，格式按照 ISO 8601 标准表示。示例值：`2025-03-01T00:00:00+08:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expired_time: Option<String>,
}

/// `DescribeCurrentPlaylistRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/110078>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCurrentPlaylistRequest {
    /// 点播应用 ID。示例值：`1490012345`
    pub sub_app_id: u64,
    /// 轮播播单唯一标识。示例值：`a12`
    #[builder(into)]
    pub round_play_id: String,
    /// 返回的播放列表的长度。最大 10，默认值为 5。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeCurrentPlaylistResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/110078>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCurrentPlaylistResponse {
    /// 当前播放列表信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub current_playlist: Vec<RoundPlayFilePlayInfo>,
}

/// `HandleCurrentPlaylistRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/110077>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct HandleCurrentPlaylistRequest {
    /// 点播应用 ID。示例值：`1490012345`
    pub sub_app_id: u64,
    /// 轮播播单唯一标识。示例值：`a12`
    #[builder(into)]
    pub round_play_id: String,
    /// 操作类型，取值有：`Insert`、`InsertTemporary`、`Delete`。示例值：`Insert`
    #[builder(into)]
    pub operation: String,
    /// 播单节目 ID。示例值：`58759c60`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub item_id: Option<String>,
    /// M3U8 文件分片的索引号。M3U8 文件第一个分片的 SegmentIndex 为 0。当 Operation 为 InsertTemporary 且 ItemId 有值时该参数有效。示例值：`2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_index: Option<u64>,
    /// 节目列表。当 Operation 为 Insert、InsertTemporary、Delete 时必填。列表长度最大为 10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub round_playlist: Option<Vec<RoundPlayListItemInfo>>,
}

/// `HandleCurrentPlaylistResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/110077>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HandleCurrentPlaylistResponse {
    /// 操作成功的节目列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub round_playlist: Vec<RoundPlayListItemInfo>,
}
