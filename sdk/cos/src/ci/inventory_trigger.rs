//! 存量触发（Inventory Trigger）任务 API 类型
//!
//! 官方文档：
//! - 独立节点：<https://cloud.tencent.com/document/product/436/113271>
//! - 工作流：<https://cloud.tencent.com/document/product/436/113272>
//! - 取消：<https://cloud.tencent.com/document/product/436/113273>
//! - 查询：<https://cloud.tencent.com/document/product/436/113274>
//! - 列表：<https://cloud.tencent.com/document/product/436/113275>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;
use crate::{
    FromHttpResponse,
    CosRequest,
    CosResponse,
    CosResult,
    RequestParts,
    Validate,
    ensure_non_empty_str,
};
use super::shared::{CallBackMqConfig, CiMediaOutput, TimeInterval};
use http::Method;
use super::CiService;

/// 创建存量触发任务请求（`Type=Job` 或 `Type=Workflow`）
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateInventoryTriggerJobRequest {
    /// 任务名称
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,

    /// `Job` 或 `Workflow`
    #[builder(into)]
    #[serde(rename = "Type")]
    pub r#type: String,

    /// 输入
    #[serde(rename = "Input")]
    pub input: InventoryTriggerInput,

    /// 操作规则
    #[serde(rename = "Operation")]
    pub operation: InventoryTriggerOperation,
}

/// 存量触发输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct InventoryTriggerInput {
    /// COS 清单 manifest.json
    #[builder(into)]
    #[serde(rename = "Manifest", default, skip_serializing_if = "Option::is_none")]
    pub manifest: Option<String>,

    /// URL 列表文件
    #[builder(into)]
    #[serde(rename = "UrlFile", default, skip_serializing_if = "Option::is_none")]
    pub url_file: Option<String>,

    /// Object 前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 单个对象路径
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
}

/// 存量触发操作
///
/// - `Type=Job`：需填 [`tag`](Self::tag) / [`job_param`](Self::job_param) 等
/// - `Type=Workflow`：需填 [`workflow_ids`](Self::workflow_ids)
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct InventoryTriggerOperation {
    /// 时间过滤
    #[serde(
        rename = "TimeInterval",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 时间间隔（秒）
    pub time_interval: Option<TimeInterval>,

    /// 媒体任务 Tag（Job）
    #[builder(into)]
    #[serde(rename = "Tag", default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,

    /// 输出（多数 Job Tag 必填）
    #[serde(rename = "Output", default, skip_serializing_if = "Option::is_none")]
    pub output: Option<CiMediaOutput>,

    /// 任务参数（Job）
    #[serde(rename = "JobParam", default, skip_serializing_if = "Option::is_none")]
    pub job_param: Option<InventoryTriggerJobParam>,
    /// 队列 ID

    #[builder(into)]
    #[serde(rename = "QueueId", default, skip_serializing_if = "Option::is_none")]
    pub queue_id: Option<String>,
    /// 队列类型

    #[builder(into)]
    #[serde(rename = "QueueType", default, skip_serializing_if = "Option::is_none")]
    pub queue_type: Option<String>,
    /// 用户数据

    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,
    /// 任务级别

    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    pub job_level: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "CallBackFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调格式
    pub call_back_format: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "CallBackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调类型
    pub call_back_type: Option<String>,
    /// 回调地址

    #[builder(into)]
    #[serde(rename = "CallBack", default, skip_serializing_if = "Option::is_none")]
    pub call_back: Option<String>,

    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调消息队列配置
    pub call_back_mq_config: Option<CallBackMqConfig>,

    /// 工作流 ID（Workflow）
    #[builder(into)]
    #[serde(
        rename = "WorkflowIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 工作流 ID 列表
    pub workflow_ids: Option<String>,
}

/// 存量触发 Job 参数（优先 TemplateId）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct InventoryTriggerJobParam {
    #[builder(into)]
    #[serde(
        rename = "TemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 模板 ID
    pub template_id: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "TranscodeTemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 转码模板 ID
    pub transcode_template_id: Option<String>,
}

/// 创建存量触发任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateInventoryTriggerJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: InventoryTriggerJobDetail,
}

/// 存量触发任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct InventoryTriggerJobDetail {
    /// 错误码；仅失败时返回
    #[serde(rename = "Code", default)]
    pub code: Option<String>,

    /// 错误描述；仅失败时返回
    #[serde(rename = "Message", default)]
    pub message: Option<String>,

    /// 类型
    #[serde(rename = "Type", default)]
    pub r#type: Option<String>,

    /// 识别出的实体名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// 任务状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 开始时间

    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间

    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,

    /// 待处理输入
    #[serde(rename = "Input", default)]
    pub input: Option<InventoryTriggerInput>,
    /// 操作

    #[serde(rename = "Operation", default)]
    pub operation: Option<InventoryTriggerOperation>,
}

