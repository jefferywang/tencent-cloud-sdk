//! 图片与视频处理相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 音频流配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioTemplateInfo {
    /// 音频流的编码格式。可选值为： libfdk_aac。
    #[builder(into)]
    pub codec: Option<String>,
    /// 音频通道数，可选值： 2：双通道。 默认值：2。
    #[builder(into)]
    pub audio_channel: Option<u64>,
}

/// `CreateJustInTimeTranscodeTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122116>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateJustInTimeTranscodeTemplateRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 即时转码模板名称，长度限制：64 个字符。
    #[builder(into)]
    pub template_name: String,
    /// 模板描述信息，长度限制：256 个字符。默认为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 启用视频流开关，取值： on：开启； off：关闭。 默认值：on。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub video_stream_switch: Option<String>,
    /// 启用音频流开关，取值： on：开启； off：关闭。 默认值：on。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_stream_switch: Option<String>,
    /// 视频流配置参数，当 VideoStreamSwitch 为 on，该字段必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub video_template: Option<VideoTemplateInfo>,
    /// 音频流配置参数，当 AudioStreamSwitch 为 on，该字段必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub audio_template: Option<AudioTemplateInfo>,
}

/// `CreateJustInTimeTranscodeTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122116>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateJustInTimeTranscodeTemplateResponse {
    /// 即时转码模板唯一标识，用于即时转码 URL 拼接。
    pub template_id: Option<String>,
}

/// `DeleteJustInTimeTranscodeTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122115>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteJustInTimeTranscodeTemplatesRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 需删除的即时转码模板唯一标识数组，长度限制：100。
    #[builder(into)]
    pub template_ids: Vec<String>,
}

/// `DescribeJustInTimeTranscodeTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122114>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeJustInTimeTranscodeTemplatesRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 过滤条件，Filters 的上限为 20，Filters.Values 的上限为 20。该参数不填写时，默认返回当前 ZoneId 下有权限的即时转码模板。详细的过滤条件如下：
    /// template-name：按照模板名批量进行过滤。例如：mytemplate； template-type：按照模板类型批量进行过滤。例如：preset 或 custom。
    /// template-id：按照模板 ID 批量进行过滤。例如：C1LZ7982VgTpYhJ7M。 默认为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 排序字段，取值有： createTime：模板创建时间。 默认值为：createTime。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<String>,
    /// 排序方式，取值有： asc：升序方式； desc：降序方式。 默认值为：desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_order: Option<String>,
    /// 分页偏移量，默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeJustInTimeTranscodeTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122114>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeJustInTimeTranscodeTemplatesResponse {
    /// 符合过滤条件的记录总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub template_set: Vec<JustInTimeTranscodeTemplate>,
}

/// 即时转码模板详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct JustInTimeTranscodeTemplate {
    /// 即时转码模板唯一标识。
    pub template_id: Option<String>,
    /// 转码模板名称。
    pub template_name: Option<String>,
    /// 模板描述信息。
    pub comment: Option<String>,
    /// 模板类型，取值： preset：系统预置模板； custom：用户自定义模板。
    pub r#type: Option<String>,
    /// 启用视频流开关，取值： on：开启； off：关闭。
    pub video_stream_switch: Option<String>,
    /// 启用音频流开关，取值： on：开启； off：关闭。
    pub audio_stream_switch: Option<String>,
    /// 视频流配置参数，仅当 VideoStreamSwitch 为 on，该字段有效。
    pub video_template: Option<VideoTemplateInfo>,
    /// 音频流配置参数，仅当 AudioStreamSwitch 为 on，该字段有效。
    pub audio_template: Option<AudioTemplateInfo>,
    /// 模板创建时间，使用 [ISO 日期格式](https://cloud.tencent.com/document/product/266/11732#I)。
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 [ISO 日期格式](https://cloud.tencent.com/document/product/266/11732#I)。
    pub update_time: Option<String>,
}

/// 视频流配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoTemplateInfo {
    /// 视频流的编码格式，可选值： H.264: 使用 H.264 编码； H.265: 使用 H.265 编码。
    #[builder(into)]
    pub codec: Option<String>,
    /// 视频帧率，取值范围：\[0, 30\]，单位：Hz。 取值为 0，表示帧率和原始视频保持一致，但最大不超过 30。 默认值：0。
    #[builder(into)]
    pub fps: Option<f64>,
    /// 视频流的码率，取值范围：0 和 \[128, 10000\]，单位：kbps。 取值为 0，表示自动根据视频画面和质量选择视频码率。 默认值：0。
    #[builder(into)]
    pub bitrate: Option<u64>,
    /// 分辨率自适应，可选值： open：开启，此时，Width 代表视频的长边，Height 表示视频的短边； close：关闭，此时，Width 代表视频的宽度，Height 表示视频的高度。
    /// 默认值：open。
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 视频流宽度（或长边）的最大值，取值范围：0 和 \[128, 1920\]，单位：px。 当 Width、Height 均为 0，则分辨率同源； 当 Width 为 0，Height 非
    /// 0，则 Width 按比例缩放； 当 Width 非 0，Height 为 0，则 Height 按比例缩放； 当 Width、Height 均非 0，则分辨率按用户指定。 默认值：0。
    #[builder(into)]
    pub width: Option<u64>,
    /// 视频流高度（或短边）的最大值，取值范围：0 和 \[128, 1080\]，单位：px。 当 Width、Height 均为 0，则分辨率同源； 当 Width 为 0，Height 非
    /// 0，则 Width 按比例缩放； 当 Width 非 0，Height 为 0，则 Height 按比例缩放； 当 Width、Height 均非 0，则分辨率按用户指定。 默认值：0。
    #[builder(into)]
    pub height: Option<u64>,
    /// 填充方式，当视频流配置宽高参数与原始视频的宽高比不一致时，对转码的处理方式，即为“填充”。可选填充方式：
    /// stretch：拉伸，对每一帧进行拉伸，填满整个画面，可能导致转码后的视频被“压扁”或者“拉长”。 black：留黑，保持视频宽高比不变，边缘剩余部分使用黑色填充。
    /// white：留白，保持视频宽高比不变，边缘剩余部分使用白色填充。 gauss：高斯模糊，保持视频宽高比不变，边缘剩余部分使用高斯模糊填充。 默认值：black 。
    #[builder(into)]
    pub fill_type: Option<String>,
}
