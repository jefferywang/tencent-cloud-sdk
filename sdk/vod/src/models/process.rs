//! 媒体处理相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 视频处理任务中的水印参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WatermarkInput {
    /// 水印模板 ID。示例值：`10001`
    pub definition: Option<u64>,
    /// 文字内容，长度不超过100个字符。仅当水印类型为文字水印时填写。文字水印不支持截图打水印。示例值：`腾讯云点播`
    #[builder(into)]
    pub text_content: Option<String>,
    /// SVG 内容。长度不超过 2000000 个字符。仅当水印类型为 SVG 水印时填写。SVG 水印不支持截图打水印。
    #[builder(into)]
    pub svg_content: Option<String>,
    /// 水印的起始时间偏移，单位：秒。不填或填0，表示水印从画面出现时开始显现。示例值：`3.0`
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 水印的结束时间偏移，单位：秒。不填或填0，表示水印持续到画面结束。示例值：`3.0`
    #[builder(into)]
    pub end_time_offset: Option<f64>,
}

/// 溯源水印参数
///
/// 被如下接口引用：CreateProcedureTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TraceWatermarkInput {
    /// 溯源水印任务开关，此字段必填，可选值：`ON`（开启溯源水印）、`OFF`（关闭溯源水印）。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 版权水印参数
///
/// 被如下接口引用：CreateProcedureTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CopyRightWatermarkInput {
    /// 版权信息，最大长度为 200 个字符。示例值：`copyRightxxx`
    #[builder(into)]
    pub text: Option<String>,
}

/// 媒体处理任务中的数字水印参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BlindWatermarkInput {
    /// 数字水印模板ID。示例值：`10`
    pub definition: Option<u64>,
}

/// 视频处理任务中的马赛克参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MosaicInput {
    /// 原点位置，目前仅支持：`TopLeft`。默认值：`TopLeft`。示例值：`TopLeft`
    #[builder(into)]
    pub coordinate_origin: Option<String>,
    /// 马赛克原点距离视频图像坐标原点的水平位置。支持 %、px 两种格式。默认值：`0px`。示例值：`10%`
    #[builder(into)]
    pub x_pos: Option<String>,
    /// 马赛克原点距离视频图像坐标原点的垂直位置。支持 %、px 两种格式。默认值：`0px`。示例值：`10%`
    #[builder(into)]
    pub y_pos: Option<String>,
    /// 马赛克的宽度。支持 %、px 两种格式。默认值：`10%`。示例值：`10%`
    #[builder(into)]
    pub width: Option<String>,
    /// 马赛克的高度。支持 %、px 两种格式。默认值：`10%`。示例值：`10%`
    #[builder(into)]
    pub height: Option<String>,
    /// 马赛克的起始时间偏移，单位：秒。示例值：`3`
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 马赛克的结束时间偏移，单位：秒。示例值：`3`
    #[builder(into)]
    pub end_time_offset: Option<f64>,
}

/// 片尾任务输入类型。
///
/// 被如下接口引用：CreateComplexAdaptiveDynamicStreamingTask, CreateProcedureTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HeadTailTaskInput {
    /// 片头片尾模板号。示例值：`10000`
    pub definition: Option<u64>,
}

/// 字幕压制输入信息
///
/// 被如下接口引用：CreateProcedureTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubtitleInfoInput {
    /// 字幕 ID。示例值：`Ylv6oX`
    #[builder(into)]
    pub id: Option<String>,
    /// 指定要压制到视频中的字幕轨道下标。取值从0开始。仅当 Id 取值为 SUBTITLE_ID_PLACE_HOLDER 时，该参数有效。示例值：`2`
    #[builder(into)]
    pub stream_index: Option<u64>,
    /// 字体类型。默认值：`hei.ttf` 黑体。示例值：`hei.ttf`
    #[builder(into)]
    pub font_type: Option<String>,
    /// 字体大小，不指定则以字幕文件中为准。支持像素和百分比格式。示例值：`70px`
    #[builder(into)]
    pub font_size: Option<String>,
    /// 字体颜色，格式：0xRRGGBB。默认值：`0xFFFFFF`（白色）。示例值：`0xffffff`
    #[builder(into)]
    pub font_color: Option<String>,
    /// 文字透明度。取值范围：(0, 1]。默认值：`1`。示例值：`0.6`
    #[builder(into)]
    pub font_alpha: Option<f64>,
    /// 字幕y轴坐标位置。默认值：源视频高度 4%。示例值：`4%`
    #[builder(into)]
    pub y_pos: Option<String>,
    /// 字幕背景底板的y轴坐标位置。不传表示不开启字幕背景底板。示例值：`1%`
    #[builder(into)]
    pub board_y: Option<String>,
    /// 底板的宽度。示例值：`600px`
    #[builder(into)]
    pub board_width: Option<String>,
    /// 底板的高度。示例值：`600px`
    #[builder(into)]
    pub board_height: Option<String>,
    /// 底板颜色。格式：0xRRGGBB。默认值：`0x000000`（黑色）。示例值：`0xf00000`
    #[builder(into)]
    pub board_color: Option<String>,
    /// 字幕背景板透明度，取值范围：[0, 1]。默认值：`0.8`。示例值：`0.9`
    #[builder(into)]
    pub board_alpha: Option<f64>,
    /// 对齐方式。枚举值：`top`、`bottom`。默认值：`bottom`。示例值：`bottom`
    #[builder(into)]
    pub alignment: Option<String>,
    /// 描边宽度。示例值：`2px`
    #[builder(into)]
    pub outline_width: Option<String>,
    /// 描边颜色。格式：0xRRGGBB。默认值：`0x000000`（黑色）。示例值：`0xff0000`
    #[builder(into)]
    pub outline_color: Option<String>,
    /// 描边透明度。(0，1]。默认值：`1`。示例值：`0.8`
    #[builder(into)]
    pub outline_alpha: Option<f64>,
    /// 阴影宽度。不填默认无阴影。示例值：`1px`
    #[builder(into)]
    pub shadow_width: Option<String>,
    /// 阴影颜色。格式：0xRRGGBB。默认值：`0x000000`（黑色）。示例值：`0x00ff00`
    #[builder(into)]
    pub shadow_color: Option<String>,
    /// 阴影透明度。(0，1]。默认值：`1`。示例值：`0.8`
    #[builder(into)]
    pub shadow_alpha: Option<f64>,
    /// 行间距。默认值：`0`。示例值：`10px`
    #[builder(into)]
    pub line_spacing: Option<String>,
}

