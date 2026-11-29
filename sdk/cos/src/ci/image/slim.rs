//! 极智压缩 / Guetzli 压缩配置
//!
//! 官方文档：
//! - 开通极智压缩：COS <https://cloud.tencent.com/document/product/436/113320> · CI <https://cloud.tencent.com/document/product/460/95042>
//! - 查询极智压缩：COS <https://cloud.tencent.com/document/product/436/113322> · CI <https://cloud.tencent.com/document/product/460/95043>
//! - 关闭极智压缩：COS <https://cloud.tencent.com/document/product/436/113321> · CI <https://cloud.tencent.com/document/product/460/95044>
//! - 开通 Guetzli：COS <https://cloud.tencent.com/document/product/436/119420> · CI <https://cloud.tencent.com/document/product/460/30112>
//! - 查询 Guetzli：COS <https://cloud.tencent.com/document/product/436/119421> · CI <https://cloud.tencent.com/document/product/460/30111>
//! - 关闭 Guetzli：COS <https://cloud.tencent.com/document/product/436/119422> · CI <https://cloud.tencent.com/document/product/460/30113>

use bon::Builder;
use bytes::Bytes;
use http::HeaderMap;

use crate::{CosResult, FromHttpResponse};

/// 开通极智压缩请求体
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "ImageSlim")]
pub struct PutImageSlimRequest {
    /// 模式：`API` / `Auto`，可逗号组合如 `Auto,API`
    #[builder(into)]
    #[serde(rename = "SlimMode")]
    pub slim_mode: String,

    /// `Auto` 模式下自动压缩的后缀列表
    #[serde(rename = "Suffixs", default, skip_serializing_if = "Option::is_none")]
    pub suffixs: Option<ImageSlimSuffixs>,
}

/// 极智压缩后缀列表容器
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ImageSlimSuffixs {
    /// 后缀：`jpg` / `png` / `gif`
    #[serde(rename = "Suffix", default)]
    pub suffix: Vec<String>,
}

impl ImageSlimSuffixs {
    /// 由后缀列表构造
    pub fn from_suffixes(suffixes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            suffix: suffixes.into_iter().map(Into::into).collect(),
        }
    }
}

/// 查询极智压缩状态响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ImageSlim")]
pub struct DescribeImageSlimResult {
    /// `on` / `off`
    #[serde(rename = "Status", default)]
    pub status: Option<String>,

    /// `API` / `Auto` / 组合
    #[serde(rename = "SlimMode", default)]
    pub slim_mode: Option<String>,

    /// 自动压缩后缀
    #[serde(rename = "Suffixs", default)]
    pub suffixs: Option<ImageSlimSuffixs>,
}

/// 查询 Guetzli 状态响应
///
/// 响应形如 `<GuetzliStatus>on</GuetzliStatus>`。
#[derive(Debug, Clone, Default)]
pub struct DescribeGuetzliResult {
    /// `on` / `off`
    pub status: String,
}

impl FromHttpResponse for DescribeGuetzliResult {
    fn from_http(_: u16, _: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let s = std::str::from_utf8(body.as_ref()).unwrap_or("");
        let status = s
            .trim()
            .strip_prefix("<GuetzliStatus>")
            .and_then(|rest| rest.strip_suffix("</GuetzliStatus>"))
            .map(|v| v.trim().to_string())
            .unwrap_or_else(|| {
                // 兼容带 XML 声明或空白
                if let (Some(a), Some(b)) = (s.find('>'), s.rfind("</")) {
                    s[a + 1..b].trim().to_string()
                } else {
                    s.trim().to_string()
                }
            });
        Ok(Self { status })
    }
}
