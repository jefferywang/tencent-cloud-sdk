//! 媒体上传相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ApplyUpload 该接口用于申请媒体文件（和封面文件）的上传，获取文件上传到云点播的元信息（包括上传路径、上传签名等），用于后续上传接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/31767>
    ///
    /// 本接口文档将公共参数 `Region` 标为必填。请使用 [`crate::VodClient::new_with_region`] 或在 builder 中设置 `region`。
    pub async fn apply_upload(
        &self,
        request: crate::ApplyUploadRequest,
    ) -> SdkResult<SdkResponse<crate::ApplyUploadResponse>> {
        let req = new_sdk_request("ApplyUpload", request);
        self.execute(req).await
    }

    /// CommitUpload 该接口用于确认媒体文件（和封面文件）上传到腾讯云点播的结果，并存储媒体信息，返回文件的播放地址和文件 ID。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/31766>
    ///
    /// 本接口文档将公共参数 `Region` 标为必填。请使用 [`crate::VodClient::new_with_region`] 或在 builder 中设置 `region`。
    pub async fn commit_upload(
        &self,
        request: crate::CommitUploadRequest,
    ) -> SdkResult<SdkResponse<crate::CommitUploadResponse>> {
        let req = new_sdk_request("CommitUpload", request);
        self.execute(req).await
    }

    /// ParseStreamingManifest 上传 HLS 视频时，解析索引文件内容，返回待上传的分片文件列表。分片文件路径必须是当前目录或子目录的相对路径，不能是 URL，不能是绝对路径。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/41399>
    pub async fn parse_streaming_manifest(
        &self,
        request: crate::ParseStreamingManifestRequest,
    ) -> SdkResult<SdkResponse<crate::ParseStreamingManifestResponse>> {
        let req = new_sdk_request("ParseStreamingManifest", request);
        self.execute(req).await
    }

    /// PullUpload 该接口用于将一个网络上的视频拉取到云点播平台。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/35575>
    pub async fn pull_upload(
        &self,
        request: crate::PullUploadRequest,
    ) -> SdkResult<SdkResponse<crate::PullUploadResponse>> {
        let req = new_sdk_request("PullUpload", request);
        self.execute(req).await
    }
}
