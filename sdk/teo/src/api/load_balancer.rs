//! 负载均衡相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateLoadBalancer 创建负载均衡实例。详情请参考
    /// [快速创建负载均衡实例](https://cloud.tencent.com/document/product/1552/104223)。负载均衡功能内测中，如您需要使用请
    /// [联系我们](https://cloud.tencent.com/online-service)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111970>
    pub async fn create_load_balancer(
        &self,
        request: crate::CreateLoadBalancerRequest,
    ) -> SdkResult<SdkResponse<crate::CreateLoadBalancerResponse>> {
        let req = new_sdk_request("CreateLoadBalancer", request);
        self.execute(req).await
    }

    /// CreateOriginGroup 创建源站组，以源站组的方式管理业务源站。此处配置的源站组可于**添加加速域名**和**四层代理**等功能中引用。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80598>
    pub async fn create_origin_group(
        &self,
        request: crate::CreateOriginGroupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateOriginGroupResponse>> {
        let req = new_sdk_request("CreateOriginGroup", request);
        self.execute(req).await
    }

    /// DeleteLoadBalancer 删除负载均衡实例，若负载均衡示例被其他服务（例如：四层代理等）引用的时候，示例无法被删除，需要先解除引用关系。负载均衡功能内测中，如您需要使用请
    /// [联系我们](https://cloud.tencent.com/online-service)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111973>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_load_balancer(
        &self,
        request: crate::DeleteLoadBalancerRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteLoadBalancer", request);
        self.execute_no_data(req).await
    }

    /// DeleteOriginGroup 删除源站组，若源站组仍然被服务（例如：四层代理，域名服务，负载均衡，规则引起）引用，将不允许删除。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80596>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_origin_group(
        &self,
        request: crate::DeleteOriginGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteOriginGroup", request);
        self.execute_no_data(req).await
    }

    /// DescribeLoadBalancerList 查询负载均衡实例列表。负载均衡功能内测中，如您需要使用请
    /// [联系我们](https://cloud.tencent.com/online-service)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111972>
    pub async fn describe_load_balancer_list(
        &self,
        request: crate::DescribeLoadBalancerListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLoadBalancerListResponse>> {
        let req = new_sdk_request("DescribeLoadBalancerList", request);
        self.execute(req).await
    }

    /// DescribeOriginGroup 获取源站组列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80594>
    pub async fn describe_origin_group(
        &self,
        request: crate::DescribeOriginGroupRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeOriginGroupResponse>> {
        let req = new_sdk_request("DescribeOriginGroup", request);
        self.execute(req).await
    }

    /// DescribeOriginGroupHealthStatus 查询负载均衡实例下源站组健康状态。负载均衡功能内测中，如您需要使用请
    /// [联系我们](https://cloud.tencent.com/online-service)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111971>
    pub async fn describe_origin_group_health_status(
        &self,
        request: crate::DescribeOriginGroupHealthStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeOriginGroupHealthStatusResponse>> {
        let req = new_sdk_request("DescribeOriginGroupHealthStatus", request);
        self.execute(req).await
    }

    /// ModifyLoadBalancer 修改负载均衡实例配置。负载均衡功能内测中，如您需要使用请
    /// [联系我们](https://cloud.tencent.com/online-service)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111969>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_load_balancer(
        &self,
        request: crate::ModifyLoadBalancerRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyLoadBalancer", request);
        self.execute_no_data(req).await
    }

    /// ModifyOriginGroup 修改源站组配置，新提交的源站记录将会覆盖原有源站组中的源站记录。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80592>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_origin_group(
        &self,
        request: crate::ModifyOriginGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyOriginGroup", request);
        self.execute_no_data(req).await
    }
}
