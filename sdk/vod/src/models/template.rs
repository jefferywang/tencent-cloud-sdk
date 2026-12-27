//! 参数模板相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::process::{AudioTemplateInfoForUpdate, TEHDConfigForUpdate, VideoTemplateInfoForUpdate};
use super::task::{
    ArtifactRepairInfo, AudioDenoiseInfo, ColorEnhanceInfo, FaceEnhanceInfo, HDRInfo,
    ImageQualityEnhanceInfo, LowLightEnhanceInfo, ProcessImageAsyncTask, ScratchRepairInfo,
    SharpEnhanceInfo, SuperResolutionInfo, VideoDenoiseInfo,
};

/// 超分配置
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, ModifyProcessImageAsyncTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdvancedSuperResolutionConfig {
    /// 能力配置开关，可选值：ON、OFF。默认值：ON。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 类型，可选值：standard、super。默认值：standard。示例值：`standard`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 输出图片模式，默认percent。可选值：aspect、fixed、percent。示例值：`percent`
    #[builder(into)]
    pub mode: Option<String>,
    /// 超分倍率，可以为小数。示例值：`2.0`
    #[builder(into)]
    pub percent: Option<f64>,
    /// 目标图片宽度，不能超过4096。示例值：`1280`
    #[builder(into)]
    pub width: Option<u64>,
    /// 目标图片高度，不能超过4096。示例值：`720`
    #[builder(into)]
    pub height: Option<u64>,
    /// 目标图片长边长度，不能超过4096。示例值：`1280`
    #[builder(into)]
    pub long_side: Option<u64>,
    /// 目标图片短边长度，不能超过4096。示例值：`720`
    #[builder(into)]
    pub short_side: Option<u64>,
}

/// 图片降噪配置
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, ModifyProcessImageAsyncTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageDenoiseConfig {
    /// 能力配置开关，可选值：ON、OFF。默认值：ON。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 类型，可选值：weak、strong。默认值：weak。示例值：`weak`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 图片编码格式参数
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, ModifyProcessImageAsyncTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageEncodeConfig {
    /// 图片格式，取值范围：JPEG、PNG、BMP、WebP，缺省为原图格式。示例值：`JPEG`
    #[builder(into)]
    pub format: Option<String>,
    /// 图片的相对质量，取值范围：1 - 100。示例值：`50`
    #[builder(into)]
    pub quality: Option<u64>,
}

/// 图片增强配置
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, ModifyProcessImageAsyncTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageEnhanceConfig {
    /// 超分配置。注意：此字段可能返回 null，表示取不到有效值。
    pub super_resolution: Option<SuperResolutionInfo>,
    /// 高级超分配置。注意：此字段可能返回 null，表示取不到有效值。
    pub advanced_super_resolution: Option<AdvancedSuperResolutionConfig>,
    /// 降噪配置。注意：此字段可能返回 null，表示取不到有效值。
    pub denoise: Option<ImageDenoiseConfig>,
    /// 综合增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub image_quality_enhance: Option<ImageQualityEnhanceInfo>,
    /// 色彩增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub color_enhance: Option<ColorEnhanceInfo>,
    /// 细节增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub sharp_enhance: Option<SharpEnhanceInfo>,
    /// 人脸增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub face_enhance: Option<FaceEnhanceInfo>,
    /// 低光照增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub low_light_enhance: Option<LowLightEnhanceInfo>,
}

/// 图片美颜效果项。
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, ModifyProcessImageAsyncTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BeautyEffectItem {
    /// 是否开启美颜。枚举值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 美颜项。示例值：`ON`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 美颜强度。示例值：`90`
    #[builder(into)]
    pub value: Option<i64>,
    /// 附加资源路径。示例值：`/images/beauty/lips_wenroufen.png`
    #[builder(into)]
    pub resource_path: Option<String>,
    /// 附加信息。
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// 美颜滤镜项。
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, ModifyProcessImageAsyncTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BeautyFilterItem {
    /// 是否开启滤镜。枚举值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 滤镜项。示例值：`beauty.faceFeatureSoftlight`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 滤镜强度。示例值：`30`
    #[builder(into)]
    pub value: Option<i64>,
}

/// 图片美颜配置。
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, ModifyProcessImageAsyncTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageBeautyConfig {
    /// 美颜效果项。
    #[builder(into)]
    pub beauty_effect_items: Option<Vec<BeautyEffectItem>>,
    /// 美颜滤镜项。
    #[builder(into)]
    pub beauty_filter_items: Option<Vec<BeautyFilterItem>>,
}

/// 视频流配置参数
///
/// 被如下接口引用：CreateAdaptiveDynamicStreamingTemplate, CreateTranscodeTemplate, DescribeTranscodeTemplates, ModifyAdaptiveDynamicStreamingTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoTemplateInfo {
    /// 视频流的编码格式，可选值：libx264、libx265、av1、H.266。示例值：`libx264`
    #[builder(into)]
    pub codec: Option<String>,
    /// 视频帧率，取值范围：[0, 100]，单位：Hz。当取值为 0，表示帧率和原始视频保持一致。示例值：`25`
    #[builder(into)]
    pub fps: Option<u64>,
    /// 视频流的码率，取值范围：0 和 [128, 100000]，单位：kbps。当取值为 0，表示由云点播自动设置码率。示例值：`500`
    #[builder(into)]
    pub bitrate: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 视频流宽度（或长边）的最大值，取值范围：0 和 [128, 8192]，单位：px。示例值：`0`
    #[builder(into)]
    pub width: Option<u64>,
    /// 视频流高度（或短边）的最大值，取值范围：0 和 [128, 8192]，单位：px。示例值：`0`
    #[builder(into)]
    pub height: Option<u64>,
    /// 填充方式，可选值：stretch、black、white、gauss。默认值：black。示例值：`stretch`
    #[builder(into)]
    pub fill_type: Option<String>,
    /// 视频恒定码率控制因子，取值范围为[1, 51]。示例值：`23`
    #[builder(into)]
    pub vcrf: Option<u64>,
    /// 关键帧 I 帧之间的间隔，取值范围：0 和 [1, 100000]，单位：帧数。示例值：`25`
    #[builder(into)]
    pub gop: Option<u64>,
    /// Gop数值单位。枚举值：frame、second。默认值：frame。示例值：`frame`
    #[builder(into)]
    pub gop_unit: Option<String>,
    /// 当原始视频为 HDR 时，转码输出是否依然保持 HDR。取值范围：ON、OFF。默认值：OFF。示例值：`ON`
    #[serde(rename = "PreserveHDRSwitch")]
    #[builder(into)]
    pub preserve_hdr_switch: Option<String>,
    /// 编码标签，仅当视频流的编码格式为 H.265 编码时有效，可选值：hvc1、hev1。默认值：hvc1。示例值：`hev1`
    #[builder(into)]
    pub codec_tag: Option<String>,
    /// 码率控制模式。枚举值：VBR、ABR、CBR、VCRF。默认值：VBR。示例值：`VBR`
    #[builder(into)]
    pub mode: Option<String>,
    /// 参考帧之间的B帧数，默认为自动。取值范围：[0, 16]。示例值：`0`
    #[builder(into)]
    pub bframes: Option<u64>,
    /// 分片平均时长。0或不填表示自动。取值范围：[0, 10]，单位：秒。示例值：`5`
    #[builder(into)]
    pub hls_time: Option<u64>,
    /// 视频编码标准中对允许使用哪些编码工具或特性的一组预定义组合。枚举值：baseline、main、high、default。默认值：default。示例值：`baseline`
    #[builder(into)]
    pub video_profile: Option<String>,
}

/// 音频流配置参数
///
/// 被如下接口引用：CreateAdaptiveDynamicStreamingTemplate, CreateTranscodeTemplate, DescribeTranscodeTemplates, ModifyAdaptiveDynamicStreamingTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioTemplateInfo {
    /// 音频流的编码格式。示例值：`libmp3lame`
    #[builder(into)]
    pub codec: Option<String>,
    /// 音频流的码率，取值范围：0 和 [26, 256]，单位：kbps。当取值为 0，表示由云点播自动设置码率。示例值：`0`
    #[builder(into)]
    pub bitrate: Option<u64>,
    /// 音频流的采样率，可选值：16000、32000、44100、48000，单位：Hz。示例值：`16000`
    #[builder(into)]
    pub sample_rate: Option<u64>,
    /// 音频通道，可选值：1、2、6、0。默认值：2。示例值：`1`
    #[builder(into)]
    pub audio_channel: Option<u64>,
}

/// 极速高清参数配置。
///
/// 被如下接口引用：CreateAdaptiveDynamicStreamingTemplate, CreateTranscodeTemplate, DescribeTranscodeTemplates, ModifyAdaptiveDynamicStreamingTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TEHDConfig {
    /// 极速高清类型，可选值：TEHD-100、OFF。不填表示 OFF。示例值：`TEHD-100`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 视频码率上限，单位：kbps。当 Type 指定了极速高清类型时有效。不填或填 0 表示由云点播自动设置码率上限。示例值：`0`
    #[builder(into)]
    pub max_video_bitrate: Option<u64>,
}

/// 大模型增强配置。
///
/// 被如下接口引用：CreateTranscodeTemplate, ModifyTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiffusionEnhanceInfo {
    /// 大模型增强开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 强度类型，仅当大模型增强控制开关为 ON 时有效，可选值：weak、normal、strong。默认值：normal。示例值：`strong`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 插帧帧率配置。
///
/// 被如下接口引用：CreateTranscodeTemplate, ModifyTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FrameRateWithDenInfo {
    /// 插帧帧率配置控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 帧率分子，取值范围：非负数，除以分母后小于100，单位：Hz。默认值 0。示例值：`0`
    #[builder(into)]
    pub fps_num: Option<u64>,
    /// 帧率分母，取值范围：大于等于1。默认值 1。示例值：`1`
    #[builder(into)]
    pub fps_den: Option<u64>,
}

/// 音频分离配置。
///
/// 被如下接口引用：CreateTranscodeTemplate, ModifyTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioSeparateInfo {
    /// 音频分离控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 场景类型，可选值：normal、music。默认值：normal。示例值：`normal`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 输出音轨，可选值：vocal、background。默认值：vocal。示例值：`vocal`
    #[builder(into)]
    pub track: Option<String>,
}

/// 音量均衡配置。
///
/// 被如下接口引用：CreateTranscodeTemplate, ModifyTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioVolumeBalanceInfo {
    /// 音量均衡控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 类型，可选值：loudNorm、gainControl。默认值：loudNorm。示例值：`gainControl`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 音频美化配置。
///
/// 被如下接口引用：CreateTranscodeTemplate, ModifyTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioBeautifyInfo {
    /// 音频美化控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 类型，可多选，可选值：declick、deesser。默认值：declick。示例值：`["declick"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub types: Vec<String>,
}

/// 视频增强配置。
///
/// 被如下接口引用：CreateTranscodeTemplate, ModifyTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoEnhanceConfig {
    /// 增强场景配置。填空字符串代表不使用增强场景。示例值：`common`
    #[builder(into)]
    pub enhance_scenario_type: Option<String>,
    /// 超分配置。注意：此字段可能返回 null，表示取不到有效值。
    pub super_resolution: Option<SuperResolutionInfo>,
    /// HDR配置。注意：此字段可能返回 null，表示取不到有效值。
    pub hdr: Option<HDRInfo>,
    /// 视频降噪配置。注意：此字段可能返回 null，表示取不到有效值。
    pub denoise: Option<VideoDenoiseInfo>,
    /// 综合增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub image_quality_enhance: Option<ImageQualityEnhanceInfo>,
    /// 色彩增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub color_enhance: Option<ColorEnhanceInfo>,
    /// 低光照增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub low_light_enhance: Option<LowLightEnhanceInfo>,
    /// 去划痕配置。注意：此字段可能返回 null，表示取不到有效值。
    pub scratch_repair: Option<ScratchRepairInfo>,
    /// 去伪影（毛刺）配置。注意：此字段可能返回 null，表示取不到有效值。
    pub artifact_repair: Option<ArtifactRepairInfo>,
    /// 大模型增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub diffusion_enhance: Option<DiffusionEnhanceInfo>,
    /// 插帧帧率配置，支持分数。注意：此字段可能返回 null，表示取不到有效值。
    pub frame_rate_with_den: Option<FrameRateWithDenInfo>,
}

/// 音频增强配置。
///
/// 被如下接口引用：CreateTranscodeTemplate, ModifyTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioEnhanceConfig {
    /// 音频降噪配置。注意：此字段可能返回 null，表示取不到有效值。
    pub denoise: Option<AudioDenoiseInfo>,
    /// 音频分离配置。注意：此字段可能返回 null，表示取不到有效值。
    pub separate: Option<AudioSeparateInfo>,
    /// 音量均衡配置。注意：此字段可能返回 null，表示取不到有效值。
    pub volume_balance: Option<AudioVolumeBalanceInfo>,
    /// 音量美化配置。注意：此字段可能返回 null，表示取不到有效值。
    pub beautify: Option<AudioBeautifyInfo>,
}

