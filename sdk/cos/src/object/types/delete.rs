use bon::Builder;
use tencent_cloud_cos_derive::{CosOptions, FromHttpResponse};

use crate::FromResponseHeaders;

/// DELETE Object 请求选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectDeleteOptions {
    /// 版本 ID（经典 COS 版本控制）
    #[builder(into)]
    #[cos(query = "versionId")]
    pub version_id: Option<String>,

    /// Rapid：是否递归删除目录对象及其子对象（`x-cos-delete-recursive`）
    ///
    /// 仅对以 `/` 结尾的目录对象有意义；对文件对象携带会返回 `InvalidArgument`。
    /// 官方文档：<https://cloud.tencent.com/document/product/436/139730>
    #[cos(header = "x-cos-delete-recursive")]
    pub delete_recursive: Option<bool>,
}

/// DELETE Object 响应
#[derive(Debug, Clone, Default, FromResponseHeaders, FromHttpResponse)]
#[cos(from_http = "headers")]
pub struct ObjectDeleteResponse {
    /// 对象的版本 ID 或删除标记的版本 ID
    #[cos(header = "x-cos-version-id")]
    pub version_id: Option<String>,

    /// * 当使用 versionId 请求参数指定删除标记的版本 ID 时，将返回此响应头部且值为 true，代表删除的版本 ID 对应的是一个删除标记
    /// * 当未使用 versionId 请求参数，且指定对象所在的存储桶启用了版本控制时，将返回此响应头部且值为 true，代表该删除请求创建了一个删除标记作为对象的最新版本
    #[cos(header = "x-cos-delete-marker")]
    pub delete_marker: Option<bool>,
}

/// 批量删除中的单个对象标识
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8289>
#[derive(Debug, Clone, Builder, serde::Serialize)]
pub struct DeleteObjectIdentifier {
    /// 要删除的对象键（无需以 `/` 开头）
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,

    /// 版本 ID。启用版本控制且要删除指定版本时填写；未开启版本控制或需插入删除标记时无需指定
    #[builder(into)]
    #[serde(rename = "VersionId", skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
}

impl From<String> for DeleteObjectIdentifier {
    fn from(key: String) -> Self {
        Self {
            key,
            version_id: None,
        }
    }
}

impl From<&str> for DeleteObjectIdentifier {
    fn from(key: &str) -> Self {
        Self {
            key: key.to_string(),
            version_id: None,
        }
    }
}

/// DELETE Multiple Objects 请求体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8289>
///
/// 单次请求最多删除 1000 个对象。
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Delete")]
pub struct DeleteMultipleObjectsRequest {
    /// Quiet 模式：`true` 时响应仅包含删除失败的对象；`false`（默认）为 Verbose 模式，包含每个对象的删除结果
    #[builder(default)]
    #[serde(rename = "Quiet")]
    pub quiet: bool,

    /// 要删除的对象列表（最多 1000 个）
    #[serde(rename = "Object")]
    pub objects: Vec<DeleteObjectIdentifier>,
}

/// DELETE Multiple Objects 响应体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8289>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "DeleteResult")]
pub struct DeleteMultipleObjectsResult {
    /// 删除成功的对象条目（Quiet 模式下不返回）
    #[serde(rename = "Deleted", default)]
    pub deleted: Vec<DeletedObject>,

    /// 删除失败的对象条目
    #[serde(rename = "Error", default)]
    pub errors: Vec<DeleteObjectError>,
}

/// 批量删除中删除成功的对象条目
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DeletedObject {
    /// 删除成功的对象键
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 仅当对该对象的删除创建了一个删除标记，或删除的是该对象的一个删除标记时才返回，固定为 `true`
    #[serde(rename = "DeleteMarker", default)]
    pub delete_marker: Option<bool>,

    /// 创建或删除的删除标记的版本 ID
    #[serde(rename = "DeleteMarkerVersionId", default)]
    pub delete_marker_version_id: Option<String>,

    /// 删除成功的版本 ID（仅当请求中指定了要删除对象的版本 ID 时返回）
    #[serde(rename = "VersionId", default)]
    pub version_id: Option<String>,
}

/// 批量删除中删除失败的对象条目
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DeleteObjectError {
    /// 删除失败的对象键
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 删除失败的版本 ID（仅当请求中指定了版本 ID 时返回）
    #[serde(rename = "VersionId", default)]
    pub version_id: Option<String>,

    /// 删除失败的错误码
    #[serde(rename = "Code", default)]
    pub code: String,

    /// 删除失败的具体错误信息
    #[serde(rename = "Message", default)]
    pub message: String,
}
