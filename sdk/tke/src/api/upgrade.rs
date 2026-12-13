//! 升级任务相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CancelUpgradePlan 取消升级计划
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125947>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn cancel_upgrade_plan(
        &self,
        request: crate::CancelUpgradePlanRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CancelUpgradePlan", request);
        self.execute_no_data(req).await
    }

    /// CreateClusterMaintenanceWindowAndExclusions 创建集群维护时间窗口和排除项
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125946>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_cluster_maintenance_window_and_exclusions(
        &self,
        request: crate::CreateClusterMaintenanceWindowAndExclusionsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateClusterMaintenanceWindowAndExclusions", request);
        self.execute_no_data(req).await
    }

    /// CreateGlobalMaintenanceWindowAndExclusions 创建全局维护时间窗口和排除项
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125945>
    pub async fn create_global_maintenance_window_and_exclusions(
        &self,
        request: crate::CreateGlobalMaintenanceWindowAndExclusionsRequest,
    ) -> SdkResult<SdkResponse<crate::CreateGlobalMaintenanceWindowAndExclusionsResponse>> {
        let req = new_sdk_request("CreateGlobalMaintenanceWindowAndExclusions", request);
        self.execute(req).await
    }

    /// CreateRollOutSequence 创建集群发布序列
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125944>
    pub async fn create_roll_out_sequence(
        &self,
        request: crate::CreateRollOutSequenceRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRollOutSequenceResponse>> {
        let req = new_sdk_request("CreateRollOutSequence", request);
        self.execute(req).await
    }

    /// DeleteClusterMaintenanceWindowAndExclusion 删除集群维护时间窗口和排除项
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125943>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cluster_maintenance_window_and_exclusion(
        &self,
        request: crate::DeleteClusterMaintenanceWindowAndExclusionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteClusterMaintenanceWindowAndExclusion", request);
        self.execute_no_data(req).await
    }

    /// DeleteGlobalMaintenanceWindowAndExclusion 删除全集维护时间窗口和排除项
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125942>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_global_maintenance_window_and_exclusion(
        &self,
        request: crate::DeleteGlobalMaintenanceWindowAndExclusionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteGlobalMaintenanceWindowAndExclusion", request);
        self.execute_no_data(req).await
    }

    /// DeleteRollOutSequence 删除集群发布序列
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125941>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_roll_out_sequence(
        &self,
        request: crate::DeleteRollOutSequenceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRollOutSequence", request);
        self.execute_no_data(req).await
    }

    /// DescribeClusterMaintenanceWindowAndExclusions 获取集群维护时间窗口和排除项
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125940>
    pub async fn describe_cluster_maintenance_window_and_exclusions(
        &self,
        request: crate::DescribeClusterMaintenanceWindowAndExclusionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterMaintenanceWindowAndExclusionsResponse>> {
        let req = new_sdk_request("DescribeClusterMaintenanceWindowAndExclusions", request);
        self.execute(req).await
    }

    /// DescribeClusterRollOutSequenceTags 查询集群发布序列标签
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125939>
    pub async fn describe_cluster_roll_out_sequence_tags(
        &self,
        request: crate::DescribeClusterRollOutSequenceTagsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterRollOutSequenceTagsResponse>> {
        let req = new_sdk_request("DescribeClusterRollOutSequenceTags", request);
        self.execute(req).await
    }

    /// DescribeGlobalMaintenanceWindowAndExclusions 获取全局维护时间窗口和排除项
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125938>
    pub async fn describe_global_maintenance_window_and_exclusions(
        &self,
        request: crate::DescribeGlobalMaintenanceWindowAndExclusionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeGlobalMaintenanceWindowAndExclusionsResponse>> {
        let req = new_sdk_request("DescribeGlobalMaintenanceWindowAndExclusions", request);
        self.execute(req).await
    }

    /// DescribeRollOutSequences 查询集群发布序列
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125937>
    pub async fn describe_roll_out_sequences(
        &self,
        request: crate::DescribeRollOutSequencesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRollOutSequencesResponse>> {
        let req = new_sdk_request("DescribeRollOutSequences", request);
        self.execute(req).await
    }

    /// DescribeUpgradeTaskDetail 查询计划升级任务详情
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125936>
    pub async fn describe_upgrade_task_detail(
        &self,
        request: crate::DescribeUpgradeTaskDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeUpgradeTaskDetailResponse>> {
        let req = new_sdk_request("DescribeUpgradeTaskDetail", request);
        self.execute(req).await
    }

    /// DescribeUpgradeTasks 查询计划升级任务
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125935>
    pub async fn describe_upgrade_tasks(
        &self,
        request: crate::DescribeUpgradeTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeUpgradeTasksResponse>> {
        let req = new_sdk_request("DescribeUpgradeTasks", request);
        self.execute(req).await
    }

    /// ModifyClusterMaintenanceWindowAndExclusions 更新集群维护时间窗口和排除项
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125934>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_maintenance_window_and_exclusions(
        &self,
        request: crate::ModifyClusterMaintenanceWindowAndExclusionsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterMaintenanceWindowAndExclusions", request);
        self.execute_no_data(req).await
    }

    /// ModifyClusterRollOutSequenceTags 更新集群发布序列标签
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125933>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_roll_out_sequence_tags(
        &self,
        request: crate::ModifyClusterRollOutSequenceTagsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterRollOutSequenceTags", request);
        self.execute_no_data(req).await
    }

    /// ModifyGlobalMaintenanceWindowAndExclusions 更新全局维护时间窗口和排除项
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125932>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_global_maintenance_window_and_exclusions(
        &self,
        request: crate::ModifyGlobalMaintenanceWindowAndExclusionsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyGlobalMaintenanceWindowAndExclusions", request);
        self.execute_no_data(req).await
    }

    /// ModifyRollOutSequence 更新集群发布序列
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125931>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_roll_out_sequence(
        &self,
        request: crate::ModifyRollOutSequenceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyRollOutSequence", request);
        self.execute_no_data(req).await
    }
}