/// 音视频增强配置
///
/// 被如下接口引用：CreateAdaptiveDynamicStreamingTemplate, CreateTranscodeTemplate, DescribeTranscodeTemplates, ModifyAdaptiveDynamicStreamingTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EnhanceConfig {
    /// 视频增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub video_enhance: Option<VideoEnhanceConfig>,
    /// 音频增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub audio_enhance: Option<AudioEnhanceConfig>,
}

/// 音视频增强配置
///
/// 被如下接口引用：ModifyTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EnhanceConfigForUpdate {
    /// 视频增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub video_enhance: Option<VideoEnhanceConfig>,
    /// 音频增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub audio_enhance: Option<AudioEnhanceConfig>,
}

/// 转码模板详情
///
/// 被如下接口引用：DescribeTranscodeTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TranscodeTemplate {
    /// 转码模板唯一标识。示例值：`101`
    pub definition: Option<String>,
    /// 封装格式，取值：mp4、flv、hls、mp3、flac、ogg。示例值：`hls`
    pub container: Option<String>,
    /// 转码模板名称。示例值：`TestTemplate`
    pub name: Option<String>,
    /// 模板描述信息。示例值：`测试模板`
    pub comment: Option<String>,
    /// 模板类型，取值：Preset、Custom。示例值：`Preset`
    pub r#type: Option<String>,
    /// 是否去除视频数据，取值：0（保留）、1（去除）。示例值：`0`
    pub remove_video: Option<u64>,
    /// 是否去除音频数据，取值：0（保留）、1（去除）。示例值：`0`
    pub remove_audio: Option<u64>,
    /// 视频流配置参数，仅当 RemoveVideo 为 0，该字段有效。
    pub video_template: Option<VideoTemplateInfo>,
    /// 音频流配置参数，仅当 RemoveAudio 为 0，该字段有效。
    pub audio_template: Option<AudioTemplateInfo>,
    /// 极速高清转码参数。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(rename = "TEHDConfig")]
    pub tehd_config: Option<TEHDConfig>,
    /// 音视频增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub enhance_config: Option<EnhanceConfig>,
    /// 封装格式过滤条件，可选值：Video、PureAudio。示例值：`Video`
    pub container_type: Option<String>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2020-09-07T00:00:00+08:00`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2020-09-07T00:00:00+08:00`
    pub update_time: Option<String>,
    /// 切片类型，仅当 Container 为 hls 时有效。示例值：`ts`
    pub segment_type: Option<String>,
    /// 扩展参数。示例值：`{"test":"test"}`
    pub std_ext_info: Option<String>,
}

/// 图片水印模板输入参数
///
/// 被如下接口引用：CreateWatermarkTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageWatermarkInput {
    /// 水印图片 Base64 编码后的字符串。支持 jpeg、png、gif 图片格式。示例值：`xxx234`
    #[builder(into)]
    pub image_content: Option<String>,
    /// 水印的宽度。支持 %、px 两种格式。默认值：10%。示例值：`10%`
    #[builder(into)]
    pub width: Option<String>,
    /// 水印的高度。支持 %、px 两种格式。默认值：0px。示例值：`10%`
    #[builder(into)]
    pub height: Option<String>,
    /// 水印重复类型。取值范围：once、repeat_last_frame、repeat。示例值：`once`
    #[builder(into)]
    pub repeat_type: Option<String>,
    /// 图片透明度，取值范围：[0, 100]。默认值：0。示例值：`0`
    #[builder(into)]
    pub transparency: Option<u64>,
}

/// 图片水印模板输入参数
///
/// 被如下接口引用：ModifyWatermarkTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageWatermarkInputForUpdate {
    /// 水印图片 Base64 编码后的字符串。支持 jpeg、png 图片格式。示例值：`12ab`
    #[builder(into)]
    pub image_content: Option<String>,
    /// 水印的宽度。支持 %、px 两种格式。示例值：`10px`
    #[builder(into)]
    pub width: Option<String>,
    /// 水印的高度。支持 %、px 两种格式。示例值：`10px`
    #[builder(into)]
    pub height: Option<String>,
    /// 水印重复类型。取值范围：once、repeat_last_frame、repeat。示例值：`once`
    #[builder(into)]
    pub repeat_type: Option<String>,
    /// 图片透明度，取值范围：[0, 100]。示例值：`0`
    #[builder(into)]
    pub transparency: Option<u64>,
}

/// 图片水印模板
///
/// 被如下接口引用：DescribeWatermarkTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageWatermarkTemplate {
    /// 水印图片地址。示例值：`http://xxx/xxx.png`
    pub image_url: Option<String>,
    /// 水印的宽度。支持 %、px 两种格式。示例值：`10px`
    pub width: Option<String>,
    /// 水印的高度。支持 %、px 两种格式。示例值：`10px`
    pub height: Option<String>,
    /// 水印重复类型。取值范围：once、repeat_last_frame、repeat。示例值：`once`
    pub repeat_type: Option<String>,
    /// 图片透明度，取值范围：[0, 100]。示例值：`0`
    pub transparency: Option<u64>,
}

/// 文字水印模板
///
/// 被如下接口引用：CreateWatermarkTemplate, DescribeWatermarkTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TextWatermarkTemplateInput {
    /// 字体类型，目前可以支持两种：simkai.ttf、arial.ttf。示例值：`simkai.ttf`
    #[builder(into)]
    pub font_type: Option<String>,
    /// 字体大小，格式：Npx，N 为数值。示例值：`10px`
    #[builder(into)]
    pub font_size: Option<String>,
    /// 字体颜色，格式：0xRRGGBB，默认值：0xFFFFFF（白色）。示例值：`0xFFFFFF`
    #[builder(into)]
    pub font_color: Option<String>,
    /// 文字透明度，取值范围：(0, 1]。默认值：1。示例值：`1`
    #[builder(into)]
    pub font_alpha: Option<f64>,
}

/// 文字水印模板（修改）
///
/// 被如下接口引用：ModifyWatermarkTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TextWatermarkTemplateInputForUpdate {
    /// 字体类型，目前可以支持两种：simkai.ttf、arial.ttf。示例值：`simkai.ttf`
    #[builder(into)]
    pub font_type: Option<String>,
    /// 字体大小，格式：Npx，N 为数值。示例值：`10px`
    #[builder(into)]
    pub font_size: Option<String>,
    /// 字体颜色，格式：0xRRGGBB，默认值：0xFFFFFF（白色）。示例值：`0xFFFFFF`
    #[builder(into)]
    pub font_color: Option<String>,
    /// 文字透明度，取值范围：(0, 1]。示例值：`1`
    #[builder(into)]
    pub font_alpha: Option<f64>,
}

/// SVG水印模板输入参数
///
/// 被如下接口引用：CreateWatermarkTemplate, DescribeWatermarkTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SvgWatermarkInput {
    /// 水印的宽度，支持 px，%，W%，H%，S%，L% 六种格式。默认值为 10W%。示例值：`10%`
    #[builder(into)]
    pub width: Option<String>,
    /// 水印的高度，支持 px，W%，H%，S%，L% 六种格式。默认值为 0px。示例值：`10%`
    #[builder(into)]
    pub height: Option<String>,
}

/// SVG水印模板输入参数
///
/// 被如下接口引用：ModifyWatermarkTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SvgWatermarkInputForUpdate {
    /// 水印的宽度，支持 px，%，W%，H%，S%，L% 六种格式。默认值为 10W%。示例值：`100px`
    #[builder(into)]
    pub width: Option<String>,
    /// 水印的高度，支持 px，%，W%，H%，S%，L% 六种格式。默认值为 0px。示例值：`50px`
    #[builder(into)]
    pub height: Option<String>,
}

/// 水印模板详情
///
/// 被如下接口引用：DescribeWatermarkTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WatermarkTemplate {
    /// 水印模板唯一标识。示例值：`10001`
    pub definition: Option<u64>,
    /// 水印类型，取值：image、text。示例值：`image`
    pub r#type: Option<String>,
    /// 水印模板名称。示例值：`MyWatermarkTemplate`
    pub name: Option<String>,
    /// 模板描述信息。示例值：`my watermark template`
    pub comment: Option<String>,
    /// 水印图片原点距离视频图像原点的水平位置。示例值：`10%`
    pub x_pos: Option<String>,
    /// 水印图片原点距离视频图像原点的垂直位置。示例值：`10%`
    pub y_pos: Option<String>,
    /// 图片水印模板，仅当 Type 为 image，该字段有效。注意：此字段可能返回 null，表示取不到有效值。
    pub image_template: Option<ImageWatermarkTemplate>,
    /// 文字水印模板，仅当 Type 为 text，该字段有效。注意：此字段可能返回 null，表示取不到有效值。
    pub text_template: Option<TextWatermarkTemplateInput>,
    /// SVG 水印模板，当 Type 为 svg，该字段有效。注意：此字段可能返回 null，表示取不到有效值。
    pub svg_template: Option<SvgWatermarkInput>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2020-12-20T19:51:23+08:00`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2020-12-20T19:51:23+08:00`
    pub update_time: Option<String>,
    /// 原点位置，可选值：topLeft、topRight、bottomLeft、bottomRight。示例值：`topLeft`
    pub coordinate_origin: Option<String>,
}

/// 指定时间点截图模板详情
///
/// 被如下接口引用：DescribeSnapshotByTimeOffsetTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SnapshotByTimeOffsetTemplate {
    /// 指定时间点截图模板唯一标识。示例值：`10`
    pub definition: Option<u64>,
    /// 模板类型，取值范围：Preset、Custom。示例值：`Custom`
    pub r#type: Option<String>,
    /// 指定时间点截图模板名称。示例值：`MyTemplate`
    pub name: Option<String>,
    /// 模板描述信息。示例值：`MyTemplate`
    pub comment: Option<String>,
    /// 截图宽度（或长边）的最大值，取值范围：0 和 [128, 4096]，单位：px。示例值：`1920`
    pub width: Option<u64>,
    /// 截图高度（或短边）的最大值，取值范围：0 和 [128, 4096]，单位：px。示例值：`1080`
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    pub resolution_adaptive: Option<String>,
    /// 图片格式。示例值：`jpg`
    pub format: Option<String>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub update_time: Option<String>,
    /// 填充方式，可选值：stretch、black、white、gauss。默认值：black。示例值：`black`
    pub fill_type: Option<String>,
}

/// 采样截图模板详情
///
/// 被如下接口引用：DescribeSampleSnapshotTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SampleSnapshotTemplate {
    /// 采样截图模板唯一标识。示例值：`10`
    pub definition: Option<u64>,
    /// 模板类型，取值范围：Preset、Custom。示例值：`Custom`
    pub r#type: Option<String>,
    /// 采样截图模板名称。示例值：`MyTemplate`
    pub name: Option<String>,
    /// 模板描述信息。示例值：`MyTemplate`
    pub comment: Option<String>,
    /// 截图宽度（或长边）的最大值，取值范围：0 和 [128, 4096]，单位：px。示例值：`1920`
    pub width: Option<u64>,
    /// 截图高度（或短边）的最大值，取值范围：0 和 [128, 4096]，单位：px。示例值：`1080`
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    pub resolution_adaptive: Option<String>,
    /// 图片格式。示例值：`jpg`
    pub format: Option<String>,
    /// 采样截图类型。示例值：`Time`
    pub sample_type: Option<String>,
    /// 采样间隔。示例值：`1`
    pub sample_interval: Option<u64>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub update_time: Option<String>,
    /// 填充方式，可选值：stretch、black、white、gauss。默认值：black。示例值：`black`
    pub fill_type: Option<String>,
}

/// 雪碧图模板详情
///
/// 被如下接口引用：DescribeImageSpriteTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageSpriteTemplate {
    /// 雪碧图模板唯一标识。示例值：`10000`
    pub definition: Option<u64>,
    /// 模板类型，取值范围：Preset、Custom。示例值：`Custom`
    pub r#type: Option<String>,
    /// 雪碧图模板名称。示例值：`截图`
    pub name: Option<String>,
    /// 雪碧图中小图的宽度（或长边）的最大值，取值范围：0 和 [128, 4096]，单位：px。示例值：`1080`
    pub width: Option<u64>,
    /// 雪碧图中小图的高度（或短边）的最大值，取值范围：0 和 [128, 4096]，单位：px。示例值：`1080`
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    pub resolution_adaptive: Option<String>,
    /// 采样类型。示例值：`Time`
    pub sample_type: Option<String>,
    /// 采样间隔。示例值：`10`
    pub sample_interval: Option<u64>,
    /// 雪碧图中小图的行数。示例值：`1`
    pub row_count: Option<u64>,
    /// 雪碧图中小图的列数。示例值：`1`
    pub column_count: Option<u64>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub update_time: Option<String>,
    /// 填充方式，可选值：stretch、black。默认值：black。示例值：`stretch`
    pub fill_type: Option<String>,
    /// 模板描述信息。示例值：`desc`
    pub comment: Option<String>,
    /// 图片格式。示例值：`jpg`
    pub format: Option<String>,
}