/// 视频流配置参数
///
/// 被如下接口引用：CreateProcedureTemplate, ModifyTranscodeTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoTemplateInfoForUpdate {
    /// 视频流的编码格式，可选值：`libx264`、`libx265`、`av1`、`H.266`。示例值：`libx264`
    #[builder(into)]
    pub codec: Option<String>,
    /// 视频帧率，取值范围：[0, 100]，单位：Hz。当取值为 0，表示帧率和原始视频保持一致。示例值：`25`
    #[builder(into)]
    pub fps: Option<u64>,
    /// 视频流的码率，取值范围：0 和 [128, 100000]，单位：kbps。当取值为 0，表示由云点播自动设置码率。示例值：`500`
    #[builder(into)]
    pub bitrate: Option<u64>,
    /// 分辨率自适应，可选值：`open`、`close`。示例值：`open`
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 视频流宽度（或长边）的最大值，取值范围：0 和 [128, 8192]，单位：px。示例值：`0`
    #[builder(into)]
    pub width: Option<u64>,
    /// 视频流高度（或短边）的最大值，取值范围：0 和 [128, 8192]，单位：px。示例值：`0`
    #[builder(into)]
    pub height: Option<u64>,
    /// 填充方式，可选值：`stretch`、`black`、`white`、`gauss`。示例值：`stretch`
    #[builder(into)]
    pub fill_type: Option<String>,
    /// 视频恒定码率控制因子，取值范围为[1, 51]，填 0 表示禁用该参数。示例值：`23`
    #[builder(into)]
    pub vcrf: Option<u64>,
    /// 关键帧 I 帧之间的间隔，取值范围：0 和 [1, 100000]，单位：帧数。示例值：`25`
    #[builder(into)]
    pub gop: Option<u64>,
    /// 当原始视频为 HDR 时，转码输出是否依然保持 HDR。取值范围：`ON`、`OFF`。示例值：`ON`
    #[serde(rename = "PreserveHDRSwitch")]
    #[builder(into)]
    pub preserve_hdr_switch: Option<String>,
    /// 编码标签，仅当视频流的编码格式为 H.265 编码时有效，可选值：`hvc1`、`hev1`。默认值：`hvc1`。示例值：`hev1`
    #[builder(into)]
    pub codec_tag: Option<String>,
    /// Gop数值单位。枚举值：`frame`、`second`。默认值：`frame`。示例值：`frame`
    #[builder(into)]
    pub gop_unit: Option<String>,
    /// 码率控制模式。枚举值：`VBR`、`ABR`、`CBR`、`VCRF`。默认值：`VBR`。示例值：`VBR`
    #[builder(into)]
    pub mode: Option<String>,
    /// 最大连续B帧数，默认为自动， -1 表示修改为自动值。取值范围：[-1, 16]。示例值：`0`
    #[builder(into)]
    pub bframes: Option<i64>,
    /// 分片平均时长。0或不填表示自动。取值范围：[0, 10]，单位：秒。示例值：`5`
    #[builder(into)]
    pub hls_time: Option<u64>,
    /// 视频编码标准中对允许使用哪些编码工具或特性的一组预定义组合。枚举值：`baseline`、`main`、`high`、`default`。默认值：`default`。示例值：`baseline`
    #[builder(into)]
    pub video_profile: Option<String>,
}

/// 音频流配置参数
///
/// 被如下接口引用：CreateProcedureTemplate, ModifyTranscodeTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioTemplateInfoForUpdate {
    /// 音频流的编码格式。示例值：`libmp3lame`
    #[builder(into)]
    pub codec: Option<String>,
    /// 音频流的码率，取值范围：0 和 [26, 256]，单位：kbps。当取值为 0，表示由云点播自动设置码率。示例值：`0`
    #[builder(into)]
    pub bitrate: Option<u64>,
    /// 音频流的采样率，可选值：16000、32000、44100、48000，单位：Hz。示例值：`16000`
    #[builder(into)]
    pub sample_rate: Option<u64>,
    /// 音频通道，可选值：1、2、6、0。示例值：`1`
    #[builder(into)]
    pub audio_channel: Option<u64>,
    /// 指定输出要保留的音频轨道。默认是全部保留源的。仅当在参数 OverrideParameter 中指定时生效。示例值：`[0]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stream_selects: Option<Vec<i64>>,
}

/// 极速高清参数配置。
///
/// 被如下接口引用：CreateProcedureTemplate, ModifyTranscodeTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TEHDConfigForUpdate {
    /// 极速高清类型，可选值：`TEHD-100`、`OFF`。不填表示不修改。示例值：`TEHD-100`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 视频码率上限，单位：kbps。不填代表不修改。示例值：`1000`
    #[builder(into)]
    pub max_video_bitrate: Option<u64>,
}

/// 自定义视频转码参数。
///
/// 被如下接口引用：CreateProcedureTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OverrideTranscodeParameter {
    /// 封装格式，可选值：mp4、flv、hls、mp3、flac、ogg、m4a、wav。示例值：`mp4`
    #[builder(into)]
    pub container: Option<String>,
    /// 是否去除视频数据，取值：0（保留）、1（去除）。示例值：`0`
    #[builder(into)]
    pub remove_video: Option<u64>,
    /// 是否去除音频数据，取值：0（保留）、1（去除）。示例值：`0`
    #[builder(into)]
    pub remove_audio: Option<u64>,
    /// 视频流配置参数。注意：此字段可能返回 null，表示取不到有效值。
    pub video_template: Option<VideoTemplateInfoForUpdate>,
    /// 音频流配置参数。注意：此字段可能返回 null，表示取不到有效值。
    pub audio_template: Option<AudioTemplateInfoForUpdate>,
    /// 极速高清转码配置参数。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(rename = "TEHDConfig")]
    pub tehd_config: Option<TEHDConfigForUpdate>,
    /// 标准扩展字段，特殊用途使用。示例值：`****`
    #[builder(into)]
    pub std_ext_info: Option<String>,
}

/// 第三方DRM厂商加密信息。
///
/// 被如下接口引用：CreateProcedureTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SPEKEDrm {
    /// 资源标记，该字段内容为用户自定义；支持1-128个字符的数字、字母、下划线(_)、中划线(-)。该字段对应 Speke 请求中的 cid 字段。示例值：`test-****`
    #[builder(into)]
    pub resource_id: Option<String>,
    /// DRM厂商访问地址，该字段内容从DRM厂商获取。示例值：`https:*.**`
    #[builder(into)]
    pub key_server_url: Option<String>,
    /// 加密初始化向量(十六进制32字节字符串)，该字段内容为用户自定义。示例值：`3995502b2c**`
    #[builder(into)]
    pub vector: Option<String>,
    /// 加密方式，可选值：`cbcs`、`cenc`。示例值：`cbcs`
    #[builder(into)]
    pub encryption_method: Option<String>,
    /// 子流加密规则，默认 `preset0`。`preset0`：全部子流使用同一个key加密；`preset1`：每个子流使用不同的key加密。示例值：`preset0`
    #[builder(into)]
    pub encryption_preset: Option<String>,
    /// DRM厂商请求方式。枚举值：`POST`、`GET`。默认值：`POST`。示例值：`GET`
    #[builder(into)]
    pub key_acquire_mode: Option<String>,
}

/// 第三方Drm 加密信息。
///
/// 被如下接口引用：CreateProcedureTemplate, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ThirdPartyDrmInfo {
    /// 加密类型。示例值：`["Widevine"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub drm_types: Vec<String>,
    /// 第三方DRM厂商信息。
    #[serde(rename = "SPEKEDrm")]
    pub speke_drm: Option<SPEKEDrm>,
}

