use bon::Builder;
use http::Method;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::{
    CosError, CosOptions, CosRequest, CosResponse, CosResult, FromResponseHeaders, Region,
    RequestParts, bucket::BucketService, service::Owner,
};

/// HEAD Bucket 的返回结果（来自响应头）
#[derive(Debug, Clone, Default, PartialEq, FromResponseHeaders)]
pub struct BucketHeadResult {
    /// 存储桶所在地域，如 `ap-beijing`
    #[cos(header = "x-cos-bucket-region")]
    pub region: Option<Region>,

    /// 存储桶 AZ 类型，仅多 AZ 存储桶返回，值固定为 `MAZ`
    #[cos(header = "x-cos-bucket-az-type")]
    pub az_type: Option<String>,
}

/// 创建存储桶的选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct BucketPutOptions {
    /// ACL 权限设置（展开为 `x-cos-acl`、`x-cos-grant-*` 请求头）
    #[cos(flatten)]
    pub acl: Option<AclHeaderOptions>,

    /// 多 AZ 配置（XML 请求体）
    #[cos(body = "xml")]
    pub bucket_config: Option<CreateBucketConfiguration>,

    /// 创建时打标签（x-cos-tagging 头部，格式 "key1=value1&key2=value2"）
    #[builder(into)]
    #[cos(header = "x-cos-tagging")]
    pub x_cos_tagging: Option<String>,
}

#[derive(Debug, Clone, Builder, Serialize)]
pub struct CreateBucketConfiguration {
    /// 多 AZ 配置
    #[builder(into)]
    #[serde(rename = "BucketAZConfig", skip_serializing_if = "Option::is_none")]
    pub bucket_az_config: Option<String>,
}

/// ACL 权限头部选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct AclHeaderOptions {
    /// 预定义 ACL，如 "private", "public-read"
    #[builder(into)]
    #[cos(header = "x-cos-acl")]
    pub x_cos_acl: Option<String>,

    /// 授予读权限
    #[builder(into)]
    #[cos(header = "x-cos-grant-read")]
    pub x_cos_grant_read: Option<String>,

    /// 授予写权限
    #[builder(into)]
    #[cos(header = "x-cos-grant-write")]
    pub x_cos_grant_write: Option<String>,

    /// 授予读 ACP 权限
    #[builder(into)]
    #[cos(header = "x-cos-grant-read-acp")]
    pub x_cos_grant_read_acp: Option<String>,

    /// 授予写 ACP 权限
    #[builder(into)]
    #[cos(header = "x-cos-grant-write-acp")]
    pub x_cos_grant_write_acp: Option<String>,

    /// 授予完全控制权限
    #[builder(into)]
    #[cos(header = "x-cos-grant-full-control")]
    pub x_cos_grant_full_control: Option<String>,
}

/// 列出对象的请求选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct BucketGetObjectsOptions {
    /// 前缀过滤
    #[cos(query = "prefix")]
    pub prefix: Option<String>,

    /// 分隔符
    #[cos(query = "delimiter")]
    pub delimiter: Option<String>,

    /// 编码类型
    #[cos(query = "encoding-type")]
    pub encoding_type: Option<String>,

    /// 起始标记（分页）
    #[cos(query = "marker")]
    pub marker: Option<String>,

    /// 单次返回最大数量
    #[cos(query = "max-keys")]
    pub max_keys: Option<u32>,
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

/// 列出对象 V2 的请求选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct BucketGetObjectsV2Options {
    /// 前缀过滤
    #[cos(query = "prefix")]
    pub prefix: Option<String>,

    /// 分隔符
    #[cos(query = "delimiter")]
    pub delimiter: Option<String>,

    /// 编码类型
    #[cos(query = "encoding-type")]
    pub encoding_type: Option<String>,

    /// 起始标记（ContinuationToken，用于分页）
    #[cos(query = "start-after")]
    pub start_after: Option<String>,

    /// 分页令牌
    #[cos(query = "continuation-token")]
    pub continuation_token: Option<String>,

    /// 单次返回最大数量
    #[cos(query = "max-keys")]
    pub max_keys: Option<u32>,

    /// 是否返回 Owner 信息
    #[cos(query = "fetch-owner")]
    pub fetch_owner: Option<bool>,
}

/// 列出对象的返回结果
#[derive(Debug, Clone, Default, Deserialize)]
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

/// 列出对象List Objects V2的返回结果
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename = "ListBucketResult")]
pub struct ListBucketV2Result {
    /// 存储桶名称
    #[serde(rename = "Name", default)]
    pub name: String,