/// 转动图模板详情。
///
/// 被如下接口引用：DescribeAnimatedGraphicsTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AnimatedGraphicsTemplate {
    /// 转动图模板唯一标识。示例值：`10`
    pub definition: Option<u64>,
    /// 模板类型，取值范围：Preset、Custom。示例值：`Custom`
    pub r#type: Option<String>,
    /// 转动图模板名称。示例值：`AnimatedGraphicsTemplateName`
    pub name: Option<String>,
    /// 转动图模板描述信息。示例值：`Your Comment`
    pub comment: Option<String>,
    /// 动图宽度（或长边）的最大值，取值范围：0 和 [128, 4096]，单位：px。示例值：`128`
    pub width: Option<u64>,
    /// 动图高度（或短边）的最大值，取值范围：0 和 [128, 4096]，单位：px。示例值：`128`
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    pub resolution_adaptive: Option<String>,
    /// 动图格式。示例值：`gif`
    pub format: Option<String>,
    /// 帧率。示例值：`30`
    pub fps: Option<u64>,
    /// 图片质量。示例值：`75`
    pub quality: Option<f64>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2025-03-20T15:59:08Z`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2025-03-20T15:59:08Z`
    pub update_time: Option<String>,
}

/// 自适应转码流参数模板
///
/// 被如下接口引用：CreateAdaptiveDynamicStreamingTemplate, DescribeAdaptiveDynamicStreamingTemplates, ModifyAdaptiveDynamicStreamingTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdaptiveStreamTemplate {
    /// 视频参数信息。
    pub video: Option<VideoTemplateInfo>,
    /// 音频参数信息。
    pub audio: Option<AudioTemplateInfo>,
    /// 是否移除音频流，取值范围：0（否）、1（是）。示例值：`0`
    #[builder(into)]
    pub remove_audio: Option<u64>,
    /// 是否移除视频流，取值范围：0（否）、1（是）。示例值：`0`
    #[builder(into)]
    pub remove_video: Option<u64>,
    /// 极速高清转码参数。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(rename = "TEHDConfig")]
    pub tehd_config: Option<TEHDConfig>,
    /// 音视频增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub enhance_config: Option<EnhanceConfig>,
    /// 扩展参数。示例值：`{"test":"test"}`
    #[builder(into)]
    pub std_ext_info: Option<String>,
}

/// 转自适应码流模板详情
///
/// 被如下接口引用：DescribeAdaptiveDynamicStreamingTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdaptiveDynamicStreamingTemplate {
    /// 转自适应码流模板唯一标识。示例值：`20`
    pub definition: Option<u64>,
    /// 模板类型，取值范围：Preset、Custom。示例值：`Preset`
    pub r#type: Option<String>,
    /// 转自适应码流模板名称。示例值：`MyTemplateName`
    pub name: Option<String>,
    /// 转自适应码流模板描述信息。示例值：`comment`
    pub comment: Option<String>,
    /// 自适应转码格式，取值范围：HLS。示例值：`HLS`
    pub format: Option<String>,
    /// DRM 类型。如果取值为空字符串，代表不对视频做 DRM 保护。示例值：`SimpleAES`
    pub drm_type: Option<String>,
    /// DRM 的密钥提供商，取值范围：SDMC、VOD。默认值为 VOD。示例值：`SDMC`
    pub drm_key_provider: Option<String>,
    /// DRM的加密类型，取值范围：cbcs、cenc。示例值：`cenc`
    pub drm_encrypt_type: Option<String>,
    /// 自适应转码输入流参数信息，最多输入10路流。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub stream_infos: Vec<AdaptiveStreamTemplate>,
    /// 是否禁止视频低码率转高码率，取值范围：0（否）、1（是）。示例值：`0`
    pub disable_higher_video_bitrate: Option<u64>,
    /// 是否禁止视频分辨率转高分辨率，取值范围：0（否）、1（是）。示例值：`0`
    pub disable_higher_video_resolution: Option<u64>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub update_time: Option<String>,
    /// 切片类型。默认值：ts-segment。示例值：`mp4-mp4-segment`
    pub segment_type: Option<String>,
    /// 切片平均时长，单位：秒。默认值：6。示例值：`6`
    pub segment_duration: Option<u64>,
}

/// 智能分类任务控制参数
///
/// 被如下接口引用：CreateAIAnalysisTemplate, DescribeAIAnalysisTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClassificationConfigureInfo {
    /// 智能分类任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 智能分类任务控制参数
///
/// 被如下接口引用：ModifyAIAnalysisTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClassificationConfigureInfoForUpdate {
    /// 智能分类任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 智能标签任务控制参数
///
/// 被如下接口引用：CreateAIAnalysisTemplate, DescribeAIAnalysisTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TagConfigureInfo {
    /// 智能标签任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 智能标签任务控制参数
///
/// 被如下接口引用：ModifyAIAnalysisTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TagConfigureInfoForUpdate {
    /// 智能标签任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 智能封面任务控制参数
///
/// 被如下接口引用：CreateAIAnalysisTemplate, DescribeAIAnalysisTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CoverConfigureInfo {
    /// 智能封面任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 智能封面任务控制参数
///
/// 被如下接口引用：ModifyAIAnalysisTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CoverConfigureInfoForUpdate {
    /// 智能封面任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 智能按帧标签任务控制参数
///
/// 被如下接口引用：CreateAIAnalysisTemplate, DescribeAIAnalysisTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FrameTagConfigureInfo {
    /// 智能按帧标签任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 截帧间隔，单位为秒，当不填时，默认截帧间隔为 1 秒，最小值为 0.5 秒。示例值：`1`
    #[builder(into)]
    pub screenshot_interval: Option<f64>,
}

/// 智能按帧标签任务控制参数
///
/// 被如下接口引用：ModifyAIAnalysisTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FrameTagConfigureInfoForUpdate {
    /// 智能按帧标签任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 截帧间隔，单位为秒，最小值为 0.5 秒。示例值：`1`
    #[builder(into)]
    pub screenshot_interval: Option<f64>,
}

/// 智能精彩片段任务控制参数
///
/// 被如下接口引用：CreateAIAnalysisTemplate, DescribeAIAnalysisTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HighlightsConfigureInfo {
    /// 智能精彩片段任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 智能精彩片段任务控制参数
///
/// 被如下接口引用：ModifyAIAnalysisTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HighlightsConfigureInfoForUpdate {
    /// 智能精彩片段任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// AI 智能分析模板详情
///
/// 被如下接口引用：DescribeAIAnalysisTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AIAnalysisTemplateItem {
    /// 智能分析模板唯一标识。示例值：`10`
    pub definition: Option<u64>,
    /// 智能分析模板名称。示例值：`MyTemplate`
    pub name: Option<String>,
    /// 智能分析模板描述信息。示例值：`This is MyTemplate.`
    pub comment: Option<String>,
    /// 智能分类任务控制参数。
    pub classification_configure: Option<ClassificationConfigureInfo>,
    /// 智能标签任务控制参数。
    pub tag_configure: Option<TagConfigureInfo>,
    /// 智能封面任务控制参数。
    pub cover_configure: Option<CoverConfigureInfo>,
    /// 智能按帧标签任务控制参数。
    pub frame_tag_configure: Option<FrameTagConfigureInfo>,
    /// 智能精彩集锦任务控制参数。
    pub highlight_configure: Option<HighlightsConfigureInfo>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2025-03-25T10:00:00Z`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2025-03-25T10:00:00Z`
    pub update_time: Option<String>,
}

/// 视频片头片尾识别任务控制参数
///
/// 被如下接口引用：CreateAIRecognitionTemplate, DescribeAIRecognitionTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HeadTailConfigureInfo {
    /// 视频片头片尾识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频片头片尾识别任务控制参数
///
/// 被如下接口引用：ModifyAIRecognitionTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HeadTailConfigureInfoForUpdate {
    /// 视频片头片尾识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频拆条任务识别控制参数
///
/// 被如下接口引用：CreateAIRecognitionTemplate, DescribeAIRecognitionTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SegmentConfigureInfo {
    /// 视频拆条识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频拆条识别任务控制参数
///
/// 被如下接口引用：ModifyAIRecognitionTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SegmentConfigureInfoForUpdate {
    /// 视频拆条识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 人脸识别任务控制参数
///
/// 被如下接口引用：CreateAIRecognitionTemplate, DescribeAIRecognitionTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FaceConfigureInfo {
    /// 人脸识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 人脸识别过滤分数，取值范围：0 - 100。默认 95 分。示例值：`0`
    #[builder(into)]
    pub score: Option<f64>,
    /// 默认人物过滤标签。示例值：`["entertainment"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub default_library_label_set: Vec<String>,
    /// 用户自定义人物过滤标签。示例值：`["label1", "label2"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub user_define_library_label_set: Vec<String>,
    /// 人物库选择，可选值：Default、UserDefine、All。默认值：All。示例值：`Default`
    #[builder(into)]
    pub face_library: Option<String>,
}

/// 人脸识别任务控制参数
///
/// 被如下接口引用：ModifyAIRecognitionTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FaceConfigureInfoForUpdate {
    /// 人脸识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 人脸识别过滤分数，取值范围：0-100。示例值：`0`
    #[builder(into)]
    pub score: Option<f64>,
    /// 默认人物过滤标签。示例值：`["entertainment"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub default_library_label_set: Vec<String>,
    /// 用户自定义人物过滤标签。示例值：`["label1", "label2"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub user_define_library_label_set: Vec<String>,
    /// 人物库选择，可选值：Default、UserDefine、All。示例值：`Default`
    #[builder(into)]
    pub face_library: Option<String>,
}

/// 文本全文本识别任务控制参数
///
/// 被如下接口引用：CreateAIRecognitionTemplate, DescribeAIRecognitionTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OcrFullTextConfigureInfo {
    /// 文本全文识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 文本全文识别任务控制参数
///
/// 被如下接口引用：ModifyAIRecognitionTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OcrFullTextConfigureInfoForUpdate {
    /// 文本全文识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 文本关键词识别控制参数。
///
/// 被如下接口引用：CreateAIRecognitionTemplate, DescribeAIRecognitionTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OcrWordsConfigureInfo {
    /// 文本关键词识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 关键词过滤标签。示例值：`["人工智能"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub label_set: Vec<String>,
}

/// 文本关键词识别控制参数。
///
/// 被如下接口引用：ModifyAIRecognitionTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OcrWordsConfigureInfoForUpdate {
    /// 文本关键词识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 关键词过滤标签。示例值：`["人工智能"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub label_set: Vec<String>,
}

/// 字幕格式列表操作。
///
/// 被如下接口引用：ModifyAIRecognitionTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubtitleFormatsOperation {
    /// 操作类型，取值范围：add、delete、reset。示例值：`add`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 字幕格式列表，取值范围：vtt、srt。示例值：`["vtt", "srt"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub formats: Vec<String>,
}

/// 语音全文识别任务控制参数。
///
/// 被如下接口引用：CreateAIRecognitionTemplate, DescribeAIRecognitionTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AsrFullTextConfigureInfo {
    /// 语音全文识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 生成的字幕文件格式列表，可选值：vtt、srt。示例值：`["vtt"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub subtitle_formats: Vec<String>,
    /// 媒体源语言，取值范围：zh、en、ja、zh-ca。示例值：`zh`
    #[builder(into)]
    pub src_language: Option<String>,
    /// 指定字幕名称，长度限制：64 个字符。示例值：`subtitle name`
    #[builder(into)]
    pub subtitle_name: Option<String>,
}

/// 语音全文识别任务控制参数
///
/// 被如下接口引用：ModifyAIRecognitionTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AsrFullTextConfigureInfoForUpdate {
    /// 语音全文识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 字幕格式列表操作信息。
    pub subtitle_formats_operation: Option<SubtitleFormatsOperation>,
    /// 媒体源语言，取值范围：zh、en、ja、zh-ca。示例值：`zh`
    #[builder(into)]
    pub src_language: Option<String>,
    /// 指定字幕名称，长度限制：64 个字符。示例值：`test2`
    #[builder(into)]
    pub subtitle_name: Option<String>,
}

/// 语音关键词识别控制参数。
///
/// 被如下接口引用：CreateAIRecognitionTemplate, DescribeAIRecognitionTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AsrWordsConfigureInfo {
    /// 语音关键词识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 关键词过滤标签。示例值：`["keyword"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub label_set: Vec<String>,
}

