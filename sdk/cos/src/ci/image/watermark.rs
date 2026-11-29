//! 图片 / 文字 / 盲水印规则构造
//!
//! 官方文档：
//! - 图片水印：COS <https://cloud.tencent.com/document/product/436/119424> · CI <https://cloud.tencent.com/document/product/460/6930>
//! - 文字水印：COS <https://cloud.tencent.com/document/product/436/119425> · CI <https://cloud.tencent.com/document/product/460/6951>
//! - 盲水印：COS <https://cloud.tencent.com/document/product/436/115949> · CI <https://cloud.tencent.com/document/product/460/19017>
//! - 管道：COS <https://cloud.tencent.com/document/product/436/119428> · CI <https://cloud.tencent.com/document/product/460/15293>
//! - 极智压缩（API）：COS <https://cloud.tencent.com/document/product/436/113323> · CI <https://cloud.tencent.com/document/product/460/94856>

use std::fmt;

use crate::url_safe_base64;

/// 将多条处理规则用 `|` 管道拼接（最多 10 层）
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/119428>
/// - CI：<https://cloud.tencent.com/document/product/460/15293>
pub fn pipe_rules(rules: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    rules
        .into_iter()
        .map(|r| r.as_ref().to_string())
        .filter(|r| !r.is_empty())
        .collect::<Vec<_>>()
        .join("|")
}

/// 极智压缩规则（固定 `imageSlim`）
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/113323>
/// - CI：<https://cloud.tencent.com/document/product/460/94856>
pub fn image_slim_rule() -> &'static str {
    "imageSlim"
}

/// 图片水印 `watermark/1/...`
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/119424>
/// - CI：<https://cloud.tencent.com/document/product/460/6930>
#[derive(Debug, Clone, Default)]
pub struct ImageWatermark {
    ops: Vec<String>,
}

impl ImageWatermark {
    /// 使用水印图 URL（将自动 URL 安全 Base64）
    pub fn from_image_url(url: impl AsRef<[u8]>) -> Self {
        Self {
            ops: vec![format!("image/{}", url_safe_base64(url))],
        }
    }

    /// 使用桶内对象键（将自动 URL 安全 Base64）
    pub fn from_image_key(key: impl AsRef<[u8]>) -> Self {
        Self {
            ops: vec![format!("image_key/{}", url_safe_base64(key))],
        }
    }

    /// `/gravity/{g}`
    pub fn gravity(mut self, g: impl Into<String>) -> Self {
        self.ops.push(format!("gravity/{}", g.into()));
        self
    }

    /// `/dx/{px}`
    pub fn dx(mut self, px: i32) -> Self {
        self.ops.push(format!("dx/{px}"));
        self
    }

    /// `/dy/{px}`
    pub fn dy(mut self, px: i32) -> Self {
        self.ops.push(format!("dy/{px}"));
        self
    }

    /// `/dissolve/{1-100}`
    pub fn dissolve(mut self, v: u32) -> Self {
        self.ops.push(format!("dissolve/{v}"));
        self
    }

    /// `/blogo/{1|2}`
    pub fn blogo(mut self, mode: u8) -> Self {
        self.ops.push(format!("blogo/{mode}"));
        self
    }

    /// `/scatype/{1|2|3}`
    pub fn scatype(mut self, t: u8) -> Self {
        self.ops.push(format!("scatype/{t}"));
        self
    }

    /// `/spcent/{n}`
    pub fn spcent(mut self, n: u32) -> Self {
        self.ops.push(format!("spcent/{n}"));
        self
    }

    /// 平铺：`/batch/1`
    pub fn batch(mut self) -> Self {
        self.ops.push("batch/1".into());
        self
    }

    /// `/spacing/{0-100}`
    pub fn spacing(mut self, n: u32) -> Self {
        self.ops.push(format!("spacing/{n}"));
        self
    }

    /// `/degree/{0-360}`
    pub fn degree(mut self, deg: u32) -> Self {
        self.ops.push(format!("degree/{deg}"));
        self
    }

    /// 生成规则字符串
    pub fn build(&self) -> String {
        format!("watermark/1/{}", self.ops.join("/"))
    }
}

impl fmt::Display for ImageWatermark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.build())
    }
}

/// 文字水印 `watermark/2/...`
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/119425>
/// - CI：<https://cloud.tencent.com/document/product/460/6951>
#[derive(Debug, Clone)]
pub struct TextWatermark {
    ops: Vec<String>,
}

impl TextWatermark {
    /// `text` 为明文，内部做 URL 安全 Base64
    pub fn new(text: impl AsRef<[u8]>) -> Self {
        Self {
            ops: vec![format!("text/{}", url_safe_base64(text))],
        }
    }

    /// `/font/{b64}`（传入明文字体名）
    pub fn font(mut self, font: impl AsRef<[u8]>) -> Self {
        self.ops.push(format!("font/{}", url_safe_base64(font)));
        self
    }

