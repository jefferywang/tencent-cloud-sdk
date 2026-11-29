//! AI 内容识别同步图像处理 / 识别
//!
//! 官方文档：
//! - 机制：
//!   - COS：<https://cloud.tencent.com/document/product/436/121110>
//!   - CI：<https://cloud.tencent.com/document/product/460/104554>
//! - 上色：
//!   - COS：<https://cloud.tencent.com/document/product/436/115832>
//!   - CI：<https://cloud.tencent.com/document/product/460/83794>
//! - 超分：
//!   - COS：<https://cloud.tencent.com/document/product/436/117793>
//!   - CI：<https://cloud.tencent.com/document/product/460/83793>
//! - 增强：
//!   - COS：<https://cloud.tencent.com/document/product/436/118340>
//!   - CI：<https://cloud.tencent.com/document/product/460/83792>
//! - 裁剪：
//!   - COS：<https://cloud.tencent.com/document/product/436/118341>
//!   - CI：<https://cloud.tencent.com/document/product/460/83791>
//! - 修复：
//!   - COS：<https://cloud.tencent.com/document/product/436/118342>
//!   - CI：<https://cloud.tencent.com/document/product/460/79042>
//! - 二维码识别：
//!   - COS：<https://cloud.tencent.com/document/product/436/116534>
//!   - CI：<https://cloud.tencent.com/document/product/460/37513>
//! - 二维码生成：
//!   - COS：<https://cloud.tencent.com/document/product/436/121107>
//!   - CI：<https://cloud.tencent.com/document/product/460/53491>
//! - 标签：
//!   - COS：<https://cloud.tencent.com/document/product/436/117371>
//!   - CI：<https://cloud.tencent.com/document/product/460/39082>
//! - 质量评分：
//!   - COS：<https://cloud.tencent.com/document/product/436/116450>
//!   - CI：<https://cloud.tencent.com/document/product/460/63228>
//! - 人脸检测：
//!   - COS：<https://cloud.tencent.com/document/product/436/115972>
//!   - CI：<https://cloud.tencent.com/document/product/460/63223>
//! - 人脸特效：
//!   - COS：<https://cloud.tencent.com/document/product/436/121109>
//!   - CI：<https://cloud.tencent.com/document/product/460/47197>
//! - 人脸智能美颜：<https://cloud.tencent.com/document/product/460/102258>
//! - 人体识别：
//!   - COS：<https://cloud.tencent.com/document/product/436/115967>
//!   - CI：<https://cloud.tencent.com/document/product/460/83196>
//! - 车辆识别：
//!   - COS：<https://cloud.tencent.com/document/product/436/121116>
//!   - CI：<https://cloud.tencent.com/document/product/460/63225>
//! - 宠物识别：<https://cloud.tencent.com/document/product/460/95753>
//! - 图像主体检测：<https://cloud.tencent.com/document/product/460/97979>
//! - 游戏场景识别：<https://cloud.tencent.com/document/product/460/93153>
//! - 图片智能打码：<https://cloud.tencent.com/document/product/460/118934>
//! - 通用抠图：
//!   - COS：<https://cloud.tencent.com/document/product/436/121122>
//!   - CI：<https://cloud.tencent.com/document/product/460/63227>
//! - 商品抠图：
//!   - COS：<https://cloud.tencent.com/document/product/436/117352>
//!   - CI：<https://cloud.tencent.com/document/product/460/79735>
//! - 人像抠图：
//!   - COS：<https://cloud.tencent.com/document/product/436/121123>
//!   - CI：<https://cloud.tencent.com/document/product/460/106751>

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

/// 人脸智能美颜选项（`ci-process=AIFaceBeauty`）
///
/// 官方文档：<https://cloud.tencent.com/document/product/460/102258>
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AiFaceBeautyOptions {
    /// 美颜强度，范围 `[0, 1]`，默认 `0.5`
    #[cos(query = "strength")]
    pub strength: Option<f64>,
    /// 公网图片 URL
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,
    /// 为 `1` 时处理失败返回原图而不报错
    #[builder(into)]
    #[cos(query = "ignore-error")]
    pub ignore_error: Option<String>,
}

