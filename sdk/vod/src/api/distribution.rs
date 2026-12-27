//! 分发相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeDefaultDistributionConfig 查询默认分发配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/104040>
    pub async fn describe_default_distribution_config(
        &self,
        request: crate::DescribeDefaultDistributionConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDefaultDistributionConfigResponse>> {
        let req = new_sdk_request("DescribeDefaultDistributionConfig", request);
        self.execute(req).await
    }

    /// ModifyDefaultDistributionConfig 修改默认分发配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/104039>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_default_distribution_config(
        &self,
        request: crate::ModifyDefaultDistributionConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDefaultDistributionConfig", request);
        self.execute_no_data(req).await
    }

    /// DescribeDrmKeyProviderInfo 查询 DRM 密钥提供商信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/79586>
    pub async fn describe_drm_key_provider_info(
        &self,
        request: crate::DescribeDrmKeyProviderInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDrmKeyProviderInfoResponse>> {
        let req = new_sdk_request("DescribeDrmKeyProviderInfo", request);
        self.execute(req).await
    }

    /// PushUrlCache 预热URL。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/35481>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn push_url_cache(
        &self,
        request: crate::PushUrlCacheRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("PushUrlCache", request);
        self.execute_no_data(req).await
    }

    /// RefreshUrlCache 刷新URL。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/75729>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn refresh_url_cache(
        &self,
        request: crate::RefreshUrlCacheRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RefreshUrlCache", request);
        self.execute_no_data(req).await
    }

    /// SetDrmKeyProviderInfo 设置 DRM 密钥提供商信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/79585>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn set_drm_key_provider_info(
        &self,
        request: crate::SetDrmKeyProviderInfoRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("SetDrmKeyProviderInfo", request);
        self.execute_no_data(req).await
    }
}
