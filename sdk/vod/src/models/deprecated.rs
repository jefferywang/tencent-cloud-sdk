//! 废弃相关接口 — 请求 / 响应与相关数据类型。
//!
//! 本组接口均已在官方 API 概览中标记为废弃，仍按官方文档封装以便兼容存量调用。
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::process::{AiAnalysisTaskInput, AiContentReviewTaskInput, AiRecognitionTaskInput};
use super::task::{
    ArtifactRepairInfo, AudioDenoiseInfo, ColorEnhanceInfo, FaceEnhanceInfo, HDRInfo,
    LowLightEnhanceInfo, RebuildMediaTargetAudioStream, RebuildMediaTargetVideoStream, RepairInfo,
    ScratchRepairInfo, SharpEnhanceInfo, SuperResolutionInfo, VideoDenoiseInfo,
    VideoFrameInterpolationInfo,
};

/// 即时转码视频模板配置。
///
/// 被如下接口引用：CreateJustInTimeTranscodeTemplate, DescribeJustInTimeTranscodeTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoConfigureInfo {
    /// 视频流宽度（或长边）的最大值，取值范围：0 和 [128, 1920]，单位：px。默认值：0。示例值：`720`
    #[builder(into)]
    pub width: Option<u64>,
    /// 视频流高度（或短边）的最大值，取值范围：0 和 [128, 1920]，单位：px。默认值：0。示例值：`1080`
    #[builder(into)]
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：`open`、`close`。默认值：`open`。示例值：`open`
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 视频流的码率，取值范围：0 和 [128, 10000]，单位：kbps。当取值为 0，表示由云点播自动设置码率。示例值：`500`
    #[builder(into)]
    pub bitrate: Option<u64>,
}

/// 即时转码视频模板更新配置。
///
/// 被如下接口引用：ModifyJustInTimeTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoConfigureInfoForUpdate {
    /// 视频流宽度（或长边）的最大值，取值范围：0 和 [128, 1920]，单位：px。默认值：0。示例值：`720`
    #[builder(into)]
    pub width: Option<u64>,
    /// 视频流高度（或短边）的最大值，取值范围：0 和 [128, 1920]，单位：px。默认值：0。示例值：`1080`
    #[builder(into)]
    pub height: Option<u64>,
    /// 分辨率自适应，可选值：`open`、`close`。默认值：`open`。示例值：`open`
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 视频流的码率，取值范围：0 和 [128, 10000]，单位：kbps。示例值：`500`
    #[builder(into)]
    pub bitrate: Option<u64>,
}

/// 即时转码水印模板配置。
///
/// 被如下接口引用：CreateJustInTimeTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct WatermarkConfigureInfo {
    /// 是否启用水印。可取值：`ON`、`OFF`。示例值：`ON`
    #[builder(into)]
    pub switch: String,
    /// 水印图片 Base64 编码后的字符串。支持 jpeg、png 图片格式。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_content: Option<String>,
    /// 水印的宽度。字符串以 % 结尾表示百分比。示例值：`10%`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub width: Option<String>,
    /// 水印的高度。字符串以 % 结尾表示百分比。示例值：`10%`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub height: Option<String>,
    /// 水印原点距离视频图像坐标原点的水平位置。示例值：`10%`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub x_pos: Option<String>,
    /// 水印原点距离视频图像坐标原点的垂直位置。示例值：`10%`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub y_pos: Option<String>,
}

/// 即时转码水印模板更新配置。
///
/// 被如下接口引用：ModifyJustInTimeTranscodeTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WatermarkConfigureInfoForUpdate {
    /// 是否启用水印。可取值：`ON`、`OFF`。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 水印图片 Base64 编码后的字符串。支持 jpeg、png 图片格式。
    #[builder(into)]
    pub image_content: Option<String>,
    /// 水印的宽度。示例值：`10%`
    #[builder(into)]
    pub width: Option<String>,
    /// 水印的高度。示例值：`10%`
    #[builder(into)]
    pub height: Option<String>,
    /// 水印原点距离视频图像坐标原点的水平位置。示例值：`10%`
    #[builder(into)]
    pub x_pos: Option<String>,
    /// 水印原点距离视频图像坐标原点的垂直位置。示例值：`10%`
    #[builder(into)]
    pub y_pos: Option<String>,
}

/// 即时转码水印模板配置（查询返回）。
///
/// 被如下接口引用：DescribeJustInTimeTranscodeTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WatermarkConfigureData {
    /// 是否启用水印。可取值：`ON`、`OFF`。示例值：`ON`
    pub switch: Option<String>,
    /// 水印 Url。示例值：`http://example.com/watermark/exam.png`
    pub url: Option<String>,
    /// 水印的宽度。示例值：`10%`
    pub width: Option<String>,
    /// 水印的高度。示例值：`10%`
    pub height: Option<String>,
    /// 水印原点距离视频图像坐标原点的水平位置。示例值：`10%`
    pub x_pos: Option<String>,
    /// 水印原点距离视频图像坐标原点的垂直位置。示例值：`10%`
    pub y_pos: Option<String>,
}

/// 即时转码模板详情。
///
/// 被如下接口引用：DescribeJustInTimeTranscodeTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct JustInTimeTranscodeTemplate {
    /// 模板类型。示例值：`Custom`
    pub r#type: Option<String>,
    /// 模板名。示例值：`模板名`
    pub name: Option<String>,
    /// 模板描述。示例值：`模板描述`
    pub comment: Option<String>,
    /// 视频参数配置。
    pub video_configure: Option<VideoConfigureInfo>,
    /// 水印参数配置。
    pub watermark_configure: Option<WatermarkConfigureData>,
}