/// 查询存量触发任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeInventoryTriggerJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: InventoryTriggerJobDetail,
    /// 不存在的任务 ID

    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 批量拉取存量触发任务选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeInventoryTriggerJobsOptions {
    /// 分页标记
    #[builder(into)]
    #[cos(query = "nextToken")]
    pub next_token: Option<String>,
    /// 大小

    #[cos(query = "size")]
    pub size: Option<i32>,

    /// `Workflow` / `Job`
    #[builder(into)]
    #[cos(query = "type")]
    pub r#type: Option<String>,
    /// 按时间排序：`Desc` / `Asc`

    #[builder(into)]
    #[cos(query = "orderByTime")]
    pub order_by_time: Option<String>,
    /// 状态过滤

    #[builder(into)]
    #[cos(query = "states")]
    pub states: Option<String>,
    /// 创建时间起点

    #[builder(into)]
    #[cos(query = "startCreationTime")]
    pub start_creation_time: Option<String>,
    /// 创建时间终点

    #[builder(into)]
    #[cos(query = "endCreationTime")]
    pub end_creation_time: Option<String>,
    /// 工作流 ID

    #[builder(into)]
    #[cos(query = "workflowId")]
    pub workflow_id: Option<String>,

    /// 任务 ID
    #[builder(into)]
    #[cos(query = "jobId")]
    pub job_id: Option<String>,

    /// 识别出的实体名称
    #[builder(into)]
    #[cos(query = "name")]
    pub name: Option<String>,
}

/// 批量拉取存量触发任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeInventoryTriggerJobsResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<InventoryTriggerJobDetail>,
    /// 分页标记

    #[serde(rename = "NextToken", default)]
    pub next_token: Option<String>,
}

impl<'a> CiService<'a> {

    // -----------------------------------------------------------------------
    // 存量触发任务
    // -----------------------------------------------------------------------

    /// 创建存量触发任务（独立节点 `Type=Job` 或工作流 `Type=Workflow`）
    ///
    /// 官方文档：
    /// - <https://cloud.tencent.com/document/product/436/113271>
    /// - <https://cloud.tencent.com/document/product/436/113272>
    pub async fn create_inventory_trigger_job(
        &self,
        req: CreateInventoryTriggerJobRequest,
    ) -> CosResult<CosResponse<CreateInventoryTriggerJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("inventorytriggerjob")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }


    /// 取消存量触发任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113273>
    pub async fn cancel_inventory_trigger_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("inventorytriggerjob/{job_id}"))?;
        let mut parts = RequestParts::default();
        parts.insert_query("cancel", "");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }


    /// 查询存量触发任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113274>
    pub async fn describe_inventory_trigger_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeInventoryTriggerJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("inventorytriggerjob/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }


    /// 批量拉取存量触发任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113275>
    pub async fn describe_inventory_trigger_jobs(
        &self,
        opt: Option<DescribeInventoryTriggerJobsOptions>,
    ) -> CosResult<CosResponse<DescribeInventoryTriggerJobsResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let url = self.client.make_ci_url("inventorytriggerjob")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_create_inventory_trigger_job_xml() -> Result<()> {
        let req = CreateInventoryTriggerJobRequest::builder()
            .name("demo")
            .r#type("Job")
            .input(InventoryTriggerInput::builder().prefix("input/").build())
            .operation(
                InventoryTriggerOperation::builder()
                    .tag("Transcode")
                    .time_interval(
                        TimeInterval::builder()
                            .start("2022-02-01T12:00:00+0800")
                            .end("2022-05-01T12:00:00+0800")
                            .build(),
                    )
                    .job_param(
                        InventoryTriggerJobParam::builder()
                            .template_id("t1460606b9752148c4ab182f55163ba7cd")
                            .build(),
                    )
                    .output(
                        CiMediaOutput::builder()
                            .region("ap-chongqing")
                            .bucket("test-1234567890")
                            .object("output/${InventoryTriggerJobId}/out.mp4")
                            .build(),
                    )
                    .job_level("0")
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Type>Job</Type>"));
        assert!(xml.contains("<Prefix>input/</Prefix>"));
        assert!(xml.contains("<Tag>Transcode</Tag>"));
        assert!(xml.contains("<TemplateId>t1460606b9752148c4ab182f55163ba7cd</TemplateId>"));
        Ok(())
    }

    #[test]
    fn test_create_inventory_trigger_workflow_xml() -> Result<()> {
        let req = CreateInventoryTriggerJobRequest::builder()
            .name("demo")
            .r#type("Workflow")
            .input(InventoryTriggerInput::builder().prefix("input/").build())
            .operation(
                InventoryTriggerOperation::builder()
                    .workflow_ids("w7476ff3564ee45b7b490d64bccaba6cc")
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Type>Workflow</Type>"));
        assert!(xml.contains("<WorkflowIds>w7476ff3564ee45b7b490d64bccaba6cc</WorkflowIds>"));
        Ok(())
    }

    #[test]
    fn test_describe_inventory_trigger_jobs_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>r</RequestId><NextToken>25</NextToken>",
            "<JobsDetail>",
            "<Code>Success</Code><Type>Workflow</Type><JobId>b1</JobId>",
            "<State>Running</State>",
            "<Operation><WorkflowIds>w1</WorkflowIds></Operation>",
            "</JobsDetail></Response>",
        );
        let resp: DescribeInventoryTriggerJobsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.next_token.as_deref(), Some("25"));
        assert_eq!(resp.jobs_detail[0].job_id.as_deref(), Some("b1"));
        Ok(())
    }
}
