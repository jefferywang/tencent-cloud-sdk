//! 资源预留券相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateReservedInstances 预留券实例的购买会预先扣除本次实例购买所需金额，在调用本接口前请确保账户余额充足。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/99167>
    pub async fn create_reserved_instances(
        &self,
        request: crate::CreateReservedInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::CreateReservedInstancesResponse>> {
        let req = new_sdk_request("CreateReservedInstances", request).with_client_token_retry();
        self.execute(req).await
    }

    /// DeleteReservedInstances 预留券实例如符合退还规则，可通过本接口主动退还。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/99166>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_reserved_instances(
        &self,
        request: crate::DeleteReservedInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteReservedInstances", request);
        self.execute_no_data(req).await
    }

    /// DescribePodDeductionRate 查询各个规格的 Pod 的抵扣率
    /// 官方文档：<https://cloud.tencent.com/document/product/457/99165>
    pub async fn describe_pod_deduction_rate(
        &self,
        request: crate::DescribePodDeductionRateRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePodDeductionRateResponse>> {
        let req = new_sdk_request("DescribePodDeductionRate", request);
        self.execute(req).await
    }

    /// DescribePodsBySpec 查询可以用预留券抵扣的 Pod 信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/99164>
    pub async fn describe_pods_by_spec(
        &self,
        request: crate::DescribePodsBySpecRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePodsBySpecResponse>> {
        let req = new_sdk_request("DescribePodsBySpec", request);
        self.execute(req).await
    }

    /// DescribeRIUtilizationDetail 预留实例用量查询
    /// 官方文档：<https://cloud.tencent.com/document/product/457/99163>
    pub async fn describe_ri_utilization_detail(
        &self,
        request: crate::DescribeRIUtilizationDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRIUtilizationDetailResponse>> {
        let req = new_sdk_request("DescribeRIUtilizationDetail", request);
        self.execute(req).await
    }

    /// DescribeReservedInstanceUtilizationRate 查询各种规格类型的预留券使用率
    /// 官方文档：<https://cloud.tencent.com/document/product/457/109337>
    pub async fn describe_reserved_instance_utilization_rate(
        &self,
        request: crate::DescribeReservedInstanceUtilizationRateRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeReservedInstanceUtilizationRateResponse>> {
        let req = new_sdk_request("DescribeReservedInstanceUtilizationRate", request);
        self.execute(req).await
    }

    /// DescribeReservedInstances 查询预留实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/99162>
    pub async fn describe_reserved_instances(
        &self,
        request: crate::DescribeReservedInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeReservedInstancesResponse>> {
        let req = new_sdk_request("DescribeReservedInstances", request);
        self.execute(req).await
    }

    /// ModifyReservedInstanceScope 修改预留券的抵扣范围，抵扣范围取值：Region、Zone 和 Node。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/99161>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_reserved_instance_scope(
        &self,
        request: crate::ModifyReservedInstanceScopeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyReservedInstanceScope", request);
        self.execute_no_data(req).await
    }

    /// RenewReservedInstances 续费时请确保账户余额充足。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/99158>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn renew_reserved_instances(
        &self,
        request: crate::RenewReservedInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RenewReservedInstances", request).with_client_token_retry();
        self.execute_no_data(req).await
    }
}
