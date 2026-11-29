//! 原图保护开通 / 查询 / 关闭
//!
//! Host 为 `{bucket}.pic.{region}.myqcloud.com`。开启后需配合样式访问；
//! 有效后缀：`jpg` / `jpeg` / `png` / `webp` / `bmp` / `gif` / `heif`。
//!
//! 官方文档（CI）：
//! - 开通：<https://cloud.tencent.com/document/product/460/30121>
//! - 查询：<https://cloud.tencent.com/document/product/460/30120>
//! - 关闭：<https://cloud.tencent.com/document/product/460/30122>

use bon::Builder;
use bytes::Bytes;
use http::HeaderMap;

use crate::{CosResult, FromHttpResponse};

/// 原图保护后缀列表
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct OriginProtectSuffixs {
    /// 图片后缀，如 `jpg`、`png`
    #[serde(rename = "Suffix", default)]
    pub suffix: Vec<String>,
}

impl OriginProtectSuffixs {
    /// 由后缀列表构造
    pub fn from_suffixes(suffixes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            suffix: suffixes.into_iter().map(Into::into).collect(),
        }
    }
}

/// 开通原图保护请求体（`PUT /?origin-protect`）
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "OriginProtect")]
pub struct OpenOriginProtectRequest {
    /// 生效的图片后缀集合
    #[serde(rename = "Suffixs")]
    pub suffixs: OriginProtectSuffixs,
}

/// 查询原图保护状态响应（`GET /?origin-protect`）
///
/// 响应形如 `<OriginProtectStatus>on</OriginProtectStatus>`。
#[derive(Debug, Clone, Default)]
pub struct GetOriginProtectResult {
    /// `on` / `off`
    pub status: String,
}

impl FromHttpResponse for GetOriginProtectResult {
    fn from_http(_: u16, _: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let s = std::str::from_utf8(body.as_ref()).unwrap_or("");
        let status = s
            .trim()
            .strip_prefix("<OriginProtectStatus>")
            .and_then(|rest| rest.strip_suffix("</OriginProtectStatus>"))
            .map(|v| v.trim().to_string())
            .unwrap_or_else(|| {
                if let (Some(a), Some(b)) = (s.find('>'), s.rfind("</")) {
                    s[a + 1..b].trim().to_string()
                } else {
                    s.trim().to_string()
                }
            });
        Ok(Self { status })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_origin_protect_xml() {
        let req = OpenOriginProtectRequest::builder()
            .suffixs(OriginProtectSuffixs::from_suffixes(["jpg", "png", "webp"]))
            .build();
        let xml = quick_xml::se::to_string(&req).unwrap();
        assert!(xml.contains("<OriginProtect>"));
        assert!(xml.contains("<Suffixs>"));
        assert!(xml.contains("<Suffix>jpg</Suffix>"));
        assert!(xml.contains("<Suffix>png</Suffix>"));
        assert!(xml.contains("<Suffix>webp</Suffix>"));
    }

    #[test]
    fn get_origin_protect_status() {
        let body = Bytes::from_static(b"<OriginProtectStatus>on</OriginProtectStatus>");
        let r = GetOriginProtectResult::from_http(200, &HeaderMap::new(), body).unwrap();
        assert_eq!(r.status, "on");
    }
}
