//! CI 图片防盗链（黑白名单）
//!
//! Host 为 `{bucket}.pic.{region}.myqcloud.com`。
//!
//! 官方文档：
//! - 设置：<https://cloud.tencent.com/document/product/460/30116>
//! - 查询：<https://cloud.tencent.com/document/product/460/30115>

use bon::Builder;

use crate::FromHttpResponse;

/// 设置防盗链请求体（`PUT /?hotlink`）
///
/// `hotlink_type`：`white` 白名单、`black` 黑名单、`off` 关闭。
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Hotlink")]
pub struct SetHotLinkRequest {
    /// 域名列表；`Type` 为 `off` 时可为空
    #[serde(rename = "Url", default, skip_serializing_if = "Vec::is_empty")]
    pub url: Vec<String>,

    /// 防盗链类型：`white` / `black` / `off`
    #[builder(into)]
    #[serde(rename = "Type")]
    pub hotlink_type: String,
}

/// 查询防盗链响应（`GET /?hotlink`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Hotlink")]
pub struct GetHotLinkResult {
    /// 状态（如 `on`）
    #[serde(rename = "Status", default)]
    pub status: Option<String>,

    /// 防盗链类型：`white` / `black` / `off`
    #[serde(rename = "Type", default)]
    pub hotlink_type: Option<String>,

    /// 域名列表
    #[serde(rename = "Url", default)]
    pub url: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_hot_link_xml() {
        let req = SetHotLinkRequest::builder()
            .url(vec!["www.example1.com".into(), "www.example2.com".into()])
            .hotlink_type("black")
            .build();
        let xml = quick_xml::se::to_string(&req).unwrap();
        assert!(xml.contains("<Hotlink>"));
        assert!(xml.contains("<Type>black</Type>"));
        assert!(xml.contains("<Url>www.example1.com</Url>"));
        assert!(xml.contains("<Url>www.example2.com</Url>"));
    }

    #[test]
    fn get_hot_link_xml() {
        let xml = r#"<Hotlink>
  <Status>on</Status>
  <Type>white</Type>
  <Url>xxx</Url>
  <Url>yyy</Url>
</Hotlink>"#;
        let r: GetHotLinkResult = quick_xml::de::from_str(xml).unwrap();
        assert_eq!(r.status.as_deref(), Some("on"));
        assert_eq!(r.hotlink_type.as_deref(), Some("white"));
        assert_eq!(r.url, vec!["xxx", "yyy"]);
    }
}
