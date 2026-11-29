//! 文件处理（开通 / 队列 / 哈希 / 解压 / 打包 / 压缩包预览）
//!
//! 官方文档索引：
//! - 开通服务：
//!   - COS：<https://cloud.tencent.com/document/product/436/121021>
//!   - CI：<https://cloud.tencent.com/document/product/460/86377>
//! - 哈希计算：
//!   - COS：<https://cloud.tencent.com/document/product/436/121027>
//!   - CI：<https://cloud.tencent.com/document/product/460/83084>
//! - 文件解压：
//!   - COS：<https://cloud.tencent.com/document/product/436/116003>
//!   - CI：<https://cloud.tencent.com/document/product/460/83087>
//! - 多文件打包：
//!   - COS：<https://cloud.tencent.com/document/product/436/121031>
//!   - CI：<https://cloud.tencent.com/document/product/460/83091>
//! - 压缩包预览：
//!   - COS：<https://cloud.tencent.com/document/product/436/121033>
//!   - CI：<https://cloud.tencent.com/document/product/460/93030>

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
    fn test_file_hash_job_xml() -> Result<()> {
        let req = CreateFileHashCodeJobRequest {
            tag: "FileHashCode".into(),
            input: FileProcessJobInput {
                object: "input/test.mp4".into(),
            },
            operation: FileHashCodeOperation {
                file_hash_code_config: FileHashCodeConfig::builder()
                    .r#type("MD5")
                    .add_to_header("true")
                    .build(),
                user_data: Some("This is my data.".into()),
                ..Default::default()
            },
            call_back: Some("http://callback.demo.com".into()),
            call_back_format: Some("JSON".into()),
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>FileHashCode</Tag>"));
        assert!(xml.contains("<Type>MD5</Type>"));
        assert!(xml.contains("<AddToHeader>true</AddToHeader>"));
        Ok(())
    }

    #[test]
    fn test_file_uncompress_job_xml() -> Result<()> {
        use crate::ci::CiMediaOutput;
        let req = CreateFileUncompressJobRequest {
            tag: "FileUncompress".into(),
            input: FileProcessJobInput {
                object: "input/test.zip".into(),
            },
            operation: FileUncompressOperation {
                file_uncompress_config: FileUncompressConfig::builder()
                    .prefix("output/")
                    .prefix_replaced("1")
                    .listing_file("true")
                    .build(),
                output: CiMediaOutput::builder()
                    .region("ap-chongqing")
                    .bucket("test-1234567890")
                    .build(),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>FileUncompress</Tag>"));
        assert!(xml.contains("<Prefix>output/</Prefix>"));
        assert!(xml.contains("<ListingFile>true</ListingFile>"));
        Ok(())
    }

    #[test]
    fn test_file_compress_job_xml() -> Result<()> {
        use crate::ci::CiMediaOutput;
        let req = CreateFileCompressJobRequest {
            tag: "FileCompress".into(),
            operation: FileCompressOperation {
                file_compress_config: FileCompressConfig::builder()
                    .format("zip")
                    .flatten("0")
                    .prefix("test/")
                    .r#type("better")
                    .build(),
                output: CiMediaOutput::builder()
                    .region("ap-chongqing")
                    .bucket("test-1234567890")
                    .object("output/test.zip")
                    .build(),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>FileCompress</Tag>"));
        assert!(xml.contains("<Format>zip</Format>"));
        assert!(xml.contains("<Flatten>0</Flatten>"));
        assert!(xml.contains("<Prefix>test/</Prefix>"));
        Ok(())
    }

    #[test]
    fn test_zip_preview_result_xml() -> Result<()> {
        let xml = r#"
        <Response>
          <FileNumber>2</FileNumber>
          <Contents>
            <Key>test1.jpg</Key>
            <LastModified>2021-11-21T12:30:42+0000</LastModified>
            <UncompressedSize>46743</UncompressedSize>
          </Contents>
          <Contents>
            <Key>test2.mp3</Key>
            <UncompressedSize>733318</UncompressedSize>
          </Contents>
          <IsTruncated>false</IsTruncated>
        </Response>
        "#;
        let r: ZipPreviewResult = quick_xml::de::from_str(xml)?;
        assert_eq!(r.file_number, Some(2));
        assert_eq!(r.contents.len(), 2);
        assert_eq!(r.contents[0].key.as_deref(), Some("test1.jpg"));
        assert_eq!(r.is_truncated.as_deref(), Some("false"));
        Ok(())
    }

    #[test]
    fn test_describe_file_hash_result_xml() -> Result<()> {
        let xml = r#"
        <Response>
          <FileHashCodeResult>
            <MD5>0fe771ba515b0525552f59290a50c0ef</MD5>
            <FileSize>1048576</FileSize>
          </FileHashCodeResult>
          <Input>
            <Region>ap-chongqing</Region>
            <Bucket>test-1234567890</Bucket>
            <Object>wg.txt</Object>
          </Input>
        </Response>
        "#;
        let r: DescribeFileHashResult = quick_xml::de::from_str(xml)?;
        assert_eq!(
            r.file_hash_code_result
                .as_ref()
                .and_then(|x| x.md5.as_deref()),
            Some("0fe771ba515b0525552f59290a50c0ef")
        );
        assert_eq!(
            r.input.as_ref().and_then(|i| i.object.as_deref()),
            Some("wg.txt")
        );
        Ok(())
    }

    #[test]
    fn test_update_file_queue_xml() -> Result<()> {
        use crate::ci::NotifyConfig;
        let req = UpdateFileQueueRequest::builder()
            .name("My-Queue-file")
            .state("Active")
            .notify_config(
                NotifyConfig::builder()
                    .state("On")
                    .url("http://callback.demo.com")
                    .r#type("Url")
                    .event("TaskFinish,WorkflowFinish")
                    .result_format("JSON")
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Name>My-Queue-file</Name>"));
        Ok(())
    }
}