/// 音画质重生视频控制信息。
///
/// 被如下接口引用：CreateEnhanceMediaTemplate, CreateRebuildMediaTemplate, DescribeEnhanceMediaTemplates, DescribeRebuildMediaTemplates, ModifyEnhanceMediaTemplate, ModifyRebuildMediaTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildVideoInfo {
    /// 画质修复控制参数。
    #[builder(into)]
    pub repair_info: Option<RepairInfo>,
    /// 智能插帧控制参数。
    #[builder(into)]
    pub video_frame_interpolation_info: Option<VideoFrameInterpolationInfo>,
    /// 画面超分控制参数。
    #[builder(into)]
    pub super_resolution_info: Option<SuperResolutionInfo>,
    /// 高动态范围类型控制参数。
    #[serde(rename = "HDRInfo")]
    #[builder(into)]
    pub hdr_info: Option<HDRInfo>,
    /// 视频降噪控制参数。
    #[builder(into)]
    pub video_denoise_info: Option<VideoDenoiseInfo>,
    /// 色彩增强控制参数。
    #[builder(into)]
    pub color_info: Option<ColorEnhanceInfo>,
    /// 细节增强控制参数。
    #[builder(into)]
    pub sharp_info: Option<SharpEnhanceInfo>,
    /// 人脸增强控制参数。
    #[builder(into)]
    pub face_info: Option<FaceEnhanceInfo>,
    /// 低光照控制参数。
    #[builder(into)]
    pub low_light_info: Option<LowLightEnhanceInfo>,
    /// 去划痕控制参数。
    #[builder(into)]
    pub scratch_repair_info: Option<ScratchRepairInfo>,
    /// 去伪影控制参数。
    #[builder(into)]
    pub artifact_repair_info: Option<ArtifactRepairInfo>,
}

/// 音画质重生音频控制信息。
///
/// 被如下接口引用：CreateEnhanceMediaTemplate, CreateRebuildMediaTemplate, DescribeEnhanceMediaTemplates, DescribeRebuildMediaTemplates, ModifyEnhanceMediaTemplate, ModifyRebuildMediaTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildAudioInfo {
    /// 音频降噪控制参数。
    #[builder(into)]
    pub audio_denoise_info: Option<AudioDenoiseInfo>,
}

/// 音画质重生结果文件输出。
///
/// 被如下接口引用：EnhanceMediaByTemplate, RebuildMediaByTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildMediaOutputConfig {
    /// 输出文件名，最长 64 个字符。缺省由系统指定生成文件名。示例值：`name`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类 ID。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间，格式按照 ISO 8601 标准表示。示例值：`2023-09-08T02:23:29Z`
    #[builder(into)]
    pub expire_time: Option<String>,
}

/// 音画质重生模板详情。
///
/// 被如下接口引用：DescribeEnhanceMediaTemplates, DescribeRebuildMediaTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildMediaTemplate {
    /// 音画质重生模板号。示例值：`10`
    pub definition: Option<u64>,
    /// 模板类型，可选值：`Preset`、`Custom`。示例值：`Preset`
    pub r#type: Option<String>,
    /// 音画质重生模板名称。示例值：`tpl-example`
    pub name: Option<String>,
    /// 音画质重生模板描述。示例值：`示例模板`
    pub comment: Option<String>,
    /// 音画质重生视频控制信息。
    pub rebuild_video_info: Option<RebuildVideoInfo>,
    /// 音画质重生音频控制信息。
    pub rebuild_audio_info: Option<RebuildAudioInfo>,
    /// 输出视频控制信息。
    pub target_video_info: Option<RebuildMediaTargetVideoStream>,
    /// 输出音频控制信息。
    pub target_audio_info: Option<RebuildMediaTargetAudioStream>,
    /// 封装格式。可选值：mp4、hls。默认是 mp4。示例值：`mp4`
    pub container: Option<String>,
    /// 是否去除视频数据，可选值：0 保留，1 去除。默认值 0。示例值：`1`
    pub remove_video: Option<u64>,
    /// 是否去除音频数据，可选值：0 保留，1 去除。默认值 0。示例值：`1`
    pub remove_audio: Option<u64>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub update_time: Option<String>,
}

macro_rules! review_switch_info {
    ($name:ident, $doc:expr, required) => {
        #[doc = $doc]
        ///
        /// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
        #[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
        #[serde(rename_all = "PascalCase", default)]
        #[non_exhaustive]
        pub struct $name {
            /// 任务开关，可选值：`ON`、`OFF`。示例值：`ON`
            #[builder(into)]
            pub switch: String,
            /// 判定涉嫌违规的分数阈值，取值范围：0~100。示例值：`90`
            #[builder(into)]
            pub block_confidence: Option<u64>,
            /// 判定需人工复核是否违规的分数阈值，取值范围：0~100。示例值：`90`
            #[builder(into)]
            pub review_confidence: Option<u64>,
        }
    };
    ($name:ident, $doc:expr, optional) => {
        #[doc = $doc]
        ///
        /// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
        #[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
        #[serde(rename_all = "PascalCase", default)]
        #[non_exhaustive]
        pub struct $name {
            /// 任务开关，可选值：`ON`、`OFF`。示例值：`ON`
            #[builder(into)]
            pub switch: Option<String>,
            /// 判定涉嫌违规的分数阈值，取值范围：0~100。示例值：`90`
            #[builder(into)]
            pub block_confidence: Option<u64>,
            /// 判定需人工复核是否违规的分数阈值，取值范围：0~100。示例值：`90`
            #[builder(into)]
            pub review_confidence: Option<u64>,
        }
    };
}

