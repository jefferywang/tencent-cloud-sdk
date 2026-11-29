//! OCR / 卡证识别（同步 + 异步任务 / 模板 / 回调）
//!
//! 官方文档：
//! - 同步 OCR：
//!   - COS：<https://cloud.tencent.com/document/product/436/115974>
//!   - CI：<https://cloud.tencent.com/document/product/460/48638>
//! - 异步任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/115976>
//!   - CI：<https://cloud.tencent.com/document/product/460/102257>
//! - 回调：
//!   - COS：<https://cloud.tencent.com/document/product/436/115977>
//!   - CI：<https://cloud.tencent.com/document/product/460/102328>
//! - 创建模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/115978>
//!   - CI：<https://cloud.tencent.com/document/product/460/102056>
//! - 更新模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/115979>
//!   - CI：<https://cloud.tencent.com/document/product/460/102175>
//! - 身份证：
//!   - COS：<https://cloud.tencent.com/document/product/436/121112>
//!   - CI：<https://cloud.tencent.com/document/product/460/96767>
//! - 卡证定位：
//!   - COS：<https://cloud.tencent.com/document/product/436/121118>
//!   - CI：<https://cloud.tencent.com/document/product/460/117369>
//! - 卡证异步：
//!   - COS：<https://cloud.tencent.com/document/product/436/121120>
//!   - CI：<https://cloud.tencent.com/document/product/460/106750>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::super::shared::CallBackMqConfig;
use super::process::AiLocation;
use crate::FromHttpResponse;

/// 同步 OCR 选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct OcrOptions {
    /// 公网图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
    /// `general` / `accurate` / `efficient` / `fast` / `handwriting`
    #[builder(into)]
    #[cos(query = "type")]
    pub r#type: Option<String>,
    /// 语言类型
    #[builder(into)]
    #[cos(query = "language-type")]
    pub language_type: Option<String>,
    /// 是否开启 PDF 识别
    #[builder(into)]
    #[cos(query = "ispdf")]
    pub is_pdf: Option<String>,
    /// PDF 页码
    #[cos(query = "pdf-pagenumber")]
    pub pdf_page_number: Option<i32>,
    /// 是否返回单字
    #[builder(into)]
    #[cos(query = "isword")]
    pub is_word: Option<String>,
    /// 是否返回单字四点坐标
    #[builder(into)]
    #[cos(query = "enable-word-polygon")]
    pub enable_word_polygon: Option<String>,
}

/// OCR 坐标点
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct OcrCoord {
    /// X
    #[serde(rename = "X", default)]
    pub x: Option<i32>,
    /// Y
    #[serde(rename = "Y", default)]
    pub y: Option<i32>,
}

/// OCR 矩形
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct OcrItemPolygon {
    /// 左上角 X
    #[serde(rename = "X", default)]
    pub x: Option<i32>,
    /// 左上角 Y
    #[serde(rename = "Y", default)]
    pub y: Option<i32>,
    /// 宽
    #[serde(rename = "Width", default)]
    pub width: Option<i32>,
    /// 高
    #[serde(rename = "Height", default)]
    pub height: Option<i32>,
}

/// 单字四点坐标容器
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct OcrWordCoordPoint {
    /// 四点坐标
    #[serde(rename = "WordCoordinate", default)]
    pub word_coordinate: Vec<OcrCoord>,
}

/// 单字信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct OcrWord {
    /// 置信度
    #[serde(rename = "Confidence", default)]
    pub confidence: Option<i32>,
    /// 字符
    #[serde(rename = "Character", default)]
    pub character: Option<String>,
    /// 坐标
    #[serde(rename = "WordCoordPoint", default)]
    pub word_coord_point: Option<OcrWordCoordPoint>,
}

/// 单字多边形
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct OcrWordPolygon {
    /// 左上
    #[serde(rename = "LeftTop", default)]
    pub left_top: Option<OcrCoord>,
    /// 右上
    #[serde(rename = "RightTop", default)]
    pub right_top: Option<OcrCoord>,
    /// 右下
    #[serde(rename = "RightBottom", default)]
    pub right_bottom: Option<OcrCoord>,
    /// 左下
    #[serde(rename = "LeftBottom", default)]
    pub left_bottom: Option<OcrCoord>,
}

