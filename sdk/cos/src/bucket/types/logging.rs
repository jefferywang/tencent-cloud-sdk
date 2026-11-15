use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 无 [`logging_enabled`](Self::logging_enabled) 子节点表示关闭日志。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "BucketLoggingStatus")]
pub struct BucketLoggingStatus {
    /// 日志投递配置；`None` 表示关闭
    #[serde(
        rename = "LoggingEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub logging_enabled: Option<LoggingEnabled>,
}

/// 日志投递目标
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LoggingEnabled {
    /// 目标存储桶名（同账号同地域）
    #[builder(into)]
    #[serde(rename = "TargetBucket")]
    pub target_bucket: String,

    /// 日志前缀路径
    #[builder(into)]
    #[serde(rename = "TargetPrefix")]
    pub target_prefix: String,
}
