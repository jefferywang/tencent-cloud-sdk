use bon::Builder;
use serde::Serialize;

use crate::{
    AclHeaderOptions, CosOptions, FromHttpResponse, FromResponseHeaders, Region,
    object::AccessControlPolicy,
};

/// HEAD Bucket 的返回结果（来自响应头）
#[derive(Debug, Clone, Default, PartialEq, FromResponseHeaders, FromHttpResponse)]
#[cos(from_http = "headers")]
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

/// 创建存储桶时的配置体
#[derive(Debug, Clone, Builder, Serialize)]
pub struct CreateBucketConfiguration {
    /// 多 AZ 配置
    #[builder(into)]
    #[serde(rename = "BucketAZConfig", skip_serializing_if = "Option::is_none")]
    pub bucket_az_config: Option<String>,
}

/// PUT Bucket ACL 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7737>
///
/// 通过请求头或 XML 请求体设置 ACL，**二者只能选其一**。
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct BucketPutAclOptions {
    /// 通过 `x-cos-acl` / `x-cos-grant-*` 请求头设置 ACL
    #[cos(flatten)]
    pub acl: Option<AclHeaderOptions>,

    /// 通过 XML 请求体设置完整 ACL 策略
    #[cos(body = "xml")]
    pub access_control_policy: Option<AccessControlPolicy>,
}
