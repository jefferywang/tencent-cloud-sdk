//! 参数模板相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateWatermarkTemplate 创建用户自定义水印模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33772>
    pub async fn create_watermark_template(
        &self,
        request: crate::CreateWatermarkTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateWatermarkTemplateResponse>> {
        let req = new_sdk_request("CreateWatermarkTemplate", request);
        self.execute(req).await
    }

    /// CreateSnapshotByTimeOffsetTemplate 创建用户自定义指定时间点截图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37786>
    pub async fn create_snapshot_by_time_offset_template(
        &self,
        request: crate::CreateSnapshotByTimeOffsetTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSnapshotByTimeOffsetTemplateResponse>> {
        let req = new_sdk_request("CreateSnapshotByTimeOffsetTemplate", request);
        self.execute(req).await
    }

    /// CreateSampleSnapshotTemplate 创建用户自定义采样截图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37787>
    pub async fn create_sample_snapshot_template(
        &self,
        request: crate::CreateSampleSnapshotTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSampleSnapshotTemplateResponse>> {
        let req = new_sdk_request("CreateSampleSnapshotTemplate", request);
        self.execute(req).await
    }

    /// CreateImageSpriteTemplate 创建用户自定义雪碧图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37788>
    pub async fn create_image_sprite_template(
        &self,
        request: crate::CreateImageSpriteTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateImageSpriteTemplateResponse>> {
        let req = new_sdk_request("CreateImageSpriteTemplate", request);
        self.execute(req).await
    }

    /// CreateAnimatedGraphicsTemplate 创建用户自定义转动图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37789>
    pub async fn create_animated_graphics_template(
        &self,
        request: crate::CreateAnimatedGraphicsTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAnimatedGraphicsTemplateResponse>> {
        let req = new_sdk_request("CreateAnimatedGraphicsTemplate", request);
        self.execute(req).await
    }

    /// CreateAdaptiveDynamicStreamingTemplate 创建用户自定义转自适应码流模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/43068>
    pub async fn create_adaptive_dynamic_streaming_template(
        &self,
        request: crate::CreateAdaptiveDynamicStreamingTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAdaptiveDynamicStreamingTemplateResponse>> {
        let req = new_sdk_request("CreateAdaptiveDynamicStreamingTemplate", request);
        self.execute(req).await
    }

    /// CreateAIAnalysisTemplate 创建用户自定义音视频内容分析模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34463>
    pub async fn create_ai_analysis_template(
        &self,
        request: crate::CreateAIAnalysisTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAIAnalysisTemplateResponse>> {
        let req = new_sdk_request("CreateAIAnalysisTemplate", request);
        self.execute(req).await
    }

    /// ModifyWatermarkTemplate 修改用户自定义水印模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33766>
    pub async fn modify_watermark_template(
        &self,
        request: crate::ModifyWatermarkTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyWatermarkTemplateResponse>> {
        let req = new_sdk_request("ModifyWatermarkTemplate", request);
        self.execute(req).await
    }

    /// ModifySnapshotByTimeOffsetTemplate 修改用户自定义指定时间点截图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37774>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_snapshot_by_time_offset_template(
        &self,
        request: crate::ModifySnapshotByTimeOffsetTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySnapshotByTimeOffsetTemplate", request);
        self.execute_no_data(req).await
    }

    /// ModifySampleSnapshotTemplate 修改用户自定义采样截图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37775>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_sample_snapshot_template(
        &self,
        request: crate::ModifySampleSnapshotTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySampleSnapshotTemplate", request);
        self.execute_no_data(req).await
    }

    /// ModifyImageSpriteTemplate 修改用户自定义雪碧图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37776>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_image_sprite_template(
        &self,
        request: crate::ModifyImageSpriteTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyImageSpriteTemplate", request);
        self.execute_no_data(req).await
    }

    /// ModifyAnimatedGraphicsTemplate 修改用户自定义转动图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37777>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_animated_graphics_template(
        &self,
        request: crate::ModifyAnimatedGraphicsTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAnimatedGraphicsTemplate", request);
        self.execute_no_data(req).await
    }

    /// ModifyAdaptiveDynamicStreamingTemplate 修改用户自定义转自适应码流模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/43063>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_adaptive_dynamic_streaming_template(
        &self,
        request: crate::ModifyAdaptiveDynamicStreamingTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAdaptiveDynamicStreamingTemplate", request);
        self.execute_no_data(req).await
    }

    /// ModifyAIRecognitionTemplate 修改用户自定义音视频内容识别模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34785>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_ai_recognition_template(
        &self,
        request: crate::ModifyAIRecognitionTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAIRecognitionTemplate", request);
        self.execute_no_data(req).await
    }

    /// ModifyAIAnalysisTemplate 修改用户自定义音视频内容分析模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34460>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_ai_analysis_template(
        &self,
        request: crate::ModifyAIAnalysisTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAIAnalysisTemplate", request);
        self.execute_no_data(req).await
    }

    /// DescribeTranscodeTemplates 根据转码模板唯一标识，获取转码模板详情列表。返回结果包含符合条件的所有用户自定义模板及系统预置模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33769>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_transcode_templates(
        &self,
        request: crate::DescribeTranscodeTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTranscodeTemplatesResponse>> {
        let req = new_sdk_request("DescribeTranscodeTemplates", request);
        self.execute(req).await
    }

    /// DescribeWatermarkTemplates 查询用户自定义水印模板，支持根据条件，分页查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33768>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_watermark_templates(
        &self,
        request: crate::DescribeWatermarkTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeWatermarkTemplatesResponse>> {
        let req = new_sdk_request("DescribeWatermarkTemplates", request);
        self.execute(req).await
    }

    /// DescribeSnapshotByTimeOffsetTemplates 查询指定时间点截图模板，支持根据条件，分页查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37778>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_snapshot_by_time_offset_templates(
        &self,
        request: crate::DescribeSnapshotByTimeOffsetTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSnapshotByTimeOffsetTemplatesResponse>> {
        let req = new_sdk_request("DescribeSnapshotByTimeOffsetTemplates", request);
        self.execute(req).await
    }

    /// DescribeSampleSnapshotTemplates 查询采样截图模板，支持根据条件，分页查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37779>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_sample_snapshot_templates(
        &self,
        request: crate::DescribeSampleSnapshotTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSampleSnapshotTemplatesResponse>> {
        let req = new_sdk_request("DescribeSampleSnapshotTemplates", request);
        self.execute(req).await
    }

    /// DescribeImageSpriteTemplates 查询雪碧图模板，支持根据条件，分页查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37780>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_image_sprite_templates(
        &self,
        request: crate::DescribeImageSpriteTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImageSpriteTemplatesResponse>> {
        let req = new_sdk_request("DescribeImageSpriteTemplates", request);
        self.execute(req).await
    }

    /// DescribeAnimatedGraphicsTemplates 查询转动图模板列表，支持根据条件，分页查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37781>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_animated_graphics_templates(
        &self,
        request: crate::DescribeAnimatedGraphicsTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAnimatedGraphicsTemplatesResponse>> {
        let req = new_sdk_request("DescribeAnimatedGraphicsTemplates", request);
        self.execute(req).await
    }

    /// DescribeAdaptiveDynamicStreamingTemplates 查询转自适应码流模板，支持根据条件，分页查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/38084>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_adaptive_dynamic_streaming_templates(
        &self,
        request: crate::DescribeAdaptiveDynamicStreamingTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAdaptiveDynamicStreamingTemplatesResponse>> {
        let req = new_sdk_request("DescribeAdaptiveDynamicStreamingTemplates", request);
        self.execute(req).await
    }

    /// DescribeAIRecognitionTemplates 根据音视频内容识别模板唯一标识，获取音视频内容识别模板详情列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34787>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_ai_recognition_templates(
        &self,
        request: crate::DescribeAIRecognitionTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAIRecognitionTemplatesResponse>> {
        let req = new_sdk_request("DescribeAIRecognitionTemplates", request);
        self.execute(req).await
    }

    /// DescribeAIAnalysisTemplates 根据音视频内容分析模板唯一标识，获取音视频内容分析模板详情列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34461>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_ai_analysis_templates(
        &self,
        request: crate::DescribeAIAnalysisTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAIAnalysisTemplatesResponse>> {
        let req = new_sdk_request("DescribeAIAnalysisTemplates", request);
        self.execute(req).await
    }

    /// DeleteTranscodeTemplate 删除用户自定义转码模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33771>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_transcode_template(
        &self,
        request: crate::DeleteTranscodeTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteTranscodeTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteWatermarkTemplate 删除用户自定义水印模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33770>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_watermark_template(
        &self,
        request: crate::DeleteWatermarkTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteWatermarkTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteSnapshotByTimeOffsetTemplate 删除用户自定义指定时间点截图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37782>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_snapshot_by_time_offset_template(
        &self,
        request: crate::DeleteSnapshotByTimeOffsetTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSnapshotByTimeOffsetTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteSampleSnapshotTemplate 删除用户自定义采样截图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37783>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_sample_snapshot_template(
        &self,
        request: crate::DeleteSampleSnapshotTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSampleSnapshotTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteImageSpriteTemplate 删除用户自定义雪碧图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37784>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_image_sprite_template(
        &self,
        request: crate::DeleteImageSpriteTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteImageSpriteTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteAnimatedGraphicsTemplate 删除用户自定义转动图模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/37785>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_animated_graphics_template(
        &self,
        request: crate::DeleteAnimatedGraphicsTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAnimatedGraphicsTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteAdaptiveDynamicStreamingTemplate 删除用户自定义转自适应码流模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/43066>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_adaptive_dynamic_streaming_template(
        &self,
        request: crate::DeleteAdaptiveDynamicStreamingTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAdaptiveDynamicStreamingTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteReviewTemplate 删除用户自定义审核模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/84390>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_review_template(
        &self,
        request: crate::DeleteReviewTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteReviewTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteAIRecognitionTemplate 删除用户自定义音视频内容识别模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34789>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_ai_recognition_template(
        &self,
        request: crate::DeleteAIRecognitionTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAIRecognitionTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteAIAnalysisTemplate 删除用户自定义音视频内容分析模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34462>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_ai_analysis_template(
        &self,
        request: crate::DeleteAIAnalysisTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAIAnalysisTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteHeadTailTemplate 删除用户自定义片头片尾模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/55578>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_head_tail_template(
        &self,
        request: crate::DeleteHeadTailTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteHeadTailTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteImageProcessingTemplate 删除用户自定义图片处理模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/48900>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_image_processing_template(
        &self,
        request: crate::DeleteImageProcessingTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteImageProcessingTemplate", request);
        self.execute_no_data(req).await
    }

    /// DescribeReviewTemplates 获取审核模板列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/84389>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_review_templates(
        &self,
        request: crate::DescribeReviewTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeReviewTemplatesResponse>> {
        let req = new_sdk_request("DescribeReviewTemplates", request);
        self.execute(req).await
    }

    /// CreateReviewTemplate 创建用户自定义审核模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/84391>
    pub async fn create_review_template(
        &self,
        request: crate::CreateReviewTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateReviewTemplateResponse>> {
        let req = new_sdk_request("CreateReviewTemplate", request);
        self.execute(req).await
    }

    /// CreateTranscodeTemplate 创建用户自定义转码模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33773>
    pub async fn create_transcode_template(
        &self,
        request: crate::CreateTranscodeTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateTranscodeTemplateResponse>> {
        let req = new_sdk_request("CreateTranscodeTemplate", request);
        self.execute(req).await
    }

    /// ModifyReviewTemplate 修改用户自定义审核模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/84388>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_review_template(
        &self,
        request: crate::ModifyReviewTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyReviewTemplate", request);
        self.execute_no_data(req).await
    }

    /// ModifyTranscodeTemplate 修改用户自定义转码模板信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33767>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_transcode_template(
        &self,
        request: crate::ModifyTranscodeTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyTranscodeTemplate", request);
        self.execute_no_data(req).await
    }

    /// CreateAIRecognitionTemplate 创建用户自定义音视频内容识别模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34791>
    pub async fn create_ai_recognition_template(
        &self,
        request: crate::CreateAIRecognitionTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAIRecognitionTemplateResponse>> {
        let req = new_sdk_request("CreateAIRecognitionTemplate", request);
        self.execute(req).await
    }

    /// CreateHeadTailTemplate 创建用户自定义片头片尾模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/55579>
    pub async fn create_head_tail_template(
        &self,
        request: crate::CreateHeadTailTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateHeadTailTemplateResponse>> {
        let req = new_sdk_request("CreateHeadTailTemplate", request);
        self.execute(req).await
    }

    /// CreateImageProcessingTemplate 创建用户自定义图片处理模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/48901>
    pub async fn create_image_processing_template(
        &self,
        request: crate::CreateImageProcessingTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateImageProcessingTemplateResponse>> {
        let req = new_sdk_request("CreateImageProcessingTemplate", request);
        self.execute(req).await
    }

    /// DescribeHeadTailTemplates 获取片头片尾模板列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/55577>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_head_tail_templates(
        &self,
        request: crate::DescribeHeadTailTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHeadTailTemplatesResponse>> {
        let req = new_sdk_request("DescribeHeadTailTemplates", request);
        self.execute(req).await
    }

    /// DescribeImageProcessingTemplates 获取图片处理模板列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/48899>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_image_processing_templates(
        &self,
        request: crate::DescribeImageProcessingTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImageProcessingTemplatesResponse>> {
        let req = new_sdk_request("DescribeImageProcessingTemplates", request);
        self.execute(req).await
    }

    /// ModifyHeadTailTemplate 修改用户自定义片头片尾模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/55576>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_head_tail_template(
        &self,
        request: crate::ModifyHeadTailTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyHeadTailTemplate", request);
        self.execute_no_data(req).await
    }

    /// CreateQualityInspectTemplate 创建音画质检测模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94246>
    pub async fn create_quality_inspect_template(
        &self,
        request: crate::CreateQualityInspectTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateQualityInspectTemplateResponse>> {
        let req = new_sdk_request("CreateQualityInspectTemplate", request);
        self.execute(req).await
    }

    /// DeleteQualityInspectTemplate 删除用户自定义音画质检测模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94245>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_quality_inspect_template(
        &self,
        request: crate::DeleteQualityInspectTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteQualityInspectTemplate", request);
        self.execute_no_data(req).await
    }

    /// DescribeQualityInspectTemplates 获取音画质检测模板列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94244>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_quality_inspect_templates(
        &self,
        request: crate::DescribeQualityInspectTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeQualityInspectTemplatesResponse>> {
        let req = new_sdk_request("DescribeQualityInspectTemplates", request);
        self.execute(req).await
    }

    /// ModifyQualityInspectTemplate 修改用户自定义音画质检测模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94243>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_quality_inspect_template(
        &self,
        request: crate::ModifyQualityInspectTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyQualityInspectTemplate", request);
        self.execute_no_data(req).await
    }

    /// CreateBlindWatermarkTemplate 创建用户自定义数字水印模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128135>
    pub async fn create_blind_watermark_template(
        &self,
        request: crate::CreateBlindWatermarkTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateBlindWatermarkTemplateResponse>> {
        let req = new_sdk_request("CreateBlindWatermarkTemplate", request);
        self.execute(req).await
    }

    /// CreateLLMComprehendTemplate 创建用户自定义大模型解析模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128363>
    pub async fn create_llm_comprehend_template(
        &self,
        request: crate::CreateLLMComprehendTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateLLMComprehendTemplateResponse>> {
        let req = new_sdk_request("CreateLLMComprehendTemplate", request);
        self.execute(req).await
    }

    /// CreateProcessImageAsyncTemplate 创建用户自定义图片异步处理模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/127862>
    pub async fn create_process_image_async_template(
        &self,
        request: crate::CreateProcessImageAsyncTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateProcessImageAsyncTemplateResponse>> {
        let req = new_sdk_request("CreateProcessImageAsyncTemplate", request);
        self.execute(req).await
    }

    /// DeleteBlindWatermarkTemplate 删除用户自定义数字水印模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128134>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_blind_watermark_template(
        &self,
        request: crate::DeleteBlindWatermarkTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteBlindWatermarkTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteLLMComprehendTemplate 删除用户自定义大模型解析模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128362>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_llm_comprehend_template(
        &self,
        request: crate::DeleteLLMComprehendTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteLLMComprehendTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteProcessImageAsyncTemplate 删除用户自定义图片异步处理模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/127861>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_process_image_async_template(
        &self,
        request: crate::DeleteProcessImageAsyncTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteProcessImageAsyncTemplate", request);
        self.execute_no_data(req).await
    }

    /// DescribeBlindWatermarkTemplates 查询用户自定义数字水印模板，支持根据条件，分页查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128133>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_blind_watermark_templates(
        &self,
        request: crate::DescribeBlindWatermarkTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBlindWatermarkTemplatesResponse>> {
        let req = new_sdk_request("DescribeBlindWatermarkTemplates", request);
        self.execute(req).await
    }

    /// DescribeLLMComprehendTemplates 获取大模型解析模板列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128361>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_llm_comprehend_templates(
        &self,
        request: crate::DescribeLLMComprehendTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLLMComprehendTemplatesResponse>> {
        let req = new_sdk_request("DescribeLLMComprehendTemplates", request);
        self.execute(req).await
    }

    /// DescribeProcessImageAsyncTemplates 获取图片异步处理模板列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/127860>
    ///
    /// 本接口支持分页：请求中的 `Offset` / `Limit`。
    pub async fn describe_process_image_async_templates(
        &self,
        request: crate::DescribeProcessImageAsyncTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeProcessImageAsyncTemplatesResponse>> {
        let req = new_sdk_request("DescribeProcessImageAsyncTemplates", request);
        self.execute(req).await
    }

    /// ModifyBlindWatermarkTemplate 修改用户自定义数字水印模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128132>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_blind_watermark_template(
        &self,
        request: crate::ModifyBlindWatermarkTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyBlindWatermarkTemplate", request);
        self.execute_no_data(req).await
    }

    /// ModifyLLMComprehendTemplate 修改用户自定义大模型解析模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128360>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_llm_comprehend_template(
        &self,
        request: crate::ModifyLLMComprehendTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyLLMComprehendTemplate", request);
        self.execute_no_data(req).await
    }

    /// ModifyProcessImageAsyncTemplate 修改用户自定义图片异步处理模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/127859>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_process_image_async_template(
        &self,
        request: crate::ModifyProcessImageAsyncTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyProcessImageAsyncTemplate", request);
        self.execute_no_data(req).await
    }
}