/// 转码任务输入参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeTaskDetail, ProcessMedia, PullEvents, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TranscodeTaskInput {
    /// 视频转码模板 ID。示例值：`10000`
    pub definition: Option<u64>,
    /// 水印列表，支持多张图片或文字水印，最大可支持 10 张。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub watermark_set: Option<Vec<WatermarkInput>>,
    /// 溯源水印。
    pub trace_watermark: Option<TraceWatermarkInput>,
    /// 版权水印。
    pub copy_right_watermark: Option<CopyRightWatermarkInput>,
    /// 数字水印。
    pub blind_watermark: Option<BlindWatermarkInput>,
    /// 马赛克列表，最大可支持 10 张。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mosaic_set: Option<Vec<MosaicInput>>,
    /// 片头片尾列表，支持多片头片尾，最大可支持 10 个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub head_tail_set: Option<Vec<HeadTailTaskInput>>,
    /// 转码后的视频的起始时间偏移，单位：秒。示例值：`2`
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 转码后视频的终止时间偏移，单位：秒。示例值：`3`
    #[builder(into)]
    pub end_time_offset: Option<f64>,
    /// 自定义视频转码参数。
    pub override_parameter: Option<OverrideTranscodeParameter>,
    /// 字幕压制信息列表。最大可支持 2 个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_info_set: Option<Vec<SubtitleInfoInput>>,
    /// 输出文件的保存路径。需要设置 OutputAsIndependentMedia=ON，需要与 FileID + Path 模式的应用配合使用。示例值：`/my-mp4/video.mp4`
    #[builder(into)]
    pub output_object_path: Option<String>,
}

/// 转动图任务类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeTaskDetail, ProcessMedia, PullEvents, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AnimatedGraphicTaskInput {
    /// 视频转动图模板 ID。示例值：`10`
    pub definition: Option<u64>,
    /// 动图在视频中的起始时间偏移，单位为秒。示例值：`1`
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 动图在视频中的终止时间偏移，单位为秒。示例值：`5`
    #[builder(into)]
    pub end_time_offset: Option<f64>,
}

/// 对视频按指定时间点截图任务输入参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeTaskDetail, ProcessMedia, PullEvents, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SnapshotByTimeOffsetTaskInput {
    /// 指定时间点截图模板 ID。示例值：`10001`
    pub definition: Option<u64>,
    /// 截图时间点列表，时间点支持 s、% 两种格式。示例值：`["5s","10s","15s"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_time_offset_set: Option<Vec<String>>,
    /// 截图时间点列表，单位为毫秒。此参数已不再建议使用，建议您使用 ExtTimeOffsetSet 参数。示例值：`[5.0,10.0,15.0]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_offset_set: Option<Vec<f64>>,
    /// 水印列表，支持多张图片或文字水印，最大可支持 10 张。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub watermark_set: Option<Vec<WatermarkInput>>,
}

/// 对视频做采样截图任务输入参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeTaskDetail, ProcessMedia, PullEvents, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SampleSnapshotTaskInput {
    /// 采样截图模板 ID。示例值：`10`
    pub definition: Option<u64>,
    /// 水印列表，支持多张图片或文字水印，最大可支持 10 张。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub watermark_set: Option<Vec<WatermarkInput>>,
}

/// 对视频截雪碧图任务输入参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeTaskDetail, ProcessMedia, PullEvents, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageSpriteTaskInput {
    /// 雪碧图模板 ID。示例值：`10`
    pub definition: Option<u64>,
}

/// 对视频截图做封面任务输入参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeTaskDetail, ProcessMedia, PullEvents, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CoverBySnapshotTaskInput {
    /// 指定时间点截图模板 ID。示例值：`10`
    pub definition: Option<u64>,
    /// 截图方式。包含：`Time`（依照时间点截图）、`Percent`（依照百分比截图）。示例值：`Percent`
    #[builder(into)]
    pub position_type: Option<String>,
    /// 截图位置。示例值：`10.0`
    #[builder(into)]
    pub position_value: Option<f64>,
    /// 水印列表，支持多张图片或文字水印，最大可支持 10 张。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub watermark_set: Option<Vec<WatermarkInput>>,
}

/// 对视频转自适应码流的输入参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeTaskDetail, ProcessMedia, PullEvents, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdaptiveDynamicStreamingTaskInput {
    /// 转自适应码流模板 ID。示例值：`10`
    pub definition: Option<u64>,
    /// 水印列表，支持多张图片或文字水印，最大可支持 10 张。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub watermark_set: Option<Vec<WatermarkInput>>,
    /// 溯源水印。
    pub trace_watermark: Option<TraceWatermarkInput>,
    /// 版权水印。
    pub copy_right_watermark: Option<CopyRightWatermarkInput>,
    /// 数字水印。
    pub blind_watermark: Option<BlindWatermarkInput>,
    /// 外挂字幕列表，元素为字幕 ID，支持多个字幕，最大可支持16个。示例值：`["z8gnl*H"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_set: Option<Vec<String>>,
    /// 字幕压制信息列表。最大可支持 2 个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_info_set: Option<Vec<SubtitleInfoInput>>,
    /// 第三方DRM加密信息。暂不支持任务流的方式使用第三方DRM信息发起任务。
    pub drm_info: Option<ThirdPartyDrmInfo>,
    /// 输出文件的保存路径。示例值：`/my-adaptive-dynamic-streaming/video.m3u8`
    #[builder(into)]
    pub output_object_path: Option<String>,
}

/// 视频处理任务类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeProcedureTemplates, ProcessMedia, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaProcessTaskInput {
    /// 视频转码任务列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub transcode_task_set: Option<Vec<TranscodeTaskInput>>,
    /// 视频转动图任务列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub animated_graphic_task_set: Option<Vec<AnimatedGraphicTaskInput>>,
    /// 对视频按时间点截图任务列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub snapshot_by_time_offset_task_set: Option<Vec<SnapshotByTimeOffsetTaskInput>>,
    /// 对视频采样截图任务列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample_snapshot_task_set: Option<Vec<SampleSnapshotTaskInput>>,
    /// 对视频截雪碧图任务列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_sprite_task_set: Option<Vec<ImageSpriteTaskInput>>,
    /// 对视频截图做封面任务列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cover_by_snapshot_task_set: Option<Vec<CoverBySnapshotTaskInput>>,
    /// 对视频转自适应码流任务列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub adaptive_dynamic_streaming_task_set: Option<Vec<AdaptiveDynamicStreamingTaskInput>>,
}

/// 音视频审核任务类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeProcedureTemplates, ProcessMedia, ProcessMediaByUrl, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiContentReviewTaskInput {
    /// 音视频审核模板 ID。示例值：`20`
    pub definition: Option<u64>,
}

/// AI 视频智能分析输入参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeProcedureTemplates, ProcessMedia, ProcessMediaByUrl, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiAnalysisTaskInput {
    /// 视频内容分析模板 ID。示例值：`10`
    pub definition: Option<u64>,
}

/// 视频内容识别输入参数类型
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeProcedureTemplates, ProcessMedia, ProcessMediaByUrl, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskInput {
    /// 视频智能识别模板 ID。示例值：`20`
    pub definition: Option<u64>,
}

