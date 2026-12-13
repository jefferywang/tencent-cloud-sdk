//! Docker容器相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeDockerActivities 查询实例内的Docker活动列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95476>
    pub async fn describe_docker_activities(
        &self,
        request: crate::DescribeDockerActivitiesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDockerActivitiesResponse>> {
        let req = new_sdk_request("DescribeDockerActivities", request);
        self.execute(req).await
    }

    /// DescribeDockerContainerConfiguration 查询实例内的Docker容器配置信息
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95475>
    pub async fn describe_docker_container_configuration(
        &self,
        request: crate::DescribeDockerContainerConfigurationRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDockerContainerConfigurationResponse>> {
        let req = new_sdk_request("DescribeDockerContainerConfiguration", request);
        self.execute(req).await
    }

    /// DescribeDockerContainerDetail 查询实例内的Docker容器详情
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95474>
    pub async fn describe_docker_container_detail(
        &self,
        request: crate::DescribeDockerContainerDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDockerContainerDetailResponse>> {
        let req = new_sdk_request("DescribeDockerContainerDetail", request);
        self.execute(req).await
    }

    /// DescribeDockerContainers 查询实例内的容器列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95473>
    pub async fn describe_docker_containers(
        &self,
        request: crate::DescribeDockerContainersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDockerContainersResponse>> {
        let req = new_sdk_request("DescribeDockerContainers", request);
        self.execute(req).await
    }

    /// ModifyDockerContainer 修改实例内的Docker容器，之后可以通过返回的ActivityId调用DescribeDockerActivities接口查询重建情况。
    /// 请注意：本接口会重新创建并运行实例内的Docker容器。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95472>
    pub async fn modify_docker_container(
        &self,
        request: crate::ModifyDockerContainerRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyDockerContainerResponse>> {
        let req = new_sdk_request("ModifyDockerContainer", request);
        self.execute(req).await
    }

    /// RemoveDockerContainers
    /// 删除实例内的Docker容器，之后可以通过返回的ActivityId调用[DescribeDockerActivities](https://cloud.tencent.com/document/product/1207/95476)接口查询删除情况。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95471>
    pub async fn remove_docker_containers(
        &self,
        request: crate::RemoveDockerContainersRequest,
    ) -> SdkResult<SdkResponse<crate::RemoveDockerContainersResponse>> {
        let req = new_sdk_request("RemoveDockerContainers", request);
        self.execute(req).await
    }

    /// RenameDockerContainer
    /// 重命名实例内的Docker容器，之后可以通过返回的ActivityId调用[DescribeDockerActivities](https://cloud.tencent.com/document/product/1207/95476)接口查询重命名情况。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95470>
    pub async fn rename_docker_container(
        &self,
        request: crate::RenameDockerContainerRequest,
    ) -> SdkResult<SdkResponse<crate::RenameDockerContainerResponse>> {
        let req = new_sdk_request("RenameDockerContainer", request);
        self.execute(req).await
    }

    /// RerunDockerContainer
    /// 重新创建并运行实例内的Docker容器，之后可以通过返回的ActivityId调用[DescribeDockerActivities](https://cloud.tencent.com/document/product/1207/95476)接口查询重建情况。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95469>
    pub async fn rerun_docker_container(
        &self,
        request: crate::RerunDockerContainerRequest,
    ) -> SdkResult<SdkResponse<crate::RerunDockerContainerResponse>> {
        let req = new_sdk_request("RerunDockerContainer", request);
        self.execute(req).await
    }

    /// RestartDockerContainers
    /// 重启实例内的Docker容器，之后可以通过返回的ActivityId调用[DescribeDockerActivities](https://cloud.tencent.com/document/product/1207/95476)接口查询重启情况。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95468>
    pub async fn restart_docker_containers(
        &self,
        request: crate::RestartDockerContainersRequest,
    ) -> SdkResult<SdkResponse<crate::RestartDockerContainersResponse>> {
        let req = new_sdk_request("RestartDockerContainers", request);
        self.execute(req).await
    }

    /// RunDockerContainers 创建并运行多个Docker容器，之后可以通过返回的ActivityIds调用DescribeDockerActivities接口查询创建情况。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95467>
    pub async fn run_docker_containers(
        &self,
        request: crate::RunDockerContainersRequest,
    ) -> SdkResult<SdkResponse<crate::RunDockerContainersResponse>> {
        let req = new_sdk_request("RunDockerContainers", request);
        self.execute(req).await
    }

    /// StartDockerContainers
    /// 启动实例内的Docker容器，之后可以通过返回的ActivityId调用[DescribeDockerActivities](https://cloud.tencent.com/document/product/1207/95476)接口查询启动情况。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95466>
    pub async fn start_docker_containers(
        &self,
        request: crate::StartDockerContainersRequest,
    ) -> SdkResult<SdkResponse<crate::StartDockerContainersResponse>> {
        let req = new_sdk_request("StartDockerContainers", request);
        self.execute(req).await
    }

    /// StopDockerContainers
    /// 停止实例内的Docker容器，之后可以通过返回的ActivityId调用[DescribeDockerActivities](https://cloud.tencent.com/document/product/1207/95476)接口查询停止情况。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/95465>
    pub async fn stop_docker_containers(
        &self,
        request: crate::StopDockerContainersRequest,
    ) -> SdkResult<SdkResponse<crate::StopDockerContainersResponse>> {
        let req = new_sdk_request("StopDockerContainers", request);
        self.execute(req).await
    }
}
