//! AI 内容识别同步图像处理 / 识别
//!
//! 官方文档：
//! - 机制：<https://cloud.tencent.com/document/product/436/121110>
//! - 上色：<https://cloud.tencent.com/document/product/436/115832>
//! - 超分：<https://cloud.tencent.com/document/product/436/117793>
//! - 增强：<https://cloud.tencent.com/document/product/436/118340>
//! - 裁剪：<https://cloud.tencent.com/document/product/436/118341>
//! - 修复：<https://cloud.tencent.com/document/product/436/118342>
//! - 二维码识别：<https://cloud.tencent.com/document/product/436/116534>
//! - 二维码生成：<https://cloud.tencent.com/document/product/436/121107>
//! - 标签：<https://cloud.tencent.com/document/product/436/117371>
//! - 质量评分：<https://cloud.tencent.com/document/product/436/116450>
//! - 人脸检测：<https://cloud.tencent.com/document/product/436/115972>
//! - 人脸特效：<https://cloud.tencent.com/document/product/436/121109>
//! - 人体识别：<https://cloud.tencent.com/document/product/436/115967>
//! - 车辆识别：<https://cloud.tencent.com/document/product/436/121116>
//! - 宠物识别：<https://cloud.tencent.com/document/product/460/95753>
//! - 图像主体检测：<https://cloud.tencent.com/document/product/460/97979>
//! - 游戏场景识别：<https://cloud.tencent.com/document/product/460/93153>
//! - 通用抠图：<https://cloud.tencent.com/document/product/436/121122>
//! - 商品抠图：<https://cloud.tencent.com/document/product/436/117352>
//! - 人像抠图：<https://cloud.tencent.com/document/product/436/121123>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

/// 公网图片 URL（多数同步接口通用）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AiDetectUrlOptions {
    /// 公网可访问图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
}

/// 图像超分选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AiSuperResolutionOptions {
    /// 放大倍数：`1` / `2` / `4`
    #[cos(query = "magnify")]
    pub magnify: Option<i32>,
    /// 公网图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
}

/// 图像增强选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AiEnhanceImageOptions {
    /// 去噪强度 0–5
    #[cos(query = "denoise")]
    pub denoise: Option<i32>,
    /// 锐化强度 0–5
    #[cos(query = "sharpen")]
    pub sharpen: Option<i32>,
    /// 公网图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
    /// 忽略错误
    #[builder(into)]
    #[cos(query = "ignore-error")]
    pub ignore_error: Option<String>,
}

/// 图像智能裁剪选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AiImageCropOptions {
    /// 目标宽度
    #[cos(query = "width")]
    pub width: i32,
    /// 目标高度
    #[cos(query = "height")]
    pub height: i32,
    /// 是否固定宽高
    #[builder(into)]
    #[cos(query = "fixed")]
    pub fixed: Option<String>,
    /// 公网图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
    /// 忽略错误
    #[builder(into)]
    #[cos(query = "ignore-error")]
    pub ignore_error: Option<String>,
}

/// 图像修复选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AiImageRepairOptions {
    /// 遮罩图（URL-safe Base64）
    #[builder(into)]
    #[cos(query = "MaskPic")]
    pub mask_pic: Option<String>,
    /// 遮罩多边形（URL-safe Base64）
    #[builder(into)]
    #[cos(query = "MaskPoly")]
    pub mask_poly: Option<String>,
}

/// 二维码识别选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DetectQrcodeOptions {
    /// `0` 不覆盖 / `1` 马赛克覆盖
    #[cos(query = "cover")]
    pub cover: Option<i32>,
}

/// 二维码识别结果
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DetectQrcodeResult {
    /// `0` 未识别 / `1` 已识别
    #[serde(rename = "CodeStatus", default)]
    pub code_status: Option<i32>,
    /// 二维码信息列表
    #[serde(rename = "QRcodeInfo", default)]
    pub qrcode_info: Vec<QrcodeInfo>,
    /// 覆盖后图片 Base64（cover=1 时）
    #[serde(rename = "ResultImage", default)]
    pub result_image: Option<String>,
}

/// 单个二维码信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct QrcodeInfo {
    /// 二维码内容
    #[serde(rename = "CodeUrl", default)]
    pub code_url: Option<String>,
    /// 坐标
    #[serde(rename = "CodeLocation", default)]
    pub code_location: Option<QrcodeLocation>,
}

/// 二维码坐标
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct QrcodeLocation {
    /// 坐标点列表（`x,y`）
    #[serde(rename = "Point", default)]
    pub point: Vec<String>,
}

/// 二维码生成选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct GenerateQrcodeOptions {
    /// 二维码 / 条码内容
    #[builder(into)]
    #[cos(query = "qrcode-content")]
    pub qrcode_content: String,
    /// `0` 二维码 / `1` 条码
    #[cos(query = "mode")]
    pub mode: Option<i32>,
    /// 宽度
    #[cos(query = "width")]
    pub width: Option<i32>,
}

/// 二维码生成响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct GenerateQrcodeResult {
    /// 结果图片 Base64
    #[serde(rename = "ResultImage", default)]
    pub result_image: Option<String>,
}

