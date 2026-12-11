//! 数据万象（CI）服务
//!
//! Host 为 `{bucket}.ci.{region}.myqcloud.com`，由 [`BaseUrl::from_bucket_info`](crate::BaseUrl::from_bucket_info)
//! 自动配置 `ci_url`。通过 [`CosClient::ci`](crate::CosClient::ci) 调用。
//!
//! # 能力清单
//!
//! | 类别 | 方法 |
//! |------|------|
//! | 服务绑定 | [`open_ci_service`](CiService::open_ci_service) / [`get_ci_service`](CiService::get_ci_service) / [`close_ci_service`](CiService::close_ci_service) / [`describe_ci_buckets`](CiService::describe_ci_buckets) |
//! | 防盗链 / 原图保护 | [`set_hot_link`](CiService::set_hot_link) / [`get_hot_link`](CiService::get_hot_link) / [`open_origin_protect`](CiService::open_origin_protect) / [`get_origin_protect`](CiService::get_origin_protect) / [`close_origin_protect`](CiService::close_origin_protect) |
//! | 病毒检测 | [`create_virus_job`](CiService::create_virus_job) / [`describe_virus_job`](CiService::describe_virus_job) |
//! | 媒体工作流 | [`create_media_workflow`](CiService::create_media_workflow) / [`describe_media_workflows`](CiService::describe_media_workflows) / [`update_media_workflow`](CiService::update_media_workflow) / [`delete_media_workflow`](CiService::delete_media_workflow) / [`pause_media_workflow`](CiService::pause_media_workflow) / [`active_media_workflow`](CiService::active_media_workflow) / [`trigger_media_workflow`](CiService::trigger_media_workflow) / [`describe_media_workflow_execution`](CiService::describe_media_workflow_execution) / [`describe_media_workflow_executions`](CiService::describe_media_workflow_executions) |
//! | 媒体任务 / 模板 | [`describe_media_job`](CiService::describe_media_job) / [`describe_media_jobs`](CiService::describe_media_jobs) / [`cancel_media_job`](CiService::cancel_media_job) / [`describe_media_templates`](CiService::describe_media_templates) / [`delete_media_template`](CiService::delete_media_template) |
//! | 清单触发 | [`create_inventory_trigger_job`](CiService::create_inventory_trigger_job) / [`describe_inventory_trigger_job`](CiService::describe_inventory_trigger_job) / [`describe_inventory_trigger_jobs`](CiService::describe_inventory_trigger_jobs) / [`cancel_inventory_trigger_job`](CiService::cancel_inventory_trigger_job) |
//! | 图片审核 | [`audit_image`](CiService::audit_image) / [`audit_images`](CiService::audit_images) / [`describe_image_auditing_job`](CiService::describe_image_auditing_job) / [`report_image_auditing_bad_case`](CiService::report_image_auditing_bad_case) |
//! | 视频 / 直播审核 | [`create_video_auditing_job`](CiService::create_video_auditing_job) / [`describe_video_auditing_job`](CiService::describe_video_auditing_job) / [`create_live_auditing_job`](CiService::create_live_auditing_job) / [`cancel_live_auditing_job`](CiService::cancel_live_auditing_job) / [`describe_live_auditing_job`](CiService::describe_live_auditing_job) |
//! | 音频 / 文本审核 | [`create_audio_auditing_job`](CiService::create_audio_auditing_job) / [`describe_audio_auditing_job`](CiService::describe_audio_auditing_job) / [`audit_text`](CiService::audit_text) / [`create_text_auditing_job`](CiService::create_text_auditing_job) / [`describe_text_auditing_job`](CiService::describe_text_auditing_job) / [`report_text_auditing_bad_case`](CiService::report_text_auditing_bad_case) |
//! | 文档 / 网页审核 | [`create_document_auditing_job`](CiService::create_document_auditing_job) / [`describe_document_auditing_job`](CiService::describe_document_auditing_job) / [`create_webpage_auditing_job`](CiService::create_webpage_auditing_job) / [`describe_webpage_auditing_job`](CiService::describe_webpage_auditing_job) |
//! | 图片处理 | [`image_process`](CiService::image_process) / [`get_with_image_rule`](CiService::get_with_image_rule) / [`get_origin_image`](CiService::get_origin_image) / [`describe_image_info`](CiService::describe_image_info) / [`describe_image_ave`](CiService::describe_image_ave) / [`describe_image_exif`](CiService::describe_image_exif) / [`describe_image_aigc_metadata`](CiService::describe_image_aigc_metadata) / [`inspect_image`](CiService::inspect_image) / [`add_image_style`](CiService::add_image_style) / [`describe_image_styles`](CiService::describe_image_styles) / [`delete_image_style`](CiService::delete_image_style) |
//! | 极智压缩 / Guetzli | [`put_image_slim`](CiService::put_image_slim) / [`describe_image_slim`](CiService::describe_image_slim) / [`delete_image_slim`](CiService::delete_image_slim) / [`put_guetzli`](CiService::put_guetzli) / [`describe_guetzli`](CiService::describe_guetzli) / [`delete_guetzli`](CiService::delete_guetzli) |
//! | 图片异步处理 | [`create_pic_process_bucket`](CiService::create_pic_process_bucket) / [`describe_pic_process_buckets`](CiService::describe_pic_process_buckets) / [`delete_pic_process_bucket`](CiService::delete_pic_process_bucket) / [`create_pic_process_template`](CiService::create_pic_process_template) / [`update_pic_process_template`](CiService::update_pic_process_template) / [`create_pic_process_job`](CiService::create_pic_process_job) / [`create_image_inspect_job`](CiService::create_image_inspect_job) / [`describe_pic_process_queues`](CiService::describe_pic_process_queues) / [`update_pic_process_queue`](CiService::update_pic_process_queue) |
//! | 媒体处理服务 | [`create_media_bucket`](CiService::create_media_bucket) / [`describe_media_buckets`](CiService::describe_media_buckets) / [`delete_media_bucket`](CiService::delete_media_bucket) / [`describe_media_play_key`](CiService::describe_media_play_key) / [`update_media_play_key`](CiService::update_media_play_key) / [`describe_media_queues`](CiService::describe_media_queues) / [`update_media_queue`](CiService::update_media_queue) |
//! | 媒体同步处理 | [`describe_media_info`](CiService::describe_media_info) / [`describe_av_info`](CiService::describe_av_info) / [`describe_media_aigc_metadata`](CiService::describe_media_aigc_metadata) / [`get_private_m3u8`](CiService::get_private_m3u8) / [`modify_m3u8_token`](CiService::modify_m3u8_token) / [`sync_convert`](CiService::sync_convert) / [`get_play_list`](CiService::get_play_list) / [`get_snapshot`](CiService::get_snapshot) |
//! | 媒体转码任务 | [`create_media_transcode_job`](CiService::create_media_transcode_job) / [`describe_media_transcode_job`](CiService::describe_media_transcode_job) / [`create_media_info_job`](CiService::create_media_info_job) / [`describe_media_info_job`](CiService::describe_media_info_job) / [`create_generate_play_list_job`](CiService::create_generate_play_list_job) / [`describe_generate_play_list_job`](CiService::describe_generate_play_list_job) / [`create_media_segment_job`](CiService::create_media_segment_job) / [`describe_media_segment_job`](CiService::describe_media_segment_job) / [`create_media_dna_job`](CiService::create_media_dna_job) / [`describe_media_dna_job`](CiService::describe_media_dna_job) / [`create_media_stream_extract_job`](CiService::create_media_stream_extract_job) / [`describe_media_stream_extract_job`](CiService::describe_media_stream_extract_job) / [`create_media_transcode_template`](CiService::create_media_transcode_template) / [`update_media_transcode_template`](CiService::update_media_transcode_template) / [`describe_dna_dbs`](CiService::describe_dna_dbs) / [`describe_dna_db_files`](CiService::describe_dna_db_files) |
//! | 拼接 / 集锦 / 截帧 / 画质增强 | [`create_media_concat_job`](CiService::create_media_concat_job) / [`create_media_video_montage_job`](CiService::create_media_video_montage_job) / [`create_media_snapshot_job`](CiService::create_media_snapshot_job) / [`create_media_video_enhance_job`](CiService::create_media_video_enhance_job) / [`create_media_concat_template`](CiService::create_media_concat_template) / [`create_media_video_montage_template`](CiService::create_media_video_montage_template) / [`create_media_snapshot_template`](CiService::create_media_snapshot_template) / [`create_media_video_enhance_template`](CiService::create_media_video_enhance_template) |
//! | 水印 / 标签 / 质检 / 动图 | [`create_media_watermark_job`](CiService::create_media_watermark_job) / [`create_media_video_tag_job`](CiService::create_media_video_tag_job) / [`create_media_quality_estimate_job`](CiService::create_media_quality_estimate_job) / [`create_media_animation_job`](CiService::create_media_animation_job) / [`create_media_watermark_template`](CiService::create_media_watermark_template) / [`create_media_animation_template`](CiService::create_media_animation_template) |
//! | 数字水印 / 拆条 / 智能封面 / 合成 | [`create_media_digital_watermark_job`](CiService::create_media_digital_watermark_job) / [`create_media_extract_digital_watermark_job`](CiService::create_media_extract_digital_watermark_job) / [`create_media_split_video_parts_job`](CiService::create_media_split_video_parts_job) / [`create_media_smart_cover_job`](CiService::create_media_smart_cover_job) / [`create_media_video_synthesis_job`](CiService::create_media_video_synthesis_job) / [`create_media_smart_cover_template`](CiService::create_media_smart_cover_template) |
//! | AI 内容识别服务 | [`create_ai_bucket`](CiService::create_ai_bucket) / [`describe_ai_buckets`](CiService::describe_ai_buckets) / [`delete_ai_bucket`](CiService::delete_ai_bucket) / [`describe_ai_queues`](CiService::describe_ai_queues) / [`update_ai_queue`](CiService::update_ai_queue) |
//! | AI 同步处理 | [`ai_image_coloring`](CiService::ai_image_coloring) / [`ai_super_resolution`](CiService::ai_super_resolution) / [`ai_enhance_image`](CiService::ai_enhance_image) / [`ai_image_crop`](CiService::ai_image_crop) / [`ai_image_repair`](CiService::ai_image_repair) / [`ai_face_beauty`](CiService::ai_face_beauty) / [`ai_pic_matting`](CiService::ai_pic_matting) / [`goods_matting`](CiService::goods_matting) / [`ai_portrait_matting`](CiService::ai_portrait_matting) / [`image_target_rec`](CiService::image_target_rec) / [`detect_qrcode`](CiService::detect_qrcode) / [`generate_qrcode`](CiService::generate_qrcode) / [`detect_label`](CiService::detect_label) / [`assess_quality`](CiService::assess_quality) / [`detect_face`](CiService::detect_face) / [`face_effect`](CiService::face_effect) / [`ai_body_recognition`](CiService::ai_body_recognition) / [`detect_car`](CiService::detect_car) / [`detect_pet`](CiService::detect_pet) / [`ai_object_detect`](CiService::ai_object_detect) / [`ai_game_rec`](CiService::ai_game_rec) / [`create_image_search_bucket`](CiService::create_image_search_bucket) / [`add_search_image`](CiService::add_search_image) / [`search_image`](CiService::search_image) / [`delete_search_image`](CiService::delete_search_image) / [`ocr`](CiService::ocr) / [`id_card_ocr`](CiService::id_card_ocr) / [`ai_license_rec`](CiService::ai_license_rec) / [`ai_image_analysis`](CiService::ai_image_analysis) / [`ai_media_analysis`](CiService::ai_media_analysis) |
//! | AI OCR 异步 | [`create_image_ocr_job`](CiService::create_image_ocr_job) / [`create_image_ocr_template`](CiService::create_image_ocr_template) / [`update_image_ocr_template`](CiService::update_image_ocr_template) / [`create_image_license_rec_job`](CiService::create_image_license_rec_job) |
//! | AI 视频目标检测 / 人像抠图 | [`create_video_target_rec_job`](CiService::create_video_target_rec_job) / [`create_video_target_rec_template`](CiService::create_video_target_rec_template) / [`update_video_target_rec_template`](CiService::update_video_target_rec_template) / [`create_segment_video_body_job`](CiService::create_segment_video_body_job) |
//! | 文档处理服务 | [`create_doc_bucket`](CiService::create_doc_bucket) / [`describe_doc_buckets`](CiService::describe_doc_buckets) / [`delete_doc_bucket`](CiService::delete_doc_bucket) / [`describe_doc_queues`](CiService::describe_doc_queues) / [`update_doc_queue`](CiService::update_doc_queue) |
//! | 文档同步预览 | [`doc_preview`](CiService::doc_preview) / [`doc_preview_html`](CiService::doc_preview_html) / [`get_doc_preview_url`](CiService::get_doc_preview_url) / [`describe_doc_info`](CiService::describe_doc_info) / [`describe_doc_aigc_metadata`](CiService::describe_doc_aigc_metadata) |
//! | 文档异步任务 | [`create_doc_process_job`](CiService::create_doc_process_job) / [`describe_doc_process_job`](CiService::describe_doc_process_job) / [`describe_doc_process_jobs`](CiService::describe_doc_process_jobs) / [`create_doc_aigc_metadata_job`](CiService::create_doc_aigc_metadata_job) |
//! | 文件处理服务 | [`create_file_bucket`](CiService::create_file_bucket) / [`describe_file_buckets`](CiService::describe_file_buckets) / [`delete_file_bucket`](CiService::delete_file_bucket) / [`describe_file_queues`](CiService::describe_file_queues) / [`update_file_queue`](CiService::update_file_queue) |
//! | 文件同步处理 | [`describe_file_hash`](CiService::describe_file_hash) / [`zip_preview`](CiService::zip_preview) |
//! | 文件异步任务 | [`create_file_hash_code_job`](CiService::create_file_hash_code_job) / [`create_file_uncompress_job`](CiService::create_file_uncompress_job) / [`create_file_compress_job`](CiService::create_file_compress_job) / [`describe_file_process_job`](CiService::describe_file_process_job) |
//! | 智能语音服务 | [`create_asr_bucket`](CiService::create_asr_bucket) / [`describe_asr_buckets`](CiService::describe_asr_buckets) / [`delete_asr_bucket`](CiService::delete_asr_bucket) / [`describe_asr_queues`](CiService::describe_asr_queues) / [`update_asr_queue`](CiService::update_asr_queue) |
//! | 智能检索 MetaInsight | [`create_dataset`](CiService::create_dataset) / [`describe_dataset`](CiService::describe_dataset) / [`describe_datasets`](CiService::describe_datasets) / [`update_dataset`](CiService::update_dataset) / [`delete_dataset`](CiService::delete_dataset) / [`create_dataset_binding`](CiService::create_dataset_binding) / [`describe_dataset_binding`](CiService::describe_dataset_binding) / [`describe_dataset_bindings`](CiService::describe_dataset_bindings) / [`delete_dataset_binding`](CiService::delete_dataset_binding) / [`create_file_meta_index`](CiService::create_file_meta_index) / [`update_file_meta_index`](CiService::update_file_meta_index) / [`describe_file_meta_index`](CiService::describe_file_meta_index) / [`delete_file_meta_index`](CiService::delete_file_meta_index) / [`dataset_simple_query`](CiService::dataset_simple_query) / [`dataset_face_search`](CiService::dataset_face_search) / [`dataset_search_image`](CiService::dataset_search_image) / [`dataset_hybrid_search`](CiService::dataset_hybrid_search) / [`create_dataset_export`](CiService::create_dataset_export) / [`describe_dataset_export`](CiService::describe_dataset_export) / [`list_dataset_export`](CiService::list_dataset_export) / [`cancel_dataset_export`](CiService::cancel_dataset_export) / [`get_ai_media_info`](CiService::get_ai_media_info) / [`media_face_search`](CiService::media_face_search) / [`media_face_clip_search`](CiService::media_face_clip_search) |
//! | 人声分离 | [`create_voice_separate_job`](CiService::create_voice_separate_job) / [`describe_voice_separate_job`](CiService::describe_voice_separate_job) / [`create_voice_separate_template`](CiService::create_voice_separate_template) / [`update_voice_separate_template`](CiService::update_voice_separate_template) |
//! | 音频降噪 | [`create_noise_reduction_job`](CiService::create_noise_reduction_job) / [`describe_noise_reduction_job`](CiService::describe_noise_reduction_job) / [`create_noise_reduction_template`](CiService::create_noise_reduction_template) / [`update_noise_reduction_template`](CiService::update_noise_reduction_template) |
//! | 语音合成 | [`create_tts_job`](CiService::create_tts_job) / [`describe_tts_job`](CiService::describe_tts_job) / [`create_tts_template`](CiService::create_tts_template) / [`update_tts_template`](CiService::update_tts_template) |
//! | 语音识别 | [`create_speech_recognition_job`](CiService::create_speech_recognition_job) / [`describe_speech_recognition_job`](CiService::describe_speech_recognition_job) / [`create_speech_recognition_template`](CiService::create_speech_recognition_template) / [`update_speech_recognition_template`](CiService::update_speech_recognition_template) |
//!
//! # 回调类型索引
//!
//! 业务侧接收 CI 回调时，按模态选用下列类型反序列化（详见各子模块「回调结构」小节）：
//!
//! | 模态 | Simple | Detail / 固定结构 |
//! |------|--------|-------------------|
//! | 图片 | [`ImageAuditingSimpleCallback`] | [`ImageAuditingDetailCallback`] |
//! | 视频 | [`VideoAuditingSimpleCallback`] | [`VideoAuditingDetailCallback`] |
//! | 直播 | [`LiveAuditingSimpleCallback`] | [`LiveAuditingDetailCallback`] |
//! | 音频 | [`AudioAuditingSimpleCallback`] | [`AudioAuditingDetailCallback`] |
//! | 文本 | [`TextAuditingSimpleCallback`] | [`TextAuditingDetailCallback`] |
//! | 文档 | — | [`DocumentAuditingCallback`] |
//! | 网页 | — | [`WebpageAuditingCallback`] |
//! | 媒体工作流 | — | [`MediaWorkflowCallback`]（XML） |
//! | 图片异步处理 | — | [`PicProcessJobCallback`] / [`ImageInspectJobCallback`] |
//! | 媒体转码 | — | [`MediaTranscodeJobCallback`] / [`MediaInfoJobCallback`] / [`MediaSegmentJobCallback`] / [`MediaStreamExtractJobCallback`] |
//! | 拼接 / 集锦 / 截帧 / 画质增强 | — | [`MediaConcatJobCallback`] / [`MediaVideoMontageJobCallback`] / [`MediaSnapshotJobCallback`] / [`MediaVideoEnhanceJobCallback`] |
//! | 水印 / 标签 / 质检 / 动图 | — | [`MediaWatermarkJobCallback`] / [`MediaVideoTagJobCallback`] / [`MediaQualityEstimateJobCallback`] / [`MediaAnimationJobCallback`] |
//! | 数字水印 / 拆条 / 智能封面 / 合成 | — | [`MediaDigitalWatermarkJobCallback`] / [`MediaExtractDigitalWatermarkJobCallback`] / [`MediaSplitVideoPartsJobCallback`] / [`MediaSmartCoverJobCallback`] / [`MediaVideoSynthesisJobCallback`] |
//! | AI OCR / 卡证 | — | [`ImageOcrJobCallback`] / [`ImageLicenseRecJobCallback`] |
//! | AI 视频目标检测 / 人像抠图 | — | [`VideoTargetRecJobCallback`] / [`SegmentVideoBodyJobCallback`] |
//! | 文档转码 | — | [`DocProcessJobCallback`] |
//! | 文件处理 | — | [`FileHashCodeJobCallback`] / [`FileUncompressJobCallback`] / [`FileCompressJobCallback`] |
//! | 智能语音 | — | [`VoiceSeparateJobCallback`] / [`NoiseReductionJobCallback`] / [`TtsJobCallback`] / [`SpeechRecognitionJobCallback`] |
//!
//! 图片 / 视频 / 直播 / 音频 / 文本通过 `Conf.CallbackVersion`（请求头
//! `X-Ci-Content-Version`）区分 Simple / Detail；文档与网页无该字段，回调形态固定。
//!
//! # 简单用法
//!
//! ```no_run
//! use tencent_cloud_cos::ci::{AuditTextInput, AuditTextRequest};
//! use tencent_cloud_common::Credential;
//! use tencent_cloud_cos::{BaseUrl, CosClient, Region};
//!
//! # async fn example() -> tencent_cloud_cos::CosResult<()> {
//! let client = CosClient::builder()
//!     .credential(
//!         Credential::builder()
//!             .secret_id("AKIDxxxxxxxx")
//!             .secret_key("xxxxxxxx")
//!             .build(),
//!     )
//!     .base_url(BaseUrl::from_bucket_info(
//!         "examplebucket-1250000000",
//!         Region::Shanghai,
//!         true,
//!     )?)
//!     .build()?;
//!
//! // 文本同步审核（Content 为 Base64）
//! let req = AuditTextRequest::builder()
//!     .input(AuditTextInput::builder().content("aGVsbG8=").build())
//!     .build();
//! let resp = client.ci().audit_text(req).await?;
//! println!("state = {:?}", resp.data.jobs_detail.state);
//! # Ok(())
//! # }
//! ```
//!
//! 官方文档：<https://cloud.tencent.com/document/product/460>

mod ai;
mod asr;
mod audio_auditing;
mod doc;
mod document_auditing;
mod file;
mod image;
mod image_auditing;
mod inventory_trigger;
mod job;
mod live_auditing;
mod media;
mod metainsight;
mod service;
mod shared;
mod template;
mod text_auditing;
mod types;
mod validate;
mod video_auditing;
mod webpage_auditing;
mod workflow;
mod xml_map;

pub use ai::*;
pub use asr::*;
pub use audio_auditing::*;
pub use doc::*;
pub use document_auditing::*;
pub use file::*;
pub use image::*;
pub use image_auditing::*;
pub use inventory_trigger::*;
pub use job::*;
pub use live_auditing::*;
pub use media::*;
pub use metainsight::*;
pub use service::*;
pub use shared::*;
pub use template::*;
pub use text_auditing::*;
pub use types::*;
pub use video_auditing::*;
pub use webpage_auditing::*;
pub use workflow::*;
pub use xml_map::XmlNameMap;

use super::CosClient;

/// 数据万象（CI）服务
///
/// 通过 `client.ci()` 获取。
pub struct CiService<'a> {
    pub(crate) client: &'a CosClient,
}