/// 文本检测项
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct OcrTextDetection {
    /// 识别文本
    #[serde(rename = "DetectedText", default)]
    pub detected_text: Option<String>,
    /// 置信度
    #[serde(rename = "Confidence", default)]
    pub confidence: Option<i32>,
    /// 四点坐标
    #[serde(rename = "Polygon", default)]
    pub polygon: Vec<OcrCoord>,
    /// 纠正后矩形
    #[serde(rename = "ItemPolygon", default)]
    pub item_polygon: Option<OcrItemPolygon>,
    /// 单字信息
    #[serde(rename = "Words", default)]
    pub words: Vec<OcrWord>,
    /// 单字多边形
    #[serde(rename = "WordPolygon", default)]
    pub word_polygon: Vec<OcrWordPolygon>,
}

/// 同步 OCR 响应 / 异步 Detection
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct OcrResult {
    /// 文本检测列表
    #[serde(rename = "TextDetections", default)]
    pub text_detections: Vec<OcrTextDetection>,
    /// 语言
    #[serde(rename = "Language", default)]
    pub language: Option<String>,
    /// 旋转角度
    #[serde(rename = "Angel", default)]
    pub angel: Option<f64>,
    /// PDF 总页数
    #[serde(rename = "PdfPageSize", default)]
    pub pdf_page_size: Option<i32>,
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
}

/// OCR 参数（任务 / 模板）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ImageOcrParams {
    /// 识别类型
    #[builder(into)]
    #[serde(rename = "Type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// 语言类型
    #[builder(into)]
    #[serde(
        rename = "LanguageType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub language_type: Option<String>,
    /// 是否 PDF
    #[builder(into)]
    #[serde(rename = "IsPdf", default, skip_serializing_if = "Option::is_none")]
    pub is_pdf: Option<String>,
    /// PDF 页码
    #[builder(into)]
    #[serde(
        rename = "PdfPageNumber",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pdf_page_number: Option<String>,
    /// 是否返回单字
    #[builder(into)]
    #[serde(rename = "IsWord", default, skip_serializing_if = "Option::is_none")]
    pub is_word: Option<String>,
    /// 是否返回单字四点
    #[builder(into)]
    #[serde(
        rename = "EnableWordPolygon",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub enable_word_polygon: Option<String>,
}

/// OCR 任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ImageOcrJobInput {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object")]
    pub object: String,
}

/// OCR 任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ImageOcrOperation {
    /// 模板 ID
    #[builder(into)]
    #[serde(
        rename = "TemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub template_id: Option<String>,
    /// 内联 OCR 参数
    #[serde(rename = "ImageOCR", default, skip_serializing_if = "Option::is_none")]
    pub image_ocr: Option<ImageOcrParams>,
    /// 透传用户信息
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,
    /// 任务优先级
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    pub job_level: Option<String>,
    /// 识别结果（响应）
    #[serde(rename = "Detection", default, skip_serializing)]
    pub detection: Option<OcrResult>,
}

/// 提交 OCR 任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateImageOcrJobRequest {
    /// Tag，固定 `ImageOCR`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: ImageOcrJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: ImageOcrOperation,
    /// 回调格式
    #[builder(into)]
    #[serde(
        rename = "CallBackFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_format: Option<String>,
    /// 回调类型
    #[builder(into)]
    #[serde(
        rename = "CallBackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_type: Option<String>,
    /// 回调地址
    #[builder(into)]
    #[serde(rename = "CallBack", default, skip_serializing_if = "Option::is_none")]
    pub call_back: Option<String>,
    /// 回调 TDMQ 配置
    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_mq_config: Option<CallBackMqConfig>,
}