    /// 前缀
    #[serde(rename = "Prefix", default)]
    pub prefix: String,

    /// 最大返回数量
    #[serde(rename = "MaxKeys", default)]
    pub max_keys: u32,

    /// 是否截断
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,

    /// 分页令牌
    #[serde(rename = "ContinuationToken", default)]
    pub continuation_token: String,

    /// 下一个分页令牌
    #[serde(rename = "NextContinuationToken", default)]
    pub next_continuation_token: String,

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

    /// 列出的键数量
    #[serde(rename = "KeyCount", default)]
    pub key_count: u32,

    /// StartAfter
    #[serde(rename = "StartAfter", default)]
    pub start_after: String,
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
#[derive(Debug, Clone, Default, Deserialize)]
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

impl<'a> BucketService<'a> {
    /// 创建存储桶
    ///
    /// 对应 COS API: PUT Bucket
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7738>
    ///
    /// # Arguments
    /// * `opt` - 可选的创建选项（ACL 等）
    pub async fn put(&self, opt: Option<BucketPutOptions>) -> CosResult<CosResponse<()>> {
        let url = Url::parse(self.client.bucket_url()?)?;
        let RequestParts {
            headers,
            query,
            body,
        } = RequestParts::from_options(opt.as_ref())?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(headers)
            .query(&query)
            .maybe_body(body)
            .build();
        self.client.execute_empty(request).await
    }

    /// 列出存储桶中的对象
    ///
    /// 对应 COS API: GET Bucket (List Objects)
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7734>
    ///
    /// # Arguments
    /// * `opt` - 可选的查询参数（前缀过滤、分页等）
    ///
    /// # encoding-type
    ///
    /// SDK 不对返回结果做解码。指定 `encoding_type = "url"` 时，
    /// `Contents.Key`、`Prefix`、`Marker`、`NextMarker`、`Delimiter`、`CommonPrefixes.Prefix`
    /// 为 URL 编码后的值，需自行调用 [`decode_uri_component`](crate::decode_uri_component) 解码；
    /// 翻页时 `next_marker` 原样传回作为下一页的 `marker`。
    pub async fn get_object_list(
        &self,
        opt: Option<BucketGetObjectsOptions>,
    ) -> CosResult<CosResponse<ListBucketResult>> {
        let url = Url::parse(self.client.bucket_url()?)?;
        let RequestParts {
            headers,
            query,
            body,
        } = RequestParts::from_options(opt.as_ref())?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(headers)
            .query(&query)
            .maybe_body(body)
            .build();
        self.client.execute(request).await
    }

    /// 列出存储桶中的对象 (V2)
    ///
    /// 对应 COS API: GET Bucket (List Objects Version 2)
    ///
    /// 与 V1 区别：使用 `continuation-token` 分页（而非 marker），支持 `start-after`、`fetch-owner`
    ///
    /// # Arguments
    /// * `opt` - 可选的查询参数
    pub async fn get_object_list_v2(
        &self,
        opt: Option<BucketGetObjectsV2Options>,
    ) -> CosResult<CosResponse<ListBucketV2Result>> {
        let url = Url::parse(self.client.bucket_url()?)?;
        let RequestParts {
            headers,
            mut query,
            body,
        } = RequestParts::from_options(opt.as_ref())?;
        query.insert("list-type".to_string(), "2".to_string());

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(headers)
            .query(&query)
            .maybe_body(body)
            .build();
        self.client.execute(request).await
    }

    /// 检查存储桶是否存在及是否有权限访问
    ///
    /// 对应 COS API: HEAD Bucket
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7735>
    ///
    /// 返回:
    /// - 200: 存在且有权限，`data` 中包含地域与 AZ 类型
    /// - 403: 存在但无权限
    /// - 404: 不存在
    pub async fn head(&self) -> CosResult<CosResponse<BucketHeadResult>> {
        let url = Url::parse(self.client.bucket_url()?)?;

        let request = CosRequest::builder().url(url).method(Method::HEAD).build();
        self.client.execute_headers(request).await
    }

