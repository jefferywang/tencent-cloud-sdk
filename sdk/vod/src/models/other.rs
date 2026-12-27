//! 其他接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

use super::common::expose_option_secret;
use super::media::MediaMetaData;

/// 图片智能内容识别任务输入。
///
/// 被如下接口引用：ProcessImage。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ImageContentReviewInput {
    /// 图片智能内容审核模板 ID。当前只支持：`10`（所有审核类型均打开）。示例值：`10`
    pub definition: u64,
}

/// 图片 OCR 文字鉴别信息的任务结果类型。
///
/// 被如下接口引用：ProcessImage。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContentReviewOcrResult {
    /// OCR 文字鉴别结果的评分，分值为 0 到 100。示例值：`0`
    pub confidence: Option<f64>,
    /// OCR 文字鉴别的结果建议，取值范围：`pass`、`review`、`block`。示例值：`pass`
    pub suggestion: Option<String>,
    /// OCR 文字鉴别的嫌疑关键词列表。示例值：`["text"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub keyword_set: Vec<String>,
    /// OCR 文字鉴别的嫌疑文字出现的区域坐标（像素级），`[x1, y1, x2, y2]`。示例值：`[0, 0, 100, 100]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
}

/// 图片画面审核涉及令人反感的信息的任务结果类型。
///
/// 被如下接口引用：ProcessImage。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PornImageResult {
    /// 鉴别涉及令人反感的信息的评分，分值为 0 到 100。示例值：`90`
    pub confidence: Option<f64>,
    /// 鉴别涉及令人反感的信息的结果建议，取值范围：`pass`、`review`、`block`。示例值：`pass`
    pub suggestion: Option<String>,
    /// 鉴别涉及令人反感的信息的结果标签。示例值：`porn`
    pub label: Option<String>,
}

/// 图片画面审核涉及令人不安全的信息的任务结果类型。
///
/// 被如下接口引用：ProcessImage。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TerrorismImageResult {
    /// 鉴别涉及令人不安全的信息的评分，分值为 0 到 100。示例值：`100`
    pub confidence: Option<f64>,
    /// 鉴别涉及令人不安全的信息的结果建议，取值范围：`pass`、`review`、`block`。示例值：`block`
    pub suggestion: Option<String>,
    /// 鉴别涉及令人不安全的信息的结果标签。示例值：`guns`
    pub label: Option<String>,
}

/// 图片画面审核涉及令人不适宜信息的任务结果类型。
///
/// 被如下接口引用：ProcessImage。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PoliticalImageResult {
    /// 鉴别涉及令人不适宜信息的评分，分值为 0 到 100。示例值：`90`
    pub confidence: Option<f64>,
    /// 鉴别涉及令人不适宜信息的结果建议，取值范围：`pass`、`review`、`block`。示例值：`pass`
    pub suggestion: Option<String>,
    /// 涉及令人不适宜的信息、违规图标名字。示例值：`PoliticalName`
    pub name: Option<String>,
    /// 涉及令人不适宜的信息、违规图标出现的区域坐标（像素级）。示例值：`[529,212,580,242]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
}

/// 图片智能内容识别任务结果。
///
/// 被如下接口引用：ProcessImage。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContentReviewResult {
    /// 结果类型。示例值：`Porn.Image`
    pub r#type: Option<String>,
    /// 图片画面中的鉴别令人反感的信息结果，当 Type 为 `Porn.Image` 时有效。
    pub porn_image_result: Option<PornImageResult>,
    /// 图片画面中的鉴别令人不安全的信息结果，当 Type 为 `Terrorism.Image` 时有效。
    pub terrorism_image_result: Option<TerrorismImageResult>,
    /// 图片画面中的鉴别令人不适宜信息结果，当 Type 为 `Political.Image` 时有效。
    pub political_image_result: Option<PoliticalImageResult>,
    /// 图片 OCR 文字中的鉴别令人反感的信息结果，当 Type 为 `Porn.Ocr` 时有效。
    pub porn_ocr_result: Option<ContentReviewOcrResult>,
    /// 图片 OCR 中的鉴别令人不安全的信息结果，当 Type 为 `Terrorism.Ocr` 时有效。
    pub terrorism_ocr_result: Option<ContentReviewOcrResult>,
    /// 图片 OCR 文字中的鉴别令人不适宜信息结果，当 Type 为 `Political.Ocr` 时有效。
    pub political_ocr_result: Option<ContentReviewOcrResult>,
}

/// 标签键值。
///
/// 被如下接口引用：CreateSubAppId, DescribeSubAppIds。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResourceTag {
    /// 标签键。示例值：`key`
    #[builder(into)]
    pub tag_key: String,
    /// 标签值。示例值：`value`
    #[builder(into)]
    pub tag_value: String,
}

/// 子应用信息。
///
/// 被如下接口引用：DescribeSubAppIds。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubAppIdInfo {
    /// 子应用 ID。示例值：`1490012345`
    pub sub_app_id: Option<u64>,
    /// 子应用名称。示例值：`MyAppName`
    pub sub_app_id_name: Option<String>,
    /// 子应用简介。示例值：`description of my app`
    pub description: Option<String>,
    /// 子应用创建时间，采用 ISO 日期格式。示例值：`2020-09-07T00:00:00+08:00`
    pub create_time: Option<String>,
    /// 子应用状态，有效值：`On`、`Off`、`Destroying`、`Destroyed`。示例值：`On`
    pub status: Option<String>,
    /// 子应用名称（该字段已不推荐使用，建议使用新的子应用名称字段 SubAppIdName）。示例值：`MyAppName`
    pub name: Option<String>,
    /// 此应用的模式，可选值为：`fileid`、`fileid+path`。示例值：`fileid`
    pub mode: Option<String>,
    /// 子应用已启用的存储地域。示例值：`["ap-beijing"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub storage_regions: Vec<String>,
    /// 子应用绑定的 tag。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<ResourceTag>,
}

/// 简单加密加解密密钥对。
///
/// 被如下接口引用：DescribeDrmDataKey。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SimpleAesEdkPair {
    /// 加密后的数据密钥。示例值：`CI****Iy`
    pub edk: Option<String>,
    /// 数据密钥。返回的数据密钥 DK 为 Base64 编码字符串。敏感字段，受 [`SecretString`] 保护。示例值：`h****==`
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub dk: Option<SecretString>,
}

