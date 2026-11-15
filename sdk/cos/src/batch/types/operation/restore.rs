use bon::Builder;

/// 批量恢复归档参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct CosInitiateRestoreObject {
    /// 副本过期天数（1–365）
    #[serde(rename = "ExpirationInDays")]
    pub expiration_in_days: i32,

    /// 恢复模式：`Bulk` / `Standard`
    #[builder(into)]
    #[serde(rename = "JobTier")]
    pub job_tier: String,
}
