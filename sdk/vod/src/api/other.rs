//! 其他接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ProcessImage 图片处理。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/71437>
    pub async fn process_image(
        &self,
        request: crate::ProcessImageRequest,
    ) -> SdkResult<SdkResponse<crate::ProcessImageResponse>> {
        let req = new_sdk_request("ProcessImage", request);
        self.execute(req).await
    }

    /// AttachMediaSubtitles 关联媒体字幕。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/54235>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn attach_media_subtitles(
        &self,
        request: crate::AttachMediaSubtitlesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AttachMediaSubtitles", request);
        self.execute_no_data(req).await
    }

    /// CreateSubAppId 创建应用。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/43744>
    pub async fn create_sub_app_id(
        &self,
        request: crate::CreateSubAppIdRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSubAppIdResponse>> {
        let req = new_sdk_request("CreateSubAppId", request);
        self.execute(req).await
    }

    /// DescribeDrmDataKey 获取视频解密密钥。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/54177>
    pub async fn describe_drm_data_key(
        &self,
        request: crate::DescribeDrmDataKeyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDrmDataKeyResponse>> {
        let req = new_sdk_request("DescribeDrmDataKey", request);
        self.execute(req).await
    }

    /// ExecuteFunction 执行定制 API。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/35479>
    pub async fn execute_function(
        &self,
        request: crate::ExecuteFunctionRequest,
    ) -> SdkResult<SdkResponse<crate::ExecuteFunctionResponse>> {
        let req = new_sdk_request("ExecuteFunction", request);
        self.execute(req).await
    }

    /// LiveRealTimeClip 直播即时剪辑。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/32587>
    pub async fn live_real_time_clip(
        &self,
        request: crate::LiveRealTimeClipRequest,
    ) -> SdkResult<SdkResponse<crate::LiveRealTimeClipResponse>> {
        let req = new_sdk_request("LiveRealTimeClip", request);
        self.execute(req).await
    }

    /// ModifySubAppIdInfo 修改应用信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/36303>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_sub_app_id_info(
        &self,
        request: crate::ModifySubAppIdInfoRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySubAppIdInfo", request);
        self.execute_no_data(req).await
    }

    /// ModifySubAppIdStatus 修改应用状态。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/36302>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_sub_app_id_status(
        &self,
        request: crate::ModifySubAppIdStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySubAppIdStatus", request);
        self.execute_no_data(req).await
    }

    /// SimpleHlsClip 简单 HLS 剪辑。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33428>
    pub async fn simple_hls_clip(
        &self,
        request: crate::SimpleHlsClipRequest,
    ) -> SdkResult<SdkResponse<crate::SimpleHlsClipResponse>> {
        let req = new_sdk_request("SimpleHlsClip", request);
        self.execute(req).await
    }

    /// DescribeSubAppIds 查询应用列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/36304>
    pub async fn describe_sub_app_ids(
        &self,
        request: crate::DescribeSubAppIdsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSubAppIdsResponse>> {
        let req = new_sdk_request("DescribeSubAppIds", request);
        self.execute(req).await
    }

    /// FastEditMedia 快速媒体编辑。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/110079>
    pub async fn fast_edit_media(
        &self,
        request: crate::FastEditMediaRequest,
    ) -> SdkResult<SdkResponse<crate::FastEditMediaResponse>> {
        let req = new_sdk_request("FastEditMedia", request);
        self.execute(req).await
    }

    /// ExtractTraceWatermark 提取溯源水印。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/80525>
    pub async fn extract_trace_watermark(
        &self,
        request: crate::ExtractTraceWatermarkRequest,
    ) -> SdkResult<SdkResponse<crate::ExtractTraceWatermarkResponse>> {
        let req = new_sdk_request("ExtractTraceWatermark", request);
        self.execute(req).await
    }

    /// ExtractCopyRightWatermark 提取版权水印。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/94086>
    pub async fn extract_copy_right_watermark(
        &self,
        request: crate::ExtractCopyRightWatermarkRequest,
    ) -> SdkResult<SdkResponse<crate::ExtractCopyRightWatermarkResponse>> {
        let req = new_sdk_request("ExtractCopyRightWatermark", request);
        self.execute(req).await
    }

    /// CreateMPSTemplate 创建 MPS 任务模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/122580>
    pub async fn create_mps_template(
        &self,
        request: crate::CreateMPSTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateMPSTemplateResponse>> {
        let req = new_sdk_request("CreateMPSTemplate", request);
        self.execute(req).await
    }

    /// DeleteMPSTemplate 删除 MPS 任务模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/122579>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_mps_template(
        &self,
        request: crate::DeleteMPSTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteMPSTemplate", request);
        self.execute_no_data(req).await
    }

    /// DescribeMPSTemplates 获取 MPS 任务模板列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/122578>
    pub async fn describe_mps_templates(
        &self,
        request: crate::DescribeMPSTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMPSTemplatesResponse>> {
        let req = new_sdk_request("DescribeMPSTemplates", request);
        self.execute(req).await
    }

    /// ModifyMPSTemplate 修改 MPS 任务模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/122577>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_mps_template(
        &self,
        request: crate::ModifyMPSTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMPSTemplate", request);
        self.execute_no_data(req).await
    }

    /// ProcessMediaByMPS 使用 MPS 进行视频处理。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/121993>
    pub async fn process_media_by_mps(
        &self,
        request: crate::ProcessMediaByMPSRequest,
    ) -> SdkResult<SdkResponse<crate::ProcessMediaByMPSResponse>> {
        let req = new_sdk_request("ProcessMediaByMPS", request);
        self.execute(req).await
    }
}
