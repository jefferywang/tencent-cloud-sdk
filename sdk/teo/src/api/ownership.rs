//! 归属权相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// VerifyOwnership 在 CNAME 接入模式下，您需要对站点或者域名的归属权进行验证，可以通过本接口触发验证。若站点通过归属权验证后，后续添加域名无需再验证。详情参考
    /// [站点/域名归属权验证](https://cloud.tencent.com/document/product/1552/70789)。 在 NS 接入模式下，您也可以通过本接口来查询 NS
    /// 服务器是否切换成功，详情参考 [修改 DNS 服务器](https://cloud.tencent.com/document/product/1552/90452)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/98879>
    pub async fn verify_ownership(
        &self,
        request: crate::VerifyOwnershipRequest,
    ) -> SdkResult<SdkResponse<crate::VerifyOwnershipResponse>> {
        let req = new_sdk_request("VerifyOwnership", request);
        self.execute(req).await
    }
}
