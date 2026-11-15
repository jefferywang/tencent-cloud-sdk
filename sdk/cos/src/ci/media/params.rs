//! 媒体处理共用参数（转码 / 水印 / MediaInfo 等）

use bon::Builder;

/// 封装格式
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaContainer {
    /// 封装格式：`mp4` / `hls` / `flv` 等
    #[builder(into)]
    #[serde(rename = "Format")]
    pub format: String,

    /// HLS/DASH 分片配置
    #[serde(
        rename = "ClipConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub clip_config: Option<MediaClipConfig>,
}

/// 分片配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaClipConfig {
    /// 分片时长（秒）
    #[builder(into)]
    #[serde(rename = "Duration", default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
}

/// 视频流参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideo {
    /// 编码：`H.264` / `H.265` / `AV1` 等
    #[builder(into)]
    #[serde(rename = "Codec", default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    /// Profile
    #[builder(into)]
    #[serde(rename = "Profile", default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// 码率 Kbps
    #[builder(into)]
    #[serde(rename = "Bitrate", default, skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<String>,
    /// 宽
    #[builder(into)]
    #[serde(rename = "Width", default, skip_serializing_if = "Option::is_none")]
    pub width: Option<String>,
    /// 高
    #[builder(into)]
    #[serde(rename = "Height", default, skip_serializing_if = "Option::is_none")]
    pub height: Option<String>,
    /// 帧率
    #[builder(into)]
    #[serde(rename = "Fps", default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<String>,
    /// 预设
    #[builder(into)]
    #[serde(rename = "Preset", default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    /// Gop
    #[builder(into)]
    #[serde(rename = "Gop", default, skip_serializing_if = "Option::is_none")]
    pub gop: Option<String>,
    /// Crf
    #[builder(into)]
    #[serde(rename = "Crf", default, skip_serializing_if = "Option::is_none")]
    pub crf: Option<String>,
    /// Maxrate
    #[builder(into)]
    #[serde(rename = "Maxrate", default, skip_serializing_if = "Option::is_none")]
    pub maxrate: Option<String>,
    /// 是否删除视频流
    #[builder(into)]
    #[serde(rename = "Remove", default, skip_serializing_if = "Option::is_none")]
    pub remove: Option<String>,
    /// 动图仅保留关键帧（`true` / `false`）
    #[builder(into)]
    #[serde(
        rename = "AnimateOnlyKeepKeyFrame",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub animate_only_keep_key_frame: Option<String>,
    /// 动图抽帧间隔时间
    #[builder(into)]
    #[serde(
        rename = "AnimateTimeIntervalOfFrame",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub animate_time_interval_of_frame: Option<String>,
    /// 动图抽取帧数
    #[builder(into)]
    #[serde(
        rename = "AnimateFramesPerSecond",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub animate_frames_per_second: Option<String>,
    /// 质量（动图等）
    #[builder(into)]
    #[serde(rename = "Quality", default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
}

/// 音频流参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaAudio {
    /// 编码
    #[builder(into)]
    #[serde(rename = "Codec", default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    /// 采样率
    #[builder(into)]
    #[serde(
        rename = "Samplerate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub samplerate: Option<String>,
    /// 码率
    #[builder(into)]
    #[serde(rename = "Bitrate", default, skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<String>,
    /// 声道数
    #[builder(into)]
    #[serde(rename = "Channels", default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<String>,
    /// 是否删除音频流
    #[builder(into)]
    #[serde(rename = "Remove", default, skip_serializing_if = "Option::is_none")]
    pub remove: Option<String>,
}

/// 转码时间区间
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaTimeInterval {
    /// 开始时间（秒）
    #[builder(into)]
    #[serde(rename = "Start", default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    /// 持续时间（秒）
    #[builder(into)]
    #[serde(rename = "Duration", default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
}

/// 转码配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaTransConfig {
    /// 分辨率调整：`scale` / `pad`
    #[builder(into)]
    #[serde(
        rename = "AdjDarMethod",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub adj_dar_method: Option<String>,
    /// 是否删除元信息
    #[builder(into)]
    #[serde(
        rename = "IsCheckReso",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_check_reso: Option<String>,
    /// 初始转码分片数（边转边播）
    #[builder(into)]
    #[serde(
        rename = "InitialClipNum",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub initial_clip_num: Option<String>,
    /// 输出对象标签
    #[builder(into)]
    #[serde(rename = "CosTag", default, skip_serializing_if = "Option::is_none")]
    pub cos_tag: Option<String>,
    /// HLS 加密
    #[serde(
        rename = "HlsEncrypt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub hls_encrypt: Option<MediaHlsEncrypt>,
    /// AIGC 元数据
    #[serde(
        rename = "AIGCMetadata",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub aigc_metadata: Option<MediaAigcMetadata>,
}