impl std::fmt::Debug for SimpleAesEdkPair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SimpleAesEdkPair")
            .field("edk", &self.edk)
            .field("dk", &self.dk.as_ref().map(|_| "***"))
            .finish()
    }
}

impl SimpleAesEdkPair {
    /// 暴露数据密钥明文。
    pub fn dk(&self) -> Option<&str> {
        expose_option_secret(&self.dk)
    }
}

/// 即时剪辑后媒体的片段信息。
///
/// 被如下接口引用：LiveRealTimeClip。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LiveRealTimeClipMediaSegmentInfo {
    /// 片段的起始时间。格式参照 ISO 日期格式说明。示例值：`2018-10-01T18:00:00+08:00`
    pub start_time: Option<String>,
    /// 片段的结束时间。格式参照 ISO 日期格式说明。示例值：`2018-10-01T18:00:00+08:00`
    pub end_time: Option<String>,
}

/// 直播即时剪辑流信息。
///
/// 被如下接口引用：LiveRealTimeClip。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LiveRealTimeClipStreamInfo {
    /// 直播流类型，可选值：`Original`（原始流，默认值）、`Transcoding`（转码流）。示例值：`Original`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 直播转码模板 ID。当 Type 值为 `Transcoding` 时，必须填写。示例值：`0`
    #[builder(into)]
    pub template_id: Option<u64>,
}

/// 快速媒体编辑操作的输入媒体类型。
///
/// 被如下接口引用：FastEditMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct FastEditMediaFileInfo {
    /// 媒体的 ID。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: String,
    /// 操作的音视频类型，可选值有：`Transcode`、`Original`。注意：操作的音视频，必须为 HLS 格式。示例值：`Original`
    #[builder(into)]
    pub audio_video_type: String,
    /// 当 AudioVideoType 为 Transcode 时有效，表示操作媒体的转码模板 ID。示例值：`100210`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub transcode_definition: Option<u64>,
    /// 媒体剪辑起始的偏移时间，单位：秒。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 媒体剪辑结束的时间偏移，单位：秒。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time_offset: Option<f64>,
}

/// MPS 智能分析模板配置选项。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSAIAnalysisConfigureInfo {
    /// 智能分类任务开关，可选值：`ON`、`OFF`。示例值：`OFF`
    #[builder(into)]
    pub switch: Option<String>,
}

/// MPS 智能分析模板输入。
///
/// 被如下接口引用：CreateMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSAIAnalysisTemplate {
    /// 视频内容分析模板名称，长度限制：64 个字符。示例值：`智能分析`
    #[builder(into)]
    pub name: String,
    /// 视频内容分析模板描述信息，长度限制：256 个字符。示例值：`智能分析模板`
    #[builder(into)]
    pub comment: String,
    /// 智能分类任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub classification_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能标签任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能封面任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cover_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能按帧标签任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub frame_tag_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能拆条任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub split_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能集锦任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub highlight_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能片头片尾任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub opening_and_ending_configure: Option<MPSAIAnalysisConfigureInfo>,
}

/// MPS 智能分析模板更新输入。
///
/// 被如下接口引用：ModifyMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSAIAnalysisTemplateForUpdate {
    /// 视频内容分析模板唯一标识。示例值：`30188`
    pub definition: u64,
    /// 视频内容分析模板名称，长度限制：64 个字符。示例值：`智能分析`
    #[builder(into)]
    pub name: String,
    /// 视频内容分析模板描述信息，长度限制：256 个字符。示例值：`智能分析模板`
    #[builder(into)]
    pub comment: String,
    /// 智能分类任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub classification_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能标签任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能封面任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cover_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能按帧标签任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub frame_tag_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能拆条任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub split_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能集锦任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub highlight_configure: Option<MPSAIAnalysisConfigureInfo>,
    /// 智能片头片尾任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub opening_and_ending_configure: Option<MPSAIAnalysisConfigureInfo>,
}

/// 智能擦除区域坐标配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate, ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSEraseArea {
    /// 区域左上角 X 坐标。示例值：`0.05`
    pub left_top_x: f64,
    /// 区域左上角 Y 坐标。示例值：`0.1`
    pub left_top_y: f64,
    /// 区域右下角 X 坐标。示例值：`0.75`
    pub right_bottom_x: f64,
    /// 区域右下角 Y 坐标。示例值：`0.9`
    pub right_bottom_y: f64,
    /// 坐标单位：`1` 百分比，`2` 像素值。示例值：`1`
    pub unit: u64,
}

/// 智能擦除指定擦除区域配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate, ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSEraseTimeArea {
    /// 开始时间，单位：毫秒。示例值：`1000`
    pub begin_ms: u64,
    /// 结束时间，单位：毫秒。示例值：`2000`
    pub end_ms: u64,
    /// 时间段内擦除区域列表。
    #[builder(into)]
    pub areas: Vec<MPSEraseArea>,
}

/// 字幕 OCR 提取框选区域配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate, ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSSelectingSubtitleAreasConfig {
    /// 自动选择自定义区域。
    #[builder(into)]
    pub auto_areas: Option<Vec<MPSEraseArea>>,
    /// 示例视频或图片的宽，单位像素值。示例值：`0`
    #[builder(into)]
    pub sample_width: Option<u64>,
    /// 示例视频或图片的高，单位像素值。示例值：`0`
    #[builder(into)]
    pub sample_height: Option<u64>,
}

/// 智能擦除模板隐私保护配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate, ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSSmartErasePrivacyConfig {
    /// 隐私保护擦除方式。枚举值：`blur`、`mosaic`。示例值：`blur`
    #[builder(into)]
    pub privacy_model: String,
    /// 隐私保护目标。枚举值：`face`、`plate`。示例值：`["face"]`
    #[builder(into)]
    pub privacy_targets: Vec<String>,
}

