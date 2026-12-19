use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::{CosError, CosOptions, CosResult, FromHttpResponse, service::Owner};

/// 列出对象的请求选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct BucketGetObjectsOptions {
    /// 前缀过滤
    #[builder(into)]
    #[cos(query = "prefix")]
    pub prefix: Option<String>,

    /// 分隔符
    #[builder(into)]
    #[cos(query = "delimiter")]
    pub delimiter: Option<String>,

    /// 编码类型
    #[builder(into)]
    #[cos(query = "encoding-type")]
    pub encoding_type: Option<String>,

    /// 起始标记（分页）
    #[builder(into)]
    #[cos(query = "marker")]
    pub marker: Option<String>,

    /// 单次返回最大数量
    #[cos(query = "max-keys")]
    pub max_keys: Option<u32>,
}

impl BucketGetObjectsOptions {
    /// 构造符合 Rapid Bucket GetBucket 约束的列举选项
    ///
    /// Rapid 要求：
    /// - `delimiter` 必须为 `/`
    /// - 若指定 `prefix`，必须以 `/` 结尾（目录前缀）；根目录列举不传 `prefix`
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/139748>
    pub fn for_rapid(
        prefix: Option<impl Into<String>>,
        marker: Option<impl Into<String>>,
        max_keys: Option<u32>,
    ) -> CosResult<Self> {
        let prefix = prefix.map(|p| p.into());
        if let Some(ref p) = prefix
            && !p.is_empty()
            && !p.ends_with('/')
        {
            return Err(CosError::InvalidParameter(
                "Rapid GetBucket prefix must be empty or end with '/'".into(),
            ));
        }
        Ok(Self {
            prefix: prefix.filter(|p| !p.is_empty()),
            delimiter: Some("/".into()),
            encoding_type: None,
            marker: marker.map(|m| m.into()),
            max_keys,
        })
    }
}

/// 公共前缀（列对象时按 delimiter 分组的结果）
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CommonPrefix {
    /// 前缀
    #[serde(rename = "Prefix", default)]
    pub prefix: String,
}

/// 对象信息（列表中的对象）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ObjectInfo {
    /// 对象键名
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 最后修改时间
    #[serde(rename = "LastModified", default)]
    pub last_modified: String,

    /// ETag
    #[serde(rename = "ETag", default)]
    pub etag: String,

    /// 对象大小（字节）
    #[serde(rename = "Size", default)]
    pub size: u64,

    /// 所有者
    #[serde(rename = "Owner", default)]
    pub owner: Option<Owner>,

    /// 存储类型
    #[serde(rename = "StorageClass", default)]
    pub storage_class: String,

    /// 存储层级（如智能分层中的层级）
    #[serde(
        rename = "StorageTier",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub storage_tier: Option<String>,

    /// 恢复状态（归档对象恢复时）
    #[serde(
        rename = "RestoreStatus",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 恢复状态
    pub restore_status: Option<String>,

    /// 版本 ID
    #[serde(rename = "VersionId", default, skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,

    /// 分块号（用于分块列表）
    #[serde(
        rename = "PartNumber",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub part_number: Option<u32>,
}

/// 列出对象的返回结果
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListBucketResult")]
pub struct ListBucketResult {
    /// 存储桶名称
    #[serde(rename = "Name", default)]
    pub name: String,

    /// 前缀
    #[serde(rename = "Prefix", default)]
    pub prefix: String,

    /// 分页标记
    #[serde(rename = "Marker", default)]
    pub marker: String,

    /// 下一页标记
    #[serde(rename = "NextMarker", default)]
    pub next_marker: String,

    /// 最大返回数量
    #[serde(rename = "MaxKeys", default)]
    pub max_keys: u32,

    /// 是否截断
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,

    /// 对象列表
    #[serde(rename = "Contents", default)]
    pub contents: Vec<ObjectInfo>,

    /// 公共前缀列表
    #[serde(rename = "CommonPrefixes", default)]
    pub common_prefixes: Vec<CommonPrefix>,

    /// 分隔符
    #[serde(rename = "Delimiter", default)]
    pub delimiter: String,

    /// 编码类型
    #[serde(rename = "EncodingType", default)]
    pub encoding_type: String,
}

impl ListBucketResult {
    /// 当 `EncodingType` 为 `url` 时，解码对象键、前缀、分页标记等字段
    pub(crate) fn decode_url_encoding(&mut self) -> CosResult<()> {
        if !crate::helper::is_url_encoding(Some(self.encoding_type.as_str())) {
            return Ok(());
        }
        crate::helper::decode_url_encoded_field(&mut self.prefix)?;
        crate::helper::decode_url_encoded_field(&mut self.marker)?;
        crate::helper::decode_url_encoded_field(&mut self.next_marker)?;
        crate::helper::decode_url_encoded_field(&mut self.delimiter)?;
        for obj in &mut self.contents {
            crate::helper::decode_url_encoded_field(&mut obj.key)?;
        }
        for prefix in &mut self.common_prefixes {
            crate::helper::decode_url_encoded_field(&mut prefix.prefix)?;
        }
        Ok(())
    }
}

