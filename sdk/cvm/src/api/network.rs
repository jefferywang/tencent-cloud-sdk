//! 网络相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeInstanceInternetBandwidthConfigs 本接口 (DescribeInstanceInternetBandwidthConfigs)
    /// 用于查询实例带宽配置。 只支持查询`BANDWIDTH_PREPAID`（ 预付费按带宽结算 ）计费模式的带宽配置。 接口返回实例的所有带宽配置信息（包含历史的带宽配置信息）。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15734>
    pub async fn describe_instance_internet_bandwidth_configs(
        &self,
        request: crate::DescribeInstanceInternetBandwidthConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstanceInternetBandwidthConfigsResponse>> {
        let req = new_sdk_request("DescribeInstanceInternetBandwidthConfigs", request);
        self.execute(req).await
    }

    /// DescribeInternetChargeTypeConfigs 本接口（DescribeInternetChargeTypeConfigs）用于查询网络的计费类型。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15729>
    pub async fn describe_internet_charge_type_configs(
        &self,
        request: crate::DescribeInternetChargeTypeConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInternetChargeTypeConfigsResponse>> {
        let req = new_sdk_request("DescribeInternetChargeTypeConfigs", request);
        self.execute(req).await
    }

    /// InquiryPriceResetInstancesInternetMaxBandwidth 本接口
    /// (InquiryPriceResetInstancesInternetMaxBandwidth) 用于调整实例公网带宽上限询价。
    /// 不同机型带宽上限范围不一致，具体限制详见[公网带宽上限](https://cloud.tencent.com/document/product/213/12523)。
    /// 对于`BANDWIDTH_PREPAID`计费方式的带宽，目前不支持调小带宽，且需要输入参数`StartTime`和`EndTime`，指定调整后的带宽的生效时间段。在这种场景下会涉及扣费，请确保账户余额充足。可通过
    /// [DescribeAccountBalance](https://cloud.tencent.com/document/product/555/20253) 接口查询账户余额。 对于
    /// `TRAFFIC_POSTPAID_BY_HOUR`、 `BANDWIDTH_POSTPAID_BY_HOUR` 和 `BANDWIDTH_PACKAGE`
    /// 计费方式的带宽，使用该接口调整带宽上限是实时生效的，可以在带宽允许的范围内调大或者调小带宽，不支持输入参数 `StartTime` 和 `EndTime` 。
    /// 接口不支持调整`BANDWIDTH_POSTPAID_BY_MONTH`计费方式的带宽。 接口不支持批量调整 `BANDWIDTH_PREPAID` 和
    /// `BANDWIDTH_POSTPAID_BY_HOUR` 计费方式的带宽。
    /// 接口不支持批量调整混合计费方式的带宽。例如不支持同时调整`TRAFFIC_POSTPAID_BY_HOUR`和`BANDWIDTH_PACKAGE`计费方式的带宽。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15732>
    pub async fn inquiry_price_reset_instances_internet_max_bandwidth(
        &self,
        request: crate::InquiryPriceResetInstancesInternetMaxBandwidthRequest,
    ) -> SdkResult<SdkResponse<crate::InquiryPriceResetInstancesInternetMaxBandwidthResponse>> {
        let req = new_sdk_request("InquiryPriceResetInstancesInternetMaxBandwidth", request);
        self.execute(req).await
    }

    /// ModifyInstancesVpcAttribute 本接口(ModifyInstancesVpcAttribute)用于修改实例vpc属性，如私有网络IP。
    /// 此操作默认会关闭实例，完成后再启动。
    /// 当指定私有网络ID和子网ID（子网必须在实例所在的可用区）与指定实例所在私有网络不一致时，会将实例迁移至指定的私有网络的子网下。执行此操作前请确保指定的实例上没有绑定[弹性网卡](https://cloud.tencent.com/document/product/215/128410)和[负载均衡](https://cloud.tencent.com/document/product/214)。
    /// 实例操作结果可以通过调用 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15750>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_instances_vpc_attribute(
        &self,
        request: crate::ModifyInstancesVpcAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstancesVpcAttribute", request);
        self.execute_no_data(req).await
    }

    /// ResetInstancesInternetMaxBandwidth 本接口 (ResetInstancesInternetMaxBandwidth) 用于调整实例公网带宽上限。
    /// 不同机型带宽上限范围不一致，具体限制详见[公网带宽上限](https://cloud.tencent.com/document/product/213/12523)。 对于
    /// `BANDWIDTH_PREPAID` 计费方式的带宽，需要输入参数 `StartTime` 和 `EndTime`
    /// ，指定调整后的带宽的生效时间段。在这种场景下目前不支持调小带宽，会涉及扣费，请确保账户余额充足。可通过
    /// [DescribeAccountBalance](https://cloud.tencent.com/document/product/555/20253)接口查询账户余额。 对于
    /// `TRAFFIC_POSTPAID_BY_HOUR` 、 `BANDWIDTH_POSTPAID_BY_HOUR` 和 `BANDWIDTH_PACKAGE`
    /// 计费方式的带宽，使用该接口调整带宽上限是实时生效的，可以在带宽允许的范围内调大或者调小带宽，不支持输入参数 `StartTime` 和 `EndTime` 。 接口不支持调整
    /// `BANDWIDTH_POSTPAID_BY_MONTH` 计费方式的带宽。 接口不支持批量调整 `BANDWIDTH_PREPAID` 和
    /// `BANDWIDTH_POSTPAID_BY_HOUR` 计费方式的带宽。 接口不支持批量调整混合计费方式的带宽。例如不支持同时调整 `TRAFFIC_POSTPAID_BY_HOUR` 和
    /// `BANDWIDTH_PACKAGE` 计费方式的带宽。 实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15721>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn reset_instances_internet_max_bandwidth(
        &self,
        request: crate::ResetInstancesInternetMaxBandwidthRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResetInstancesInternetMaxBandwidth", request);
        self.execute_no_data(req).await
    }
}