/// 语音关键词识别控制参数。
///
/// 被如下接口引用：ModifyAIRecognitionTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AsrWordsConfigureInfoForUpdate {
    /// 语音关键词识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 关键词过滤标签。示例值：`["keyword"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub label_set: Vec<String>,
}

/// 语音翻译识别任务控制参数
///
/// 被如下接口引用：CreateAIRecognitionTemplate, DescribeAIRecognitionTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AsrTranslateConfigureInfo {
    /// 语音翻译识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 媒体源语言，当 Switch 为 ON 时，此参数必填。示例值：`zh`
    #[builder(into)]
    pub src_language: Option<String>,
    /// 翻译目标语言，当 Switch 为 ON 时，此参数有效。示例值：`en`
    #[builder(into)]
    pub dst_language: Option<String>,
    /// 生成的字幕文件格式列表，可选值：vtt、srt。示例值：`["vtt"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub subtitle_formats: Vec<String>,
    /// 指定字幕名称，长度限制：64 个字符。示例值：`subtitle name`
    #[builder(into)]
    pub subtitle_name: Option<String>,
}

/// 语音翻译识别控制参数
///
/// 被如下接口引用：ModifyAIRecognitionTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AsrTranslateConfigureInfoForUpdate {
    /// 语音翻译识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 媒体源语言。示例值：`zh`
    #[builder(into)]
    pub src_language: Option<String>,
    /// 翻译目标语言。示例值：`en`
    #[builder(into)]
    pub dst_language: Option<String>,
    /// 字幕格式列表操作信息。
    pub subtitle_formats_operation: Option<SubtitleFormatsOperation>,
    /// 指定字幕名称，长度限制：64 个字符。示例值：`test2`
    #[builder(into)]
    pub subtitle_name: Option<String>,
}

/// 物体识别任务控制参数
///
/// 被如下接口引用：CreateAIRecognitionTemplate, DescribeAIRecognitionTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ObjectConfigureInfo {
    /// 物体识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 物体库选择，可选值：Default、UserDefine、All。默认值：All。示例值：`Default`
    #[builder(into)]
    pub object_library: Option<String>,
}

/// 物体识别任务控制参数
///
/// 被如下接口引用：ModifyAIRecognitionTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ObjectConfigureInfoForUpdate {
    /// 物体识别任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 物体库选择，可选值：Default、UserDefine、All。示例值：`Default`
    #[builder(into)]
    pub object_library: Option<String>,
}

/// 视频内容识别模板详情
///
/// 被如下接口引用：DescribeAIRecognitionTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AIRecognitionTemplateItem {
    /// 视频内容识别模板唯一标识。示例值：`10`
    pub definition: Option<u64>,
    /// 视频内容识别模板名称。示例值：`MyTemplate`
    pub name: Option<String>,
    /// 视频内容识别模板描述信息。示例值：`This is MyTemplate.`
    pub comment: Option<String>,
    /// 模板类型，取值：Preset、Custom。示例值：`Preset`
    pub r#type: Option<String>,
    /// 头尾识别控制参数。
    pub head_tail_configure: Option<HeadTailConfigureInfo>,
    /// 拆条识别控制参数。
    pub segment_configure: Option<SegmentConfigureInfo>,
    /// 人脸识别控制参数。
    pub face_configure: Option<FaceConfigureInfo>,
    /// 文本全文识别控制参数。
    pub ocr_full_text_configure: Option<OcrFullTextConfigureInfo>,
    /// 文本关键词识别控制参数。
    pub ocr_words_configure: Option<OcrWordsConfigureInfo>,
    /// 语音全文识别控制参数。
    pub asr_full_text_configure: Option<AsrFullTextConfigureInfo>,
    /// 语音关键词识别控制参数。
    pub asr_words_configure: Option<AsrWordsConfigureInfo>,
    /// 语音翻译识别控制参数。
    pub asr_translate_configure: Option<AsrTranslateConfigureInfo>,
    /// 物体识别控制参数。
    pub object_configure: Option<ObjectConfigureInfo>,
    /// 截图时间间隔，单位：秒。示例值：`1.0`
    pub screenshot_interval: Option<f64>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2025-03-25T10:00:00Z`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2025-03-25T10:00:00Z`
    pub update_time: Option<String>,
}

/// 审核模板详情
///
/// 被如下接口引用：DescribeReviewTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewTemplate {
    /// 审核模板唯一标签。示例值：`10`
    pub definition: Option<u64>,
    /// 模板名称。示例值：`myTemplate`
    pub name: Option<String>,
    /// 模板描述信息。示例值：`myTemplate`
    pub comment: Option<String>,
    /// 模板类型，可选值：Preset、Custom。示例值：`Custom`
    pub r#type: Option<String>,
    /// 需要返回的违规标签列表。示例值：`["Porn"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub labels: Vec<String>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2019-06-01T00:00:00+08:00`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2019-06-01T00:00:00+08:00`
    pub update_time: Option<String>,
}

/// 片头片尾模板详情
///
/// 被如下接口引用：DescribeHeadTailTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HeadTailTemplate {
    /// 片头片尾模板号。示例值：`10000`
    pub definition: Option<u64>,
    /// 模板名，最大支持 64 个字符。示例值：`模板名`
    pub name: Option<String>,
    /// 模板描述，最大支持 256 个字符。示例值：`模板描述`
    pub comment: Option<String>,
    /// 片头候选列表。示例值：`["123xxx90"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub head_candidate_set: Vec<String>,
    /// 片尾候选列表。示例值：`["123xxx89"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tail_candidate_set: Vec<String>,
    /// 填充方式，可选值：stretch、gauss、white、black。默认值：stretch。示例值：`black`
    pub fill_type: Option<String>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub update_time: Option<String>,
}

/// 图片缩放处理。
///
/// 被如下接口引用：CreateImageProcessingTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageScale {
    /// 图片缩放的操作类型。可选模式：WidthFirst、HeightFirst、LongEdgeFirst、ShortEdgeFirst、Force。示例值：`WidthFirst`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 输出图片的高度，单位为像素。当 Type 取值为 HeightFirst 或 Force 时此字段有效。示例值：`1`
    #[builder(into)]
    pub height: Option<u64>,
    /// 输出图片的宽度，单位为像素。当 Type 取值为 WidthFirst 或 Force 时此字段有效。示例值：`1`
    #[builder(into)]
    pub width: Option<u64>,
    /// 输出图片的长边长度，单位为像素。当 Type 取值为 LongEdgeFirst 时此字段有效。示例值：`1`
    #[builder(into)]
    pub long_edge: Option<u64>,
    /// 输出图片的短边长度，单位为像素。当 Type 取值为 ShortEdgeFirst 时此字段有效。示例值：`1`
    #[builder(into)]
    pub short_edge: Option<u64>,
}

/// 图片中心裁剪处理。
///
/// 被如下接口引用：CreateImageProcessingTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageCenterCut {
    /// 图片的裁剪模式，可选 Circle 和 Rectangle。示例值：`Circle`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 输出图片的宽度，单位为像素，当 Type 取值为 Rectangle 时有效。示例值：`12`
    #[builder(into)]
    pub width: Option<u64>,
    /// 输出图片的高度，单位为像素，当 Type 取值为 Rectangle 时有效。示例值：`12`
    #[builder(into)]
    pub height: Option<u64>,
    /// 输出图片的半径，单位为像素，当 Type 取值为 Circle 时有效。示例值：`12`
    #[builder(into)]
    pub radius: Option<u64>,
}

/// 图片模糊处理。
///
/// 被如下接口引用：CreateImageProcessingTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageBlur {
    /// 图片模糊的操作类型。可选模式有：Gaussian。示例值：`Gaussian`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 模糊半径，取值范围为1 - 50。当 Type 取值为 Gaussian 时此字段有效。示例值：`1`
    #[builder(into)]
    pub radius: Option<u64>,
    /// 正态分布的标准差，必须大于0。当 Type 取值为 Gaussian 时此字段有效。示例值：`1`
    #[builder(into)]
    pub sigma: Option<u64>,
}

/// 单个图片处理操作。
///
/// 被如下接口引用：CreateImageProcessingTemplate, DescribeImageProcessingTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageOperation {
    /// 图片处理类型。可选类型有：Scale、CenterCut、Blur。示例值：`Scale`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 图片缩略处理，仅当 Type 为 Scale 时有效。
    pub scale: Option<ImageScale>,
    /// 图片裁剪处理，仅当 Type 为 CenterCut 时有效。
    pub center_cut: Option<ImageCenterCut>,
    /// 图片模糊处理，仅当 Type 为 Blur 时有效。
    pub blur: Option<ImageBlur>,
}

/// 图片处理模板，最多支持三次操作。例如：裁剪-缩略-裁剪。
///
/// 被如下接口引用：DescribeImageProcessingTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageProcessingTemplate {
    /// 图片处理模板唯一标识。示例值：`20`
    pub definition: Option<u64>,
    /// 模板类型，取值范围：Preset、Custom。示例值：`Preset`
    pub r#type: Option<String>,
    /// 图片处理模板名称。示例值：`text`
    pub name: Option<String>,
    /// 模板描述信息。示例值：`text`
    pub comment: Option<String>,
    /// 图片处理操作数组，操作将以数组顺序执行。长度限制：3。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub operations: Vec<ImageOperation>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub create_time: Option<String>,
}

/// 视频画面抖动重影检测的控制参数。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct JitterConfigureInfo {
    /// 视频画面抖动重影检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面抖动重影检测的控制参数。
///
/// 被如下接口引用：ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct JitterConfigureInfoForUpdate {
    /// 视频画面抖动重影检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面模糊检测的控制参数。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BlurConfigureInfo {
    /// 视频画面模糊检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面模糊检测的控制参数。
///
/// 被如下接口引用：ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BlurConfigureInfoForUpdate {
    /// 视频画面模糊检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面低光、过曝检测的控制参数。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AbnormalLightingConfigureInfo {
    /// 视频画面低光、过曝检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面低光、过曝检测的控制参数。
///
/// 被如下接口引用：ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AbnormalLightingConfigureInfoForUpdate {
    /// 视频画面低光、过曝检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面花屏检测的控制参数。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CrashScreenConfigureInfo {
    /// 视频画面花屏检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面花屏检测的控制参数。
///
/// 被如下接口引用：ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CrashScreenConfigureInfoForUpdate {
    /// 视频画面花屏检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面黑边、白边、黑屏、白屏检测的控制参数。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BlackWhiteEdgeConfigureInfo {
    /// 视频画面黑边、白边、黑屏、白屏检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面黑边、白边、黑屏、白屏检测的控制参数。
///
/// 被如下接口引用：ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BlackWhiteEdgeConfigureInfoForUpdate {
    /// 视频画面黑边、白边、黑屏、白屏检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面噪点检测的控制参数。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NoiseConfigureInfo {
    /// 视频画面噪点检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面噪点检测的控制参数。
///
/// 被如下接口引用：ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NoiseConfigureInfoForUpdate {
    /// 视频画面噪点检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面马赛克检测的控制参数。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MosaicConfigureInfo {
    /// 视频画面马赛克检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面马赛克检测的控制参数。
///
/// 被如下接口引用：ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MosaicConfigureInfoForUpdate {
    /// 视频画面马赛克检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面二维码检测的控制参数。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QRCodeConfigureInfo {
    /// 视频画面二维码检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面二维码检测的控制参数。
///
/// 被如下接口引用：ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QRCodeConfigureInfoForUpdate {
    /// 视频画面二维码检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 音频（静音、低音、爆音）检测的控制参数。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VoiceConfigureInfo {
    /// 音频（静音、低音、爆音）检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 音频（静音、低音、爆音）检测的控制参数。
///
/// 被如下接口引用：ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VoiceConfigureInfoForUpdate {
    /// 音频（静音、低音、爆音）检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 视频画面质量评价的控制参数。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityEvaluationConfigureInfo {
    /// 视频画面质量评价检测开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 视频画面质量评价过滤阈值，结果只返回低于该值的时间段，默认值为 60。示例值：`60`
    #[builder(into)]
    pub score: Option<u64>,
}

/// 视频画面质量评价的控制参数。
///
/// 被如下接口引用：ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityEvaluationConfigureInfoForUpdate {
    /// 视频画面质量评价开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 视频画面质量评价过滤阈值，结果只返回低于该值的时间段。示例值：`60`
    #[builder(into)]
    pub score: Option<u64>,
}

/// 音画质检测的控制参数配置。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates, ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectConfig {
    /// 检测项名称。示例值：`QRCode`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 能力配置开关。枚举值：ON、OFF。默认值：ON。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 采样方式。枚举值：Time。示例值：`Time`
    #[builder(into)]
    pub sampling: Option<String>,
    /// 采样间隔时间，单位：毫秒。示例值：`1000`
    #[builder(into)]
    pub interval_time: Option<u64>,
    /// 异常持续时间，单位：毫秒。示例值：`1000`
    #[builder(into)]
    pub duration: Option<u64>,
    /// 检测项对应的阈值，不同检测项对应阈值不同。示例值：`80`
    #[builder(into)]
    pub threshold: Option<String>,
}