/// HLS 加密配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaHlsEncrypt {
    /// `true` / `false`
    #[builder(into)]
    #[serde(
        rename = "IsHlsEncrypt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_hls_encrypt: Option<String>,
    /// 加密 key
    #[builder(into)]
    #[serde(rename = "UriKey", default, skip_serializing_if = "Option::is_none")]
    pub uri_key: Option<String>,
}

/// AIGC 元数据标识
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaAigcMetadata {
    /// 生成合成标签
    #[builder(into)]
    #[serde(rename = "Label")]
    pub label: String,
    /// 生产方标识
    #[builder(into)]
    #[serde(
        rename = "ContentProducer",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub content_producer: Option<String>,
    /// 生产编号
    #[builder(into)]
    #[serde(rename = "ProduceID", default, skip_serializing_if = "Option::is_none")]
    pub produce_id: Option<String>,
    /// 预留字段1（Base64）
    #[builder(into)]
    #[serde(
        rename = "ReservedCode1",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub reserved_code1: Option<String>,
    /// 传播方标识
    #[builder(into)]
    #[serde(
        rename = "ContentPropagator",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub content_propagator: Option<String>,
    /// 传播编号
    #[builder(into)]
    #[serde(
        rename = "PropagateID",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub propagate_id: Option<String>,
    /// 预留字段2（Base64）
    #[builder(into)]
    #[serde(
        rename = "ReservedCode2",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub reserved_code2: Option<String>,
}

/// 混音参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaAudioMix {
    /// 混音音频 URL
    #[builder(into)]
    #[serde(rename = "AudioSource")]
    pub audio_source: String,
    /// 混音模式
    #[builder(into)]
    #[serde(rename = "MixMode", default, skip_serializing_if = "Option::is_none")]
    pub mix_mode: Option<String>,
    /// 是否替换原音频
    #[builder(into)]
    #[serde(rename = "Replace", default, skip_serializing_if = "Option::is_none")]
    pub replace: Option<String>,
}

/// 数字水印
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaDigitalWatermark {
    /// 水印内容
    #[builder(into)]
    #[serde(rename = "Message")]
    pub message: String,
    /// 类型：`Text`
    #[builder(into)]
    #[serde(rename = "Type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// 版本
    #[builder(into)]
    #[serde(rename = "Version", default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// 是否忽略错误
    #[builder(into)]
    #[serde(
        rename = "IgnoreError",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub ignore_error: Option<String>,
}

/// 水印参数（文字 / 图片）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaWatermark {
    /// `Text` / `Image`
    #[builder(into)]
    #[serde(rename = "Type")]
    pub r#type: String,
    /// 定位方式
    #[builder(into)]
    #[serde(rename = "LocMode", default, skip_serializing_if = "Option::is_none")]
    pub loc_mode: Option<String>,
    /// Dx
    #[builder(into)]
    #[serde(rename = "Dx", default, skip_serializing_if = "Option::is_none")]
    pub dx: Option<String>,
    /// Dy
    #[builder(into)]
    #[serde(rename = "Dy", default, skip_serializing_if = "Option::is_none")]
    pub dy: Option<String>,
    /// 位置
    #[builder(into)]
    #[serde(rename = "Pos", default, skip_serializing_if = "Option::is_none")]
    pub pos: Option<String>,
    /// 开始时间
    #[builder(into)]
    #[serde(rename = "StartTime", default, skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// 结束时间
    #[builder(into)]
    #[serde(rename = "EndTime", default, skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// 滑动配置
    #[serde(
        rename = "SlideConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub slide_config: Option<MediaWatermarkSlideConfig>,
    /// 文字水印
    #[serde(rename = "Text", default, skip_serializing_if = "Option::is_none")]
    pub text: Option<MediaWatermarkText>,
    /// 图片水印
    #[serde(rename = "Image", default, skip_serializing_if = "Option::is_none")]
    pub image: Option<MediaWatermarkImage>,
}

/// 水印滑动配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaWatermarkSlideConfig {
    /// `Default` / `ScrollFromLeft`
    #[builder(into)]
    #[serde(rename = "SlideMode", default, skip_serializing_if = "Option::is_none")]
    pub slide_mode: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "XSlideSpeed",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 横向滑动速度
    pub x_slide_speed: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "YSlideSpeed",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 纵向滑动速度
    pub y_slide_speed: Option<String>,
}

