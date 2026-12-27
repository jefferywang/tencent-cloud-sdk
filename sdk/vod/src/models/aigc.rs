//! AI 创作相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::common::expose_option_secret;
use super::media::MediaMetaData;

fn serialize_secret_vec<S: serde::Serializer>(
    secrets: &Vec<SecretString>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeSeq;
    let mut seq = serializer.serialize_seq(Some(secrets.len()))?;
    for secret in secrets {
        seq.serialize_element(secret.expose_secret())?;
    }
    seq.end()
}

macro_rules! aigc_task {
    ($name:ident, $doc:expr, $input:ty, $output:ty) => {
        #[doc = $doc]
        ///
        /// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
        #[derive(Debug, Clone, Serialize, Deserialize, Default)]
        #[serde(rename_all = "PascalCase", default)]
        #[non_exhaustive]
        pub struct $name {
            /// 任务 ID。
            pub task_id: Option<String>,
            /// 任务状态。
            pub status: Option<String>,
            /// 错误码。源异常时返回非0错误码。
            pub err_code: Option<i64>,
            /// 扩展错误码。
            pub err_code_ext: Option<String>,
            /// 错误信息。
            pub message: Option<String>,
            /// 任务进度，取值范围 [0-100]。
            pub progress: Option<u64>,
            /// 任务输入信息。
            pub input: Option<$input>,
            /// 任务输出信息。
            pub output: Option<$output>,
            /// 用于去重的识别码。
            pub session_id: Option<String>,
            /// 来源上下文，用于透传用户请求信息。
            pub session_context: Option<String>,
        }
    };
}

/// AIGC 生图任务的输出媒体文件配置。
///
/// 被如下接口引用：CreateAigcImageTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcImageOutputConfig {
    /// 存储模式。枚举值：Temporary、Permanent。默认值：Temporary。示例值：`Permanent`
    #[builder(into)]
    pub storage_mode: Option<String>,
    /// 输出文件名，最长 64 个字符。示例值：`myfile`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`0000-00-00T00:00:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 生成图片的分辨率。示例值：`1K`
    #[builder(into)]
    pub resolution: Option<String>,
    /// 指定所生成图片的宽高比。示例值：`16:9`
    #[builder(into)]
    pub aspect_ratio: Option<String>,
    /// 是否允许人物或人脸生成。取值有：AllowAdult、Disallowed。示例值：`AllowAdult`
    #[builder(into)]
    pub person_generation: Option<String>,
    /// 是否开启输入内容的合规性检查。取值有：Enabled、Disabled。示例值：`Enabled`
    #[builder(into)]
    pub input_compliance_check: Option<String>,
    /// 是否开启输出内容的合规性检查。取值有：Enabled、Disabled。示例值：`Enabled`
    #[builder(into)]
    pub output_compliance_check: Option<String>,
    /// 生成图片张数。示例值：`1`
    #[builder(into)]
    pub output_image_count: Option<u64>,
    /// 指定模型输出图片文件格式。可选值：jpeg、png。示例值：`png`
    #[builder(into)]
    pub output_format: Option<String>,
    /// 是否开启图标水印，默认为Disabled。取值有：Enabled、Disabled。示例值：`Disabled`
    #[builder(into)]
    pub logo_add: Option<String>,
}

/// AIGC生图任务输入文件信息
///
/// 被如下接口引用：CreateAigcImageTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcImageTaskInputFileInfo {
    /// 输入的文件类型。取值有：File、Url、Base64。示例值：`File`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 图片文件的媒体文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
    /// 可访问的文件 Base64。当 Type 取值为 Base64 时，本参数有效。
    #[builder(into)]
    pub base64: Option<String>,
    /// 输入图片的描述信息，用于帮助模型理解图片。
    #[builder(into)]
    pub text: Option<String>,
    /// 仅当 ModelName 为 OG 时有效。图片类型。枚举值：mask。示例值：`mask`
    #[builder(into)]
    pub reference_type: Option<String>,
    /// 自定义 Id，一般用于在 Prompt 中引用参考图片。示例值：`id1`
    #[builder(into)]
    pub id: Option<String>,
}

/// AIGC 生图任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcImageTaskInput {
    /// 模型名称。示例值：`Seedream`
    pub model_name: Option<String>,
    /// 模型版本。示例值：`4.0`
    pub model_version: Option<String>,
    /// AIGC生图任务输入文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<AigcImageTaskInputFileInfo>,
    /// 生成图片的提示词。
    pub prompt: Option<String>,
    /// 要阻止模型生成图片的提示词。示例值：`red`
    pub negative_prompt: Option<String>,
    /// 是否自动优化提示词。取值有：Enabled、Disabled。示例值：`Enabled`
    pub enhance_prompt: Option<String>,
    /// 生成模式。取值有：Standard、Professional。示例值：`Professional`
    pub generation_mode: Option<String>,
    /// AIGC 生图输出结果文件输出。
    pub output_config: Option<AigcImageOutputConfig>,
    /// 模型随机种子。示例值：`123`
    pub seed: Option<i64>,
    /// 场景类型。示例值：`3d_panorama`
    pub scene_type: Option<String>,
    /// 透传参数。示例值：`myExtInfo`
    pub ext_info: Option<String>,
}

/// AIGC 生图任务的输出文件信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcImageTaskOutputFileInfo {
    /// 存储模式。取值有：Permanent、Temporary。示例值：`Permanent`
    pub storage_mode: Option<String>,
    /// 输出文件名。示例值：`myfile`
    pub media_name: Option<String>,
    /// 分类ID。示例值：`1`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`2025-12-28T00:35:00Z`
    pub expire_time: Option<String>,
    /// 文件类型，例如 png、jpg 等。示例值：`png`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。
    pub file_url: Option<String>,
    /// 媒体文件 ID。当 StorageMode 为 Permanent 时有效。
    pub file_id: Option<String>,
    /// 输出图片的元信息。
    pub meta_data: Option<MediaMetaData>,
}

/// AIGC 生图任务的SVG用量。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcImageTaskSvgUsage {
    /// 本次任务输入 Token 数。示例值：`2163`
    pub input_tokens: Option<u64>,
    /// 本次任务使用的模型名称。
    pub model: Option<String>,
    /// 本次任务输出 Token 数。示例值：`5932`
    pub output_tokens: Option<u64>,
    /// 本次任务思考 Token 数。示例值：`281`
    pub reasoning_tokens: Option<u64>,
    /// 本次任务总 Token 数。示例值：`8095`
    pub total_tokens: Option<u64>,
}

/// AIGC 生图任务的用量。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcImageTaskUsage {
    /// 输入文本的 Token 数目。示例值：`76`
    pub input_text_tokens: Option<u64>,
    /// 输入图片的 Token 数目。示例值：`1521`
    pub input_image_tokens: Option<u64>,
    /// 输出图片的 Token 数目。示例值：`664`
    pub output_image_tokens: Option<u64>,
}

/// AIGC 生图任务的输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcImageTaskOutput {
    /// AIGC 生图任务的输出文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<AigcImageTaskOutputFileInfo>,
    /// AIGC 生图任务的用量。
    pub usage: Option<AigcImageTaskUsage>,
    /// AIGC 生图任务的AVG用量。
    pub svg_usage: Option<AigcImageTaskSvgUsage>,
}

aigc_task!(
    AigcImageTask,
    "AIGC 生图任务信息",
    AigcImageTaskInput,
    AigcImageTaskOutput
);

/// AIGC 生视频任务的输出媒体文件配置。
///
/// 被如下接口引用：CreateAigcVideoTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoOutputConfig {
    /// 存储模式。枚举值：Temporary、Permanent。默认值：Temporary。示例值：`Permanent`
    #[builder(into)]
    pub storage_mode: Option<String>,
    /// 输出媒体文件名，最长 64 个字符。示例值：`myfile`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID。默认值：0，表示其他分类。示例值：`1`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`2025-12-28T00:35:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 生成视频的时长，单位：秒。示例值：`8.0`
    #[builder(into)]
    pub duration: Option<f64>,
    /// 生成视频的分辨率。示例值：`720P`
    #[builder(into)]
    pub resolution: Option<String>,
    /// 指定所生成视频的宽高比。示例值：`16:9`
    #[builder(into)]
    pub aspect_ratio: Option<String>,
    /// 是否生成音频。枚举值：Enabled、Disabled。默认值：Disabled。示例值：`Enabled`
    #[builder(into)]
    pub audio_generation: Option<String>,
    /// 是否允许人物或人脸生成。取值有：AllowAdult、Disallowed。示例值：`AllowAdult`
    #[builder(into)]
    pub person_generation: Option<String>,
    /// 是否开启输入内容的合规性检查。取值有：Enabled、Disabled。示例值：`Disabled`
    #[builder(into)]
    pub input_compliance_check: Option<String>,
    /// 是否开启输出内容的合规性检查。取值有：Enabled、Disabled。示例值：`Disabled`
    #[builder(into)]
    pub output_compliance_check: Option<String>,
    /// 是否启用视频增强。取值有：Enabled、Disabled。示例值：`Disabled`
    #[builder(into)]
    pub enhance_switch: Option<String>,
    /// 是否开启错峰。取值有：Enabled、Disabled。示例值：`Disabled`
    #[builder(into)]
    pub off_peak: Option<String>,
    /// 是否开启vidu智能插帧。取值有：Enabled、Disabled。示例值：`Disabled`
    #[builder(into)]
    pub frame_interpolate: Option<String>,
    /// 是否开启图标水印。取值有：Enabled、Disabled。示例值：`Disabled`
    #[builder(into)]
    pub logo_add: Option<String>,
    /// 是否为生成的视频添加背景音乐。枚举值：Enabled、Disabled。默认值：Disabled。示例值：`Disabled`
    #[serde(rename = "EnableBGM")]
    #[builder(into)]
    pub enable_bgm: Option<String>,
}

/// AIGC 生视频任务输入的图片文件信息。
///
/// 被如下接口引用：CreateAigcVideoTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoTaskInputFileInfo {
    /// 输入的视频文件类型。取值有：File、Url、Base64。示例值：`File`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 文件分类。取值为：Image、Video、Audio。示例值：`Image`
    #[builder(into)]
    pub category: Option<String>,
    /// 媒体文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
    /// 可访问的文件 Base64。当 Type 取值为 Base64 时，本参数有效。
    #[builder(into)]
    pub base64: Option<String>,
    /// 参考类型。示例值：`asset`
    #[builder(into)]
    pub reference_type: Option<String>,
    /// Vidu主体Id。示例值：`obj1`
    #[builder(into)]
    pub object_id: Option<String>,
    /// 音色 Id。示例值：`male-qn-qingse`
    #[builder(into)]
    pub voice_id: Option<String>,
    /// 是否保留视频原声。取值如下：Enabled、Disabled。示例值：`Enabled`
    #[builder(into)]
    pub keep_original_sound: Option<String>,
    /// 用于区分输入图像用于首（尾）帧生视频、图生视频或参考生视频。示例值：`FirstFrame`
    #[builder(into)]
    pub usage: Option<String>,
    /// 针对图片指定名字, 用来更精准效果。示例值：`小猫`
    #[builder(into)]
    pub text: Option<String>,
}

/// AIGC 主体输入信息。
///
/// 被如下接口引用：CreateAigcVideoTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoTaskInputSubjectInfo {
    /// 固定主体Id。示例值：`92951*** 593344`
    #[builder(into)]
    pub id: Option<String>,
    /// 固定名称。示例值：`猫猫`
    #[builder(into)]
    pub name: Option<String>,
    /// 仅Vidu有效。音色ID。示例值：`male-qn-badao`
    #[builder(into)]
    pub voice_id: Option<String>,
    /// 仅Vidu有效。临时主体图片，最多3张图片。
    #[builder(into)]
    pub image_urls: Option<Vec<String>>,
    /// 仅Vidu有效。临时主体视频，最多1个5秒视频。
    #[builder(into)]
    pub video_urls: Option<Vec<String>>,
}

/// AIGC 生视频任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoTaskInput {
    /// 模型名称。示例值：`GV`
    pub model_name: Option<String>,
    /// 模型版本。示例值：`3.1-fast`
    pub model_version: Option<String>,
    /// AIGC 生视频任务输入文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<AigcVideoTaskInputFileInfo>,
    /// AIGC 任务固定主体输入信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subject_infos: Vec<AigcVideoTaskInputSubjectInfo>,
    /// 用于作为尾帧画面来生成视频的媒体文件 ID。
    pub last_frame_file_id: Option<String>,
    /// 用于作为尾帧画面来生成视频的媒体文件 URL。
    pub last_frame_url: Option<String>,
    /// 生成视频的提示词。
    pub prompt: Option<String>,
    /// 要阻止模型生成视频的提示词。示例值：`red`
    pub negative_prompt: Option<String>,
    /// 是否自动优化提示词。取值有：Enabled、Disabled。示例值：`Enabled`
    pub enhance_prompt: Option<String>,
    /// 生成模式。取值有：Standard、Professional。示例值：`Professional`
    pub generation_mode: Option<String>,
    /// AIGC 生图输出结果文件输出。
    pub output_config: Option<AigcVideoOutputConfig>,
    /// 输入文件的区域信息。示例值：`Mainland`
    pub input_region: Option<String>,
    /// 场景类型。示例值：`motion_control`
    pub scene_type: Option<String>,
    /// 模型随机种子。示例值：`123`
    pub seed: Option<i64>,
    /// 透传参数。示例值：`myExtInfo`
    pub ext_info: Option<String>,
}