macro_rules! review_label_info {
    ($name:ident, $doc:expr, required) => {
        #[doc = $doc]
        ///
        /// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
        #[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
        #[serde(rename_all = "PascalCase", default)]
        #[non_exhaustive]
        pub struct $name {
            /// 任务开关，可选值：`ON`、`OFF`。示例值：`ON`
            #[builder(into)]
            pub switch: String,
            /// 过滤标签。审核结果包含选择的标签则返回结果，如果过滤标签为空，则审核结果全部返回。
            #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
            pub label_set: Vec<String>,
            /// 判定涉嫌违规的分数阈值，取值范围：0~100。示例值：`90`
            #[builder(into)]
            pub block_confidence: Option<u64>,
            /// 判定需人工复核是否违规的分数阈值，取值范围：0~100。示例值：`90`
            #[builder(into)]
            pub review_confidence: Option<u64>,
        }
    };
    ($name:ident, $doc:expr, optional) => {
        #[doc = $doc]
        ///
        /// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
        #[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
        #[serde(rename_all = "PascalCase", default)]
        #[non_exhaustive]
        pub struct $name {
            /// 任务开关，可选值：`ON`、`OFF`。示例值：`ON`
            #[builder(into)]
            pub switch: Option<String>,
            /// 过滤标签。审核结果包含选择的标签则返回结果，如果过滤标签为空，则审核结果全部返回。
            #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
            pub label_set: Vec<String>,
            /// 判定涉嫌违规的分数阈值，取值范围：0~100。示例值：`90`
            #[builder(into)]
            pub block_confidence: Option<u64>,
            /// 判定需人工复核是否违规的分数阈值，取值范围：0~100。示例值：`90`
            #[builder(into)]
            pub review_confidence: Option<u64>,
        }
    };
}

review_label_info!(
    PornImgReviewTemplateInfo,
    "画面鉴别涉及令人反感的信息的任务控制参数。",
    required
);
review_label_info!(
    PornImgReviewTemplateInfoForUpdate,
    "画面鉴别涉及令人反感的信息的任务控制参数（更新）。",
    optional
);
review_switch_info!(
    PornAsrReviewTemplateInfo,
    "语音鉴别涉及令人反感的信息的任务控制参数。",
    required
);
review_switch_info!(
    PornAsrReviewTemplateInfoForUpdate,
    "语音鉴别涉及令人反感的信息的任务控制参数（更新）。",
    optional
);
review_switch_info!(
    PornOcrReviewTemplateInfo,
    "文本鉴别涉及令人反感的信息的任务控制参数。",
    required
);
review_switch_info!(
    PornOcrReviewTemplateInfoForUpdate,
    "文本鉴别涉及令人反感的信息的任务控制参数（更新）。",
    optional
);
review_label_info!(
    TerrorismImgReviewTemplateInfo,
    "画面鉴别涉及令人不安全的信息的任务控制参数。",
    required
);
review_label_info!(
    TerrorismImgReviewTemplateInfoForUpdate,
    "画面鉴别涉及令人不安全的信息的任务控制参数（更新）。",
    optional
);
review_switch_info!(
    TerrorismOcrReviewTemplateInfo,
    "文本鉴别涉及令人不安全的信息的任务控制参数。",
    required
);
review_switch_info!(
    TerrorismOcrReviewTemplateInfoForUpdate,
    "文本鉴别涉及令人不安全的信息的任务控制参数（更新）。",
    optional
);
review_label_info!(
    PoliticalImgReviewTemplateInfo,
    "画面鉴别涉及令人不适宜的信息的任务控制参数。",
    required
);
review_label_info!(
    PoliticalImgReviewTemplateInfoForUpdate,
    "画面鉴别涉及令人不适宜的信息的任务控制参数（更新）。",
    optional
);
review_switch_info!(
    PoliticalAsrReviewTemplateInfo,
    "语音鉴别涉及令人不适宜的信息的任务控制参数。",
    required
);
review_switch_info!(
    PoliticalAsrReviewTemplateInfoForUpdate,
    "语音鉴别涉及令人不适宜的信息的任务控制参数（更新）。",
    optional
);
review_switch_info!(
    PoliticalOcrReviewTemplateInfo,
    "文本鉴别涉及令人不适宜的信息的任务控制参数。",
    required
);
review_switch_info!(
    PoliticalOcrReviewTemplateInfoForUpdate,
    "文本鉴别涉及令人不适宜的信息的任务控制参数（更新）。",
    optional
);
review_switch_info!(
    ProhibitedAsrReviewTemplateInfo,
    "语音违禁任务控制参数。",
    required
);
review_switch_info!(
    ProhibitedAsrReviewTemplateInfoForUpdate,
    "语音违禁任务控制参数（更新）。",
    optional
);
review_switch_info!(
    ProhibitedOcrReviewTemplateInfo,
    "文本违禁任务控制参数。",
    required
);
review_switch_info!(
    ProhibitedOcrReviewTemplateInfoForUpdate,
    "文本违禁任务控制参数（更新）。",
    optional
);
review_label_info!(
    UserDefineFaceReviewTemplateInfo,
    "用户自定义人物音视频审核任务控制参数。",
    required
);
review_label_info!(
    UserDefineFaceReviewTemplateInfoForUpdate,
    "用户自定义人物音视频审核任务控制参数（更新）。",
    optional
);
review_label_info!(
    UserDefineAsrTextReviewTemplateInfo,
    "用户自定义语音审核任务控制参数。",
    required
);
review_label_info!(
    UserDefineAsrTextReviewTemplateInfoForUpdate,
    "用户自定义语音审核任务控制参数（更新）。",
    optional
);
review_label_info!(
    UserDefineOcrTextReviewTemplateInfo,
    "用户自定义文本音视频审核任务控制参数。",
    required
);
review_label_info!(
    UserDefineOcrTextReviewTemplateInfoForUpdate,
    "用户自定义文本音视频审核任务控制参数（更新）。",
    optional
);

/// 鉴别涉及令人反感的信息的任务控制参数。
///
/// 被如下接口引用：CreateContentReviewTemplate, DescribeContentReviewTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PornConfigureInfo {
    /// 画面鉴别涉及令人反感的信息的控制参数。
    #[builder(into)]
    pub img_review_info: Option<PornImgReviewTemplateInfo>,
    /// 语音鉴别涉及令人反感的信息的控制参数。
    #[builder(into)]
    pub asr_review_info: Option<PornAsrReviewTemplateInfo>,
    /// 文本鉴别涉及令人反感的信息的控制参数。
    #[builder(into)]
    pub ocr_review_info: Option<PornOcrReviewTemplateInfo>,
}