/// 图片标签选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DetectLabelOptions {
    /// 场景：`web,camera,album,news`
    #[builder(into)]
    #[cos(query = "scenes")]
    pub scenes: Option<String>,
    /// 公网图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
}

/// 标签项
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiLabelItem {
    /// 置信度
    #[serde(rename = "Confidence", default)]
    pub confidence: Option<i32>,
    /// 一级分类
    #[serde(rename = "FirstCategory", default)]
    pub first_category: Option<String>,
    /// 标签名
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 二级分类
    #[serde(rename = "SecondCategory", default)]
    pub second_category: Option<String>,
}

/// 场景标签组
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiLabelGroup {
    /// 标签列表
    #[serde(rename = "Labels", default)]
    pub labels: Vec<AiLabelItem>,
}

/// 图片标签识别结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiLabelRecognitionResult {
    /// Web 场景
    #[serde(rename = "WebLabels", default)]
    pub web_labels: Option<AiLabelGroup>,
    /// Camera 场景
    #[serde(rename = "CameraLabels", default)]
    pub camera_labels: Option<AiLabelGroup>,
    /// Album 场景
    #[serde(rename = "AlbumLabels", default)]
    pub album_labels: Option<AiLabelGroup>,
    /// News 场景
    #[serde(rename = "NewsLabels", default)]
    pub news_labels: Option<AiLabelGroup>,
}

/// 图片标签响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DetectLabelResult {
    /// 识别结果
    #[serde(rename = "RecognitionResult", default)]
    pub recognition_result: Option<AiLabelRecognitionResult>,
}

/// 图片质量评分响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct AssessQualityResult {
    /// 是否长图
    #[serde(rename = "LongImage", default)]
    pub long_image: Option<bool>,
    /// 是否黑白图
    #[serde(rename = "BlackAndWhite", default)]
    pub black_and_white: Option<bool>,
    /// 是否小图
    #[serde(rename = "SmallImage", default)]
    pub small_image: Option<bool>,
    /// 是否大图
    #[serde(rename = "BigImage", default)]
    pub big_image: Option<bool>,
    /// 是否纯色图
    #[serde(rename = "PureImage", default)]
    pub pure_image: Option<bool>,
    /// 清晰度得分
    #[serde(rename = "ClarityScore", default)]
    pub clarity_score: Option<i32>,
    /// 美观度得分
    #[serde(rename = "AestheticScore", default)]
    pub aesthetic_score: Option<i32>,
    /// 低质得分
    #[serde(rename = "LowQualityScore", default)]
    pub low_quality_score: Option<i32>,
}

/// 人脸检测选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DetectFaceOptions {
    /// 最大人脸数 1–120
    #[cos(query = "max-face-num")]
    pub max_face_num: Option<i32>,
}

/// 人脸框信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiFaceInfo {
    /// 置信度
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
    /// X
    #[serde(rename = "X", default)]
    pub x: Option<i32>,
    /// Y
    #[serde(rename = "Y", default)]
    pub y: Option<i32>,
    /// 宽
    #[serde(rename = "Width", default)]
    pub width: Option<i32>,
    /// 高
    #[serde(rename = "Height", default)]
    pub height: Option<i32>,
}

/// 人脸检测响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DetectFaceResult {
    /// 图宽
    #[serde(rename = "ImageWidth", default)]
    pub image_width: Option<i32>,
    /// 图高
    #[serde(rename = "ImageHeight", default)]
    pub image_height: Option<i32>,
    /// 状态
    #[serde(rename = "Status", default)]
    pub status: Option<i32>,
    /// 人脸列表
    #[serde(rename = "FaceInfos", default)]
    pub face_infos: Vec<AiFaceInfo>,
}

/// 人脸特效选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct FaceEffectOptions {
    /// `face-beautify` / `face-gender-transformation` / `face-age-transformation` / `face-segmentation`
    #[builder(into)]
    #[cos(query = "type")]
    pub r#type: String,
    /// 美白
    #[cos(query = "whitening")]
    pub whitening: Option<i32>,
    /// 磨皮
    #[cos(query = "smoothing")]
    pub smoothing: Option<i32>,
    /// 瘦脸
    #[cos(query = "faceLifting")]
    pub face_lifting: Option<i32>,
    /// 大眼
    #[cos(query = "eyeEnlarging")]
    pub eye_enlarging: Option<i32>,
    /// 性别变换目标
    #[cos(query = "gender")]
    pub gender: Option<i32>,
    /// 目标年龄 10–80
    #[cos(query = "age")]
    pub age: Option<i32>,
    /// 公网图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
}

/// 人脸特效响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct FaceEffectResult {
    /// 结果图 Base64
    #[serde(rename = "ResultImage", default)]
    pub result_image: Option<String>,
    /// 分割遮罩 Base64
    #[serde(rename = "ResultMask", default)]
    pub result_mask: Option<String>,
}

/// 人体识别选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AiBodyRecognitionOptions {
    /// 公网图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
}

