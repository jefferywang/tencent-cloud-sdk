use bon::Builder;

// ---------------------------------------------------------------------------
// Manifest
// ---------------------------------------------------------------------------

/// 待处理对象清单
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Manifest {
    /// 清单文件位置
    #[serde(rename = "Location")]
    pub location: ManifestLocation,

    /// 清单格式说明
    #[serde(rename = "Spec")]
    pub spec: ManifestSpec,
}

/// 清单文件位置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ManifestLocation {
    /// 清单对象 ETag（1–1024 字节）
    #[builder(into)]
    #[serde(rename = "ETag")]
    pub etag: String,

    /// 清单对象 ARN（1–1024 字节）
    #[builder(into)]
    #[serde(rename = "ObjectArn")]
    pub object_arn: String,

    /// 清单对象版本 ID
    #[builder(into)]
    #[serde(
        rename = "ObjectVersionId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub object_version_id: Option<String>,
}

/// 清单格式
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ManifestSpec {
    /// 格式：`COSBatchOperations_CSV_V1` 或 `COSInventoryReport_CSV_V1`
    #[builder(into)]
    #[serde(rename = "Format")]
    pub format: String,

    /// CSV 字段列表（Format 为 `COSBatchOperations_CSV_V1` 时使用）
    ///
    /// 合法值：`Ignore`、`Bucket`、`Key`、`VersionId`
    #[serde(rename = "Fields", default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<ManifestFields>,
}

/// 清单字段列表（`<Fields><member>...</member></Fields>`）
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ManifestFields {
    /// 字段成员列表
    #[serde(rename = "member", default)]
    pub member: Vec<String>,
}

impl ManifestFields {
    /// 由字段名列表构造
    pub fn from_members(members: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            member: members.into_iter().map(Into::into).collect(),
        }
    }
}
