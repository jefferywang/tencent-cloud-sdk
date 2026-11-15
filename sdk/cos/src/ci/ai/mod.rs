//! AI 内容识别（服务开通 / 同步处理 / OCR 异步）
//!
//! 官方文档索引：
//! - 开通服务：<https://cloud.tencent.com/document/product/436/116674>
//! - 处理机制：<https://cloud.tencent.com/document/product/436/121110>

mod analysis;
mod api;
mod bucket;
mod ocr;
mod process;
mod queue;
mod segment_body;
mod video_target;

pub use analysis::*;
pub use bucket::*;
pub use ocr::*;
pub use process::*;
pub use queue::*;
pub use segment_body::*;
pub use video_target::*;

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_image_ocr_job_xml() -> Result<()> {
        let req = CreateImageOcrJobRequest {
            tag: "ImageOCR".into(),
            input: ImageOcrJobInput {
                object: "doc.jpg".into(),
            },
            operation: ImageOcrOperation {
                image_ocr: Some(
                    ImageOcrParams::builder()
                        .r#type("general")
                        .language_type("zh")
                        .build(),
                ),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>ImageOCR</Tag>"));
        assert!(xml.contains("<Type>general</Type>"));
        Ok(())
    }

    #[test]
    fn test_ai_analysis_request_xml() -> Result<()> {
        let req = AiAnalysisRequest {
            input: AiAnalysisInput {
                message: AiAnalysisMessage {
                    content: AiAnalysisContent {
                        part: vec![
                            AiAnalysisPart::builder()
                                .r#type("Image")
                                .object_key("a.jpg")
                                .build(),
                        ],
                    },
                },
            },
            conf: AiAnalysisConf::builder()
                .r#type("Description")
                .template_name("general")
                .build(),
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Type>Image</Type>"));
        assert!(xml.contains("<TemplateName>general</TemplateName>"));
        Ok(())
    }

    #[test]
    fn test_license_rec_job_xml() -> Result<()> {
        let req = CreateImageLicenseRecJobRequest {
            tag: "ImageLicenseRec".into(),
            input: ImageOcrJobInput {
                object: "id.jpg".into(),
            },
            operation: ImageLicenseRecOperation {
                image_license_rec: ImageLicenseRecParams::builder().card_type("IDCard").build(),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>ImageLicenseRec</Tag>"));
        assert!(xml.contains("<CardType>IDCard</CardType>"));
        Ok(())
    }

    #[test]
    fn test_detect_qrcode_result_xml() -> Result<()> {
        let xml = r#"
        <Response>
          <CodeStatus>1</CodeStatus>
          <QRcodeInfo>
            <CodeUrl>http://example.com</CodeUrl>
            <CodeLocation>
              <Point>100,100</Point>
              <Point>100,200</Point>
            </CodeLocation>
          </QRcodeInfo>
        </Response>
        "#;
        let r: DetectQrcodeResult = quick_xml::de::from_str(xml)?;
        assert_eq!(r.code_status, Some(1));
        assert_eq!(
            r.qrcode_info[0].code_url.as_deref(),
            Some("http://example.com")
        );
        Ok(())
    }

    #[test]
    fn test_update_ai_queue_xml() -> Result<()> {
        use crate::ci::NotifyConfig;
        let req = UpdateAiQueueRequest::builder()
            .name("ai-queue")
            .state("Active")
            .notify_config(
                NotifyConfig::builder()
                    .state("On")
                    .url("http://callback.demo.com")
                    .r#type("Url")
                    .event("TaskFinish")
                    .result_format("JSON")
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Name>ai-queue</Name>"));
        Ok(())
    }

    #[test]
    fn test_video_target_rec_job_xml() -> Result<()> {
        use crate::ci::CiMediaOutput;
        let req = CreateVideoTargetRecJobRequest {
            tag: "VideoTargetRec".into(),
            input: VideoTargetRecJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: VideoTargetRecOperation {
                video_target_rec: Some(
                    VideoTargetRecParams::builder()
                        .body("true")
                        .car("true")
                        .pet("false")
                        .build(),
                ),
                output: Some(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/out.mp4")
                        .build(),
                ),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>VideoTargetRec</Tag>"));
        assert!(xml.contains("<Body>true</Body>"));
        Ok(())
    }

    #[test]
    fn test_segment_video_body_job_xml() -> Result<()> {
        use crate::ci::CiMediaOutput;
        let req = CreateSegmentVideoBodyJobRequest {
            tag: "SegmentVideoBody".into(),
            input: SegmentVideoBodyJobInput {
                object: "input/test.mp4".into(),
            },
            operation: SegmentVideoBodyOperation {
                segment_video_body: Some(SegmentVideoBodyParams::builder().mode("Mask").build()),
                output: Some(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/out.mp4")
                        .build(),
                ),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>SegmentVideoBody</Tag>"));
        assert!(xml.contains("<Mode>Mask</Mode>"));
        Ok(())
    }
}