/// 任务流模板导入智能媒资知识库输入参数类型。
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeProcedureTemplates, DescribeTaskDetail, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportMediaKnowledgeTaskInput {
    /// 大模型理解模板。示例值：`100`
    pub definition: Option<u64>,
    /// 知识库ID列表，留空时将使用默认知识库。示例值：`["kb-**"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub knowledge_base_ids: Option<Vec<String>>,
}

/// `ProcessMediaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33427>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessMediaRequest {
    /// 媒体文件 ID。FileId 和 MediaStoragePath 必须提供其中一个。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: Option<String>,
    /// 媒体的存储路径。只有 FileID + Path 模式的子应用可以通过 MediaStoragePath 发起任务。FileId 和 MediaStoragePath 必须提供其中一个。示例值：`/dir1/video.mp4`
    #[builder(into)]
    pub media_storage_path: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 视频处理类型任务参数。
    pub media_process_task: Option<MediaProcessTaskInput>,
    /// 音视频内容审核类型任务参数。不建议使用，推荐使用音视频审核(ReviewAudioVideo) 或 图片审核(ReviewImage)。
    pub ai_content_review_task: Option<AiContentReviewTaskInput>,
    /// 音视频内容分析类型任务参数。
    pub ai_analysis_task: Option<AiAnalysisTaskInput>,
    /// 音视频内容识别类型任务参数。
    pub ai_recognition_task: Option<AiRecognitionTaskInput>,
    /// 任务流的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`0`
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 任务流状态变更通知模式，可取值有 Finish，Change 和 None，不填代表 Finish。示例值：`Finish`
    #[builder(into)]
    pub tasks_notify_mode: Option<String>,
    /// 来源上下文，用于透传用户请求信息，任务流状态变更回调将返回该字段值，最长 1000 个字符。示例值：`SessionContext`
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`SessionId`
    #[builder(into)]
    pub session_id: Option<String>,
    /// 保留字段，特殊用途时使用。示例值：`ExtInfo`
    #[builder(into)]
    pub ext_info: Option<String>,
    /// FileID为空时有效，拉取Url生成新媒资产生新FileID，媒体处理产物将作为新媒资的附属产物。注意：新媒资会产生存储费用。示例值：`https://vodtest.cos.ap-guangzhou.myqcloud.com/video.mp4`
    #[builder(into)]
    pub url: Option<String>,
    /// 媒体处理转码结果输出为独立媒资。枚举值：`ON`、`OFF`。默认值：`OFF`。示例值：`ON`
    #[builder(into)]
    pub output_as_independent_media: Option<String>,
}

/// `ProcessMediaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33427>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessMediaResponse {
    /// 任务 ID。示例值：`125xxx65-procedurev2-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
}

/// `ProcessMediaByProcedureRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34782>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ProcessMediaByProcedureRequest {
    /// 任务流名称。示例值：`TranscodeAndSnapshot`
    #[builder(into)]
    pub procedure_name: String,
    /// 媒体文件 ID。FileId 和 MediaStoragePath 必须提供其中一个。示例值：`5285485487985271487`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_id: Option<String>,
    /// 媒体的存储路径。只有 FileID + Path 模式的子应用可以通过 MediaStoragePath 发起任务。FileId 和 MediaStoragePath 必须提供其中一个。示例值：`/dir/video.mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_storage_path: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 任务流的优先级，数值越大优先级越高，取值范围是-10到10，不填代表0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 任务流状态变更通知模式，可取值有 Finish，Change 和 None，不填代表 Finish。示例值：`Finish`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_notify_mode: Option<String>,
    /// 来源上下文，用于透传用户请求信息，任务流状态变更回调将返回该字段值，最长 1000 个字符。示例值：`vid=5f0001&cid=10001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于去重的识别码，如果 7 天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`5f0001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 保留字段，特殊用途时使用。示例值：`Reserved`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `ProcessMediaByProcedureResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34782>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessMediaByProcedureResponse {
    /// 任务类型为 Procedure 的任务 ID。示例值：`150xxx01-procedurev2-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
    /// 任务类型为 ReviewAudioVideo 的任务 ID。示例值：`150xxx01-ReviewAudioVideo-bffb15f07530b57bc1aabb01fac74bca`
    pub review_audio_video_task_id: Option<String>,
    /// 任务类型为 ImportMediaKnowledge 的任务 ID。示例值：`["2****5-ImportMediaKnowledge-fe26d12dbb53cd75d8f7881253e3266at"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub import_media_knowledge_task_id_set: Vec<String>,
}

