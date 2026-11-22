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
    /// 存储桶所在地域，如 `ap-beijing`（经典 COS）
    #[cos(header = "x-cos-bucket-region")]
    pub region: Option<Region>,

    /// 存储桶 AZ 类型，仅多 AZ 存储桶返回，值固定为 `MAZ`（经典 COS）
    #[cos(header = "x-cos-bucket-az-type")]
    pub az_type: Option<String>,

    /// 存储桶架构类型，OFS 桶返回 `OFS`
    #[cos(header = "x-cos-bucket-arch")]
    pub arch: Option<String>,

    /// Rapid：桶状态（`Creating` / `Available` / `Deleting`）
    #[cos(header = "x-cos-bucket-status")]
    pub bucket_status: Option<String>,

    /// Rapid：关联的 CFS Turbo 文件系统 ID
    #[cos(header = "x-cos-fusionfs-id")]
    pub fusionfs_id: Option<String>,

    /// Rapid：持有者主账号 UIN
    #[cos(header = "x-cos-owner-uin")]
    pub owner_uin: Option<String>,

    /// Rapid：绑定的 VPC ID
    #[cos(header = "x-cos-vpc-id")]
    pub vpc_id: Option<String>,

    /// Rapid：绑定的子网 ID
    #[cos(header = "x-cos-subnet-id")]
    pub subnet_id: Option<String>,

    /// Rapid：可用区，如 `ap-guangzhou-3`
    #[cos(header = "x-cos-zone")]
    pub zone: Option<String>,

    /// Rapid：创建时间（ISO 8601）
    #[cos(header = "x-cos-creation-date")]
    pub creation_date: Option<String>,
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

/// 创建 Rapid Bucket 的选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/139740>
///
/// 创建请求连接 Rapid Service 域名，但 `Host` 头须为目标桶域名；SDK 的
/// [`BucketService::put_rapid`](crate::bucket::BucketService::put_rapid) 会自动处理。
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct BucketPutRapidOptions {
    /// 绑定的 VPC ID（`x-cos-vpc-id`）
    #[builder(into)]
    #[cos(header = "x-cos-vpc-id")]
    pub vpc_id: String,

    /// 绑定的子网 ID（`x-cos-subnet-id`）
    #[builder(into)]
    #[cos(header = "x-cos-subnet-id")]
    pub subnet_id: String,

    /// 可用区，如 `ap-guangzhou-3`（`x-cos-zone`）
    #[builder(into)]
    #[cos(header = "x-cos-zone")]
    pub zone: String,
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
