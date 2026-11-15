use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 开启后只能暂停，不能关闭；从未启用时 GET 可能不含 `Status`。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "AccelerateConfiguration")]
pub struct AccelerateConfiguration {
    /// `Enabled` / `Suspended`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,

    /// 加速类型，一般为 `COS`（仅 GET 常见）
    #[builder(into)]
    #[serde(rename = "Type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}