/// 音画质检测的时间抽检策略。
///
/// 被如下接口引用：CreateQualityInspectTemplate, ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectTimeSpotCheck {
    /// 每次循环检测的时长。取值范围：[10, 86400]，单位：秒。示例值：`10`
    #[builder(into)]
    pub check_duration: Option<u64>,
    /// 抽检间隔。取值范围：[10, 3600]，单位：秒。示例值：`10`
    #[builder(into)]
    pub check_interval: Option<u64>,
    /// 片头跳过时长。取值范围：[1, 1800]，单位：秒。示例值：`1`
    #[builder(into)]
    pub skip_duration: Option<u64>,
    /// 循环次数。取值范围：[0, 1000]。示例值：`1`
    #[builder(into)]
    pub circles_number: Option<u64>,
}

/// 音画质检测策略信息。
///
/// 被如下接口引用：CreateQualityInspectTemplate, DescribeQualityInspectTemplates, ModifyQualityInspectTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectStrategy {
    /// 策略类型。枚举值：TimeSpotCheck。示例值：`TimeSpotCheck`
    #[builder(into)]
    pub strategy_type: Option<String>,
    /// 根据时间的抽检策略参数，当 StrategyType 为 TimeSpotCheck 时有效。
    pub time_spot_check: Option<QualityInspectTimeSpotCheck>,
}

/// 音画质检测模板详情。
///
/// 被如下接口引用：DescribeQualityInspectTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectTemplateItem {
    /// 模板 ID。示例值：`10`
    pub definition: Option<u64>,
    /// 模板类型，可选值：Preset、Custom。示例值：`Custom`
    pub r#type: Option<String>,
    /// 模板名称。示例值：`MyQualityInspectTemplate`
    pub name: Option<String>,
    /// 模板描述。示例值：`my quality inspect template`
    pub comment: Option<String>,
    /// 音画质检测的配置参数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub configs: Vec<QualityInspectConfig>,
    /// 音画质检测的抽检策略。
    pub strategy: Option<QualityInspectStrategy>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub update_time: Option<String>,
    /// （不推荐，使用 Configs 替代）截帧间隔，单位为秒。示例值：`10`
    pub screenshot_interval: Option<f64>,
    /// （不推荐，使用 Configs 替代）视频画面抖动重影检测的控制参数。
    pub jitter_configure: Option<JitterConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面模糊检测的控制参数。
    pub blur_configure: Option<BlurConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面低光、过曝检测的控制参数。
    pub abnormal_lighting_configure: Option<AbnormalLightingConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面花屏检测的控制参数。
    pub crash_screen_configure: Option<CrashScreenConfigureInfo>,
    /// 视频画面黑边、白边、黑屏、白屏检测的控制参数。
    pub black_white_edge_configure: Option<BlackWhiteEdgeConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面噪点检测的控制参数。
    pub noise_configure: Option<NoiseConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面马赛克检测的控制参数。
    pub mosaic_configure: Option<MosaicConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面二维码检测的控制参数。
    #[serde(rename = "QRCodeConfigure")]
    pub qr_code_configure: Option<QRCodeConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面质量评价的控制参数。
    pub quality_evaluation_configure: Option<QualityEvaluationConfigureInfo>,
    /// （不推荐，使用 Configs 替代）音频（静音、低音、爆音）检测的控制参数。
    pub voice_configure: Option<VoiceConfigureInfo>,
}

/// 数字水印模板详情
///
/// 被如下接口引用：DescribeBlindWatermarkTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BlindWatermarkTemplate {
    /// 数字水印模板唯一标识。示例值：`10`
    pub definition: Option<u64>,
    /// 数字水印类型，可选值：blind-basic、blind-nagra。示例值：`blind-basic`
    pub r#type: Option<String>,
    /// 数字水印模板名称。示例值：`数字水印模板1`
    pub name: Option<String>,
    /// 数字水印模板文本内容，长度不超过64个字符。示例值：`水印文本内容`
    pub text_content: Option<String>,
    /// 数字水印模板描述信息。示例值：`数字水印模板`
    pub comment: Option<String>,
    /// 数字水印模板创建时间，使用 ISO 日期格式。示例值：`2025-08-01T18:00:00+08:00`
    pub create_time: Option<String>,
    /// 数字水印模板最后修改时间，使用 ISO 日期格式。示例值：`2025-08-01T18:00:00+08:00`
    pub update_time: Option<String>,
}

/// 大模型解析分段摘要解析配置
///
/// 被如下接口引用：CreateLLMComprehendTemplate, DescribeLLMComprehendTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LLMComprehendSummary {
    /// 分段摘要任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 扩展参数，其值为序列化的 json字符串。
    #[builder(into)]
    pub extended_parameter: Option<String>,
}

/// 大模型解析分段摘要解析配置
///
/// 被如下接口引用：ModifyLLMComprehendTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LLMComprehendSummaryForUpdate {
    /// 分段摘要任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 扩展参数，其值为序列化的 json字符串。
    #[builder(into)]
    pub extended_parameter: Option<String>,
}

/// 大模型解析文本转录解析配置
///
/// 被如下接口引用：CreateLLMComprehendTemplate, DescribeLLMComprehendTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LLMComprehendAsr {
    /// 文本转录任务开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 大模型解析文本转录解析配置
///
/// 被如下接口引用：ModifyLLMComprehendTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LLMComprehendAsrForUpdate {
    /// 文本转录任务开关，可选值：ON、OFF。示例值：`OFF`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 大模型解析人脸识别配置
///
/// 被如下接口引用：CreateLLMComprehendTemplate, DescribeLLMComprehendTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LLMComprehendFaceRecognition {
    /// 人脸识别任务开关。枚举值：ON、OFF。默认值：OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 人脸识别过滤分数，取值范围：[0, 100]。默认值：95。示例值：`95`
    #[builder(into)]
    pub score: Option<f64>,
    /// 默认人物过滤标签。示例值：`["entertainment"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub default_library_label_set: Vec<String>,
    /// 用户自定义人物过滤标签。示例值：`["my_library"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub user_define_library_label_set: Vec<String>,
    /// 人物库选择。枚举值：Default、UserDefine、All。默认值：All。示例值：`All`
    #[builder(into)]
    pub face_library: Option<String>,
}

/// 大模型解析人脸识别配置
///
/// 被如下接口引用：ModifyLLMComprehendTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LLMComprehendFaceRecognitionForUpdate {
    /// 人脸识别任务开关。枚举值：ON、OFF。默认值：OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 人脸识别过滤分数，取值范围：[0, 100]。示例值：`95`
    #[builder(into)]
    pub score: Option<f64>,
    /// 默认人物过滤标签。示例值：`["entertainment"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub default_library_label_set: Vec<String>,
    /// 用户自定义人物过滤标签。示例值：`["my_library"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub user_define_library_label_set: Vec<String>,
    /// 人物库选择。枚举值：Default、UserDefine、All。默认值：All。示例值：`All`
    #[builder(into)]
    pub face_library: Option<String>,
}

/// 大模型解析DNA解析配置
///
/// 被如下接口引用：CreateLLMComprehendTemplate, DescribeLLMComprehendTemplates, ModifyLLMComprehendTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LLMComprehendDNA {
    /// DNA解析任务开关。枚举值：ON、OFF。默认值：OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 大模型解析模板详情。
///
/// 被如下接口引用：DescribeLLMComprehendTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LLMComprehendTemplateItem {
    /// 大模型解析模板唯一标识。示例值：`100004`
    pub definition: Option<u64>,
    /// 大模型解析模板名称。示例值：`模板名称`
    pub name: Option<String>,
    /// 大模型解析模板描述信息。示例值：`模板描述`
    pub comment: Option<String>,
    /// 模板类型。枚举值：Preset、Custom。示例值：`Preset`
    pub r#type: Option<String>,
    /// 解析级别，可选值为：Audio、Video。示例值：`Video`
    pub level: Option<String>,
    /// 分段摘要解析配置。
    pub summary: Option<LLMComprehendSummary>,
    /// 文本转录解析配置。
    pub asr: Option<LLMComprehendAsr>,
    /// 人脸识别解析配置。
    pub face_recognition: Option<LLMComprehendFaceRecognition>,
    /// DNA解析配置。
    #[serde(rename = "DNA")]
    pub dna: Option<LLMComprehendDNA>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2026-02-09T09:42:33+08:00`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2026-02-09T09:34:09+08:00`
    pub update_time: Option<String>,
}

/// 图片异步处理模板详情。
///
/// 被如下接口引用：DescribeProcessImageAsyncTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageAsyncTemplateItem {
    /// 图片异步处理模板唯一标识。示例值：`10`
    pub definition: Option<u64>,
    /// 模板类型。示例值：`Custom`
    pub r#type: Option<String>,
    /// 图片异步处理模板名称。示例值：`MyTemplate`
    pub name: Option<String>,
    /// 图片异步处理模板描述信息。示例值：`This is MyTemplate.`
    pub comment: Option<String>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2025-03-25T10:00:00Z`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2025-03-25T10:00:00Z`
    pub update_time: Option<String>,
    /// 图片异步处理模板配置。
    pub process_image_configure: Option<ProcessImageAsyncTask>,
}

/// `CreateWatermarkTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33772>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateWatermarkTemplateRequest {
    /// 水印类型，可选值：image、text、svg。示例值：`image`
    #[builder(into)]
    pub r#type: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 水印模板名称，长度限制：64 个字符。示例值：`模板1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 原点位置，可选值：TopLeft、TopRight、BottomLeft、BottomRight。默认值：TopLeft。示例值：`TopLeft`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub coordinate_origin: Option<String>,
    /// 水印原点距离视频图像坐标原点的水平位置。支持 %、px 两种格式。默认值：0px。示例值：`10%`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub x_pos: Option<String>,
    /// 水印原点距离视频图像坐标原点的垂直位置。支持 %、px 两种格式。默认值：0px。示例值：`10%`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub y_pos: Option<String>,
    /// 图片水印模板，当 Type 为 image，该字段必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_template: Option<ImageWatermarkInput>,
    /// 文字水印模板，当 Type 为 text，该字段必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_template: Option<TextWatermarkTemplateInput>,
    /// SVG水印模板，当 Type 为 svg，该字段必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub svg_template: Option<SvgWatermarkInput>,
}

/// `CreateWatermarkTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33772>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateWatermarkTemplateResponse {
    /// 水印模板唯一标识。示例值：`1001`
    pub definition: Option<u64>,
    /// 水印图片地址，仅当 Type 为 image，该字段有效。
    pub image_url: Option<String>,
}

/// `CreateSnapshotByTimeOffsetTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37786>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSnapshotByTimeOffsetTemplateRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 指定时间点截图模板名称，长度限制：64 个字符。示例值：`指定时间点截图模板1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 截图宽度（或长边）的最大值，取值范围：0 和 [32, 4096]，单位：px。默认值：0。示例值：`540`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub width: Option<u64>,
    /// 截图高度（或短边）的最大值，取值范围：0 和 [32, 4096]，单位：px。默认值：0。示例值：`960`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 图片格式，取值为 jpg、png 和 webp。默认为 jpg。示例值：`jpg`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 填充方式，可选值：stretch、black、white、gauss。默认值：black。示例值：`black`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fill_type: Option<String>,
}

/// `CreateSnapshotByTimeOffsetTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37786>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSnapshotByTimeOffsetTemplateResponse {
    /// 时间点截图模板唯一标识。示例值：`1008`
    pub definition: Option<u64>,
}

/// `CreateSampleSnapshotTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37787>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSampleSnapshotTemplateRequest {
    /// 采样截图类型，取值：Percent、Time。示例值：`Percent`
    #[builder(into)]
    pub sample_type: String,
    /// 采样间隔。当 SampleType 为 Percent 时，指定采样间隔的百分比。当 SampleType 为 Time 时，指定采样间隔的时间，单位为秒。示例值：`10`
    pub sample_interval: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 采样截图模板名称，长度限制：64 个字符。示例值：`固定宽高截图`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 截图宽度（或长边）的最大值，取值范围：0 和 [32, 4096]，单位：px。默认值：0。示例值：`540`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub width: Option<u64>,
    /// 截图高度（或短边）的最大值，取值范围：0 和 [32, 4096]，单位：px。默认值：0。示例值：`960`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 图片格式，取值为 jpg、png 和 webp。默认为 jpg。示例值：`jpg`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 填充方式，可选值：stretch、black、white、gauss。默认值：black。示例值：`black`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fill_type: Option<String>,
}

/// `CreateSampleSnapshotTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37787>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSampleSnapshotTemplateResponse {
    /// 采样截图模板唯一标识。示例值：`1008`
    pub definition: Option<u64>,
}

