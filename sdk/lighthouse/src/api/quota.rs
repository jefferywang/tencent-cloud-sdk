//! 配额相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeGeneralResourceQuotas 本接口（DescribeGeneralResourceQuotas）用于查询通用资源配额信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55534>
    pub async fn describe_general_resource_quotas(
        &self,
        request: crate::DescribeGeneralResourceQuotasRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeGeneralResourceQuotasResponse>> {
        let req = new_sdk_request("DescribeGeneralResourceQuotas", request);
        self.execute(req).await
    }
}