impl Default for CreateImageOcrJobRequest {
    fn default() -> Self {
        Self {
            tag: "ImageOCR".into(),
            input: ImageOcrJobInput::default(),
            operation: ImageOcrOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// OCR 任务详情输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ImageOcrJobDetailInput {
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 存储桶
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,
}

/// OCR 任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ImageOcrJobDetail {
    /// 错误码
    #[serde(rename = "Code", default)]
    pub code: Option<String>,
    /// 错误描述
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,
    /// Tag
    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,
    /// 状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 开始时间
    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,
    /// 队列 ID
    #[serde(rename = "QueueId", default)]
    pub queue_id: Option<String>,
    /// 队列类型
    #[serde(rename = "QueueType", default)]
    pub queue_type: Option<String>,
    /// 输入
    #[serde(rename = "Input", default)]
    pub input: Option<ImageOcrJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<ImageOcrOperation>,
}

/// 提交 OCR 任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateImageOcrJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<ImageOcrJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeImageOcrJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<ImageOcrJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// OCR 任务回调
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/115977>
/// - CI：<https://cloud.tencent.com/document/product/460/102328>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct ImageOcrJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<ImageOcrJobDetail>,
}

/// 创建 / 更新 OCR 模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateImageOcrTemplateRequest {
    /// Tag，固定 `ImageOCR`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 模板名称
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,
    /// OCR 参数
    #[serde(rename = "ImageOCR")]
    pub image_ocr: ImageOcrParams,
}

impl Default for CreateImageOcrTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "ImageOCR".into(),
            name: String::new(),
            image_ocr: ImageOcrParams::default(),
        }
    }
}

/// OCR 模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ImageOcrTemplateInfo {
    /// 模板 ID
    #[serde(rename = "TemplateId", default)]
    pub template_id: Option<String>,
    /// 名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 存储桶
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 属性
    #[serde(rename = "Category", default)]
    pub category: Option<String>,
    /// Tag
    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,
    /// 更新时间
    #[serde(rename = "UpdateTime", default)]
    pub update_time: Option<String>,
    /// 创建时间
    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// OCR 参数
    #[serde(rename = "ImageOCR", default)]
    pub image_ocr: Option<ImageOcrParams>,
}

/// 创建 / 更新 OCR 模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateImageOcrTemplateResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 模板
    #[serde(rename = "Template", default)]
    pub template: Option<ImageOcrTemplateInfo>,
}

/// 身份证 OCR 选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct IdCardOcrOptions {
    /// `FRONT` / `BACK`
    #[builder(into)]
    #[cos(query = "CardSide")]
    pub card_side: Option<String>,
    /// 高级配置 JSON 字符串
    #[builder(into)]
    #[cos(query = "Config")]
    pub config: Option<String>,
}

/// 身份证信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct IdCardInfo {
    /// 姓名
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 性别
    #[serde(rename = "Sex", default)]
    pub sex: Option<String>,
    /// 民族
    #[serde(rename = "Nation", default)]
    pub nation: Option<String>,
    /// 出生
    #[serde(rename = "Birth", default)]
    pub birth: Option<String>,
    /// 地址
    #[serde(rename = "Address", default)]
    pub address: Option<String>,
    /// 身份证号
    #[serde(rename = "IdNum", default)]
    pub id_num: Option<String>,
    /// 签发机关
    #[serde(rename = "Authority", default)]
    pub authority: Option<String>,
    /// 有效期
    #[serde(rename = "ValidDate", default)]
    pub valid_date: Option<String>,
}

/// 身份证高级信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct IdCardAdvancedInfo {
    /// 裁剪身份证图
    #[serde(rename = "IdCard", default)]
    pub id_card: Option<String>,
    /// 人像图
    #[serde(rename = "Portrait", default)]
    pub portrait: Option<String>,
    /// 质量分
    #[serde(rename = "Quality", default)]
    pub quality: Option<String>,
    /// 边框码值
    #[serde(rename = "BorderCodeValue", default)]
    pub border_code_value: Option<String>,
    /// 告警信息
    #[serde(rename = "WarnInfos", default)]
    pub warn_infos: Vec<i32>,
}