/// AIGC 生视频任务的输出文件信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoTaskOutputFileInfo {
    /// 存储模式。取值有：Permanent、Temporary。默认值：Temporary。示例值：`Permanent`
    pub storage_mode: Option<String>,
    /// 输出文件名。示例值：`myfile`
    pub media_name: Option<String>,
    /// 分类ID。示例值：`1`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`2025-12-28T00:35:00Z`
    pub expire_time: Option<String>,
    /// 文件类型，例如 mp4、flv 等。示例值：`mp4`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。
    pub file_url: Option<String>,
    /// 文件内容。当 UsageType 为 position_info 时有返回值。
    pub file_content: Option<String>,
    /// 媒体文件 ID。当 StorageMode 为 Permanent 时有效。
    pub file_id: Option<String>,
    /// 输出视频的元信息。
    pub meta_data: Option<MediaMetaData>,
    /// 文件的用途类型。示例值：`image_url`
    pub usage_type: Option<String>,
}

/// AIGC 生视频任务的用量。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoTaskUsage {
    /// 输入 Token 数目。示例值：`2027`
    pub input_tokens: Option<u64>,
    /// 思考产生的 Token 数目。示例值：`507`
    pub thought_tokens: Option<u64>,
    /// 输入图片数目。示例值：`1`
    pub input_image_count: Option<u64>,
    /// 输入视频的时长。单位：秒。示例值：`8`
    pub input_seconds: Option<u64>,
    /// 输出视频时长。单位：秒。示例值：`5`
    pub output_seconds: Option<u64>,
    /// 输入输出总时长，单位：秒。示例值：`13`
    pub total_seconds: Option<u64>,
}

/// AIGC 生视频任务的输出信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoTaskOutput {
    /// AIGC 生视频任务的输出文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<AigcVideoTaskOutputFileInfo>,
    /// 任务类型为 Procedure 的任务 ID。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub procedure_task_ids: Vec<String>,
    /// 输入视频时长，单位：秒。示例值：`5`
    pub total_input_video_duration: Option<u64>,
    /// AIGC 生视频任务的用量信息。
    pub usage: Option<AigcVideoTaskUsage>,
}

aigc_task!(
    AigcVideoTask,
    "AIGC 生视频任务信息",
    AigcVideoTaskInput,
    AigcVideoTaskOutput
);

/// AIGC场景化生图任务输入文件信息
///
/// 被如下接口引用：CreateSceneAigcImageTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcImageTaskInputFileInfo {
    /// 输入的视频文件类型。取值有：File、Url。示例值：`File`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 图片文件的媒体文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
}

/// AI换装配置信息。
///
/// 被如下接口引用：CreateSceneAigcImageTask。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiTryOnConfig {
    /// 换装模型。示例值：`WAND-tryon-1.0-lite`
    #[builder(into)]
    pub model: Option<String>,
    /// 输入需要更换的衣物图片列表。支持1-4张图片。
    #[builder(into)]
    pub clothes_file_infos: Option<Vec<SceneAigcImageTaskInputFileInfo>>,
    /// 换装指令Prompt。示例值：`纽扣扣起来。`
    #[builder(into)]
    pub prompt: Option<String>,
}

/// AI 换衣参数配置
///
/// 被如下接口引用：CreateSceneAigcImageTask。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ChangeClothesConfig {
    /// 输入需要更换的衣物图片列表。
    #[builder(into)]
    pub clothes_file_infos: Option<Vec<SceneAigcImageTaskInputFileInfo>>,
    /// AI换衣的提示词。仅Type为change_clothes有效。示例值：`衬衫打开一点`
    #[builder(into)]
    pub prompt: Option<String>,
}

/// AI 生商品图参数配置
///
/// 被如下接口引用：CreateSceneAigcImageTask。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProductImageConfig {
    /// 生成图片背景的提示词。
    #[builder(into)]
    pub prompt: Option<String>,
    /// 要阻止模型生成图片的提示词。示例值：`red`
    #[builder(into)]
    pub negative_prompt: Option<String>,
    /// 关于产品的描述。示例值：`这个一瓶可乐`
    #[builder(into)]
    pub product_desc: Option<String>,
    /// 特殊要求。示例值：`蓝色色调`
    #[builder(into)]
    pub more_requirement: Option<String>,
    /// 期望生成的图片张数。不传默认值为1，最大合法值为10。示例值：`6`
    #[builder(into)]
    pub output_image_count: Option<u64>,
}

/// 场景化 AIGC 生图配置。
///
/// 被如下接口引用：CreateSceneAigcImageTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcImageSceneInfo {
    /// AI生图场景类型。示例值：`ai_try_on`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 当 Type 为 ai_try_on 时必填，表示 AI 换装配置参数。
    pub ai_try_on_config: Option<AiTryOnConfig>,
    /// 已废弃，请使用AiTryOnConfig。
    pub change_clothes_config: Option<ChangeClothesConfig>,
    /// 当 Type 为 product_image 时必填，表示AI 生商品图配置参数。
    pub product_image_config: Option<ProductImageConfig>,
}

/// 图片编码格式参数。
///
/// 被如下接口引用：CreateSceneAigcImageTask。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageSceneAigcEncodeConfig {
    /// 图片格式，取值范围：JPEG、PNG，缺省为原图格式。示例值：`JPEG`
    #[builder(into)]
    pub format: Option<String>,
    /// 图片的相对质量，取值范围：1 - 100。示例值：`1`
    #[builder(into)]
    pub quality: Option<u64>,
}

/// AIGC 场景化生图任务的输出媒体文件配置。
///
/// 被如下接口引用：CreateSceneAigcImageTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcImageOutputConfig {
    /// 存储模式。枚举值：Temporary、Permanent。默认值：Temporary。示例值：`Permanent`
    #[builder(into)]
    pub storage_mode: Option<String>,
    /// 输出文件名，最长 64 个字符。示例值：`myfile`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`0000-00-00T00:00:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 指定所生成图片的宽高比。示例值：`1:1`
    #[builder(into)]
    pub aspect_ratio: Option<String>,
    /// 输出图片编码格式参数。
    pub encode_config: Option<ImageSceneAigcEncodeConfig>,
    /// 输出图像宽度。示例值：`1920`
    #[builder(into)]
    pub image_width: Option<u64>,
    /// 输出图像高度。示例值：`1080`
    #[builder(into)]
    pub image_height: Option<u64>,
    /// 输出分辨率。仅`ai_try_on`场景有效。可选值：1K、2K、4K。示例值：`2K`
    #[builder(into)]
    pub resolution: Option<String>,
}

/// 场景化 AIGC 生图任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcImageTaskInput {
    /// 场景化生图参数配置。
    pub scene_info: Option<AigcImageSceneInfo>,
    /// 输入图片列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<SceneAigcImageTaskInputFileInfo>,
    /// 场景化生图任务的输出媒体文件配置。
    pub output_config: Option<SceneAigcImageOutputConfig>,
}

/// 场景化 AIGC 生图任务的输出文件信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcImageTaskOutputFileInfo {
    /// 存储模式。取值有：Permanent、Temporary。示例值：`Permanent`
    pub storage_mode: Option<String>,
    /// 输出文件名。示例值：`myfile`
    pub media_name: Option<String>,
    /// 分类ID。示例值：`1`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`2025-12-28T00:35:00Z`
    pub expire_time: Option<String>,
    /// 文件类型，例如 mp4、flv 等。示例值：`png`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。
    pub file_url: Option<String>,
    /// 媒体文件 ID。当 StorageMode 为 Permanent 时有效。
    pub file_id: Option<String>,
    /// 输出视频的元信息。当 StorageMode 为 Permanent 时有效。
    pub meta_data: Option<MediaMetaData>,
}

/// 场景化 AIGC 生图任务的输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcImageTaskOutput {
    /// AIGC 生图任务的输出文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<SceneAigcImageTaskOutputFileInfo>,
}

/// 场景化 AIGC 生图任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcImageTask {
    /// 任务 ID。
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码。源异常时返回非0错误码。示例值：`70000`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`fail`
    pub message: Option<String>,
    /// 任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// AIGC 生图任务的输入信息。
    pub input: Option<SceneAigcImageTaskInput>,
    /// AIGC 生图任务的输出信息。
    pub output: Option<SceneAigcImageTaskOutput>,
    /// 用于去重的识别码。
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。
    pub session_context: Option<String>,
}

/// 自定义主体信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdvancedElementInfo {
    /// 主体 ID。
    pub element_id: Option<String>,
    /// 主体信息。
    pub element_info: Option<String>,
}

/// 创建自定义主体输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcAdvancedCustomElementInput {
    /// 主体名称。示例值：`testname`
    pub element_name: Option<String>,
    /// 主体描述。示例值：`testdescription`
    pub element_description: Option<String>,
    /// 主体参考方式。示例值：`image_refer`
    pub reference_type: Option<String>,
    /// 主体音色。示例值：`123333`
    pub element_voice_id: Option<String>,
    /// 主体参考视频。
    pub element_video_list: Option<String>,
    /// 主体参考图。
    pub element_image_list: Option<String>,
    /// 主体配置标签。
    pub tag_list: Option<String>,
}

/// 创建自定义主体回调输出
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcAdvancedCustomElementOutput {
    /// 自定义主体列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub info_list: Vec<AdvancedElementInfo>,
}

aigc_task!(
    CreateAigcAdvancedCustomElementTask,
    "创建自定义主体任务信息。",
    CreateAigcAdvancedCustomElementInput,
    CreateAigcAdvancedCustomElementOutput
);

/// 自定义音色信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomVoiceInfo {
    /// 音色 ID。
    pub voice_id: Option<String>,
    /// 音色信息。
    pub voice_info: Option<String>,
}

/// 创建自定义音色回调输入信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcCustomVoiceInput {
    /// 音色名称。示例值：`myVoice`
    pub voice_name: Option<String>,
    /// 音色数据文件获取链接。
    pub voice_url: Option<String>,
    /// 历史作品 ID，可通过引用历史作品提供音频素材。示例值：`myVideoId`
    pub video_id: Option<String>,
}

/// 创建自定义音色回调输出信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcCustomVoiceOutput {
    /// 自定义音色列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub info_list: Vec<CustomVoiceInfo>,
}

aigc_task!(
    CreateAigcCustomVoiceTask,
    "创建自定义音色任务信息。",
    CreateAigcCustomVoiceInput,
    CreateAigcCustomVoiceOutput
);

/// 人脸身份信息。
///
/// 被如下接口引用：DescribeAigcFaceInfo。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcFaceIdentityInfo {
    /// 视频中的人脸 ID。示例值：`0`
    pub face_id: Option<String>,
    /// 从视频中截取的人脸示意图。
    pub face_image: Option<String>,
    /// 该人脸可对口型区间的起点时间。单位：毫秒。示例值：`0`
    pub start_time: Option<u64>,
    /// 该人脸可对口型区间的终点时间。单位：毫秒。示例值：`8300`
    pub end_time: Option<u64>,
}

/// AIGC 人脸信息
///
/// 被如下接口引用：DescribeAigcFaceInfo, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcFaceInfo {
    /// 主体 ID。需自行记录下返回的主体 ID。
    pub session_id: Option<String>,
    /// 人脸信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub face_info_list: Vec<AigcFaceIdentityInfo>,
}

/// AIGC 人脸输入文件信息
///
/// 被如下接口引用：DescribeAigcFaceInfo, DescribeAigcFaceInfoAsync, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcFaceInputFileInfo {
    /// 输入的视频文件类型。取值有：File、Url。示例值：`File`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 媒体文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
}

/// 异步获取 AIGC 人脸信息输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAigcFaceInfoAsyncInput {
    /// 需要获取人脸信息的输入视频信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<AigcFaceInputFileInfo>,
}

/// 异步获取 AIGC 人脸信息输出
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAigcFaceInfoAsyncOutput {
    /// 人脸信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub face_info_set: Vec<AigcFaceInfo>,
}

aigc_task!(
    DescribeAigcFaceInfoAsyncTask,
    "异步获取 AIGC 人脸信息任务。",
    DescribeAigcFaceInfoAsyncInput,
    DescribeAigcFaceInfoAsyncOutput
);

/// 用于生成混元 3D 模型的已有模型信息。
///
/// 被如下接口引用：CreateAigcHunyuan3DTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcHunyuan3DMeshInfo {
    /// 输入的文件类型。取值有：File、Url。示例值：`Url`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
}

/// AIGC 混元 3D 的多视角图信息。
///
/// 被如下接口引用：CreateAigcHunyuan3DTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcHunyuan3DMultiViewImageInfo {
    /// 输入的文件类型。取值有：File、Url。示例值：`Url`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
    /// 视角图片类型。示例值：`front`
    #[builder(into)]
    pub view_type: Option<String>,
}

