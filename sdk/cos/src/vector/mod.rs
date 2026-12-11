//! 向量存储（Vector）服务
//!
//! 经典型（CLASSIC）接口使用账号级 Host：`vectors.{region}.coslake.com`，
//! 路径为 `/CreateVectorBucket`、`/CreateIndex`、`/PutVectors` 等，请求体为 camelCase JSON，
//! SDK 会自动计算并设置 `Content-MD5`。
//!
//! 增强型（ENHANCED）接口使用桶级 Host：`{bucket}.vectors.{region}.coslake.com`，
//! 路径为 `/_native/...`，Schema / 写入负载字段多为 snake_case。
//!
//! Schema / 写入负载 / DSL 概念文档见下方链接（无独立 REST 动作）。
//!
//! # 能力清单
//!
//! ## 经典型（账号级）
//!
//! | 方法 | 说明 |
//! |------|------|
//! | [`VectorService::create_vector_bucket`] | 创建向量桶 |
//! | [`VectorService::get_vector_bucket`] | 查询向量桶 |
//! | [`VectorService::list_vector_buckets`] | 列举向量桶 |
//! | [`VectorService::delete_vector_bucket`] | 删除向量桶 |
//! | [`VectorService::put_vector_bucket_policy`] | 设置桶策略 |
//! | [`VectorService::get_vector_bucket_policy`] | 查询桶策略 |
//! | [`VectorService::delete_vector_bucket_policy`] | 删除桶策略 |
//! | [`VectorService::create_index`] | 创建索引 |
//! | [`VectorService::get_index`] | 查询索引 |
//! | [`VectorService::list_indexes`] | 列举索引 |
//! | [`VectorService::delete_index`] | 删除索引 |
//! | [`VectorService::put_vectors`] | 写入向量 |
//! | [`VectorService::get_vectors`] | 按 key 获取向量 |
//! | [`VectorService::list_vectors`] | 列举向量 |
//! | [`VectorService::delete_vectors`] | 删除向量 |
//! | [`VectorService::query_vectors`] | ANN 检索 |
//!
//! ## 增强型（桶级）
//!
//! 通过 [`VectorService::bucket`] 获取 [`VectorBucketService`]：
//!
//! | 方法 | 说明 |
//! |------|------|
//! | [`VectorBucketService::create_namespace`] | 创建命名空间 |
//! | [`VectorBucketService::get_namespace`] | 查询命名空间 |
//! | [`VectorBucketService::list_namespaces`] | 列举命名空间 |
//! | [`VectorBucketService::modify_namespace`] | 修改命名空间字段 |
//! | [`VectorBucketService::delete_namespace`] | 删除命名空间 |
//! | [`VectorBucketService::upsert_documents`] | 整行 Upsert |
//! | [`VectorBucketService::patch_documents`] | 部分更新 |
//! | [`VectorBucketService::delete_documents`] | 按主键删除 |
//! | [`VectorBucketService::query_documents`] | DSL 检索 |
//! | [`VectorBucketService::list_documents`] | 枚举文档 |
//!
//! # 概念文档
//!
//! - Schema 定义：<https://cloud.tencent.com/document/product/436/141440>
//! - 写入负载与取值编码：<https://cloud.tencent.com/document/product/436/141447>
//! - DSL 语法参考：<https://cloud.tencent.com/document/product/436/141448>
//!
//! # 简单用法
//!
//! ```no_run
//! use tencent_cloud_common::Credential;
//! use tencent_cloud_cos::vector::CreateVectorBucketRequest;
//! use tencent_cloud_cos::{BaseUrl, CosClient, Region};
//!
//! # async fn example() -> tencent_cloud_cos::CosResult<()> {
//! let client = CosClient::builder()
//!     .credential(
//!         Credential::builder()
//!             .secret_id("AKIDxxxxxxxx")
//!             .secret_key("xxxxxxxx")
//!             .build(),
//!     )
//!     .base_url(BaseUrl::vector_only(Region::Guangzhou, true)?)
//!     .build()?;
//!
//! let _ = client
//!     .vector()
//!     .create_vector_bucket(
//!         CreateVectorBucketRequest::builder()
//!             .vector_bucket_name("examplebucket-1250000000")
//!             .mode("CLASSIC")
//!             .build(),
//!     )
//!     .await?;
//! # Ok(())
//! # }
//! ```

mod classic;
mod enhanced;
mod validate;

pub use classic::*;
pub use enhanced::*;

use crate::CosClient;

/// 向量存储服务（账号级 Host）
///
/// 通过 [`CosClient::vector`](crate::CosClient::vector) 获取。
pub struct VectorService<'a> {
    pub(crate) client: &'a CosClient,
}

impl<'a> VectorService<'a> {
    /// 获取增强型桶级服务（`{bucket}.vectors.{region}.coslake.com`）
    pub fn bucket(&'a self, bucket: impl Into<String>) -> VectorBucketService<'a> {
        VectorBucketService {
            client: self.client,
            bucket: bucket.into(),
        }
    }
}

/// 增强型向量桶服务（桶级 Host）
pub struct VectorBucketService<'a> {
    pub(crate) client: &'a CosClient,
    pub(crate) bucket: String,
}
