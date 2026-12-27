//! 媒体处理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ProcessMediaByProcedure 使用任务流模板进行视频处理。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34782>
    pub async fn process_media_by_procedure(
        &self,
        request: crate::ProcessMediaByProcedureRequest,
    ) -> SdkResult<SdkResponse<crate::ProcessMediaByProcedureResponse>> {
        let req = new_sdk_request("ProcessMediaByProcedure", request);
        self.execute(req).await
    }

    /// EditMedia 编辑视频。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34783>
    pub async fn edit_media(
        &self,
        request: crate::EditMediaRequest,
    ) -> SdkResult<SdkResponse<crate::EditMediaResponse>> {
        let req = new_sdk_request("EditMedia", request);
        self.execute(req).await
    }

    /// WeChatMiniProgramPublish 将点播视频发布到微信小程序。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/36035>
    pub async fn we_chat_mini_program_publish(
        &self,
        request: crate::WeChatMiniProgramPublishRequest,
    ) -> SdkResult<SdkResponse<crate::WeChatMiniProgramPublishResponse>> {
        let req = new_sdk_request("WeChatMiniProgramPublish", request);
        self.execute(req).await
    }

    /// ComposeMedia 制作媒体文件。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/35286>
    pub async fn compose_media(
        &self,
        request: crate::ComposeMediaRequest,
    ) -> SdkResult<SdkResponse<crate::ComposeMediaResponse>> {
        let req = new_sdk_request("ComposeMedia", request);
        self.execute(req).await
    }

    /// RemoveWatermark 智能去除水印。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/79257>
    pub async fn remove_watermark(
        &self,
        request: crate::RemoveWatermarkRequest,
    ) -> SdkResult<SdkResponse<crate::RemoveWatermarkResponse>> {
        let req = new_sdk_request("RemoveWatermark", request);
        self.execute(req).await
    }

    /// SplitMedia 视频拆条。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/51098>
    pub async fn split_media(
        &self,
        request: crate::SplitMediaRequest,
    ) -> SdkResult<SdkResponse<crate::SplitMediaResponse>> {
        let req = new_sdk_request("SplitMedia", request);
        self.execute(req).await
    }

    /// ProcessMedia 对媒体文件发起处理任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33427>
    pub async fn process_media(
        &self,
        request: crate::ProcessMediaRequest,
    ) -> SdkResult<SdkResponse<crate::ProcessMediaResponse>> {
        let req = new_sdk_request("ProcessMedia", request);
        self.execute(req).await
    }

    /// ReviewAudioVideo 对点播中的音视频媒体发起审核。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/80283>
    pub async fn review_audio_video(
        &self,
        request: crate::ReviewAudioVideoRequest,
    ) -> SdkResult<SdkResponse<crate::ReviewAudioVideoResponse>> {
        let req = new_sdk_request("ReviewAudioVideo", request);
        self.execute(req).await
    }

    /// DescribeFileAttributes 获取媒体文件的属性，包括文件的 Md5、Sha1 等。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/83796>
    pub async fn describe_file_attributes(
        &self,
        request: crate::DescribeFileAttributesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFileAttributesResponse>> {
        let req = new_sdk_request("DescribeFileAttributes", request);
        self.execute(req).await
    }

    /// EnhanceMediaQuality 音画质重生。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/102571>
    pub async fn enhance_media_quality(
        &self,
        request: crate::EnhanceMediaQualityRequest,
    ) -> SdkResult<SdkResponse<crate::EnhanceMediaQualityResponse>> {
        let req = new_sdk_request("EnhanceMediaQuality", request);
        self.execute(req).await
    }

    /// InspectMediaQuality 音画质检测。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94242>
    pub async fn inspect_media_quality(
        &self,
        request: crate::InspectMediaQualityRequest,
    ) -> SdkResult<SdkResponse<crate::InspectMediaQualityResponse>> {
        let req = new_sdk_request("InspectMediaQuality", request);
        self.execute(req).await
    }

    /// CreateComplexAdaptiveDynamicStreamingTask 创建复杂自适应码流任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/112252>
    pub async fn create_complex_adaptive_dynamic_streaming_task(
        &self,
        request: crate::CreateComplexAdaptiveDynamicStreamingTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateComplexAdaptiveDynamicStreamingTaskResponse>> {
        let req = new_sdk_request("CreateComplexAdaptiveDynamicStreamingTask", request);
        self.execute(req).await
    }

    /// ExtractBlindWatermark 提取视频数字水印。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/128131>
    pub async fn extract_blind_watermark(
        &self,
        request: crate::ExtractBlindWatermarkRequest,
    ) -> SdkResult<SdkResponse<crate::ExtractBlindWatermarkResponse>> {
        let req = new_sdk_request("ExtractBlindWatermark", request);
        self.execute(req).await
    }

    /// ProcessImageAsync 图片异步处理。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/127858>
    pub async fn process_image_async(
        &self,
        request: crate::ProcessImageAsyncRequest,
    ) -> SdkResult<SdkResponse<crate::ProcessImageAsyncResponse>> {
        let req = new_sdk_request("ProcessImageAsync", request);
        self.execute(req).await
    }
}
