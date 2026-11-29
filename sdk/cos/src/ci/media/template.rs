//! 媒体转码模板（Transcode / TranscodePro / HighSpeedHd）
//!
//! 官方文档：
//! - 创建转码模板：COS <https://cloud.tencent.com/document/product/436/119463> · CI <https://cloud.tencent.com/document/product/460/84733>
//! - 更新转码模板：COS <https://cloud.tencent.com/document/product/436/119465> · CI <https://cloud.tencent.com/document/product/460/84754>
//! - 创建/更新 Pro：COS <https://cloud.tencent.com/document/product/436/119464> / <https://cloud.tencent.com/document/product/436/119466>
//!   · CI <https://cloud.tencent.com/document/product/460/84732> / <https://cloud.tencent.com/document/product/460/84753>
//! - 创建/更新极速高清：COS <https://cloud.tencent.com/document/product/436/119473> / <https://cloud.tencent.com/document/product/436/119474>
//!   · CI <https://cloud.tencent.com/document/product/460/84723> / <https://cloud.tencent.com/document/product/460/84746>

use bon::Builder;

use super::params::*;
use crate::FromHttpResponse;

/// 创建 / 更新转码模板请求（Tag=`Transcode`）
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaTranscodeTemplateRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[builder(into)]
    #[serde(rename = "Name")]
    /// 名称
    pub name: String,
    #[serde(rename = "Container")]
    /// 封装格式
    pub container: MediaContainer,
    #[serde(rename = "Video", default, skip_serializing_if = "Option::is_none")]
    /// 视频参数
    pub video: Option<MediaVideo>,
    #[serde(rename = "Audio", default, skip_serializing_if = "Option::is_none")]
    /// 音频参数
    pub audio: Option<MediaAudio>,
    #[serde(
        rename = "TransConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 转码配置
    pub trans_config: Option<MediaTransConfig>,
    #[serde(
        rename = "TimeInterval",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 时间区间
    pub time_interval: Option<MediaTimeInterval>,
    #[serde(rename = "AudioMix", default, skip_serializing_if = "Option::is_none")]
    /// 混音参数
    pub audio_mix: Option<MediaAudioMix>,
    #[builder(default)]
    #[serde(
        rename = "AudioMixArray",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    /// 混音参数数组
    pub audio_mix_array: Vec<MediaAudioMix>,
    #[builder(into)]
    #[serde(
        rename = "StdExtInfo",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// std ext info
    pub std_ext_info: Option<String>,
}

impl Default for CreateMediaTranscodeTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "Transcode".into(),
            name: String::new(),
            container: MediaContainer::default(),
            video: None,
            audio: None,
            trans_config: None,
            time_interval: None,
            audio_mix: None,
            audio_mix_array: Vec::new(),
            std_ext_info: None,
        }
    }
}

impl CreateMediaTranscodeTemplateRequest {
    /// 便捷：指定名称与封装格式
    pub fn new(name: impl Into<String>, format: impl Into<String>) -> Self {
        Self {
            tag: "Transcode".into(),
            name: name.into(),
            container: MediaContainer {
                format: format.into(),
                clip_config: None,
            },
            ..Default::default()
        }
    }

    /// 切换为极速高清模板 Tag
    pub fn high_speed_hd(mut self) -> Self {
        self.tag = "HighSpeedHd".into();
        self
    }

    /// 切换为广电 Pro 模板 Tag
    pub fn transcode_pro(mut self) -> Self {
        self.tag = "TranscodePro".into();
        self
    }
}

/// 模板详情
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaTranscodeTemplate {
    #[serde(rename = "TemplateId", default)]
    /// 模板 ID
    pub template_id: Option<String>,
    #[serde(rename = "Name", default)]
    /// 名称
    pub name: Option<String>,
    #[serde(rename = "BucketId", default)]
    /// 所属存储桶
    pub bucket_id: Option<String>,
    #[serde(rename = "Category", default)]
    /// 模板属性（Custom / Official）
    pub category: Option<String>,
    #[serde(rename = "Tag", default)]
    /// Tag
    pub tag: Option<String>,
    #[serde(rename = "UpdateTime", default)]
    /// 更新时间
    pub update_time: Option<String>,
    #[serde(rename = "CreateTime", default)]
    /// 创建时间
    pub create_time: Option<String>,
    #[serde(rename = "Container", default)]
    /// 封装格式
    pub container: Option<MediaContainer>,
    #[serde(rename = "Video", default)]
    /// 视频参数
    pub video: Option<MediaVideo>,
    #[serde(rename = "Audio", default)]
    /// 音频参数
    pub audio: Option<MediaAudio>,
    #[serde(rename = "TransConfig", default)]
    /// 转码配置
    pub trans_config: Option<MediaTransConfig>,
    #[serde(rename = "TimeInterval", default)]
    /// 时间区间
    pub time_interval: Option<MediaTimeInterval>,
}

/// 创建 / 更新模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaTranscodeTemplateResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "Template", default)]
    /// 模板详情
    pub template: Option<MediaTranscodeTemplate>,
}