/// 鉴别涉及令人反感的信息的任务控制参数（更新）。
///
/// 被如下接口引用：ModifyContentReviewTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PornConfigureInfoForUpdate {
    /// 画面鉴别涉及令人反感的信息的控制参数。
    #[builder(into)]
    pub img_review_info: Option<PornImgReviewTemplateInfoForUpdate>,
    /// 语音鉴别涉及令人反感的信息的控制参数。
    #[builder(into)]
    pub asr_review_info: Option<PornAsrReviewTemplateInfoForUpdate>,
    /// 文本鉴别涉及令人反感的信息的控制参数。
    #[builder(into)]
    pub ocr_review_info: Option<PornOcrReviewTemplateInfoForUpdate>,
}

/// 鉴别涉及令人不安全的信息的任务控制参数。
///
/// 被如下接口引用：CreateContentReviewTemplate, DescribeContentReviewTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TerrorismConfigureInfo {
    /// 画面鉴别涉及令人不安全的信息的任务控制参数。
    #[builder(into)]
    pub img_review_info: Option<TerrorismImgReviewTemplateInfo>,
    /// 文字鉴别涉及令人不安全的信息的任务控制参数。
    #[builder(into)]
    pub ocr_review_info: Option<TerrorismOcrReviewTemplateInfo>,
}

/// 鉴别涉及令人不安全的信息的任务控制参数（更新）。
///
/// 被如下接口引用：ModifyContentReviewTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TerrorismConfigureInfoForUpdate {
    /// 画面鉴别涉及令人不安全的信息的任务控制参数。
    #[builder(into)]
    pub img_review_info: Option<TerrorismImgReviewTemplateInfoForUpdate>,
    /// 文本鉴别涉及令人不安全的信息的任务控制参数。
    #[builder(into)]
    pub ocr_review_info: Option<TerrorismOcrReviewTemplateInfoForUpdate>,
}

/// 鉴别涉及令人不适宜的信息的任务控制参数。
///
/// 被如下接口引用：CreateContentReviewTemplate, DescribeContentReviewTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PoliticalConfigureInfo {
    /// 画面鉴别涉及令人不适宜的信息的控制参数。
    #[builder(into)]
    pub img_review_info: Option<PoliticalImgReviewTemplateInfo>,
    /// 语音鉴别涉及令人不适宜的信息的控制参数。
    #[builder(into)]
    pub asr_review_info: Option<PoliticalAsrReviewTemplateInfo>,
    /// 文本鉴别涉及令人不适宜的信息的控制参数。
    #[builder(into)]
    pub ocr_review_info: Option<PoliticalOcrReviewTemplateInfo>,
}

/// 鉴别涉及令人不适宜的信息的控制参数（更新）。
///
/// 被如下接口引用：ModifyContentReviewTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PoliticalConfigureInfoForUpdate {
    /// 画面鉴别涉及令人不适宜的信息的控制参数。
    #[builder(into)]
    pub img_review_info: Option<PoliticalImgReviewTemplateInfoForUpdate>,
    /// 语音鉴别涉及令人不适宜的信息的控制参数。
    #[builder(into)]
    pub asr_review_info: Option<PoliticalAsrReviewTemplateInfoForUpdate>,
    /// 文本鉴别涉及令人不适宜的信息的控制参数。
    #[builder(into)]
    pub ocr_review_info: Option<PoliticalOcrReviewTemplateInfoForUpdate>,
}

/// 违禁任务控制参数。
///
/// 被如下接口引用：CreateContentReviewTemplate, DescribeContentReviewTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProhibitedConfigureInfo {
    /// 语音违禁控制参数。
    #[builder(into)]
    pub asr_review_info: Option<ProhibitedAsrReviewTemplateInfo>,
    /// 文本违禁控制参数。
    #[builder(into)]
    pub ocr_review_info: Option<ProhibitedOcrReviewTemplateInfo>,
}

/// 违禁任务控制参数（更新）。
///
/// 被如下接口引用：ModifyContentReviewTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProhibitedConfigureInfoForUpdate {
    /// 语音违禁控制参数。
    #[builder(into)]
    pub asr_review_info: Option<ProhibitedAsrReviewTemplateInfoForUpdate>,
    /// 文本违禁控制参数。
    #[builder(into)]
    pub ocr_review_info: Option<ProhibitedOcrReviewTemplateInfoForUpdate>,
}

/// 用户自定义音视频审核任务控制参数。
///
/// 被如下接口引用：CreateContentReviewTemplate, DescribeContentReviewTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UserDefineConfigureInfo {
    /// 用户自定义人物音视频审核控制参数。
    #[builder(into)]
    pub face_review_info: Option<UserDefineFaceReviewTemplateInfo>,
    /// 用户自定义语音音视频审核控制参数。
    #[builder(into)]
    pub asr_review_info: Option<UserDefineAsrTextReviewTemplateInfo>,
    /// 用户自定义文本音视频审核控制参数。
    #[builder(into)]
    pub ocr_review_info: Option<UserDefineOcrTextReviewTemplateInfo>,
}

/// 用户自定义音视频审核任务控制参数（更新）。
///
/// 被如下接口引用：ModifyContentReviewTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UserDefineConfigureInfoForUpdate {
    /// 用户自定义人物音视频审核控制参数。
    #[builder(into)]
    pub face_review_info: Option<UserDefineFaceReviewTemplateInfoForUpdate>,
    /// 用户自定义语音音视频审核控制参数。
    #[builder(into)]
    pub asr_review_info: Option<UserDefineAsrTextReviewTemplateInfoForUpdate>,
    /// 用户自定义文本音视频审核控制参数。
    #[builder(into)]
    pub ocr_review_info: Option<UserDefineOcrTextReviewTemplateInfoForUpdate>,
}

