//! 存量触发（Inventory Trigger）任务 API 类型
//!
//! 官方文档：
//! - 独立节点：
//!   - COS：<https://cloud.tencent.com/document/product/436/113271>
//!   - CI：<https://cloud.tencent.com/document/product/460/80155>
//! - 工作流：
//!   - COS：<https://cloud.tencent.com/document/product/436/113272>
//!   - CI：<https://cloud.tencent.com/document/product/460/76887>
//! - 取消：
//!   - COS：<https://cloud.tencent.com/document/product/436/113273>
//!   - CI：<https://cloud.tencent.com/document/product/460/76892>
//! - 查询：
//!   - COS：<https://cloud.tencent.com/document/product/436/113274>
//!   - CI：<https://cloud.tencent.com/document/product/460/76893>
//! - 列表：
//!   - COS：<https://cloud.tencent.com/document/product/436/113275>
//!   - CI：<https://cloud.tencent.com/document/product/460/76894>

mod api;
mod types;

pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ci::{CiMediaOutput, TimeInterval};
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