/// 图片智能打码（云上数据处理）选项
///
/// 仅支持上传时 / 云上 `Pic-Operations`，不支持下载时 GET。
///
/// 官方文档：<https://cloud.tencent.com/document/product/460/118934>
#[derive(Debug, Clone, Default, Builder)]
pub struct ImageTargetRecOptions {
    /// 结果对象路径（`Pic-Operations.rules[].fileid`）
    #[builder(into)]
    pub fileid: String,
    /// 结果存储桶（`BucketName-APPID`）
    #[builder(into)]
    pub bucket: Option<String>,
    /// 是否返回原图信息：`0` / `1`
    pub is_pic_info: Option<i32>,
    /// 识别类型，逗号分隔：`face` / `plate` / `body` / `car`（默认 `face,plate`）
    #[builder(into)]
    pub detect_type: Option<String>,
    /// `0` 不打码 / `1` 打码（默认 `0`）
    pub cover: Option<i32>,
}

impl ImageTargetRecOptions {
    /// 生成 `Pic-Operations` 规则字符串
    pub fn rule_string(&self) -> String {
        let mut parts = vec!["ci-process=ImageTargetRec".to_string()];
        if let Some(detect_type) = self.detect_type.as_ref().filter(|s| !s.is_empty()) {
            parts.push(format!("detect-type={detect_type}"));
        }
        if let Some(cover) = self.cover {
            parts.push(format!("cover={cover}"));
        }
        parts.join("&")
    }
}

/// 智能打码识别框
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ImgTargetRecBox {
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
    /// 异常码（`State=Failed` 时）
    #[serde(rename = "ErrorCode", default)]
    pub error_code: Option<String>,
    /// 异常描述
    #[serde(rename = "ErrorMsg", default)]
    pub error_msg: Option<String>,
}

/// 人脸识别结果集合
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ImgTargetRecFaceDetailInfos {
    /// `Success` / `Failed`
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 人脸框列表
    #[serde(rename = "FaceDetailInfo", default)]
    pub face_detail_info: Vec<ImgTargetRecBox>,
}

/// 车辆识别结果集合
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ImgTargetRecCarDetailInfos {
    /// 识别状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 车辆框列表
    #[serde(rename = "CarDetailInfo", default)]
    pub car_detail_info: Vec<ImgTargetRecBox>,
}

/// 人体识别结果集合
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ImgTargetRecBodyDetailInfos {
    /// 识别状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 人体框列表
    #[serde(rename = "BodyDetailInfo", default)]
    pub body_detail_info: Vec<ImgTargetRecBox>,
}

/// 车牌识别结果集合
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ImgTargetRecPlateDetailInfos {
    /// 识别状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 车牌框列表
    #[serde(rename = "PlateDetailInfo", default)]
    pub plate_detail_info: Vec<ImgTargetRecBox>,
}

/// 图片智能打码识别结果（`ImgTargetRecResult`）
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ImgTargetRecResult {
    /// 人脸
    #[serde(rename = "FaceDetailInfos", default)]
    pub face_detail_infos: Option<ImgTargetRecFaceDetailInfos>,
    /// 车辆
    #[serde(rename = "CarDetailInfos", default)]
    pub car_detail_infos: Option<ImgTargetRecCarDetailInfos>,
    /// 人体
    #[serde(rename = "BodyDetailInfos", default)]
    pub body_detail_infos: Option<ImgTargetRecBodyDetailInfos>,
    /// 车牌
    #[serde(rename = "PlateDetailInfos", default)]
    pub plate_detail_infos: Option<ImgTargetRecPlateDetailInfos>,
}

/// 图片智能打码云上处理响应（`UploadResult`，含识别结果）
///
/// 官方文档：<https://cloud.tencent.com/document/product/460/118934>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "UploadResult")]
pub struct ImageTargetRecUploadResult {
    /// 原图信息
    #[serde(rename = "OriginalInfo", default)]
    pub original_info: Option<crate::ci::PicOriginalInfo>,
    /// 处理结果
    #[serde(rename = "ProcessResults", default)]
    pub process_results: Option<crate::ci::PicProcessResults>,
    /// 识别结果
    #[serde(rename = "ImgTargetRecResult", default)]
    pub img_target_rec_result: Option<ImgTargetRecResult>,
}
