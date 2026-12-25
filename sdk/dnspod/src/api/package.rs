//! 套餐及增值服务相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1427/56194>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateAndPayDeal DNSPod商品下单并支付
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/129754>
    pub async fn create_and_pay_deal(
        &self,
        request: crate::CreateAndPayDealRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAndPayDealResponse>> {
        let req = new_sdk_request("CreateAndPayDeal", request).with_client_token_retry();
        self.execute(req).await
    }

    /// CreateDeal DNSPod商品下单
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/75921>
    pub async fn create_deal(
        &self,
        request: crate::CreateDealRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDealResponse>> {
        let req = new_sdk_request("CreateDeal", request);
        self.execute(req).await
    }

    /// DescribeDomainVipList 获取套餐列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/119491>
    pub async fn describe_domain_vip_list(
        &self,
        request: crate::DescribeDomainVipListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainVipListResponse>> {
        let req = new_sdk_request("DescribeDomainVipList", request);
        self.execute(req).await
    }

    /// DescribePackageDetail 获取各套餐配置详情
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/86551>
    pub async fn describe_package_detail(
        &self,
        request: crate::DescribePackageDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePackageDetailResponse>> {
        let req = new_sdk_request("DescribePackageDetail", request);
        self.execute(req).await
    }

    /// DescribeVASStatistic 获取域名增值服务用量
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/86550>
    pub async fn describe_vas_statistic(
        &self,
        request: crate::DescribeVASStatisticRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeVASStatisticResponse>> {
        let req = new_sdk_request("DescribeVASStatistic", request);
        self.execute(req).await
    }

    /// ModifyPackageAutoRenew DNS 解析套餐自动续费设置
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/75920>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_package_auto_renew(
        &self,
        request: crate::ModifyPackageAutoRenewRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPackageAutoRenew", request);
        self.execute_no_data(req).await
    }

    /// ModifyPackageDomain 套餐绑定、解绑、更换域名
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/126200>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_package_domain(
        &self,
        request: crate::ModifyPackageDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPackageDomain", request);
        self.execute_no_data(req).await
    }

    /// ModifyVasAutoRenewStatus 增值服务自动续费设置
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/75919>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_vas_auto_renew_status(
        &self,
        request: crate::ModifyVasAutoRenewStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyVasAutoRenewStatus", request);
        self.execute_no_data(req).await
    }

    /// PayOrderWithBalance DNSPod商品余额支付
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/75918>
    pub async fn pay_order_with_balance(
        &self,
        request: crate::PayOrderWithBalanceRequest,
    ) -> SdkResult<SdkResponse<crate::PayOrderWithBalanceResponse>> {
        let req = new_sdk_request("PayOrderWithBalance", request);
        self.execute(req).await
    }

    /// DescribeVasList 获取增值服务列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/119490>
    pub async fn describe_vas_list(
        &self,
        request: crate::DescribeVasListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeVasListResponse>> {
        let req = new_sdk_request("DescribeVasList", request);
        self.execute(req).await
    }
}
