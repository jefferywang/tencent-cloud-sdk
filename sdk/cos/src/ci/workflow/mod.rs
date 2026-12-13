//! 媒体工作流 API 类型
//!
//! 官方文档：
//! - 创建：
//!   - COS：<https://cloud.tencent.com/document/product/436/113261>
//!   - CI：<https://cloud.tencent.com/document/product/460/76856>
//! - 查询：
//!   - COS：<https://cloud.tencent.com/document/product/436/113262>
//!   - CI：<https://cloud.tencent.com/document/product/460/76857>
//! - 删除：
//!   - COS：<https://cloud.tencent.com/document/product/436/113263>
//!   - CI：<https://cloud.tencent.com/document/product/460/76860>
//! - 更新 / 启停：
//!   - COS：<https://cloud.tencent.com/document/product/436/113264>
//!   - CI：<https://cloud.tencent.com/document/product/460/76861>
//! - 测试触发：
//!   - COS：<https://cloud.tencent.com/document/product/436/113265>
//!   - CI：<https://cloud.tencent.com/document/product/460/76864>
//! - 回调内容：
//!   - COS：<https://cloud.tencent.com/document/product/436/113266>
//!   - CI：<https://cloud.tencent.com/document/product/460/80039>
//! - 实例详情：
//!   - COS：<https://cloud.tencent.com/document/product/436/113268>
//!   - CI：<https://cloud.tencent.com/document/product/460/80044>
//! - 实例列表：
//!   - COS：<https://cloud.tencent.com/document/product/436/113269>
//!   - CI：<https://cloud.tencent.com/document/product/460/80050>
//!
//! # 回调结构
//!
//! | 类型 | 说明 |
//! |------|------|
//! | [`MediaWorkflowCallback`] | 工作流执行完成回调（XML），含 [`WorkflowExecution`] |
//!
//! ```ignore
//! let cb: MediaWorkflowCallback = quick_xml::de::from_str(body)?;
//! ```

mod api;
mod types;

pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ci::{CiMediaOutput, XmlNameMap};
    use anyhow::Result;

    fn sample_topology() -> MediaWorkflowTopology {
        let mut dependencies = XmlNameMap::new();
        dependencies.insert("Start", "Transcode_1".into());
        dependencies.insert("Transcode_1", "End".into());

        let mut nodes = XmlNameMap::new();
        nodes.insert(
            "Start",
            MediaWorkflowNode::builder()
                .r#type("Start")
                .input(
                    MediaWorkflowNodeInput::builder()
                        .object_prefix("input/")
                        .build(),
                )
                .build(),
        );
        nodes.insert(
            "Transcode_1",
            MediaWorkflowNode::builder()
                .r#type("Transcode")
                .operation(
                    MediaWorkflowNodeOperation::builder()
                        .template_id("t1460606b9752148c4ab182f55163ba7cd")
                        .output(
                            CiMediaOutput::builder()
                                .region("ap-chongqing")
                                .bucket("test-1234567890")
                                .object("out/${RunId}/trans.{Ext}")
                                .build(),
                        )
                        .build(),
                )
                .build(),
        );

        MediaWorkflowTopology {
            dependencies,
            nodes,
        }
    }

    #[test]
    fn test_create_workflow_request_xml() -> Result<()> {
        let req = CreateMediaWorkflowRequest::builder()
            .media_workflow(
                MediaWorkflow::builder()
                    .name("workflow-1")
                    .state("Active")
                    .topology(sample_topology())
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Name>workflow-1</Name>"));
        assert!(xml.contains("<Start>Transcode_1</Start>"));
        assert!(xml.contains("<Type>Transcode</Type>"));
        assert!(xml.contains("<TemplateId>t1460606b9752148c4ab182f55163ba7cd</TemplateId>"));
        Ok(())
    }

    #[test]
    fn test_describe_workflows_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response>",
            "<RequestId>req-1</RequestId>",
            "<TotalCount>1</TotalCount>",
            "<PageNumber>1</PageNumber>",
            "<PageSize>10</PageSize>",
            "<MediaWorkflowList>",
            "<Name>workflow-1</Name>",
            "<WorkflowId>w123</WorkflowId>",
            "<State>Active</State>",
            "<Topology>",
            "<Dependencies><Start>End</Start></Dependencies>",
            "<Nodes><Start><Type>Start</Type>",
            "<Input><ObjectPrefix>input/</ObjectPrefix></Input>",
            "</Start></Nodes>",
            "</Topology>",
            "</MediaWorkflowList>",
            "<NonExistIDs>A,B</NonExistIDs>",
            "</Response>",
        );
        let resp: DescribeMediaWorkflowsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.total_count, Some(1));
        assert_eq!(resp.media_workflow_list.len(), 1);
        assert_eq!(
            resp.media_workflow_list[0].workflow_id.as_deref(),
            Some("w123")
        );
        assert_eq!(resp.non_exist_ids.as_deref(), Some("A,B"));
        assert_eq!(
            resp.media_workflow_list[0]
                .topology
                .dependencies
                .get("Start")
                .map(String::as_str),
            Some("End")
        );
        Ok(())
    }

    #[test]
    fn test_describe_workflows_allows_missing_name() -> Result<()> {
        // 列表接口偶发省略 Name / Topology，反序列化不应失败
        let xml = concat!(
            "<Response><RequestId>r</RequestId><TotalCount>1</TotalCount>",
            "<PageNumber>1</PageNumber><PageSize>10</PageSize>",
            "<MediaWorkflowList>",
            "<WorkflowId>w1</WorkflowId><State>Active</State>",
            "</MediaWorkflowList></Response>",
        );
        let resp: DescribeMediaWorkflowsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.total_count, Some(1));
        assert_eq!(resp.media_workflow_list.len(), 1);
        assert_eq!(resp.media_workflow_list[0].name, "");
        assert_eq!(
            resp.media_workflow_list[0].workflow_id.as_deref(),
            Some("w1")
        );
        Ok(())
    }

    #[test]
    fn test_trigger_and_execution_xml() -> Result<()> {
        let trigger: TriggerMediaWorkflowResult = quick_xml::de::from_str(
            "<Response><RequestId>r</RequestId><InstanceId>i123</InstanceId></Response>",
        )?;
        assert_eq!(trigger.instance_id, "i123");

        let list: DescribeMediaWorkflowExecutionsResult = quick_xml::de::from_str(concat!(
            "<Response><RequestId>r</RequestId><NextToken>n1</NextToken>",
            "<WorkflowExecutionList>",
            "<RunId>i1</RunId><WorkflowId>w1</WorkflowId><State>Success</State>",
            "<Object>a.mp4</Object>",
            "</WorkflowExecutionList></Response>",
        ))?;
        assert_eq!(list.next_token.as_deref(), Some("n1"));
        assert_eq!(
            list.workflow_execution_list[0].run_id.as_deref(),
            Some("i1")
        );
        Ok(())
    }

    #[test]
    fn test_workflow_callback_xml() -> Result<()> {
        let xml = concat!(
            "<Response><EventName>WorkflowFinish</EventName>",
            "<WorkflowExecution><RunId>i1</RunId><State>Success</State>",
            "<Tasks><Type>Transcode</Type><State>Success</State>",
            "<JobId>j1</JobId><Name>Transcode_1</Name>",
            "<ResultInfo><ObjectCount>1</ObjectCount>",
            "<ObjectInfo><ObjectName>out.mp4</ObjectName></ObjectInfo>",
            "</ResultInfo></Tasks>",
            "</WorkflowExecution></Response>",
        );
        let cb: MediaWorkflowCallback = quick_xml::de::from_str(xml)?;
        assert_eq!(cb.event_name, "WorkflowFinish");
        assert_eq!(cb.workflow_execution.tasks.len(), 1);
        assert_eq!(
            cb.workflow_execution.tasks[0]
                .result_info
                .as_ref()
                .and_then(|r| r.object_info.first())
                .and_then(|o| o.object_name.as_deref()),
            Some("out.mp4")
        );
        Ok(())
    }
}
