//! AI 创作相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateAigcVideoTask 创建 AIGC 生视频任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/126239>
    pub async fn create_aigc_video_task(
        &self,
        request: crate::CreateAigcVideoTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcVideoTaskResponse>> {
        let req = new_sdk_request("CreateAigcVideoTask", request);
        self.execute(req).await
    }

    /// CreateAigcImageTask 创建 AIGC 生图任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/126240>
    pub async fn create_aigc_image_task(
        &self,
        request: crate::CreateAigcImageTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcImageTaskResponse>> {
        let req = new_sdk_request("CreateAigcImageTask", request);
        self.execute(req).await
    }

    /// VideoCharacterSwap 视频人物重制。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/142398>
    pub async fn video_character_swap(
        &self,
        request: crate::VideoCharacterSwapRequest,
    ) -> SdkResult<SdkResponse<crate::VideoCharacterSwapResponse>> {
        let req = new_sdk_request("VideoCharacterSwap", request);
        self.execute(req).await
    }

    /// VideoFaceSwap 视频形象重制。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/142397>
    pub async fn video_face_swap(
        &self,
        request: crate::VideoFaceSwapRequest,
    ) -> SdkResult<SdkResponse<crate::VideoFaceSwapResponse>> {
        let req = new_sdk_request("VideoFaceSwap", request);
        self.execute(req).await
    }

    /// CreateAigcAudioTask 创建 AIGC 生音频任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/131376>
    pub async fn create_aigc_audio_task(
        &self,
        request: crate::CreateAigcAudioTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcAudioTaskResponse>> {
        let req = new_sdk_request("CreateAigcAudioTask", request);
        self.execute(req).await
    }

    /// CreateAigcHunyuan3DTask 创建 AIGC 混元 3D 任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/138303>
    pub async fn create_aigc_hunyuan_3d_task(
        &self,
        request: crate::CreateAigcHunyuan3DTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcHunyuan3DTaskResponse>> {
        let req = new_sdk_request("CreateAigcHunyuan3DTask", request);
        self.execute(req).await
    }

    /// CreateAigcAdvancedCustomElement 创建 AIGC 高级自定义主体。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/129121>
    pub async fn create_aigc_advanced_custom_element(
        &self,
        request: crate::CreateAigcAdvancedCustomElementRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcAdvancedCustomElementResponse>> {
        let req = new_sdk_request("CreateAigcAdvancedCustomElement", request);
        self.execute(req).await
    }

    /// CreateAigcAudioClone 创建 AIGC 声音复刻。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/131627>
    pub async fn create_aigc_audio_clone(
        &self,
        request: crate::CreateAigcAudioCloneRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcAudioCloneResponse>> {
        let req = new_sdk_request("CreateAigcAudioClone", request);
        self.execute(req).await
    }

    /// CreateAigcCustomElement 创建 AIGC 自定义主体。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/127544>
    pub async fn create_aigc_custom_element(
        &self,
        request: crate::CreateAigcCustomElementRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcCustomElementResponse>> {
        let req = new_sdk_request("CreateAigcCustomElement", request);
        self.execute(req).await
    }

    /// CreateAigcCustomVoice 创建 AIGC 自定义音色。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/129120>
    pub async fn create_aigc_custom_voice(
        &self,
        request: crate::CreateAigcCustomVoiceRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcCustomVoiceResponse>> {
        let req = new_sdk_request("CreateAigcCustomVoice", request);
        self.execute(req).await
    }

    /// CreateAigcQuota 创建 AIGC 配额。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/133474>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_aigc_quota(
        &self,
        request: crate::CreateAigcQuotaRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateAigcQuota", request);
        self.execute_no_data(req).await
    }

    /// CreateAigcSubject 创建 AIGC 自定义主体（Vidu）。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/129192>
    pub async fn create_aigc_subject(
        &self,
        request: crate::CreateAigcSubjectRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcSubjectResponse>> {
        let req = new_sdk_request("CreateAigcSubject", request);
        self.execute(req).await
    }

    /// DeleteAigcAdvancedCustomElement 删除 AIGC 高级自定义主体。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/131377>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_aigc_advanced_custom_element(
        &self,
        request: crate::DeleteAigcAdvancedCustomElementRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAigcAdvancedCustomElement", request);
        self.execute_no_data(req).await
    }

    /// DeleteAigcQuota 删除 AIGC 配额。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/133473>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_aigc_quota(
        &self,
        request: crate::DeleteAigcQuotaRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAigcQuota", request);
        self.execute_no_data(req).await
    }

    /// DescribeAigcAdvancedCustomElements 获取 AIGC 高级自定义主体。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/131375>
    ///
    /// 本接口支持 `Offset` / `Limit` 分页。
    pub async fn describe_aigc_advanced_custom_elements(
        &self,
        request: crate::DescribeAigcAdvancedCustomElementsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAigcAdvancedCustomElementsResponse>> {
        let req = new_sdk_request("DescribeAigcAdvancedCustomElements", request);
        self.execute(req).await
    }

    /// DescribeAigcQuotas 查询 AIGC 配额。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/133472>
    ///
    /// 本接口支持 `Offset` / `Limit` 分页。
    pub async fn describe_aigc_quotas(
        &self,
        request: crate::DescribeAigcQuotasRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAigcQuotasResponse>> {
        let req = new_sdk_request("DescribeAigcQuotas", request);
        self.execute(req).await
    }

    /// ModifyAigcQuota 修改 AIGC 配额。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/133471>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_aigc_quota(
        &self,
        request: crate::ModifyAigcQuotaRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAigcQuota", request);
        self.execute_no_data(req).await
    }

    /// CreateAigcApiToken 创建 AIGC API Token。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128054>
    pub async fn create_aigc_api_token(
        &self,
        request: crate::CreateAigcApiTokenRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcApiTokenResponse>> {
        let req = new_sdk_request("CreateAigcApiToken", request);
        self.execute(req).await
    }

    /// CreateAigcVideoRedrawTask 创建 AIGC 视频转绘任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/130726>
    pub async fn create_aigc_video_redraw_task(
        &self,
        request: crate::CreateAigcVideoRedrawTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAigcVideoRedrawTaskResponse>> {
        let req = new_sdk_request("CreateAigcVideoRedrawTask", request);
        self.execute(req).await
    }

    /// CreateSceneAigcImageTask 创建 AIGC 场景化生图任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/126968>
    pub async fn create_scene_aigc_image_task(
        &self,
        request: crate::CreateSceneAigcImageTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSceneAigcImageTaskResponse>> {
        let req = new_sdk_request("CreateSceneAigcImageTask", request);
        self.execute(req).await
    }

    /// CreateSceneAigcVideoTask 创建 AIGC 场景化生视频任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/127542>
    pub async fn create_scene_aigc_video_task(
        &self,
        request: crate::CreateSceneAigcVideoTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSceneAigcVideoTaskResponse>> {
        let req = new_sdk_request("CreateSceneAigcVideoTask", request);
        self.execute(req).await
    }

    /// DeleteAigcApiToken 删除 AIGC API Token。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128053>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_aigc_api_token(
        &self,
        request: crate::DeleteAigcApiTokenRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAigcApiToken", request);
        self.execute_no_data(req).await
    }

    /// DescribeAigcApiTokens 查询 AIGC API Token 列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128052>
    pub async fn describe_aigc_api_tokens(
        &self,
        request: crate::DescribeAigcApiTokensRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAigcApiTokensResponse>> {
        let req = new_sdk_request("DescribeAigcApiTokens", request);
        self.execute(req).await
    }

    /// DescribeAigcFaceInfo 获取 AIGC 人脸信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128051>
    pub async fn describe_aigc_face_info(
        &self,
        request: crate::DescribeAigcFaceInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAigcFaceInfoResponse>> {
        let req = new_sdk_request("DescribeAigcFaceInfo", request);
        self.execute(req).await
    }

    /// DescribeAigcFaceInfoAsync 异步获取 AIGC 人脸信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/132709>
    pub async fn describe_aigc_face_info_async(
        &self,
        request: crate::DescribeAigcFaceInfoAsyncRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAigcFaceInfoAsyncResponse>> {
        let req = new_sdk_request("DescribeAigcFaceInfoAsync", request);
        self.execute(req).await
    }

    /// UpdateAigcApiToken 更新 AIGC API Token。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/134238>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn update_aigc_api_token(
        &self,
        request: crate::UpdateAigcApiTokenRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UpdateAigcApiToken", request);
        self.execute_no_data(req).await
    }

    /// TextToSpeechSync 同步语音合成。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/137491>
    pub async fn text_to_speech_sync(
        &self,
        request: crate::TextToSpeechSyncRequest,
    ) -> SdkResult<SdkResponse<crate::TextToSpeechSyncResponse>> {
        let req = new_sdk_request("TextToSpeechSync", request);
        self.execute(req).await
    }

    /// TextToSpeechAsync 异步语音合成。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/137247>
    pub async fn text_to_speech_async(
        &self,
        request: crate::TextToSpeechAsyncRequest,
    ) -> SdkResult<SdkResponse<crate::TextToSpeechAsyncResponse>> {
        let req = new_sdk_request("TextToSpeechAsync", request);
        self.execute(req).await
    }

    /// UpdateVoice 更新音色信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/137246>
    pub async fn update_voice(
        &self,
        request: crate::UpdateVoiceRequest,
    ) -> SdkResult<SdkResponse<crate::UpdateVoiceResponse>> {
        let req = new_sdk_request("UpdateVoice", request);
        self.execute(req).await
    }

    /// DesignVoiceAsync 异步音色设计。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/137248>
    pub async fn design_voice_async(
        &self,
        request: crate::DesignVoiceAsyncRequest,
    ) -> SdkResult<SdkResponse<crate::DesignVoiceAsyncResponse>> {
        let req = new_sdk_request("DesignVoiceAsync", request);
        self.execute(req).await
    }

    /// DescribeVoices 查询可用音色。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/137249>
    pub async fn describe_voices(
        &self,
        request: crate::DescribeVoicesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeVoicesResponse>> {
        let req = new_sdk_request("DescribeVoices", request);
        self.execute(req).await
    }

    /// DeleteVoice 删除音色。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/137250>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_voice(
        &self,
        request: crate::DeleteVoiceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteVoice", request);
        self.execute_no_data(req).await
    }

    /// CloneVoiceAsync 异步语音克隆。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/137251>
    pub async fn clone_voice_async(
        &self,
        request: crate::CloneVoiceAsyncRequest,
    ) -> SdkResult<SdkResponse<crate::CloneVoiceAsyncResponse>> {
        let req = new_sdk_request("CloneVoiceAsync", request);
        self.execute(req).await
    }

    /// CloneVoiceSync 同步语音克隆。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/137492>
    pub async fn clone_voice_sync(
        &self,
        request: crate::CloneVoiceSyncRequest,
    ) -> SdkResult<SdkResponse<crate::CloneVoiceSyncResponse>> {
        let req = new_sdk_request("CloneVoiceSync", request);
        self.execute(req).await
    }

    /// DescribeAigcWhitelist 查询 AIGC 白名单配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/140969>
    pub async fn describe_aigc_whitelist(
        &self,
        request: crate::DescribeAigcWhitelistRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAigcWhitelistResponse>> {
        let req = new_sdk_request("DescribeAigcWhitelist", request);
        self.execute(req).await
    }

    /// SetAigcWhitelist 修改 AIGC 白名单配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/140968>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn set_aigc_whitelist(
        &self,
        request: crate::SetAigcWhitelistRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("SetAigcWhitelist", request);
        self.execute_no_data(req).await
    }

    /// VideoDepthEstimation 视频深度估计。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/139591>
    pub async fn video_depth_estimation(
        &self,
        request: crate::VideoDepthEstimationRequest,
    ) -> SdkResult<SdkResponse<crate::VideoDepthEstimationResponse>> {
        let req = new_sdk_request("VideoDepthEstimation", request);
        self.execute(req).await
    }

    /// CloneViral 创建爆款复刻任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/142592>
    pub async fn clone_viral(
        &self,
        request: crate::CloneViralRequest,
    ) -> SdkResult<SdkResponse<crate::CloneViralResponse>> {
        let req = new_sdk_request("CloneViral", request);
        self.execute(req).await
    }
}