/// `ReviewAudioVideoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/80283>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewAudioVideoRequest {
    /// 媒体文件 ID。FileId 和 MediaStoragePath 必须提供其中一个。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: Option<String>,
    /// 媒体的存储路径。只有 FileID + Path 模式的子应用可以通过 MediaStoragePath 发起任务。FileId 和 MediaStoragePath 必须提供其中一个。示例值：`/dir1/video.mp4`
    #[builder(into)]
    pub media_storage_path: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 审核的内容，可选值有：`Media`（原始音视频）、`Cover`（封面）。不填或填空数组时，默认为审核 Media。示例值：`["Media", "Cover"]`
    #[builder(into)]
    pub review_contents: Option<Vec<String>>,
    /// 审核模板 ID，默认值为 10。示例值：`10`
    #[builder(into)]
    pub definition: Option<u64>,
    /// 任务流的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`0`
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 来源上下文，用于透传用户请求信息，音视频审核完成回调将返回该字段值，最长 1000 个字符。示例值：`vid=5f0001&cid=10001`
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`5f0001`
    #[builder(into)]
    pub session_id: Option<String>,
    /// 保留字段，特殊用途时使用。示例值：`Reserve`
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `ReviewAudioVideoResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/80283>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewAudioVideoResponse {
    /// 任务 ID。示例值：`125xxx65-ReviewAudioVideo-bffb15f07530b57bc1aabb01fac74bcb`
    pub task_id: Option<String>,
}

/// 编辑点播视频文件信息
///
/// 被如下接口引用：DescribeTaskDetail, EditMedia, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EditMediaFileInfo {
    /// 视频的 ID。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: Option<String>,
    /// 视频剪辑起始的偏移时间，单位：秒。示例值：`1`
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 视频剪辑结束的偏移时间，单位：秒。示例值：`5`
    #[builder(into)]
    pub end_time_offset: Option<f64>,
}

/// 编辑视频流信息
///
/// 被如下接口引用：DescribeTaskDetail, EditMedia, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EditMediaStreamInfo {
    /// 录制的流 ID。示例值：`StreamId`
    #[builder(into)]
    pub stream_id: Option<String>,
    /// 流剪辑的起始时间，使用 ISO 日期格式。示例值：`2025-03-20T12:43:32Z`
    #[builder(into)]
    pub start_time: Option<String>,
    /// 流剪辑的结束时间，使用 ISO 日期格式。示例值：`2025-03-20T15:59:08Z`
    #[builder(into)]
    pub end_time: Option<String>,
}

/// 视频流配置信息
///
/// 被如下接口引用：EditMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EditMediaVideoStream {
    /// 视频流的编码格式，可选值：`libx264`、`libx265`、`av1`、`H.266`。示例值：`libx264`
    #[builder(into)]
    pub codec: Option<String>,
    /// 视频流的码率，取值范围：0 和 [128, 100000]，单位：kbps。当取值为 0 或不填时，表示由云点播自动设置码率。示例值：`500`
    #[builder(into)]
    pub bitrate: Option<u64>,
    /// 分辨率自适应，可选值：`open`、`close`。默认值：`open`。示例值：`open`
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 视频流宽度（或长边）的最大值，取值范围：0 和 [128, 4096]，单位：px。默认值：`0`。示例值：`0`
    #[builder(into)]
    pub width: Option<u64>,
    /// 视频流高度（或短边）的最大值，取值范围：0 和 [128, 4096]，单位：px。默认值：`0`。示例值：`0`
    #[builder(into)]
    pub height: Option<u64>,
    /// 视频帧率，取值范围：[0, 100]，单位：Hz。当取值为0，将自动为视频设置帧率。默认值为 0。示例值：`0`
    #[builder(into)]
    pub fps: Option<u64>,
}

/// 视频编辑极速高清参数配置。
///
/// 被如下接口引用：EditMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EditMediaTEHDConfig {
    /// 极速高清类型，可选值：`TEHD-100`、`OFF`。不填表示 OFF。示例值：`TEHD-100`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 视频码率上限，当 Type 指定了极速高清类型时有效。不填或填0表示由云点播自动设置码率上限。示例值：`0`
    #[builder(into)]
    pub max_video_bitrate: Option<u64>,
}

/// 编辑视频的结果文件输出。
///
/// 被如下接口引用：EditMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EditMediaOutputConfig {
    /// 输出文件名，最长 64 个字符。缺省由系统指定生成文件名。示例值：`filenamexx`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 输出文件格式，可选值：mp4、hls。默认是 mp4。示例值：`mp4`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间，超过该时间文件将被删除，默认为永久不过期。示例值：`2018-10-01T18:00:00+08:00`
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 输出的视频信息。
    pub video_stream: Option<EditMediaVideoStream>,
    /// 极速高清转码参数。
    #[serde(rename = "TEHDConfig")]
    pub tehd_config: Option<EditMediaTEHDConfig>,
}

/// `EditMediaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34783>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EditMediaRequest {
    /// 输入视频的类型，可以取的值为 File，Stream 两种。示例值：`File`
    #[builder(into)]
    pub input_type: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 输入的视频文件信息，当 InputType 为 File 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_infos: Option<Vec<EditMediaFileInfo>>,
    /// 输入的流信息，当 InputType 为 Stream 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stream_infos: Option<Vec<EditMediaStreamInfo>>,
    /// 编辑模板 ID，取值有 10，20，不填代表使用 10 模板。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub definition: Option<u64>,
    /// 任务流名称，如果要对生成的新视频执行任务流时填写。示例值：`LongVideoPreset`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub procedure_name: Option<String>,
    /// 编辑后生成的文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<EditMediaOutputConfig>,
    /// 标识来源上下文，用于透传用户请求信息，在EditMediaComplete回调和任务流状态变更回调将返回该字段值，最长 1000个字符。示例值：`SessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 用于任务去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`SessionId`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 保留字段，特殊用途时使用。示例值：`ExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `EditMediaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34783>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EditMediaResponse {
    /// 编辑视频的任务 ID。示例值：`125xxx65-EditMedia-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
}

/// 画布信息。制作视频时，如果源素材（视频或者图片）不能填满输出的视频窗口，将用设置的画布进行背景绘制。
///
/// 被如下接口引用：ComposeMedia, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Canvas {
    /// 背景颜色，取值有：`Black`（黑色背景）、`White`（白色背景）。默认值：`Black`。示例值：`Black`
    #[builder(into)]
    pub color: Option<String>,
    /// 画布宽度，即输出视频的宽度，取值范围：0~ 3840，单位：px。默认值：0，表示和第一个视频轨的第一个视频片段的视频宽度一致。示例值：`0`
    #[builder(into)]
    pub width: Option<u64>,
    /// 画布高度，即输出视频的高度（或长边），取值范围：0~ 3840，单位：px。默认值：0，表示和第一个视频轨的第一个视频片段的视频高度一致。示例值：`0`
    #[builder(into)]
    pub height: Option<u64>,
}

/// 输出的视频流信息
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OutputVideoStream {
    /// 视频流的编码格式，可选值：`libx264`（H.264 编码）。默认值：`libx264`。示例值：`libx264`
    #[builder(into)]
    pub codec: Option<String>,
    /// 视频帧率，取值范围：[0, 60]，单位：Hz。默认值：0，表示和第一个视频轨的第一个视频片段的视频帧率一致。示例值：`30`
    #[builder(into)]
    pub fps: Option<u64>,
}

/// 输出的音频流信息
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OutputAudioStream {
    /// 音频流的编码格式，可选值：`libfdk_aac`（适合 mp4 文件）。默认值：`libfdk_aac`。示例值：`libfdk_aac`
    #[builder(into)]
    pub codec: Option<String>,
    /// 音频流的采样率，可选值：16000、32000、44100、48000，单位：Hz。默认值：16000。示例值：`44100`
    #[builder(into)]
    pub sample_rate: Option<u64>,
    /// 音频声道数，可选值：1（单声道）、2（双声道）。默认值：2。示例值：`2`
    #[builder(into)]
    pub audio_channel: Option<u64>,
    /// 音频流的码率，取值范围：0 和 [26, 256]，单位：kbps。当取值为 0，将自动设置音频码率。示例值：`192`
    #[builder(into)]
    pub bitrate: Option<u64>,
}

