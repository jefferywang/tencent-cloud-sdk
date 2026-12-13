//! 套餐相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeBlueprintBundles 本接口(DescribeBlueprintBundles)用于查询镜像所对应的套餐。当前仅支持查询镜像类型为游戏专区的镜像ID。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/135327>
    pub async fn describe_blueprint_bundles(
        &self,
        request: crate::DescribeBlueprintBundlesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBlueprintBundlesResponse>> {
        let req = new_sdk_request("DescribeBlueprintBundles", request);
        self.execute(req).await
    }

    /// DescribeBundleDiscount 本接口（DescribeBundleDiscount）用于查询套餐折扣信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55627>
    pub async fn describe_bundle_discount(
        &self,
        request: crate::DescribeBundleDiscountRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBundleDiscountResponse>> {
        let req = new_sdk_request("DescribeBundleDiscount", request);
        self.execute(req).await
    }

    /// DescribeBundles 本接口（DescribeBundles）用于查询套餐信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/47575>
    pub async fn describe_bundles(
        &self,
        request: crate::DescribeBundlesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBundlesResponse>> {
        let req = new_sdk_request("DescribeBundles", request);
        self.execute(req).await
    }
}