/// 文字水印细节
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaWatermarkText {
    /// 文本
    #[builder(into)]
    #[serde(rename = "Text")]
    pub text: String,
    /// 字号
    #[builder(into)]
    #[serde(rename = "FontSize", default, skip_serializing_if = "Option::is_none")]
    pub font_size: Option<String>,
    /// 字体
    #[builder(into)]
    #[serde(rename = "FontType", default, skip_serializing_if = "Option::is_none")]
    pub font_type: Option<String>,
    /// 颜色
    #[builder(into)]
    #[serde(rename = "FontColor", default, skip_serializing_if = "Option::is_none")]
    pub font_color: Option<String>,
    /// 透明度
    #[builder(into)]
    #[serde(
        rename = "Transparency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub transparency: Option<String>,
}

/// 图片水印细节
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaWatermarkImage {
    /// 水印图 URL
    #[builder(into)]
    #[serde(rename = "Url")]
    pub url: String,
    /// `Original` / `Proportion` / `Fixed`
    #[builder(into)]
    #[serde(rename = "Mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// 宽
    #[builder(into)]
    #[serde(rename = "Width", default, skip_serializing_if = "Option::is_none")]
    pub width: Option<String>,
    /// 高
    #[builder(into)]
    #[serde(rename = "Height", default, skip_serializing_if = "Option::is_none")]
    pub height: Option<String>,
    /// 透明度
    #[builder(into)]
    #[serde(
        rename = "Transparency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub transparency: Option<String>,
    /// 是否背景图
    #[builder(into)]
    #[serde(
        rename = "Background",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub background: Option<String>,
}

/// 去除水印区域
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaRemoveWatermark {
    /// Dx
    #[builder(into)]
    #[serde(rename = "Dx")]
    pub dx: String,
    /// Dy
    #[builder(into)]
    #[serde(rename = "Dy")]
    pub dy: String,
    /// 宽
    #[builder(into)]
    #[serde(rename = "Width")]
    pub width: String,
    /// 高
    #[builder(into)]
    #[serde(rename = "Height")]
    pub height: String,
    /// 开始时间
    #[builder(into)]
    #[serde(rename = "Startime", default, skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// 结束时间
    #[builder(into)]
    #[serde(rename = "Endtime", default, skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
}

/// 字幕
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSubtitles {
    /// 字幕列表
    #[builder(default)]
    #[serde(rename = "Subtitle", default)]
    pub subtitle: Vec<MediaSubtitle>,
}

/// 单条字幕
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSubtitle {
    /// 字幕 URL
    #[builder(into)]
    #[serde(rename = "Url")]
    pub url: String,
    /// 硬字幕
    #[builder(into)]
    #[serde(rename = "Embed", default, skip_serializing_if = "Option::is_none")]
    pub embed: Option<String>,
    /// 字体
    #[builder(into)]
    #[serde(rename = "FontType", default, skip_serializing_if = "Option::is_none")]
    pub font_type: Option<String>,
    /// 字号
    #[builder(into)]
    #[serde(rename = "FontSize", default, skip_serializing_if = "Option::is_none")]
    pub font_size: Option<String>,
    /// 颜色
    #[builder(into)]
    #[serde(rename = "FontColor", default, skip_serializing_if = "Option::is_none")]
    pub font_color: Option<String>,
}

/// 转码参数（模板 / 任务裸参）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaTranscodeParams {
    /// 时间区间
    #[serde(
        rename = "TimeInterval",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub time_interval: Option<MediaTimeInterval>,
    /// 封装
    #[serde(rename = "Container", default, skip_serializing_if = "Option::is_none")]
    pub container: Option<MediaContainer>,
    /// 视频
    #[serde(rename = "Video", default, skip_serializing_if = "Option::is_none")]
    pub video: Option<MediaVideo>,
    /// 音频
    #[serde(rename = "Audio", default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<MediaAudio>,
    /// 转码配置
    #[serde(
        rename = "TransConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trans_config: Option<MediaTransConfig>,
    /// 混音
    #[serde(rename = "AudioMix", default, skip_serializing_if = "Option::is_none")]
    pub audio_mix: Option<MediaAudioMix>,
    /// 混音数组
    #[builder(default)]
    #[serde(
        rename = "AudioMixArray",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub audio_mix_array: Vec<MediaAudioMix>,
}

/// 同步 `videoinfo` / 任务结果中的 MediaInfo
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaInfo {
    /// 格式
    #[serde(rename = "Format", default)]
    pub format: Option<MediaInfoFormat>,
    /// 流
    #[serde(rename = "Stream", default)]
    pub stream: Option<MediaInfoStream>,
}