/// 输出的媒体文件信息。
///
/// 被如下接口引用：ComposeMedia, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComposeMediaOutput {
    /// 文件名称，最长 64 个字符。示例值：`output`
    #[builder(into)]
    pub file_name: Option<String>,
    /// 描述信息，最长 128 个字符。示例值：`description the output file`
    #[builder(into)]
    pub description: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`1`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间，超过该时间文件将被删除，默认为永久不过期。示例值：`2025-03-28T00:35:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 封装格式，可选值：mp4、mp3。其中，mp3 为纯音频文件。示例值：`mp4`
    #[builder(into)]
    pub container: Option<String>,
    /// 输出的视频信息。注意：此字段可能返回 null，表示取不到有效值。
    pub video_stream: Option<OutputVideoStream>,
    /// 输出的音频信息。注意：此字段可能返回 null，表示取不到有效值。
    pub audio_stream: Option<OutputAudioStream>,
    /// 是否去除视频数据，可选值：0（保留）、1（去除）。默认值：0。示例值：`0`
    #[builder(into)]
    pub remove_video: Option<u64>,
    /// 是否去除音频数据，可选值：0（保留）、1（去除）。默认值：0。示例值：`0`
    #[builder(into)]
    pub remove_audio: Option<u64>,
}

/// 音频增益调节参数
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioVolumeParam {
    /// 是否静音，取值范围0或1。0表示不静音。1表示静音。默认是0。示例值：`0`
    #[builder(into)]
    pub mute: Option<u64>,
    /// 音频增益，取值范围0~10。大于1表示增加音量。小于1表示降低音量。0和1：表示不改变。默认是0。示例值：`1.1`
    #[builder(into)]
    pub gain: Option<f64>,
}

/// 音频操作
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioTransform {
    /// 音频操作类型，取值有：`Volume`（音量调节）。示例值：`Volume`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 音量调节参数，当 Type = Volume 时有效。
    pub volume_param: Option<AudioVolumeParam>,
}

/// 图像旋转、翻转等操作
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageTransform {
    /// 类型，取值有：`Rotate`（图像旋转）、`Flip`（图像翻转）。示例值：`Rotate`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 图像以中心点为原点进行旋转的角度，取值范围0~360。当 Type = Rotate 时有效。示例值：`90`
    #[builder(into)]
    pub rotate_angle: Option<f64>,
    /// 图像翻转动作，取值有：`Horizental`（水平翻转）、`Vertical`（垂直翻转）。当 Type = Flip 时有效。示例值：`Horizental`
    #[builder(into)]
    pub flip: Option<String>,
}

/// 视频轨的视频片段信息。
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoTrackItem {
    /// 视频片段的媒体素材来源，可以是点播的媒体文件 ID 或其他媒体文件的下载 URL。示例值：`5400000000000000001`
    #[builder(into)]
    pub source_media: Option<String>,
    /// 视频片段取自素材文件的起始时间，单位为秒。默认为0。示例值：`1`
    #[builder(into)]
    pub source_media_start_time: Option<f64>,
    /// 视频片段时长，单位为秒。默认取视频素材本身长度。如果源文件是图片，Duration需要大于0。示例值：`2`
    #[builder(into)]
    pub duration: Option<f64>,
    /// 视频片段目标时长，单位为秒。示例值：`2`
    #[builder(into)]
    pub target_duration: Option<f64>,
    /// 视频原点位置，取值有：`Center`。默认值：`Center`。示例值：`Center`
    #[builder(into)]
    pub coordinate_origin: Option<String>,
    /// 视频片段原点距离画布原点的水平位置。支持 %、px 两种格式。默认值：`0px`。示例值：`10%`
    #[builder(into)]
    pub x_pos: Option<String>,
    /// 视频片段原点距离画布原点的垂直位置。支持 %、px 两种格式。默认值：`0px`。示例值：`10%`
    #[builder(into)]
    pub y_pos: Option<String>,
    /// 视频片段的宽度。支持 %、px 两种格式。示例值：`10%`
    #[builder(into)]
    pub width: Option<String>,
    /// 视频片段的高度。支持 %、px 两种格式。示例值：`10%`
    #[builder(into)]
    pub height: Option<String>,
    /// 对音频进行操作，如静音等。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_operations: Option<Vec<AudioTransform>>,
    /// 对图像进行的操作，如图像旋转等。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_operations: Option<Vec<ImageTransform>>,
}

/// 音频轨道上的音频片段信息。
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioTrackItem {
    /// 音频片段的媒体素材来源，可以是点播的媒体文件 ID 或其他媒体文件的下载 URL。示例值：`101`
    #[builder(into)]
    pub source_media: Option<String>,
    /// 音频片段取自素材文件的起始时间，单位为秒。0 表示从素材开始位置截取。默认为0。示例值：`1`
    #[builder(into)]
    pub source_media_start_time: Option<f64>,
    /// 音频片段的时长，单位为秒。默认和素材本身长度一致。示例值：`2`
    #[builder(into)]
    pub duration: Option<f64>,
    /// 音频片段目标时长，单位为秒。示例值：`2`
    #[builder(into)]
    pub target_duration: Option<f64>,
    /// 对音频片段进行的操作，如音量调节等。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_operations: Option<Vec<AudioTransform>>,
}

/// 贴图轨上的贴图信息。
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StickerTrackItem {
    /// 贴图片段的媒体素材来源，可以是点播的媒体文件 ID 或其他媒体文件的下载 URL。示例值：`5400000000000000001`
    #[builder(into)]
    pub source_media: Option<String>,
    /// 贴图的持续时间，单位为秒。示例值：`10`
    #[builder(into)]
    pub duration: Option<f64>,
    /// 贴图在轨道上的起始时间，单位为秒。示例值：`3`
    #[builder(into)]
    pub start_time: Option<f64>,
    /// 原点位置，取值有：`Center`。默认值：`Center`。示例值：`Center`
    #[builder(into)]
    pub coordinate_origin: Option<String>,
    /// 贴图原点距离画布原点的水平位置。支持 %、px 两种格式。默认值：`0px`。示例值：`10%`
    #[builder(into)]
    pub x_pos: Option<String>,
    /// 贴图原点距离画布原点的垂直位置。支持 %、px 两种格式。默认值：`0px`。示例值：`10%`
    #[builder(into)]
    pub y_pos: Option<String>,
    /// 贴图的宽度。支持 %、px 两种格式。示例值：`10%`
    #[builder(into)]
    pub width: Option<String>,
    /// 贴图的高度。支持 %、px 两种格式。示例值：`10%`
    #[builder(into)]
    pub height: Option<String>,
    /// 对贴图进行的操作，如图像旋转等。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_operations: Option<Vec<ImageTransform>>,
}

/// 转场操作
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TransitionOperation {
    /// 转场类型。示例值：`ImageFadeInFadeOut`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 转场片段信息
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaTransitionItem {
    /// 转场持续时间，单位为秒。示例值：`3`
    #[builder(into)]
    pub duration: Option<f64>,
    /// 转场操作列表。图像转场操作和音频转场操作各自最多支持一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_transitions: Option<Vec<TransitionOperation>>,
}

/// 空的轨道片段，用来进行时间轴的占位。
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EmptyTrackItem {
    /// 持续时间，单位为秒。示例值：`1`
    #[builder(into)]
    pub duration: Option<f64>,
}

/// 媒体轨道的片段信息
///
/// 被如下接口引用：ComposeMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaTrackItem {
    /// 片段类型。取值有：`Video`、`Audio`、`Sticker`、`Transition`、`Empty`。示例值：`Video`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 视频片段，当 Type = Video 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub video_item: Option<VideoTrackItem>,
    /// 音频片段，当 Type = Audio 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub audio_item: Option<AudioTrackItem>,
    /// 贴图片段，当 Type = Sticker 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub sticker_item: Option<StickerTrackItem>,
    /// 转场，当 Type = Transition 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub transition_item: Option<MediaTransitionItem>,
    /// 空白片段，当 Type = Empty 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub empty_item: Option<EmptyTrackItem>,
}

/// 轨道信息
///
/// 被如下接口引用：ComposeMedia, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaTrack {
    /// 轨道类型，取值有：`Video`、`Audio`、`Sticker`。示例值：`Video`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 轨道上的媒体片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub track_items: Vec<MediaTrackItem>,
}

/// `ComposeMediaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/35286>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ComposeMediaRequest {
    /// 输入的媒体轨道列表，包括视频、音频、图片等素材组成的多个轨道信息。
    #[builder(into)]
    pub tracks: Vec<MediaTrack>,
    /// 输出的媒体文件信息。
    pub output: ComposeMediaOutput,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 制作视频文件时使用的画布。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canvas: Option<Canvas>,
    /// 标识来源上下文，用于透传用户请求信息，在ComposeMediaComplete回调将返回该字段值，最长 1000个字符。示例值：`sessioncontext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于任务去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`sessionid`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
}

