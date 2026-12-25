//! 专用宿主机相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// AllocateHosts 本接口 (AllocateHosts) 用于创建一个或多个指定配置的CDH实例。
    /// 当HostChargeType为PREPAID时，必须指定HostChargePrepaid参数。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/16473>
    pub async fn allocate_hosts(
        &self,
        request: crate::AllocateHostsRequest,
    ) -> SdkResult<SdkResponse<crate::AllocateHostsResponse>> {
        let req = new_sdk_request("AllocateHosts", request).with_client_token_retry();
        self.execute(req).await
    }

    /// DescribeHosts 本接口 (DescribeHosts) 用于获取一个或多个CDH实例的详细信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/16474>
    pub async fn describe_hosts(
        &self,
        request: crate::DescribeHostsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostsResponse>> {
        let req = new_sdk_request("DescribeHosts", request);
        self.execute(req).await
    }

    /// InquiryPriceRenewHosts 本接口 (InquiryPriceRenewHosts) 用于续费包年包月`CDH`实例询价。 只支持查询包年包月`CDH`实例的续费价格。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/84595>
    pub async fn inquiry_price_renew_hosts(
        &self,
        request: crate::InquiryPriceRenewHostsRequest,
    ) -> SdkResult<SdkResponse<crate::InquiryPriceRenewHostsResponse>> {
        let req = new_sdk_request("InquiryPriceRenewHosts", request);
        self.execute(req).await
    }

    /// ModifyHostsAttribute
    /// 本接口（ModifyHostsAttribute）用于修改CDH实例的属性，如实例名称和续费标记等。参数HostName和RenewFlag必须设置其中一个，但不能同时设置。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/16475>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_hosts_attribute(
        &self,
        request: crate::ModifyHostsAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyHostsAttribute", request);
        self.execute_no_data(req).await
    }

    /// RenewHosts 本接口 (RenewHosts) 用于续费包年包月CDH实例。 只支持操作包年包月实例，否则操作会以特定[错误码](#6.-.E9.94.99.E8.AF.AF.E7.A0.81)返回。
    /// 续费时请确保账户余额充足。可通过[`DescribeAccountBalance`](https://cloud.tencent.com/document/product/555/20253)接口查询账户余额。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/16476>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn renew_hosts(
        &self,
        request: crate::RenewHostsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RenewHosts", request);
        self.execute_no_data(req).await
    }
}
