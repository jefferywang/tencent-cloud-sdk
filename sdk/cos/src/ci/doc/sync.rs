//! 文档预览同步接口
//!
//! 官方文档：
//! - 文档转码同步：
//!   - COS：<https://cloud.tencent.com/document/product/436/121090>
//!   - CI：<https://cloud.tencent.com/document/product/460/47074>
//! - 文档转 HTML：<https://cloud.tencent.com/document/product/436/121097>
//! - 预览链接 / Token：<https://cloud.tencent.com/document/product/436/121098>
//! - 获取文档元数据：<https://cloud.tencent.com/document/product/460/139810>
//! - 查询 AIGC 元数据：
//!   - COS：<https://cloud.tencent.com/document/product/436/124905>
//!   - CI：<https://cloud.tencent.com/document/product/460/123077>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;
use crate::ci::MediaAigcMetadata;

/// 文档转图片同步预览选项（`ci-process=doc-preview`）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DocPreviewOptions {
    /// 源文件后缀类型
    #[builder(into)]
    #[cos(query = "srcType")]
    pub src_type: Option<String>,
    /// 页码，默认从 1 开始
    #[cos(query = "page")]
    pub page: Option<i32>,
    /// 输出类型：`png` / `jpg`
    #[builder(into)]
    #[cos(query = "dstType")]
    pub dst_type: Option<String>,
    /// Office 文档打开密码
    #[builder(into)]
    #[cos(query = "password")]
    pub password: Option<String>,
    /// 是否显示批注：`0` 隐藏 / `1` 显示
    #[cos(query = "comment")]
    pub comment: Option<i32>,
    /// Excel：转换第 X 个表
    #[cos(query = "sheet")]
    pub sheet: Option<i32>,
    /// Excel：纸张方向，`0` 垂直 / `1` 水平
    #[cos(query = "excelPaperDirection")]
    pub excel_paper_direction: Option<i32>,
    /// Excel：纸张大小，`0` A4 / `1` A2 / `2` A0
    #[cos(query = "excelPaperSize")]
    pub excel_paper_size: Option<i32>,
    /// 转换后图片处理参数（可管道）
    #[builder(into)]
    #[cos(query = "ImageParams")]
    pub image_params: Option<String>,
    /// 图片质量 [1, 100]
    #[cos(query = "quality")]
    pub quality: Option<i32>,
    /// 缩放比例 [10, 200]
    #[cos(query = "scale")]
    pub scale: Option<i32>,
    /// 渲染 DPI [96, 600]
    #[cos(query = "imageDpi")]
    pub image_dpi: Option<i32>,
}

/// 文档转 HTML 同步预览选项（`ci-process=doc-preview&dstType=html`）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DocHtmlPreviewOptions {
    /// 源文件类型
    #[builder(into)]
    #[cos(query = "srcType")]
    pub src_type: Option<String>,
    /// 私有对象下载签名（需 URL Encode）
    #[builder(into)]
    #[cos(query = "sign")]
    pub sign: Option<String>,
    /// 是否可复制：`1` / `0`
    #[builder(into)]
    #[cos(query = "copyable")]
    pub copyable: Option<String>,
    /// 水印文字（URL 安全 Base64）
    #[builder(into)]
    #[cos(query = "htmlwaterword")]
    pub html_water_word: Option<String>,
    /// 水印 RGBA（URL 安全 Base64）
    #[builder(into)]
    #[cos(query = "htmlfillstyle")]
    pub html_fill_style: Option<String>,
    /// 水印文字样式（URL 安全 Base64）
    #[builder(into)]
    #[cos(query = "htmlfront")]
    pub html_front: Option<String>,
    /// 水印旋转角度 0–360
    #[builder(into)]
    #[cos(query = "htmlrotate")]
    pub html_rotate: Option<String>,
    /// 水印水平间距（px）
    #[builder(into)]
    #[cos(query = "htmlhorizontal")]
    pub html_horizontal: Option<String>,
    /// 水印垂直间距（px）
    #[builder(into)]
    #[cos(query = "htmlvertical")]
    pub html_vertical: Option<String>,
    /// 自定义预览配置（URL 安全 Base64 JSON）
    #[builder(into)]
    #[cos(query = "htmlParams")]
    pub html_params: Option<String>,
}