    /// 判断存储桶是否存在
    ///
    /// 封装了 HEAD Bucket，返回 true/false
    pub async fn is_exist(&self) -> CosResult<bool> {
        match self.head().await {
            Ok(_) => Ok(true),
            Err(CosError::Server(ref resp)) if resp.status_code == 404 => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// 删除存储桶
    ///
    /// 对应 COS API: DELETE Bucket
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7732>
    ///
    /// 注意：Bucket 必须为空才能删除
    pub async fn delete(&self) -> CosResult<CosResponse<()>> {
        let url = Url::parse(self.client.bucket_url()?)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::DELETE)
            .build();
        self.client.execute_empty(request).await
    }

    /// 获取对象版本列表
    ///
    /// 对应 COS API: GET Bucket Object Versions
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/35521>
    ///
    /// # Arguments
    /// * `opt` - 可选的查询参数
    ///
    /// # encoding-type
    ///
    /// SDK 不对返回结果做解码。指定 `encoding_type = "url"` 时，
    /// `Version.Key`、`DeleteMarker.Key`、`Prefix`、`KeyMarker`、`NextKeyMarker`、`Delimiter`、
    /// `CommonPrefixes.Prefix` 为 URL 编码后的值，需自行调用
    /// [`decode_uri_component`](crate::decode_uri_component) 解码；
    /// 翻页时 `next_key_marker`、`next_version_id_marker` 原样传回。
    pub async fn get_object_versions(
        &self,
        opt: Option<BucketGetObjectVersionsOptions>,
    ) -> CosResult<CosResponse<BucketGetObjectVersionsResult>> {
        let url = Url::parse(&format!("{}?versions", self.client.bucket_url()?))?;
        let RequestParts {
            headers,
            query,
            body,
        } = RequestParts::from_options(opt.as_ref())?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(headers)
            .query(&query)
            .maybe_body(body)
            .build();
        self.client.execute(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use http::header::CONTENT_TYPE;

    #[test]
    fn test_create_bucket_config_to_body() -> Result<()> {
        let config = CreateBucketConfiguration::builder()
            .bucket_az_config("MAZ")
            .build();
        let xml = quick_xml::se::to_string(&config)?;
        println!("xml: {}", xml);
        assert_eq!(
            xml,
            "<CreateBucketConfiguration><BucketAZConfig>MAZ</BucketAZConfig></CreateBucketConfiguration>"
        );
        Ok(())
    }

    #[test]
    fn test_put_options_to_headers_and_body() -> Result<()> {
        let opt = BucketPutOptions::builder()
            .acl(
                AclHeaderOptions::builder()
                    .x_cos_acl("private")
                    .x_cos_grant_read("id=\"100000000001\"")
                    .build(),
            )
            .bucket_config(
                CreateBucketConfiguration::builder()
                    .bucket_az_config("MAZ")
                    .build(),
            )
            .x_cos_tagging("k1=v1&k2=v2")
            .build();

        let RequestParts {
            headers,
            query,
            body,
        } = RequestParts::from_options(Some(&opt))?;
        assert!(query.is_empty());
        assert_eq!(headers.len(), 4);
        assert_eq!(headers["x-cos-acl"], "private");
        assert_eq!(headers["x-cos-grant-read"], "id=\"100000000001\"");
        assert_eq!(headers["x-cos-tagging"], "k1=v1&k2=v2");
        assert_eq!(headers[CONTENT_TYPE], "application/xml");
        assert_eq!(
            body.as_deref(),
            Some(b"<CreateBucketConfiguration><BucketAZConfig>MAZ</BucketAZConfig></CreateBucketConfiguration>".as_slice())
        );
        Ok(())
    }

    /// 对照官方文档的多 AZ 存储桶响应示例
    #[test]
    fn test_bucket_head_result() -> Result<()> {
        let mut headers = http::HeaderMap::new();
        headers.insert("x-cos-bucket-az-type", "MAZ".parse()?);
        headers.insert("x-cos-bucket-region", "ap-beijing".parse()?);
        let result = BucketHeadResult::from_headers(&headers)?;
        assert_eq!(result.region, Some(Region::Beijing));
        assert_eq!(result.az_type.as_deref(), Some("MAZ"));

        // 单 AZ 存储桶不返回 x-cos-bucket-az-type
        let result = BucketHeadResult::from_headers(&http::HeaderMap::new())?;
        assert_eq!(result, BucketHeadResult::default());
        Ok(())
    }

    /// 未设置任何字段时，不产生请求头与请求体
    #[test]
    fn test_put_options_empty() -> Result<()> {
        let opt = BucketPutOptions::builder().build();
        let RequestParts {
            headers,
            query,
            body,
        } = RequestParts::from_options(Some(&opt))?;
        assert!(headers.is_empty());
        assert!(query.is_empty());
        assert!(body.is_none());
        Ok(())
    }
}
