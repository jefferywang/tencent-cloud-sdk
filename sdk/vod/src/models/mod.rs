//! VOD 数据模型，按官方 API 概览分组。
//!
//! 概览：<https://cloud.tencent.com/document/product/266/31753>
//! 数据结构：<https://cloud.tencent.com/document/product/266/31773>

mod ai;
mod aigc;
mod class;
mod cls;
mod common;
mod deprecated;
mod distribution;
mod domain;
mod event;
mod media;
mod other;
mod procedure;
mod process;
mod review;
mod round_play;
mod sample;
mod statistics;
mod storage;
mod task;
mod template;
mod upload;

pub use ai::*;
pub use aigc::*;
pub use class::*;
pub use cls::*;
pub use common::*;
pub use deprecated::*;
pub use distribution::*;
pub use domain::*;
pub use event::*;
pub use media::*;
pub use other::*;
pub use procedure::*;
pub use process::*;
pub use review::*;
pub use round_play::*;
pub use sample::*;
pub use statistics::*;
pub use storage::*;
pub use task::*;
pub use template::*;
pub use upload::*;