/// `ComposeMediaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/35286>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComposeMediaResponse {
    /// 制作媒体文件的任务 ID。示例值：`125xxx65-ComposeMedia-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
}

/// `WeChatMiniProgramPublishRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/36035>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct WeChatMiniProgramPublishRequest {
    /// 媒体文件 ID。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`125`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 发布视频所对应的转码模板 ID，为 0 代表原始视频。不填默认值为 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_definition: Option<u64>,
}

/// `WeChatMiniProgramPublishResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/36035>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WeChatMiniProgramPublishResponse {
    /// 任务 ID。示例值：`125xxx65-wechat-mini-program-publish-bffb15`
    pub task_id: Option<String>,
}

/// `RemoveWatermarkRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/79257>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RemoveWatermarkRequest {
    /// 媒体文件 ID。示例值：`12xxx`
    #[builder(into)]
    pub file_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 用于去重的识别码，如果七天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`5f0001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，任务流状态变更回调将返回该字段值，最长 1000 个字符。示例值：`vid=5f0001&cid=10001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务流的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
}

/// `RemoveWatermarkResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/79257>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RemoveWatermarkResponse {
    /// 任务 ID。示例值：`150xxx01-procedurev2-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
}

/// 视频拆条的结果文件输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents, SplitMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SplitMediaOutputConfig {
    /// 输出文件名，最长 64 个字符。缺省由系统指定生成文件名。示例值：`1.mp4`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 输出文件格式，可选值：mp4、hls。默认是 mp4。示例值：`mp4`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`1`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间，超过该时间文件将被删除，默认为永久不过期。示例值：`2020-09-07T00:00:00+08:00`
    #[builder(into)]
    pub expire_time: Option<String>,
}

/// 视频拆条任务配置信息。
///
/// 被如下接口引用：SplitMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SplitMediaTaskConfig {
    /// 视频拆条起始的偏移时间，单位：秒。示例值：`3`
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 视频拆条结束的偏移时间，单位：秒。示例值：`3`
    #[builder(into)]
    pub end_time_offset: Option<f64>,
    /// 任务流名称。要对生成的新视频自动执行任务流时填写。示例值：`tpl-example`
    #[builder(into)]
    pub procedure_name: Option<String>,
    /// 视频拆条输出信息。
    pub output_config: Option<SplitMediaOutputConfig>,
}

/// `SplitMediaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/51098>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SplitMediaRequest {
    /// 视频的 ID。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: String,
    /// 视频拆条任务信息列表，最多同时支持100个拆条信息。
    #[builder(into)]
    pub segments: Vec<SplitMediaTaskConfig>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 标识来源上下文，用于透传用户请求信息，在 SplitMediaComplete 回调和任务流状态变更回调将返回该字段值，最长 1000个字符。示例值：`vid=5f0001&cid=10001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于任务去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`5f0001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
}

/// `SplitMediaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/51098>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SplitMediaResponse {
    /// 视频拆条的任务 ID。示例值：`125xxx65-SplitMedia-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
}

/// `DescribeFileAttributesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/83796>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeFileAttributesRequest {
    /// 媒体文件 ID。示例值：`5285485487985270000`
    #[builder(into)]
    pub file_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`15400000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`demo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，任务流状态变更回调将返回该字段值，最长 1000 个字符。示例值：`demo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务优先级，数值越大优先级越高，取值范围是-10到 10，不填代表0。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `DescribeFileAttributesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/83796>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFileAttributesResponse {
    /// 任务 ID。示例值：`15400000001-GetMediaAttributes-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
}

/// 音画质重生结果文件输出。
///
/// 被如下接口引用：EnhanceMediaQuality。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EnhanceMediaQualityOutputConfig {
    /// 输出文件名，最长 64 个字符。缺省由系统指定生成文件名。示例值：`name`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间，超过该时间文件将被删除，默认为永久不过期。示例值：`2023-09-08T02:23:29Z`
    #[builder(into)]
    pub expire_time: Option<String>,
}

/// `EnhanceMediaQualityRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102571>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnhanceMediaQualityRequest {
    /// 音画质重生模板 ID。针对典型的使用场景，云点播提供了多个预置模板。示例值：`100`
    pub definition: u64,
    /// 媒体文件 ID。FileId 和 MediaStoragePath 必须提供其中一个。示例值：`52123456`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_id: Option<String>,
    /// 媒体的存储路径。只有 FileID + Path 模式的子应用可以通过 MediaStoragePath 发起任务。FileId 和 MediaStoragePath 必须提供其中一个。示例值：`/dir1/video.mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_storage_path: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音画质重生后的媒体文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<EnhanceMediaQualityOutputConfig>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`SessionId`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，音画质重生完成回调将返回该字段值，最长 1000 个字符。示例值：`SessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
}

/// `EnhanceMediaQualityResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102571>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EnhanceMediaQualityResponse {
    /// 音画质重生任务 ID。示例值：`125xxx65-EnhanceMediaQuality-bffb15f07530b57bc1aabb01fac74bcc`
    pub task_id: Option<String>,
}

/// `InspectMediaQualityRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94242>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InspectMediaQualityRequest {
    /// 媒体文件 ID。示例值：`52123456`
    #[builder(into)]
    pub file_id: String,
    /// 音画质检测模板 ID。示例值：`10`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 来源上下文，用于透传用户请求信息，音画质检测完成回调将返回该字段值，最长 1000 个字符。示例值：`SessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`SessionId`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 保留字段，特殊用途时使用。示例值：`ExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `InspectMediaQualityResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94242>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InspectMediaQualityResponse {
    /// 音画质检测任务 ID。示例值：`125xxx65-InspectMediaQuality-bffb15f07530b57bc1aabb01fac74bcc`
    pub task_id: Option<String>,
}

/// 自适应码流任务的流参数。
///
/// 被如下接口引用：CreateComplexAdaptiveDynamicStreamingTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComplexAdaptiveDynamicStreamingTaskStreamPara {
    /// 自适应码流模板 ID。示例值：`10`
    pub definition: Option<u64>,
}

/// 自适应码流任务多语言音频流输入参数。
///
/// 被如下接口引用：CreateComplexAdaptiveDynamicStreamingTask。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComplexAdaptiveDynamicStreamingTaskAudioInput {
    /// 音频源的媒体 ID。固定取该媒体源文件中的首个音频流，视频流和其它音频流（如有）将被忽略。示例值：`5145403691207231260`
    #[builder(into)]
    pub file_id: Option<String>,
    /// 输出的自适应码流中的音频流名称，长度限制为16个字符。示例值：`English`
    #[builder(into)]
    pub name: Option<String>,
    /// 输出的自适应码流中的音频流语言，长度限制为16个字符。要求符合 RFC5646 规范。示例值：`en-US`
    #[builder(into)]
    pub language: Option<String>,
    /// 是否设置为自适应码流的默认音频。取值：`YES`、`NO`（默认值）。示例值：`YES`
    #[builder(into)]
    pub default: Option<String>,
    /// 音轨序号，表示选择音频源中的第几个音轨，从0开始计数。默认值为0。示例值：`0`
    #[builder(into)]
    pub audio_track_idx: Option<u64>,
}

