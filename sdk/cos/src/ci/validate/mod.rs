//! CI 请求校验

mod ai;
mod asr;
mod audio;
mod doc;
mod document;
mod file;
mod helpers;
mod image;
mod image_process;
mod inventory;
mod live;
mod media;
mod media_template;
mod metainsight;
mod text;
mod video;
mod virus;
mod webpage;
mod workflow;

pub(crate) use helpers::validate_video_auditing_job_ids;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Validate;
    use crate::ci::{
        AuditImageOptions, CreateDatasetRequest, CreateInventoryTriggerJobRequest,
        CreateMediaWorkflowRequest, CreateVirusJobConf, CreateVirusJobInput, CreateVirusJobRequest,
        DatasetSearchImageRequest, DescribeMediaJobsOptions, InventoryTriggerInput,
        InventoryTriggerJobParam, InventoryTriggerOperation, MediaWorkflow, MediaWorkflowNode,
        MediaWorkflowNodeInput, MediaWorkflowTopology, ReportImageAuditingBadCaseRequest,
        XmlNameMap,
    };

    #[test]
    fn test_create_virus_job_validate() {
        let ok = CreateVirusJobRequest::builder()
            .input(CreateVirusJobInput::builder().object("a.doc").build())
            .conf(CreateVirusJobConf::virus())
            .build();
        assert!(ok.validate().is_ok());

        let both = CreateVirusJobRequest::builder()
            .input(
                CreateVirusJobInput::builder()
                    .object("a.doc")
                    .url("http://example.com/a.doc")
                    .build(),
            )
            .conf(CreateVirusJobConf::virus())
            .build();
        assert!(both.validate().is_err());

        let neither = CreateVirusJobRequest::builder()
            .input(CreateVirusJobInput::builder().build())
            .conf(CreateVirusJobConf::virus())
            .build();
        assert!(neither.validate().is_err());
    }

    #[test]
    fn test_create_dataset_validate() {
        let ok = CreateDatasetRequest::builder()
            .dataset_name("test-1")
            .build();
        assert!(ok.validate().is_ok());
        let bad = CreateDatasetRequest::builder().dataset_name("Test").build();
        assert!(bad.validate().is_err());
    }

    #[test]
    fn test_dataset_search_image_validate() {
        let pic = DatasetSearchImageRequest::builder()
            .dataset_name("img-1")
            .uri("cos://b/q.jpg")
            .build();
        assert!(pic.validate().is_ok());
        let text = DatasetSearchImageRequest::builder()
            .dataset_name("img-1")
            .mode("text")
            .text("一棵大树")
            .build();
        assert!(text.validate().is_ok());
        let missing_uri = DatasetSearchImageRequest::builder()
            .dataset_name("img-1")
            .mode("pic")
            .build();
        assert!(missing_uri.validate().is_err());
    }

    #[test]
    fn test_create_media_workflow_validate() {
        let mut deps = XmlNameMap::new();
        deps.insert("Start", "End".into());
        let mut nodes = XmlNameMap::new();
        nodes.insert(
            "Start",
            MediaWorkflowNode::builder()
                .r#type("Start")
                .input(
                    MediaWorkflowNodeInput::builder()
                        .object_prefix("in/")
                        .build(),
                )
                .build(),
        );
        let ok = CreateMediaWorkflowRequest::builder()
            .media_workflow(
                MediaWorkflow::builder()
                    .name("wf")
                    .topology(MediaWorkflowTopology {
                        dependencies: deps,
                        nodes,
                    })
                    .build(),
            )
            .build();
        assert!(ok.validate().is_ok());

        let empty = CreateMediaWorkflowRequest::builder()
            .media_workflow(
                MediaWorkflow::builder()
                    .name("wf")
                    .topology(MediaWorkflowTopology::default())
                    .build(),
            )
            .build();
        assert!(empty.validate().is_err());
    }

    #[test]
    fn test_inventory_trigger_validate() {
        let job = CreateInventoryTriggerJobRequest::builder()
            .name("demo")
            .r#type("Job")
            .input(InventoryTriggerInput::builder().prefix("a/").build())
            .operation(
                InventoryTriggerOperation::builder()
                    .tag("Transcode")
                    .job_param(
                        InventoryTriggerJobParam::builder()
                            .template_id("t1")
                            .build(),
                    )
                    .build(),
            )
            .build();
        assert!(job.validate().is_ok());

        let wf = CreateInventoryTriggerJobRequest::builder()
            .name("demo")
            .r#type("Workflow")
            .input(InventoryTriggerInput::builder().prefix("a/").build())
            .operation(
                InventoryTriggerOperation::builder()
                    .workflow_ids("w1")
                    .build(),
            )
            .build();
        assert!(wf.validate().is_ok());

        let bad = CreateInventoryTriggerJobRequest::builder()
            .name("demo")
            .r#type("Job")
            .input(InventoryTriggerInput::builder().build())
            .operation(
                InventoryTriggerOperation::builder()
                    .tag("Transcode")
                    .build(),
            )
            .build();
        assert!(bad.validate().is_err());
    }

    #[test]
    fn test_audit_image_validate() {
        let ok = AuditImageOptions::builder()
            .object_key("a.jpg")
            .async_mode(0)
            .build();
        assert!(ok.validate().is_ok());

        let url_only = AuditImageOptions::builder()
            .detect_url("https://example.com/a.jpg")
            .build();
        assert!(url_only.validate().is_ok());

        assert!(AuditImageOptions::default().validate().is_err());

        let bad_callback = AuditImageOptions::builder()
            .object_key("a.jpg")
            .callback("ftp://example.com")
            .build();
        assert!(bad_callback.validate().is_err());
    }

    #[test]
    fn test_report_image_bad_case_validate() {
        let ok = ReportImageAuditingBadCaseRequest::builder()
            .content_type(2)
            .url("https://example.com/a.jpg")
            .label("Porn")
            .suggested_label("Normal")
            .build();
        assert!(ok.validate().is_ok());

        let bad = ReportImageAuditingBadCaseRequest::builder()
            .content_type(1)
            .url("https://example.com/a.jpg")
            .label("Porn")
            .suggested_label("Normal")
            .build();
        assert!(bad.validate().is_err());
    }

    #[test]
    fn test_create_video_auditing_job_validate() {
        use crate::ci::{
            CreateVideoAuditingJobRequest, VideoAuditingConf, VideoAuditingInput,
            VideoAuditingSnapshot,
        };

        let ok = CreateVideoAuditingJobRequest::builder()
            .input(VideoAuditingInput::builder().object("a.mp4").build())
            .conf(
                VideoAuditingConf::builder()
                    .snapshot(VideoAuditingSnapshot::builder().count(10).build())
                    .callback("https://callback.example.com/")
                    .build(),
            )
            .build();
        assert!(ok.validate().is_ok());

        let both = CreateVideoAuditingJobRequest::builder()
            .input(
                VideoAuditingInput::builder()
                    .object("a.mp4")
                    .url("https://example.com/a.mp4")
                    .build(),
            )
            .conf(
                VideoAuditingConf::builder()
                    .snapshot(VideoAuditingSnapshot::builder().count(10).build())
                    .build(),
            )
            .build();
        assert!(both.validate().is_err());

        let bad_count = CreateVideoAuditingJobRequest::builder()
            .input(VideoAuditingInput::builder().object("a.mp4").build())
            .conf(
                VideoAuditingConf::builder()
                    .snapshot(VideoAuditingSnapshot::builder().count(0).build())
                    .build(),
            )
            .build();
        assert!(bad_count.validate().is_err());

        assert!(validate_video_auditing_job_ids("a,b,c").is_ok());
        assert!(validate_video_auditing_job_ids("").is_err());
        assert!(validate_video_auditing_job_ids(&["x"; 11].join(",")).is_err());
    }

    #[test]
    fn test_create_live_auditing_job_validate() {
        use crate::ci::{CreateLiveAuditingJobRequest, LiveAuditingConf, LiveAuditingInput};

        let ok = CreateLiveAuditingJobRequest::builder()
            .input(
                LiveAuditingInput::builder()
                    .url("rtmp://example.com/live/123")
                    .build(),
            )
            .conf(
                LiveAuditingConf::builder()
                    .biz_type("biz")
                    .callback("https://callback.example.com/")
                    .callback_type(1)
                    .build(),
            )
            .build();
        assert!(ok.validate().is_ok());

        let empty_url = CreateLiveAuditingJobRequest::builder()
            .input(LiveAuditingInput::builder().url("").build())
            .conf(LiveAuditingConf::builder().biz_type("biz").build())
            .build();
        assert!(empty_url.validate().is_err());

        let empty_biz = CreateLiveAuditingJobRequest::builder()
            .input(
                LiveAuditingInput::builder()
                    .url("rtmp://example.com/live/123")
                    .build(),
            )
            .conf(LiveAuditingConf::builder().biz_type("").build())
            .build();
        assert!(empty_biz.validate().is_err());

        let bad_type = CreateLiveAuditingJobRequest::builder()
            .r#type("video")
            .input(
                LiveAuditingInput::builder()
                    .url("rtmp://example.com/live/123")
                    .build(),
            )
            .conf(LiveAuditingConf::builder().biz_type("biz").build())
            .build();
        assert!(bad_type.validate().is_err());
    }

    #[test]
    fn test_create_audio_auditing_job_validate() {
        use crate::ci::{AudioAuditingConf, AudioAuditingInput, CreateAudioAuditingJobRequest};

        let ok = CreateAudioAuditingJobRequest::builder()
            .input(AudioAuditingInput::builder().object("a.mp3").build())
            .conf(
                AudioAuditingConf::builder()
                    .callback("https://callback.example.com/")
                    .callback_type(1)
                    .build(),
            )
            .build();
        assert!(ok.validate().is_ok());

        let both = CreateAudioAuditingJobRequest::builder()
            .input(
                AudioAuditingInput::builder()
                    .object("a.mp3")
                    .url("https://example.com/a.mp3")
                    .build(),
            )
            .build();
        assert!(both.validate().is_err());

        let bad_callback = CreateAudioAuditingJobRequest::builder()
            .input(AudioAuditingInput::builder().object("a.mp3").build())
            .conf(
                AudioAuditingConf::builder()
                    .callback("ftp://callback.example.com/")
                    .build(),
            )
            .build();
        assert!(bad_callback.validate().is_err());
    }

    #[test]
    fn test_text_auditing_validate() {
        use crate::ci::{
            AuditTextInput, AuditTextRequest, CreateTextAuditingJobRequest,
            ReportTextAuditingBadCaseRequest, TextAuditingInput, TextAuditingJobConf,
        };

        let ok = AuditTextRequest::builder()
            .input(AuditTextInput::builder().content("aGVsbG8=").build())
            .build();
        assert!(ok.validate().is_ok());
        assert!(AuditTextRequest::default().validate().is_err());

        let job_ok = CreateTextAuditingJobRequest::builder()
            .input(TextAuditingInput::builder().object("a.txt").build())
            .conf(
                TextAuditingJobConf::builder()
                    .callback("https://callback.example.com/")
                    .build(),
            )
            .build();
        assert!(job_ok.validate().is_ok());

        let both = CreateTextAuditingJobRequest::builder()
            .input(
                TextAuditingInput::builder()
                    .object("a.txt")
                    .url("https://example.com/a.txt")
                    .build(),
            )
            .build();
        assert!(both.validate().is_err());

        let report_ok = ReportTextAuditingBadCaseRequest::builder()
            .content_type(1)
            .text("aGVsbG8=")
            .label("Porn")
            .suggested_label("Normal")
            .build();
        assert!(report_ok.validate().is_ok());

        let report_bad = ReportTextAuditingBadCaseRequest::builder()
            .content_type(2)
            .text("aGVsbG8=")
            .label("Porn")
            .suggested_label("Normal")
            .build();
        assert!(report_bad.validate().is_err());
    }

    #[test]
    fn test_create_document_auditing_job_validate() {
        use crate::ci::{
            CreateDocumentAuditingJobRequest, DocumentAuditingConf, DocumentAuditingInput,
        };

        let ok = CreateDocumentAuditingJobRequest::builder()
            .input(DocumentAuditingInput::builder().object("a.doc").build())
            .conf(
                DocumentAuditingConf::builder()
                    .callback("https://callback.example.com/")
                    .callback_type(1)
                    .build(),
            )
            .build();
        assert!(ok.validate().is_ok());

        let both = CreateDocumentAuditingJobRequest::builder()
            .input(
                DocumentAuditingInput::builder()
                    .object("a.doc")
                    .url("https://example.com/a.doc")
                    .build(),
            )
            .build();
        assert!(both.validate().is_err());

        let bad_callback = CreateDocumentAuditingJobRequest::builder()
            .input(DocumentAuditingInput::builder().object("a.doc").build())
            .conf(
                DocumentAuditingConf::builder()
                    .callback("ftp://callback.example.com/")
                    .build(),
            )
            .build();
        assert!(bad_callback.validate().is_err());
    }

    #[test]
    fn test_create_webpage_auditing_job_validate() {
        use crate::ci::{
            CreateWebpageAuditingJobRequest, WebpageAuditingConf, WebpageAuditingInput,
        };

        let ok = CreateWebpageAuditingJobRequest::builder()
            .input(
                WebpageAuditingInput::builder()
                    .url("https://example.com/")
                    .build(),
            )
            .conf(
                WebpageAuditingConf::builder()
                    .callback("https://callback.example.com/")
                    .return_highlight_html(true)
                    .build(),
            )
            .build();
        assert!(ok.validate().is_ok());

        let empty_url = CreateWebpageAuditingJobRequest::builder()
            .input(WebpageAuditingInput::builder().url("").build())
            .build();
        assert!(empty_url.validate().is_err());

        let bad_callback = CreateWebpageAuditingJobRequest::builder()
            .input(
                WebpageAuditingInput::builder()
                    .url("https://example.com/")
                    .build(),
            )
            .conf(
                WebpageAuditingConf::builder()
                    .callback("ftp://callback.example.com/")
                    .build(),
            )
            .build();
        assert!(bad_callback.validate().is_err());
    }

    #[test]
    fn test_asr_voice_separate_validate() {
        use crate::ci::{
            CiMediaOutput, CreateVoiceSeparateJobRequest, VoiceSeparateJobInput,
            VoiceSeparateOperation,
        };
        let bad = CreateVoiceSeparateJobRequest {
            tag: "VoiceSeparate".into(),
            input: VoiceSeparateJobInput {
                object: "a.mp3".into(),
            },
            operation: VoiceSeparateOperation::default(),
            ..Default::default()
        };
        assert!(bad.validate().is_err());

        let ok = CreateVoiceSeparateJobRequest {
            tag: "VoiceSeparate".into(),
            input: VoiceSeparateJobInput {
                object: "a.mp3".into(),
            },
            operation: VoiceSeparateOperation {
                template_id: Some("t1".into()),
                output: Some(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("b-125")
                        .object("out.mp3")
                        .build(),
                ),
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(ok.validate().is_ok());
    }

    #[test]
    fn test_file_compress_validate() {
        use crate::ci::{
            CiMediaOutput, CreateFileCompressJobRequest, FileCompressConfig, FileCompressOperation,
        };
        let bad = CreateFileCompressJobRequest {
            tag: "FileCompress".into(),
            operation: FileCompressOperation {
                file_compress_config: FileCompressConfig {
                    format: "zip".into(),
                    flatten: "0".into(),
                    ..Default::default()
                },
                output: CiMediaOutput::builder()
                    .region("ap-chongqing")
                    .bucket("b-125")
                    .object("out.zip")
                    .build(),
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(bad.validate().is_err());
    }

    #[test]
    fn test_describe_media_jobs_validate() {
        let ok = DescribeMediaJobsOptions::builder()
            .tag("Transcode")
            .size(10)
            .build();
        assert!(ok.validate().is_ok());

        let bad = DescribeMediaJobsOptions::builder()
            .tag("Transcode")
            .size(101)
            .build();
        assert!(bad.validate().is_err());
    }

    #[test]
    fn test_create_media_transcode_job_validate() {
        use crate::ci::{
            CiMediaOutput, CreateMediaTranscodeJobRequest, MediaProcessJobInput,
            MediaTranscodeOperation,
        };

        let bad = CreateMediaTranscodeJobRequest {
            tag: "Transcode".into(),
            input: MediaProcessJobInput {
                object: "a.mp4".into(),
            },
            operation: MediaTranscodeOperation::default(),
            ..Default::default()
        };
        assert!(bad.validate().is_err());

        let ok = CreateMediaTranscodeJobRequest {
            tag: "Transcode".into(),
            input: MediaProcessJobInput {
                object: "a.mp4".into(),
            },
            operation: MediaTranscodeOperation {
                template_id: Some("t1".into()),
                output: Some(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("b-125")
                        .object("out.mp4")
                        .build(),
                ),
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(ok.validate().is_ok());
    }

    #[test]
    fn test_create_media_stream_extract_job_validate() {
        use crate::ci::{
            CreateMediaStreamExtractJobRequest, MediaProcessJobInput, MediaStreamExtractItem,
            MediaStreamExtractOperation, MediaStreamExtractOutput,
        };

        let bad = CreateMediaStreamExtractJobRequest {
            tag: "StreamExtract".into(),
            input: MediaProcessJobInput {
                object: "a.mp4".into(),
            },
            operation: MediaStreamExtractOperation::default(),
            ..Default::default()
        };
        assert!(bad.validate().is_err());

        let ok = CreateMediaStreamExtractJobRequest {
            tag: "StreamExtract".into(),
            input: MediaProcessJobInput {
                object: "a.mp4".into(),
            },
            operation: MediaStreamExtractOperation {
                output: MediaStreamExtractOutput {
                    region: Some("ap-chongqing".into()),
                    bucket_id: Some("b-125".into()),
                    stream_extract: vec![MediaStreamExtractItem {
                        index: "0".into(),
                        object: "out0.mp4".into(),
                    }],
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(ok.validate().is_ok());
    }

    #[test]
    fn test_create_media_transcode_template_validate() {
        use crate::ci::CreateMediaTranscodeTemplateRequest;

        let ok = CreateMediaTranscodeTemplateRequest::new("hd", "mp4");
        assert!(ok.validate().is_ok());

        let bad = CreateMediaTranscodeTemplateRequest::new("", "mp4");
        assert!(bad.validate().is_err());

        let bad_fmt = CreateMediaTranscodeTemplateRequest::new("hd", "");
        assert!(bad_fmt.validate().is_err());
    }

    #[test]
    fn test_sync_ai_and_image_process_validate() {
        use crate::ci::{
            AiAnalysisConf, AiAnalysisContent, AiAnalysisInput, AiAnalysisMessage, AiAnalysisPart,
            AiAnalysisRequest, AiImageCropOptions, AiImageRepairOptions, AiLicenseRecOptions,
            CreatePicProcessTemplateRequest, FaceEffectOptions, GenerateQrcodeOptions,
            PicOperationRule, PicOperations, PutImageSlimRequest,
        };

        let analysis_ok = AiAnalysisRequest {
            conf: AiAnalysisConf {
                r#type: "Description".into(),
                ..Default::default()
            },
            input: AiAnalysisInput {
                message: AiAnalysisMessage {
                    content: AiAnalysisContent {
                        part: vec![AiAnalysisPart {
                            r#type: "Image".into(),
                            object_key: Some("a.jpg".into()),
                            ..Default::default()
                        }],
                    },
                },
            },
        };
        assert!(analysis_ok.validate().is_ok());
        assert!(AiAnalysisRequest::default().validate().is_err());

        assert!(
            AiImageCropOptions {
                width: 100,
                height: 80,
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(AiImageCropOptions::default().validate().is_err());
        assert!(
            AiImageRepairOptions {
                mask_pic: Some("abc".into()),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(AiImageRepairOptions::default().validate().is_err());
        assert!(
            GenerateQrcodeOptions {
                qrcode_content: "hello".into(),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(FaceEffectOptions::default().validate().is_err());
        assert!(
            crate::ci::AiFaceBeautyOptions {
                strength: Some(0.5),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            crate::ci::AiFaceBeautyOptions {
                strength: Some(1.5),
                ..Default::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            crate::ci::ImageTargetRecOptions {
                fileid: "out.jpg".into(),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            crate::ci::ImageTargetRecOptions::default()
                .validate()
                .is_err()
        );
        assert!(
            AiLicenseRecOptions {
                card_type: "IDCard".into(),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );

        let ops_ok = PicOperations {
            rules: vec![PicOperationRule {
                fileid: "/out.jpg".into(),
                rule: "imageMogr2/thumbnail/!50p".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(ops_ok.validate().is_ok());
        assert!(PicOperations::default().validate().is_err());

        assert!(
            CreatePicProcessTemplateRequest::new("t", "imageMogr2/format/webp")
                .validate()
                .is_ok()
        );
        assert!(
            CreatePicProcessTemplateRequest::new("", "imageMogr2/format/webp")
                .validate()
                .is_err()
        );
        assert!(
            PutImageSlimRequest {
                slim_mode: "API".into(),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
    }

    #[test]
    fn test_media_queue_and_dna_files_validate() {
        use crate::ci::{DescribeDnaDbFilesOptions, UpdateMediaQueueRequest};

        assert!(
            UpdateMediaQueueRequest {
                name: "q".into(),
                state: "Active".into(),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            UpdateMediaQueueRequest {
                name: "".into(),
                state: "Active".into(),
                ..Default::default()
            }
            .validate()
            .is_err()
        );

        assert!(
            DescribeDnaDbFilesOptions {
                dna_db_id: "db1".into(),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            DescribeDnaDbFilesOptions {
                dna_db_id: "".into(),
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }
}