/// 智能擦除模板去字幕配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate, ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSSmartEraseSubtitleConfig {
    /// 字幕擦除方式。`auto` 自动擦除，`custom` 指定区域擦除。示例值：`auto`
    #[builder(into)]
    pub subtitle_erase_method: String,
    /// 字幕擦除模型。`standard` 标准模型，`area` 区域模型。示例值：`standard`
    #[builder(into)]
    pub subtitle_model: String,
    /// 是否开启 OCR 字幕提取，默认取 `OFF`。示例值：`ON`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ocr_switch: Option<String>,
    /// 字幕语言，用于指导 OCR 识别，默认取 `zh_en`。示例值：`zh_en`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_lang: Option<String>,
    /// 字幕文件格式，默认取 `vtt`。示例值：`vtt`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_format: Option<String>,
    /// 是否开启字幕翻译，默认取 `OFF`。示例值：`ON`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub trans_switch: Option<String>,
    /// 字幕翻译目标语言，默认取 `en`。示例值：`en`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub trans_dst_lang: Option<String>,
    /// 自动擦除自定义区域。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_areas: Option<Vec<MPSEraseArea>>,
    /// 指定擦除自定义区域。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_areas: Option<Vec<MPSEraseTimeArea>>,
    /// 字幕压制模板 ID，只有开启 OCR 翻译时可以填写。示例值：`20003`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_embed_id: Option<u64>,
    /// 压制配置，默认开启 1，把字幕压制回原字幕位置。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub use_original_pos: Option<u64>,
    /// 压制配置，默认开启 1，开启后使用原字幕字号。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub use_original_size: Option<u64>,
}

/// 智能擦除模板去水印配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate, ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSSmartEraseWatermarkConfig {
    /// 水印擦除方式。`auto` 自动擦除，`custom` 指定区域擦除。示例值：`auto`
    #[builder(into)]
    pub watermark_erase_method: String,
    /// 水印擦除模型。`basic` 基础版，`advanced` 高级版。示例值：`basic`
    #[builder(into)]
    pub watermark_model: String,
    /// 自动擦除自定义区域。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_areas: Option<Vec<MPSEraseArea>>,
    /// 指定擦除自定义区域。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_areas: Option<Vec<MPSEraseTimeArea>>,
}

/// MPS 智能擦除模板输入。
///
/// 被如下接口引用：CreateMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSSmartEraseTemplate {
    /// 智能擦除模板名称，长度限制：64 个字符。示例值：`智能擦除`
    #[builder(into)]
    pub name: String,
    /// 擦除类型：`subtitle`、`watermark`、`privacy`。示例值：`subtitle`
    #[builder(into)]
    pub erase_type: String,
    /// 智能擦除模板描述信息，长度限制：256 个字符。示例值：`模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 字幕擦除配置，EraseType 取 subtitle 时必填且仅此时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub erase_subtitle_config: Option<MPSSmartEraseSubtitleConfig>,
    /// 水印擦除配置，EraseType 取 watermark 时必填且仅此时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub erase_watermark_config: Option<MPSSmartEraseWatermarkConfig>,
    /// 隐私保护配置，EraseType 取 privacy 时必填且仅此时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub erase_privacy_config: Option<MPSSmartErasePrivacyConfig>,
    /// 示例视频或图片的宽，单位像素值。示例值：`1000`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample_width: Option<u64>,
    /// 示例视频或图片的高，单位像素值。示例值：`800`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample_height: Option<u64>,
}

/// MPS 智能擦除模板更新输入。
///
/// 被如下接口引用：ModifyMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSSmartEraseTemplateForUpdate {
    /// 智能擦除模板唯一标识。示例值：`30188`
    pub definition: u64,
    /// 智能擦除模板名称，长度限制：64 个字符。示例值：`智能擦除`
    #[builder(into)]
    pub name: String,
    /// 擦除类型：`subtitle`、`watermark`、`privacy`。示例值：`subtitle`
    #[builder(into)]
    pub erase_type: String,
    /// 智能擦除模板描述信息，长度限制：256 个字符。示例值：`智能擦除模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 字幕擦除配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub erase_subtitle_config: Option<MPSSmartEraseSubtitleConfig>,
    /// 水印擦除配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub erase_watermark_config: Option<MPSSmartEraseWatermarkConfig>,
    /// 隐私保护配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub erase_privacy_config: Option<MPSSmartErasePrivacyConfig>,
    /// 示例视频或图片的宽，单位像素值。示例值：`1000`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample_width: Option<u64>,
    /// 示例视频或图片的高，单位像素值。示例值：`800`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample_height: Option<u64>,
}

/// MPS 智能字幕模板输入。
///
/// 被如下接口引用：CreateMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSSmartSubtitleTemplate {
    /// 智能字幕模板名称，长度限制：64 个字符。示例值：`智能字幕`
    #[builder(into)]
    pub name: String,
    /// 智能字幕模板描述信息，长度限制：256 个字符。示例值：`智能字幕模板`
    #[builder(into)]
    pub comment: String,
    /// 智能字幕字幕语言类型。`0` 源语言，`1` 翻译语言，`2` 源语言+翻译语言。示例值：`0`
    pub subtitle_type: u64,
    /// 智能字幕视频源语言。示例值：`zh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub video_src_language: Option<String>,
    /// 智能字幕文件格式。示例值：`vtt`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_format: Option<String>,
    /// 字幕翻译开关。`ON` 开启翻译，`OFF` 关闭翻译。示例值：`ON`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub translate_switch: Option<String>,
    /// 字幕翻译目标语言。示例值：`zh-TW`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub translate_dst_language: Option<String>,
    /// 字幕处理类型：`0` ASR 识别字幕，`1` 纯字幕翻译，`2` OCR 识别字幕。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_type: Option<u64>,
    /// 字幕 OCR 提取框选区域配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub selecting_subtitle_areas_config: Option<MPSSelectingSubtitleAreasConfig>,
    /// 压制模板 ID。示例值：`20003`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_embed_id: Option<u64>,
    /// 说话人识别开关，可选值：`0`、`1`。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub speaker_mode: Option<u64>,
    /// 说话人识别输出到字幕文件，可选值：`0`、`1`。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub speaker_label: Option<u64>,
}