/// 自适应码流任务多语言字幕的输入参数。
///
/// 被如下接口引用：CreateComplexAdaptiveDynamicStreamingTask。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComplexAdaptiveDynamicStreamingTaskSubtitleInput {
    /// 字幕 ID。该字幕必须归属于自适应码流任务的输入主媒体。示例值：`dYeq82`
    #[builder(into)]
    pub id: Option<String>,
    /// 是否设置为自适应码流的默认字幕。取值：`YES`、`NO`（默认值）。示例值：`YES`
    #[builder(into)]
    pub default: Option<String>,
}

/// `CreateComplexAdaptiveDynamicStreamingTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/112252>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateComplexAdaptiveDynamicStreamingTaskRequest {
    /// 点播应用 ID。示例值：`1250000000`
    pub sub_app_id: u64,
    /// 主媒体文件的媒体 ID。示例值：`1234567890`
    #[builder(into)]
    pub file_id: String,
    /// 自适应码流参数，最大支持8个。
    #[builder(into)]
    pub stream_para_set: Vec<ComplexAdaptiveDynamicStreamingTaskStreamPara>,
    /// 片头片尾列表，支持多片头片尾，最大可支持 4 个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub head_tail_set: Option<Vec<HeadTailTaskInput>>,
    /// 多语言音频流参数，最大支持16个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_set: Option<Vec<ComplexAdaptiveDynamicStreamingTaskAudioInput>>,
    /// 多语言字幕参数，最大可支持16个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subtitle_set: Option<Vec<ComplexAdaptiveDynamicStreamingTaskSubtitleInput>>,
}

/// `CreateComplexAdaptiveDynamicStreamingTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/112252>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateComplexAdaptiveDynamicStreamingTaskResponse {
    /// 任务 ID。示例值：`1250000000-procedurev2-463192642364261`
    pub task_id: Option<String>,
}

/// 提取盲水印输入信息
///
/// 被如下接口引用：DescribeTaskDetail, ExtractBlindWatermark, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractBlindWatermarkInputInfo {
    /// 提取数字水印输入类型，可选值：`FILEID`、`URL`。示例值：`FILEID`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 需要提取的文件媒资ID。示例值：`966263618844004026`
    #[builder(into)]
    pub file_id: Option<String>,
    /// 需要提取的视频文件url。示例值：`http://video.com/a.mp4`
    #[builder(into)]
    pub url: Option<String>,
}

/// 提取视频转码数字水印任务配置
///
/// 被如下接口引用：DescribeTaskDetail, ExtractBlindWatermark, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractBlindWatermarkTaskConfig {
    /// 当提取数字水印类型为blind-abseq时有效，用于指定输入视频的切片时长，单位：毫秒。如果不填默认切片时长为5秒。示例值：`5000`
    #[builder(into)]
    pub segment_duration: Option<u64>,
}

/// `ExtractBlindWatermarkRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128131>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ExtractBlindWatermarkRequest {
    /// 数字水印类型，可选值：`blind-basic`（基础版权数字水印）、`blind-trace`（溯源ab序列水印）。示例值：`blind-basic`
    #[builder(into)]
    pub r#type: String,
    /// 媒体处理的文件输入信息。
    pub input_info: ExtractBlindWatermarkInputInfo,
    /// 添加水印时的点播应用 ID。注意不管是传入FILEID还是URL，都必须与添加水印时的SubAppId吻合才能提取到水印。示例值：`1490012345`
    pub sub_app_id: u64,
    /// 提取数字水印任务配置
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extract_blind_watermark_config: Option<ExtractBlindWatermarkTaskConfig>,
    /// 标识来源上下文，用于透传用户请求信息，在 ExtractBlindWatermarkComplete 回调和任务流状态变更回调将返回该字段值，最长 1000 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于任务去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
}

/// `ExtractBlindWatermarkResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128131>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractBlindWatermarkResponse {
    /// 任务 ID。示例值：`125xxx65-ExtractBlindWatermark-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
}

/// 图片对象擦除蒙版配置
///
/// 被如下接口引用：ProcessImageAsync。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageMaskInfo {
    /// 输入的文件类型。取值有：`File`、`Url`、`Base64`。示例值：`Base64`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 图片文件的媒体文件 ID。当 Type 取值为 File 时，本参数有效。示例值：`3704211***509819`
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。示例值：`https://example.com/1.png`
    #[builder(into)]
    pub url: Option<String>,
    /// 可访问的文件 Base64。当 Type 取值为 Base64 时，本参数有效。
    #[builder(into)]
    pub base64: Option<String>,
}

/// 图片异步处理扩展参数。
///
/// 被如下接口引用：ProcessImageAsync。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageAsyncInputExtendedParameter {
    /// 输入模型的提示词。示例值：`["理解图片中的内容。"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prompts: Option<Vec<String>>,
    /// 擦除蒙版。白色区域擦除，黑色区域保留。仅在通用物体人物擦除模板中有效。
    pub mask_info: Option<ImageMaskInfo>,
}

/// 图片处理配置。
///
/// 被如下接口引用：DescribeTaskDetail, ProcessImageAsync。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageAsyncTaskInput {
    /// 图片异步处理模板ID。示例值：`7`
    pub definition: Option<u64>,
    /// 图片异步处理扩展参数。
    pub extended_parameter: Option<ProcessImageAsyncInputExtendedParameter>,
}

/// 图片异步处理任务的输出媒体文件配置。
///
/// 被如下接口引用：DescribeTaskDetail, ProcessImageAsync。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageAsyncOutputConfig {
    /// 输出文件名，最长 64 个字符。缺省由系统指定生成文件名。示例值：`myfile`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间，超过该时间文件将被删除，默认为永久不过期。示例值：`0000-00-00T00:00:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
}

/// `ProcessImageAsyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127858>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ProcessImageAsyncRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    pub sub_app_id: u64,
    /// 需要进行图片处理的FileId。不能与Url同时输入。示例值：`966263618924724112`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_id: Option<String>,
    /// 需要进行图片处理的Url。不能与FileId同时输入。示例值：`http://abcabc.png`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub url: Option<String>,
    /// 需要进行图片处理的Base64，要求图片文件小于4MB。使用 Base64 时，请不要添加任何前缀如 data:image/png;base64,。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub base64: Option<String>,
    /// 图片处理参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_task_input: Option<ProcessImageAsyncTaskInput>,
    /// 图片处理任务的输出媒体文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<ProcessImageAsyncOutputConfig>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mysession`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，音画质重生完成回调将返回该字段值，最长 1000 个字符。示例值：`mySessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`myextinfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `ProcessImageAsyncResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127858>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageAsyncResponse {
    /// 任务 ID。示例值：`251007502-ProcessImage***2782aff1e896673f1ft`
    pub task_id: Option<String>,
}
