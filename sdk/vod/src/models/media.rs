//! 媒体管理相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::{SortBy, TimeRange};

/// 指定删除点播视频时的删除内容
///
/// 被如下接口引用：DeleteMedia, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MediaDeleteItem {
    /// 所指定的删除部分。可选值有：OriginalFiles、TranscodeFiles、AdaptiveDynamicStreamingFiles、WechatPublishFiles、WechatMiniProgramPublishFiles、MpsAiMediaAiAnalysisFiles、MpsAiMediaSmartEraseFiles、MpsAiMediaSmartSubtitleFiles。示例值：`TranscodeFiles`
    #[builder(into)]
    pub r#type: String,
    /// 删除由 Type 参数指定的种类下的视频模板号。默认值为 0，表示删除参数 Type 指定种类下所有的视频。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub definition: Option<u64>,
}

/// 直播录制信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LiveRecordInfo {
    /// 直播录制域名。示例值：`live.test.com`
    pub domain: Option<String>,
    /// 直播录制 Path。示例值：`live`
    pub path: Option<String>,
    /// 直播录制流 ID。
    pub stream_id: Option<String>,
    /// 录制起始时间，使用 ISO 日期格式。
    pub record_start_time: Option<String>,
    /// 录制结束时间，使用 ISO 日期格式。
    pub record_end_time: Option<String>,
}

/// TRTC 伴生录制信息。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TrtcRecordInfo {
    /// TRTC 应用 ID。示例值：`1400703364`
    pub sdk_app_id: Option<u64>,
    /// TRTC 房间 ID。示例值：`RoomId1`
    pub room_id: Option<String>,
    /// 录制任务 ID。示例值：`TaskId1`
    pub task_id: Option<String>,
    /// 参与录制的用户 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub user_ids: Vec<String>,
}

/// 全景录制信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WebPageRecordInfo {
    /// 全景录制地址。
    pub record_url: Option<String>,
    /// 全景录制任务 ID。
    pub record_task_id: Option<String>,
}

/// 来源文件信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaSourceData {
    /// 媒体文件的来源类别：Record、Upload、VideoProcessing、TrtcRecord、WebPageRecord、Unknown。示例值：`Record`
    pub source_type: Option<String>,
    /// 用户创建文件时透传的字段。
    pub source_context: Option<String>,
    /// 直播录制信息，当文件来源为 Record 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub live_record_info: Option<LiveRecordInfo>,
    /// TRTC 伴生录制信息，当文件来源为 TrtcRecord 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub trtc_record_info: Option<TrtcRecordInfo>,
    /// 全景录制信息，当文件来源为 WebPageRecord 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub web_page_record_info: Option<WebPageRecordInfo>,
}

/// 点播媒体文件基础信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaBasicInfo {
    /// 媒体文件名称。
    pub name: Option<String>,
    /// 媒体文件描述。
    pub description: Option<String>,
    /// 媒体文件的创建时间，使用 ISO 日期格式。
    pub create_time: Option<String>,
    /// 媒体文件的最近更新时间，使用 ISO 日期格式。
    pub update_time: Option<String>,
    /// 媒体文件的过期时间，使用 ISO 日期格式。“9999-12-31T23:59:59Z”表示永不过期。
    pub expire_time: Option<String>,
    /// 媒体文件的分类 ID。示例值：`0`
    pub class_id: Option<i64>,
    /// 媒体文件的分类名称。
    pub class_name: Option<String>,
    /// 媒体文件的分类路径，分类间以“-”分隔。
    pub class_path: Option<String>,
    /// 媒体文件的封面图片地址。
    pub cover_url: Option<String>,
    /// 媒体文件的封装格式，例如 mp4、flv 等。示例值：`mp4`
    pub r#type: Option<String>,
    /// 原始媒体文件的 URL 地址。
    pub media_url: Option<String>,
    /// 该媒体文件的来源信息。注意：此字段可能返回 null，表示取不到有效值。
    pub source_info: Option<MediaSourceData>,
    /// 媒体文件存储地区，如 ap-chongqing。示例值：`ap-chongqing`
    pub storage_region: Option<String>,
    /// 媒体的存储路径。示例值：`/dir1/video.mp4`
    pub storage_path: Option<String>,
    /// 媒体文件的标签信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_set: Vec<String>,
    /// 直播录制文件的唯一标识。
    pub vid: Option<String>,
    /// 文件类型：Video、Audio、Image。示例值：`Video`
    pub category: Option<String>,
    /// 文件状态：Normal：正常，Forbidden：封禁。示例值：`Normal`
    pub status: Option<String>,
    /// 媒体文件的存储类别：STANDARD、STANDARD_IA、ARCHIVE、DEEP_ARCHIVE。示例值：`STANDARD`
    pub storage_class: Option<String>,
}

/// 画面动态范围信息。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DynamicRangeInfo {
    /// 画面动态范围信息。枚举值：SDR、HDR、Unknown。示例值：`SDR`
    pub r#type: Option<String>,
    /// 高动态范围类型，当 Type 为 HDR 时有效。目前支持：hdr10、hlg。示例值：`hdr10`
    #[serde(rename = "HDRType")]
    pub hdr_type: Option<String>,
}

