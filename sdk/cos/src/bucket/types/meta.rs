//! Bucket GetMeta（聚合配置）结果类型

use crate::{
    bucket::{
        BucketLoggingStatus, CorsConfiguration, LifecycleConfiguration,
        ListBucketIntelligentTieringConfigurations, ObjectLockConfiguration,
        ReplicationConfiguration, ServerSideEncryptionConfiguration, VersioningConfiguration,
        WebsiteConfiguration,
    },
    object::{AccessControlPolicy, Tagging},
};

/// [`BucketService::get_meta`](crate::bucket::BucketService::get_meta) 的聚合结果
///
/// 非独立 REST；由 HEAD + 多项 GET 配置组合而成。某项配置不存在（404）时对应字段为
/// `None`，其它错误会中断并返回。
#[derive(Debug, Clone, Default)]
pub struct BucketGetMetadataResult {
    /// 规范 Bucket URL（`https://{bucket}.cos.{region}.myqcloud.com`）
    pub bucket_url: String,

    /// 桶名（含 APPID）
    pub bucket_name: String,

    /// 地域标识，如 `ap-guangzhou`
    pub location: String,

    /// 是否多 AZ（HEAD `x-cos-bucket-az-type == MAZ`）
    pub maz: bool,

    /// 是否 OFS 架构（HEAD `x-cos-bucket-arch == OFS`）
    pub ofs: bool,

    /// 默认加密；未配置则为 `None`
    pub encryption: Option<ServerSideEncryptionConfiguration>,

    /// ACL；获取失败（404）则为 `None`
    pub acl: Option<AccessControlPolicy>,

    /// 静态网站；未配置则为 `None`
    pub website: Option<WebsiteConfiguration>,

    /// 日志；未配置则为 `None`
    pub logging: Option<BucketLoggingStatus>,

    /// CORS；未配置则为 `None`
    pub cors: Option<CorsConfiguration>,

    /// 版本控制；未启用过时可能为带空 status 的配置或 `None`（视服务端）
    pub versioning: Option<VersioningConfiguration>,

    /// 生命周期；未配置则为 `None`
    pub lifecycle: Option<LifecycleConfiguration>,

    /// 智能分层规则列表；无规则/404 则为 `None`
    pub intelligent_tiering: Option<ListBucketIntelligentTieringConfigurations>,

    /// 标签；未配置则为 `None`
    pub tagging: Option<Tagging>,

    /// 对象锁定；未开启则为 `None`
    pub object_lock: Option<ObjectLockConfiguration>,

    /// 跨地域复制；未配置则为 `None`
    pub replication: Option<ReplicationConfiguration>,
}