/// MPS 智能字幕模板更新输入。
///
/// 被如下接口引用：ModifyMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSSmartSubtitleTemplateForUpdate {
    /// 智能字幕模板唯一标识。示例值：`30188`
    pub definition: u64,
    /// 智能字幕模板名称，长度限制：64 个字符。示例值：`智能字幕`
    #[builder(into)]
    pub name: String,
    /// 智能字幕模板描述信息，长度限制：256 个字符。示例值：`智能字幕模板`
    #[builder(into)]
    pub comment: String,
    /// 智能字幕字幕语言类型。示例值：`0`
    pub subtitle_type: u64,
    /// 智能字幕视频源语言。示例值：`en`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub video_src_language: Option<String>,
    /// 智能字幕文件格式。示例值：`vtt`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_format: Option<String>,
    /// 字幕翻译开关。示例值：`ON`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub translate_switch: Option<String>,
    /// 字幕翻译目标语言。示例值：`zh-TW`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub translate_dst_language: Option<String>,
    /// 字幕处理类型。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_type: Option<u64>,
    /// 字幕 OCR 提取框选区域配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub selecting_subtitle_areas_config: Option<MPSSelectingSubtitleAreasConfig>,
    /// 压制模板 ID。示例值：`20003`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_embed_id: Option<u64>,
    /// 说话人识别开关。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub speaker_mode: Option<u64>,
    /// 说话人识别输出到字幕文件。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub speaker_label: Option<u64>,
}

/// MPS 字幕压制模块背景配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSSubtitleBoardConfig {
    /// 字幕压制模块背景配置开关，0 关闭，1 开启，默认 0。示例值：`0`
    #[builder(into)]
    pub subtitle_board_config_switch: Option<u64>,
    /// 字幕背景底板的 x 轴坐标位置。示例值：`0`
    #[builder(into)]
    pub board_x: Option<i64>,
    /// BoardX 单位，0 像素，1 百分比。示例值：`0`
    #[builder(into)]
    pub board_x_unit: Option<u64>,
    /// 字幕背景底板的 y 轴坐标位置。示例值：`0`
    #[builder(into)]
    pub board_y: Option<i64>,
    /// BoardY 单位，0 像素，1 百分比。示例值：`0`
    #[builder(into)]
    pub board_y_unit: Option<u64>,
    /// 底板的宽度。示例值：`90`
    #[builder(into)]
    pub board_width: Option<u64>,
    /// 底板的宽度单位，0 像素，1 百分比。示例值：`0`
    #[builder(into)]
    pub board_width_unit: Option<u64>,
    /// 底板的高度。示例值：`15`
    #[builder(into)]
    pub board_height: Option<u64>,
    /// 底板的高度单位，0 像素，1 百分比。示例值：`0`
    #[builder(into)]
    pub board_height_unit: Option<u64>,
    /// 底板颜色。格式：0xRRGGBB。示例值：`0x000000`
    #[builder(into)]
    pub board_color: Option<String>,
    /// 字幕背景板透明度，取值范围：[0, 1]。示例值：`0.1`
    #[builder(into)]
    pub board_alpha: Option<f64>,
}

/// MPS 字幕压制模块字幕排列配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSSubtitleLayoutConfig {
    /// 字幕排列配置开关，0 关闭，1 开启，默认 0。示例值：`0`
    #[builder(into)]
    pub subtitle_layout_config_switch: Option<u64>,
    /// 行间距。示例值：`0`
    #[builder(into)]
    pub line_spacing: Option<u64>,
    /// LineSpacing 单位，0 像素，1 百分比。示例值：`0`
    #[builder(into)]
    pub line_spacing_unit: Option<u64>,
    /// 对齐方式，取值：`top`、`bottom`。示例值：`bottom`
    #[builder(into)]
    pub alignment: Option<String>,
}

/// MPS 字幕压制模块文字描边配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSSubtitleOutlineConfig {
    /// 文字描边配置开关，0 关闭，1 开启，默认 0。示例值：`0`
    #[builder(into)]
    pub subtitle_outline_config_switch: Option<u64>,
    /// 描边宽度。示例值：`0.3`
    #[builder(into)]
    pub outline_width: Option<f64>,
    /// 描边宽度单位，0 像素，1 百分比。示例值：`0`
    #[builder(into)]
    pub outline_width_unit: Option<u64>,
    /// 描边颜色。示例值：`0x000000`
    #[builder(into)]
    pub outline_color: Option<String>,
    /// 描边透明度。示例值：`0.4`
    #[builder(into)]
    pub outline_alpha: Option<f64>,
}

/// MPS 字幕压制模块文字阴影配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSSubtitleShadowConfig {
    /// 文字阴影配置开关，0 关闭，1 开启，默认 0。示例值：`0`
    #[builder(into)]
    pub subtitle_shadow_config_switch: Option<u64>,
    /// 阴影宽度。示例值：`0`
    #[builder(into)]
    pub shadow_width: Option<f64>,
    /// 阴影宽度单位，0 像素，1 百分比。示例值：`0`
    #[builder(into)]
    pub shadow_width_unit: Option<u64>,
    /// 阴影颜色。示例值：`0x000000`
    #[builder(into)]
    pub shadow_color: Option<String>,
    /// 阴影透明度。示例值：`0.4`
    #[builder(into)]
    pub shadow_alpha: Option<f64>,
}

/// MPS 字幕压制模块配置。
///
/// 被如下接口引用：CreateMPSTemplate, ModifyMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSSubtitleEmbedConfig {
    /// 字体类型。示例值：`kai.ttf`
    #[builder(into)]
    pub font_type: Option<String>,
    /// 自定义字体文件 URL 地址。
    #[builder(into)]
    pub font_path: Option<String>,
    /// 字体大小。示例值：`50`
    #[builder(into)]
    pub font_size: Option<u64>,
    /// FontSize 单位，0 像素，1 百分比。示例值：`0`
    #[builder(into)]
    pub font_size_unit: Option<u64>,
    /// 字体颜色。示例值：`0xFFFFFF`
    #[builder(into)]
    pub font_color: Option<String>,
    /// 文字透明度。示例值：`0.3`
    #[builder(into)]
    pub font_alpha: Option<f64>,
    /// 字幕 x 轴坐标位置。示例值：`0`
    #[builder(into)]
    pub pos_x: Option<i64>,
    /// PosX 单位，0 像素，1 百分比。示例值：`0`
    #[builder(into)]
    pub pos_x_unit: Option<u64>,
    /// 字幕 y 轴坐标位置。示例值：`4`
    #[builder(into)]
    pub pos_y: Option<i64>,
    /// PosY 单位，0 像素，1 百分比。示例值：`0`
    #[builder(into)]
    pub pos_y_unit: Option<u64>,
    /// 背景配置。
    #[builder(into)]
    pub subtitle_board_config: Option<MPSSubtitleBoardConfig>,
    /// 排列配置。
    #[builder(into)]
    pub subtitle_layout_config: Option<MPSSubtitleLayoutConfig>,
    /// 文字描边配置。
    #[builder(into)]
    pub subtitle_outline_config: Option<MPSSubtitleOutlineConfig>,
    /// 文字阴影配置。
    #[builder(into)]
    pub subtitle_shadow_config: Option<MPSSubtitleShadowConfig>,
    /// 源视频尺寸的宽，单位像素值。示例值：`1920`
    #[builder(into)]
    pub sample_width: Option<u64>,
    /// 源视频尺寸的高，单位像素值。示例值：`1080`
    #[builder(into)]
    pub sample_height: Option<u64>,
}

