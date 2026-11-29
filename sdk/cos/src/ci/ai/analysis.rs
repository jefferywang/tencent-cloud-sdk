//! 多模态图片 / 视频分析
//!
//! 官方文档：
//! - 图片分析：
//!   - COS：<https://cloud.tencent.com/document/product/436/138401>
//!   - CI：<https://cloud.tencent.com/document/product/460/134575>
//! - 视频分析：
//!   - COS：<https://cloud.tencent.com/document/product/436/138402>
//!   - CI：<https://cloud.tencent.com/document/product/460/136880>

use bon::Builder;

use crate::FromHttpResponse;

/// 多模态输入片段
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct AiAnalysisPart {
    /// `Image` / `Text` / `Video`
    #[builder(into)]
    #[serde(rename = "Type")]
    pub r#type: String,
    /// COS 对象键
    #[builder(into)]
    #[serde(rename = "ObjectKey", default, skip_serializing_if = "Option::is_none")]
    pub object_key: Option<String>,
    /// 公网 URL
    #[builder(into)]
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// 文本内容
    #[builder(into)]
    #[serde(rename = "Text", default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// 视频抽帧帧率 0.1–5
    #[builder(into)]
    #[serde(rename = "Fps", default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<String>,
}

/// 多模态内容
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct AiAnalysisContent {
    /// Part 列表
    #[builder(default)]
    #[serde(rename = "Part", default, skip_serializing_if = "Vec::is_empty")]
    pub part: Vec<AiAnalysisPart>,
}

/// 多模态消息
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct AiAnalysisMessage {
    /// 内容
    #[serde(rename = "Content")]
    pub content: AiAnalysisContent,
}

/// 多模态输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct AiAnalysisInput {
    /// 消息
    #[serde(rename = "Message")]
    pub message: AiAnalysisMessage,
}

/// 多模态配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct AiAnalysisConf {
    /// `Description` / `Custom`
    #[builder(into)]
    #[serde(rename = "Type")]
    pub r#type: String,
    /// 模板名：图片 `general`/`ecommerce`；视频 `FTM`
    #[builder(into)]
    #[serde(
        rename = "TemplateName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub template_name: Option<String>,
}

/// 图片 / 视频分析请求
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct AiAnalysisRequest {
    /// 输入
    #[serde(rename = "Input")]
    pub input: AiAnalysisInput,
    /// 配置
    #[serde(rename = "Conf")]
    pub conf: AiAnalysisConf,
}

/// 标签信息项
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiAnalysisLabelInfo {
    /// 标签名
    #[serde(rename = "LabelName", default)]
    pub label_name: Option<String>,
    /// 标签值
    #[serde(rename = "LabelValue", default)]
    pub label_value: Option<String>,
}

/// 标签详情
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiAnalysisLabelDetail {
    /// 标签信息列表
    #[serde(rename = "LabelInfos", default)]
    pub label_infos: Vec<AiAnalysisLabelInfos>,
}

/// 标签信息组
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiAnalysisLabelInfos {
    /// 置信度
    #[serde(rename = "ConfidenceLevel", default)]
    pub confidence_level: Option<f64>,
    /// 标签
    #[serde(rename = "LabelInfo", default)]
    pub label_info: Vec<AiAnalysisLabelInfo>,
}

/// 描述结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiAnalysisDescriptionResult {
    /// 描述文本
    #[serde(rename = "Description", default)]
    pub description: Option<String>,
    /// 标签详情
    #[serde(rename = "LabelDetail", default)]
    pub label_detail: Option<AiAnalysisLabelDetail>,
}

/// 自定义结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiAnalysisCustomResult {
    /// 自定义输出
    #[serde(rename = "CustomOutput", default)]
    pub custom_output: Option<String>,
}

/// 分析结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiAnalysisResultBody {
    /// 描述结果
    #[serde(rename = "DescriptionResult", default)]
    pub description_result: Option<AiAnalysisDescriptionResult>,
    /// 自定义结果
    #[serde(rename = "CustomResult", default)]
    pub custom_result: Option<AiAnalysisCustomResult>,
}

/// 视频媒体信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiMediaAnalysisInfo {
    /// 时长
    #[serde(rename = "Duration", default)]
    pub duration: Option<String>,
    /// 帧率
    #[serde(rename = "Fps", default)]
    pub fps: Option<String>,
    /// 计费帧数
    #[serde(rename = "BilledFrameCount", default)]
    pub billed_frame_count: Option<String>,
}

/// 图片分析响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct AiImageAnalysisResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 分析结果
    #[serde(rename = "AnalysisResult", default)]
    pub analysis_result: Option<AiAnalysisResultBody>,
}

/// 视频分析响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct AiMediaAnalysisResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 分析结果
    #[serde(rename = "AnalysisResult", default)]
    pub analysis_result: Option<AiAnalysisResultBody>,
    /// 媒体信息
    #[serde(rename = "MediaInfo", default)]
    pub media_info: Option<AiMediaAnalysisInfo>,
}