/// 音视频审核模板详情。
///
/// 被如下接口引用：DescribeContentReviewTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContentReviewTemplateItem {
    /// 音视频审核模板唯一标识。示例值：`20`
    pub definition: Option<u64>,
    /// 音视频审核模板名称，长度限制：64 个字符。示例值：`templatexxx`
    pub name: Option<String>,
    /// 音视频审核模板描述信息，长度限制：256 个字符。示例值：`text`
    pub comment: Option<String>,
    /// 鉴别涉及令人反感的信息的控制参数。
    pub porn_configure: Option<PornConfigureInfo>,
    /// 鉴别涉及令人不安全的信息的控制参数。
    pub terrorism_configure: Option<TerrorismConfigureInfo>,
    /// 鉴别涉及令人不适宜的信息的控制参数。
    pub political_configure: Option<PoliticalConfigureInfo>,
    /// 违禁控制参数。
    pub prohibited_configure: Option<ProhibitedConfigureInfo>,
    /// 用户自定义音视频审核控制参数。
    pub user_define_configure: Option<UserDefineConfigureInfo>,
    /// 音视频审核结果是否进入音视频审核墙的开关。`ON`：是；`OFF`：否。示例值：`ON`
    pub review_wall_switch: Option<String>,
    /// 截帧间隔，单位为秒。示例值：`0.5`
    pub screenshot_interval: Option<f64>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub update_time: Option<String>,
}

/// 要处理的源视频信息。
///
/// 被如下接口引用：ProcessMediaByUrl。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MediaInputInfo {
    /// 视频 URL。示例值：`https://a.com/a.mp4`
    #[builder(into)]
    pub url: String,
    /// 视频名称。示例值：`a.mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 视频自定义 ID。示例值：`media001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub id: Option<String>,
}

/// 视频处理输出文件信息参数。
///
/// 被如下接口引用：ProcessMediaByUrl。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaOutputInfo {
    /// 输出文件 Bucket 所属地域，如 `ap-guangzhou`。示例值：`ap-guangzhou`
    #[builder(into)]
    pub region: Option<String>,
    /// 输出文件 Bucket。示例值：`965****816`
    #[builder(into)]
    pub bucket: Option<String>,
    /// 输出文件目录，目录名必须以 `/` 结尾。示例值：`/guangzhou/`
    #[builder(into)]
    pub dir: Option<String>,
}

/// DRM 自适应码流播放信息。
///
/// 被如下接口引用：CreateSuperPlayerConfig, DescribeSuperPlayerConfigs。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DrmStreamingsInfo {
    /// 保护类型为 SimpleAES 的转自适应码流模板 ID。示例值：`12`
    #[builder(into)]
    pub simple_aes_definition: Option<u64>,
    /// 保护类型为 Widevine 的转自适应码流模板 ID。示例值：`13`
    #[builder(into)]
    pub widevine_definition: Option<u64>,
    /// 保护类型为 FairPlay 的转自适应码流模板 ID。示例值：`11`
    #[builder(into)]
    pub fair_play_definition: Option<u64>,
}

/// DRM 自适应码流播放信息修改对象。
///
/// 被如下接口引用：ModifySuperPlayerConfig。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DrmStreamingsInfoForUpdate {
    /// 保护类型为 SimpleAES 的转自适应码流模板 ID。示例值：`20`
    #[builder(into)]
    pub simple_aes_definition: Option<u64>,
    /// 保护类型为 Widevine 的转自适应码流模板 ID。示例值：`20`
    #[builder(into)]
    pub widevine_definition: Option<u64>,
    /// 保护类型为 FairPlay 的转自适应码流模板 ID。示例值：`20`
    #[builder(into)]
    pub fair_play_definition: Option<u64>,
}

/// 播放器子流名字信息。
///
/// 被如下接口引用：CreateSuperPlayerConfig, DescribeSuperPlayerConfigs, ModifySuperPlayerConfig。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResolutionNameInfo {
    /// 视频短边长度，单位：像素。示例值：`480`
    pub min_edge_length: u64,
    /// 展示名字。示例值：`SD`
    #[builder(into)]
    pub name: String,
}

/// 播放器配置详情。
///
/// 被如下接口引用：DescribeSuperPlayerConfigs。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PlayerConfig {
    /// 播放器配置名字。示例值：`MyPlayConfigName`
    pub name: Option<String>,
    /// 播放器配置类型，取值范围：`Preset`、`Custom`。示例值：`Preset`
    pub r#type: Option<String>,
    /// 播放的音视频类型。示例值：`AdaptiveDynamicStream`
    pub audio_video_type: Option<String>,
    /// 播放 DRM 保护的自适应码流开关：`ON`、`OFF`。示例值：`ON`
    pub drm_switch: Option<String>,
    /// 允许输出的未加密的自适应码流模板 ID。示例值：`10`
    pub adaptive_dynamic_streaming_definition: Option<u64>,
    /// 允许输出的 DRM 自适应码流模板内容。注意：此字段可能返回 null，表示取不到有效值。
    pub drm_streamings_info: Option<DrmStreamingsInfo>,
    /// 允许输出的转码模板 ID。示例值：`10`
    pub transcode_definition: Option<u64>,
    /// 允许输出的雪碧图模板 ID。示例值：`10`
    pub image_sprite_definition: Option<u64>,
    /// 播放器对于不同分辨率的子流展示名字。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub resolution_name_set: Vec<ResolutionNameInfo>,
    /// 播放器配置创建时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub create_time: Option<String>,
    /// 播放器配置最后修改时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub update_time: Option<String>,
    /// 播放时使用的域名。值为 Default，表示使用默认分发配置中的域名。示例值：`xxx.com`
    pub domain: Option<String>,
    /// 播放时使用的 Scheme。取值范围：`Default`、`HTTP`、`HTTPS`。示例值：`Default`
    pub scheme: Option<String>,
    /// 模板描述信息。示例值：`Your Comment`
    pub comment: Option<String>,
}

/// `CreateJustInTimeTranscodeTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/101622>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateJustInTimeTranscodeTemplateRequest {
    /// 模板名字，长度限制 64 个字符。示例值：`MyTemplateName`
    #[builder(into)]
    pub name: String,
    /// 视频参数配置。
    pub video_configure: VideoConfigureInfo,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 水印参数配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub watermark_configure: Option<WatermarkConfigureInfo>,
    /// 模板描述，长度限制 256 个字符。示例值：`comment`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
}