/// AIGC 混元 3D 任务的输出媒体文件配置。
///
/// 被如下接口引用：CreateAigcHunyuan3DTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcHunyuan3DOutputConfig {
    /// 存储模式。取值有：Temporary。默认值：Temporary。示例值：`Temporary`
    #[builder(into)]
    pub storage_mode: Option<String>,
}

/// AIGC 混元 3D 的参考图片信息。
///
/// 被如下接口引用：CreateAigcHunyuan3DTask, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcHunyuan3DReferenceImageInfo {
    /// 输入的文件类型。取值有：File、Url。示例值：`Url`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
}

/// AIGC 混元 3D 任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcHunyuan3DTaskInput {
    /// 生成 3D 的参考图片信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_infos: Vec<AigcHunyuan3DReferenceImageInfo>,
    /// 用于生成 3D 模型的多视角图片信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub multi_view_image_infos: Vec<AigcHunyuan3DMultiViewImageInfo>,
    /// 生成 3D 模型的提示词。示例值：`a warrior holding a sword`
    pub prompt: Option<String>,
    /// 生成类型。枚举值：Normal、Geometry、Texture。示例值：`Geometry`
    pub generate_type: Option<String>,
    /// 用于生成 3D 模型的参考 3D 模型。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub mesh_infos: Vec<AigcHunyuan3DMeshInfo>,
    /// 是否开启输出 PBR 材质。枚举值：Enabled、Disabled。示例值：`Enabled`
    #[serde(rename = "EnablePBR")]
    pub enable_pbr: Option<String>,
    /// 面片数。示例值：`100000`
    pub face_count: Option<u64>,
    /// 是否保留 UV 展开。枚举值：Enabled、Disabled。示例值：`Enabled`
    #[serde(rename = "KeepUV")]
    pub keep_uv: Option<String>,
    /// 结果格式。枚举值：FBX。示例值：`FBX`
    pub result_format: Option<String>,
    /// 随机种子。示例值：`20260815`
    pub seed: Option<i64>,
    /// 风格控制词。示例值：`cyberpunk`
    pub style: Option<String>,
    /// 任务的输出媒体文件配置。
    pub output_config: Option<AigcHunyuan3DOutputConfig>,
}

/// AIGC 混元 3D 任务的输出文件信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcHunyuan3DTaskOutputFileInfo {
    /// 存储模式。取值有：Permanent、Temporary。默认值：Temporary。示例值：`Temporary`
    pub storage_mode: Option<String>,
    /// 输出文件的过期时间。示例值：`2026-09-02T13:11:41Z`
    pub expire_time: Option<String>,
    /// 文件类型，例如 OBJ、GLB、FBX 等。示例值：`FBX`
    pub file_type: Option<String>,
    /// 输出文件地址。
    pub file_url: Option<String>,
    /// 输出文件预览地址。无文件预览地址时为空。
    pub preview_file_url: Option<String>,
}

/// AIGC 混元 3D 任务的输出信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcHunyuan3DTaskOutput {
    /// AIGC 混元 3D 任务的输出文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<AigcHunyuan3DTaskOutputFileInfo>,
}

aigc_task!(
    AigcHunyuan3DTask,
    "AIGC 混元 3D 任务信息。",
    AigcHunyuan3DTaskInput,
    AigcHunyuan3DTaskOutput
);

/// 爆款复刻内容/风格参数。
///
/// 被如下接口引用：CloneViral, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneViralContent {
    /// 自定义提示词，对生成视频的要求。
    #[builder(into)]
    pub user_prompt: Option<String>,
    /// 生成视频的目标语言。示例值：`en`
    #[builder(into)]
    pub language: Option<String>,
    /// 目标市场。示例值：`north_america`
    #[builder(into)]
    pub market: Option<String>,
    /// 裂变程度。示例值：`medium`
    #[builder(into)]
    pub fission_level: Option<String>,
}

/// 爆款复刻输入文件信息。
///
/// 被如下接口引用：CloneViral, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneViralInputFileInfo {
    /// 输入的视频文件类型。取值有：File、Url。示例值：`Url`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 媒体文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
}

/// 爆款复刻输出配置信息。
///
/// 被如下接口引用：CloneViral, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneViralOutputConfig {
    /// 存储模式。枚举值：Temporary、Permanent。默认值：Temporary。示例值：`Temporary`
    #[builder(into)]
    pub storage_mode: Option<String>,
    /// 输出媒体文件名，最长 64 个字符。示例值：`clone-viral-coverage-motion`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`0000-00-00T00:00:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 输出时长，必须为整数；0 表示跟随参考视频。单位：秒。示例值：`0`
    #[builder(into)]
    pub duration: Option<f64>,
    /// 分辨率。入参限制：支持 720P、1080P。示例值：`1080P`
    #[builder(into)]
    pub resolution: Option<String>,
    /// 宽高比。示例值：`adaptive`
    #[builder(into)]
    pub aspect_ratio: Option<String>,
    /// 模式。枚举值：pro、flash。默认值：flash。示例值：`flash`
    #[builder(into)]
    pub model_tier: Option<String>,
}

/// 爆款复刻模特形象。
///
/// 被如下接口引用：CloneViral, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneViralPersona {
    /// 模特性别。示例值：`female`
    #[builder(into)]
    pub gender: Option<String>,
    /// 年龄段。示例值：`youth`
    #[builder(into)]
    pub age: Option<String>,
    /// 外观特征。示例值：`asian`
    #[builder(into)]
    pub ethnicity: Option<String>,
    /// 体型。示例值：`standard`
    #[builder(into)]
    pub body_type: Option<String>,
    /// 人物图片文件信息。
    #[builder(into)]
    pub images: Option<Vec<CloneViralInputFileInfo>>,
}

/// 爆款复刻产品信息。
///
/// 被如下接口引用：CloneViral, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneViralProduct {
    /// 产品描述。示例值：`all explicit motion inputs`
    #[builder(into)]
    pub description: Option<String>,
    /// 产品图的输入信息。
    #[builder(into)]
    pub images: Option<Vec<CloneViralInputFileInfo>>,
}

/// 动作级补充素材：服饰套装 / 背景。
///
/// 被如下接口引用：CloneViral, DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneViralReference {
    /// 服饰套装参考图文件信息。
    #[builder(into)]
    pub outfits: Option<Vec<CloneViralInputFileInfo>>,
    /// 背景/场景参考图文件信息。
    #[builder(into)]
    pub backgrounds: Option<Vec<CloneViralInputFileInfo>>,
}

/// 爆款复刻任务输入信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneViralTaskInput {
    /// 爆款复刻输入文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<CloneViralInputFileInfo>,
    /// 生成模式。枚举值：script、motion。默认值：script。示例值：`script`
    pub mode: Option<String>,
    /// 产品信息。
    pub product: Option<CloneViralProduct>,
    /// 内容/风格相关参数。
    pub content: Option<CloneViralContent>,
    /// 模特形象相关参数。
    pub persona: Option<CloneViralPersona>,
    /// 其他参考素材（如背景、服装）。
    pub reference: Option<CloneViralReference>,
    /// 输出配置信息。
    pub output_config: Option<CloneViralOutputConfig>,
}

/// 爆款复刻任务输出文件信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneViralTaskOutputFileInfo {
    /// 存储模式。枚举值：Temporary、Permanent。默认值：Temporary。示例值：`Temporary`
    pub storage_mode: Option<String>,
    /// 输出媒体文件名。
    pub media_name: Option<String>,
    /// 分类ID。示例值：`0`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`2026-12-04T07:10:18Z`
    pub expire_time: Option<String>,
    /// 文件类型，例如 mp4、flv 等。示例值：`mp4`
    pub file_type: Option<String>,
    /// 媒体文件 ID。当 StorageMode 为 Permanent 时有效。
    pub file_id: Option<String>,
    /// 媒体文件播放地址。
    pub file_url: Option<String>,
    /// 输出视频的元信息。
    pub meta_data: Option<MediaMetaData>,
}

/// 爆款复刻输出信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneViralTaskOutput {
    /// 爆款复刻输出文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<CloneViralTaskOutputFileInfo>,
}

aigc_task!(
    CloneViralTask,
    "爆款复刻任务信息。",
    CloneViralTaskInput,
    CloneViralTaskOutput
);

/// AIGC 生音效任务的输出媒体文件配置。
///
/// 被如下接口引用：CreateAigcAudioTask, DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcAudioOutputConfig {
    /// 存储模式。枚举值：Temporary、Permanent。默认值：Temporary。示例值：`Temporary`
    #[builder(into)]
    pub storage_mode: Option<String>,
    /// 输出文件名，最长 64 个字符。示例值：`myfile`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 生成音频的时长。取值范围：[0, 60]。示例值：`6`
    #[builder(into)]
    pub duration: Option<u64>,
    /// 输出音频格式，默认不填。示例值：`wav`
    #[builder(into)]
    pub output_audio_format: Option<String>,
}

/// 参考音频信息。
///
/// 被如下接口引用：CreateAigcAudioTask, DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcAudioReferenceAudioInfo {
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。示例值：`Url`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 音频文件的媒体文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 音频文件 URL，需要外网可访问。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
}

/// 用于AIGC视频生成的参考视频素材。
///
/// 被如下接口引用：CreateAigcAudioTask, DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcAudioReferenceVideoInfo {
    /// 输入的视频文件类型。取值有：File、Url。示例值：`Url`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 视频文件的媒体文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 参考视频URL，需要外网可访问。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
}

/// AIGC 生音效任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcAudioTaskInput {
    /// 模型名称。示例值：`Kling`
    pub model_name: Option<String>,
    /// 模型版本。示例值：`O1`
    pub model_version: Option<String>,
    /// 场景类型。示例值：`sfx`
    pub scene_type: Option<String>,
    /// 生成视频的提示词。
    pub prompt: Option<String>,
    /// 要阻止模型生成视频的提示词。示例值：`哭泣`
    pub negative_prompt: Option<String>,
    /// 参考音频信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub audio_infos: Vec<AigcAudioReferenceAudioInfo>,
    /// 参考视频信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub video_infos: Vec<AigcAudioReferenceVideoInfo>,
    /// 是否自动优化提示词。示例值：`true`
    pub enhance_prompt: Option<bool>,
    /// AIGC 生图输出结果文件输出。
    pub output_config: Option<AigcAudioOutputConfig>,
    /// 额外参数。
    pub additional_parameters: Option<String>,
}

/// AIGC 生音效任务的输出文件信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcAudioTaskOutputFileInfo {
    /// 存储模式。取值有：Permanent、Temporary。默认值：Temporary。示例值：`Permanent`
    pub storage_mode: Option<String>,
    /// 输出文件名。示例值：`audio`
    pub media_name: Option<String>,
    /// 分类ID。示例值：`0`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`2026-05-14T09:19:59Z`
    pub expire_time: Option<String>,
    /// 文件类型，例如 mp4、flv 等。示例值：`mp3`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。
    pub file_url: Option<String>,
    /// 媒体文件 ID。当 StorageMode 为 Permanent 时有效。
    pub file_id: Option<String>,
    /// 输出音频的元信息。
    pub meta_data: Option<MediaMetaData>,
    /// 时长。单位：秒。示例值：`6.06`
    pub duration: Option<f64>,
}

/// AIGC 音效任务的输出信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcAudioTaskOutput {
    /// 输出音频信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub audio_infos: Vec<AigcAudioTaskOutputFileInfo>,
    /// 输出视频信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub video_infos: Vec<AigcAudioTaskOutputFileInfo>,
}

/// 创建 AIGC 音效任务信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcAudioTask {
    /// 任务ID。
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码。源异常时返回非0错误码。示例值：`70000`
    pub err_code: Option<i64>,
    /// 扩展错误码。
    pub err_code_ext: Option<String>,
    /// 错误信息。
    pub message: Option<String>,
    /// 任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// AIGC 音频任务的输入信息。
    pub input: Option<AigcAudioTaskInput>,
    /// AIGC 音频任务的输出信息。
    pub output: Option<AigcAudioTaskOutput>,
}

/// AIGC 声音复刻输入文件信息
///
/// 被如下接口引用：CreateAigcAudioClone, DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcAudioCloneInputFileInfo {
    /// 输入的视频文件类型。取值有：File、Url。示例值：`Url`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 媒体文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
}

/// 创建 AIGC 声音复刻输入信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcAudioCloneInput {
    /// 原音频文件。
    pub audio_file_info: Option<AigcAudioCloneInputFileInfo>,
    /// 自定义的声音ID。示例值：`voiceid1111`
    pub voice_id: Option<String>,
    /// 复刻试听参数。示例值：`欢迎使用音频复刻。`
    pub text: Option<String>,
    /// 音色复刻示例音频。
    pub prompt_audio_file_info: Option<AigcAudioCloneInputFileInfo>,
    /// 示例音频对应的文本内容。示例值：`示例PromptText`
    pub prompt_text: Option<String>,
    /// 透传参数。示例值：`mypayload`
    pub payload: Option<String>,
}

