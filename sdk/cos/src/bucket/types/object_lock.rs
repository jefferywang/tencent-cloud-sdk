//! Bucket Object Lock 配置类型
//!
//! - PUT：<https://cloud.tencent.com/document/product/436/55290>
//! - GET：<https://cloud.tencent.com/document/product/436/55291>

use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 存储桶对象锁定配置
///
/// 开启后不可关闭；可选的默认保留周期可通过再次 PUT 修改或去掉 `rule` 关闭。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ObjectLockConfiguration")]
pub struct ObjectLockConfiguration {
    /// 是否开启对象锁定，仅支持 `Enabled`
    #[builder(into)]
    #[serde(rename = "ObjectLockEnabled")]
    pub object_lock_enabled: String,

    /// 默认保留规则；未配置默认周期时为 `None`
    #[serde(rename = "Rule", default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<ObjectLockRule>,
}

/// 对象锁定规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ObjectLockRule {
    /// 默认保留周期与模式
    #[serde(rename = "DefaultRetention")]
    pub default_retention: ObjectLockDefaultRetention,
}

/// 默认保留周期
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ObjectLockDefaultRetention {
    /// 默认保留天数，范围 1–36500
    #[serde(rename = "Days")]
    pub days: u32,

    /// 默认模式，仅支持 `COMPLIANCE`；不传时服务端默认为 `COMPLIANCE`
    #[builder(into)]
    #[serde(rename = "Mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}
