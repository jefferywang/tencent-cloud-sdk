//! 日志采集配置相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建采集规则配置（CreateConfig）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58620>
    pub async fn create_config(
        &self,
        request: crate::CreateConfigRequest,
    ) -> SdkResult<SdkResponse<crate::CreateConfigResponse>> {
        let req = new_sdk_request("CreateConfig", request);
        self.execute(req).await
    }

    /// 删除采集规则配置（DeleteConfig）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58619>
    pub async fn delete_config(
        &self,
        request: crate::DeleteConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteConfig", request);
        self.execute_no_data(req).await
    }

    /// 修改采集规则配置（ModifyConfig）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58614>
    pub async fn modify_config(
        &self,
        request: crate::ModifyConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyConfig", request);
        self.execute_no_data(req).await
    }

    /// 获取采集规则配置（DescribeConfigs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58616>
    pub async fn describe_configs(
        &self,
        request: crate::DescribeConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConfigsResponse>> {
        let req = new_sdk_request("DescribeConfigs", request);
        self.execute(req).await
    }

    /// 应用采集配置到指定机器组（ApplyConfigToMachineGroup）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58621>
    pub async fn apply_config_to_machine_group(
        &self,
        request: crate::ApplyConfigToMachineGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ApplyConfigToMachineGroup", request);
        self.execute_no_data(req).await
    }

    /// 删除应用到机器组的采集配置（DeleteConfigFromMachineGroup）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58618>
    pub async fn delete_config_from_machine_group(
        &self,
        request: crate::DeleteConfigFromMachineGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteConfigFromMachineGroup", request);
        self.execute_no_data(req).await
    }

    /// 获取采集规则配置所绑定的机器组（DescribeConfigMachineGroups）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58617>
    pub async fn describe_config_machine_groups(
        &self,
        request: crate::DescribeConfigMachineGroupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConfigMachineGroupsResponse>> {
        let req = new_sdk_request("DescribeConfigMachineGroups", request);
        self.execute(req).await
    }

    /// 获取机器组绑定的采集规则配置（DescribeMachineGroupConfigs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58615>
    pub async fn describe_machine_group_configs(
        &self,
        request: crate::DescribeMachineGroupConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMachineGroupConfigsResponse>> {
        let req = new_sdk_request("DescribeMachineGroupConfigs", request);
        self.execute(req).await
    }

    /// 删除特殊采集规则配置（DeleteConfigExtra）。
    ///
    /// 特殊采集配置应用于自建 K8S 环境的采集 Agent。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/71165>
    pub async fn delete_config_extra(
        &self,
        request: crate::DeleteConfigExtraRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteConfigExtra", request);
        self.execute_no_data(req).await
    }

    /// 获取特殊采集配置（DescribeConfigExtras）。
    ///
    /// 特殊采集配置应用于自建 K8S 环境的采集 Agent。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/71164>
    pub async fn describe_config_extras(
        &self,
        request: crate::DescribeConfigExtrasRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConfigExtrasResponse>> {
        let req = new_sdk_request("DescribeConfigExtras", request);
        self.execute(req).await
    }

    /// 创建特殊采集配置任务（CreateConfigExtra）。
    ///
    /// 特殊采集配置应用于自建 K8S 环境的采集 Agent。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/71166>
    pub async fn create_config_extra(
        &self,
        request: crate::CreateConfigExtraRequest,
    ) -> SdkResult<SdkResponse<crate::CreateConfigExtraResponse>> {
        let req = new_sdk_request("CreateConfigExtra", request);
        self.execute(req).await
    }

    /// 修改特殊采集配置任务（ModifyConfigExtra）。
    ///
    /// 特殊采集配置应用于自建 K8S 环境的采集 Agent。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/71163>
    pub async fn modify_config_extra(
        &self,
        request: crate::ModifyConfigExtraRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyConfigExtra", request);
        self.execute_no_data(req).await
    }
}