/// 创建 AIGC 声音复刻输出信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcAudioCloneOutput {
    /// 任务ID。
    pub task_id: Option<String>,
    /// 处理状态。示例值：`success`
    pub state: Option<String>,
    /// 用户自定义的 voice_id。
    pub voice_id: Option<String>,
    /// 试听音频链接。
    pub demo_audio: Option<String>,
    /// 本次调用时传入的透传参数。示例值：`mypayload`
    pub payload: Option<String>,
    /// 任务创建时间。示例值：`2026-04-27T12:38:42.934734Z`
    pub created_at: Option<String>,
}

aigc_task!(
    CreateAigcAudioCloneTask,
    "创建 AIGC 声音复刻任务信息。",
    CreateAigcAudioCloneInput,
    CreateAigcAudioCloneOutput
);

/// 创建主体输入信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcSubjectInput {
    /// 主体名称。示例值：`mySessionName`
    pub subject_name: Option<String>,
    /// 主体图片。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subject_images: Vec<String>,
    /// 主体视频。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subject_videos: Vec<String>,
    /// 主体音色ID。示例值：`male-qn-qingse`
    pub voice_id: Option<String>,
}

/// 创建主体输出信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcSubjectOutput {
    /// 主体ID。
    pub subject_id: Option<String>,
    /// 主体信息。
    pub subject_info: Option<String>,
}

/// 创建主体任务信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcSubjectTask {
    /// 任务ID。
    pub task_id: Option<String>,
    /// 任务状态。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码。示例值：`0`
    pub err_code: Option<i64>,
    /// 扩展错误码。
    pub err_code_ext: Option<String>,
    /// 错误信息。
    pub message: Option<String>,
    /// 创建 AIGC 主体输入信息。
    pub input: Option<CreateAigcSubjectInput>,
    /// 创建 AIGC 主体输出信息。
    pub output: Option<CreateAigcSubjectOutput>,
    /// 用于去重的识别码。
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。
    pub session_context: Option<String>,
}

/// AIGC 视频转绘任务的输出媒体文件配置。
///
/// 被如下接口引用：CreateAigcVideoRedrawTask, DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoRedrawOutputConfig {
    /// 存储模式。取值有：Permanent、Temporary。默认值：Temporary。示例值：`Permanent`
    #[builder(into)]
    pub storage_mode: Option<String>,
    /// 输出媒体文件名，最长 64 个字符。示例值：`myFile`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID。默认值：0，表示其他分类。示例值：`1`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`0000-00-00T00:00:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
}

/// AIGC 视频转绘任务的输出文件信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoRedrawOutputFileInfo {
    /// 存储模式。取值有：Permanent、Temporary。默认值：Temporary。示例值：`Permanent`
    pub storage_mode: Option<String>,
    /// 输出文件名。示例值：`myFIle`
    pub media_name: Option<String>,
    /// 分类ID。示例值：`0`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`0000-00-00T00:00:00Z`
    pub expire_time: Option<String>,
    /// 文件类型，例如 mp4、flv 等。示例值：`mp4`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。
    pub file_url: Option<String>,
    /// 媒体文件 ID。当 StorageMode 为 Permanent 时有效。
    pub file_id: Option<String>,
    /// 输出视频的元信息。当 StorageMode 为 Permanent 时有效。
    pub meta_data: Option<MediaMetaData>,
}

/// AIGC 视频转绘人物参数信息。
///
/// 被如下接口引用：CreateAigcVideoRedrawTask, DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoRedrawTaskInfo {
    /// 用于描述转绘风格。限制50字符。示例值：`赛博朋克`
    #[builder(into)]
    pub style: Option<String>,
}

/// AIGC 视频转绘任务输入文件信息。
///
/// 被如下接口引用：CreateAigcVideoRedrawTask, DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoRedrawTaskInputFileInfo {
    /// 输入的视频文件类型。取值有：File、Url。示例值：`File`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 媒体文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
}

/// AIGC 视频转绘任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoRedrawTaskInput {
    /// AIGC 视频转绘任务输入文件信息。
    pub file_info: Option<AigcVideoRedrawTaskInputFileInfo>,
    /// AIGC 视频转绘任务参数信息。
    pub task_info: Option<AigcVideoRedrawTaskInfo>,
    /// AIGC 视频转绘输出配置。
    pub output_config: Option<AigcVideoRedrawOutputConfig>,
}

/// AIGC 视频转绘任务的输出信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoRedrawTaskOutput {
    /// AIGC 视频转绘任务的输出文件信息。
    pub file_info: Option<AigcVideoRedrawOutputFileInfo>,
}

aigc_task!(
    AigcVideoRedrawTask,
    "AIGC 视频转绘任务信息",
    AigcVideoRedrawTaskInput,
    AigcVideoRedrawTaskOutput
);

/// AI 生成商品360度展示视频参数配置
///
/// 被如下接口引用：CreateSceneAigcVideoTask。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProductShowcaseConfig {
    /// 镜头运动方式。示例值：`AutoMatch`
    #[builder(into)]
    pub camera_movement: Option<String>,
}

/// 角色场景配置
///
/// 被如下接口引用：CreateSceneAigcVideoTask。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CharacterSceneConfig {
    /// 模型。示例值：`character_scene_fast`
    #[builder(into)]
    pub model: Option<String>,
    /// 提示词模式。枚举值：Standard、Dynamic。默认值：Standard。示例值：`Standard`
    #[builder(into)]
    pub prompt_mode: Option<String>,
}

/// 场景化 AIGC 生图配置。
///
/// 被如下接口引用：CreateSceneAigcVideoTask, DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcVideoSceneInfo {
    /// AIGC 生视频场景类型。示例值：`product_showcase`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 产品展示参数配置。
    pub product_showcase_config: Option<ProductShowcaseConfig>,
    /// 角色场景参数配置。
    pub character_scene_config: Option<CharacterSceneConfig>,
}

/// AIGC 场景化生视频任务的输出媒体文件配置。
///
/// 被如下接口引用：CreateSceneAigcVideoTask, DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcVideoOutputConfig {
    /// 存储模式。取值有：Permanent、Temporary。默认值：Temporary。示例值：`Permanent`
    #[builder(into)]
    pub storage_mode: Option<String>,
    /// 输出文件名，最长 64 个字符。示例值：`myfile`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`0000-00-00T00:00:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 指定所生成视频的宽高比。示例值：`16:9`
    #[builder(into)]
    pub aspect_ratio: Option<String>,
    /// 生成视频时长。示例值：`6`
    #[builder(into)]
    pub duration: Option<f64>,
    /// 分辨率。仅当角色场景时有效。示例值：`720P`
    #[builder(into)]
    pub resolution: Option<String>,
}

/// AIGC场景化生图任务输入文件信息
///
/// 被如下接口引用：CreateSceneAigcVideoTask, DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcVideoTaskInputFileInfo {
    /// 输入的视频文件类型。取值有：File、Url。示例值：`File`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 图片文件的媒体文件 ID。当 Type 取值为 File 时，本参数有效。
    #[builder(into)]
    pub file_id: Option<String>,
    /// 可访问的文件 URL。当 Type 取值为 Url 时，本参数有效。
    #[builder(into)]
    pub url: Option<String>,
}

/// 场景化 AIGC 生视频任务信息
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcVideoTaskInput {
    /// 场景化生图参数配置。
    pub scene_info: Option<AigcVideoSceneInfo>,
    /// 输入图片列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<SceneAigcVideoTaskInputFileInfo>,
    /// 场景化生图任务的输出媒体文件配置。
    pub output_config: Option<SceneAigcVideoOutputConfig>,
}

/// 场景化 AIGC 生成视频任务的输出。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcVideoTaskOutput {
    /// AIGC 生视频任务的输出文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<SceneAigcImageTaskOutputFileInfo>,
}

/// 场景化 AIGC 生视频任务信息
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneAigcVideoTask {
    /// 任务 ID。
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码。源异常时返回非0错误码。示例值：`70000`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`fail`
    pub message: Option<String>,
    /// 任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// AIGC 生视频任务的输入信息。
    pub input: Option<SceneAigcVideoTaskInput>,
    /// AIGC 生视频任务的输出信息。
    pub output: Option<SceneAigcVideoTaskOutput>,
    /// 用于去重的识别码。
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。
    pub session_context: Option<String>,
}

/// 音色属性
///
/// 被如下接口引用：DescribeTaskDetail, DesignVoiceAsync。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VoiceSettings {
    /// 音色名。示例值：`音色设计`
    #[builder(into)]
    pub name: Option<String>,
    /// 音色描述。示例值：`音色设计描述`
    #[builder(into)]
    pub description: Option<String>,
    /// 性别。示例值：`female`
    #[builder(into)]
    pub gender: Option<String>,
    /// 年龄。示例值：`child`
    #[builder(into)]
    pub age: Option<String>,
    /// 语言。
    #[builder(into)]
    pub languages: Option<Vec<String>>,
    /// 标签。
    #[builder(into)]
    pub labels: Option<Vec<String>>,
    /// 使用场景。
    #[builder(into)]
    pub scenes: Option<Vec<String>>,
}

/// 音色设计任务输入。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DesignVoiceAsyncInput {
    /// 音色描述。示例值：`播音女声`
    pub prompt: Option<String>,
    /// 音色信息。
    pub voice_settings: Option<VoiceSettings>,
    /// 试听文本。
    pub preview_text: Option<String>,
    /// 扩展参数，json字符串。
    pub ext_param: Option<String>,
}

/// 音色设计任务输出。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DesignVoiceAsyncOutput {
    /// 音色ID。
    pub voice_id: Option<String>,
    /// 试听音频。
    pub trial_audio: Option<String>,
}

aigc_task!(
    DesignVoiceAsyncTask,
    "音色设计任务。",
    DesignVoiceAsyncInput,
    DesignVoiceAsyncOutput
);

/// 音色克隆任务输入。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneVoiceAsyncInput {
    /// 克隆音频Url，AudioData为空时有效。
    pub audio_url: Option<String>,
    /// 输入音频fileId。
    pub audio_file_id: Option<String>,
    /// 音频语言。示例值：`zh`
    pub language_boost: Option<String>,
    /// 扩展参数，json字符串。
    pub ext_param: Option<String>,
}

/// 音色克隆任务输出。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneVoiceAsyncOutput {
    /// 音色ID。
    pub voice_id: Option<String>,
    /// 试听音频。
    pub demo_audio: Option<String>,
    /// 扩展信息。
    pub ext_info: Option<String>,
}

aigc_task!(
    CloneVoiceAsyncTask,
    "语音克隆任务。",
    CloneVoiceAsyncInput,
    CloneVoiceAsyncOutput
);

/// 语音合成任务输入。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TextToSpeechAsyncInput {
    /// 音色ID。
    pub voice_id: Option<String>,
    /// 语音合成文本。示例值：`你好`
    pub text: Option<String>,
    /// 语音合成语言。示例值：`zh`
    pub language_boost: Option<String>,
    /// 扩展参数，json字符串。
    pub ext_param: Option<String>,
}

/// 语音合成任务输出。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TextToSpeechAsyncOutput {
    /// 合成音频结果URL。
    pub audio_url: Option<String>,
    /// 使用的音色ID。
    pub voice_id: Option<String>,
    /// 扩展信息。
    pub ext_info: Option<String>,
    /// 合成音频结果FileId。
    pub file_id: Option<String>,
}

aigc_task!(
    TextToSpeechAsyncTask,
    "语音合成任务。",
    TextToSpeechAsyncInput,
    TextToSpeechAsyncOutput
);

/// 视频配音任务输入。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoDubbingAsyncInput {
    /// 输入视频Url。
    pub input_url: Option<String>,
    /// 输入视频FileId。
    pub input_file_id: Option<String>,
    /// 视频源语言，默认zh。示例值：`en`
    pub src_language: Option<String>,
    /// 视频目标语言，默认en。示例值：`zh`
    pub dst_language: Option<String>,
    /// 配音模型。示例值：`wand-dubbing-clone-v1`
    pub model: Option<String>,
}

/// 视频配音任务输出。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoDubbingAsyncOutput {
    /// 配音结果Url。
    pub result_url: Option<String>,
    /// 配音结果FileId。
    pub file_id: Option<String>,
}

aigc_task!(
    VideoDubbingAsyncTask,
    "视频配音任务。",
    VideoDubbingAsyncInput,
    VideoDubbingAsyncOutput
);

/// 视频深度估计任务的输入信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoDepthEstimationInput {
    /// 输入视频的 URL。
    pub url: Option<String>,
    /// 输入视频的媒体文件 ID，仅当 Url 以 `vod://` 开头时有值。
    pub file_id: Option<String>,
}

/// 视频深度估计任务的输出信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoDepthEstimationOutput {
    /// 输出文件的存储模式。示例值：`Permanent`
    pub storage_mode: Option<String>,
    /// 输出文件的媒体名称。示例值：`myfile`
    pub media_name: Option<String>,
    /// 输出文件的过期时间。示例值：`2026-12-31T15:59:59Z`
    pub expire_time: Option<String>,
    /// 输出文件的类型，取值 mp4。示例值：`mp4`
    pub file_type: Option<String>,
    /// 输出文件的媒体文件 ID。
    pub file_id: Option<String>,
    /// 输出文件的播放地址。
    pub file_url: Option<String>,
    /// 输出视频的元信息。
    pub meta_data: Option<MediaMetaData>,
}