/// `CreateImageSpriteTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37788>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateImageSpriteTemplateRequest {
    /// 采样类型，取值：Percent、Time。示例值：`Percent`
    #[builder(into)]
    pub sample_type: String,
    /// 采样间隔。当 SampleType 为 Percent 时，指定采样间隔的百分比。当 SampleType 为 Time 时，指定采样间隔的时间，单位为秒。示例值：`10`
    pub sample_interval: u64,
    /// 雪碧图中小图的行数。示例值：`5`
    pub row_count: u64,
    /// 雪碧图中小图的列数。示例值：`10`
    pub column_count: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 雪碧图模板名称，长度限制：64 个字符。示例值：`雪碧图模板1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 填充方式，可选值：stretch、black。默认值：black。示例值：`black`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fill_type: Option<String>,
    /// 雪碧图中小图的宽度（或长边）的最大值，取值范围：0 和 [128, 4096]，单位：px。默认值：0。示例值：`128`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub width: Option<u64>,
    /// 雪碧图中小图的高度（或短边）的最大值，取值范围：0 和 [128, 4096]，单位：px。默认值：0。示例值：`128`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 图片格式，取值：jpg、png、webp。默认值：jpg。示例值：`jpg`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
}

/// `CreateImageSpriteTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37788>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateImageSpriteTemplateResponse {
    /// 雪碧图模板唯一标识。示例值：`1008`
    pub definition: Option<u64>,
}

/// `CreateAnimatedGraphicsTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37789>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAnimatedGraphicsTemplateRequest {
    /// 帧率，取值范围：[1, 30]，单位：Hz。示例值：`30`
    pub fps: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 动图宽度（或长边）的最大值，取值范围：0 和 [128, 4096]，单位：px。默认值：0。示例值：`540`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub width: Option<u64>,
    /// 动图高度（或短边）的最大值，取值范围：0 和 [128, 4096]，单位：px。默认值：0。示例值：`960`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 动图格式，取值为 gif 和 webp。默认为 gif。示例值：`gif`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
    /// 图片质量，取值范围：[1, 100]，默认值为 75。示例值：`80`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub quality: Option<f64>,
    /// 转动图模板名称，长度限制：64 个字符。示例值：`TestTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
}

/// `CreateAnimatedGraphicsTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37789>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAnimatedGraphicsTemplateResponse {
    /// 转动图模板唯一标识。示例值：`1008`
    pub definition: Option<u64>,
}

/// `CreateAdaptiveDynamicStreamingTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43068>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAdaptiveDynamicStreamingTemplateRequest {
    /// 自适应转码格式，取值范围：HLS、MPEG-DASH。示例值：`HLS`
    #[builder(into)]
    pub format: String,
    /// 自适应转码输出子流参数信息，最多输出10路子流。
    pub stream_infos: Vec<AdaptiveStreamTemplate>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 模板名称，长度限制：64 个字符。示例值：`TestTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// DRM 方案类型，取值范围：SimpleAES、Widevine、FairPlay、Widevine+FairPlay。默认值为空字符串。示例值：`FairPlay`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub drm_type: Option<String>,
    /// DRM 的密钥提供商，取值范围：SDMC、VOD。默认为 VOD。示例值：`VOD`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub drm_key_provider: Option<String>,
    /// 加密方式，可选值：cbcs、cenc。示例值：`cenc`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub drm_encrypt_type: Option<String>,
    /// 是否禁止视频低码率转高码率，取值范围：0（否）、1（是）。默认为否。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_higher_video_bitrate: Option<u64>,
    /// 是否禁止视频分辨率转高分辨率，取值范围：0（否）、1（是）。默认为否。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_higher_video_resolution: Option<u64>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 分片类型。默认值：ts-segment。示例值：`ts`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_type: Option<String>,
    /// 切片时长。取值范围：[1, 10]，单位：秒。默认值：6。示例值：`5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_duration: Option<u64>,
}

/// `CreateAdaptiveDynamicStreamingTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43068>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAdaptiveDynamicStreamingTemplateResponse {
    /// 自适应转码模板唯一标识。示例值：`30018`
    pub definition: Option<u64>,
}

/// `CreateAIAnalysisTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34463>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAIAnalysisTemplateRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音视频内容分析模板名称，长度限制：64 个字符。示例值：`智能分析模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 音视频内容分析模板描述信息，长度限制：256 个字符。示例值：`模板1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 智能分类任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classification_configure: Option<ClassificationConfigureInfo>,
    /// 智能标签任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_configure: Option<TagConfigureInfo>,
    /// 智能封面任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_configure: Option<CoverConfigureInfo>,
    /// 智能按帧标签任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_tag_configure: Option<FrameTagConfigureInfo>,
    /// 智能精彩集锦任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlight_configure: Option<HighlightsConfigureInfo>,
}

/// `CreateAIAnalysisTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34463>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAIAnalysisTemplateResponse {
    /// 音视频内容分析模板唯一标识。示例值：`30`
    pub definition: Option<u64>,
}

/// `CreateAIRecognitionTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34791>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAIRecognitionTemplateRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音视频内容识别模板名称，长度限制：64 个字符。示例值：`视频片头片尾识别任务模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 音视频内容识别模板描述信息，长度限制：256 个字符。示例值：`模板1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 视频片头片尾识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_tail_configure: Option<HeadTailConfigureInfo>,
    /// 视频拆条识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_configure: Option<SegmentConfigureInfo>,
    /// 人脸识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_configure: Option<FaceConfigureInfo>,
    /// 文本全文识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocr_full_text_configure: Option<OcrFullTextConfigureInfo>,
    /// 文本关键词识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocr_words_configure: Option<OcrWordsConfigureInfo>,
    /// 语音全文识别控制参数。本参数已不再维护，推荐使用 AsrTranslateConfigure。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asr_full_text_configure: Option<AsrFullTextConfigureInfo>,
    /// 语音关键词识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asr_words_configure: Option<AsrWordsConfigureInfo>,
    /// 语音翻译识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asr_translate_configure: Option<AsrTranslateConfigureInfo>,
    /// 物体识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_configure: Option<ObjectConfigureInfo>,
    /// 截帧间隔，单位为秒。当不填时，默认截帧间隔为 1 秒，最小值为 0.5 秒。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub screenshot_interval: Option<f64>,
}

/// `CreateAIRecognitionTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34791>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAIRecognitionTemplateResponse {
    /// 音视频内容识别模板唯一标识。示例值：`30`
    pub definition: Option<u64>,
}

/// `CreateTranscodeTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateTranscodeTemplateRequest {
    /// 封装格式，可选值：mp4、flv、hls、mp3、flac、ogg、m4a、wav。示例值：`hls`
    #[builder(into)]
    pub container: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 转码模板名称，长度限制：64 个字符。示例值：`MyTranscodeTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`my transcode template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 是否去除视频数据，可选值：0（保留）、1（去除）。默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_video: Option<u64>,
    /// 是否去除音频数据，可选值：0（保留）、1（去除）。默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_audio: Option<u64>,
    /// 视频流配置参数，当 RemoveVideo 为 0，该字段必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_template: Option<VideoTemplateInfo>,
    /// 音频流配置参数，当 RemoveAudio 为 0，该字段必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_template: Option<AudioTemplateInfo>,
    /// 极速高清转码参数。
    #[serde(rename = "TEHDConfig", skip_serializing_if = "Option::is_none")]
    pub tehd_config: Option<TEHDConfig>,
    /// 音视频增强配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enhance_config: Option<EnhanceConfig>,
    /// 切片类型，当 Container 为 hls 时有效，可选值：ts、fmp4。默认值：ts。示例值：`ts`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_type: Option<String>,
    /// 扩展参数。示例值：`{"test":"test"}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub std_ext_info: Option<String>,
}

/// `CreateTranscodeTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateTranscodeTemplateResponse {
    /// 转码模板唯一标识。示例值：`1008`
    pub definition: Option<u64>,
}

/// `CreateReviewTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/84391>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateReviewTemplateRequest {
    /// 需要返回的违规标签列表，可选值为：Porn、Terror、Polity、Illegal、Abuse、Ad、Moan。示例值：`["Porn", "Terror"]`
    pub labels: Vec<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<String>,
    /// 审核模板名称，长度限制：64 个字符。示例值：`TestTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 审核模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
}

/// `CreateReviewTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/84391>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateReviewTemplateResponse {
    /// 审核模板唯一标识。示例值：`10`
    pub definition: Option<u64>,
}

/// `CreateHeadTailTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/55579>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateHeadTailTemplateRequest {
    /// 模板名，长度限制 64 个字符。示例值：`模板名1`
    #[builder(into)]
    pub name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`125000`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 模板描述信息，长度限制 256 个字符。示例值：`描述信息`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 片头候选列表，填写视频的 FileId。最多支持 5 个候选片头。示例值：`["333XXX123"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub head_candidate_set: Option<Vec<String>>,
    /// 片尾候选列表，填写视频的 FileId。最多支持 5 个候选片尾。示例值：`["1233XXX3122"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tail_candidate_set: Option<Vec<String>>,
    /// 填充方式，可选值：stretch、gauss、white、black。默认值：stretch。示例值：`black`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fill_type: Option<String>,
}

/// `CreateHeadTailTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/55579>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateHeadTailTemplateResponse {
    /// 片头片尾模板号。示例值：`10000`
    pub definition: Option<u64>,
}

/// `CreateImageProcessingTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/48901>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateImageProcessingTemplateRequest {
    /// 图片处理操作数组，操作将以其在数组中的顺序执行。长度限制：10。
    pub operations: Vec<ImageOperation>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 图片处理模板名称，长度限制：64 个字符。示例值：`MyCenterCut`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`MyCenterCut`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
}

/// `CreateImageProcessingTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/48901>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateImageProcessingTemplateResponse {
    /// 图片处理模板唯一标识。示例值：`1008`
    pub definition: Option<u64>,
}

/// `CreateQualityInspectTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94246>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateQualityInspectTemplateRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音画质检测模板名称。示例值：`TestTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 音画质检测模板描述。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 音画质检测配置参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub configs: Option<Vec<QualityInspectConfig>>,
    /// 音画质检测的抽检策略参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<QualityInspectStrategy>,
    /// （不推荐，使用 Configs 替代）截帧间隔，单位为秒，最小值为 1。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub screenshot_interval: Option<f64>,
    /// （不推荐，使用 Configs 替代）视频画面抖动重影检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_configure: Option<JitterConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面模糊检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blur_configure: Option<BlurConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面低光、过曝检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abnormal_lighting_configure: Option<AbnormalLightingConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面花屏检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crash_screen_configure: Option<CrashScreenConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面黑边、白边、黑屏、白屏检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub black_white_edge_configure: Option<BlackWhiteEdgeConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面噪点检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_configure: Option<NoiseConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面马赛克检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mosaic_configure: Option<MosaicConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面二维码检测的控制参数。
    #[serde(rename = "QRCodeConfigure", skip_serializing_if = "Option::is_none")]
    pub qr_code_configure: Option<QRCodeConfigureInfo>,
    /// （不推荐，使用 Configs 替代）音频（静音、低音、爆音）检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_configure: Option<VoiceConfigureInfo>,
    /// （不推荐，使用 Configs 替代）视频画面质量评价的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality_evaluation_configure: Option<QualityEvaluationConfigureInfo>,
}

/// `CreateQualityInspectTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94246>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateQualityInspectTemplateResponse {
    /// 音画质检测模板 ID。示例值：`10000`
    pub definition: Option<u64>,
}

/// `CreateBlindWatermarkTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128135>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateBlindWatermarkTemplateRequest {
    /// 数字水印类型，可选值：blind-basic、blind-nagra。示例值：`blind-basic`
    #[builder(into)]
    pub r#type: String,
    /// 数字水印文字内容，长度不超过64个字符。示例值：`数字水印文本`
    #[builder(into)]
    pub text_content: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 数字水印模板名称，长度限制：64 个字符。示例值：`数字水印模板1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 数字水印模板描述信息，长度限制：256 个字符。示例值：`数字水印模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
}

/// `CreateBlindWatermarkTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128135>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateBlindWatermarkTemplateResponse {
    /// 数字水印模板唯一标识。示例值：`20000`
    pub definition: Option<u64>,
}

/// `CreateLLMComprehendTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128363>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateLLMComprehendTemplateRequest {
    /// 解析级别，可选值为：Audio、Video。示例值：`Audio`
    #[builder(into)]
    pub level: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`220885`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 大模型解析模板名称，长度限制：64 个字符。示例值：`模板名称`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 大模型解析模板描述信息，长度限制：256 个字符。示例值：`模板描述`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 分段摘要解析配置。当前版本必须要打开分段摘要，才可以正常进行解析。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<LLMComprehendSummary>,
    /// 文本转录解析配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asr: Option<LLMComprehendAsr>,
    /// 人脸识别配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_recognition: Option<LLMComprehendFaceRecognition>,
    /// DNA解析配置。
    #[serde(rename = "DNA", skip_serializing_if = "Option::is_none")]
    pub dna: Option<LLMComprehendDNA>,
}

