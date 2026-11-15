//! 媒体处理异步任务 / DNA 库 API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosError, CosRequest, CosResponse, CosResult, RequestParts, ensure_non_empty_str};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 异步任务
    // -----------------------------------------------------------------------

    /// 提交音视频转码任务（Tag=`Transcode`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119461>
    ///
    /// 闲时转码：设置 `Operation.FreeTranscode=true`（见
    /// <https://cloud.tencent.com/document/product/436/119476>）。
    /// 极速高清：传入极速高清模板 ID（见
    /// <https://cloud.tencent.com/document/product/436/119471>）。
    pub async fn create_media_transcode_job(
        &self,
        req: CreateMediaTranscodeJobRequest,
    ) -> CosResult<CosResponse<CreateMediaTranscodeJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.transcode.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.Transcode is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交获取媒体信息任务（Tag=`MediaInfo`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115305>
    pub async fn create_media_info_job(
        &self,
        req: CreateMediaInfoJobRequest,
    ) -> CosResult<CosResponse<CreateMediaInfoJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        self.post_jobs(req).await
    }

    /// 生成边转边播播放列表（Tag=`GeneratePlayList`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119468>
    pub async fn create_generate_play_list_job(
        &self,
        req: CreateGeneratePlayListJobRequest,
    ) -> CosResult<CosResponse<CreateGeneratePlayListJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(
            req.operation.output.object.as_deref().unwrap_or(""),
            "Operation.Output.Object",
        )?;
        self.post_jobs(req).await
    }

    /// 提交转封装 / 分段任务（Tag=`Segment`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120954>
    pub async fn create_media_segment_job(
        &self,
        req: CreateMediaSegmentJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSegmentJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .segment
            .format
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req
                .operation
                .segment
                .duration
                .as_ref()
                .is_none_or(|s| s.is_empty())
            && req.operation.segment.aigc_metadata.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Segment.Format, Duration or AIGCMetadata is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交视频 DNA 任务（Tag=`DNA`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115311>
    pub async fn create_media_dna_job(
        &self,
        req: CreateMediaDnaJobRequest,
    ) -> CosResult<CosResponse<CreateMediaDnaJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(&req.operation.dna_config.rule_type, "DnaConfig.RuleType")?;
        ensure_non_empty_str(&req.operation.dna_config.dna_db_id, "DnaConfig.DnaDbId")?;
        self.post_jobs(req).await
    }

    /// 提交音视频拼接任务（Tag=`Concat`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120959>
    pub async fn create_media_concat_job(
        &self,
        req: CreateMediaConcatJobRequest,
    ) -> CosResult<CosResponse<CreateMediaConcatJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.concat_template.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.ConcatTemplate is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交精彩集锦任务（Tag=`VideoMontage`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120964>
    pub async fn create_media_video_montage_job(
        &self,
        req: CreateMediaVideoMontageJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoMontageJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        let has_object = req.input.object.as_ref().is_some_and(|s| !s.is_empty());
        let has_url = req.input.url.as_ref().is_some_and(|s| !s.is_empty());
        if !has_object && !has_url {
            return Err(CosError::InvalidParameter(
                "Input.Object or Input.Url is required".into(),
            ));
        }
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.video_montage.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.VideoMontage is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交截帧任务（Tag=`Snapshot`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121036>
    pub async fn create_media_snapshot_job(
        &self,
        req: CreateMediaSnapshotJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSnapshotJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.snapshot.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.Snapshot is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交画质增强任务（Tag=`VideoEnhance`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115918>
    pub async fn create_media_video_enhance_job(
        &self,
        req: CreateMediaVideoEnhanceJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoEnhanceJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.video_enhance.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.VideoEnhance is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交明水印任务（Tag=`Watermark`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115919>
    pub async fn create_media_watermark_job(
        &self,
        req: CreateMediaWatermarkJobRequest,
    ) -> CosResult<CosResponse<CreateMediaWatermarkJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req.operation.watermark_template_id.is_empty() && req.operation.watermark.is_empty() {
            return Err(CosError::InvalidParameter(
                "Operation.WatermarkTemplateId or Operation.Watermark is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交视频标签任务（Tag=`VideoTag`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115920>
    pub async fn create_media_video_tag_job(
        &self,
        req: CreateMediaVideoTagJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoTagJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(&req.operation.video_tag.scenario, "VideoTag.Scenario")?;
        self.post_jobs(req).await
    }

    /// 提交视频质量分析任务（Tag=`QualityEstimate`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115922>
    pub async fn create_media_quality_estimate_job(
        &self,
        req: CreateMediaQualityEstimateJobRequest,
    ) -> CosResult<CosResponse<CreateMediaQualityEstimateJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        self.post_jobs(req).await
    }

    /// 提交动图任务（Tag=`Animation`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/116104>
    pub async fn create_media_animation_job(
        &self,
        req: CreateMediaAnimationJobRequest,
    ) -> CosResult<CosResponse<CreateMediaAnimationJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.animation.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.Animation is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交添加数字水印任务（Tag=`DigitalWatermark`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115938>
    pub async fn create_media_digital_watermark_job(
        &self,
        req: CreateMediaDigitalWatermarkJobRequest,
    ) -> CosResult<CosResponse<CreateMediaDigitalWatermarkJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &req.operation.digital_watermark.message,
            "DigitalWatermark.Message",
        )?;
        if req
            .operation
            .digital_watermark
            .r#type
            .as_ref()
            .is_none_or(|s| s.is_empty())
        {
            return Err(CosError::InvalidParameter(
                "DigitalWatermark.Type is required".into(),
            ));
        }
        if req
            .operation
            .digital_watermark
            .version
            .as_ref()
            .is_none_or(|s| s.is_empty())
        {
            return Err(CosError::InvalidParameter(
                "DigitalWatermark.Version is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交提取数字水印任务（Tag=`ExtractDigitalWatermark`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115943>
    pub async fn create_media_extract_digital_watermark_job(
        &self,
        req: CreateMediaExtractDigitalWatermarkJobRequest,
    ) -> CosResult<CosResponse<CreateMediaExtractDigitalWatermarkJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &req.operation.extract_digital_watermark.r#type,
            "ExtractDigitalWatermark.Type",
        )?;
        ensure_non_empty_str(
            &req.operation.extract_digital_watermark.version,
            "ExtractDigitalWatermark.Version",
        )?;
        self.post_jobs(req).await
    }

    /// 提交视频拆条任务（Tag=`SplitVideoParts`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115933>
    pub async fn create_media_split_video_parts_job(
        &self,
        req: CreateMediaSplitVideoPartsJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSplitVideoPartsJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &req.operation.split_video_parts.mode,
            "SplitVideoParts.Mode",
        )?;
        self.post_jobs(req).await
    }

    /// 提交智能封面任务（Tag=`SmartCover`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115944>
    pub async fn create_media_smart_cover_job(
        &self,
        req: CreateMediaSmartCoverJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSmartCoverJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.smart_cover.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.SmartCover is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交视频合成任务（Tag=`VideoSynthesis`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115924>
    pub async fn create_media_video_synthesis_job(
        &self,
        req: CreateMediaVideoSynthesisJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoSynthesisJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        if req.operation.video_synthesis.splice_info.is_empty() {
            return Err(CosError::InvalidParameter(
                "Operation.VideoSynthesis.SpliceInfo is required".into(),
            ));
        }
        if req
            .operation
            .transcode_template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.transcode.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TranscodeTemplateId or Operation.Transcode is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    // -----------------------------------------------------------------------
    // DNA 库
    // -----------------------------------------------------------------------

    /// 查询 DNA 库列表（`GET /dnadb`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115313>
    pub async fn describe_dna_dbs(
        &self,
        opt: Option<DescribeDnaDbsOptions>,
    ) -> CosResult<CosResponse<DescribeDnaDbsResult>> {
        let url = self.client.make_ci_url("dnadb")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 查询 DNA 库文件列表（`GET /dnadb_files`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115312>
    pub async fn describe_dna_db_files(
        &self,
        opt: DescribeDnaDbFilesOptions,
    ) -> CosResult<CosResponse<DescribeDnaDbFilesResult>> {
        ensure_non_empty_str(&opt.dna_db_id, "dnaDbId")?;
        let url = self.client.make_ci_url("dnadb_files")?;
        let parts = RequestParts::from_options(Some(&opt))?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 类型化查询（完整 Operation）
    // -----------------------------------------------------------------------

    /// 查询转码任务（类型化 [`MediaTranscodeJobDetail`]）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120621>
    pub async fn describe_media_transcode_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaTranscodeJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询 MediaInfo 任务（类型化 [`MediaInfoJobDetail`]）
    pub async fn describe_media_info_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaInfoJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询 GeneratePlayList 任务（类型化 [`GeneratePlayListJobDetail`]）
    pub async fn describe_generate_play_list_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeGeneratePlayListJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询 Segment 任务（类型化 [`MediaSegmentJobDetail`]）
    pub async fn describe_media_segment_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaSegmentJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询 DNA 任务（类型化 [`MediaDnaJobDetail`]）
    pub async fn describe_media_dna_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaDnaJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询拼接任务（类型化 [`MediaConcatJobDetail`]）
    pub async fn describe_media_concat_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaConcatJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询精彩集锦任务（类型化 [`MediaVideoMontageJobDetail`]）
    pub async fn describe_media_video_montage_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaVideoMontageJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询截帧任务（类型化 [`MediaSnapshotJobDetail`]）
    pub async fn describe_media_snapshot_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaSnapshotJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询画质增强任务（类型化 [`MediaVideoEnhanceJobDetail`]）
    pub async fn describe_media_video_enhance_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaVideoEnhanceJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询水印任务（类型化 [`MediaWatermarkJobDetail`]）
    pub async fn describe_media_watermark_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaWatermarkJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询视频标签任务（类型化 [`MediaVideoTagJobDetail`]）
    pub async fn describe_media_video_tag_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaVideoTagJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询视频质检任务（类型化 [`MediaQualityEstimateJobDetail`]）
    pub async fn describe_media_quality_estimate_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaQualityEstimateJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询动图任务（类型化 [`MediaAnimationJobDetail`]）
    pub async fn describe_media_animation_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaAnimationJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询嵌入数字水印任务（类型化 [`MediaDigitalWatermarkJobDetail`]）
    pub async fn describe_media_digital_watermark_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaDigitalWatermarkJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询提取数字水印任务（类型化 [`MediaExtractDigitalWatermarkJobDetail`]）
    pub async fn describe_media_extract_digital_watermark_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaExtractDigitalWatermarkJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询拆条任务（类型化 [`MediaSplitVideoPartsJobDetail`]）
    pub async fn describe_media_split_video_parts_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaSplitVideoPartsJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询智能封面任务（类型化 [`MediaSmartCoverJobDetail`]）
    pub async fn describe_media_smart_cover_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaSmartCoverJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询视频合成任务（类型化 [`MediaVideoSynthesisJobDetail`]）
    pub async fn describe_media_video_synthesis_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaVideoSynthesisJobResult>> {
        self.describe_media_job_as(job_ids).await
    }
}