aigc_task!(
    VideoDepthEstimationTask,
    "视频深度估计任务信息。",
    VideoDepthEstimationInput,
    VideoDepthEstimationOutput
);

/// DNA查重任务输出。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DNATaskOutput {
    /// 命中的参考媒资 FileId。
    pub ref_file_id: Option<String>,
    /// 查询媒资命中片段起始时间。单位：秒。示例值：`0`
    pub query_start_sec: Option<f64>,
    /// 查询媒资命中片段结束时间。单位：秒。示例值：`141`
    pub query_end_sec: Option<f64>,
    /// 参考媒资对应片段起始时间。单位：秒。示例值：`0`
    pub ref_start_sec: Option<f64>,
    /// 参考媒资对应片段结束时间。单位：秒。示例值：`141`
    pub ref_end_sec: Option<f64>,
    /// 匹配置信度。取值范围：[0, 1]。示例值：`1`
    pub confidence: Option<f64>,
    /// 变速比。示例值：`1`
    pub speed_ratio: Option<f64>,
}

/// DNA查重估计任务信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DNATask {
    /// 任务 ID。
    pub task_id: Option<String>,
    /// 任务状态。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，0 表示成功。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误码，空字符串表示成功。示例值：`InternalError`
    pub err_code_ext: Option<String>,
    /// 错误信息。示例值：`InternalError`
    pub message: Option<String>,
    /// 被检测的媒资 FileId。
    pub file_id: Option<String>,
    /// 查重命中列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub output: Vec<DNATaskOutput>,
}

/// 异步按语义搜索媒体任务信息
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchMediaBySemanticsAsync {
    /// 任务ID。
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码。源异常时返回非0错误码。示例值：`70000`
    pub err_code: Option<i64>,
    /// 扩展错误码。示例值：`InternalError`
    pub err_code_ext: Option<String>,
    /// 错误信息。
    pub message: Option<String>,
    /// 本次查询文本（图片查询时为空）。示例值：`一幅人物画像`
    pub query_text: Option<String>,
    /// 召回列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub search_results: Vec<super::media::SemanticsSearchResult>,
}

/// 视频人物重建任务输出配置信息。
///
/// 被如下接口引用：DescribeTaskDetail, VideoCharacterSwap。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoCharacterSwapOutputConfig {
    /// 存储模式。枚举值：Temporary、Permanent。默认值：Temporary。示例值：`Permanent`
    #[builder(into)]
    pub storage_mode: Option<String>,
    /// 输出媒体文件名，最长 64 个字符。示例值：`myMedia`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`0000-00-00T00:00:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
}

/// 视频人物重建任务输入。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoCharacterSwapInput {
    /// 需编辑的输入视频 URL。
    pub url: Option<String>,
    /// 新角色图片 URL。
    pub character_url: Option<String>,
    /// 视频任务重建任务输出配置。
    pub output_config: Option<VideoCharacterSwapOutputConfig>,
}

/// 视频人物重建任务输出文件信息
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoCharacterSwapOutputFileInfo {
    /// 存储模式。枚举值：Permanent、Temporary。默认值：Temporary。示例值：`Temporary`
    pub storage_mode: Option<String>,
    /// 输出文件名。示例值：`myMedia`
    pub media_name: Option<String>,
    /// 分类ID。示例值：`0`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`2026-11-13T10:26:54Z`
    pub expire_time: Option<String>,
    /// 文件类型，例如 mp4 等。示例值：`mp4`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。
    pub file_url: Option<String>,
    /// 媒体文件 ID。当 StorageMode 为 Permanent 时有效。
    pub file_id: Option<String>,
    /// 输出视频的元信息。
    pub meta_data: Option<MediaMetaData>,
}

/// 视频人物重建任务输出
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoCharacterSwapOutput {
    /// 视频任务重建任务输出文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<VideoCharacterSwapOutputFileInfo>,
}

aigc_task!(
    VideoCharacterSwap,
    "视频人物重建任务信息。",
    VideoCharacterSwapInput,
    VideoCharacterSwapOutput
);

/// 视频形象信息
///
/// 被如下接口引用：DescribeTaskDetail, VideoFaceSwap。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct FaceSwapPerson {
    /// 源人脸数组。需输入该人物的全部参考图。
    #[builder(into)]
    pub src_images: Vec<String>,
    /// 目标人脸图。
    #[builder(into)]
    pub dst_image: String,
}

/// 视频形象重建任务输出配置。
///
/// 被如下接口引用：DescribeTaskDetail, VideoFaceSwap。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoFaceSwapOutputConfig {
    /// 存储模式。枚举值：Temporary、Permanent。默认值：Temporary。示例值：`Permanent`
    #[builder(into)]
    pub storage_mode: Option<String>,
    /// 输出文件名，最长 64 个字符。示例值：`myMedia`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 分类ID。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`0000-00-00T00:00:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
}

/// 视频形象重建任务输入
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoFaceSwapInput {
    /// 需编辑的输入视频 URL。
    pub url: Option<String>,
    /// 需编辑的人物。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub persons: Vec<FaceSwapPerson>,
    /// 视频形象重建任务输出配置。
    pub output_config: Option<VideoFaceSwapOutputConfig>,
}

/// 视频形象重建任务输出文件信息
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoFaceSwapOutputFileInfo {
    /// 存储模式。枚举值：Permanent、Temporary。默认值：Temporary。示例值：`Permanent`
    pub storage_mode: Option<String>,
    /// 输出文件名。示例值：`myMedia`
    pub media_name: Option<String>,
    /// 分类ID。示例值：`0`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`2026-12-15T09:54:42Z`
    pub expire_time: Option<String>,
    /// 文件类型，例如 mp4 等。示例值：`mp4`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。
    pub file_url: Option<String>,
    /// 媒体文件 ID。当 StorageMode 为 Permanent 时有效。
    pub file_id: Option<String>,
    /// 输出视频的元信息。
    pub meta_data: Option<MediaMetaData>,
}

/// 视频形象重建任务输出
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoFaceSwapOutput {
    /// 视频形象重建任务输出文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_infos: Vec<VideoFaceSwapOutputFileInfo>,
}

aigc_task!(
    VideoFaceSwap,
    "视频形象重建任务信息。",
    VideoFaceSwapInput,
    VideoFaceSwapOutput
);

/// AIGC 高级自定义主体信息。
///
/// 被如下接口引用：DescribeAigcAdvancedCustomElements。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcAdvancedCustomElementInfo {
    /// 主体 ID。示例值：`308* 165`
    pub id: Option<String>,
    /// 主体名字。示例值：`name****`
    pub name: Option<String>,
    /// 主体音色 ID。示例值：`878**** 988`
    pub voice_id: Option<String>,
    /// 主体描述。示例值：`desc****`
    pub description: Option<String>,
    /// 主体创建时间。格式按照 ISO 8601 标准表示。示例值：`2026-04-24T03:55:48Z`
    pub create_time: Option<String>,
}

/// AIGC 单配额模型。
///
/// 被如下接口引用：CreateAigcQuota, ModifyAigcQuota。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AigcModelQuota {
    /// 模型名称。示例值：`Hunyuan`
    #[builder(into)]
    pub model_name: String,
    /// 任务的配额数。单位按 QuotaType 区分：当 QuotaType 为 Image 时，单位为张；当 QuotaType 为 Video 时，单位为秒。示例值：`10`
    #[builder(into)]
    pub quota_limit: u64,
    /// 模型版本。示例值：`3.0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_version: Option<String>,
}

/// AIGC 单模型配额与用量信息。
///
/// 被如下接口引用：DescribeAigcQuotas。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcModelQuotaWithUsage {
    /// 模型名称。示例值：`Hunyuan`
    pub model_name: Option<String>,
    /// 模型版本。示例值：`3.0`
    pub model_version: Option<String>,
    /// 任务的配额数。单位：张/秒。当 QuotaType 为 Image 时，单位为张；当 QuotaType 为 Video 时，单位为秒。示例值：`10`
    pub quota_limit: Option<u64>,
    /// 已经使用的用量数。单位按 QuotaType 区分：当 QuotaType 为 Image 时，单位为张；当 QuotaType 为 Video 时，单位为秒。示例值：`0`
    pub usage: Option<u64>,
}

/// AIGC 配额。
///
/// 被如下接口引用：DescribeAigcQuotas。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcQuotaItem {
    /// 配额类型。枚举值：Image、Video、Text。示例值：`Text`
    pub quota_type: Option<String>,
    /// 仅当 QuotaType=Text 时有效，用于选择需要进行配额限制的 ApiToken。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub api_token: Option<SecretString>,
    /// 任务的配额数。当 QuotaType 为 Image 时，单位为张；当 QuotaType 为 Video 时，单位为秒；当 QuotaType 为 Text 时，单位为 token。示例值：`2000`
    pub quota_limit: Option<u64>,
    /// 已经使用的用量数。当 QuotaType 为 Image 时，单位为张；当 QuotaType 为 Video 时，单位为秒；当 QuotaType 为 Text 时，单位为 token。示例值：`0`
    pub usage: Option<u64>,
    /// 配额重置周期。枚举值：Day、Month、Total。示例值：`Month`
    pub quota_period: Option<String>,
    /// 每月配额的重置日期，仅 QuotaPeriod=Month 时有效。示例值：`15`
    pub reset_day: Option<u64>,
    /// 是否开启按单个模型设置配额。枚举值：ON、OFF。默认值：OFF。示例值：`ON`
    pub model_quota_switch: Option<String>,
    /// 按单个模型设置的配额，仅 ModelQuotaSwitch=ON 时有效。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub model_quotas: Vec<AigcModelQuotaWithUsage>,
}

impl std::fmt::Debug for AigcQuotaItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AigcQuotaItem")
            .field("quota_type", &self.quota_type)
            .field("api_token", &self.api_token.as_ref().map(|_| "***"))
            .field("quota_limit", &self.quota_limit)
            .field("usage", &self.usage)
            .field("quota_period", &self.quota_period)
            .field("reset_day", &self.reset_day)
            .field("model_quota_switch", &self.model_quota_switch)
            .field("model_quotas", &self.model_quotas)
            .finish()
    }
}

impl AigcQuotaItem {
    /// 暴露 ApiToken 明文。
    pub fn api_token(&self) -> Option<&str> {
        expose_option_secret(&self.api_token)
    }
}

/// AIGC 模型白名单。
///
/// 被如下接口引用：DescribeAigcWhitelist, SetAigcWhitelist。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AigcWhitelistModel {
    /// 模型名称。示例值：`Hunyuan`
    #[builder(into)]
    pub model_name: String,
    /// 模型版本。示例值：`1.5`
    #[builder(into)]
    pub model_version: String,
}

/// 主体参考信息。
///
/// 被如下接口引用：CreateAigcCustomElement。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ElementReferInfo {
    /// 不同角度的主体参考图片 URL。图片格式支持.jpg / .jpeg / .png。示例值：`http://my.refer.com/element/image.png`
    #[builder(into)]
    pub image_url: Option<String>,
}

/// 同步语音合成输出参数设置。
///
/// 被如下接口引用：TextToSpeechSync。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TextToSpeechSyncOutputOption {
    /// 合成结果输出类型。枚举值：hex、url。示例值：`url`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 异步配音输出参数设置。
///
/// 被如下接口引用：TextToSpeechAsync。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TextToSpeechAsyncOutputOption {
    /// 合成结果输出类型。枚举值：fileId、url。示例值：`fileId`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 音色信息。
///
/// 被如下接口引用：DescribeVoices, UpdateVoice。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VoiceInfo {
    /// 音色 ID。
    pub voice_id: Option<String>,
    /// 音色名。示例值：`音色`
    pub name: Option<String>,
    /// 音色描述信息。示例值：`音色简介`
    pub description: Option<String>,
    /// 音色类别。枚举值：system、clone、design。示例值：`clone`
    pub category: Option<String>,
    /// 性别。枚举值：male、female、unknown。示例值：`unknown`
    pub gender: Option<String>,
    /// 年龄。枚举值：child、teenager、youth、middle_aged、senior、unknown。示例值：`unknown`
    pub age: Option<String>,
    /// 支持语种列表。示例值：`["zh"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub languages: Vec<String>,
    /// 试听音频 URL。
    pub audio_url: Option<String>,
    /// 标签列表。示例值：`["知性"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub labels: Vec<String>,
    /// 推荐场景。示例值：`["通用"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub scenes: Vec<String>,
}

/// 音色配额。
///
/// 被如下接口引用：DescribeVoices。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VoiceSlotInfo {
    /// 音色限制数量。示例值：`10`
    pub limit: Option<u64>,
    /// 音色限制剩余数。示例值：`2`
    pub remaining: Option<u64>,
    /// 音色限制已用数。示例值：`9`
    pub used: Option<u64>,
}

