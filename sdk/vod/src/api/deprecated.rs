//! 废弃相关接口
//!
//! 本组接口均已在官方 API 概览中标记为废弃，仍按官方文档封装以便兼容存量调用。
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateJustInTimeTranscodeTemplate 创建即时转码模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/101622>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_just_in_time_transcode_template(
        &self,
        request: crate::CreateJustInTimeTranscodeTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateJustInTimeTranscodeTemplate", request);
        self.execute_no_data(req).await
    }

    /// DescribeJustInTimeTranscodeTemplates 获取即时转码模板列表。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/101620>
    pub async fn describe_just_in_time_transcode_templates(
        &self,
        request: crate::DescribeJustInTimeTranscodeTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeJustInTimeTranscodeTemplatesResponse>> {
        let req = new_sdk_request("DescribeJustInTimeTranscodeTemplates", request);
        self.execute(req).await
    }

    /// RebuildMedia 发起音画质重生。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/86649>
    pub async fn rebuild_media(
        &self,
        request: crate::RebuildMediaRequest,
    ) -> SdkResult<SdkResponse<crate::RebuildMediaResponse>> {
        let req = new_sdk_request("RebuildMedia", request);
        self.execute(req).await
    }

    /// EnhanceMediaByTemplate 使用模板发起音画质重生。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94544>
    pub async fn enhance_media_by_template(
        &self,
        request: crate::EnhanceMediaByTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::EnhanceMediaByTemplateResponse>> {
        let req = new_sdk_request("EnhanceMediaByTemplate", request);
        self.execute(req).await
    }

    /// CreateEnhanceMediaTemplate 创建音画质重生模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94603>
    pub async fn create_enhance_media_template(
        &self,
        request: crate::CreateEnhanceMediaTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateEnhanceMediaTemplateResponse>> {
        let req = new_sdk_request("CreateEnhanceMediaTemplate", request);
        self.execute(req).await
    }

    /// DeleteEnhanceMediaTemplate 删除音画质重生模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94602>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_enhance_media_template(
        &self,
        request: crate::DeleteEnhanceMediaTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteEnhanceMediaTemplate", request);
        self.execute_no_data(req).await
    }

    /// ModifyEnhanceMediaTemplate 修改音画质重生模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94600>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_enhance_media_template(
        &self,
        request: crate::ModifyEnhanceMediaTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyEnhanceMediaTemplate", request);
        self.execute_no_data(req).await
    }

    /// DescribeEnhanceMediaTemplates 获取音画质重生模板列表。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94601>
    pub async fn describe_enhance_media_templates(
        &self,
        request: crate::DescribeEnhanceMediaTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEnhanceMediaTemplatesResponse>> {
        let req = new_sdk_request("DescribeEnhanceMediaTemplates", request);
        self.execute(req).await
    }

    /// CreateContentReviewTemplate 创建音视频内容审核模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34790>
    pub async fn create_content_review_template(
        &self,
        request: crate::CreateContentReviewTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateContentReviewTemplateResponse>> {
        let req = new_sdk_request("CreateContentReviewTemplate", request);
        self.execute(req).await
    }

    /// ModifyContentReviewTemplate 修改音视频内容审核模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34784>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_content_review_template(
        &self,
        request: crate::ModifyContentReviewTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyContentReviewTemplate", request);
        self.execute_no_data(req).await
    }

    /// ProcessMediaByUrl 对指定 URL 的视频发起视频处理。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33426>
    pub async fn process_media_by_url(
        &self,
        request: crate::ProcessMediaByUrlRequest,
    ) -> SdkResult<SdkResponse<crate::ProcessMediaByUrlResponse>> {
        let req = new_sdk_request("ProcessMediaByUrl", request);
        self.execute(req).await
    }

    /// DescribeContentReviewTemplates 获取音视频内容审核模板列表。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34786>
    pub async fn describe_content_review_templates(
        &self,
        request: crate::DescribeContentReviewTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeContentReviewTemplatesResponse>> {
        let req = new_sdk_request("DescribeContentReviewTemplates", request);
        self.execute(req).await
    }

    /// DeleteContentReviewTemplate 删除音视频内容审核模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34788>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_content_review_template(
        &self,
        request: crate::DeleteContentReviewTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteContentReviewTemplate", request);
        self.execute_no_data(req).await
    }

    /// CreateSuperPlayerConfig 创建播放器配置。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/43067>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_super_player_config(
        &self,
        request: crate::CreateSuperPlayerConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateSuperPlayerConfig", request);
        self.execute_no_data(req).await
    }

    /// DescribeSuperPlayerConfigs 获取播放器配置列表。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/43064>
    pub async fn describe_super_player_configs(
        &self,
        request: crate::DescribeSuperPlayerConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSuperPlayerConfigsResponse>> {
        let req = new_sdk_request("DescribeSuperPlayerConfigs", request);
        self.execute(req).await
    }

    /// ModifySuperPlayerConfig 修改播放器配置。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/43062>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_super_player_config(
        &self,
        request: crate::ModifySuperPlayerConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySuperPlayerConfig", request);
        self.execute_no_data(req).await
    }

    /// DeleteSuperPlayerConfig 删除播放器配置。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/43065>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_super_player_config(
        &self,
        request: crate::DeleteSuperPlayerConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSuperPlayerConfig", request);
        self.execute_no_data(req).await
    }

    /// CreateRebuildMediaTemplate 创建视频重生模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/89805>
    pub async fn create_rebuild_media_template(
        &self,
        request: crate::CreateRebuildMediaTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRebuildMediaTemplateResponse>> {
        let req = new_sdk_request("CreateRebuildMediaTemplate", request);
        self.execute(req).await
    }

    /// ModifyRebuildMediaTemplate 修改视频重生模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/89802>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_rebuild_media_template(
        &self,
        request: crate::ModifyRebuildMediaTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyRebuildMediaTemplate", request);
        self.execute_no_data(req).await
    }

    /// DescribeRebuildMediaTemplates 获取视频重生模板列表。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/89803>
    pub async fn describe_rebuild_media_templates(
        &self,
        request: crate::DescribeRebuildMediaTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRebuildMediaTemplatesResponse>> {
        let req = new_sdk_request("DescribeRebuildMediaTemplates", request);
        self.execute(req).await
    }

    /// DeleteRebuildMediaTemplate 删除视频重生模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/89804>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_rebuild_media_template(
        &self,
        request: crate::DeleteRebuildMediaTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRebuildMediaTemplate", request);
        self.execute_no_data(req).await
    }

    /// RebuildMediaByTemplate 使用模板发起视频重生。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/89801>
    pub async fn rebuild_media_by_template(
        &self,
        request: crate::RebuildMediaByTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::RebuildMediaByTemplateResponse>> {
        let req = new_sdk_request("RebuildMediaByTemplate", request);
        self.execute(req).await
    }

    /// ModifyJustInTimeTranscodeTemplate 修改即时转码模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/101619>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_just_in_time_transcode_template(
        &self,
        request: crate::ModifyJustInTimeTranscodeTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyJustInTimeTranscodeTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteJustInTimeTranscodeTemplate 删除即时转码模板。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/101621>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_just_in_time_transcode_template(
        &self,
        request: crate::DeleteJustInTimeTranscodeTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteJustInTimeTranscodeTemplate", request);
        self.execute_no_data(req).await
    }
}