/// 获取文档 HTML 预览链接 / Token 选项（`weboffice_url`）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DocPreviewUrlOptions {
    /// `1` 返回预览链接与 Token；`2` 仅返回 Token
    #[cos(query = "weboffice_url")]
    pub weboffice_url: i32,
    /// Token 用户标识
    #[builder(into)]
    #[cos(query = "tokenuid")]
    pub token_uid: Option<String>,
    /// 私有对象下载签名
    #[builder(into)]
    #[cos(query = "sign")]
    pub sign: Option<String>,
    /// 是否可复制
    #[cos(query = "copyable")]
    pub copyable: Option<i32>,
    /// 水印文字（URL 安全 Base64）
    #[builder(into)]
    #[cos(query = "htmlwaterword")]
    pub html_water_word: Option<String>,
    /// 水印 RGBA（URL 安全 Base64）
    #[builder(into)]
    #[cos(query = "htmlfillstyle")]
    pub html_fill_style: Option<String>,
    /// 水印文字样式（URL 安全 Base64）
    #[builder(into)]
    #[cos(query = "htmlfront")]
    pub html_front: Option<String>,
    /// 旋转角度
    #[cos(query = "htmlrotate")]
    pub html_rotate: Option<i32>,
    /// 水平间距
    #[cos(query = "htmlhorizontal")]
    pub html_horizontal: Option<i32>,
    /// 垂直间距
    #[cos(query = "htmlvertical")]
    pub html_vertical: Option<i32>,
}

/// 文档 HTML 预览链接响应（JSON）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DocPreviewUrlResult {
    /// 预览链接
    #[serde(rename = "PreviewUrl", default)]
    pub preview_url: Option<String>,
    /// Token
    #[serde(rename = "Token", default)]
    pub token: Option<String>,
    /// Token 过期时间（Unix 秒，字符串）
    #[serde(rename = "TokenExpireTime", default)]
    pub token_expire_time: Option<String>,
}

/// 查询文档 AIGC 元数据响应（JSON）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DescribeDocAigcMetadataResult {
    /// AIGC 元数据
    #[serde(rename = "AIGC", default)]
    pub aigc: Option<MediaAigcMetadata>,
}

/// 获取文档元数据选项（`ci-process=doc-info`）
///
/// 官方文档：<https://cloud.tencent.com/document/product/460/139810>
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDocInfoOptions {
    /// 源文件后缀类型（当前仅支持 `pdf`；对象无后缀时可指定）
    #[builder(into)]
    #[cos(query = "srcType")]
    pub src_type: Option<String>,
    /// 加密 PDF 打开密码
    #[builder(into)]
    #[cos(query = "password")]
    pub password: Option<String>,
}

/// 文档元数据内容
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct DocMetadata {
    /// 文档格式（当前仅 `pdf`）
    #[serde(rename = "Format", default)]
    pub format: Option<String>,
    /// 总页数
    #[serde(rename = "TotalPageCount", default)]
    pub total_page_count: Option<String>,
    /// 文件大小（字节）
    #[serde(rename = "Size", default)]
    pub size: Option<String>,
    /// 是否加密：`true` / `false`
    #[serde(rename = "Encrypted", default)]
    pub encrypted: Option<String>,
    /// 文档创建时间（ISO 8601）
    #[serde(rename = "CreationDate", default)]
    pub creation_date: Option<String>,
    /// 文档修改时间（ISO 8601）
    #[serde(rename = "ModifyDate", default)]
    pub modify_date: Option<String>,
}

/// 获取文档元数据响应（`ci-process=doc-info`）
///
/// 官方文档：<https://cloud.tencent.com/document/product/460/139810>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeDocInfoResult {
    /// 文档元数据
    #[serde(rename = "DocMetadata", default)]
    pub doc_metadata: Option<DocMetadata>,
}
