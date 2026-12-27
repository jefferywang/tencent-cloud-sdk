//! 图片处理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ReviewImage 对点播中的图片文件发起审核。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/73217>
    pub async fn review_image(
        &self,
        request: crate::ReviewImageRequest,
    ) -> SdkResult<SdkResponse<crate::ReviewImageResponse>> {
        let req = new_sdk_request("ReviewImage", request);
        self.execute(req).await
    }
}