/// 点播文件视频流信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaVideoStreamItem {
    /// 视频流的码率，单位：bps。示例值：`100`
    pub bitrate: Option<u64>,
    /// 视频流的高度，单位：px。示例值：`1080`
    pub height: Option<u64>,
    /// 视频流的宽度，单位：px。示例值：`720`
    pub width: Option<u64>,
    /// 视频流的编码格式，例如 h264。示例值：`h264`
    pub codec: Option<String>,
    /// 帧率，单位：hz。示例值：`25`
    pub fps: Option<u64>,
    /// 编码标签，仅当 Codec 为 hevc 时有效。示例值：`hev1`
    pub codec_tag: Option<String>,
    /// 画面动态范围信息。
    pub dynamic_range_info: Option<DynamicRangeInfo>,
}

/// 点播文件音频流信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaAudioStreamItem {
    /// 音频流的码率，单位：bps。
    pub bitrate: Option<u64>,
    /// 音频流的采样率，单位：hz。
    pub sampling_rate: Option<u64>,
    /// 音频流的编码格式，例如 aac。示例值：`aac`
    pub codec: Option<String>,
}

/// 点播媒体文件元信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaMetaData {
    /// 上传的媒体文件大小，单位：字节。
    pub size: Option<u64>,
    /// 容器类型，例如 m4a，mp4 等。示例值：`mp4`
    pub container: Option<String>,
    /// 视频流码率平均值与音频流码率平均值之和，单位：bps。
    pub bitrate: Option<u64>,
    /// 视频流高度的最大值，单位：px。示例值：`1080`
    pub height: Option<u64>,
    /// 视频流宽度的最大值，单位：px。示例值：`1080`
    pub width: Option<u64>,
    /// 视频时长，单位：秒。示例值：`30`
    pub duration: Option<f64>,
    /// 视频拍摄时的选择角度，单位：度。示例值：`90`
    pub rotate: Option<i64>,
    /// 视频流信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub video_stream_set: Vec<MediaVideoStreamItem>,
    /// 音频流信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub audio_stream_set: Vec<MediaAudioStreamItem>,
    /// 视频时长，单位：秒。示例值：`30.1`
    pub video_duration: Option<f64>,
    /// 音频时长，单位：秒。示例值：`30.1`
    pub audio_duration: Option<f64>,
    /// 媒体文件的 Md5 值。
    pub md5: Option<String>,
}

/// 转码信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaTranscodeItem {
    /// 转码后的视频文件地址。
    pub url: Option<String>,
    /// 转码规格 ID。取值 0 表示原始文件。示例值：`10010`
    pub definition: Option<u64>,
    /// 视频流码率平均值与音频流码率平均值之和，单位：bps。
    pub bitrate: Option<u64>,
    /// 视频流高度的最大值，单位：px。示例值：`720`
    pub height: Option<u64>,
    /// 视频流宽度的最大值，单位：px。示例值：`1080`
    pub width: Option<u64>,
    /// 媒体文件总大小，单位：字节。
    pub size: Option<u64>,
    /// 视频时长，单位：秒。示例值：`10`
    pub duration: Option<f64>,
    /// 视频的 md5 值。
    pub md5: Option<String>,
    /// 容器类型，例如 m4a，mp4 等。示例值：`mp4`
    pub container: Option<String>,
    /// 视频流信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub video_stream_set: Vec<MediaVideoStreamItem>,
    /// 音频流信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub audio_stream_set: Vec<MediaAudioStreamItem>,
    /// 数字水印类型。可选值：Trace、CopyRight、None。示例值：`Trace`
    pub digital_watermark_type: Option<String>,
    /// 版权信息。
    pub copy_right_watermark_text: Option<String>,
    /// 数字水印模板 id。示例值：`10000`
    pub blind_watermark_definition: Option<u64>,
    /// 转码生成的新 FileId，请求开启独立媒资输出时有效。
    pub file_id: Option<String>,
}

/// 点播文件转码信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaTranscodeInfo {
    /// 各规格的转码信息集合，每个元素代表一个规格的转码结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub transcode_set: Vec<MediaTranscodeItem>,
}

/// 转动图信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaAnimatedGraphicsItem {
    /// 转动图的文件地址。
    pub url: Option<String>,
    /// 转动图模板 ID。示例值：`20001`
    pub definition: Option<u64>,
    /// 动图格式，如 gif。示例值：`gif`
    pub container: Option<String>,
    /// 动图的高度，单位：px。示例值：`256`
    pub height: Option<u64>,
    /// 动图的宽度，单位：px。示例值：`256`
    pub width: Option<u64>,
    /// 动图码率，单位：bps。
    pub bitrate: Option<u64>,
    /// 动图大小，单位：字节。示例值：`1000`
    pub size: Option<u64>,
    /// 动图的 md5 值。
    pub md5: Option<String>,
    /// 动图在视频中的起始时间偏移，单位：秒。示例值：`5`
    pub start_time_offset: Option<f64>,
    /// 动图在视频中的结束时间偏移，单位：秒。示例值：`15`
    pub end_time_offset: Option<f64>,
}

/// 点播文件视频转动图结果信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaAnimatedGraphicsInfo {
    /// 视频转动图结果信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub animated_graphics_set: Vec<MediaAnimatedGraphicsItem>,
}

