use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 从未启用时 GET 响应可能不含 `Status`。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "VersioningConfiguration")]
pub struct VersioningConfiguration {
    /// `Enabled` / `Suspended`；未启用过时为 `None`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}