    /// `/fontsize/{pt}`
    pub fn fontsize(mut self, pt: u32) -> Self {
        self.ops.push(format!("fontsize/{pt}"));
        self
    }

    /// `/fill/{color}`，`color` 如 `#FF0000`（内部 Base64）
    pub fn fill(mut self, color: impl AsRef<[u8]>) -> Self {
        self.ops.push(format!("fill/{}", url_safe_base64(color)));
        self
    }

    /// `/dissolve/{1-100}`
    pub fn dissolve(mut self, v: u32) -> Self {
        self.ops.push(format!("dissolve/{v}"));
        self
    }

    /// `/gravity/{g}`
    pub fn gravity(mut self, g: impl Into<String>) -> Self {
        self.ops.push(format!("gravity/{}", g.into()));
        self
    }

    /// `/dx/{px}`
    pub fn dx(mut self, px: i32) -> Self {
        self.ops.push(format!("dx/{px}"));
        self
    }

    /// `/dy/{px}`
    pub fn dy(mut self, px: i32) -> Self {
        self.ops.push(format!("dy/{px}"));
        self
    }

    /// `/degree/{0-360}`
    pub fn degree(mut self, deg: u32) -> Self {
        self.ops.push(format!("degree/{deg}"));
        self
    }

    /// 平铺
    pub fn batch(mut self) -> Self {
        self.ops.push("batch/1".into());
        self
    }

    /// `/spacing/{0-100}`
    pub fn spacing(mut self, n: u32) -> Self {
        self.ops.push(format!("spacing/{n}"));
        self
    }

    /// `/shadow/{0-100}`
    pub fn shadow(mut self, n: u32) -> Self {
        self.ops.push(format!("shadow/{n}"));
        self
    }

    /// `/scatype/{t}`
    pub fn scatype(mut self, t: u8) -> Self {
        self.ops.push(format!("scatype/{t}"));
        self
    }

    /// `/spcent/{n}`
    pub fn spcent(mut self, n: u32) -> Self {
        self.ops.push(format!("spcent/{n}"));
        self
    }

    /// 生成规则字符串
    pub fn build(&self) -> String {
        format!("watermark/2/{}", self.ops.join("/"))
    }
}

impl fmt::Display for TextWatermark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.build())
    }
}

/// 添加盲水印 `watermark/3/...`
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/115949>
/// - CI：<https://cloud.tencent.com/document/product/460/19017>
#[derive(Debug, Clone)]
pub struct BlindWatermark {
    ops: Vec<String>,
}

impl BlindWatermark {
    /// `type`：1 半盲图 / 2 全盲图 / 3 文字盲
    pub fn add(r#type: u8) -> Self {
        Self {
            ops: vec![format!("type/{type}")],
        }
    }

    /// 图片水印 URL（明文，内部 Base64）
    pub fn image_url(mut self, url: impl AsRef<[u8]>) -> Self {
        self.ops.push(format!("image/{}", url_safe_base64(url)));
        self
    }

    /// 文字内容（明文，内部 Base64）
    pub fn text(mut self, text: impl AsRef<[u8]>) -> Self {
        self.ops.push(format!("text/{}", url_safe_base64(text)));
        self
    }

    /// `/version/{1.0|2.0|3.0}`
    pub fn version(mut self, v: impl Into<String>) -> Self {
        self.ops.push(format!("version/{}", v.into()));
        self
    }

    /// `/level/{0-3}`
    pub fn level(mut self, level: u8) -> Self {
        self.ops.push(format!("level/{level}"));
        self
    }

    /// 生成添加盲水印规则
    pub fn build(&self) -> String {
        format!("watermark/3/{}", self.ops.join("/"))
    }
}

impl fmt::Display for BlindWatermark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.build())
    }
}

/// 提取盲水印 `watermark/4/...`
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/115949>
/// - CI：<https://cloud.tencent.com/document/product/460/19017>
#[derive(Debug, Clone)]
pub struct ExtractBlindWatermark {
    ops: Vec<String>,
}

impl ExtractBlindWatermark {
    /// `type` 需与添加时一致
    pub fn new(r#type: u8) -> Self {
        Self {
            ops: vec![format!("type/{type}")],
        }
    }

    /// 原图或水印图 URL（按 type 含义）
    pub fn image_url(mut self, url: impl AsRef<[u8]>) -> Self {
        self.ops.push(format!("image/{}", url_safe_base64(url)));
        self
    }

    /// `/version/...`
    pub fn version(mut self, v: impl Into<String>) -> Self {
        self.ops.push(format!("version/{}", v.into()));
        self
    }

    /// 生成提取规则
    pub fn build(&self) -> String {
        format!("watermark/4/{}", self.ops.join("/"))
    }
}

impl fmt::Display for ExtractBlindWatermark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.build())
    }
}