/// 采样截图信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaSampleSnapshotItem {
    /// 采样截图规格 ID。示例值：`10`
    pub definition: Option<u64>,
    /// 采样方式，取值范围：Percent、Time。示例值：`Percent`
    pub sample_type: Option<String>,
    /// 采样间隔。示例值：`30`
    pub interval: Option<u64>,
    /// 生成的截图 url 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_url_set: Vec<String>,
    /// 截图如果被打上了水印，被打水印的模板 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub water_mark_definition: Vec<u64>,
}

/// 点播文件采样截图信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaSampleSnapshotInfo {
    /// 特定规格的采样截图信息集合。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sample_snapshot_set: Vec<MediaSampleSnapshotItem>,
}

/// 雪碧图信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaImageSpriteItem {
    /// 雪碧图规格。示例值：`10`
    pub definition: Option<u64>,
    /// 雪碧图小图的高度。示例值：`142`
    pub height: Option<u64>,
    /// 雪碧图小图的宽度。示例值：`142`
    pub width: Option<u64>,
    /// 每一张雪碧图大图里小图的数量。示例值：`5`
    pub total_count: Option<u64>,
    /// 每一张雪碧图大图的地址。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_url_set: Vec<String>,
    /// 雪碧图子图位置与时间关系的 WebVtt 文件地址。
    pub web_vtt_url: Option<String>,
}

/// 点播文件雪碧图信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaImageSpriteInfo {
    /// 特定规格的雪碧图信息集合。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_sprite_set: Vec<MediaImageSpriteItem>,
}

/// 指定时间点截图信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaSnapshotByTimePicInfoItem {
    /// 该张截图对应视频文件中的时间偏移，单位为毫秒。示例值：`31000`
    pub time_offset: Option<f64>,
    /// 该张截图的 URL 地址。
    pub url: Option<String>,
    /// 截图如果被打上了水印，被打水印的模板 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub water_mark_definition: Vec<u64>,
}

/// 点播文件指定时间点截图信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaSnapshotByTimeOffsetItem {
    /// 指定时间点截图规格。示例值：`10`
    pub definition: Option<u64>,
    /// 同一规格的截图信息集合，每个元素代表一张截图。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pic_info_set: Vec<MediaSnapshotByTimePicInfoItem>,
}

/// 点播文件指定时间点截图信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaSnapshotByTimeOffsetInfo {
    /// 特定规格的指定时间点截图信息集合。目前每种规格只能有一套截图。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub snapshot_by_time_offset_set: Vec<MediaSnapshotByTimeOffsetItem>,
}

/// 视频打点信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MediaKeyFrameDescItem {
    /// 打点的视频偏移时间，单位：秒。示例值：`0`
    pub time_offset: f64,
    /// 打点的内容字符串，限制 1-128 个字符。
    #[builder(into)]
    pub content: String,
}

/// 视频打点信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaKeyFrameDescInfo {
    /// 视频打点信息数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub key_frame_desc_set: Vec<MediaKeyFrameDescItem>,
}

/// 字幕信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaSubtitleItem {
    /// 字幕的唯一标识。示例值：`MySubtitleId`
    pub id: Option<String>,
    /// 字幕名字。示例值：`MySubtitle`
    pub name: Option<String>,
    /// 字幕语言。示例值：`zh`
    pub language: Option<String>,
    /// 字幕格式。取值范围如下：vtt。示例值：`vtt`
    pub format: Option<String>,
    /// 字幕 URL。
    pub url: Option<String>,
    /// 字幕来源，取值范围：UserUploaded、AIRecognition。示例值：`UserUploaded`
    pub source: Option<String>,
}

/// 字幕输入参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MediaSubtitleInput {
    /// 字幕名字，长度限制：64 个字符。示例值：`MySubtitle`
    #[builder(into)]
    pub name: String,
    /// 字幕语言。示例值：`zh`
    #[builder(into)]
    pub language: String,
    /// 字幕格式。取值范围如下：vtt。示例值：`vtt`
    #[builder(into)]
    pub format: String,
    /// 字幕内容，进行 Base64 编码后的字符串。
    #[builder(into)]
    pub content: String,
    /// 字幕的唯一标识。长度不能超过16个字符。示例值：`MySubtitleId`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub id: Option<String>,
}

/// 点播文件字幕信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaSubtitleInfo {
    /// 字幕信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subtitle_set: Vec<MediaSubtitleItem>,
}

/// 转自适应码流子流信息。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaSubStreamInfoItem {
    /// 子流类型，取值范围：audio、video。示例值：`video`
    pub r#type: Option<String>,
    /// 当子流为视频流时，视频画面宽度，单位：px。示例值：`1080`
    pub width: Option<u64>,
    /// 当子流为视频流时，视频画面高度，单位：px。示例值：`1920`
    pub height: Option<u64>,
    /// 子流媒体文件大小，单位：Byte。
    pub size: Option<u64>,
}

