//! Pic-Operations 持久化处理（上传时 / 云上数据处理）
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/115609>

use std::fmt;

use crate::{FromHttpResponse, ci::MediaAigcMetadata};
use bon::Builder;

/// `Pic-Operations` JSON 头部内容
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
pub struct PicOperations {
    /// 是否返回原图信息：`0` / `1`，默认 0
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_pic_info: Option<i32>,

    /// 处理规则（最多 5 条）
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<PicOperationRule>,
}

impl PicOperations {
    /// 序列化为 JSON 字符串（写入 `Pic-Operations` 头）
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

impl fmt::Display for PicOperations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.to_json() {
            Ok(s) => f.write_str(&s),
            Err(_) => Err(fmt::Error),
        }
    }
}

/// 单条持久化处理规则
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct PicOperationRule {
    /// 结果存储桶（`BucketName-APPID`）；云上处理可不填，默认当前桶
    #[builder(into)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bucket: Option<String>,

    /// 结果对象路径（需 URLEncode；`/` 开头为绝对路径）
    #[builder(into)]
    pub fileid: String,

    /// 处理参数（`imageMogr2/...` / `imageView2/...` / `style/name`）
    #[builder(into)]
    pub rule: String,
}

/// 持久化处理结果内容（亦可嵌套于异步任务 `PicProcessResult`）
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ImageProcessResult {
    /// 原图信息
    #[serde(rename = "OriginalInfo", default)]
    pub original_info: Option<PicOriginalInfo>,

    /// 处理结果列表
    #[serde(rename = "ProcessResults", default)]
    pub process_results: Option<PicProcessResults>,
}

/// 云上数据处理 HTTP 响应根节点（`UploadResult`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "UploadResult")]
pub struct ImageProcessUploadResult {
    /// 原图信息
    #[serde(rename = "OriginalInfo", default)]
    pub original_info: Option<PicOriginalInfo>,

    /// 处理结果列表
    #[serde(rename = "ProcessResults", default)]
    pub process_results: Option<PicProcessResults>,
}

impl From<ImageProcessUploadResult> for ImageProcessResult {
    fn from(v: ImageProcessUploadResult) -> Self {
        Self {
            original_info: v.original_info,
            process_results: v.process_results,
        }
    }
}

/// 原图信息
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct PicOriginalInfo {
    /// 原图 Key
    #[serde(rename = "Key", default)]
    pub key: Option<String>,
    /// 访问路径
    #[serde(rename = "Location", default)]
    pub location: Option<String>,
    /// ETag
    #[serde(rename = "ETag", default)]
    pub etag: Option<String>,
    /// 图片信息
    #[serde(rename = "ImageInfo", default)]
    pub image_info: Option<PicImageInfo>,
}

/// 图片元信息
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct PicImageInfo {
    /// MD5
    #[serde(rename = "Md5", default)]
    pub md5: Option<String>,
    /// 格式
    #[serde(rename = "Format", default)]
    pub format: Option<String>,
    /// 宽
    #[serde(rename = "Width", default)]
    pub width: Option<i32>,
    /// 高
    #[serde(rename = "Height", default)]
    pub height: Option<i32>,
    /// 质量
    #[serde(rename = "Quality", default)]
    pub quality: Option<i32>,
    /// 主色调
    #[serde(rename = "Ave", default)]
    pub ave: Option<String>,
    /// 帧数
    #[serde(rename = "FrameCount", default)]
    pub frame_count: Option<i32>,
    /// 位深
    #[serde(rename = "BitDepth", default)]
    pub bit_depth: Option<i32>,
    /// 垂直 DPI
    #[serde(rename = "VerticalDpi", default)]
    pub vertical_dpi: Option<i32>,
    /// 水平 DPI
    #[serde(rename = "HorizontalDpi", default)]
    pub horizontal_dpi: Option<i32>,
}

/// 处理结果容器
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct PicProcessResults {
    /// 各规则输出对象
    #[serde(rename = "Object", default)]
    pub objects: Vec<PicProcessObject>,
}

/// 单条处理结果
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct PicProcessObject {
    /// 结果 Key
    #[serde(rename = "Key", default)]
    pub key: Option<String>,
    /// 路径
    #[serde(rename = "Location", default)]
    pub location: Option<String>,
    /// 格式
    #[serde(rename = "Format", default)]
    pub format: Option<String>,
    /// MD5
    #[serde(rename = "Md5", default)]
    pub md5: Option<String>,
    /// 宽
    #[serde(rename = "Width", default)]
    pub width: Option<i32>,
    /// 高
    #[serde(rename = "Height", default)]
    pub height: Option<i32>,
    /// 大小（字节）
    #[serde(rename = "Size", default)]
    pub size: Option<i64>,
    /// 质量
    #[serde(rename = "Quality", default)]
    pub quality: Option<i32>,
    /// 主色调
    #[serde(rename = "Ave", default)]
    pub ave: Option<String>,
    /// 帧数
    #[serde(rename = "FrameCount", default)]
    pub frame_count: Option<i32>,
    /// ETag
    #[serde(rename = "ETag", default)]
    pub etag: Option<String>,
}

/// `imageInfo` 响应（JSON）
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/113308>
/// - CI：<https://cloud.tencent.com/document/product/460/6927>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct ImageInfoResult {
    /// 格式
    #[serde(default)]
    pub format: Option<String>,
    /// 宽
    #[serde(default)]
    pub width: Option<String>,
    /// 高
    #[serde(default)]
    pub height: Option<String>,
    /// 大小
    #[serde(default)]
    pub size: Option<String>,
    /// MD5
    #[serde(default)]
    pub md5: Option<String>,
    /// 动态范围
    #[serde(default)]
    pub dynamic_range: Option<String>,
    /// 帧数
    #[serde(default)]
    pub frame_count: Option<String>,
    /// 位深
    #[serde(default)]
    pub bit_depth: Option<String>,
    /// 垂直 DPI
    #[serde(default)]
    pub vertical_dpi: Option<String>,
    /// 水平 DPI
    #[serde(default)]
    pub horizontal_dpi: Option<String>,
}

/// `imageAve` 响应（JSON）
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/113310>
/// - CI：<https://cloud.tencent.com/document/product/460/6928>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct ImageAveResult {
    /// 主色调，如 `0xRRGGBB`
    #[serde(rename = "RGB", default)]
    pub rgb: Option<String>,
}

/// 查询图片 AIGC 元数据响应（`GET /?ci-process=ImageAIGCMetadata`）
///
/// 无标识时响应为 `{}`，`aigc` 为 `None`。
///
/// 官方文档（CI）：<https://cloud.tencent.com/document/product/460/122025>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DescribeImageAigcMetadataResult {
    /// AIGC 元数据
    #[serde(rename = "AIGC", default)]
    pub aigc: Option<MediaAigcMetadata>,
}
