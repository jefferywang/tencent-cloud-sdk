//! 其他接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// InquirePriceCreateInstances 本接口（InquiryPriceCreateInstances）用于创建实例询价。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55558>
    pub async fn inquire_price_create_instances(
        &self,
        request: crate::InquirePriceCreateInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::InquirePriceCreateInstancesResponse>> {
        let req = new_sdk_request("InquirePriceCreateInstances", request);
        self.execute(req).await
    }

    /// InquirePriceRenewInstances 本接口（InquirePriceRenewInstances）用于续费实例询价。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55557>
    pub async fn inquire_price_renew_instances(
        &self,
        request: crate::InquirePriceRenewInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::InquirePriceRenewInstancesResponse>> {
        let req = new_sdk_request("InquirePriceRenewInstances", request);
        self.execute(req).await
    }
}