/// 身份证 OCR 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct IdCardOcrResult {
    /// 证件信息
    #[serde(rename = "IdInfo", default)]
    pub id_info: Option<IdCardInfo>,
    /// 高级信息
    #[serde(rename = "AdvancedInfo", default)]
    pub advanced_info: Option<IdCardAdvancedInfo>,
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
}

/// 卡证字段定位选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AiLicenseRecOptions {
    /// `IDCard` / `DriverLicense`
    #[builder(into)]
    #[cos(query = "CardType")]
    pub card_type: String,
    /// 公网图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
}

/// 卡证字段项
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiLicenseIdInfo {
    /// 字段名
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 识别文本
    #[serde(rename = "DetectedText", default)]
    pub detected_text: Option<String>,
    /// 得分
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
    /// 位置
    #[serde(rename = "Location", default)]
    pub location: Option<AiLocation>,
}

/// 卡证字段定位响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct AiLicenseRecResult {
    /// 状态
    #[serde(rename = "Status", default)]
    pub status: Option<i32>,
    /// 字段列表
    #[serde(rename = "IdInfo", default)]
    pub id_info: Vec<AiLicenseIdInfo>,
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
}

/// 卡证异步识别参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ImageLicenseRecParams {
    /// `IDCard` / `DriverLicense`
    #[builder(into)]
    #[serde(rename = "CardType")]
    pub card_type: String,
}

/// 卡证异步识别结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ImageLicenseRecResultBody {
    /// 状态
    #[serde(rename = "Status", default)]
    pub status: Option<i32>,
    /// 字段列表
    #[serde(rename = "IdInfo", default)]
    pub id_info: Vec<AiLicenseIdInfo>,
}

/// 卡证异步任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ImageLicenseRecOperation {
    /// 卡证参数
    #[serde(rename = "ImageLicenseRec")]
    pub image_license_rec: ImageLicenseRecParams,
    /// 透传用户信息
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,
    /// 任务优先级
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    pub job_level: Option<String>,
    /// 识别结果（响应）
    #[serde(rename = "ImageLicenseRecResult", default, skip_serializing)]
    pub image_license_rec_result: Option<ImageLicenseRecResultBody>,
}

/// 提交卡证异步任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateImageLicenseRecJobRequest {
    /// Tag，固定 `ImageLicenseRec`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: ImageOcrJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: ImageLicenseRecOperation,
    /// 回调格式
    #[builder(into)]
    #[serde(
        rename = "CallBackFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_format: Option<String>,
    /// 回调类型
    #[builder(into)]
    #[serde(
        rename = "CallBackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_type: Option<String>,
    /// 回调地址
    #[builder(into)]
    #[serde(rename = "CallBack", default, skip_serializing_if = "Option::is_none")]
    pub call_back: Option<String>,
    /// 回调 TDMQ 配置
    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_mq_config: Option<CallBackMqConfig>,
}

impl Default for CreateImageLicenseRecJobRequest {
    fn default() -> Self {
        Self {
            tag: "ImageLicenseRec".into(),
            input: ImageOcrJobInput::default(),
            operation: ImageLicenseRecOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 卡证异步任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ImageLicenseRecJobDetail {
    /// 错误码
    #[serde(rename = "Code", default)]
    pub code: Option<String>,
    /// 错误描述
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,
    /// Tag
    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,
    /// 状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 开始时间
    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,
    /// 队列 ID
    #[serde(rename = "QueueId", default)]
    pub queue_id: Option<String>,
    /// 队列类型
    #[serde(rename = "QueueType", default)]
    pub queue_type: Option<String>,
    /// 输入
    #[serde(rename = "Input", default)]
    pub input: Option<ImageOcrJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<ImageLicenseRecOperation>,
}

/// 提交卡证异步任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateImageLicenseRecJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<ImageLicenseRecJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeImageLicenseRecJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<ImageLicenseRecJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 卡证异步任务回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct ImageLicenseRecJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<ImageLicenseRecJobDetail>,
}