/// MPS 压制字幕模板。
///
/// 被如下接口引用：CreateMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSEmbedSubtitleTemplate {
    /// 字幕压制模板名称，长度限制：64 个字符。示例值：`字幕压制模板`
    #[builder(into)]
    pub name: Option<String>,
    /// 字幕压制模板描述信息，长度限制：256 个字符。示例值：`字幕压制模板`
    #[builder(into)]
    pub comment: Option<String>,
    /// 字幕压制相关配置。
    #[builder(into)]
    pub subtitle_embed_config: Option<MPSSubtitleEmbedConfig>,
}

/// MPS 压制字幕模板更新。
///
/// 被如下接口引用：ModifyMPSTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSEmbedSubtitleTemplateForUpdate {
    /// 字幕压制模板唯一标识。示例值：`20003`
    pub definition: u64,
    /// 字幕压制名称，长度限制：64 个字符。示例值：`字幕压制模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 字幕压制模板描述信息，长度限制：256 个字符。示例值：`字幕压制模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 字幕压制相关配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_embed_config: Option<MPSSubtitleEmbedConfig>,
}

/// MPS 任务模板详情。
///
/// 被如下接口引用：DescribeMPSTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSTemplate {
    /// MPS 模板的类型。取值：`Transcode`（转码模板）。示例值：`Transcode`
    pub task_type: Option<String>,
    /// MPS 任务模板详情内容。
    #[serde(rename = "MPSTemplateInfo")]
    pub mps_template_info: Option<String>,
}

/// AI 视频智能分析输入参数类型。
///
/// 被如下接口引用：ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSAiAnalysisTaskInput {
    /// 视频内容分析模板 ID。示例值：`21`
    pub definition: u64,
    /// 扩展参数，其值为序列化的 json 字符串。示例值：`{"vremake": "test"}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extended_parameter: Option<String>,
}

/// 自定义智能字幕参数。
///
/// 被如下接口引用：ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSRawSmartSubtitleParameter {
    /// 智能字幕字幕语言类型。示例值：`0`
    pub subtitle_type: u64,
    /// 智能字幕视频源语言。示例值：`zh`
    #[builder(into)]
    pub video_src_language: String,
    /// 智能字幕文件格式。示例值：`vtt`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_format: Option<String>,
    /// 字幕翻译开关。示例值：`OFF`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub translate_switch: Option<String>,
    /// 字幕翻译目标语言。示例值：`en`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub translate_dst_language: Option<String>,
    /// 自定义参数。示例值：`"{}"`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
    /// 字幕处理类型。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_type: Option<u64>,
    /// 字幕 OCR 提取框选区域配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub selecting_subtitle_areas_config: Option<MPSSelectingSubtitleAreasConfig>,
    /// 压制模板 ID。示例值：`20003`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_embed_id: Option<u64>,
    /// 说话人识别模式。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub speaker_mode: Option<u64>,
    /// 说话人识别输出到字幕文件。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub speaker_label: Option<u64>,
}

/// 智能字幕输入结构体。
///
/// 被如下接口引用：ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSSmartSubtitlesTaskInput {
    /// 智能字幕模板 ID。示例值：`10`
    #[builder(into)]
    pub definition: Option<u64>,
    /// 智能字幕自定义参数，当 Definition 填 0 时有效。
    #[builder(into)]
    pub raw_parameter: Option<MPSRawSmartSubtitleParameter>,
}

/// 智能擦除自定义参数。
///
/// 被如下接口引用：ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MPSRawSmartEraseParameter {
    /// 擦除类型：`subtitle`、`watermark`、`privacy`。示例值：`subtitle`
    #[builder(into)]
    pub erase_type: String,
    /// 字幕擦除配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub erase_subtitle_config: Option<MPSSmartEraseSubtitleConfig>,
    /// 水印擦除配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub erase_watermark_config: Option<MPSSmartEraseWatermarkConfig>,
    /// 隐私保护配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub erase_privacy_config: Option<MPSSmartErasePrivacyConfig>,
    /// 擦除字幕压制模板 ID。示例值：`1001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_embed_id: Option<u64>,
    /// 压制配置，默认开启 1。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub use_original_pos: Option<u64>,
    /// 压制配置，默认开启 1。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub use_original_size: Option<u64>,
}

/// 智能擦除模板去字幕更新配置。
///
/// 被如下接口引用：ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSUpdateSmartEraseSubtitleConfig {
    /// 字幕擦除方式。示例值：`auto`
    #[builder(into)]
    pub subtitle_erase_method: Option<String>,
    /// 字幕擦除模型。示例值：`standard`
    #[builder(into)]
    pub subtitle_model: Option<String>,
    /// 是否开启 OCR 字幕提取。示例值：`ON`
    #[builder(into)]
    pub ocr_switch: Option<String>,
    /// 字幕语言。示例值：`zh_en`
    #[builder(into)]
    pub subtitle_lang: Option<String>,
    /// 字幕文件格式。示例值：`vtt`
    #[builder(into)]
    pub subtitle_format: Option<String>,
    /// 是否开启字幕翻译。示例值：`ON`
    #[builder(into)]
    pub trans_switch: Option<String>,
    /// 字幕翻译目标语言。示例值：`en`
    #[builder(into)]
    pub trans_dst_lang: Option<String>,
    /// 自动擦除自定义区域。
    #[builder(into)]
    pub auto_areas: Option<Vec<MPSEraseArea>>,
    /// 指定擦除自定义区域。
    #[builder(into)]
    pub custom_areas: Option<Vec<MPSEraseTimeArea>>,
}

/// 智能擦除模板去水印更新配置。
///
/// 被如下接口引用：ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSUpdateSmartEraseWatermarkConfig {
    /// 水印擦除方式。示例值：`auto`
    #[builder(into)]
    pub watermark_erase_method: Option<String>,
    /// 水印擦除模型。示例值：`advanced`
    #[builder(into)]
    pub watermark_model: Option<String>,
    /// 自动擦除自定义区域。
    #[builder(into)]
    pub auto_areas: Option<Vec<MPSEraseArea>>,
    /// 指定擦除自定义区域。
    #[builder(into)]
    pub custom_areas: Option<Vec<MPSEraseTimeArea>>,
}

