use bon::Builder;

/// POST Object restore 请求体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/12633>
///
/// 对归档存储 / 深度归档存储对象发起恢复（解冻），或恢复智能分层归档层 / 深度归档层对象。
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "RestoreRequest")]
pub struct RestoreObjectRequest {
    /// 临时副本有效天数，取值 1–365。
    ///
    /// 归档存储 / 深度归档存储对象必填；智能分层归档层或深度归档层对象不需要指定。
    #[serde(rename = "Days", skip_serializing_if = "Option::is_none")]
    pub days: Option<u32>,

    /// 恢复工作参数（取回模式等）
    #[serde(rename = "CASJobParameters", skip_serializing_if = "Option::is_none")]
    pub cas_job_parameters: Option<CasJobParameters>,
}

/// 恢复工作参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/12633>
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
pub struct CasJobParameters {
    /// 恢复模式。不指定时默认 `Standard`。
    ///
    /// 归档存储 / 智能分层归档层：
    /// * `Expedited`：快速取回（约 1–5 分钟）
    /// * `Standard`：标准取回（约 3–5 小时）
    /// * `Bulk`：批量取回（约 5–12 小时）
    ///
    /// 深度归档存储 / 智能分层深度归档层：
    /// * `Standard`：标准取回（约 12–24 小时）
    /// * `Bulk`：批量取回（约 24–48 小时）
    #[builder(into)]
    #[serde(rename = "Tier", skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
}
