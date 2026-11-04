mod api;
mod types;
mod validate;

pub use types::*;

use crate::CosClient;

/// Bucket 服务 - 提供存储桶级别的 API
///
/// 通过 `client.bucket()` 获取
pub struct BucketService<'a> {
    pub(crate) client: &'a CosClient,
}
