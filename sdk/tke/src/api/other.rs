//! 其他接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateCLSLogConfig 创建日志采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/102410>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_cls_log_config(
        &self,
        request: crate::CreateCLSLogConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateCLSLogConfig", request);
        self.execute_no_data(req).await
    }

    /// DeleteLogConfigs 删除集群内采集规则
    /// 官方文档：<https://cloud.tencent.com/document/product/457/111089>
    pub async fn delete_log_configs(
        &self,
        request: crate::DeleteLogConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteLogConfigsResponse>> {
        let req = new_sdk_request("DeleteLogConfigs", request);
        self.execute(req).await
    }

    /// DescribeControlPlaneLogs 查询插件日志采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/126445>
    pub async fn describe_control_plane_logs(
        &self,
        request: crate::DescribeControlPlaneLogsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeControlPlaneLogsResponse>> {
        let req = new_sdk_request("DescribeControlPlaneLogs", request);
        self.execute(req).await
    }

    /// DescribeImages 获取镜像信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/42941>
    pub async fn describe_images(
        &self,
        request: crate::DescribeImagesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImagesResponse>> {
        let req = new_sdk_request("DescribeImages", request);
        self.execute(req).await
    }

    /// DescribeLogConfigs 查询日志采集规则
    /// 官方文档：<https://cloud.tencent.com/document/product/457/111168>
    pub async fn describe_log_configs(
        &self,
        request: crate::DescribeLogConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLogConfigsResponse>> {
        let req = new_sdk_request("DescribeLogConfigs", request);
        self.execute(req).await
    }

    /// DescribeLogSwitches 查询集群日志（审计、事件、普通日志）开关列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/102050>
    pub async fn describe_log_switches(
        &self,
        request: crate::DescribeLogSwitchesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLogSwitchesResponse>> {
        let req = new_sdk_request("DescribeLogSwitches", request);
        self.execute(req).await
    }

    /// DescribeMasterComponent
    /// 进行master组件停机故障演练时，获取master组件运行状态，支持kube-apiserver、kube-scheduler、kube-controller-manager
    /// 官方文档：<https://cloud.tencent.com/document/product/457/119713>
    pub async fn describe_master_component(
        &self,
        request: crate::DescribeMasterComponentRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMasterComponentResponse>> {
        let req = new_sdk_request("DescribeMasterComponent", request);
        self.execute(req).await
    }

    /// DescribeOSImages 获取OS聚合信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/117354>
    pub async fn describe_os_images(
        &self,
        request: crate::DescribeOSImagesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeOSImagesResponse>> {
        let req = new_sdk_request("DescribeOSImages", request);
        self.execute(req).await
    }

    /// DescribeRegions 获取容器服务支持的所有地域
    /// 官方文档：<https://cloud.tencent.com/document/product/457/42940>
    pub async fn describe_regions(
        &self,
        request: crate::DescribeRegionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRegionsResponse>> {
        let req = new_sdk_request("DescribeRegions", request);
        self.execute(req).await
    }

    /// DescribeVersions 获取集群版本信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/59513>
    pub async fn describe_versions(
        &self,
        request: crate::DescribeVersionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeVersionsResponse>> {
        let req = new_sdk_request("DescribeVersions", request);
        self.execute(req).await
    }

    /// DisableControlPlaneLogs 删除插件日志采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/126444>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn disable_control_plane_logs(
        &self,
        request: crate::DisableControlPlaneLogsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisableControlPlaneLogs", request);
        self.execute_no_data(req).await
    }

    /// DisableEventPersistence 关闭事件持久化功能
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73905>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn disable_event_persistence(
        &self,
        request: crate::DisableEventPersistenceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisableEventPersistence", request);
        self.execute_no_data(req).await
    }

    /// EnableControlPlaneLogs 创建插件日志采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/126443>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn enable_control_plane_logs(
        &self,
        request: crate::EnableControlPlaneLogsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EnableControlPlaneLogs", request);
        self.execute_no_data(req).await
    }

    /// EnableEventPersistence 开启事件持久化功能
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73904>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn enable_event_persistence(
        &self,
        request: crate::EnableEventPersistenceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EnableEventPersistence", request);
        self.execute_no_data(req).await
    }

    /// InstallLogAgent 在TKE集群中安装CLS日志采集组件
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73903>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn install_log_agent(
        &self,
        request: crate::InstallLogAgentRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("InstallLogAgent", request);
        self.execute_no_data(req).await
    }

    /// ModifyLogConfig 修改日志采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/130677>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_log_config(
        &self,
        request: crate::ModifyLogConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyLogConfig", request);
        self.execute_no_data(req).await
    }

    /// ModifyMasterComponent
    /// 修改master组件，支持kube-apiserver、kube-scheduler、kube-controller-manager副本数调整为0和恢复
    /// 官方文档：<https://cloud.tencent.com/document/product/457/119712>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_master_component(
        &self,
        request: crate::ModifyMasterComponentRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMasterComponent", request);
        self.execute_no_data(req).await
    }

    /// UninstallLogAgent 从TKE集群中卸载CLS日志采集组件
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73902>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn uninstall_log_agent(
        &self,
        request: crate::UninstallLogAgentRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UninstallLogAgent", request);
        self.execute_no_data(req).await
    }
}