/// MediaInfo.Format
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaInfoFormat {
    #[serde(rename = "NumStream", default)]
    /// 流数量
    pub num_stream: Option<String>,
    #[serde(rename = "NumProgram", default)]
    /// 节目数
    pub num_program: Option<String>,
    #[serde(rename = "FormatName", default)]
    /// 格式名
    pub format_name: Option<String>,
    #[serde(rename = "FormatLongName", default)]
    /// 格式长名
    pub format_long_name: Option<String>,
    #[serde(rename = "StartTime", default)]
    /// 开始时间
    pub start_time: Option<String>,
    #[serde(rename = "Duration", default)]
    /// 时长
    pub duration: Option<String>,
    #[serde(rename = "Bitrate", default)]
    /// 码率档位
    pub bitrate: Option<String>,
    #[serde(rename = "Size", default)]
    /// 大小
    pub size: Option<String>,
}

/// MediaInfo.Stream
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaInfoStream {
    #[serde(rename = "Video", default)]
    /// 视频参数
    pub video: Vec<MediaInfoVideoStream>,
    #[serde(rename = "Audio", default)]
    /// 音频参数
    pub audio: Vec<MediaInfoAudioStream>,
    #[serde(rename = "Subtitle", default)]
    /// Subtitle
    pub subtitle: Vec<MediaInfoSubtitleStream>,
}

/// 视频流信息（响应）
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaInfoVideoStream {
    #[serde(rename = "Index", default)]
    /// 索引
    pub index: Option<String>,
    #[serde(rename = "CodecName", default)]
    /// CodecName
    pub codec_name: Option<String>,
    #[serde(rename = "CodecLongName", default)]
    /// CodecLongName
    pub codec_long_name: Option<String>,
    #[serde(rename = "Width", default)]
    /// 宽度
    pub width: Option<String>,
    #[serde(rename = "Height", default)]
    /// 高度
    pub height: Option<String>,
    #[serde(rename = "Fps", default)]
    /// 帧率
    pub fps: Option<String>,
    #[serde(rename = "Bitrate", default)]
    /// 码率档位
    pub bitrate: Option<String>,
    #[serde(rename = "Duration", default)]
    /// 时长
    pub duration: Option<String>,
    #[serde(rename = "NumFrames", default)]
    /// NumFrames
    pub num_frames: Option<String>,
}

/// 音频流信息（响应）
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaInfoAudioStream {
    #[serde(rename = "Index", default)]
    /// 索引
    pub index: Option<String>,
    #[serde(rename = "CodecName", default)]
    /// CodecName
    pub codec_name: Option<String>,
    #[serde(rename = "CodecLongName", default)]
    /// CodecLongName
    pub codec_long_name: Option<String>,
    #[serde(rename = "SampleRate", default)]
    /// SampleRate
    pub sample_rate: Option<String>,
    #[serde(rename = "Channel", default)]
    /// Channel
    pub channel: Option<String>,
    #[serde(rename = "ChannelLayout", default)]
    /// ChannelLayout
    pub channel_layout: Option<String>,
    #[serde(rename = "Bitrate", default)]
    /// 码率档位
    pub bitrate: Option<String>,
    #[serde(rename = "Duration", default)]
    /// 时长
    pub duration: Option<String>,
}

/// 字幕流信息（响应）
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaInfoSubtitleStream {
    #[serde(rename = "Index", default)]
    /// 索引
    pub index: Option<String>,
    #[serde(rename = "Language", default)]
    /// Language
    pub language: Option<String>,
}

/// 输出文件基本信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaResult {
    #[serde(rename = "OutputFile", default)]
    /// 输出文件
    pub output_file: Option<MediaResultOutputFile>,
}

/// MediaResult.OutputFile
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaResultOutputFile {
    #[serde(rename = "Bucket", default)]
    /// 存储桶
    pub bucket: Option<String>,
    #[serde(rename = "Region", default)]
    /// 地域
    pub region: Option<String>,
    #[serde(rename = "ObjectName", default)]
    /// 对象名
    pub object_name: Vec<String>,
    #[serde(rename = "Md5Info", default)]
    /// MD5 信息
    pub md5_info: Vec<MediaResultMd5Info>,
}

/// Md5 信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaResultMd5Info {
    #[serde(rename = "ObjectName", default)]
    /// 对象名
    pub object_name: Option<String>,
    #[serde(rename = "Md5", default)]
    /// MD5
    pub md5: Option<String>,
}
