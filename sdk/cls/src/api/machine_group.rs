//! 机器组与 Agent 采集相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建机器组（CreateMachineGroup）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56440>
    pub async fn create_machine_group(
        &self,
        request: crate::CreateMachineGroupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateMachineGroupResponse>> {
        let req = new_sdk_request("CreateMachineGroup", request);
        self.execute(req).await
    }

    /// 删除机器组（DeleteMachineGroup）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56439>
    pub async fn delete_machine_group(
        &self,
        request: crate::DeleteMachineGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteMachineGroup", request);
        self.execute_no_data(req).await
    }

    /// 修改机器组（ModifyMachineGroup）。
    ///
    /// 修改接口会用本次合法入参直接覆盖历史数据，请谨慎调用。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56436>
    pub async fn modify_machine_group(
        &self,
        request: crate::ModifyMachineGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMachineGroup", request);
        self.execute_no_data(req).await
    }

    /// 获取机器组信息列表（DescribeMachineGroups）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56438>
    pub async fn describe_machine_groups(
        &self,
        request: crate::DescribeMachineGroupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMachineGroupsResponse>> {
        let req = new_sdk_request("DescribeMachineGroups", request);
        self.execute(req).await
    }

    /// 获取指定机器组下的机器状态（DescribeMachines）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56437>
    pub async fn describe_machines(
        &self,
        request: crate::DescribeMachinesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMachinesResponse>> {
        let req = new_sdk_request("DescribeMachines", request);
        self.execute(req).await
    }

    /// 添加机器组信息（AddMachineGroupInfo）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/82425>
    pub async fn add_machine_group_info(
        &self,
        request: crate::AddMachineGroupInfoRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AddMachineGroupInfo", request);
        self.execute_no_data(req).await
    }

    /// 删除机器组信息（DeleteMachineGroupInfo）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/82424>
    pub async fn delete_machine_group_info(
        &self,
        request: crate::DeleteMachineGroupInfoRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteMachineGroupInfo", request);
        self.execute_no_data(req).await
    }

    /// 获取 Agent 对应的采集配置（DescribeAgentConfigs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134205>
    pub async fn describe_agent_configs(
        &self,
        request: crate::DescribeAgentConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAgentConfigsResponse>> {
        let req = new_sdk_request("DescribeAgentConfigs", request);
        self.execute(req).await
    }
}