/// 智能擦除覆盖参数。
///
/// 被如下接口引用：ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSOverrideEraseParameter {
    /// 擦除类型：`subtitle`、`watermark`、`privacy`。示例值：`subtitle`
    #[builder(into)]
    pub erase_type: Option<String>,
    /// 字幕擦除配置。
    #[builder(into)]
    pub erase_subtitle_config: Option<MPSUpdateSmartEraseSubtitleConfig>,
    /// 水印擦除配置。
    #[builder(into)]
    pub erase_watermark_config: Option<MPSUpdateSmartEraseWatermarkConfig>,
    /// 隐私保护配置。
    #[builder(into)]
    pub erase_privacy_config: Option<MPSSmartErasePrivacyConfig>,
    /// 擦除压制字幕模板 ID。示例值：`10001`
    #[builder(into)]
    pub subtitle_embed_id: Option<u64>,
}

/// 智能擦除任务。
///
/// 被如下接口引用：ProcessMediaByMPS。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSSmartEraseTaskInput {
    /// 智能擦除模板 ID。示例值：`101`
    #[builder(into)]
    pub definition: Option<u64>,
    /// 智能擦除自定义参数，当 Definition 填 0 时有效。
    #[builder(into)]
    pub raw_parameter: Option<MPSRawSmartEraseParameter>,
    /// 智能擦除自定义参数，当 Definition 不填 0 时有效。
    #[builder(into)]
    pub override_parameter: Option<MPSOverrideEraseParameter>,
}

/// `ProcessImageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/71437>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ProcessImageRequest {
    /// 媒体文件 ID。本接口要求媒体文件必须是图片格式。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: String,
    /// 操作类型。现在仅支持填 `ContentReview`，表示内容智能识别。示例值：`ContentReview`
    #[builder(into)]
    pub operation: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 图片内容智能识别参数，当 Operation 为 ContentReview 时该字段有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content_review_input: Option<ImageContentReviewInput>,
}

/// `ProcessImageResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/71437>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageResponse {
    /// 图片内容智能识别任务结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub content_review_result_set: Vec<ContentReviewResult>,
}

/// `AttachMediaSubtitlesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/54235>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AttachMediaSubtitlesRequest {
    /// 媒体文件唯一标识。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: String,
    /// 操作。取值如下：`Attach`（关联字幕）、`Detach`（解除关联字幕）。示例值：`Attach`
    #[builder(into)]
    pub operation: String,
    /// 转自适应码流模板号。示例值：`10`
    pub adaptive_dynamic_streaming_definition: u64,
    /// 字幕的唯一标识。示例值：`["z8gn*lH"]`
    #[serde(rename = "SubtitleIds")]
    #[builder(into)]
    pub subtitle_ids: Vec<String>,
    /// 默认字幕的唯一标识。不填则不设置默认字幕。示例值：`z8gn*lH`
    #[serde(rename = "DefaultSubtitleId", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub default_subtitle_id: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `CreateSubAppIdRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43744>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSubAppIdRequest {
    /// 应用名称，长度限制：40 个字符。示例值：`MyAppName`
    #[builder(into)]
    pub name: String,
    /// 应用简介，长度限制：300 个字符。示例值：`description of my app`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 应用类型，取值有：`AllInOne`、`Professional`。默认值为 `AllInOne`。示例值：`AllInOne`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 此应用的模式，可选值为：`fileid`、`fileid+path`。示例值：`fileid`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mode: Option<String>,
    /// Mode 是仅 fileid 时，用于设置默认存储地域。Mode 是 fileid+path 时，用于指定存储地域，必填。示例值：`ap-guangzhou`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_region: Option<String>,
    /// 此应用需要绑定的 tag。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<ResourceTag>>,
}

/// `CreateSubAppIdResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43744>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSubAppIdResponse {
    /// 新创建的应用 ID。示例值：`1490012345`
    pub sub_app_id: Option<u64>,
}

/// `DescribeDrmDataKeyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/54177>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDrmDataKeyRequest {
    /// 加密后的数据密钥列表，最大支持 10 个。示例值：`["CiCdpxxx"]`
    #[builder(into)]
    pub edk_list: Vec<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeDrmDataKeyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/54177>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDrmDataKeyResponse {
    /// 密钥列表，包含加密的数据密钥。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub key_list: Vec<SimpleAesEdkPair>,
}

/// `ExecuteFunctionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/35479>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ExecuteFunctionRequest {
    /// 调用后端接口名称。示例值：`ExampleFunc`
    #[builder(into)]
    pub function_name: String,
    /// 接口参数，具体参数格式调用时与后端协调。示例值：`NmJiNTZhMDkyNzg3NDBiYzgwYzVkYzZkYWI3ODNlZmY=`
    #[builder(into)]
    pub function_arg: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 来源上下文，用于透传用户请求信息。示例值：`202410011900***tmsd`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于去重的识别码。示例值：`6bb56a09278740bc80c5dc6dab783eff`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 保留字段，特殊用途时使用。示例值：`ExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `ExecuteFunctionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/35479>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExecuteFunctionResponse {
    /// 处理结果打包后的字符串，具体与后台一同协调。示例值：`taskId`
    pub result: Option<String>,
}

