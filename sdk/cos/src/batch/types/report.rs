use bon::Builder;

// ---------------------------------------------------------------------------
// Report / ProgressSummary
// ---------------------------------------------------------------------------

/// 任务完成报告配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Report {
    /// 报告投递存储桶 ARN
    #[builder(into)]
    #[serde(rename = "Bucket")]
    pub bucket: String,

    /// 是否输出报告
    #[serde(rename = "Enabled")]
    pub enabled: bool,

    /// 报告格式，合法值：`Report_CSV_V1`
    #[builder(into)]
    #[serde(rename = "Format")]
    pub format: String,

    /// 报告前缀（0–256 字节）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 报告范围：`AllTasks` / `FailedTasksOnly`
    #[builder(into)]
    #[serde(rename = "ReportScope")]
    pub report_scope: String,
}

/// 任务执行进度摘要
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProgressSummary {
    /// 失败任务数
    #[serde(rename = "NumberOfTasksFailed", default)]
    pub number_of_tasks_failed: i64,
    /// 成功任务数

    #[serde(rename = "NumberOfTasksSucceeded", default)]
    pub number_of_tasks_succeeded: i64,
    /// 任务总数

    #[serde(rename = "TotalNumberOfTasks", default)]
    pub total_number_of_tasks: i64,

    /// 自动生成清单状态：`Finished` / `Failed` / `Working`
    #[serde(
        rename = "AutoManifestStatus",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_manifest_status: Option<String>,
}