/// 转自适应码流信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdaptiveDynamicStreamingInfoItem {
    /// 转自适应码流规格。示例值：`10`
    pub definition: Option<u64>,
    /// 打包格式，取值范围：HLS、DASH。示例值：`HLS`
    pub package: Option<String>,
    /// 加密类型。示例值：`SimpleAES`
    pub drm_type: Option<String>,
    /// 播放地址。
    pub url: Option<String>,
    /// 媒体文件大小，单位：字节。
    pub size: Option<u64>,
    /// 数字水印类型。可选值：Trace、CopyRight、None。示例值：`Trace`
    pub digital_watermark_type: Option<String>,
    /// 子流信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sub_stream_set: Vec<MediaSubStreamInfoItem>,
    /// 版权信息。
    pub copy_right_watermark_text: Option<String>,
    /// 数字水印模板 id。示例值：`10000`
    pub blind_watermark_definition: Option<u64>,
    /// 字幕信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subtitle_set: Vec<MediaSubtitleItem>,
    /// 默认字幕的唯一标识。示例值：`subtitle1`
    pub default_subtitle_id: Option<String>,
    /// DRM 加密方法。示例值：`cbcs`
    pub drm_encrypt_type: Option<String>,
}

/// 转自适应码流信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaAdaptiveDynamicStreamingInfo {
    /// 转自适应码流信息数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub adaptive_dynamic_streaming_set: Vec<AdaptiveDynamicStreamingInfoItem>,
}

/// 小程序音视频审核概要元信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaMiniProgramReviewElem {
    /// 音视频审核类型。示例值：`Porn`
    pub r#type: Option<String>,
    /// 音视频审核意见。pass、block、review。示例值：`pass`
    pub suggestion: Option<String>,
    /// 音视频审核结果置信度。取值 0~100。示例值：`100`
    pub confidence: Option<f64>,
}

/// 小程序音视频审核信息单元
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaMiniProgramReviewInfoItem {
    /// 模板 id。小程序视频发布的视频所对应的转码模板 ID，为 0 代表原始视频。示例值：`0`
    pub definition: Option<u64>,
    /// 视频元信息。
    pub meta_data: Option<MediaMetaData>,
    /// 小程序音视频审核视频播放地址。
    pub url: Option<String>,
    /// 小程序视频发布状态：Pass、Rejected。示例值：`Pass`
    pub review_result: Option<String>,
    /// 小程序音视频审核元素。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub review_summary: Vec<MediaMiniProgramReviewElem>,
}

/// 小程序音视频审核信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaMiniProgramReviewInfo {
    /// 音视频审核信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub mini_program_review_list: Vec<MediaMiniProgramReviewInfoItem>,
}

/// 审核信息。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewInfo {
    /// 审核模板 ID。示例值：`10`
    pub definition: Option<u64>,
    /// 审核的结果建议，取值范围：pass、review、block。示例值：`pass`
    pub suggestion: Option<String>,
    /// 审核类型，当 Suggestion 为 review 或 block 时有效，格式为：Form.Label。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub type_set: Vec<String>,
    /// 审核时间，使用 ISO 日期格式。
    pub review_time: Option<String>,
}

/// 文件审核信息。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FileReviewInfo {
    /// 媒体审核信息。注意：此字段可能返回 null，表示取不到有效值。
    pub media_review_info: Option<ReviewInfo>,
    /// 媒体封面审核信息。注意：此字段可能返回 null，表示取不到有效值。
    pub cover_review_info: Option<ReviewInfo>,
}

/// MPS 输出文件信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSOutputFileInfo {
    /// MPS 输出文件类型，可取值：Video、Cover、Audio、Output。示例值：`Output`
    pub file_type: Option<String>,
    /// MPS 输出文件的 URL。
    pub url: Option<String>,
}

/// MPS 智能任务
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSAiMediaTask {
    /// MPS 智能任务的模板 ID。示例值：`10`
    pub definition: Option<u64>,
    /// MPS 智能任务输出文件集合。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub output_file: Vec<MPSOutputFileInfo>,
    /// MPS 智能任务返回的结果，以 JSON 格式返回。
    pub output_text: Option<String>,
}

/// MPS AI 媒资任务项
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSAiMediaItem {
    /// MPS 智能处理任务类型。示例值：`AiAnalysis.HighlightTask`
    pub task_type: Option<String>,
    /// MPS 智能处理任务结果集合。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ai_media_tasks: Vec<MPSAiMediaTask>,
}

/// 使用 MPS 进行处理后的智能媒体信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSAiMediaInfo {
    /// MPS 处理后的智能媒体信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ai_media_list: Vec<MPSAiMediaItem>,
}

/// 图片理解信息项。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageUnderstandingItem {
    /// 模板 id。示例值：`14`
    pub definition: Option<u64>,
    /// 任务输出文件。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub output_file: Vec<MPSOutputFileInfo>,
}

/// 图片理解信息。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageUnderstandingInfo {
    /// 图片理解项集合。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_understanding_set: Vec<ImageUnderstandingItem>,
}

/// 知识库媒体分析结果。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KnowledgeAnalysisResult {
    /// 处理任务类型。示例值：`AiAnalysis.DescriptionTask`
    pub task_type: Option<String>,
    /// 任务输出文件集合。
    pub file: Option<MPSOutputFileInfo>,
}

/// 知识库媒体分析信息。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KnowledgeAnalysisInfo {
    /// 大模型解析模板号。示例值：`100`
    pub definition: Option<u64>,
    /// 大模型解析结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub analysis_results: Vec<KnowledgeAnalysisResult>,
}

/// 媒资当导入的知识库列表，以及使用的解析模板等详细信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KnowledgeBaseDetail {
    /// 知识库 ID。示例值：`kb-**`
    pub knowledge_base_id: Option<String>,
    /// 关联的大模型解析模板。示例值：`100`
    pub definition: Option<u64>,
    /// 入库时间。示例值：`2026-06-22T09:09:31Z`
    pub import_time: Option<String>,
}