/// 获取对象版本列表的请求选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct BucketGetObjectVersionsOptions {
    /// 前缀过滤
    #[builder(into)]
    #[cos(query = "prefix")]
    pub prefix: Option<String>,

    /// 分隔符
    #[builder(into)]
    #[cos(query = "delimiter")]
    pub delimiter: Option<String>,

    /// 编码类型
    #[builder(into)]
    #[cos(query = "encoding-type")]
    pub encoding_type: Option<String>,

    /// 键标记
    #[builder(into)]
    #[cos(query = "key-marker")]
    pub key_marker: Option<String>,

    /// 版本 ID 标记
    #[builder(into)]
    #[cos(query = "version-id-marker")]
    pub version_id_marker: Option<String>,

    /// 单次返回最大数量
    #[builder(into)]
    #[cos(query = "max-keys")]
    pub max_keys: Option<u32>,
}

/// 获取对象版本列表的返回结果
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListVersionsResult")]
pub struct BucketGetObjectVersionsResult {
    /// 编码格式，对应请求中的 encoding-type 参数，且仅当请求中指定了 encoding-type 参数才会返回该节点
    #[serde(rename = "EncodingType", default)]
    pub encoding_type: Option<String>,

    /// 存储桶名称
    #[serde(rename = "Name", default)]
    pub name: String,

    /// 前缀
    #[serde(rename = "Prefix", default)]
    pub prefix: String,

    /// 键标记
    #[serde(rename = "KeyMarker", default)]
    pub key_marker: String,

    /// 版本 ID 标记
    #[serde(rename = "VersionIdMarker", default)]
    pub version_id_marker: String,

    /// 最大返回数量
    #[serde(rename = "MaxKeys", default)]
    pub max_keys: u32,

    /// 是否截断
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,

    /// 下一个键标记
    #[serde(rename = "NextKeyMarker", default)]
    pub next_key_marker: String,

    /// 下一个版本 ID 标记
    #[serde(rename = "NextVersionIdMarker", default)]
    pub next_version_id_marker: String,

    /// 分隔符，对应请求中的 delimiter 参数，且仅当请求中指定了 delimiter 参数才会返回该节点
    #[serde(rename = "Delimiter", default)]
    pub delimiter: Option<String>,

    /// 公共前缀列表
    #[serde(rename = "CommonPrefixes", default)]
    pub common_prefixes: Vec<CommonPrefix>,

    /// 对象版本列表
    #[serde(rename = "Version", default)]
    pub versions: Vec<ObjectVersion>,

    /// 删除标记列表
    #[serde(rename = "DeleteMarker", default)]
    pub delete_markers: Vec<DeleteMarker>,
}

impl BucketGetObjectVersionsResult {
    /// 当 `EncodingType` 为 `url` 时，解码对象键、前缀、分页标记等字段
    pub(crate) fn decode_url_encoding(&mut self) -> CosResult<()> {
        if !crate::helper::is_url_encoding(self.encoding_type.as_deref()) {
            return Ok(());
        }
        crate::helper::decode_url_encoded_field(&mut self.prefix)?;
        crate::helper::decode_url_encoded_field(&mut self.key_marker)?;
        crate::helper::decode_url_encoded_field(&mut self.next_key_marker)?;
        crate::helper::decode_opt_url_encoded_field(&mut self.delimiter)?;
        for prefix in &mut self.common_prefixes {
            crate::helper::decode_url_encoded_field(&mut prefix.prefix)?;
        }
        for version in &mut self.versions {
            crate::helper::decode_url_encoded_field(&mut version.key)?;
        }
        for marker in &mut self.delete_markers {
            crate::helper::decode_url_encoded_field(&mut marker.key)?;
        }
        Ok(())
    }
}

/// 对象版本信息
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ObjectVersion {
    /// 对象键名
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 版本 ID
    #[serde(rename = "VersionId", default)]
    pub version_id: String,

    /// 是否为最新版本
    #[serde(rename = "IsLatest", default)]
    pub is_latest: bool,

    /// 最后修改时间
    #[serde(rename = "LastModified", default)]
    pub last_modified: String,

    /// ETag
    #[serde(rename = "ETag", default)]
    pub etag: String,

    /// 大小
    #[serde(rename = "Size", default)]
    pub size: u64,

    /// 存储类型
    #[serde(rename = "StorageClass", default)]
    pub storage_class: String,

    /// 当对象为智能分层存储类型时，指示对象当前所处的存储层，枚举值：FREQUENT（高频访问层），INFREQUENT（低频访问层）。仅当 StorageClass 为 INTELLIGENT_TIERING（智能分层存储）时才会返回该节点
    #[serde(rename = "StorageTier", default)]
    pub storage_tier: Option<String>,

    /// 所有者
    #[serde(rename = "Owner", default)]
    pub owner: Option<Owner>,
}

/// 删除标记
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DeleteMarker {
    /// 对象键名
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 版本 ID
    #[serde(rename = "VersionId", default)]
    pub version_id: String,

    /// 是否为最新版本
    #[serde(rename = "IsLatest", default)]
    pub is_latest: bool,

    /// 最后修改时间
    #[serde(rename = "LastModified", default)]
    pub last_modified: String,

    /// 所有者
    #[serde(rename = "Owner", default)]
    pub owner: Option<Owner>,
}