/// 音色更新字段。
///
/// 被如下接口引用：UpdateVoice。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VoiceUpdateFields {
    /// 音色名。示例值：`音色`
    #[builder(into)]
    pub name: Option<String>,
    /// 音色描述。示例值：`音色简介`
    #[builder(into)]
    pub description: Option<String>,
    /// 性别。枚举值：male、female、unknown。示例值：`male`
    #[builder(into)]
    pub gender: Option<String>,
    /// 年龄。枚举值：child、teenager、youth、middle_aged、senior、unknown。示例值：`middle_aged`
    #[builder(into)]
    pub age: Option<String>,
    /// 语言。示例值：`["zh"]`
    #[builder(into)]
    pub languages: Option<Vec<String>>,
    /// 标签。示例值：`["知性"]`
    #[builder(into)]
    pub labels: Option<Vec<String>>,
    /// 场景。示例值：`["通用"]`
    #[builder(into)]
    pub scenes: Option<Vec<String>>,
    /// 试听音频。
    #[builder(into)]
    pub audio_url: Option<String>,
}

/// 视频深度估计输出存储配置。
///
/// 被如下接口引用：VideoDepthEstimation。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoDepthEstimationOutputConfig {
    /// 存储模式。可选值：Temporary、Permanent。示例值：`Permanent`
    #[builder(into)]
    pub storage_mode: Option<String>,
    /// 输出媒资名称，仅 StorageMode 为 Permanent 时生效。示例值：`depth2.mp4`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 输出媒资过期时间，使用 ISO 日期格式，仅 StorageMode 为 Permanent 时生效。示例值：`2025-12-28T00:35:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 是否保留原视频音频。枚举值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub keep_audio: Option<String>,
}

/// `CreateAigcVideoTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126239>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcVideoTaskRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 模型名称。取值：Kling、Vidu、Hailuo、Hunyuan、Mingmou、GV、OS、PixVerse。示例值：`Kling`
    #[builder(into)]
    pub model_name: String,
    /// 模型版本。示例值：`O1`
    #[builder(into)]
    pub model_version: String,
    /// 用于描述模型在生成视频时要使用的资源文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_infos: Option<Vec<AigcVideoTaskInputFileInfo>>,
    /// 主体输入信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subject_infos: Option<Vec<AigcVideoTaskInputSubjectInfo>>,
    /// 用于作为尾帧画面来生成视频的媒体文件 ID。指定该参数时，须同时通过 FileInfos 指定首帧画面。示例值：`3704211***509911`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub last_frame_file_id: Option<String>,
    /// 用于作为尾帧画面来生成视频的媒体文件 URL。指定该参数时，须同时通过 FileInfos 指定首帧画面。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub last_frame_url: Option<String>,
    /// 生成视频的提示词。当未传入参考文件，没有使用场景类型，ExtInfo 不为空时，Prompt 为必填。示例值：`generate a car`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prompt: Option<String>,
    /// 要阻止模型生成视频的提示词。示例值：`red`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub negative_prompt: Option<String>,
    /// 是否自动优化提示词。取值有：Enabled、Disabled。示例值：`Enabled`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enhance_prompt: Option<String>,
    /// 生视频任务的输出媒体文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<AigcVideoOutputConfig>,
    /// 输入文件的区域信息。取值：Oversea、OverseaUSWest、Mainland。默认值：Mainland。示例值：`Mainland`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub input_region: Option<String>,
    /// 场景类型。示例值：`motion_control`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scene_type: Option<String>,
    /// 任务流名称，在需要对生成的新视频执行任务流时填写。示例值：`testProcedure`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub procedure: Option<String>,
    /// 模型随机种子。示例值：`123`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub seed: Option<i64>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mysession2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，最长 1000 个字符。示例值：`mysessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。可用于传入模型特殊参数、分镜 prompt 等。示例值：`myextinfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `CreateAigcVideoTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126239>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcVideoTaskResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `CreateAigcImageTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126240>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcImageTaskRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 模型名称。取值：OG、GG、Hunyuan、Vidu、Kling、Mingmou。示例值：`Hunyuan`
    #[builder(into)]
    pub model_name: String,
    /// 模型版本。示例值：`3.0`
    #[builder(into)]
    pub model_version: String,
    /// AIGC 生图任务的输入图片的文件信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_infos: Option<Vec<AigcImageTaskInputFileInfo>>,
    /// 生成图片的提示词。当 FileInfos 为空时，此参数必填。示例值：`generate a car`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prompt: Option<String>,
    /// 要阻止模型生成图片的提示词。示例值：`red`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub negative_prompt: Option<String>,
    /// 是否自动优化提示词。取值有：Enabled、Disabled。示例值：`Enabled`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enhance_prompt: Option<String>,
    /// 生图任务的输出媒体文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<AigcImageOutputConfig>,
    /// 输入的区域信息。可选值：Mainland、Oversea、OverseaUSWest。示例值：`Mainland`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub input_region: Option<String>,
    /// 场景类型。示例值：`3d_panorama`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scene_type: Option<String>,
    /// 模型随机种子。示例值：`123`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub seed: Option<i64>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mysession`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，最长 1000 个字符。示例值：`mySessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`{"AdditionalParameters": ""}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `CreateAigcImageTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126240>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcImageTaskResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `VideoCharacterSwapRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/142398>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct VideoCharacterSwapRequest {
    /// 需编辑的输入视频 URL。
    #[builder(into)]
    pub url: String,
    /// 新角色图片 URL。
    #[builder(into)]
    pub character_url: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`221073`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 编辑任务的输出媒体文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<VideoCharacterSwapOutputConfig>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mySessionId****`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，任务完成回调将返回该字段值，最长 1000 个字符。示例值：`mySessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`myExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `VideoCharacterSwapResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/142398>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoCharacterSwapResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `VideoFaceSwapRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/142397>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct VideoFaceSwapRequest {
    /// 需编辑的输入视频 URL。
    #[builder(into)]
    pub url: String,
    /// 需编辑的角色。
    #[builder(into)]
    pub persons: Vec<FaceSwapPerson>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`221000`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 编辑任务的输出媒体文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<VideoFaceSwapOutputConfig>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mySessionId1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，任务完成回调将返回该字段值，最长 1000 个字符。示例值：`mySessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`myExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `VideoFaceSwapResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/142397>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoFaceSwapResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `CreateAigcAudioTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/131376>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcAudioTaskRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251441341`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 模型名称。示例值：`Kling`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_name: Option<String>,
    /// 指定模型特定版本号。默认使用系统当前所支持的模型稳定版本。示例值：`1.0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_version: Option<String>,
    /// 指定场景，目前支持 sfx（音效）、music（音乐）。示例值：`sfx`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scene_type: Option<String>,
    /// 生成音频的描述。示例值：`春节庆祝时的烟花声`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prompt: Option<String>,
    /// 参考视频信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub video_infos: Option<Vec<AigcAudioReferenceVideoInfo>>,
    /// 传入参考音频信息。比如传入音频生成音乐时需要传入。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_infos: Option<Vec<AigcAudioReferenceAudioInfo>>,
    /// 输出参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<AigcAudioOutputConfig>,
    /// 用于传入一些模型需要的特殊场景参数，Json 格式序列化成字符串。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub additional_parameters: Option<String>,
}

/// `CreateAigcAudioTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/131376>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcAudioTaskResponse {
    /// 任务创建成功后，返回的任务 ID。
    pub task_id: Option<String>,
}

/// `CreateAigcHunyuan3DTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/138303>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcHunyuan3DTaskRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`250000002`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 生成 3D 模型的参考图片信息。入参限制：数组长度最大为 1。ImageInfos、MultiViewImageInfos、Prompt 三个入参各自互斥，有且只能填写一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_infos: Option<Vec<AigcHunyuan3DReferenceImageInfo>>,
    /// 用于生成 3D 模型的多视角图片信息。入参限制：数组长度必须在 2-8 之间，且必须包含 front 视角。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub multi_view_image_infos: Option<Vec<AigcHunyuan3DMultiViewImageInfo>>,
    /// 生成 3D 模型的提示词。入参限制：最长 1024 个 utf-8 字符。示例值：`a mechanical dragon`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prompt: Option<String>,
    /// 生成类型。枚举值：Normal、Geometry、Texture。默认值：Normal。示例值：`Normal`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub generate_type: Option<String>,
    /// 用于生成 3D 模型的参考 3D 模型。当填写 MeshInfos 时，GenerateType 取值必须为 Texture。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mesh_infos: Option<Vec<AigcHunyuan3DMeshInfo>>,
    /// 是否开启输出 PBR 材质。枚举值：Enabled、Disabled。默认值：Disabled。示例值：`Enabled`
    #[serde(rename = "EnablePBR", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_pbr: Option<String>,
    /// 面片数。仅 GenerateType 取值为 Normal 和 Geometry 时生效。取值范围：[3000, 1500000]。默认值：500000。示例值：`100000`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub face_count: Option<u64>,
    /// 是否保留 UV 展开。枚举值：Enabled、Disabled。默认值：Disabled。示例值：`Enabled`
    #[serde(rename = "KeepUV", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keep_uv: Option<String>,
    /// 结果格式。除默认返回的 obj 和 glb 外，附加输出的一种格式。枚举值：FBX。示例值：`FBX`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub result_format: Option<String>,
    /// 随机种子，同一 Seed 输入下结果可复现。取值范围：[0, 2147483647]。示例值：`20260815`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub seed: Option<i64>,
    /// 风格控制词。示例值：`cyberpunk`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub style: Option<String>,
    /// 任务的输出媒体文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<AigcHunyuan3DOutputConfig>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，最长 1000 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
}

/// `CreateAigcHunyuan3DTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/138303>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcHunyuan3DTaskResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `CreateAigcAdvancedCustomElementRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/129121>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcAdvancedCustomElementRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`221073`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 主体名称，不能超过 20 个字符。示例值：`testname`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub element_name: Option<String>,
    /// 主体描述，不能超过 100 个字符。示例值：`testdescription`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub element_description: Option<String>,
    /// 主体参考方式。枚举值：video_refer、image_refer。示例值：`image_refer`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub reference_type: Option<String>,
    /// 主体音色，可绑定音色库中已有音色。仅视频定制的主体支持绑定音色。示例值：`123333`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub element_voice_id: Option<String>,
    /// 主体参考视频。参考视频时当前参数必填，参考图片时当前参数无效。用 key:value 承载。示例值：`{"refer_videos":[{"video_url":"video_url_1"}]}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub element_video_list: Option<String>,
    /// 主体参考图。用 key:value 承载。示例值：`{"frontal_image":"image_url_0","refer_images":[{"image_url":"image_url_1"}]}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub element_image_list: Option<String>,
    /// 为主体配置标签。用 key:value 承载。示例值：`[{"tag_id": "o_101"}, {"tag_id": "o_102"}]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_list: Option<String>,
    /// 若已开通海外自定义主体库，可传入 True 使用海外自定义主体库。枚举值：True、False。示例值：`True`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_moderation: Option<String>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mySessionId`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，任务完成回调将返回该字段值，最长 1000 个字符。示例值：`mySessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
}

/// `CreateAigcAdvancedCustomElementResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/129121>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcAdvancedCustomElementResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `CreateAigcAudioCloneRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/131627>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcAudioCloneRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`221073`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 原音频文件（需要确保可访问）。模型将以此参数中传入的音频音色为示例对音色进行复刻。
    pub audio_file_info: AigcAudioCloneInputFileInfo,
    /// 自定义的声音 ID。长度范围 `[8,256]`；首字符必须为英文字母。示例值：`maigua111`
    #[builder(into)]
    pub voice_id: String,
    /// 复刻试听参数。限制 1000 字符以内。示例值：`华强怎么还没来`
    #[builder(into)]
    pub text: String,
    /// 音色复刻示例音频。若使用本参数，需同时上传一小段示例音频。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_audio_file_info: Option<AigcAudioCloneInputFileInfo>,
    /// 示例音频对应的文本内容。需确保和音频内容一致，句末需有标点符号做结尾。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prompt_text: Option<String>,
    /// 透传参数。最多 1048576 个字符。示例值：`mypayload`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub payload: Option<String>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mySessionid`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，最长 1000 个字符。示例值：`mySessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`myExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `CreateAigcAudioCloneResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/131627>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcAudioCloneResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `CreateAigcCustomElementRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127544>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcCustomElementRequest {
    /// 主体名称。不能超过 20 个字符。示例值：`my element`
    #[builder(into)]
    pub element_name: String,
    /// 主体描述。不能超过 100 个字符。示例值：`description`
    #[builder(into)]
    pub element_description: String,
    /// 主体正面参考图。支持传入图片 URL（确保可访问）。示例值：`http://my.image.com/element/pic.png`
    #[builder(into)]
    pub element_frontal_image: String,
    /// 主体其他参考列表。至少上传 1 张参考图，至多上传 3 张参考图。
    #[builder(into)]
    pub element_refer_list: Vec<ElementReferInfo>,
}

