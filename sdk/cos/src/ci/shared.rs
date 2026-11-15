//! 数据万象媒体处理共用结构
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/115937>

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 媒体处理输出位置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct CiMediaOutput {
    /// 存储桶地域
    #[builder(into)]
    #[serde(rename = "Region", default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    /// 存储桶名称
    #[builder(into)]
    #[serde(rename = "Bucket", default, skip_serializing_if = "Option::is_none")]
    pub bucket: Option<String>,

    /// 结果对象键
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,

    /// 雪碧图对象键（截图等）
    #[builder(into)]
    #[serde(
        rename = "SpriteObject",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sprite_object: Option<String>,

    /// 人声结果对象键（人声分离）
    #[builder(into)]
    #[serde(rename = "AuObject", default, skip_serializing_if = "Option::is_none")]
    pub au_object: Option<String>,

    /// Bass 声结果对象键（人声分离 MusicMode）
    #[builder(into)]
    #[serde(
        rename = "BassObject",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub bass_object: Option<String>,

    /// 鼓声结果对象键（人声分离 MusicMode）
    #[builder(into)]
    #[serde(
        rename = "DrumObject",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub drum_object: Option<String>,
}

/// 回调通知配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct NotifyConfig {
    /// 回调开关：`On` / `Off`（队列更新等场景）
    #[builder(into)]
    #[serde(rename = "State", default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,

    /// 回调地址
    #[builder(into)]
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// 回调类型：`Url` / `TDMQ` / `Kafka`
    #[builder(into)]
    #[serde(rename = "Type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,

    /// 回调事件，逗号分隔（如 `TaskFinish,WorkflowFinish`）
    #[builder(into)]
    #[serde(rename = "Event", default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,

    /// 回调格式：`XML` / `JSON`
    #[builder(into)]
    #[serde(
        rename = "ResultFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub result_format: Option<String>,

    /// TDMQ 所属地域
    #[builder(into)]
    #[serde(rename = "MqRegion", default, skip_serializing_if = "Option::is_none")]
    pub mq_region: Option<String>,

    /// TDMQ 模式：`Topic` / `Queue`
    #[builder(into)]
    #[serde(rename = "MqMode", default, skip_serializing_if = "Option::is_none")]
    pub mq_mode: Option<String>,

    /// TDMQ 主题名称
    #[builder(into)]
    #[serde(rename = "MqName", default, skip_serializing_if = "Option::is_none")]
    pub mq_name: Option<String>,

    /// Kafka 回调配置
    #[serde(
        rename = "KafkaConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub kafka_config: Option<KafkaConfig>,
}

/// Kafka 回调配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct KafkaConfig {
    /// Kafka 园区
    #[builder(into)]
    #[serde(rename = "Region", default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    /// 实例 ID
    #[builder(into)]
    #[serde(
        rename = "InstanceId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub instance_id: Option<String>,

    /// Topic 名称
    #[builder(into)]
    #[serde(rename = "Topic", default, skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
}

/// TDMQ 回调配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct CallBackMqConfig {
    /// 消息队列园区（如 `sh` / `bj` / `gz`）
    #[builder(into)]
    #[serde(rename = "MqRegion")]
    pub mq_region: String,

    /// 使用模式：`Topic` / `Queue`
    #[builder(into)]
    #[serde(rename = "MqMode")]
    pub mq_mode: String,

    /// 主题名称
    #[builder(into)]
    #[serde(rename = "MqName")]
    pub mq_name: String,
}

/// 按对象上传时间过滤
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct TimeInterval {
    /// 开始时间，格式 `%Y-%m-%dT%H:%m:%S%z`
    #[builder(into)]
    #[serde(rename = "Start", default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,

    /// 结束时间，格式 `%Y-%m-%dT%H:%m:%S%z`
    #[builder(into)]
    #[serde(rename = "End", default, skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

/// 工作流 / 任务结果对象信息
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CiObjectInfo {
    /// 输出对象名
    #[serde(rename = "ObjectName", default)]
    pub object_name: Option<String>,
    /// 输出对象 URL

    #[serde(rename = "ObjectUrl", default)]
    pub object_url: Option<String>,
    /// 输入对象名

    #[serde(rename = "InputObjectName", default)]
    pub input_object_name: Option<String>,

    /// 错误码；仅失败时返回
    #[serde(rename = "Code", default)]
    pub code: Option<String>,

    /// 错误描述；仅失败时返回
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
}

/// 任务结果详情
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CiResultInfo {
    /// 输出对象数量
    #[serde(rename = "ObjectCount", default)]
    pub object_count: Option<String>,
    /// 雪碧图对象数量

    #[serde(rename = "SpriteObjectCount", default)]
    pub sprite_object_count: Option<String>,
    /// 对象信息

    #[serde(rename = "ObjectInfo", default)]
    pub object_info: Vec<CiObjectInfo>,
    /// 雪碧图对象信息

    #[serde(rename = "SpriteObjectInfo", default)]
    pub sprite_object_info: Vec<CiObjectInfo>,
}

/// 文件后缀过滤器
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ExtFilter {
    /// 是否开启后缀过滤
    #[builder(into)]
    #[serde(rename = "State", default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// 视频信息

    #[serde(rename = "Video", default, skip_serializing_if = "Option::is_none")]
    pub video: Option<bool>,
    /// 音频信息

    #[serde(rename = "Audio", default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<bool>,
    /// 图片信息

    #[serde(rename = "Image", default, skip_serializing_if = "Option::is_none")]
    pub image: Option<bool>,

    #[serde(
        rename = "ContentType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 是否按 Content-Type 过滤
    pub content_type: Option<bool>,
    /// 是否启用自定义后缀

    #[serde(rename = "Custom", default, skip_serializing_if = "Option::is_none")]
    pub custom: Option<bool>,

    /// 自定义后缀，逗号分隔
    #[builder(into)]
    #[serde(
        rename = "CustomExts",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 自定义后缀，逗号分隔
    pub custom_exts: Option<String>,
    /// 是否匹配全部文件

    #[serde(rename = "AllFile", default, skip_serializing_if = "Option::is_none")]
    pub all_file: Option<bool>,
}
