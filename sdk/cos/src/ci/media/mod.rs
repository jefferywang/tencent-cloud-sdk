//! 媒体处理（开通服务 / 同步处理 / 转码 / 拼接 / 集锦 / 截帧 / 画质增强 / DNA）
//!
//! 官方文档索引：
//! - 机制：COS <https://cloud.tencent.com/document/product/436/120950> · CI <https://cloud.tencent.com/document/product/460/91669>
//! - 接口列表：COS <https://cloud.tencent.com/document/product/436/120951> · CI <https://cloud.tencent.com/document/product/460/78247>
//! - 开通服务：COS <https://cloud.tencent.com/document/product/436/115297> · CI <https://cloud.tencent.com/document/product/460/72823>

mod animation;
mod api;
mod api_jobs;
mod api_templates;
mod bucket;
mod concat;
mod digital_wm;
mod dna;
mod enhance;
mod jobs;
mod media_info_job;
mod montage;
mod params;
mod quality;
mod queue;
mod segment_job;
mod smart_cover;
mod snapshot;
mod split;
mod stream_extract;
mod sync;
mod synthesis;
mod template;
mod transcode_job;
mod video_tag;
mod watermark;

pub use animation::*;
pub use bucket::*;
pub use concat::*;
pub use digital_wm::*;
pub use dna::*;
pub use enhance::*;
pub use jobs::*;
pub use media_info_job::*;
pub use montage::*;
pub use params::*;
pub use quality::*;
pub use queue::*;
pub use segment_job::*;
pub use smart_cover::*;
pub use snapshot::*;
pub use split::*;
pub use stream_extract::*;
pub use sync::*;
pub use synthesis::*;
pub use template::*;
pub use transcode_job::*;
pub use video_tag::*;
pub use watermark::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ci::CiMediaOutput;
    use anyhow::Result;

    #[test]
    fn test_media_transcode_template_xml() -> Result<()> {
        let req = CreateMediaTranscodeTemplateRequest::builder()
            .tag("Transcode")
            .name("tpl")
            .container(MediaContainer {
                format: "mp4".into(),
                clip_config: None,
            })
            .video(MediaVideo::builder().codec("H.264").width("1280").build())
            .audio(MediaAudio::builder().codec("aac").channels("2").build())
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>Transcode</Tag>"));
        assert!(xml.contains("<Format>mp4</Format>"));
        assert!(xml.contains("<Codec>H.264</Codec>"));
        Ok(())
    }

    #[test]
    fn test_media_transcode_job_xml() -> Result<()> {
        let req = CreateMediaTranscodeJobRequest {
            tag: "Transcode".into(),
            input: MediaProcessJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: MediaTranscodeOperation::builder()
                .template_id("t1460606b9752148c4ab182f55163ba7cd")
                .output(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/out.${ext}")
                        .build(),
                )
                .build(),
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>Transcode</Tag>"));
        assert!(xml.contains("<Object>input/demo.mp4</Object>"));
        assert!(xml.contains("<TemplateId>t1460606b9752148c4ab182f55163ba7cd</TemplateId>"));
        Ok(())
    }

    #[test]
    fn test_media_info_job_xml() -> Result<()> {
        let req = CreateMediaInfoJobRequest::for_object("input/demo.mp4");
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>MediaInfo</Tag>"));
        Ok(())
    }

    #[test]
    fn test_segment_job_xml() -> Result<()> {
        let req = CreateMediaSegmentJobRequest {
            tag: "Segment".into(),
            input: MediaProcessJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: MediaSegmentOperation {
                segment: MediaSegmentParams::builder()
                    .format("mp4")
                    .duration("5")
                    .build(),
                output: CiMediaOutput::builder()
                    .region("ap-chongqing")
                    .bucket("test-123456789")
                    .object("output/out-${number}")
                    .build(),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>Segment</Tag>"));
        assert!(xml.contains("<Duration>5</Duration>"));
        Ok(())
    }

    #[test]
    fn test_dna_job_xml() -> Result<()> {
        let req = CreateMediaDnaJobRequest {
            tag: "DNA".into(),
            input: MediaProcessJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: MediaDnaOperation {
                dna_config: MediaDnaConfig::builder()
                    .rule_type("GetFingerPrint")
                    .dna_db_id("Db0fafe624fec211edbdc852540083a8ba")
                    .build(),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>DNA</Tag>"));
        assert!(xml.contains("<RuleType>GetFingerPrint</RuleType>"));
        Ok(())
    }

    #[test]
    fn test_videoinfo_xml() -> Result<()> {
        let xml = r#"
        <Response>
          <MediaInfo>
            <Format>
              <FormatName>mov,mp4,m4a,3gp,3g2,mj2</FormatName>
              <Duration>10.125000</Duration>
              <Size>1284547</Size>
            </Format>
            <Stream>
              <Video>
                <CodecName>h264</CodecName>
                <Width>1280</Width>
                <Height>720</Height>
              </Video>
              <Audio>
                <CodecName>aac</CodecName>
                <SampleRate>44100</SampleRate>
              </Audio>
            </Stream>
          </MediaInfo>
        </Response>
        "#;
        let resp: DescribeMediaInfoResult = quick_xml::de::from_str(xml)?;
        let info = resp.media_info.unwrap();
        assert_eq!(
            info.format.as_ref().unwrap().format_name.as_deref(),
            Some("mov,mp4,m4a,3gp,3g2,mj2")
        );
        assert_eq!(
            info.stream.as_ref().unwrap().video[0].codec_name.as_deref(),
            Some("h264")
        );
        Ok(())
    }

    #[test]
    fn test_aigc_metadata_json() -> Result<()> {
        let json = r#"{"AIGC":{"Label":"1","ContentProducer":"000123","ProduceID":"id1"}}"#;
        let r: DescribeMediaAigcMetadataResult = serde_json::from_str(json)?;
        assert_eq!(r.aigc.as_ref().unwrap().label, "1");
        Ok(())
    }

    #[test]
    fn test_update_queue_xml() -> Result<()> {
        use crate::ci::NotifyConfig;
        let req = UpdateMediaQueueRequest::builder()
            .name("My-Queue-Media")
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
        assert!(xml.contains("<Name>My-Queue-Media</Name>"));
        assert!(xml.contains("<State>Active</State>"));
        Ok(())
    }

    #[test]
    fn test_high_speed_hd_tag() {
        let req = CreateMediaTranscodeTemplateRequest::new("hd", "mp4").high_speed_hd();
        assert_eq!(req.tag, "HighSpeedHd");
        let pro = CreateMediaTranscodeTemplateRequest::new("pro", "mxf").transcode_pro();
        assert_eq!(pro.tag, "TranscodePro");
    }

    #[test]
    fn test_concat_job_xml() -> Result<()> {
        let req = CreateMediaConcatJobRequest {
            tag: "Concat".into(),
            input: MediaProcessJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: MediaConcatOperation::builder()
                .template_id("t1460606b9752148c4ab182f55163ba7cd")
                .output(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/out.${ext}")
                        .build(),
                )
                .build(),
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>Concat</Tag>"));
        assert!(xml.contains("<TemplateId>t1460606b9752148c4ab182f55163ba7cd</TemplateId>"));
        Ok(())
    }

    #[test]
    fn test_video_montage_job_xml() -> Result<()> {
        let req = CreateMediaVideoMontageJobRequest {
            tag: "VideoMontage".into(),
            input: MediaVideoMontageInput::builder()
                .object("input/demo.mp4")
                .build(),
            operation: MediaVideoMontageOperation::builder()
                .template_id("t1460606b9752148c4ab182f55163ba7cd")
                .output(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/montage.${ext}")
                        .build(),
                )
                .build(),
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>VideoMontage</Tag>"));
        Ok(())
    }

    #[test]
    fn test_snapshot_job_xml() -> Result<()> {
        let req = CreateMediaSnapshotJobRequest {
            tag: "Snapshot".into(),
            input: MediaProcessJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: MediaSnapshotOperation::builder()
                .snapshot(
                    MediaSnapshotParams::builder()
                        .mode("Average")
                        .count("3")
                        .build(),
                )
                .output(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/snap-${number}.jpg")
                        .build(),
                )
                .build(),
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>Snapshot</Tag>"));
        assert!(xml.contains("<Mode>Average</Mode>"));
        Ok(())
    }

    #[test]
    fn test_video_enhance_template_xml() -> Result<()> {
        let req = CreateMediaVideoEnhanceTemplateRequest {
            tag: "VideoEnhance".into(),
            name: "enhance-tpl".into(),
            video_enhance: MediaVideoEnhanceParams::builder()
                .super_resolution(
                    MediaSuperResolution::builder()
                        .resolution("sdtohd")
                        .enabled("true")
                        .build(),
                )
                .build(),
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>VideoEnhance</Tag>"));
        assert!(xml.contains("<Resolution>sdtohd</Resolution>"));
        Ok(())
    }

    #[test]
    fn test_concat_callback_xml() -> Result<()> {
        let xml = r#"
        <Response>
          <EventName>TaskFinish</EventName>
          <JobsDetail>
            <Code>Success</Code>
            <JobId>jxxxxxxxx</JobId>
            <Tag>Concat</Tag>
            <State>Success</State>
          </JobsDetail>
        </Response>
        "#;
        let cb: MediaConcatJobCallback = quick_xml::de::from_str(xml)?;
        assert_eq!(cb.event_name.as_deref(), Some("TaskFinish"));
        assert_eq!(cb.jobs_detail[0].tag.as_deref(), Some("Concat"));
        Ok(())
    }

    #[test]
    fn test_watermark_job_xml() -> Result<()> {
        let req = CreateMediaWatermarkJobRequest {
            tag: "Watermark".into(),
            input: MediaProcessJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: MediaWatermarkOperation::builder()
                .watermark_template_id(vec!["t1460606b9752148c4ab182f55163ba7cd".into()])
                .output(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/out.mp4")
                        .build(),
                )
                .build(),
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>Watermark</Tag>"));
        assert!(xml.contains("<WatermarkTemplateId>"));
        Ok(())
    }

    #[test]
    fn test_video_tag_job_xml() -> Result<()> {
        let req = CreateMediaVideoTagJobRequest {
            tag: "VideoTag".into(),
            input: MediaProcessJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: MediaVideoTagOperation {
                video_tag: MediaVideoTagParams::builder().scenario("Stream").build(),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>VideoTag</Tag>"));
        assert!(xml.contains("<Scenario>Stream</Scenario>"));
        Ok(())
    }

    #[test]
    fn test_animation_template_xml() -> Result<()> {
        let req = CreateMediaAnimationTemplateRequest {
            tag: "Animation".into(),
            name: "gif-tpl".into(),
            container: MediaContainer {
                format: "gif".into(),
                clip_config: None,
            },
            video: Some(
                MediaVideo::builder()
                    .codec("gif")
                    .width("1280")
                    .height("960")
                    .animate_only_keep_key_frame("true")
                    .build(),
            ),
            time_interval: Some(MediaTimeInterval {
                start: Some("0".into()),
                duration: Some("60".into()),
            }),
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>Animation</Tag>"));
        assert!(xml.contains("<Format>gif</Format>"));
        Ok(())
    }

    #[test]
    fn test_digital_watermark_job_xml() -> Result<()> {
        let req = CreateMediaDigitalWatermarkJobRequest {
            tag: "DigitalWatermark".into(),
            input: MediaProcessJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: MediaDigitalWatermarkOperation {
                digital_watermark: MediaDigitalWatermark::builder()
                    .message("123456789ab")
                    .r#type("Text")
                    .version("V1")
                    .build(),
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
        assert!(xml.contains("<Tag>DigitalWatermark</Tag>"));
        assert!(xml.contains("<Message>123456789ab</Message>"));
        Ok(())
    }

    #[test]
    fn test_smart_cover_and_synthesis_xml() -> Result<()> {
        let cover = CreateMediaSmartCoverJobRequest {
            tag: "SmartCover".into(),
            input: MediaProcessJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: MediaSmartCoverOperation::builder()
                .smart_cover(
                    MediaSmartCoverParams::builder()
                        .format("jpg")
                        .count("5")
                        .build(),
                )
                .output(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/cover-${number}.jpg")
                        .build(),
                )
                .build(),
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&cover)?;
        assert!(xml.contains("<Tag>SmartCover</Tag>"));

        let syn = CreateMediaVideoSynthesisJobRequest {
            tag: "VideoSynthesis".into(),
            operation: MediaVideoSynthesisOperation {
                video_synthesis: MediaVideoSynthesisParams {
                    keep_audio_track: Some("false".into()),
                    splice_info: vec![
                        MediaVideoSynthesisSpliceInfo::builder()
                            .url("https://example.com/a.mp4")
                            .width("640")
                            .build(),
                    ],
                },
                transcode_template_id: Some("t160606b9752148c4absdfaf2f55163b1f".into()),
                output: Some(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/out.${ext}")
                        .build(),
                ),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&syn)?;
        assert!(xml.contains("<Tag>VideoSynthesis</Tag>"));
        assert!(xml.contains("<SpliceInfo>"));
        Ok(())
    }

    #[test]
    fn test_stream_extract_job_xml() -> Result<()> {
        let req = CreateMediaStreamExtractJobRequest {
            tag: "StreamExtract".into(),
            input: MediaProcessJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: MediaStreamExtractOperation::builder()
                .output(
                    MediaStreamExtractOutput::builder()
                        .region("ap-chongqing")
                        .bucket_id("test-123456789")
                        .stream_extract(vec![
                            MediaStreamExtractItem::builder()
                                .index("0")
                                .object("output/out0.mp4")
                                .build(),
                            MediaStreamExtractItem::builder()
                                .index("1")
                                .object("output/out1.mp4")
                                .build(),
                        ])
                        .build(),
                )
                .build(),
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>StreamExtract</Tag>"));
        assert!(xml.contains("<BucketId>test-123456789</BucketId>"));
        assert!(xml.contains("<Index>0</Index>"));
        assert!(xml.contains("<Object>output/out1.mp4</Object>"));

        let cb_xml = r#"
        <Response>
          <EventName>TaskFinish</EventName>
          <JobsDetail>
            <Code>Success</Code>
            <JobId>ja66d6204f86711ec9ca1073b78d316d3</JobId>
            <Tag>StreamExtract</Tag>
            <State>Success</State>
          </JobsDetail>
        </Response>
        "#;
        let cb: MediaStreamExtractJobCallback = quick_xml::de::from_str(cb_xml)?;
        assert_eq!(cb.event_name.as_deref(), Some("TaskFinish"));
        assert_eq!(cb.jobs_detail[0].tag.as_deref(), Some("StreamExtract"));
        Ok(())
    }
}
