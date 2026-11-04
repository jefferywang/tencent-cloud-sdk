mod api;
mod multipart;
mod return_body;
mod select;
mod types;
mod validate;

pub use multipart::*;
pub use return_body::*;
pub use select::*;
pub use types::*;

use crate::CosClient;

/// Object 服务 - 提供对象级别的 API
///
/// 通过 `client.object()` 获取
pub struct ObjectService<'a> {
    pub(crate) client: &'a CosClient,
}