/// `DescribeJustInTimeTranscodeTemplatesRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/101620>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeJustInTimeTranscodeTemplatesRequest {
    /// 模板名过滤条件，数组长度限制：100。示例值：`["MyTemplateName"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub names: Option<Vec<String>>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 模板类型过滤条件，可选值：`Preset`、`Custom`。示例值：`Custom`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`100`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeJustInTimeTranscodeTemplatesResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/101620>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeJustInTimeTranscodeTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: u64,
    /// 模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub just_in_time_transcode_template_set: Vec<JustInTimeTranscodeTemplate>,
}

/// `RebuildMediaRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/86649>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RebuildMediaRequest {
    /// 媒体文件 ID。示例值：`123abc`
    #[builder(into)]
    pub file_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 起始偏移时间，单位：秒，不填表示从视频开始截取。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 结束偏移时间，单位：秒，不填表示截取到视频末尾。示例值：`2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time_offset: Option<f64>,
    /// 画质修复控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub repair_info: Option<RepairInfo>,
    /// 智能插帧控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub video_frame_interpolation_info: Option<VideoFrameInterpolationInfo>,
    /// 画面超分控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub super_resolution_info: Option<SuperResolutionInfo>,
    /// 高动态范围类型控制参数。
    #[serde(rename = "HDRInfo", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hdr_info: Option<HDRInfo>,
    /// 视频降噪控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub video_denoise_info: Option<VideoDenoiseInfo>,
    /// 音频降噪控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_denoise_info: Option<AudioDenoiseInfo>,
    /// 色彩增强控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub color_info: Option<ColorEnhanceInfo>,
    /// 细节增强控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sharp_info: Option<SharpEnhanceInfo>,
    /// 人脸增强控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub face_info: Option<FaceEnhanceInfo>,
    /// 低光照控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub low_light_info: Option<LowLightEnhanceInfo>,
    /// 去划痕控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scratch_repair_info: Option<ScratchRepairInfo>,
    /// 去伪影（毛刺）控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub artifact_repair_info: Option<ArtifactRepairInfo>,
    /// 音画质重生输出目标参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_info: Option<crate::RebuildMediaTargetInfo>,
    /// 用于去重的识别码。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，取值范围是 -10 到 10，不填代表 0。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `RebuildMediaResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/86649>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildMediaResponse {
    /// 音画质重生的任务 ID。示例值：`123-xxx-xx`
    pub task_id: Option<String>,
}

/// `EnhanceMediaByTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94544>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnhanceMediaByTemplateRequest {
    /// 媒体文件 ID。示例值：`52123456`
    #[builder(into)]
    pub file_id: String,
    /// 音画质重生模板 ID。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 起始偏移时间，单位：秒。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 结束偏移时间，单位：秒。示例值：`100`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time_offset: Option<f64>,
    /// 音画质重生后的文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub output_config: Option<RebuildMediaOutputConfig>,
    /// 用于去重的识别码。示例值：`SessionId`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文。示例值：`SessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级。示例值：`2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`ExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `EnhanceMediaByTemplateResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94544>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EnhanceMediaByTemplateResponse {
    /// 音画质重生的任务 ID。示例值：`125xxx-RebuildMedia-75e45d323ffad76987112fafe2eb87dxxx`
    pub task_id: Option<String>,
}

/// `CreateEnhanceMediaTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94603>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateEnhanceMediaTemplateRequest {
    /// 输出文件封装格式，可选值：mp4、flv、hls。示例值：`mp4`
    #[builder(into)]
    pub container: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音画质重生模板名称，长度限制：64 个字符。示例值：`TestTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 音画质重生视频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rebuild_video_info: Option<RebuildVideoInfo>,
    /// 音画质重生音频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rebuild_audio_info: Option<RebuildAudioInfo>,
    /// 输出目标视频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_video_info: Option<RebuildMediaTargetVideoStream>,
    /// 输出目标音频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_audio_info: Option<RebuildMediaTargetAudioStream>,
    /// 是否去除视频数据，可选值：0 保留，1 去除。默认值 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_video: Option<u64>,
    /// 是否去除音频数据，可选值：0 保留，1 去除。默认值 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_audio: Option<u64>,
}

/// `CreateEnhanceMediaTemplateResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94603>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateEnhanceMediaTemplateResponse {
    /// 音画质重生模板 ID。示例值：`10`
    pub definition: Option<u64>,
}

/// `DeleteEnhanceMediaTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94602>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteEnhanceMediaTemplateRequest {
    /// 音画质重生模板号。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `ModifyEnhanceMediaTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94600>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyEnhanceMediaTemplateRequest {
    /// 音画质重生模板号。示例值：`10`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音画质重生模板名称，长度限制：64 个字符。示例值：`模板名称`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`模板描述`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 音画质重生视频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rebuild_video_info: Option<RebuildVideoInfo>,
    /// 音画质重生音频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rebuild_audio_info: Option<RebuildAudioInfo>,
    /// 输出目标视频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_video_info: Option<RebuildMediaTargetVideoStream>,
    /// 输出目标音频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_audio_info: Option<RebuildMediaTargetAudioStream>,
    /// 输出文件封装格式，可选值：mp4、flv、hls。示例值：`mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container: Option<String>,
    /// 是否去除视频数据。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_video: Option<u64>,
    /// 是否去除音频数据。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_audio: Option<u64>,
}

/// `DescribeEnhanceMediaTemplatesRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94601>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEnhanceMediaTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音画质重生模板列表。长度限制：100。示例值：`[10001]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 模板类型过滤条件，可选值：`Preset`、`Custom`。示例值：`Custom`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeEnhanceMediaTemplatesResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/94601>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEnhanceMediaTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`5`
    pub total_count: u64,
    /// 音画质重生模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rebuild_media_template_set: Vec<RebuildMediaTemplate>,
}