/// `CreateLLMComprehendTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128363>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateLLMComprehendTemplateResponse {
    /// 大模型理解模板的唯一标识。示例值：`100004`
    pub definition: Option<u64>,
}

/// `CreateProcessImageAsyncTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127862>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateProcessImageAsyncTemplateRequest {
    /// 图片异步处理任务配置。
    pub process_image_configure: ProcessImageAsyncTask,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 图片异步处理模板名称，长度限制：64 个字符。示例值：`智能分析模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 图片异步处理模板描述信息，长度限制：256 个字符。示例值：`模板1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
}

/// `CreateProcessImageAsyncTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127862>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateProcessImageAsyncTemplateResponse {
    /// 图片异步处理模板唯一标识。示例值：`30`
    pub definition: Option<u64>,
}

/// `ModifyWatermarkTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33766>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyWatermarkTemplateRequest {
    /// 水印模板唯一标识。示例值：`1001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 水印模板名称，长度限制：64 个字符。示例值：`MyWatermarkTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`my watermark template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 原点位置，可选值：TopLeft、TopRight、BottomLeft、BottomRight。示例值：`TopRight`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub coordinate_origin: Option<String>,
    /// 水印原点距离视频图像坐标原点的水平位置。支持 %、px 两种格式。示例值：`1%`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub x_pos: Option<String>,
    /// 水印原点距离视频图像坐标原点的垂直位置。支持 %、px 两种格式。示例值：`1%`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub y_pos: Option<String>,
    /// 图片水印模板，该字段仅对图片水印模板有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_template: Option<ImageWatermarkInputForUpdate>,
    /// 文字水印模板，该字段仅对文字水印模板有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_template: Option<TextWatermarkTemplateInputForUpdate>,
    /// SVG 水印模板，该字段仅对 SVG 水印模板有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub svg_template: Option<SvgWatermarkInputForUpdate>,
}

/// `ModifyWatermarkTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33766>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyWatermarkTemplateResponse {
    /// 图片水印地址，仅当 ImageTemplate.ImageContent 非空，该字段有值。
    pub image_url: Option<String>,
}

/// `ModifySnapshotByTimeOffsetTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37774>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySnapshotByTimeOffsetTemplateRequest {
    /// 指定时间点截图模板唯一标识。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 指定时间点截图模板名称，长度限制：64 个字符。示例值：`MyModifySnapshotByTimeOffsetTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 截图宽度（或长边）的最大值，取值范围：0 和 [32, 4096]，单位：px。默认值：0。示例值：`540`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub width: Option<u64>,
    /// 截图高度（或短边）的最大值，取值范围：0 和 [32, 4096]，单位：px。默认值：0。示例值：`960`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 图片格式，取值为 jpg、png 和 webp。默认为 jpg。示例值：`jpg`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`my modify snapshot by time offset template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 填充方式，可选值：stretch、black、white、gauss。默认值：black。示例值：`stretch`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fill_type: Option<String>,
}

/// `ModifySampleSnapshotTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37775>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySampleSnapshotTemplateRequest {
    /// 采样截图模板唯一标识。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 采样截图模板名称，长度限制：64 个字符。示例值：`MyModifySampleSnapshotTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 截图宽度（或长边）的最大值，取值范围：0 和 [32, 4096]，单位：px。默认值：0。示例值：`540`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub width: Option<u64>,
    /// 截图高度（或短边）的最大值，取值范围：0 和 [32, 4096]，单位：px。默认值：0。示例值：`960`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 采样截图类型，取值：Percent、Time。示例值：`Percent`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample_type: Option<String>,
    /// 采样间隔。当 SampleType 为 Percent 时，指定采样间隔的百分比。当 SampleType 为 Time 时，指定采样间隔的时间，单位为秒。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample_interval: Option<u64>,
    /// 图片格式，取值为 jpg、png 和 webp。默认为 jpg。示例值：`jpg`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`my modify sample snapshot template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 填充方式，可选值：stretch、black、white、gauss。默认值：black。示例值：`stretch`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fill_type: Option<String>,
}

/// `ModifyImageSpriteTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37776>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyImageSpriteTemplateRequest {
    /// 雪碧图模板唯一标识。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 雪碧图模板名称，长度限制：64 个字符。示例值：`MyImageSpriteTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 雪碧图中小图的宽度，取值范围：[32, 4096]，单位：px。示例值：`128`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub width: Option<u64>,
    /// 雪碧图中小图的高度，取值范围：[32, 4096]，单位：px。示例值：`128`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 采样类型，取值：Percent、Time。示例值：`Percent`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample_type: Option<String>,
    /// 采样间隔。当 SampleType 为 Percent 时，指定采样间隔的百分比。当 SampleType 为 Time 时，指定采样间隔的时间，单位为秒。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample_interval: Option<u64>,
    /// 雪碧图中小图的行数。示例值：`5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub row_count: Option<u64>,
    /// 雪碧图中小图的列数。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub column_count: Option<u64>,
    /// 填充方式，可选值：stretch、black、white、gauss。默认值：black。示例值：`stretch`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fill_type: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`my image sprite template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 图片格式，取值：jpg、png、webp。示例值：`jpg`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
}

/// `ModifyAnimatedGraphicsTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37777>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAnimatedGraphicsTemplateRequest {
    /// 转动图模板唯一标识。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 转动图模板名称，长度限制：64 个字符。示例值：`MyAnimatedGraphicsTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 动图宽度（或长边）的最大值，取值范围：0 和 [32, 4096]，单位：px。默认值：0。示例值：`540`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub width: Option<u64>,
    /// 动图高度（或短边）的最大值，取值范围：0 和 [32, 4096]，单位：px。默认值：0。示例值：`960`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 动图格式，取值为 gif 和 webp。示例值：`gif`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
    /// 帧率，取值范围：[1, 30]，单位：Hz。示例值：`30`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fps: Option<u64>,
    /// 图片质量，取值范围：[1, 100]，默认值为 75。示例值：`75`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub quality: Option<f64>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`my animated graphics template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
}

/// `ModifyAdaptiveDynamicStreamingTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43063>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAdaptiveDynamicStreamingTemplateRequest {
    /// 自适应转码模板唯一标识。示例值：`10038`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 模板名称，长度限制：64 个字符。示例值：`转自适应码流模板2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 自适应转码格式，取值范围：HLS、MPEG-DASH。示例值：`HLS`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
    /// 是否禁止视频低码率转高码率，取值范围：0（否）、1（是）。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_higher_video_bitrate: Option<u64>,
    /// 是否禁止视频分辨率转高分辨率，取值范围：0（否）、1（是）。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_higher_video_resolution: Option<u64>,
    /// 自适应转码输入流参数信息，最多输入10路流。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stream_infos: Option<Vec<AdaptiveStreamTemplate>>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 分片类型。默认值：ts-segment。示例值：`ts`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_type: Option<String>,
    /// 切片平均时长。取值范围：[1, 10]，单位：秒。示例值：`6`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_duration: Option<u64>,
}

/// `ModifyAIRecognitionTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34785>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAIRecognitionTemplateRequest {
    /// 音视频内容识别模板唯一标识。示例值：`30`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音视频内容识别模板名称，长度限制：64 个字符。示例值：`TestTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 音视频内容识别模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 视频片头片尾识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_tail_configure: Option<HeadTailConfigureInfoForUpdate>,
    /// 视频拆条识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_configure: Option<SegmentConfigureInfoForUpdate>,
    /// 人脸识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_configure: Option<FaceConfigureInfoForUpdate>,
    /// 文本全文识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocr_full_text_configure: Option<OcrFullTextConfigureInfoForUpdate>,
    /// 文本关键词识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocr_words_configure: Option<OcrWordsConfigureInfoForUpdate>,
    /// 语音全文识别控制参数。本参数已不再维护，推荐使用 AsrTranslateConfigure。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asr_full_text_configure: Option<AsrFullTextConfigureInfoForUpdate>,
    /// 语音关键词识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asr_words_configure: Option<AsrWordsConfigureInfoForUpdate>,
    /// 语音翻译识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asr_translate_configure: Option<AsrTranslateConfigureInfoForUpdate>,
    /// 物体识别控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_configure: Option<ObjectConfigureInfoForUpdate>,
    /// 截帧间隔，单位为秒，最小值为 0.5 秒。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub screenshot_interval: Option<f64>,
}

/// `ModifyAIAnalysisTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34460>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAIAnalysisTemplateRequest {
    /// 音视频内容分析模板唯一标识。示例值：`30`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音视频内容分析模板名称，长度限制：64 个字符。示例值：`MyAIAnalysisTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 音视频内容分析模板描述信息，长度限制：256 个字符。示例值：`my AI analysis template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 智能分类任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classification_configure: Option<ClassificationConfigureInfoForUpdate>,
    /// 智能标签任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_configure: Option<TagConfigureInfoForUpdate>,
    /// 智能封面任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_configure: Option<CoverConfigureInfoForUpdate>,
    /// 智能按帧标签任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_tag_configure: Option<FrameTagConfigureInfoForUpdate>,
    /// 智能精彩集锦任务控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlight_configure: Option<HighlightsConfigureInfoForUpdate>,
}

/// `ModifyReviewTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/84388>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyReviewTemplateRequest {
    /// 审核模板唯一标识。示例值：`10`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 审核模板名称，长度限制：64 个字符。示例值：`MyModifyReviewTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 审核模板描述信息，长度限制：256 个字符。示例值：`my modify review template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 需要返回的违规标签列表。不填表示不更新。示例值：`["Porn"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub labels: Option<Vec<String>>,
}

/// `ModifyTranscodeTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33767>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyTranscodeTemplateRequest {
    /// 转码模板唯一标识。示例值：`1008`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 封装格式，可选值：mp4、flv、hls、mp3、flac、ogg、m4a、wav。示例值：`hls`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container: Option<String>,
    /// 转码模板名称，长度限制：64 个字符。示例值：`MyTranscodeTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`my transcode template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 是否去除视频数据，可选值：0（保留）、1（去除）。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_video: Option<u64>,
    /// 是否去除音频数据，可选值：0（保留）、1（去除）。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_audio: Option<u64>,
    /// 视频流配置参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_template: Option<VideoTemplateInfoForUpdate>,
    /// 音频流配置参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_template: Option<AudioTemplateInfoForUpdate>,
    /// 极速高清转码参数。
    #[serde(rename = "TEHDConfig", skip_serializing_if = "Option::is_none")]
    pub tehd_config: Option<TEHDConfigForUpdate>,
    /// 音视频增强配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enhance_config: Option<EnhanceConfigForUpdate>,
    /// 切片类型，当 Container 为 hls 时有效，可选值：ts、fmp4。示例值：`ts`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_type: Option<String>,
    /// 扩展参数。示例值：`{"test":"test"}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub std_ext_info: Option<String>,
}

/// `ModifyHeadTailTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/55576>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyHeadTailTemplateRequest {
    /// 片头片尾模板号。示例值：`10000`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`125000`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 模板名，长度限制 64 个字符。不传代表不修改。示例值：`模板名1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述，长度限制 256 个字符。不传代表不修改，传空代表清空。示例值：`模板描述`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 片头候选列表。不传代表不修改，传空数组代表清空。示例值：`["1235xxx32"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub head_candidate_set: Option<Vec<String>>,
    /// 片尾候选列表。不传代表不修改，传空数组代表清空。示例值：`["1235xxx32"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tail_candidate_set: Option<Vec<String>>,
    /// 填充方式，可选值：stretch、gauss、white、black。默认值为不修改。示例值：`black`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fill_type: Option<String>,
}

