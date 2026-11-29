//! 文档处理（开通 / 队列 / 同步预览 / 异步转码 / AIGC 元数据）
//!
//! 官方文档索引：
//! - 开通服务：
//!   - COS：<https://cloud.tencent.com/document/product/436/121084>
//!   - CI：<https://cloud.tencent.com/document/product/460/103608>
//! - 文档转码同步：
//!   - COS：<https://cloud.tencent.com/document/product/436/121090>
//!   - CI：<https://cloud.tencent.com/document/product/460/47074>
//! - 文档转 HTML：<https://cloud.tencent.com/document/product/436/121097>
//! - 获取文档元数据：<https://cloud.tencent.com/document/product/460/139810>

mod api;
mod bucket;
mod jobs;
mod queue;
mod sync;

pub use bucket::*;
pub use jobs::*;
pub use queue::*;
pub use sync::*;

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_create_doc_process_job_xml() -> Result<()> {
        use crate::ci::CiMediaOutput;
        let req = CreateDocProcessJobRequest {
            tag: "DocProcess".into(),
            input: DocProcessJobInput {
                object: "1.doc".into(),
            },
            operation: DocProcessOperation {
                doc_process: Some(
                    DocProcessParams::builder()
                        .tgt_type("png")
                        .start_page(1)
                        .end_page(-1)
                        .build(),
                ),
                output: Some(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("examplebucket-1250000000")
                        .object("big/test-${Number}")
                        .build(),
                ),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>DocProcess</Tag>"));
        assert!(xml.contains("<TgtType>png</TgtType>"));
        assert!(xml.contains("<Object>1.doc</Object>"));
        Ok(())
    }

    #[test]
    fn test_create_doc_aigc_job_xml() -> Result<()> {
        use crate::ci::{CiMediaOutput, MediaAigcMetadata};
        let req = CreateDocAigcMetadataJobRequest {
            tag: "DocAIGCMetadata".into(),
            input: DocProcessJobInput {
                object: "contract.pdf".into(),
            },
            operation: DocAigcMetadataOperation {
                doc_aigc_metadata: DocAigcMetadataParams {
                    aigc_metadata: MediaAigcMetadata::builder()
                        .label("1")
                        .content_producer("testProducer")
                        .produce_id("testProduceId")
                        .build(),
                },
                output: CiMediaOutput::builder()
                    .region("ap-chongqing")
                    .bucket("output-bucket-125000000")
                    .object("processed/contract_v2.pdf")
                    .build(),
            },
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>DocAIGCMetadata</Tag>"));
        assert!(xml.contains("<Label>1</Label>"));
        assert!(xml.contains("<AIGCMetadata>"));
        Ok(())
    }

    #[test]
    fn test_describe_doc_aigc_metadata_json() -> Result<()> {
        let json = r#"{
          "AIGC": {
            "Label": "1",
            "ContentProducer": "000123",
            "ProduceID": "testProduceId"
          }
        }"#;
        let r: DescribeDocAigcMetadataResult = serde_json::from_str(json)?;
        assert_eq!(r.aigc.as_ref().map(|a| a.label.as_str()), Some("1"));
        assert_eq!(
            r.aigc.as_ref().and_then(|a| a.content_producer.as_deref()),
            Some("000123")
        );
        Ok(())
    }

    #[test]
    fn test_doc_preview_url_result_json() -> Result<()> {
        let json = r#"{
          "PreviewUrl": "https://prvsh.myqcloud.com/office/p/xxxx",
          "Token": "tok",
          "TokenExpireTime": "1655808670"
        }"#;
        let r: DocPreviewUrlResult = serde_json::from_str(json)?;
        assert!(r.preview_url.as_ref().is_some_and(|u| u.contains("prvsh")));
        assert_eq!(r.token.as_deref(), Some("tok"));
        Ok(())
    }

    #[test]
    fn test_update_doc_queue_xml() -> Result<()> {
        use crate::ci::NotifyConfig;
        let req = UpdateDocQueueRequest::builder()
            .name("doc-queue")
            .state("Active")
            .notify_config(
                NotifyConfig::builder()
                    .state("On")
                    .url("http://callback.demo.com")
                    .r#type("Url")
                    .event("TaskFinish")
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Name>doc-queue</Name>"));
        assert!(xml.contains("<State>Active</State>"));
        Ok(())
    }

    #[test]
    fn test_describe_doc_process_jobs_options() -> Result<()> {
        use crate::RequestParts;
        let opt = DescribeDocProcessJobsOptions::builder()
            .tag("DocProcess")
            .queue_id("p1")
            .size(20)
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.query.get("tag").map(String::as_str),
            Some("DocProcess")
        );
        assert_eq!(parts.query.get("queueId").map(String::as_str), Some("p1"));
        assert_eq!(parts.query.get("size").map(String::as_str), Some("20"));
        Ok(())
    }

    #[test]
    fn test_doc_process_job_callback_xml() -> Result<()> {
        let xml = r#"
        <Response>
          <EventName>TaskFinish</EventName>
          <JobsDetail>
            <Code>Success</Code>
            <JobId>dxxxxxxxx</JobId>
            <Tag>DocProcess</Tag>
            <State>Success</State>
          </JobsDetail>
        </Response>
        "#;
        let cb: DocProcessJobCallback = quick_xml::de::from_str(xml)?;
        assert_eq!(cb.event_name.as_deref(), Some("TaskFinish"));
        assert_eq!(cb.jobs_detail[0].tag.as_deref(), Some("DocProcess"));
        Ok(())
    }

    #[test]
    fn test_describe_doc_info_result_xml() -> Result<()> {
        let xml = r#"
        <Response>
          <DocMetadata>
            <Format>pdf</Format>
            <TotalPageCount>12</TotalPageCount>
            <Size>1048576</Size>
            <Encrypted>false</Encrypted>
            <CreationDate>2026-08-15T03:20:00Z</CreationDate>
            <ModifyDate>2026-08-20T09:41:00Z</ModifyDate>
          </DocMetadata>
        </Response>
        "#;
        let r: DescribeDocInfoResult = quick_xml::de::from_str(xml)?;
        let meta = r.doc_metadata.expect("DocMetadata");
        assert_eq!(meta.format.as_deref(), Some("pdf"));
        assert_eq!(meta.total_page_count.as_deref(), Some("12"));
        assert_eq!(meta.size.as_deref(), Some("1048576"));
        assert_eq!(meta.encrypted.as_deref(), Some("false"));
        Ok(())
    }
}
