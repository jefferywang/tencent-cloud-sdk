use serde::{Deserialize, Serialize};

use crate::{FromHttpResponse, Region};

/// GET Bucket location 响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8275>
///
/// 响应体为根元素 `LocationConstraint`，文本内容为地域标识（如 `ap-beijing`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "LocationConstraint")]
pub struct BucketLocationResult {
    /// 存储桶所在地域
    #[serde(rename = "$text", default)]
    pub location: Region,
}