/// `ModifyQualityInspectTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94243>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyQualityInspectTemplateRequest {
    /// 模板 ID。示例值：`10`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 模板名称，长度限制：64 个字符。示例值：`MyQualityInspectTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`my quality inspect template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 音画质检测的配置参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub configs: Option<Vec<QualityInspectConfig>>,
    /// 音画质检测的抽检策略。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<QualityInspectStrategy>,
    /// （不推荐，使用 Configs 替代）截帧间隔，单位为秒，最小值为 1。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub screenshot_interval: Option<f64>,
    /// （不推荐，使用 Configs 替代）视频画面抖动重影检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_configure: Option<JitterConfigureInfoForUpdate>,
    /// （不推荐，使用 Configs 替代）视频画面模糊检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blur_configure: Option<BlurConfigureInfoForUpdate>,
    /// （不推荐，使用 Configs 替代）视频画面低光、过曝检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abnormal_lighting_configure: Option<AbnormalLightingConfigureInfoForUpdate>,
    /// （不推荐，使用 Configs 替代）视频画面花屏检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crash_screen_configure: Option<CrashScreenConfigureInfoForUpdate>,
    /// （不推荐，使用 Configs 替代）视频画面黑边、白边、黑屏、白屏检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub black_white_edge_configure: Option<BlackWhiteEdgeConfigureInfoForUpdate>,
    /// （不推荐，使用 Configs 替代）视频画面噪点检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_configure: Option<NoiseConfigureInfoForUpdate>,
    /// （不推荐，使用 Configs 替代）视频画面马赛克检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mosaic_configure: Option<MosaicConfigureInfoForUpdate>,
    /// （不推荐，使用 Configs 替代）视频画面二维码检测的控制参数。
    #[serde(rename = "QRCodeConfigure", skip_serializing_if = "Option::is_none")]
    pub qr_code_configure: Option<QRCodeConfigureInfoForUpdate>,
    /// （不推荐，使用 Configs 替代）音频（静音、低音、爆音）检测的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_configure: Option<VoiceConfigureInfoForUpdate>,
    /// （不推荐，使用 Configs 替代）视频画面质量评价的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality_evaluation_configure: Option<QualityEvaluationConfigureInfoForUpdate>,
}

/// `ModifyBlindWatermarkTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128132>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyBlindWatermarkTemplateRequest {
    /// 数字水印模板唯一标识。示例值：`10`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 数字水印模板名称，长度限制：64 个字符。示例值：`数字水印模板1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 数字水印模板描述信息，长度限制：256 个字符。示例值：`数字水印模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 数字水印文字内容，长度不超过64个字符，NAGRA水印类型的模板不支持修改文字内容。示例值：`数字水印文本`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub text_content: Option<String>,
}

/// `ModifyLLMComprehendTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128360>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyLLMComprehendTemplateRequest {
    /// 大模型理解模板的唯一标识。示例值：`100002`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`220885`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 大模型解析模板名称，长度限制：64 个字符。示例值：`模板名称`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 大模型解析模板描述信息，长度限制：256 个字符。示例值：`模板描述`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 解析模型，可选值为：Basic、Pro。示例值：`Basic`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model: Option<String>,
    /// 分段摘要解析配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<LLMComprehendSummaryForUpdate>,
    /// 文本转录解析配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asr: Option<LLMComprehendAsrForUpdate>,
    /// 人脸识别配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_recognition: Option<LLMComprehendFaceRecognitionForUpdate>,
    /// DNA解析配置。
    #[serde(rename = "DNA", skip_serializing_if = "Option::is_none")]
    pub dna: Option<LLMComprehendDNA>,
}

/// `ModifyProcessImageAsyncTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127859>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyProcessImageAsyncTemplateRequest {
    /// 图片异步处理模板唯一标识。示例值：`30`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 图片异步处理模板名称，长度限制：64 个字符。示例值：`MyAIAnalysisTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 图片异步处理模板描述信息，长度限制：256 个字符。示例值：`my AI analysis template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 图片异步处理配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub process_image_configure: Option<ProcessImageAsyncTask>,
}

/// `DescribeTranscodeTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33769>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTranscodeTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 转码模板唯一标识过滤条件，数组长度限制：100。示例值：`[10]`
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 模板类型过滤条件，可选值：Preset、Custom。示例值：`Custom`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 封装格式过滤条件，可选值：Video、PureAudio。示例值：`Video`
    #[builder(into)]
    pub container_type: Option<String>,
    /// 极速高清过滤条件，可选值：Common、TEHD。示例值：`Common`
    #[serde(rename = "TEHDType")]
    #[builder(into)]
    pub tehd_type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
    /// 增强类型，可选值：VideoEnhance、AudioEnhance、AudioVideoEnhance、AnyEnhance、None。示例值：`VideoEnhance`
    #[builder(into)]
    pub enhance_type: Option<String>,
    /// 增强场景配置。示例值：`common`
    #[builder(into)]
    pub enhance_scenario_type: Option<String>,
}

/// `DescribeTranscodeTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33769>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTranscodeTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 转码模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub transcode_template_set: Vec<TranscodeTemplate>,
}

/// `DescribeWatermarkTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33768>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWatermarkTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 水印类型过滤条件，可选值：image、text、svg。示例值：`text`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 水印模板唯一标识过滤条件，数组长度限制：100。
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`20`
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeWatermarkTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33768>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWatermarkTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 水印模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub watermark_template_set: Vec<WatermarkTemplate>,
}

/// `DescribeSnapshotByTimeOffsetTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37778>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSnapshotByTimeOffsetTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 指定时间点截图模板唯一标识过滤条件，数组长度限制：100。
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
    /// 模板类型过滤条件，可选值：Preset、Custom。示例值：`Custom`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// `DescribeSnapshotByTimeOffsetTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37778>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSnapshotByTimeOffsetTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 指定时间点截图模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub snapshot_by_time_offset_template_set: Vec<SnapshotByTimeOffsetTemplate>,
}

/// `DescribeSampleSnapshotTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37779>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSampleSnapshotTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 采样截图模板唯一标识过滤条件，数组长度限制：100。
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
    /// 模板类型过滤条件，可选值：Preset、Custom。示例值：`Custom`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// `DescribeSampleSnapshotTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37779>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSampleSnapshotTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 采样截图模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sample_snapshot_template_set: Vec<SampleSnapshotTemplate>,
}

/// `DescribeImageSpriteTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37780>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImageSpriteTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 雪碧图模板唯一标识过滤条件，数组长度限制：100。
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
    /// 模板类型过滤条件，可选值：Preset、Custom。示例值：`Custom`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// `DescribeImageSpriteTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37780>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImageSpriteTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 雪碧图模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_sprite_template_set: Vec<ImageSpriteTemplate>,
}

/// `DescribeAnimatedGraphicsTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37781>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAnimatedGraphicsTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 转动图模板唯一标识过滤条件，数组长度限制：100。
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
    /// 模板类型过滤条件，可选值：Preset、Custom。示例值：`Custom`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// `DescribeAnimatedGraphicsTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37781>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAnimatedGraphicsTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 转动图模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub animated_graphics_template_set: Vec<AnimatedGraphicsTemplate>,
}

/// `DescribeAdaptiveDynamicStreamingTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/38084>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAdaptiveDynamicStreamingTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 转自适应码流模板唯一标识过滤条件，数组长度限制：100。
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
    /// 模板类型过滤条件，可选值：Preset、Custom。示例值：`Custom`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// `DescribeAdaptiveDynamicStreamingTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/38084>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAdaptiveDynamicStreamingTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 转自适应码流模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub adaptive_dynamic_streaming_template_set: Vec<AdaptiveDynamicStreamingTemplate>,
}

/// `DescribeAIRecognitionTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34787>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAIRecognitionTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`123456`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音视频内容识别模板唯一标识过滤条件，数组长度限制：100。示例值：`[30]`
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 模板类型过滤条件，可选值：Preset、Custom。示例值：`Custom`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeAIRecognitionTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34787>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAIRecognitionTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 音视频内容识别模板详情列表。
    #[serde(rename = "AIRecognitionTemplateSet")]
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ai_recognition_template_set: Vec<AIRecognitionTemplateItem>,
}

/// `DescribeAIAnalysisTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34461>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAIAnalysisTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`123456`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音视频内容分析模板唯一标识过滤条件，数组长度最大值：100。示例值：`[30]`
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeAIAnalysisTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34461>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAIAnalysisTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 音视频内容分析模板详情列表。
    #[serde(rename = "AIAnalysisTemplateSet")]
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ai_analysis_template_set: Vec<AIAnalysisTemplateItem>,
}

/// `DescribeReviewTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/84389>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeReviewTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 审核模板唯一标识过滤条件，数组长度限制：100。示例值：`[10001]`
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 模板类型过滤条件，可选值：Preset、Custom。示例值：`Custom`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`1`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`100`
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeReviewTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/84389>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeReviewTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 审核模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub review_template_set: Vec<ReviewTemplate>,
}

/// `DescribeHeadTailTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/55577>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHeadTailTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`125000`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 片头片尾模板号，数组长度限制：100。
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 分页偏移量，默认值：0。示例值：`10`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`100`
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeHeadTailTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/55577>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHeadTailTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 片头片尾模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub head_tail_template_set: Vec<HeadTailTemplate>,
}

/// `DescribeImageProcessingTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/48899>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImageProcessingTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 图片处理模板标识列表。长度限制：100。示例值：`[1000]`
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 模板类型过滤条件，可选值：Preset、Custom。示例值：`Custom`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`100`
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeImageProcessingTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/48899>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImageProcessingTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 图片处理模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_processing_template_set: Vec<ImageProcessingTemplate>,
}

/// `DescribeQualityInspectTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94244>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeQualityInspectTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音画质检测模板列表。长度限制：100。示例值：`[10001]`
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 模板类型过滤条件，可选值：Preset、Custom。示例值：`Custom`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`1`
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeQualityInspectTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94244>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeQualityInspectTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`5`
    pub total_count: Option<u64>,
    /// 音画质检测模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub quality_inspect_template_set: Vec<QualityInspectTemplateItem>,
}

/// `DescribeBlindWatermarkTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128133>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBlindWatermarkTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 数字水印模板唯一标识过滤条件，数组长度限制：100。示例值：`[10,20,30]`
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 数字水印类型，可选值：blind-basic、blind-nagra。示例值：`blind-basic`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeBlindWatermarkTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128133>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBlindWatermarkTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 数字水印模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub blind_watermark_template_set: Vec<BlindWatermarkTemplate>,
}

/// `DescribeLLMComprehendTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128361>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLLMComprehendTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 大模型解析模板唯一标识过滤条件，数组长度最大值：100。示例值：`[10003]`
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 排序方式。Sort.Field 可选 Definition、CreateTime、UpdateTime。
    pub sort: Option<crate::SortBy>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeLLMComprehendTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128361>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLLMComprehendTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`5`
    pub total_count: Option<u64>,
    /// 大模型解析模板详情列表。
    #[serde(rename = "LLMComprehendTemplateSet")]
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub llm_comprehend_template_set: Vec<LLMComprehendTemplateItem>,
}

/// `DescribeProcessImageAsyncTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127860>
///
/// 本接口支持分页：`Offset` 为分页偏移量（默认 0），`Limit` 为返回记录条数（默认 10，最大值 100）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeProcessImageAsyncTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`123456`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 图片异步处理模板唯一标识过滤条件，数组长度最大值：100。示例值：`[30]`
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeProcessImageAsyncTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127860>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeProcessImageAsyncTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 图片异步处理模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub process_image_async_template_set: Vec<ProcessImageAsyncTemplateItem>,
}

/// `DeleteTranscodeTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33771>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteTranscodeTemplateRequest {
    /// 转码模板唯一标识。示例值：`1008`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteWatermarkTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33770>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteWatermarkTemplateRequest {
    /// 水印模板唯一标识。示例值：`1001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteSnapshotByTimeOffsetTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37782>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSnapshotByTimeOffsetTemplateRequest {
    /// 指定时间点截图模板唯一标识。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteSampleSnapshotTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37783>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSampleSnapshotTemplateRequest {
    /// 采样截图模板唯一标识。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteImageSpriteTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37784>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteImageSpriteTemplateRequest {
    /// 雪碧图模板唯一标识。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteAnimatedGraphicsTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/37785>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAnimatedGraphicsTemplateRequest {
    /// 转动图模板唯一标识。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteAdaptiveDynamicStreamingTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43066>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAdaptiveDynamicStreamingTemplateRequest {
    /// 自适应转码模板唯一标识。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteReviewTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/84390>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteReviewTemplateRequest {
    /// 审核模板唯一标识。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteAIRecognitionTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34789>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAIRecognitionTemplateRequest {
    /// 音视频内容识别模板唯一标识。示例值：`30`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`123456`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteAIAnalysisTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34462>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAIAnalysisTemplateRequest {
    /// 音视频内容分析模板唯一标识。示例值：`30`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`123456`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteHeadTailTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/55578>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteHeadTailTemplateRequest {
    /// 片头片尾模板号。示例值：`1008`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`25100`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteImageProcessingTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/48900>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteImageProcessingTemplateRequest {
    /// 图片处理模板唯一标识。示例值：`1008`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteQualityInspectTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94245>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteQualityInspectTemplateRequest {
    /// 音画质检测模板 ID。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteBlindWatermarkTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128134>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteBlindWatermarkTemplateRequest {
    /// 数字水印模板唯一标识。示例值：`10`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteLLMComprehendTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128362>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteLLMComprehendTemplateRequest {
    /// 大模型理解模板的唯一标识。示例值：`100001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`220885`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteProcessImageAsyncTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127861>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteProcessImageAsyncTemplateRequest {
    /// 图片异步处理模板唯一标识。示例值：`10000`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`123456`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}
