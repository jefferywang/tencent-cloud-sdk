//! 媒体处理异步任务 / DNA 库 API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosRequest, CosResponse, CosResult, RequestParts, Validate};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 异步任务
    // -----------------------------------------------------------------------

    /// 提交音视频转码任务（Tag=`Transcode`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/119461>
    /// - CI：<https://cloud.tencent.com/document/product/460/84790>
    /// - 回调：COS <https://cloud.tencent.com/document/product/436/119462> · CI <https://cloud.tencent.com/document/product/460/84947>
    ///
    /// 闲时转码：设置 `Operation.FreeTranscode=true`
    /// （COS <https://cloud.tencent.com/document/product/436/119476> ·
    /// CI <https://cloud.tencent.com/document/product/460/87779>）。
    /// 极速高清：传入极速高清模板 ID
    /// （COS <https://cloud.tencent.com/document/product/436/119471> ·
    /// CI <https://cloud.tencent.com/document/product/460/84777>；
    /// 回调 CI <https://cloud.tencent.com/document/product/460/84812>）。
    pub async fn create_media_transcode_job(
        &self,
        req: CreateMediaTranscodeJobRequest,
    ) -> CosResult<CosResponse<CreateMediaTranscodeJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交获取媒体信息任务（Tag=`MediaInfo`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115305>
    /// - CI：<https://cloud.tencent.com/document/product/460/84776>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84811>
    pub async fn create_media_info_job(
        &self,
        req: CreateMediaInfoJobRequest,
    ) -> CosResult<CosResponse<CreateMediaInfoJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 生成边转边播播放列表（Tag=`GeneratePlayList`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/119468>
    /// - CI：<https://cloud.tencent.com/document/product/460/106683>
    pub async fn create_generate_play_list_job(
        &self,
        req: CreateGeneratePlayListJobRequest,
    ) -> CosResult<CosResponse<CreateGeneratePlayListJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交转封装 / 分段任务（Tag=`Segment`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/120954>
    /// - CI：<https://cloud.tencent.com/document/product/460/84789>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84946>
    pub async fn create_media_segment_job(
        &self,
        req: CreateMediaSegmentJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSegmentJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交视频 DNA 任务（Tag=`DNA`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115311>
    /// - CI：<https://cloud.tencent.com/document/product/460/96115>
    pub async fn create_media_dna_job(
        &self,
        req: CreateMediaDnaJobRequest,
    ) -> CosResult<CosResponse<CreateMediaDnaJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交音视频拼接任务（Tag=`Concat`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/120959>
    /// - CI：<https://cloud.tencent.com/document/product/460/84788>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84945>
    pub async fn create_media_concat_job(
        &self,
        req: CreateMediaConcatJobRequest,
    ) -> CosResult<CosResponse<CreateMediaConcatJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交流分离任务（Tag=`StreamExtract`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/120956>
    /// - CI：<https://cloud.tencent.com/document/product/460/84787>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84822>
    pub async fn create_media_stream_extract_job(
        &self,
        req: CreateMediaStreamExtractJobRequest,
    ) -> CosResult<CosResponse<CreateMediaStreamExtractJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交精彩集锦任务（Tag=`VideoMontage`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/120964>
    /// - CI：<https://cloud.tencent.com/document/product/460/84778>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84813>
    pub async fn create_media_video_montage_job(
        &self,
        req: CreateMediaVideoMontageJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoMontageJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交截帧任务（Tag=`Snapshot`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121036>
    /// - CI：<https://cloud.tencent.com/document/product/460/84780>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84815>
    pub async fn create_media_snapshot_job(
        &self,
        req: CreateMediaSnapshotJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSnapshotJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交画质增强任务（Tag=`VideoEnhance`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115918>
    /// - CI：<https://cloud.tencent.com/document/product/460/84775>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84810>
    pub async fn create_media_video_enhance_job(
        &self,
        req: CreateMediaVideoEnhanceJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoEnhanceJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交明水印任务（Tag=`Watermark`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115919>
    /// - CI：<https://cloud.tencent.com/document/product/460/84781>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84816>
    pub async fn create_media_watermark_job(
        &self,
        req: CreateMediaWatermarkJobRequest,
    ) -> CosResult<CosResponse<CreateMediaWatermarkJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交视频标签任务（Tag=`VideoTag`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115920>
    /// - CI：<https://cloud.tencent.com/document/product/460/84779>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84814>
    pub async fn create_media_video_tag_job(
        &self,
        req: CreateMediaVideoTagJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoTagJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交视频质量分析任务（Tag=`QualityEstimate`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115922>
    /// - CI：<https://cloud.tencent.com/document/product/460/84783>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84818>
    pub async fn create_media_quality_estimate_job(
        &self,
        req: CreateMediaQualityEstimateJobRequest,
    ) -> CosResult<CosResponse<CreateMediaQualityEstimateJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交动图任务（Tag=`Animation`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/116104>
    /// - CI：<https://cloud.tencent.com/document/product/460/84784>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84819>
    pub async fn create_media_animation_job(
        &self,
        req: CreateMediaAnimationJobRequest,
    ) -> CosResult<CosResponse<CreateMediaAnimationJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交添加数字水印任务（Tag=`DigitalWatermark`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115938>
    /// - CI：<https://cloud.tencent.com/document/product/460/84785>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84820>
    pub async fn create_media_digital_watermark_job(
        &self,
        req: CreateMediaDigitalWatermarkJobRequest,
    ) -> CosResult<CosResponse<CreateMediaDigitalWatermarkJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交提取数字水印任务（Tag=`ExtractDigitalWatermark`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115943>
    /// - CI：<https://cloud.tencent.com/document/product/460/84786>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84821>
    pub async fn create_media_extract_digital_watermark_job(
        &self,
        req: CreateMediaExtractDigitalWatermarkJobRequest,
    ) -> CosResult<CosResponse<CreateMediaExtractDigitalWatermarkJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交视频拆条任务（Tag=`SplitVideoParts`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115933>
    /// - CI：<https://cloud.tencent.com/document/product/460/90888>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/94311>
    pub async fn create_media_split_video_parts_job(
        &self,
        req: CreateMediaSplitVideoPartsJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSplitVideoPartsJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交智能封面任务（Tag=`SmartCover`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115944>
    /// - CI：<https://cloud.tencent.com/document/product/460/84791>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/84948>
    pub async fn create_media_smart_cover_job(
        &self,
        req: CreateMediaSmartCoverJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSmartCoverJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交视频合成任务（Tag=`VideoSynthesis`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115924>
    /// - CI：<https://cloud.tencent.com/document/product/460/96717>
    /// - 回调：CI <https://cloud.tencent.com/document/product/460/96832>
    pub async fn create_media_video_synthesis_job(
        &self,
        req: CreateMediaVideoSynthesisJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoSynthesisJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    // -----------------------------------------------------------------------
    // DNA 库
    // -----------------------------------------------------------------------

    /// 查询 DNA 库列表（`GET /dnadb`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115313>
    /// - CI：<https://cloud.tencent.com/document/product/460/96117>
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
    /// - COS：<https://cloud.tencent.com/document/product/436/115312>
    /// - CI：<https://cloud.tencent.com/document/product/460/96116>
    pub async fn describe_dna_db_files(
        &self,
        opt: DescribeDnaDbFilesOptions,
    ) -> CosResult<CosResponse<DescribeDnaDbFilesResult>> {
        opt.validate()?;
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

    /// 查询流分离任务（类型化 [`MediaStreamExtractJobDetail`]）
    pub async fn describe_media_stream_extract_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaStreamExtractJobResult>> {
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