/// 坐标点
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiPoint {
    /// X
    #[serde(rename = "X", default)]
    pub x: Option<i32>,
    /// Y
    #[serde(rename = "Y", default)]
    pub y: Option<i32>,
}

/// 位置框（Point 列表）
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiLocation {
    /// 点列表
    #[serde(rename = "Point", default)]
    pub point: Vec<AiPoint>,
}

/// 行人信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiPedestrianInfo {
    /// 名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 得分
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
    /// 位置
    #[serde(rename = "Location", default)]
    pub location: Option<AiLocation>,
}

/// 人体识别结果体
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiBodyRecognitionBody {
    /// 状态
    #[serde(rename = "Status", default)]
    pub status: Option<i32>,
    /// 行人列表
    #[serde(rename = "PedestrianInfo", default)]
    pub pedestrian_info: Vec<AiPedestrianInfo>,
}

/// 人体识别响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct AiBodyRecognitionResult {
    /// 识别结果
    #[serde(rename = "RecognitionResult", default)]
    pub recognition_result: Option<AiBodyRecognitionBody>,
}

/// 车牌信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiPlateContent {
    /// 车牌号
    #[serde(rename = "Plate", default)]
    pub plate: Option<String>,
    /// 颜色
    #[serde(rename = "Color", default)]
    pub color: Option<String>,
    /// 类型
    #[serde(rename = "Type", default)]
    pub r#type: Option<String>,
    /// 位置
    #[serde(rename = "PlateLocation", default)]
    pub plate_location: Option<AiLocation>,
}

/// 车辆标签
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiCarTag {
    /// 车系
    #[serde(rename = "Serial", default)]
    pub serial: Option<String>,
    /// 品牌
    #[serde(rename = "Brand", default)]
    pub brand: Option<String>,
    /// 类型
    #[serde(rename = "Type", default)]
    pub r#type: Option<String>,
    /// 颜色
    #[serde(rename = "Color", default)]
    pub color: Option<String>,
    /// 置信度
    #[serde(rename = "Confidence", default)]
    pub confidence: Option<i32>,
    /// 年份
    #[serde(rename = "Year", default)]
    pub year: Option<i32>,
    /// 车辆位置
    #[serde(rename = "CarLocation", default)]
    pub car_location: Option<AiLocation>,
    /// 车牌
    #[serde(rename = "PlateContent", default)]
    pub plate_content: Vec<AiPlateContent>,
}

/// 车辆识别响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DetectCarResult {
    /// 车辆标签列表
    #[serde(rename = "CarTags", default)]
    pub car_tags: Vec<AiCarTag>,
}

/// 矩形框（左上角 + 宽高）
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiBbox {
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

/// 宠物识别单项
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct DetectPetInfo {
    /// 分数 0–100
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
    /// 宠物名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 位置框
    #[serde(rename = "Location", default)]
    pub location: Option<AiBbox>,
}

/// 宠物识别响应（`ci-process=detect-pet`）
///
/// Go SDK 中 `EffectPet` 与 `DetectPet` 均调用本接口；后者额外支持 `detect-url`。
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DetectPetResult {
    /// 识别结果列表
    #[serde(rename = "ResultInfo", default)]
    pub result_info: Vec<DetectPetInfo>,
}

/// 图像主体检测单项
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiObjectDetectItem {
    /// 主体名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 置信度 0–100
    #[serde(rename = "Confidence", default)]
    pub confidence: Option<i32>,
    /// 位置框
    #[serde(rename = "Location", default)]
    pub location: Option<AiBbox>,
}

/// 图像主体检测响应（`ci-process=AIObjectDetect`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "RecognitionResult")]
pub struct AiObjectDetectResult {
    /// `0` 未识别到 / `1` 识别到
    #[serde(rename = "Status", default)]
    pub status: Option<i32>,
    /// 主体列表
    #[serde(rename = "DetectMultiObj", default)]
    pub detect_multi_obj: Vec<AiObjectDetectItem>,
}

/// 游戏场景标签
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiGameLabel {
    /// 置信度
    #[serde(rename = "Confidence", default)]
    pub confidence: Option<i32>,
    /// 一级标签
    #[serde(rename = "FirstCategory", default)]
    pub first_category: Option<String>,
    /// 二级标签
    #[serde(rename = "SecondCategory", default)]
    pub second_category: Option<String>,
    /// 游戏名称
    #[serde(rename = "GameName", default)]
    pub game_name: Option<String>,
}

/// 游戏场景识别响应（`ci-process=AIGameRec`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "RecognitionResult")]
pub struct AiGameRecResult {
    /// 游戏标签（可能多条）
    #[serde(rename = "GameLabels", default)]
    pub game_labels: Vec<AiGameLabel>,
}

/// 抠图选项（通用 / 商品 / 人像）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AiMattingOptions {
    /// 公网图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
    /// `1` 主体居中 / `0` 不处理
    #[cos(query = "center-layout")]
    pub center_layout: Option<i32>,
    /// 四边留白，形如 `20x10`
    #[builder(into)]
    #[cos(query = "padding-layout")]
    pub padding_layout: Option<String>,
}