/// `CreateAigcCustomElementResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127544>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcCustomElementResponse {
    /// 主体 ID。需自行记录下返回的主体 ID。示例值：`8543454323444234222`
    pub element_id: Option<String>,
}

/// `CreateAigcCustomVoiceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/129120>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcCustomVoiceRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`221073`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 音色名称，文本内容最大长度 20 个字符。示例值：`myVoice`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub voice_name: Option<String>,
    /// 音色数据文件获取链接，支持 .mp3 / .wav / .mp4 / .mov 格式的音视频文件。示例值：`myVoiceUrl`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub voice_url: Option<String>,
    /// 历史作品 ID，可通过引用历史作品提供音频素材。示例值：`myVideoId`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub video_id: Option<String>,
    /// 若已开通海外自定义音色库，可传入 True 使用海外自定义音色库。枚举值：True、False。示例值：`True`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_moderation: Option<String>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mySessionId1112`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，任务完成回调将返回该字段值，最长 1000 个字符。示例值：`mySessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
}

/// `CreateAigcCustomVoiceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/129120>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcCustomVoiceResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `CreateAigcQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/133474>
#[derive(Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcQuotaRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000004`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 配额类型。枚举值：Image、Video、Text。示例值：`Image`
    #[builder(into)]
    pub quota_type: String,
    /// 任务的配额数。当 QuotaType 为 Image 时，单位为张；当 QuotaType 为 Video 时，单位为秒；当 QuotaType 为 Text 时，单位为 token 数。示例值：`1000`
    #[builder(into)]
    pub quota_limit: u64,
    /// 仅当 QuotaType=Text 时有效，用于选择需要进行配额限制的 ApiToken。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub api_token: Option<SecretString>,
    /// 配额重置周期。枚举值：Day、Month、Total。示例值：`Month`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub quota_period: Option<String>,
    /// 每月配额的重置日期，仅 QuotaPeriod=Month 时有效。示例值：`15`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub reset_day: Option<u64>,
    /// 是否开启按单个模型设置配额。枚举值：ON、OFF。示例值：`ON`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_quota_switch: Option<String>,
    /// 按单个模型设置的配额，仅 ModelQuotaSwitch=ON 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_quotas: Option<Vec<AigcModelQuota>>,
}

impl std::fmt::Debug for CreateAigcQuotaRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateAigcQuotaRequest")
            .field("sub_app_id", &self.sub_app_id)
            .field("quota_type", &self.quota_type)
            .field("quota_limit", &self.quota_limit)
            .field("api_token", &self.api_token.as_ref().map(|_| "***"))
            .field("quota_period", &self.quota_period)
            .field("reset_day", &self.reset_day)
            .field("model_quota_switch", &self.model_quota_switch)
            .field("model_quotas", &self.model_quotas)
            .finish()
    }
}

impl CreateAigcQuotaRequest {
    /// 暴露 ApiToken 明文。
    pub fn api_token(&self) -> Option<&str> {
        expose_option_secret(&self.api_token)
    }
}

/// `CreateAigcSubjectRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/129192>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcSubjectRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`221073`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 主体名称。示例值：`mySessionName`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subject_name: Option<String>,
    /// 主体图片，至少上传 1 张主体图片。最多支持输入 3 张图。示例值：`["url"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subject_images: Option<Vec<String>>,
    /// 视频参考支持上传 1 个主体视频。示例值：`["**"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subject_videos: Option<Vec<String>>,
    /// 主体音色 Id。示例值：`male-qn-qingse`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub voice_id: Option<String>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mySessionId1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，任务完成回调将返回该字段值，最长 1000 个字符。示例值：`mySessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
}

/// `CreateAigcSubjectResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/129192>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcSubjectResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `DeleteAigcAdvancedCustomElementRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/131377>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAigcAdvancedCustomElementRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[builder(into)]
    pub sub_app_id: u64,
    /// AIGC 高级自定义主体的 ID。示例值：`3089***`
    #[builder(into)]
    pub element_id: String,
}

/// `DeleteAigcQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/133473>
#[derive(Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAigcQuotaRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000004`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 配额类型。枚举值：Image、Video、Text。示例值：`Image`
    #[builder(into)]
    pub quota_type: String,
    /// 仅当 QuotaType=Text 时有效，用于选择需要进行配额限制的 ApiToken。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub api_token: Option<SecretString>,
}

impl std::fmt::Debug for DeleteAigcQuotaRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeleteAigcQuotaRequest")
            .field("sub_app_id", &self.sub_app_id)
            .field("quota_type", &self.quota_type)
            .field("api_token", &self.api_token.as_ref().map(|_| "***"))
            .finish()
    }
}

impl DeleteAigcQuotaRequest {
    /// 暴露 ApiToken 明文。
    pub fn api_token(&self) -> Option<&str> {
        expose_option_secret(&self.api_token)
    }
}

/// `DescribeAigcAdvancedCustomElementsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/131375>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAigcAdvancedCustomElementsRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 分页返回的起始偏移量。将返回第 Offset 到第 Offset+Limit-1 条。默认值：0。Offset 必须是 Limit 的整数倍。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页返回的记录条数。取值范围：[1, 300]。默认值：10。Offset 必须是 Limit 的整数倍。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeAigcAdvancedCustomElementsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/131375>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAigcAdvancedCustomElementsResponse {
    /// AIGC 高级自定义主体信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub element_set: Vec<AigcAdvancedCustomElementInfo>,
    /// 记录总数。示例值：`1`
    pub total_count: Option<u64>,
}

/// `DescribeAigcQuotasRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/133472>
#[derive(Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAigcQuotasRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000004`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 配额类型。枚举值：Image、Video、Text。示例值：`Image`
    #[builder(into)]
    pub quota_type: String,
    /// 仅当 QuotaType=Text 时有效，用于选择需要进行配额限制的 ApiToken。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub api_token: Option<SecretString>,
    /// 分页返回的记录条数，将返回第 Offset 到第 Offset+Limit-1 条。填 0 或不填时默认返回 10 条。取值范围：[0, 100]。默认值：10。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页返回的起始偏移量，默认值：0。将返回第 Offset 到第 Offset+Limit-1 条。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

impl std::fmt::Debug for DescribeAigcQuotasRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DescribeAigcQuotasRequest")
            .field("sub_app_id", &self.sub_app_id)
            .field("quota_type", &self.quota_type)
            .field("api_token", &self.api_token.as_ref().map(|_| "***"))
            .field("limit", &self.limit)
            .field("offset", &self.offset)
            .finish()
    }
}

impl DescribeAigcQuotasRequest {
    /// 暴露 ApiToken 明文。
    pub fn api_token(&self) -> Option<&str> {
        expose_option_secret(&self.api_token)
    }
}

/// `DescribeAigcQuotasResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/133472>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAigcQuotasResponse {
    /// 配额列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub quota_set: Vec<AigcQuotaItem>,
    /// 总条数。示例值：`1`
    pub total_count: Option<u64>,
}

/// `ModifyAigcQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/133471>
#[derive(Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAigcQuotaRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000004`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 配额类型。枚举值：Image、Video、Text。示例值：`Image`
    #[builder(into)]
    pub quota_type: String,
    /// 任务的配额数。当 QuotaType 为 Image 时，单位为张；当 QuotaType 为 Video 时，单位为秒；当 QuotaType 为 Text 时，单位为 token 数。示例值：`2000`
    #[builder(into)]
    pub quota_limit: u64,
    /// 仅当 QuotaType=Text 时有效，用于选择需要进行配额限制的 ApiToken。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub api_token: Option<SecretString>,
    /// 配额重置周期。枚举值：Day、Month、Total。示例值：`Month`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub quota_period: Option<String>,
    /// 每月配额的重置日期，仅 QuotaPeriod=Month 时有效。示例值：`15`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub reset_day: Option<u64>,
    /// 是否开启按单个模型设置配额。枚举值：ON、OFF。示例值：`OFF`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_quota_switch: Option<String>,
    /// 按单个模型设置的配额，仅 ModelQuotaSwitch=ON 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_quotas: Option<Vec<AigcModelQuota>>,
}

impl std::fmt::Debug for ModifyAigcQuotaRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModifyAigcQuotaRequest")
            .field("sub_app_id", &self.sub_app_id)
            .field("quota_type", &self.quota_type)
            .field("quota_limit", &self.quota_limit)
            .field("api_token", &self.api_token.as_ref().map(|_| "***"))
            .field("quota_period", &self.quota_period)
            .field("reset_day", &self.reset_day)
            .field("model_quota_switch", &self.model_quota_switch)
            .field("model_quotas", &self.model_quotas)
            .finish()
    }
}

impl ModifyAigcQuotaRequest {
    /// 暴露 ApiToken 明文。
    pub fn api_token(&self) -> Option<&str> {
        expose_option_secret(&self.api_token)
    }
}

/// `CreateAigcApiTokenRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128054>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcApiTokenRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251006666`
    #[builder(into)]
    pub sub_app_id: u64,
}

/// `CreateAigcApiTokenResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128054>
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcApiTokenResponse {
    /// API 的 Token。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub api_token: Option<SecretString>,
}

impl std::fmt::Debug for CreateAigcApiTokenResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateAigcApiTokenResponse")
            .field("api_token", &self.api_token.as_ref().map(|_| "***"))
            .finish()
    }
}

impl CreateAigcApiTokenResponse {
    /// 暴露 API Token 明文。
    pub fn api_token(&self) -> Option<&str> {
        expose_option_secret(&self.api_token)
    }
}

/// `CreateAigcVideoRedrawTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/130726>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAigcVideoRedrawTaskRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`221073`
    #[builder(into)]
    pub sub_app_id: u64,
    /// AIGC 视频转绘任务的输入视频的文件信息。输入视频时长需短于 90 秒，大小在 2GB 内。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_info: Option<AigcVideoRedrawTaskInputFileInfo>,
    /// AIGC 视频转绘任务参数信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_info: Option<AigcVideoRedrawTaskInfo>,
    /// AIGC 视频转绘任务的输出媒体文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<AigcVideoRedrawOutputConfig>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mySessionId`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，最长 1000 个字符。示例值：`mySessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`myExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `CreateAigcVideoRedrawTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/130726>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAigcVideoRedrawTaskResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `CreateSceneAigcImageTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126968>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSceneAigcImageTaskRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 场景化生图参数配置。
    pub scene_info: AigcImageSceneInfo,
    /// 输入图片列表，支持的图片格式：jpg、jpeg、png、webp。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_infos: Option<Vec<SceneAigcImageTaskInputFileInfo>>,
    /// 场景化生图任务的输出媒体文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<SceneAigcImageOutputConfig>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mysession`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，最长 1000 个字符。示例值：`mySessionContext`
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

/// `CreateSceneAigcImageTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126968>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSceneAigcImageTaskResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `CreateSceneAigcVideoTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127542>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSceneAigcVideoTaskRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 场景化生视频参数配置。
    pub scene_info: AigcVideoSceneInfo,
    /// 场景化生视频任务的输出媒体文件配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<SceneAigcVideoOutputConfig>,
    /// 输入图片列表，支持的图片格式：jpg、jpeg、png、webp。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_infos: Option<Vec<SceneAigcVideoTaskInputFileInfo>>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`mysession`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，最长 1000 个字符。示例值：`mySessionContext`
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
    /// 用户自定义 prompt。示例值：`my prompt`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prompt: Option<String>,
}

/// `CreateSceneAigcVideoTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/127542>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSceneAigcVideoTaskResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `DeleteAigcApiTokenRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128053>
#[derive(Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAigcApiTokenRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251006666`
    #[builder(into)]
    pub sub_app_id: u64,
    /// API 的 Token。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub api_token: SecretString,
}

impl std::fmt::Debug for DeleteAigcApiTokenRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeleteAigcApiTokenRequest")
            .field("sub_app_id", &self.sub_app_id)
            .field("api_token", &"***")
            .finish()
    }
}

impl DeleteAigcApiTokenRequest {
    /// 暴露 API Token 明文。
    pub fn api_token(&self) -> &str {
        self.api_token.expose_secret()
    }
}

/// `DescribeAigcApiTokensRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128052>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAigcApiTokensRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251006666`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeAigcApiTokensResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128052>
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAigcApiTokensResponse {
    /// API Token 列表。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        default,
        deserialize_with = "tencent_cloud_common::null_to_default",
        serialize_with = "serialize_secret_vec"
    )]
    pub api_tokens: Vec<SecretString>,
    /// ExtInfo 信息，和 API Token 列表一一对应。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ext_infos: Vec<String>,
}

impl std::fmt::Debug for DescribeAigcApiTokensResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DescribeAigcApiTokensResponse")
            .field(
                "api_tokens",
                &self.api_tokens.iter().map(|_| "***").collect::<Vec<_>>(),
            )
            .field("ext_infos", &self.ext_infos)
            .finish()
    }
}

impl DescribeAigcApiTokensResponse {
    /// 暴露 API Token 列表明文。
    pub fn api_tokens(&self) -> Vec<&str> {
        self.api_tokens
            .iter()
            .map(ExposeSecret::expose_secret)
            .collect()
    }
}

/// `DescribeAigcFaceInfoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128051>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAigcFaceInfoRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 需要获取人脸信息的输入视频信息，最多包含一个文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_infos: Option<Vec<AigcFaceInputFileInfo>>,
}

/// `DescribeAigcFaceInfoResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/128051>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAigcFaceInfoResponse {
    /// 人脸信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub face_info_set: Vec<AigcFaceInfo>,
}

/// `DescribeAigcFaceInfoAsyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/132709>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAigcFaceInfoAsyncRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`250000002`
    #[builder(into)]
    pub sub_app_id: u64,
    /// 需要获取人脸信息的输入视频信息，最多包含一个文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_infos: Option<Vec<AigcFaceInputFileInfo>>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，最长 1000 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
}

/// `DescribeAigcFaceInfoAsyncResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/132709>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAigcFaceInfoAsyncResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `UpdateAigcApiTokenRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/134238>
#[derive(Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateAigcApiTokenRequest {
    /// 要更新的 Api Key。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub api_token: SecretString,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251441341`
    #[builder(into)]
    pub sub_app_id: u64,
    /// Merge（默认，对 ExtInfo JSON 按顶层 key 合并）、Overwrite（直接覆盖）。示例值：`Merge`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub action_type: Option<String>,
    /// ip 白名单和模型白名单，用 json 保存。示例值：`{"ip":{"9.134.4.21":true}}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

impl std::fmt::Debug for UpdateAigcApiTokenRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateAigcApiTokenRequest")
            .field("api_token", &"***")
            .field("sub_app_id", &self.sub_app_id)
            .field("action_type", &self.action_type)
            .field("ext_info", &self.ext_info)
            .finish()
    }
}

impl UpdateAigcApiTokenRequest {
    /// 暴露 API Token 明文。
    pub fn api_token(&self) -> &str {
        self.api_token.expose_secret()
    }
}

/// `TextToSpeechSyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137491>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TextToSpeechSyncRequest {
    /// 合成文本，语音合成时必填，文本长度不超过 2000 字节。示例值：`种子在土里沉默，是为了破土时的惊雷。`
    #[builder(into)]
    pub text: String,
    /// 音色 Id，指定音色合成时填写，支持系统音色和设计、克隆音色。示例值：`EXAVITQu4vr4xnSDxMaL`
    #[builder(into)]
    pub voice_id: String,
    /// 模型系列，区分大小写，默认 MiniMax。枚举值：MiniMax、ElevenLabs。示例值：`MiniMax`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_name: Option<String>,
    /// 模型版本，不填时使用该模型系列的默认版本。示例值：`custom-model-ll-mlv2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_version: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`221***`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<String>,
    /// 语言增强，如 "zh" "en" "auto"，默认 "auto"。示例值：`zh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub language_boost: Option<String>,
    /// 输出相关参数，可以指定输出形式等。默认输出音频 URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<TextToSpeechSyncOutputOption>,
    /// ExtParam 是 JSON 字符串字段，用于指定各模型的高级合成参数。示例值：`{"model": "minimax-speech-2.8-turbo"}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_param: Option<String>,
}

/// `TextToSpeechSyncResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137491>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TextToSpeechSyncResponse {
    /// 合成音频的 base64 编码，wav 格式。
    pub audio_data: Option<String>,
    /// 合成音频 url，有效期 24 小时。
    pub audio_url: Option<String>,
    /// 扩展信息，json 字符串。duration: 结果音频时长，单位秒。
    pub ext_info: Option<String>,
}

/// `TextToSpeechAsyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137247>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TextToSpeechAsyncRequest {
    /// 语音合成文本。示例值：`语音合成测试`
    #[builder(into)]
    pub text: String,
    /// 音色 ID。
    #[builder(into)]
    pub voice_id: String,
    /// 模型系列，区分大小写，默认 MiniMax。枚举值：MiniMax、ElevenLabs。示例值：`MiniMax`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_name: Option<String>,
    /// 模型版本，不填时使用该模型系列的默认版本。示例值：`custom-model-ll-v3`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_version: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`260***028`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<String>,
    /// 语言增强，如 "zh" "en" "auto"，默认 "auto"。示例值：`zh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub language_boost: Option<String>,
    /// ExtParam 是 JSON 字符串字段，用于指定各模型的高级合成参数。示例值：`{"voice_setting":{"speed": 1.5}}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_param: Option<String>,
    /// 输出相关参数，可以指定输出形式等。默认输出音频 url。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<TextToSpeechAsyncOutputOption>,
    /// 标识来源上下文，用于透传用户请求信息，最长 1000 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于任务去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
}

/// `TextToSpeechAsyncResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137247>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TextToSpeechAsyncResponse {
    /// 任务 ID，使用该 ID 查询结果。
    pub task_id: Option<String>,
}

/// `UpdateVoiceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137246>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateVoiceRequest {
    /// 音色 Id。
    #[builder(into)]
    pub voice_id: String,
    /// 更新音色字段。
    pub voice_fields: VoiceUpdateFields,
    /// 模型名，不填默认为 MiniMax 模型。枚举值：MiniMax、ElevenLabs。示例值：`ElevenLabs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_name: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`260***028`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<String>,
    /// 扩展参数，json 字符串。示例值：`{"engine": "auto"}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_param: Option<String>,
}

/// `UpdateVoiceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137246>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpdateVoiceResponse {
    /// 更新后的音色信息。
    pub voice: Option<VoiceInfo>,
}

/// `DesignVoiceAsyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137248>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DesignVoiceAsyncRequest {
    /// 音色描述。示例值：`严肃女声`
    #[builder(into)]
    pub prompt: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`221157`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<String>,
    /// 模型名，不填默认为 MiniMax 模型。枚举值：MiniMax、ElevenLabs。示例值：`ElevenLabs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_name: Option<String>,
    /// 音色设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<VoiceSettings>,
    /// 试听合成文本，最大 500 字符。示例值：`种子在土里沉默，是为了破土时的惊雷。`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub preview_text: Option<String>,
    /// ExtParam JSON 字符串字段，用于指定各模型的高级设计参数。示例值：`{"auto_generate_text":true}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_param: Option<String>,
    /// 标识来源上下文，用于透传用户请求信息，最长 1000 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于任务去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
}

/// `DesignVoiceAsyncResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137248>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DesignVoiceAsyncResponse {
    /// 任务 id，查询任务时使用。
    pub task_id: Option<String>,
}

/// `DescribeVoicesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137249>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeVoicesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`260***028`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<String>,
    /// 模型名，不填默认为 MiniMax 模型。枚举值：MiniMax、ElevenLabs。示例值：`ElevenLabs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_name: Option<String>,
    /// 音色 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub voice_id: Option<String>,
    /// 音色类别。枚举值：system、clone、design、all（默认）。示例值：`clone`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub voice_type: Option<String>,
    /// 音色名。示例值：`音色`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub voice_name: Option<String>,
    /// 音色描述。示例值：`音色`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 性别。枚举值：male、female、unknown。示例值：`male`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub gender: Option<String>,
    /// 年龄。枚举值：child、teenager、youth、middle_aged、senior、unknown。示例值：`child`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub age: Option<String>,
    /// 语言。示例值：`["zh"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub languages: Option<Vec<String>>,
    /// 标签。示例值：`["磁性"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub labels: Option<Vec<String>>,
    /// 场景。示例值：`["解说"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scenes: Option<Vec<String>>,
    /// 扩展参数，json 字符串。示例值：`{ "labels": ["温柔"] }`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_param: Option<String>,
}

/// `DescribeVoicesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137249>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeVoicesResponse {
    /// 可用音色列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub voices: Vec<VoiceInfo>,
    /// 可用音色总数。示例值：`2`
    pub total_count: Option<u64>,
    /// 可用音色槽位信息。
    pub voice_slot: Option<VoiceSlotInfo>,
}

/// `DeleteVoiceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137250>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteVoiceRequest {
    /// 音色 Id。
    #[builder(into)]
    pub voice_id: String,
    /// 模型名，不填默认为 MiniMax 模型。枚举值：MiniMax、ElevenLabs。示例值：`ElevenLabs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_name: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`260***028`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<String>,
}

/// `CloneVoiceAsyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137251>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CloneVoiceAsyncRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`260***028`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<String>,
    /// 模型名，不填默认为 MiniMax 模型。枚举值：MiniMax、ElevenLabs。示例值：`ElevenLabs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_name: Option<String>,
    /// 克隆音频 base64 编码。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_data: Option<String>,
    /// 克隆音频 Url，AudioData 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_url: Option<String>,
    /// 克隆文件 FileID，AudioData 及 AudioUrl 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_file_id: Option<String>,
    /// 语言增强，如 "zh" "en" "auto"，默认 "auto"。示例值：`zh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub language_boost: Option<String>,
    /// ExtParam JSON 字符串字段，用于指定各模型的高级音色参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_param: Option<String>,
    /// 标识来源上下文，用于透传用户请求信息，最长 1000 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于任务去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
}

/// `CloneVoiceAsyncResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137251>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneVoiceAsyncResponse {
    /// 任务 ID，使用该 ID 查询结果。
    pub task_id: Option<String>,
}

/// `CloneVoiceSyncRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137492>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CloneVoiceSyncRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`221***`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<String>,
    /// 模型名，不填默认为 MiniMax 模型。枚举值：MiniMax、ElevenLabs。示例值：`ElevenLabs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_name: Option<String>,
    /// 克隆音频 base64 编码。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_data: Option<String>,
    /// 克隆音频 Url，AudioData 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_url: Option<String>,
    /// 克隆文件 FileID，AudioData 及 AudioUrl 为空时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_file_id: Option<String>,
    /// 语言增强，如 "zh" "en" "auto"，默认 "auto"。示例值：`zh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub language_boost: Option<String>,
    /// ExtParam JSON 字符串字段，用于指定各模型的高级音色参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_param: Option<String>,
}

/// `CloneVoiceSyncResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/137492>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneVoiceSyncResponse {
    /// 克隆得到的音色。
    pub voice_id: Option<String>,
    /// 试听音频。
    pub demo_audio: Option<String>,
    /// 拓展信息。示例值：`{"audio_length":0,"word_count":34}`
    pub ext_info: Option<String>,
}

/// `DescribeAigcWhitelistRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/140969>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAigcWhitelistRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000`
    #[builder(into)]
    pub sub_app_id: u64,
    /// AIGC 任务类型。枚举值：Image、Video。示例值：`Video`
    #[builder(into)]
    pub aigc_type: String,
}

/// `DescribeAigcWhitelistResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/140969>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAigcWhitelistResponse {
    /// AIGC 任务类型。枚举值：Image、Video。示例值：`Video`
    pub aigc_type: Option<String>,
    /// 模型白名单开关。枚举值：ON、OFF。示例值：`ON`
    pub model_whitelist_switch: Option<String>,
    /// 模型白名单列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub model_whitelist: Vec<AigcWhitelistModel>,
    /// IP 白名单开关。枚举值：ON、OFF。示例值：`ON`
    pub ip_whitelist_switch: Option<String>,
    /// IP 白名单的 CIDR 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ip_whitelist: Vec<String>,
}

/// `SetAigcWhitelistRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/140968>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SetAigcWhitelistRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`200000`
    #[builder(into)]
    pub sub_app_id: u64,
    /// AIGC 任务类型。枚举值：Image、Video。示例值：`Video`
    #[builder(into)]
    pub aigc_type: String,
    /// 模型白名单开关。枚举值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub model_whitelist_switch: String,
    /// IP 白名单开关。枚举值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub ip_whitelist_switch: String,
    /// 模型白名单列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub model_whitelist: Option<Vec<AigcWhitelistModel>>,
    /// IP 白名单的 CIDR 列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ip_whitelist: Option<Vec<String>>,
}

/// `VideoDepthEstimationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/139591>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct VideoDepthEstimationRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 输入视频地址。支持 `vod://{FileId}`、`http(s)://...`、`data:{mime};base64,{payload}`。示例值：`https://example.com/video.mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub url: Option<String>,
    /// 输出存储配置。不传时为临时存储。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<VideoDepthEstimationOutputConfig>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。示例值：`SessionId`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，任务完成回调将返回该字段值，最长 1000 个字符。示例值：`SessionContext`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。示例值：`{"ExtParameters": ""}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `VideoDepthEstimationResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/139591>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoDepthEstimationResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `CloneViralRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/142592>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CloneViralRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`250000002`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 参考视频，有且只能有一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_infos: Option<Vec<CloneViralInputFileInfo>>,
    /// 生成模式。枚举值：script、motion。默认值：script。示例值：`motion`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mode: Option<String>,
    /// 产品信息。当生成模式为 script 和 motion 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<CloneViralProduct>,
    /// 内容/风格相关参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<CloneViralContent>,
    /// 模特形象相关参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub persona: Option<CloneViralPersona>,
    /// 其他参考素材（如背景、服装）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<CloneViralReference>,
    /// 输出配置信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<CloneViralOutputConfig>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息，最长 1000 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 保留字段，特殊用途时使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
}

/// `CloneViralResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/142592>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneViralResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}