/// 媒资智能知识库信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KnowledgeBasesInfo {
    /// 当前媒资当导入的知识库列表。示例值：`["default"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub bases: Vec<String>,
    /// 知识库中媒体分析信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub knowledge_analysis_infos: Vec<KnowledgeAnalysisInfo>,
    /// 当前媒资当导入的知识库列表，以及使用的解析模板等详细信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub knowledge_base_details: Vec<KnowledgeBaseDetail>,
}

/// 人脸识别输出文件信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FaceRecognitionOutputFileInfo {
    /// 人脸识别输出文件类型。枚举值：Output。示例值：`Output`
    pub file_type: Option<String>,
    /// 人脸识别输出文件的 URL。
    pub url: Option<String>,
}

/// 人脸识别任务
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FaceRecognitionTask {
    /// 人脸识别模板编号。示例值：`100006`
    pub definition: Option<u64>,
    /// 输出文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub output_file: Vec<FaceRecognitionOutputFileInfo>,
}

/// 人脸识别的媒体信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FaceRecognitionInfo {
    /// 人脸识别任务列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub face_recognition_tasks: Vec<FaceRecognitionTask>,
}

/// 点播文件信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaInfo {
    /// 基础信息。注意：此字段可能返回 null，表示取不到有效值。
    pub basic_info: Option<MediaBasicInfo>,
    /// 元信息。注意：此字段可能返回 null，表示取不到有效值。
    pub meta_data: Option<MediaMetaData>,
    /// 转码结果信息。注意：此字段可能返回 null，表示取不到有效值。
    pub transcode_info: Option<MediaTranscodeInfo>,
    /// 转动图结果信息。注意：此字段可能返回 null，表示取不到有效值。
    pub animated_graphics_info: Option<MediaAnimatedGraphicsInfo>,
    /// 采样截图信息。注意：此字段可能返回 null，表示取不到有效值。
    pub sample_snapshot_info: Option<MediaSampleSnapshotInfo>,
    /// 雪碧图信息。注意：此字段可能返回 null，表示取不到有效值。
    pub image_sprite_info: Option<MediaImageSpriteInfo>,
    /// 指定时间点截图信息。注意：此字段可能返回 null，表示取不到有效值。
    pub snapshot_by_time_offset_info: Option<MediaSnapshotByTimeOffsetInfo>,
    /// 视频打点信息。注意：此字段可能返回 null，表示取不到有效值。
    pub key_frame_desc_info: Option<MediaKeyFrameDescInfo>,
    /// 转自适应码流信息。注意：此字段可能返回 null，表示取不到有效值。
    pub adaptive_dynamic_streaming_info: Option<MediaAdaptiveDynamicStreamingInfo>,
    /// 小程序审核信息。注意：此字段可能返回 null，表示取不到有效值。
    pub mini_program_review_info: Option<MediaMiniProgramReviewInfo>,
    /// 字幕信息。注意：此字段可能返回 null，表示取不到有效值。
    pub subtitle_info: Option<MediaSubtitleInfo>,
    /// 媒体文件唯一标识 ID。
    pub file_id: Option<String>,
    /// 审核信息。注意：此字段可能返回 null，表示取不到有效值。
    pub review_info: Option<FileReviewInfo>,
    /// MPS 智能媒资信息。
    #[serde(rename = "MPSAiMediaInfo")]
    pub mps_ai_media_info: Option<MPSAiMediaInfo>,
    /// 图片理解信息。注意：此字段可能返回 null，表示取不到有效值。
    pub image_understanding_info: Option<ImageUnderstandingInfo>,
    /// 智能知识库信息。
    pub knowledge_bases_info: Option<KnowledgeBasesInfo>,
    /// 人脸识别信息。
    pub face_recognition_info: Option<FaceRecognitionInfo>,
}

/// `DeleteMediaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31764>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteMediaRequest {
    /// 媒体文件的唯一标识。示例值：`7447398156998994860`
    #[builder(into)]
    pub file_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 指定本次需要删除的部分。默认值为 `[]`，表示删除媒体及其对应的全部视频处理文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_parts: Option<Vec<MediaDeleteItem>>,
}

/// `DescribeMediaInfosRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31763>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMediaInfosRequest {
    /// 媒体文件 ID 列表，最大 19。
    #[builder(into)]
    pub file_ids: Vec<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 指定所有媒体文件需要返回的信息。如果未填写该字段，默认返回所有信息。示例值：`["basicInfo"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<String>>,
}

/// `DescribeMediaInfosResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31763>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMediaInfosResponse {
    /// 媒体文件信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub media_info_set: Vec<MediaInfo>,
    /// 不存在的文件 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub not_exist_file_id_set: Vec<String>,
}