/// `LiveRealTimeClipRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/32587>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct LiveRealTimeClipRequest {
    /// 推流直播码。示例值：`record-stream`
    #[serde(rename = "StreamId")]
    #[builder(into)]
    pub stream_id: String,
    /// 流剪辑的开始时间，格式参照 ISO 日期格式说明。示例值：`2018-09-20T10:00:00Z`
    #[builder(into)]
    pub start_time: String,
    /// 流剪辑的结束时间，格式参照 ISO 日期格式说明。示例值：`2018-09-20T11:00:00Z`
    #[builder(into)]
    pub end_time: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 是否固化。0 不固化，1 固化。默认不固化。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_persistence: Option<u64>,
    /// 剪辑固化后的视频存储过期时间。仅 IsPersistence 为 1 时有效。示例值：`2023-08-01T10:00:00Z`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 剪辑固化后的视频点播任务流处理。仅 IsPersistence 为 1 时有效。示例值：`LongVideoPreset`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub procedure: Option<String>,
    /// 分类 ID。默认值：0。仅 IsPersistence 为 1 时有效。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 来源上下文。仅 IsPersistence 为 1 时有效。示例值：`custom information for NewFileUpload`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_context: Option<String>,
    /// 会话上下文。仅 IsPersistence 为 1 时有效。示例值：`custom information for ProcedureStateChanged`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 是否需要返回剪辑后的视频元信息。0 不需要，1 需要。默认不需要。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub meta_data_required: Option<u64>,
    /// 云点播中添加的用于时移播放的域名。如果本接口的首次调用时间在 2021-01-01T00:00:00Z 之后，则此字段为必选字段。示例值：`myexample2.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host: Option<String>,
    /// 剪辑的直播流信息：默认剪辑直播原始流。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stream_info: Option<LiveRealTimeClipStreamInfo>,
    /// 系统保留字段。示例值：`custom information for ExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `LiveRealTimeClipResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/32587>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LiveRealTimeClipResponse {
    /// 剪辑后的视频播放 URL。示例值：`http://video.com/playlist.m3u8`
    pub url: Option<String>,
    /// 剪辑固化后的视频的媒体文件的唯一标识。示例值：`24820810452260000`
    pub file_id: Option<String>,
    /// 剪辑固化后的视频任务流 ID。示例值：`125**04-procedurev2-870b****btt2`
    pub vod_task_id: Option<String>,
    /// 剪辑后的视频元信息。注意：此字段可能返回 null，表示取不到有效值。
    pub meta_data: Option<MediaMetaData>,
    /// 剪辑后的视频片段信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<LiveRealTimeClipMediaSegmentInfo>,
}

/// `ModifySubAppIdInfoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/36303>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySubAppIdInfoRequest {
    /// 点播应用 ID。示例值：`1400000001`
    pub sub_app_id: u64,
    /// 应用名称，长度限制：40 个字符。示例值：`更新应用名`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 应用简介，长度限制：300 个字符。示例值：`更新应用简介`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}

/// `ModifySubAppIdStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/36302>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySubAppIdStatusRequest {
    /// 点播应用 ID。示例值：`1400000001`
    pub sub_app_id: u64,
    /// 应用状态，取值范围：`On`、`Off`、`Destroyed`。示例值：`Off`
    #[builder(into)]
    pub status: String,
}

/// `SimpleHlsClipRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33428>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SimpleHlsClipRequest {
    /// 需要裁剪的腾讯云点播 HLS 视频 URL。示例值：`http://example.com/xxxxx/aaaaaa/hhh.m3u8`
    #[builder(into)]
    pub url: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 裁剪的开始偏移时间，单位秒。默认 0。负数表示距离视频结束多少秒开始裁剪。示例值：`2.1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 裁剪的结束偏移时间，单位秒。默认 0。负数表示距离视频结束多少秒结束裁剪。示例值：`10.5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time_offset: Option<f64>,
    /// 是否固化。0 不固化，1 固化。默认不固化。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_persistence: Option<u64>,
    /// 剪辑固化后的视频存储过期时间。仅 IsPersistence 为 1 时有效。示例值：`2020-09-09T23:59:59+08:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 剪辑固化后的视频点播任务流处理。仅 IsPersistence 为 1 时有效。示例值：`LongVideoPreset`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub procedure: Option<String>,
    /// 分类 ID。默认值：0。仅 IsPersistence 为 1 时有效。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 来源上下文。仅 IsPersistence 为 1 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_context: Option<String>,
    /// 会话上下文。仅 IsPersistence 为 1 时有效。示例值：`sessioncontext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 输出视频类型，取值有：`hls`。默认取值 `hls`。示例值：`hls`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub output_media_type: Option<String>,
    /// 保留字段，特殊用途时使用。示例值：`extinfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `SimpleHlsClipResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33428>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SimpleHlsClipResponse {
    /// 裁剪后的视频地址。示例值：`http://example.com/xxxxx/aaaaaa/10_50.m3u8`
    pub url: Option<String>,
    /// 裁剪后的视频元信息。目前 Size、Rotate、VideoDuration、AudioDuration 几个字段暂时缺省。
    pub meta_data: Option<MediaMetaData>,
    /// 剪辑固化后的视频的媒体文件的唯一标识。示例值：`5285485487985271487`
    pub file_id: Option<String>,
    /// 剪辑固化后的视频任务流 ID。示例值：`123-taskid-51rqr`
    pub task_id: Option<String>,
}

/// `DescribeSubAppIdsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/36304>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSubAppIdsRequest {
    /// 应用名称。示例值：`MyAppName`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 标签信息，查询指定标签的应用列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<ResourceTag>>,
    /// 分页拉取的起始偏移量。默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页拉取的最大返回结果数。默认值：200；最大值：200。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeSubAppIdsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/36304>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSubAppIdsResponse {
    /// 应用信息集合。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sub_app_id_info_set: Vec<SubAppIdInfo>,
    /// 应用总数量。示例值：`2`
    pub total_count: u64,
}

/// `FastEditMediaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/110079>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct FastEditMediaRequest {
    /// 输入的媒体文件信息。最多支持传入 100 个媒体。
    #[builder(into)]
    pub file_infos: Vec<FastEditMediaFileInfo>,
    /// ClipMode 用来表示剪辑时间点落在一个 TS 分片中间时，是否包含这个分片。示例值：`StartInclusiveEndInclusive`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub clip_mode: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `FastEditMediaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/110079>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FastEditMediaResponse {
    /// 快速编辑后的视频的媒体文件的唯一标识。示例值：`152854854879852xxxxx`
    pub file_id: Option<String>,
    /// 快速编辑后的媒体播放地址。示例值：`https://example.com/xxx/xxx.m3u8`
    pub url: Option<String>,
}

/// `ExtractTraceWatermarkRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/80525>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ExtractTraceWatermarkRequest {
    /// 需要提取水印的媒体 URL。示例值：`http://example.com/rplay/v1/xxxx/playlist.m3u8`
    #[builder(into)]
    pub url: String,
    /// 媒体文件 ID。Url 对应的原始媒体文件 ID。注意：此字段必填。示例值：`5285485487985271487`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_id: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 标识来源上下文。示例值：`202410011900***tmsd`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于任务去重的识别码。示例值：`6bb56a09278740bc80c5dc6dab783eff`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 任务的优先级，取值范围是 -10 到 10，不填代表 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`{"mode": "private"}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `ExtractTraceWatermarkResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/80525>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractTraceWatermarkResponse {
    /// 任务 ID。示例值：`125xxx65-procedurev2-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
}

/// `ExtractCopyRightWatermarkRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94086>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ExtractCopyRightWatermarkRequest {
    /// 需要提取水印的媒体 URL。示例值：`http://example.com/rplay/v1/xxxx/playlist.m3u8`
    #[builder(into)]
    pub url: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 标识来源上下文。示例值：`202410011900***tmsd`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于任务去重的识别码。示例值：`6bb56a09278740bc80c5dc6dab783eff`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 任务的优先级，取值范围是 -10 到 10，不填代表 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`{"mode": "private"}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `ExtractCopyRightWatermarkResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94086>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractCopyRightWatermarkResponse {
    /// 任务 ID。示例值：`125xxx65-ExtractCopyRightWatermark-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
}

/// `CreateMPSTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/122580>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateMPSTemplateRequest {
    /// 点播应用 ID。示例值：`1500000001`
    pub sub_app_id: u64,
    /// 需要创建的 MPS 模板的类型。取值：`AIAnalysis`、`SmartSubtitle`、`SmartErase`、`EmbedSubtitle`。示例值：`SmartSubtitle`
    #[builder(into)]
    pub template_type: String,
    /// MPS 创建模板参数，JSON 形式透传至媒体处理服务。示例值：`{ "Name": "smartsubtitle" }`
    #[serde(
        rename = "MPSCreateTemplateParams",
        skip_serializing_if = "Option::is_none"
    )]
    #[builder(into)]
    pub mps_create_template_params: Option<String>,
    /// 智能分析模板参数，MPSCreateTemplateParams 为空时有效。
    #[serde(rename = "AIAnalysisTemplate", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ai_analysis_template: Option<MPSAIAnalysisTemplate>,
    /// 智能字幕模板参数，MPSCreateTemplateParams 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub smart_subtitle_template: Option<MPSSmartSubtitleTemplate>,
    /// 智能擦除模板参数，MPSCreateTemplateParams 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub smart_erase_template: Option<MPSSmartEraseTemplate>,
    /// 字幕压制模板参数，MPSCreateTemplateParams 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub embed_subtitle_template: Option<MPSEmbedSubtitleTemplate>,
}

/// `CreateMPSTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/122580>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateMPSTemplateResponse {
    /// MPS 任务模板唯一标识。示例值：`30`
    pub definition: Option<u64>,
}

/// `DeleteMPSTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/122579>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteMPSTemplateRequest {
    /// 点播应用 ID。示例值：`1500000001`
    pub sub_app_id: u64,
    /// 需要删除的 MPS 模板的类型。示例值：`SmartSubtitle`
    #[builder(into)]
    pub template_type: String,
    /// MPS 任务模板唯一标识。示例值：`24214`
    pub definition: u64,
}

/// `DescribeMPSTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/122578>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMPSTemplatesRequest {
    /// 点播应用 ID。示例值：`1500000001`
    pub sub_app_id: u64,
    /// MPS 模板类型。示例值：`SmartSubtitle`
    #[builder(into)]
    pub template_type: String,
    /// MPS 查询模板参数，JSON 形式透传至媒体处理服务。示例值：`{"Limit": 10}`
    #[serde(
        rename = "MPSDescribeTemplateParams",
        skip_serializing_if = "Option::is_none"
    )]
    #[builder(into)]
    pub mps_describe_template_params: Option<String>,
}

/// `DescribeMPSTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/122578>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMPSTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// MPS 任务模板详情列表。
    #[serde(
        rename = "MPSTemplateSet",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub mps_template_set: Vec<MPSTemplate>,
}

/// `ModifyMPSTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/122577>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMPSTemplateRequest {
    /// 点播应用 ID。示例值：`1500000001`
    pub sub_app_id: u64,
    /// 需要修改的 MPS 模板的类型。示例值：`SmartSubtitle`
    #[builder(into)]
    pub template_type: String,
    /// MPS 修改模板参数，JSON 形式透传至媒体处理服务。
    #[serde(
        rename = "MPSModifyTemplateParams",
        skip_serializing_if = "Option::is_none"
    )]
    #[builder(into)]
    pub mps_modify_template_params: Option<String>,
    /// 智能分析模板参数，MPSModifyTemplateParams 为空时有效。
    #[serde(rename = "AIAnalysisTemplate", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ai_analysis_template: Option<MPSAIAnalysisTemplateForUpdate>,
    /// 智能字幕模板参数，MPSModifyTemplateParams 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub smart_subtitle_template: Option<MPSSmartSubtitleTemplateForUpdate>,
    /// 智能擦除模板参数，MPSModifyTemplateParams 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub smart_erase_template: Option<MPSSmartEraseTemplateForUpdate>,
    /// 字幕压制模板参数，MPSModifyTemplateParams 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub embed_subtitle_template: Option<MPSEmbedSubtitleTemplateForUpdate>,
}

/// `ProcessMediaByMPSRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/121993>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ProcessMediaByMPSRequest {
    /// 媒体文件 ID。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: String,
    /// 点播应用 ID。示例值：`1500000001`
    pub sub_app_id: u64,
    /// 可选参数，该参数用于透传至媒体处理服务（MPS）。示例值：`{"AiAnalysisTask":{"Definition":25,"ExtendedParameter":""}}`
    #[serde(
        rename = "MPSProcessMediaParams",
        skip_serializing_if = "Option::is_none"
    )]
    #[builder(into)]
    pub mps_process_media_params: Option<String>,
    /// 视频内容分析类型任务参数，MPSProcessMediaParams 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ai_analysis_task: Option<MPSAiAnalysisTaskInput>,
    /// 智能字幕类型任务参数，MPSProcessMediaParams 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub smart_subtitles_task: Option<MPSSmartSubtitlesTaskInput>,
    /// 智能擦除类型任务参数，MPSProcessMediaParams 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub smart_erase_task: Option<MPSSmartEraseTaskInput>,
    /// 保留字段，特殊用途时使用。示例值：`ExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `ProcessMediaByMPSResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/121993>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessMediaByMPSResponse {
    /// 任务 ID。示例值：`125xxx65-procedurev2-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
}
