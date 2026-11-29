//! 高层传输封装：自动分片上传 / 并行下载 / 分片拷贝 / URL 上传
//!
//! - [`ObjectService::upload`](crate::object::ObjectService::upload)
//! - [`ObjectService::download`](crate::object::ObjectService::download)
//! - [`ObjectService::multi_copy`](crate::object::ObjectService::multi_copy)
//! - [`ObjectService::put_from_url`](crate::object::ObjectService::put_from_url)

mod download;
mod multi_copy;
mod put_from_url;
mod types;
mod upload;

pub use types::{
    DownloadObjectOptions, DownloadOptions, DownloadResult, MultiCopyOptions, MultiCopyOutcome,
    PutFromUrlOptions, UploadOptions, UploadOutcome,
};
