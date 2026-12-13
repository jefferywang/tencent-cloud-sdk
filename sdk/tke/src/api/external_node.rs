//! 注册节点相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateExternalNodePool 创建注册节点池
    /// 官方文档：<https://cloud.tencent.com/document/product/457/129229>
    pub async fn create_external_node_pool(
        &self,
        request: crate::CreateExternalNodePoolRequest,
    ) -> SdkResult<SdkResponse<crate::CreateExternalNodePoolResponse>> {
        let req = new_sdk_request("CreateExternalNodePool", request);
        self.execute(req).await
    }

    /// DeleteExternalNode 删除注册节点
    /// 官方文档：<https://cloud.tencent.com/document/product/457/129228>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_external_node(
        &self,
        request: crate::DeleteExternalNodeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteExternalNode", request);
        self.execute_no_data(req).await
    }

    /// DeleteExternalNodePool 删除注册节点池
    /// 官方文档：<https://cloud.tencent.com/document/product/457/129227>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_external_node_pool(
        &self,
        request: crate::DeleteExternalNodePoolRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteExternalNodePool", request);
        self.execute_no_data(req).await
    }

    /// DescribeExternalNode 查看注册节点列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/129226>
    pub async fn describe_external_node(
        &self,
        request: crate::DescribeExternalNodeRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeExternalNodeResponse>> {
        let req = new_sdk_request("DescribeExternalNode", request);
        self.execute(req).await
    }

    /// DescribeExternalNodePools 查看注册节点池列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/129225>
    pub async fn describe_external_node_pools(
        &self,
        request: crate::DescribeExternalNodePoolsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeExternalNodePoolsResponse>> {
        let req = new_sdk_request("DescribeExternalNodePools", request);
        self.execute(req).await
    }

    /// DescribeExternalNodeScript 获取注册节点初始化脚本
    /// 官方文档：<https://cloud.tencent.com/document/product/457/129224>
    pub async fn describe_external_node_script(
        &self,
        request: crate::DescribeExternalNodeScriptRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeExternalNodeScriptResponse>> {
        let req = new_sdk_request("DescribeExternalNodeScript", request);
        self.execute(req).await
    }

    /// DescribeExternalNodeSupportConfig 查看开启注册节点池配置信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/101767>
    pub async fn describe_external_node_support_config(
        &self,
        request: crate::DescribeExternalNodeSupportConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeExternalNodeSupportConfigResponse>> {
        let req = new_sdk_request("DescribeExternalNodeSupportConfig", request);
        self.execute(req).await
    }

    /// DrainExternalNode 驱逐注册节点
    /// 官方文档：<https://cloud.tencent.com/document/product/457/129223>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn drain_external_node(
        &self,
        request: crate::DrainExternalNodeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DrainExternalNode", request);
        self.execute_no_data(req).await
    }

    /// EnableExternalNodeSupport 开启注册节点池支持
    /// 官方文档：<https://cloud.tencent.com/document/product/457/129222>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn enable_external_node_support(
        &self,
        request: crate::EnableExternalNodeSupportRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EnableExternalNodeSupport", request);
        self.execute_no_data(req).await
    }

    /// ModifyExternalNodePool 修改注册节点池
    /// 官方文档：<https://cloud.tencent.com/document/product/457/129221>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_external_node_pool(
        &self,
        request: crate::ModifyExternalNodePoolRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyExternalNodePool", request);
        self.execute_no_data(req).await
    }
}
