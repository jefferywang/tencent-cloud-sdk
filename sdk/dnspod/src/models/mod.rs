//! DNSPod 数据模型，按官方 API 概览分组。
//!
//! 概览：<https://cloud.tencent.com/document/product/1427/56194>

mod account;
mod alias;
mod analytics;
mod batch;
mod common;
mod domain;
mod group;
mod line;
mod package;
mod record;
mod snapshot;

pub use account::*;
pub use alias::*;
pub use analytics::*;
pub use batch::*;
pub use common::*;
pub use domain::*;
pub use group::*;
pub use line::*;
pub use package::*;
pub use record::*;
pub use snapshot::*;