/// `CreateContentReviewTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34790>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateContentReviewTemplateRequest {
    /// 音视频审核结果是否进入音视频审核墙的开关。`ON`：是；`OFF`：否。示例值：`OFF`
    #[builder(into)]
    pub review_wall_switch: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 内容审核模板名称，长度限制：64 个字符。示例值：`内容审核模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 内容审核模板描述信息，长度限制：256 个字符。示例值：`模板1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 令人反感的信息的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub porn_configure: Option<PornConfigureInfo>,
    /// 令人不安全的信息的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub terrorism_configure: Option<TerrorismConfigureInfo>,
    /// 令人不适宜的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub political_configure: Option<PoliticalConfigureInfo>,
    /// 违禁控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prohibited_configure: Option<ProhibitedConfigureInfo>,
    /// 用户自定义内容审核控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_define_configure: Option<UserDefineConfigureInfo>,
    /// 截帧间隔，单位为秒。当不填时，默认截帧间隔为 1 秒，最小值为 0.5 秒。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub screenshot_interval: Option<f64>,
}

/// `CreateContentReviewTemplateResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34790>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateContentReviewTemplateResponse {
    /// 音视频内容审核模板唯一标识。示例值：`30`
    pub definition: Option<u64>,
}

/// `ModifyContentReviewTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34784>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyContentReviewTemplateRequest {
    /// 内容审核模板唯一标识。示例值：`30`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 内容审核模板名称，长度限制：64 个字符。示例值：`模板名称`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 内容审核模板描述信息，长度限制：256 个字符。示例值：`模板描述`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 令人不安全的信息的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub terrorism_configure: Option<TerrorismConfigureInfoForUpdate>,
    /// 令人反感的信息的控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub porn_configure: Option<PornConfigureInfoForUpdate>,
    /// 令人不适宜的信息控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub political_configure: Option<PoliticalConfigureInfoForUpdate>,
    /// 违禁控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prohibited_configure: Option<ProhibitedConfigureInfoForUpdate>,
    /// 用户自定义内容审核控制参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_define_configure: Option<UserDefineConfigureInfoForUpdate>,
    /// 截帧间隔，单位为秒，最小值为 0.5 秒。示例值：`5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub screenshot_interval: Option<f64>,
    /// 审核结果是否进入审核墙的开关。`ON`：是；`OFF`：否。示例值：`ON`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub review_wall_switch: Option<String>,
}

/// `ProcessMediaByUrlRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33426>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ProcessMediaByUrlRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// API 已经不再维护。推荐使用的替代 API 请参考接口描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub input_info: Option<MediaInputInfo>,
    /// 输出文件 COS 路径信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub output_info: Option<MediaOutputInfo>,
    /// 视频内容审核类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ai_content_review_task: Option<AiContentReviewTaskInput>,
    /// 视频内容分析类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ai_analysis_task: Option<AiAnalysisTaskInput>,
    /// 视频内容识别类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ai_recognition_task: Option<AiRecognitionTaskInput>,
    /// 任务流的优先级，取值范围是 -10 到 10，不填代表 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 任务流状态变更通知模式，可取值有 Finish、Change 和 None，不填代表 Finish。示例值：`Finish`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_notify_mode: Option<String>,
    /// 来源上下文。示例值：`vid=5f0001&cid=10001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于去重的识别码。示例值：`5f0001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
}

/// `ProcessMediaByUrlResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33426>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessMediaByUrlResponse {
    /// 任务 ID。示例值：`125xxxxxx07-procedurev2-893dc41e6fdc22dcf24aa6e9c61cp94`
    pub task_id: Option<String>,
}

/// `DescribeContentReviewTemplatesRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34786>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeContentReviewTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 内容审核模板唯一标识过滤条件，数组长度限制：100。示例值：`[10001]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeContentReviewTemplatesResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34786>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeContentReviewTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: u64,
    /// 内容审核模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub content_review_template_set: Vec<ContentReviewTemplateItem>,
}

/// `DeleteContentReviewTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34788>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteContentReviewTemplateRequest {
    /// 内容审核模板唯一标识。示例值：`30`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`123456`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `CreateSuperPlayerConfigRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43067>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSuperPlayerConfigRequest {
    /// 播放器配置名称，长度限制：64 个字符。只允许出现 `[0-9a-zA-Z]` 及 `_-` 字符。示例值：`SuperPlayerName`
    #[builder(into)]
    pub name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 播放的音视频类型。默认为 `AdaptiveDynamicStream`。示例值：`AdaptiveDynamicStream`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_video_type: Option<String>,
    /// 播放 DRM 保护的自适应码流开关：`ON`、`OFF`。默认为 `OFF`。示例值：`OFF`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub drm_switch: Option<String>,
    /// 允许输出的未加密的自适应码流模板 ID。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub adaptive_dynamic_streaming_definition: Option<u64>,
    /// 允许输出的 DRM 自适应码流模板内容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub drm_streamings_info: Option<DrmStreamingsInfo>,
    /// 允许输出的转码模板 ID。当 AudioVideoType 为 Transcode 时必填。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub transcode_definition: Option<u64>,
    /// 允许输出的雪碧图模板 ID。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_sprite_definition: Option<u64>,
    /// 播放器对于不同分辨率的子流展示名字。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolution_names: Option<Vec<ResolutionNameInfo>>,
    /// 播放时使用的域名。不填或者填 Default，表示使用默认分发配置中的域名。示例值：`Default`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain: Option<String>,
    /// 播放时使用的 Scheme。不填或者填 Default。其他可选值：`HTTP`、`HTTPS`。示例值：`HTTPS`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scheme: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`test config`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
}

/// `DescribeSuperPlayerConfigsRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43064>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSuperPlayerConfigsRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 播放器配置名字过滤条件，数组长度限制：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub names: Option<Vec<String>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 播放器配置类型过滤条件，可选值：`Preset`、`Custom`。示例值：`Custom`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
}

/// `DescribeSuperPlayerConfigsResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43064>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSuperPlayerConfigsResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    pub total_count: u64,
    /// 播放器配置数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub player_config_set: Vec<PlayerConfig>,
}

/// `ModifySuperPlayerConfigRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43062>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySuperPlayerConfigRequest {
    /// 播放器配置名称。示例值：`SuperPlayerName`
    #[builder(into)]
    pub name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`123456`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 播放的音视频类型。示例值：`AdaptiveDynamicStream`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_video_type: Option<String>,
    /// 播放 DRM 保护的自适应码流开关。示例值：`ON`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub drm_switch: Option<String>,
    /// 允许输出的未加密的自适应码流模板 ID。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub adaptive_dynamic_streaming_definition: Option<u64>,
    /// 允许输出的 DRM 自适应码流模板内容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub drm_streamings_info: Option<DrmStreamingsInfoForUpdate>,
    /// 允许输出的转码模板 ID。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub transcode_definition: Option<u64>,
    /// 允许输出的雪碧图模板 ID。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_sprite_definition: Option<u64>,
    /// 播放器对于不同分辨率的子流展示名字。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolution_names: Option<Vec<ResolutionNameInfo>>,
    /// 播放时使用的域名。填 Default 表示使用默认分发配置中的域名。示例值：`Default`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain: Option<String>,
    /// 播放时使用的 Scheme。取值范围：`Default`、`HTTP`、`HTTPS`。示例值：`Default`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scheme: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`Your Comment`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
}

/// `DeleteSuperPlayerConfigRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/43065>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSuperPlayerConfigRequest {
    /// 播放器配置名称。示例值：`SuperPlayerName`
    #[builder(into)]
    pub name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `CreateRebuildMediaTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/89805>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRebuildMediaTemplateRequest {
    /// 输出文件封装格式，可选值：mp4、flv、hls。示例值：`mp4`
    #[builder(into)]
    pub container: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音画质重生模板名称。示例值：`TestTemplate`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 模板描述。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 音画质重生视频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rebuild_video_info: Option<RebuildVideoInfo>,
    /// 音画质重生音频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rebuild_audio_info: Option<RebuildAudioInfo>,
    /// 输出目标视频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_video_info: Option<RebuildMediaTargetVideoStream>,
    /// 输出目标音频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_audio_info: Option<RebuildMediaTargetAudioStream>,
    /// 是否去除视频数据，可选值：0 保留，1 去除。默认值 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_video: Option<u64>,
    /// 是否去除音频数据，可选值：0 保留，1 去除。默认值 0。官方文档将该字段标为 String，SDK 按 Integer 语义封装。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_audio: Option<u64>,
}

/// `CreateRebuildMediaTemplateResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/89805>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRebuildMediaTemplateResponse {
    /// 视频重生模板 ID。示例值：`10000`
    pub definition: Option<u64>,
}

/// `ModifyRebuildMediaTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/89802>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRebuildMediaTemplateRequest {
    /// 视频重生模板号。示例值：`10`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。官方文档将该字段标为 String，SDK 按 Integer 语义封装。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 视频重生模板名称。示例值：`tpl-example`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 视频重生模板描述。示例值：`视频重生示例模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 视频重生视频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rebuild_video_info: Option<RebuildVideoInfo>,
    /// 视频重生音频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rebuild_audio_info: Option<RebuildAudioInfo>,
    /// 输出目标视频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_video_info: Option<RebuildMediaTargetVideoStream>,
    /// 输出目标音频控制信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_audio_info: Option<RebuildMediaTargetAudioStream>,
    /// 输出文件封装格式，可选值：mp4、flv、hls。示例值：`mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container: Option<String>,
    /// 是否去除视频数据。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_video: Option<u64>,
    /// 是否去除音频数据。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remove_audio: Option<u64>,
}

/// `DescribeRebuildMediaTemplatesRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/89803>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRebuildMediaTemplatesRequest {
    /// 视频重生模板列表。示例值：`[10001]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub definitions: Option<Vec<u64>>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 模板类型过滤条件，可选值：`Preset`、`Custom`。示例值：`Custom`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeRebuildMediaTemplatesResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/89803>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRebuildMediaTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`5`
    pub total_count: u64,
    /// 视频重生模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rebuild_media_template_set: Vec<RebuildMediaTemplate>,
}

/// `DeleteRebuildMediaTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/89804>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRebuildMediaTemplateRequest {
    /// 视频重生模板号。示例值：`10001`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `RebuildMediaByTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/89801>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RebuildMediaByTemplateRequest {
    /// 媒体文件 ID。示例值：`52854xxxxxx85271487`
    #[builder(into)]
    pub file_id: String,
    /// 视频重生模板 ID。示例值：`10`
    pub definition: u64,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。官方文档将该字段标为 String，SDK 按 Integer 语义封装。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 起始偏移时间，单位：秒。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time_offset: Option<f64>,
    /// 结束偏移时间，单位：秒。示例值：`5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time_offset: Option<f64>,
    /// 视频重生后的文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub output_config: Option<RebuildMediaOutputConfig>,
    /// 用于去重的识别码。示例值：`5f0001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文。示例值：`vid=5f0001&cid=10001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`Reserved`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `RebuildMediaByTemplateResponse` 返回参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/89801>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildMediaByTemplateResponse {
    /// 视频重生的任务 ID。示例值：`125xxx-RebuildMedia-75e45d323ffad76987112fafe2eb87dxxx`
    pub task_id: Option<String>,
}

/// `ModifyJustInTimeTranscodeTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/101619>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyJustInTimeTranscodeTemplateRequest {
    /// 模板名字。示例值：`MyTemplateName`
    #[builder(into)]
    pub name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 视频参数配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub video_configure: Option<VideoConfigureInfoForUpdate>,
    /// 水印参数配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub watermark_configure: Option<WatermarkConfigureInfoForUpdate>,
    /// 模板描述，长度限制 256 个字符。示例值：`comment`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
}

/// `DeleteJustInTimeTranscodeTemplateRequest` 请求参数
///
/// 该接口已废弃，详见官方 API 概览。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/101621>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteJustInTimeTranscodeTemplateRequest {
    /// 模板名字。示例值：`MyTemplateName`
    #[builder(into)]
    pub name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}