/// `ModifyMediaInfoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31762>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMediaInfoRequest {
    /// 媒体文件唯一标识。示例值：`1397757908281707614`
    #[builder(into)]
    pub file_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 媒体文件名称，最长 64 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 媒体文件描述，最长 128 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 媒体文件分类 ID。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub class_id: Option<u64>,
    /// 媒体文件过期时间，采用 ISO 日期格式。填“9999-12-31T23:59:59Z”表示永不过期。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 视频封面图片文件进行 Base64 编码后的字符串，仅支持 gif、jpeg、png 三种图片格式。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cover_data: Option<String>,
    /// 新增的一组视频打点信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub add_key_frame_descs: Option<Vec<MediaKeyFrameDescItem>>,
    /// 要删除的一组视频打点信息的时间偏移，单位：秒。示例值：`[5]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_key_frame_descs: Option<Vec<f64>>,
    /// 取值 1 表示清空视频打点信息，其他值无意义。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub clear_key_frame_descs: Option<i64>,
    /// 新增的一组标签。示例值：`["mytag"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub add_tags: Option<Vec<String>>,
    /// 要删除的一组标签。示例值：`["mytag"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_tags: Option<Vec<String>>,
    /// 取值 1 表示清空媒体文件所有标签，其他值无意义。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub clear_tags: Option<i64>,
    /// 新增一组字幕。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub add_subtitles: Option<Vec<MediaSubtitleInput>>,
    /// 待删除字幕的唯一标识。示例值：`["subtitle"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_subtitle_ids: Option<Vec<String>>,
    /// 取值 1 表示清空媒体文件所有的字幕信息，其他值无意义。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub clear_subtitles: Option<i64>,
    /// 待出库的知识库 ID。示例值：`["kb-**"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_knowledge_bases: Option<Vec<String>>,
    /// 取值 1 表示从所有知识库中移除此媒体文件，其他值无意义。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub clear_knowledge_bases: Option<i64>,
}

/// `ModifyMediaInfoResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31762>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyMediaInfoResponse {
    /// 新的视频封面 URL。仅当请求携带 CoverData 时此返回值有效。
    pub cover_url: Option<String>,
    /// 新增的字幕信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub added_subtitle_set: Vec<MediaSubtitleItem>,
}

/// `SearchMediaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31813>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SearchMediaRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500035838`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 文件 ID 集合，匹配集合中的任意元素。数组长度限制：10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_ids: Option<Vec<String>>,
    /// 文件名集合，模糊匹配媒体文件的文件名。数组长度限制：10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub names: Option<Vec<String>>,
    /// 文件名前缀，前缀匹配媒体文件的文件名。数组长度限制：10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name_prefixes: Option<Vec<String>>,
    /// 文件描述集合，模糊匹配媒体文件的描述。数组长度限制：10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub descriptions: Option<Vec<String>>,
    /// 分类 ID 集合，匹配集合指定 ID 的分类及其所有子类。数组长度限制：10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub class_ids: Option<Vec<i64>>,
    /// 标签集合，匹配集合中任意元素。数组长度限制：16。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<String>>,
    /// 文件类型。匹配集合中的任意元素：Video、Audio、Image。示例值：`["Video"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub categories: Option<Vec<String>>,
    /// 媒体文件来源集合。数组长度限制：10。示例值：`["Record"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_types: Option<Vec<String>>,
    /// 推流直播码集合。数组长度限制：10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stream_ids: Option<Vec<String>>,
    /// 匹配创建时间在此时间段内的文件。包含所指定的头尾时间点。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub create_time: Option<TimeRange>,
    /// 匹配过期时间在此时间段内的文件，无法检索到已过期文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expire_time: Option<TimeRange>,
    /// 媒体文件存储地区。数组长度限制：20。示例值：`["ap-chongqing"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_regions: Option<Vec<String>>,
    /// 存储类型数组。可选值有：STANDARD、STANDARD_IA、ARCHIVE、DEEP_ARCHIVE。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_classes: Option<Vec<String>>,
    /// 媒体文件封装格式集合。数组长度限制：10。示例值：`["mp4"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_types: Option<Vec<String>>,
    /// 媒体文件状态，匹配集合中任意元素。Normal、SystemForbidden、Forbidden。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<Vec<String>>,
    /// 媒体文件审核结果，匹配集合中任意元素。pass、review、block、notModerated。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub review_results: Option<Vec<String>>,
    /// TRTC 应用 ID 集合。数组长度限制：10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub trtc_sdk_app_ids: Option<Vec<u64>>,
    /// TRTC 房间 ID 集合。数组长度限制：10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub trtc_room_ids: Option<Vec<String>>,
    /// 指定所有媒体文件需要返回的信息。如果未填写该字段，默认返回所有信息。示例值：`["basicInfo"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<String>>,
    /// 排序方式。Sort.Field 可选 CreateTime。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort: Option<SortBy>,
    /// 分页返回的起始偏移量，默认值：0。取值范围：Offset + Limit 不超过 5000。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页返回的记录条数，默认值：10。取值范围：Offset + Limit 不超过 5000。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// （不推荐：应使用 Names、NamePrefixes 或 Descriptions 替代）搜索文本，模糊匹配媒体文件名称或描述信息。长度限制：64 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub text: Option<String>,
    /// （不推荐：应使用 SourceTypes 替代）媒体文件来源。示例值：`Record`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_type: Option<String>,
    /// （不推荐：应使用 StreamIds 替代）推流直播码。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stream_id: Option<String>,
    /// （不推荐：应使用 CreateTime 替代）创建时间的开始时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// （不推荐：应使用 CreateTime 替代）创建时间的结束时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
    /// 该字段已无效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vids: Option<Vec<String>>,
    /// 该字段已无效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vid: Option<String>,
    /// 直播推流 Domain，当媒资来源是直播录制时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stream_domains: Option<Vec<String>>,
    /// 直播推流 Path，当媒资来源是直播录制时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stream_paths: Option<Vec<String>>,
    /// 知识库 ID，匹配集合中任意元素。示例值：`["default"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub knowledge_bases: Option<Vec<String>>,
}

