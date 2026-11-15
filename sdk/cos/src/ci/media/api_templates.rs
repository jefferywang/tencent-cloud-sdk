//! 媒体处理模板 API

use super::super::CiService;
use super::*;
use crate::{CosResponse, CosResult, Validate};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 模板
    // -----------------------------------------------------------------------

    /// 创建转码 / 极速高清 / Pro 模板（`POST /template`）
    ///
    /// Tag 默认 `Transcode`；可用 [`CreateMediaTranscodeTemplateRequest::high_speed_hd`] /
    /// [`CreateMediaTranscodeTemplateRequest::transcode_pro`] 切换。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119463>
    pub async fn create_media_transcode_template(
        &self,
        req: CreateMediaTranscodeTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaTranscodeTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新转码 / 极速高清 / Pro 模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119465>
    pub async fn update_media_transcode_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaTranscodeTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaTranscodeTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    /// 创建拼接模板（`POST /template`，Tag=`Concat`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120961>
    pub async fn create_media_concat_template(
        &self,
        req: CreateMediaConcatTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaConcatTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新拼接模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120962>
    pub async fn update_media_concat_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaConcatTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaConcatTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    /// 创建精彩集锦模板（`POST /template`，Tag=`VideoMontage`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115947>
    pub async fn create_media_video_montage_template(
        &self,
        req: CreateMediaVideoMontageTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoMontageTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新精彩集锦模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120966>
    pub async fn update_media_video_montage_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaVideoMontageTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoMontageTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    /// 创建截帧模板（`POST /template`，Tag=`Snapshot`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121038>
    pub async fn create_media_snapshot_template(
        &self,
        req: CreateMediaSnapshotTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaSnapshotTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新截帧模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121039>
    pub async fn update_media_snapshot_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaSnapshotTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaSnapshotTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    /// 创建画质增强模板（`POST /template`，Tag=`VideoEnhance`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121043>
    pub async fn create_media_video_enhance_template(
        &self,
        req: CreateMediaVideoEnhanceTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoEnhanceTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新画质增强模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121044>
    pub async fn update_media_video_enhance_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaVideoEnhanceTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoEnhanceTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    /// 创建明水印模板（`POST /template`，Tag=`Watermark`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115921>
    pub async fn create_media_watermark_template(
        &self,
        req: CreateMediaWatermarkTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaWatermarkTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新明水印模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121047>
    pub async fn update_media_watermark_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaWatermarkTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaWatermarkTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    /// 创建动图模板（`POST /template`，Tag=`Animation`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121057>
    pub async fn create_media_animation_template(
        &self,
        req: CreateMediaAnimationTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaAnimationTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新动图模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115923>
    pub async fn update_media_animation_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaAnimationTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaAnimationTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    /// 创建智能封面模板（`POST /template`，Tag=`SmartCover`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121077>
    pub async fn create_media_smart_cover_template(
        &self,
        req: CreateMediaSmartCoverTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaSmartCoverTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新智能封面模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121078>
    pub async fn update_media_smart_cover_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaSmartCoverTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaSmartCoverTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }
}
