//! 数据万象（CI）服务
//!
//! Host 为 `{bucket}.ci.{region}.myqcloud.com`，由 [`BaseUrl::from_bucket_info`](crate::BaseUrl::from_bucket_info)
//! 自动配置 `ci_url`。通过 [`CosClient::ci`](crate::CosClient::ci) 调用。
//!
//! # 能力清单
//!
//! | 类别 | 方法 |
//! |------|------|
//! | 病毒检测 | [`create_virus_job`](CiService::create_virus_job) / [`describe_virus_job`](CiService::describe_virus_job) |
//! | 媒体工作流 | [`create_media_workflow`](CiService::create_media_workflow) / [`describe_media_workflows`](CiService::describe_media_workflows) / [`update_media_workflow`](CiService::update_media_workflow) / [`delete_media_workflow`](CiService::delete_media_workflow) / [`pause_media_workflow`](CiService::pause_media_workflow) / [`active_media_workflow`](CiService::active_media_workflow) / [`trigger_media_workflow`](CiService::trigger_media_workflow) / [`describe_media_workflow_execution`](CiService::describe_media_workflow_execution) / [`describe_media_workflow_executions`](CiService::describe_media_workflow_executions) |
//! | 媒体任务 / 模板 | [`describe_media_job`](CiService::describe_media_job) / [`describe_media_jobs`](CiService::describe_media_jobs) / [`cancel_media_job`](CiService::cancel_media_job) / [`describe_media_templates`](CiService::describe_media_templates) / [`delete_media_template`](CiService::delete_media_template) |
//! | 清单触发 | [`create_inventory_trigger_job`](CiService::create_inventory_trigger_job) / [`describe_inventory_trigger_job`](CiService::describe_inventory_trigger_job) / [`describe_inventory_trigger_jobs`](CiService::describe_inventory_trigger_jobs) / [`cancel_inventory_trigger_job`](CiService::cancel_inventory_trigger_job) |
//! | 图片审核 | [`audit_image`](CiService::audit_image) / [`audit_images`](CiService::audit_images) / [`describe_image_auditing_job`](CiService::describe_image_auditing_job) / [`report_image_auditing_bad_case`](CiService::report_image_auditing_bad_case) |
//! | 视频 / 直播审核 | [`create_video_auditing_job`](CiService::create_video_auditing_job) / [`describe_video_auditing_job`](CiService::describe_video_auditing_job) / [`create_live_auditing_job`](CiService::create_live_auditing_job) / [`cancel_live_auditing_job`](CiService::cancel_live_auditing_job) / [`describe_live_auditing_job`](CiService::describe_live_auditing_job) |
//! | 音频 / 文本审核 | [`create_audio_auditing_job`](CiService::create_audio_auditing_job) / [`describe_audio_auditing_job`](CiService::describe_audio_auditing_job) / [`audit_text`](CiService::audit_text) / [`create_text_auditing_job`](CiService::create_text_auditing_job) / [`describe_text_auditing_job`](CiService::describe_text_auditing_job) / [`report_text_auditing_bad_case`](CiService::report_text_auditing_bad_case) |
//! | 文档 / 网页审核 | [`create_document_auditing_job`](CiService::create_document_auditing_job) / [`describe_document_auditing_job`](CiService::describe_document_auditing_job) / [`create_webpage_auditing_job`](CiService::create_webpage_auditing_job) / [`describe_webpage_auditing_job`](CiService::describe_webpage_auditing_job) |
//! | 图片处理 | [`image_process`](CiService::image_process) / [`get_with_image_rule`](CiService::get_with_image_rule) / [`get_origin_image`](CiService::get_origin_image) / [`describe_image_info`](CiService::describe_image_info) / [`describe_image_ave`](CiService::describe_image_ave) / [`describe_image_exif`](CiService::describe_image_exif) / [`inspect_image`](CiService::inspect_image) / [`add_image_style`](CiService::add_image_style) / [`describe_image_styles`](CiService::describe_image_styles) / [`delete_image_style`](CiService::delete_image_style) |
//! | 极智压缩 / Guetzli | [`put_image_slim`](CiService::put_image_slim) / [`describe_image_slim`](CiService::describe_image_slim) / [`delete_image_slim`](CiService::delete_image_slim) / [`put_guetzli`](CiService::put_guetzli) / [`describe_guetzli`](CiService::describe_guetzli) / [`delete_guetzli`](CiService::delete_guetzli) |
//! | 图片异步处理 | [`create_pic_process_bucket`](CiService::create_pic_process_bucket) / [`describe_pic_process_buckets`](CiService::describe_pic_process_buckets) / [`delete_pic_process_bucket`](CiService::delete_pic_process_bucket) / [`create_pic_process_template`](CiService::create_pic_process_template) / [`update_pic_process_template`](CiService::update_pic_process_template) / [`create_pic_process_job`](CiService::create_pic_process_job) / [`create_image_inspect_job`](CiService::create_image_inspect_job) / [`describe_pic_process_queues`](CiService::describe_pic_process_queues) / [`update_pic_process_queue`](CiService::update_pic_process_queue) |
//! | 媒体处理服务 | [`create_media_bucket`](CiService::create_media_bucket) / [`describe_media_buckets`](CiService::describe_media_buckets) / [`delete_media_bucket`](CiService::delete_media_bucket) / [`describe_media_play_key`](CiService::describe_media_play_key) / [`update_media_play_key`](CiService::update_media_play_key) / [`describe_media_queues`](CiService::describe_media_queues) / [`update_media_queue`](CiService::update_media_queue) |
//! | 媒体同步处理 | [`describe_media_info`](CiService::describe_media_info) / [`describe_av_info`](CiService::describe_av_info) / [`describe_media_aigc_metadata`](CiService::describe_media_aigc_metadata) / [`get_private_m3u8`](CiService::get_private_m3u8) / [`sync_convert`](CiService::sync_convert) / [`get_play_list`](CiService::get_play_list) / [`get_snapshot`](CiService::get_snapshot) |
//! | 媒体转码任务 | [`create_media_transcode_job`](CiService::create_media_transcode_job) / [`create_media_info_job`](CiService::create_media_info_job) / [`create_generate_play_list_job`](CiService::create_generate_play_list_job) / [`create_media_segment_job`](CiService::create_media_segment_job) / [`create_media_dna_job`](CiService::create_media_dna_job) / [`create_media_transcode_template`](CiService::create_media_transcode_template) / [`update_media_transcode_template`](CiService::update_media_transcode_template) / [`describe_dna_dbs`](CiService::describe_dna_dbs) / [`describe_dna_db_files`](CiService::describe_dna_db_files) |
//! | 拼接 / 集锦 / 截帧 / 画质增强 | [`create_media_concat_job`](CiService::create_media_concat_job) / [`create_media_video_montage_job`](CiService::create_media_video_montage_job) / [`create_media_snapshot_job`](CiService::create_media_snapshot_job) / [`create_media_video_enhance_job`](CiService::create_media_video_enhance_job) / [`create_media_concat_template`](CiService::create_media_concat_template) / [`create_media_video_montage_template`](CiService::create_media_video_montage_template) / [`create_media_snapshot_template`](CiService::create_media_snapshot_template) / [`create_media_video_enhance_template`](CiService::create_media_video_enhance_template) |
//! | 水印 / 标签 / 质检 / 动图 | [`create_media_watermark_job`](CiService::create_media_watermark_job) / [`create_media_video_tag_job`](CiService::create_media_video_tag_job) / [`create_media_quality_estimate_job`](CiService::create_media_quality_estimate_job) / [`create_media_animation_job`](CiService::create_media_animation_job) / [`create_media_watermark_template`](CiService::create_media_watermark_template) / [`create_media_animation_template`](CiService::create_media_animation_template) |
//! | 数字水印 / 拆条 / 智能封面 / 合成 | [`create_media_digital_watermark_job`](CiService::create_media_digital_watermark_job) / [`create_media_extract_digital_watermark_job`](CiService::create_media_extract_digital_watermark_job) / [`create_media_split_video_parts_job`](CiService::create_media_split_video_parts_job) / [`create_media_smart_cover_job`](CiService::create_media_smart_cover_job) / [`create_media_video_synthesis_job`](CiService::create_media_video_synthesis_job) / [`create_media_smart_cover_template`](CiService::create_media_smart_cover_template) |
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
//! | 媒体转码 | — | [`MediaTranscodeJobCallback`] / [`MediaInfoJobCallback`] / [`MediaSegmentJobCallback`] |
//! | 拼接 / 集锦 / 截帧 / 画质增强 | — | [`MediaConcatJobCallback`] / [`MediaVideoMontageJobCallback`] / [`MediaSnapshotJobCallback`] / [`MediaVideoEnhanceJobCallback`] |
//! | 水印 / 标签 / 质检 / 动图 | — | [`MediaWatermarkJobCallback`] / [`MediaVideoTagJobCallback`] / [`MediaQualityEstimateJobCallback`] / [`MediaAnimationJobCallback`] |
//! | 数字水印 / 拆条 / 智能封面 / 合成 | — | [`MediaDigitalWatermarkJobCallback`] / [`MediaExtractDigitalWatermarkJobCallback`] / [`MediaSplitVideoPartsJobCallback`] / [`MediaSmartCoverJobCallback`] / [`MediaVideoSynthesisJobCallback`] |
//!
//! 图片 / 视频 / 直播 / 音频 / 文本通过 `Conf.CallbackVersion`（请求头
//! `X-Ci-Content-Version`）区分 Simple / Detail；文档与网页无该字段，回调形态固定。
//!
//! # 简单用法
//!
//! ```no_run
//! use tencent_cloud_common::Credential;
//! use tencent_cloud_cos::ci::{AuditTextInput, AuditTextRequest};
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
//!     ))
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

mod audio_auditing;
mod document_auditing;
mod image;
mod image_auditing;
mod inventory_trigger;
mod job;
mod live_auditing;
mod media;
mod shared;
mod template;
mod text_auditing;
mod types;
mod validate;
mod video_auditing;
mod webpage_auditing;
mod workflow;
mod xml_map;

pub use audio_auditing::*;
pub use document_auditing::*;
pub use image::*;
pub use image_auditing::*;
pub use inventory_trigger::*;
pub use job::*;
pub use live_auditing::*;
pub use media::*;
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