/// `SearchMediaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31813>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchMediaResponse {
    /// 符合搜索条件的记录总数。最大值：5000。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 媒体文件信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub media_info_set: Vec<MediaInfo>,
}

/// `ForbidMediaDistributionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/40636>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ForbidMediaDistributionRequest {
    /// 媒体文件列表，每次最多可提交 20 条。
    #[builder(into)]
    pub file_ids: Vec<String>,
    /// forbid：禁播，recover：解禁。示例值：`forbid`
    #[builder(into)]
    pub operation: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `ForbidMediaDistributionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/40636>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ForbidMediaDistributionResponse {
    /// 不存在的文件 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub not_exist_file_id_set: Vec<String>,
}

/// `ModifyMediaStorageClassRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/70862>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMediaStorageClassRequest {
    /// 媒体文件唯一标识列表，最大长度：100。
    #[builder(into)]
    pub file_ids: Vec<String>,
    /// 目标存储类型。可选值有：STANDARD、STANDARD_IA、ARCHIVE、DEEP_ARCHIVE。示例值：`STANDARD`
    #[builder(into)]
    pub storage_class: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500035838`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 取回模式。当文件的存储类型从归档或深度归档转换为标准存储时需要指定。示例值：`Standard`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub restore_tier: Option<String>,
}

/// `RestoreMediaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/75728>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RestoreMediaRequest {
    /// 媒体文件唯一标识列表，最大长度：100。
    #[builder(into)]
    pub file_ids: Vec<String>,
    /// 解冻出的临时媒体文件的可访问持续时长，必须大于 0，单位为天。示例值：`5`
    pub restore_day: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500035838`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 解冻模式。归档存储可选 Expedited、Standard、Bulk；深度归档存储可选 Standard、Bulk。示例值：`Expedited`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub restore_tier: Option<String>,
}

/// 知识库信息。
///
/// 被如下接口引用：DescribeKnowledgeBases。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KnowledgeBaseInfo {
    /// 知识库 ID。示例值：`kb-**`
    pub knowledge_base_id: Option<String>,
    /// 知识库名称。
    pub name: Option<String>,
    /// 知识库描述。
    pub description: Option<String>,
    /// 知识库的索引类型。枚举值：Semantic、DNA。示例值：`Semantic`
    pub index_type: Option<String>,
    /// 允许入库的媒体类型。枚举值：Video、Image。示例值：`Video`
    pub media_type: Option<String>,
    /// 知识库状态。枚举值：creating、active、deleting。示例值：`creating`
    pub status: Option<String>,
    /// 知识库创建时间。示例值：`2026-07-14T02:52:13Z`
    pub create_time: Option<String>,
}

/// `CreateKnowledgeBaseRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/135377>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateKnowledgeBaseRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000`
    pub sub_app_id: u64,
    /// 知识库名称。长度限制：1-64 个字符。
    #[builder(into)]
    pub name: String,
    /// 知识库描述。长度限制：最多 256 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 知识库的索引类型。枚举值：Semantic、DNA。默认值：Semantic。示例值：`DNA`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub index_type: Option<String>,
    /// 允许入库的媒体类型。枚举值：Video、Image。默认值：Video。示例值：`Video`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_type: Option<String>,
}

/// `CreateKnowledgeBaseResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/135377>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateKnowledgeBaseResponse {
    /// 创建成功后的知识库 ID。示例值：`kb-**`
    pub knowledge_base_id: Option<String>,
}

/// `DeleteKnowledgeBaseRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/135376>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteKnowledgeBaseRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000`
    pub sub_app_id: u64,
    /// 要删除的知识库 ID。示例值：`kb-**`
    #[builder(into)]
    pub knowledge_base_id: String,
}

/// `DescribeKnowledgeBasesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/135375>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKnowledgeBasesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000`
    pub sub_app_id: u64,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：100，最大值：100。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 按知识库名称精确匹配筛选，不填则返回所有知识库。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
}

/// `DescribeKnowledgeBasesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/135375>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeKnowledgeBasesResponse {
    /// 符合条件的知识库总数。包含隐式的默认知识库。示例值：`1`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 知识库信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub knowledge_base_set: Vec<KnowledgeBaseInfo>,
}

/// `ImportMediaKnowledgeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126286>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ImportMediaKnowledgeRequest {
    /// 点播应用 ID。示例值：`1490012345`
    pub sub_app_id: u64,
    /// 媒体文件 ID。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: String,
    /// 大模型理解模板的唯一标识。示例值：`100`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub definition: Option<u64>,
    /// 知识库 ID 列表，留空时将使用默认知识库。示例值：`["kb-**"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub knowledge_base_ids: Option<Vec<String>>,
}

/// `ImportMediaKnowledgeResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126286>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportMediaKnowledgeResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// 云点播中存储的文件。
///
/// 被如下接口引用：ListFiles。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FileContent {
    /// 对象键。示例值：`fir1/a.mp4`
    pub key: Option<String>,
    /// 对象最后修改时间，为 ISO8601 格式。示例值：`2019-05-24T10:56:40Z`
    pub last_modified: Option<String>,
    /// 对象的实体标签（Entity Tag）。
    #[serde(rename = "ETag")]
    pub etag: Option<String>,
    /// 对象大小，单位为 Byte。示例值：`100`
    pub size: Option<u64>,
    /// 存储类型，例如 STANDARD_IA、ARCHIVE。示例值：`STANDARD_IA`
    pub storage_class: Option<String>,
    /// 此文件对应的媒体文件的唯一标识。
    pub file_id: Option<String>,
    /// 文件分类：Video、Audio、Image、Other。示例值：`Video`
    pub category: Option<String>,
    /// 文件类型。可选值：OriginalFiles、TranscodeFiles、AdaptiveDynamicStreamingFiles、SubtitleFiles、SampleSnapshotFiles、ImageSpriteFiles、SnapshotByTimeOffsetFiles。示例值：`OriginalFiles`
    pub file_type: Option<String>,
    /// 视频模板号。示例值：`10`
    pub definition: Option<u64>,
    /// 字幕 ID。仅当 FileType=SubtitleFiles 时有值。
    #[serde(rename = "SubtitleID")]
    pub subtitle_id: Option<String>,
}

/// `ListFilesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127690>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ListFilesRequest {
    /// 点播应用 ID。示例值：`1500035838`
    pub sub_app_id: u64,
    /// 对象键匹配前缀，限定响应中只包含指定前缀的对象键。示例值：`dir/`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prefix: Option<String>,
    /// 一个字符的分隔符，用于对对象键进行分组。示例值：`/`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delimiter: Option<String>,
    /// 单次返回最大的条目数量，默认值为 100，最小为 1，最大为 100。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_keys: Option<u64>,
    /// 起始对象键标记。示例值：`path/a.mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub marker: Option<String>,
    /// 文件类型。匹配集合中的任意元素：Video、Audio、Image。示例值：`["Video"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub categories: Option<Vec<String>>,
}

/// `ListFilesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127690>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ListFilesResponse {
    /// 响应条目是否被截断。示例值：`true`
    pub is_truncated: Option<bool>,
    /// 仅当响应条目有截断（IsTruncated 为 true）才会返回该节点。
    pub next_marker: Option<String>,
    /// 公共前缀。仅当请求中指定了 delimiter 参数才有可能返回该节点。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub common_prefixes: Vec<String>,
    /// 对象条目。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub contents: Vec<FileContent>,
}

/// `ModifyKnowledgeBaseRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/135374>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyKnowledgeBaseRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000`
    pub sub_app_id: u64,
    /// 要修改的知识库 ID。示例值：`kb-**`
    #[builder(into)]
    pub knowledge_base_id: String,
    /// 新的知识库名称。长度限制：1-64 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 新的知识库描述。长度限制：最多 256 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}

/// 语义搜索结果。
///
/// 被如下接口引用：DescribeTaskDetail, SearchMediaBySemantics。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SemanticsSearchResult {
    /// 媒体文件唯一标识 ID。
    pub file_id: Option<String>,
    /// 智能媒资为当前片段生成的标题。
    pub title: Option<String>,
    /// 视频在本次检索中的得分，得分越高和检索值越相似，取值范围 `[0,1]`。示例值：`0.8`
    pub score: Option<f64>,
    /// 视频片段的开始时间，单位：秒。示例值：`10.0`
    pub start_time_offset: Option<f64>,
    /// 视频片段的结束时间，单位：秒。示例值：`20.0`
    pub end_time_offset: Option<f64>,
}

/// `SearchMediaBySemanticsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126287>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SearchMediaBySemanticsRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1000000000`
    pub sub_app_id: u64,
    /// 需要进行搜索的文本内容。与 FileId、Url 三选一且互斥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub text: Option<String>,
    /// 需要进行搜索的图片 FileId。必须是图片类型媒资，且与 Text、Url 三选一且互斥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_id: Option<String>,
    /// 需要进行搜索的图片 Url。必须是图片 Url，且与 Text、FileId 三选一且互斥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub url: Option<String>,
    /// 知识库 ID，留空时将使用默认知识库。当输入为图片时，必须选择 MediaType=Image 的知识库。示例值：`kb-**`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub knowledge_base_id: Option<String>,
    /// 返回的记录条数，默认值：20。取值范围：[1, 100]。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 文件类型。匹配集合中的任意元素：Video、Audio、Image。示例值：`["Video"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub categories: Option<Vec<String>>,
    /// 分类 ID 集合，匹配集合指定 ID 的分类及其所有子类。数组长度限制：10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub class_ids: Option<Vec<i64>>,
    /// 标签集合，匹配集合中任意元素。数组长度限制：16。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<String>>,
    /// 人物集合，匹配出现了所有传入人物的片段。数组长度限制：16。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub persons: Option<Vec<String>>,
    /// 搜索的任务类型，可选值有：AiAnalysis.DescriptionTask、SmartSubtitle.AsrFullTextTask。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_types: Option<Vec<String>>,
}

/// `SearchMediaBySemanticsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126287>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchMediaBySemanticsResponse {
    /// 媒体列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub search_results: Vec<SemanticsSearchResult>,
}
