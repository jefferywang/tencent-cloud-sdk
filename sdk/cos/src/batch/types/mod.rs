//! 批量处理（Batch）公共元素与请求/响应类型
//!
//! 官方文档：
//! - 公共元素：<https://cloud.tencent.com/document/product/436/38607>
//! - CreateJob：<https://cloud.tencent.com/document/product/436/38608>
//! - DescribeJob：<https://cloud.tencent.com/document/product/436/38609>
//! - ListJobs：<https://cloud.tencent.com/document/product/436/38611>
//! - UpdateJobPriority：<https://cloud.tencent.com/document/product/436/38612>
//! - UpdateJobStatus：<https://cloud.tencent.com/document/product/436/38613>

mod job;
mod manifest;
mod operation;
mod report;

pub use job::*;
pub use manifest::*;
pub use operation::*;
pub use report::*;
