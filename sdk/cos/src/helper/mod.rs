//! COS 内部辅助工具模块（`pub(crate)`）。
//!
//! 模块内函数均已实现，但部分调用侧尚未接入，故在模块级统一豁免 `dead_code`；
//! 待相关 API 接入后移除此豁免。
#![allow(dead_code)]

mod crc64;
mod hash;
mod header;
mod url;

// crc64 的项调用侧尚未接入，glob re-export 暂无使用方；接入后可移除本 allow。
#[allow(unused_imports)]
pub use crc64::*;
#[allow(unused_imports)]
pub use hash::*;
#[allow(unused_imports)]
pub use header::*;
#[allow(unused_imports)]
pub use url::*;
