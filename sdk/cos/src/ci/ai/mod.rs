//! AI 内容识别（服务开通 / 同步处理 / OCR 异步）
//!
//! 官方文档索引：
//! - 开通服务：
//!   - COS：<https://cloud.tencent.com/document/product/436/116674>
//!   - CI：<https://cloud.tencent.com/document/product/460/79593>
//! - 处理机制：
//!   - COS：<https://cloud.tencent.com/document/product/436/121110>
//!   - CI：<https://cloud.tencent.com/document/product/460/104554>

mod analysis;
mod api;
mod bucket;
mod image_search;
mod ocr;
mod process;
mod queue;
mod segment_body;
mod video_target;

pub use analysis::*;
pub use bucket::*;
pub use image_search::*;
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
    fn test_detect_pet_result_xml() -> Result<()> {
        let xml = r#"
        <Response>
          <ResultInfo>
            <Score>64</Score>
            <Name>dog</Name>
            <Location>
              <X>59</X>
              <Y>51</Y>
              <Height>225</Height>
              <Width>175</Width>
            </Location>
          </ResultInfo>
          <ResultInfo>
            <Score>80</Score>
            <Name>cat</Name>
            <Location>
              <X>1</X>
              <Y>2</Y>
              <Height>3</Height>
              <Width>4</Width>
            </Location>
          </ResultInfo>
        </Response>
        "#;
        let r: DetectPetResult = quick_xml::de::from_str(xml)?;
        assert_eq!(r.result_info.len(), 2);
        assert_eq!(r.result_info[0].name.as_deref(), Some("dog"));
        assert_eq!(r.result_info[0].score, Some(64));
        let loc = r.result_info[0].location.as_ref().expect("location");
        assert_eq!(loc.x, Some(59));
        assert_eq!(loc.width, Some(175));
        Ok(())
    }

    #[test]
    fn test_ai_object_detect_result_xml() -> Result<()> {
        let xml = r#"
        <RecognitionResult>
          <Status>1</Status>
          <DetectMultiObj>
            <Name>person</Name>
            <Confidence>91</Confidence>
            <Location>
              <X>10</X>
              <Y>20</Y>
              <Width>30</Width>
              <Height>40</Height>
            </Location>
          </DetectMultiObj>
        </RecognitionResult>
        "#;
        let r: AiObjectDetectResult = quick_xml::de::from_str(xml)?;
        assert_eq!(r.status, Some(1));
        assert_eq!(r.detect_multi_obj[0].name.as_deref(), Some("person"));
        assert_eq!(r.detect_multi_obj[0].confidence, Some(91));
        Ok(())
    }

    #[test]
    fn test_ai_game_rec_result_xml() -> Result<()> {
        let xml = r#"
        <RecognitionResult>
          <GameLabels>
            <Confidence>100</Confidence>
            <FirstCategory>游戏</FirstCategory>
            <SecondCategory>MOBA</SecondCategory>
            <GameName>王者荣耀</GameName>
          </GameLabels>
        </RecognitionResult>
        "#;
        let r: AiGameRecResult = quick_xml::de::from_str(xml)?;
        assert_eq!(r.game_labels[0].confidence, Some(100));
        assert_eq!(r.game_labels[0].game_name.as_deref(), Some("王者荣耀"));
        Ok(())
    }

    #[test]
    fn test_create_image_search_bucket_xml() -> Result<()> {
        let req = CreateImageSearchBucketRequest::builder()
            .max_capacity(10000)
            .max_qps(10)
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Request>"));
        assert!(xml.contains("<MaxCapacity>10000</MaxCapacity>"));
        assert!(xml.contains("<MaxQps>10</MaxQps>"));
        Ok(())
    }

    #[test]
    fn test_delete_search_image_xml() -> Result<()> {
        let req = DeleteSearchImageRequest::builder()
            .entity_id("apple")
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<EntityId>apple</EntityId>"));
        Ok(())
    }

    #[test]
    fn test_add_search_image_xml() -> Result<()> {
        let req = AddSearchImageRequest::builder()
            .entity_id("apple")
            .custom_content("myapple")
            .tags(r#"{"color":"red"}"#)
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<EntityId>apple</EntityId>"));
        assert!(xml.contains("<CustomContent>myapple</CustomContent>"));
        Ok(())
    }

    #[test]
    fn test_search_image_result_xml() -> Result<()> {
        let xml = r#"
        <Response>
          <RequestId>NTk0MjdmODlfMjQ4OGY3XzYzYzhf****</RequestId>
          <Count>2</Count>
          <ImageInfos>
            <EntityId>apple</EntityId>
            <PicName>ObjectKey1</PicName>
            <Score>99</Score>
            <CustomContent>XXX</CustomContent>
          </ImageInfos>
          <ImageInfos>
            <EntityId>apple</EntityId>
            <PicName>ObjectKey2</PicName>
            <Score>90</Score>
            <CustomContent>XXX</CustomContent>
          </ImageInfos>
        </Response>
        "#;
        let r: SearchImageResult = quick_xml::de::from_str(xml)?;
        assert_eq!(r.count, Some(2));
        assert_eq!(r.image_infos.len(), 2);
        assert_eq!(r.image_infos[0].pic_name.as_deref(), Some("ObjectKey1"));
        assert_eq!(r.image_infos[0].score, Some(99));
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

    #[test]
    fn test_image_target_rec_rule_string() {
        let opt = ImageTargetRecOptions::builder()
            .fileid("cover.jpg")
            .detect_type("car,face,plate,body")
            .cover(1)
            .build();
        assert_eq!(
            opt.rule_string(),
            "ci-process=ImageTargetRec&detect-type=car,face,plate,body&cover=1"
        );
    }

    #[test]
    fn test_image_target_rec_result_xml() -> Result<()> {
        let xml = r#"
        <UploadResult>
          <OriginalInfo>
            <Key>car.jpeg</Key>
          </OriginalInfo>
          <ProcessResults>
            <Object>
              <Key>cover_test.jpeg</Key>
              <Width>1080</Width>
            </Object>
          </ProcessResults>
          <ImgTargetRecResult>
            <FaceDetailInfos>
              <State>Success</State>
              <FaceDetailInfo>
                <X>10</X>
                <Y>20</Y>
                <Width>30</Width>
                <Height>40</Height>
              </FaceDetailInfo>
            </FaceDetailInfos>
            <CarDetailInfos>
              <State>Success</State>
              <CarDetailInfo>
                <X>100</X>
                <Y>200</Y>
                <Width>300</Width>
                <Height>400</Height>
              </CarDetailInfo>
            </CarDetailInfos>
          </ImgTargetRecResult>
        </UploadResult>
        "#;
        let r: ImageTargetRecUploadResult = quick_xml::de::from_str(xml)?;
        assert_eq!(
            r.original_info.as_ref().and_then(|o| o.key.as_deref()),
            Some("car.jpeg")
        );
        let rec = r.img_target_rec_result.expect("ImgTargetRecResult");
        let face = rec.face_detail_infos.expect("face");
        assert_eq!(face.state.as_deref(), Some("Success"));
        assert_eq!(face.face_detail_info[0].x, Some(10));
        let car = rec.car_detail_infos.expect("car");
        assert_eq!(car.car_detail_info[0].width, Some(300));
        Ok(())
    }
}
