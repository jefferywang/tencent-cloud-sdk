//! 集群相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// AcquireClusterAdminRole
    /// 通过此接口，可以获取集群的tke:admin的ClusterRole，即管理员角色，可以用于CAM侧高权限的用户，通过CAM策略给予子账户此接口权限，进而可以通过此接口直接获取到kubernetes集群内的管理员角色。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/49014>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn acquire_cluster_admin_role(
        &self,
        request: crate::AcquireClusterAdminRoleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AcquireClusterAdminRole", request);
        self.execute_no_data(req).await
    }

    /// CreateBackupStorageLocation 创建备份仓库，指定了存储仓库类型（如COS）、COS桶地区、名称等信息，当前最多允许创建100个仓库，
    /// 注意此接口当前是全局接口，多个地域的TKE集群如果要备份到相同的备份仓库中，不需要重复创建备份仓库
    /// 官方文档：<https://cloud.tencent.com/document/product/457/90380>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_backup_storage_location(
        &self,
        request: crate::CreateBackupStorageLocationRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateBackupStorageLocation", request);
        self.execute_no_data(req).await
    }

    /// CreateCluster 创建集群
    /// 官方文档：<https://cloud.tencent.com/document/product/457/34527>
    pub async fn create_cluster(
        &self,
        request: crate::CreateClusterRequest,
    ) -> SdkResult<SdkResponse<crate::CreateClusterResponse>> {
        let req = new_sdk_request("CreateCluster", request);
        self.execute(req).await
    }

    /// CreateClusterEndpoint 创建集群访问端口
    /// 官方文档：<https://cloud.tencent.com/document/product/457/39414>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_cluster_endpoint(
        &self,
        request: crate::CreateClusterEndpointRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateClusterEndpoint", request);
        self.execute_no_data(req).await
    }

    /// CreateClusterEndpointVip 创建托管集群外网访问端口（不再维护，准备下线）请使用新接口：CreateClusterEndpoint
    /// 官方文档：<https://cloud.tencent.com/document/product/457/39413>
    pub async fn create_cluster_endpoint_vip(
        &self,
        request: crate::CreateClusterEndpointVipRequest,
    ) -> SdkResult<SdkResponse<crate::CreateClusterEndpointVipResponse>> {
        let req = new_sdk_request("CreateClusterEndpointVip", request);
        self.execute(req).await
    }

    /// DeleteBackupStorageLocation 删除备份仓库
    /// 官方文档：<https://cloud.tencent.com/document/product/457/90379>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_backup_storage_location(
        &self,
        request: crate::DeleteBackupStorageLocationRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteBackupStorageLocation", request);
        self.execute_no_data(req).await
    }

    /// DeleteCluster 删除集群(YUNAPI V3版本)
    /// 官方文档：<https://cloud.tencent.com/document/product/457/36704>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cluster(
        &self,
        request: crate::DeleteClusterRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteCluster", request);
        self.execute_no_data(req).await
    }

    /// DeleteClusterEndpoint 删除集群访问端口
    /// 官方文档：<https://cloud.tencent.com/document/product/457/39412>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cluster_endpoint(
        &self,
        request: crate::DeleteClusterEndpointRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteClusterEndpoint", request);
        self.execute_no_data(req).await
    }

    /// DeleteClusterEndpointVip 删除托管集群外网访问端口（老的方式，仅支持托管集群外网端口）
    /// 官方文档：<https://cloud.tencent.com/document/product/457/39411>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cluster_endpoint_vip(
        &self,
        request: crate::DeleteClusterEndpointVipRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteClusterEndpointVip", request);
        self.execute_no_data(req).await
    }

    /// DescribeAvailableClusterVersion 获取集群可以升级的所有版本
    /// 官方文档：<https://cloud.tencent.com/document/product/457/52135>
    pub async fn describe_available_cluster_version(
        &self,
        request: crate::DescribeAvailableClusterVersionRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAvailableClusterVersionResponse>> {
        let req = new_sdk_request("DescribeAvailableClusterVersion", request);
        self.execute(req).await
    }

    /// DescribeBackupStorageLocations 查询备份仓库信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/90378>
    pub async fn describe_backup_storage_locations(
        &self,
        request: crate::DescribeBackupStorageLocationsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBackupStorageLocationsResponse>> {
        let req = new_sdk_request("DescribeBackupStorageLocations", request);
        self.execute(req).await
    }

    /// DescribeBatchModifyTagsStatus 查询批量修改标签状态
    /// 官方文档：<https://cloud.tencent.com/document/product/457/111753>
    pub async fn describe_batch_modify_tags_status(
        &self,
        request: crate::DescribeBatchModifyTagsStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBatchModifyTagsStatusResponse>> {
        let req = new_sdk_request("DescribeBatchModifyTagsStatus", request);
        self.execute(req).await
    }

    /// DescribeClusterAuthenticationOptions 查看集群认证配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/62278>
    pub async fn describe_cluster_authentication_options(
        &self,
        request: crate::DescribeClusterAuthenticationOptionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterAuthenticationOptionsResponse>> {
        let req = new_sdk_request("DescribeClusterAuthenticationOptions", request);
        self.execute(req).await
    }

    /// DescribeClusterAvailableExtraArgs 查询集群可用的自定义参数
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125021>
    pub async fn describe_cluster_available_extra_args(
        &self,
        request: crate::DescribeClusterAvailableExtraArgsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterAvailableExtraArgsResponse>> {
        let req = new_sdk_request("DescribeClusterAvailableExtraArgs", request);
        self.execute(req).await
    }

    /// DescribeClusterCommonNames
    /// 获取指定子账户在RBAC授权模式中对应kube-apiserver客户端证书的CommonName字段，如果没有客户端证书，将会签发一个，此接口有最大传入子账户数量上限，当前为50
    /// 官方文档：<https://cloud.tencent.com/document/product/457/55721>
    pub async fn describe_cluster_common_names(
        &self,
        request: crate::DescribeClusterCommonNamesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterCommonNamesResponse>> {
        let req = new_sdk_request("DescribeClusterCommonNames", request);
        self.execute(req).await
    }

    /// DescribeClusterControllers 用于查询Kubernetes的各个原生控制器是否开启
    /// 官方文档：<https://cloud.tencent.com/document/product/457/57744>
    pub async fn describe_cluster_controllers(
        &self,
        request: crate::DescribeClusterControllersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterControllersResponse>> {
        let req = new_sdk_request("DescribeClusterControllers", request);
        self.execute(req).await
    }

    /// DescribeClusterEndpointStatus 查询集群访问端口状态(独立集群开启内网/外网访问，托管集群支持开启内网访问)
    /// 官方文档：<https://cloud.tencent.com/document/product/457/39410>
    pub async fn describe_cluster_endpoint_status(
        &self,
        request: crate::DescribeClusterEndpointStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterEndpointStatusResponse>> {
        let req = new_sdk_request("DescribeClusterEndpointStatus", request);
        self.execute(req).await
    }

    /// DescribeClusterEndpointVipStatus 查询集群开启端口流程状态(仅支持托管集群外网端口)
    /// 官方文档：<https://cloud.tencent.com/document/product/457/39409>
    pub async fn describe_cluster_endpoint_vip_status(
        &self,
        request: crate::DescribeClusterEndpointVipStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterEndpointVipStatusResponse>> {
        let req = new_sdk_request("DescribeClusterEndpointVipStatus", request);
        self.execute(req).await
    }

    /// DescribeClusterEndpoints 获取集群的访问地址，包括内网地址，外网地址，外网域名，外网访问安全策略
    /// 官方文档：<https://cloud.tencent.com/document/product/457/78051>
    pub async fn describe_cluster_endpoints(
        &self,
        request: crate::DescribeClusterEndpointsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterEndpointsResponse>> {
        let req = new_sdk_request("DescribeClusterEndpoints", request);
        self.execute(req).await
    }

    /// DescribeClusterExtraArgs 查询集群自定义参数
    /// 官方文档：<https://cloud.tencent.com/document/product/457/101764>
    pub async fn describe_cluster_extra_args(
        &self,
        request: crate::DescribeClusterExtraArgsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterExtraArgsResponse>> {
        let req = new_sdk_request("DescribeClusterExtraArgs", request);
        self.execute(req).await
    }

    /// DescribeClusterKubeconfig
    /// 获取集群的kubeconfig文件，不同子账户获取自己的kubeconfig文件，该文件中有每个子账户自己的kube-apiserver的客户端证书，默认首次调此接口时候创建客户端证书，时效20年，未授予任何权限，如果是集群所有者或者主账户，则默认是cluster-admin权限。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/48149>
    pub async fn describe_cluster_kubeconfig(
        &self,
        request: crate::DescribeClusterKubeconfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterKubeconfigResponse>> {
        let req = new_sdk_request("DescribeClusterKubeconfig", request);
        self.execute(req).await
    }

    /// DescribeClusterLevelAttribute 获取集群规模
    /// 官方文档：<https://cloud.tencent.com/document/product/457/72007>
    pub async fn describe_cluster_level_attribute(
        &self,
        request: crate::DescribeClusterLevelAttributeRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterLevelAttributeResponse>> {
        let req = new_sdk_request("DescribeClusterLevelAttribute", request);
        self.execute(req).await
    }

    /// DescribeClusterLevelChangeRecords 查询集群变配记录
    /// 官方文档：<https://cloud.tencent.com/document/product/457/72006>
    pub async fn describe_cluster_level_change_records(
        &self,
        request: crate::DescribeClusterLevelChangeRecordsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterLevelChangeRecordsResponse>> {
        let req = new_sdk_request("DescribeClusterLevelChangeRecords", request);
        self.execute(req).await
    }

    /// DescribeClusterSchedulerPolicy 查询集群调度策略
    /// 官方文档：<https://cloud.tencent.com/document/product/457/130334>
    pub async fn describe_cluster_scheduler_policy(
        &self,
        request: crate::DescribeClusterSchedulerPolicyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterSchedulerPolicyResponse>> {
        let req = new_sdk_request("DescribeClusterSchedulerPolicy", request);
        self.execute(req).await
    }

    /// DescribeClusterSecurity This API has been retired and is no longer available. To obtain cluster
    /// access credentials (Kubeconfig), use DescribeClusterKubeconfig. To query the cluster API
    /// Server\\\'s access addresses, domain names, and other connection information, use
    /// DescribeClusterEndpoints. Update your integration to accommodate the replacement APIs\\\'
    /// request parameters and response fields. DescribeClusterKubeconfig returns credentials specific
    /// to the calling account. A cluster administrator must configure the required Kubernetes RBAC
    /// permissions for that account under \\\"Authorization Management\\\" in TKE. Select the private
    /// or public network access configuration based on your network environment. If you rely on other
    /// information returned by the retired API, submit a support ticket for assistance. 集群的密钥信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/36703>
    pub async fn describe_cluster_security(
        &self,
        request: crate::DescribeClusterSecurityRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterSecurityResponse>> {
        let req = new_sdk_request("DescribeClusterSecurity", request);
        self.execute(req).await
    }

    /// DescribeClusterStatus 查看集群状态列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/68727>
    pub async fn describe_cluster_status(
        &self,
        request: crate::DescribeClusterStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterStatusResponse>> {
        let req = new_sdk_request("DescribeClusterStatus", request);
        self.execute(req).await
    }

    /// DescribeClusters 查询集群列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/31862>
    pub async fn describe_clusters(
        &self,
        request: crate::DescribeClustersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClustersResponse>> {
        let req = new_sdk_request("DescribeClusters", request);
        self.execute(req).await
    }

    /// DescribeEdgeAvailableExtraArgs edge-dashboard
    /// 接口，当前edge产品已完成下线周知，同时edge-dashboard功能已经全部转移至edge-gw，申请将edge-dashboard所有接口先下线 查询边缘容器集群可用的自定义参数
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74854>
    pub async fn describe_edge_available_extra_args(
        &self,
        request: crate::DescribeEdgeAvailableExtraArgsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEdgeAvailableExtraArgsResponse>> {
        let req = new_sdk_request("DescribeEdgeAvailableExtraArgs", request);
        self.execute(req).await
    }

    /// DescribeEdgeClusterExtraArgs 查询边缘集群自定义参数
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74853>
    pub async fn describe_edge_cluster_extra_args(
        &self,
        request: crate::DescribeEdgeClusterExtraArgsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEdgeClusterExtraArgsResponse>> {
        let req = new_sdk_request("DescribeEdgeClusterExtraArgs", request);
        self.execute(req).await
    }

    /// DescribeEncryptionStatus 查询etcd数据是否进行加密
    /// 官方文档：<https://cloud.tencent.com/document/product/457/94085>
    pub async fn describe_encryption_status(
        &self,
        request: crate::DescribeEncryptionStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEncryptionStatusResponse>> {
        let req = new_sdk_request("DescribeEncryptionStatus", request);
        self.execute(req).await
    }

    /// DescribeOpenPolicyList 查询opa策略列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/111011>
    pub async fn describe_open_policy_list(
        &self,
        request: crate::DescribeOpenPolicyListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeOpenPolicyListResponse>> {
        let req = new_sdk_request("DescribeOpenPolicyList", request);
        self.execute(req).await
    }

    /// DescribeResourceUsage 获取集群资源使用量
    /// 官方文档：<https://cloud.tencent.com/document/product/457/72005>
    pub async fn describe_resource_usage(
        &self,
        request: crate::DescribeResourceUsageRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceUsageResponse>> {
        let req = new_sdk_request("DescribeResourceUsage", request);
        self.execute(req).await
    }

    /// DescribeSupportedRuntime 根据K8S版本获取可选运行时版本
    /// 官方文档：<https://cloud.tencent.com/document/product/457/105241>
    pub async fn describe_supported_runtime(
        &self,
        request: crate::DescribeSupportedRuntimeRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSupportedRuntimeResponse>> {
        let req = new_sdk_request("DescribeSupportedRuntime", request);
        self.execute(req).await
    }

    /// DescribeTasks 查询任务相关信息，只会查询对应任务类型的最新的一条任务状态
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125020>
    pub async fn describe_tasks(
        &self,
        request: crate::DescribeTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTasksResponse>> {
        let req = new_sdk_request("DescribeTasks", request);
        self.execute(req).await
    }

    /// DisableClusterAudit 关闭集群审计
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73901>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn disable_cluster_audit(
        &self,
        request: crate::DisableClusterAuditRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisableClusterAudit", request);
        self.execute_no_data(req).await
    }

    /// DisableClusterDeletionProtection 关闭集群删除保护
    /// 官方文档：<https://cloud.tencent.com/document/product/457/64876>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn disable_cluster_deletion_protection(
        &self,
        request: crate::DisableClusterDeletionProtectionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisableClusterDeletionProtection", request);
        self.execute_no_data(req).await
    }

    /// DisableEncryptionProtection 关闭加密信息保护
    /// 官方文档：<https://cloud.tencent.com/document/product/457/94084>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn disable_encryption_protection(
        &self,
        request: crate::DisableEncryptionProtectionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisableEncryptionProtection", request);
        self.execute_no_data(req).await
    }

    /// EnableClusterAudit 开启集群审计
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73900>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn enable_cluster_audit(
        &self,
        request: crate::EnableClusterAuditRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EnableClusterAudit", request);
        self.execute_no_data(req).await
    }

    /// EnableClusterDeletionProtection 启用集群删除保护
    /// 官方文档：<https://cloud.tencent.com/document/product/457/64875>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn enable_cluster_deletion_protection(
        &self,
        request: crate::EnableClusterDeletionProtectionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EnableClusterDeletionProtection", request);
        self.execute_no_data(req).await
    }

    /// EnableEncryptionProtection 开启加密数据保护，需要先开启KMS能力，完成KMS授权
    /// 官方文档：<https://cloud.tencent.com/document/product/457/94083>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn enable_encryption_protection(
        &self,
        request: crate::EnableEncryptionProtectionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EnableEncryptionProtection", request);
        self.execute_no_data(req).await
    }

    /// GetClusterLevelPrice 获取集群规模价格
    /// 官方文档：<https://cloud.tencent.com/document/product/457/72004>
    pub async fn get_cluster_level_price(
        &self,
        request: crate::GetClusterLevelPriceRequest,
    ) -> SdkResult<SdkResponse<crate::GetClusterLevelPriceResponse>> {
        let req = new_sdk_request("GetClusterLevelPrice", request);
        self.execute(req).await
    }

    /// GetUpgradeInstanceProgress 获得节点升级当前的进度，若集群未处于节点升级状态，则接口会报错：任务未找到。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/52134>
    pub async fn get_upgrade_instance_progress(
        &self,
        request: crate::GetUpgradeInstanceProgressRequest,
    ) -> SdkResult<SdkResponse<crate::GetUpgradeInstanceProgressResponse>> {
        let req = new_sdk_request("GetUpgradeInstanceProgress", request);
        self.execute(req).await
    }

    /// ModifyClusterAttribute 修改集群属性，至少选择一个参数更新
    /// 官方文档：<https://cloud.tencent.com/document/product/457/42938>
    pub async fn modify_cluster_attribute(
        &self,
        request: crate::ModifyClusterAttributeRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyClusterAttributeResponse>> {
        let req = new_sdk_request("ModifyClusterAttribute", request);
        self.execute(req).await
    }

    /// ModifyClusterAuthenticationOptions 修改集群认证配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/62277>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_authentication_options(
        &self,
        request: crate::ModifyClusterAuthenticationOptionsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterAuthenticationOptions", request);
        self.execute_no_data(req).await
    }

    /// ModifyClusterEndpointSP 修改托管集群外网端口的安全策略（老的方式，仅支持托管集群外网端口）
    /// 官方文档：<https://cloud.tencent.com/document/product/457/39408>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_endpoint_sp(
        &self,
        request: crate::ModifyClusterEndpointSPRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterEndpointSP", request);
        self.execute_no_data(req).await
    }

    /// ModifyClusterExtraArgs 更新集群自定义参数，只支持托管集群
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125019>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_extra_args(
        &self,
        request: crate::ModifyClusterExtraArgsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterExtraArgs", request);
        self.execute_no_data(req).await
    }

    /// ModifyClusterExtraArgsTaskState 暂停或者取消集群更新参数任务
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125018>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_extra_args_task_state(
        &self,
        request: crate::ModifyClusterExtraArgsTaskStateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterExtraArgsTaskState", request);
        self.execute_no_data(req).await
    }

    /// ModifyClusterImage 修改集群镜像
    /// 官方文档：<https://cloud.tencent.com/document/product/457/111984>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_image(
        &self,
        request: crate::ModifyClusterImageRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterImage", request);
        self.execute_no_data(req).await
    }

    /// ModifyClusterRuntimeConfig 修改集群及节点池维度运行时配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/105240>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_runtime_config(
        &self,
        request: crate::ModifyClusterRuntimeConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterRuntimeConfig", request);
        self.execute_no_data(req).await
    }

    /// ModifyClusterSchedulerPolicy 修改集群调度策略
    /// 官方文档：<https://cloud.tencent.com/document/product/457/130333>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_scheduler_policy(
        &self,
        request: crate::ModifyClusterSchedulerPolicyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterSchedulerPolicy", request);
        self.execute_no_data(req).await
    }

    /// ModifyClusterTags 修改集群标签
    /// 官方文档：<https://cloud.tencent.com/document/product/457/111752>
    pub async fn modify_cluster_tags(
        &self,
        request: crate::ModifyClusterTagsRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyClusterTagsResponse>> {
        let req = new_sdk_request("ModifyClusterTags", request);
        self.execute(req).await
    }

    /// ModifyOpenPolicyList 批量修改opa策略
    /// 官方文档：<https://cloud.tencent.com/document/product/457/111010>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_open_policy_list(
        &self,
        request: crate::ModifyOpenPolicyListRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyOpenPolicyList", request);
        self.execute_no_data(req).await
    }

    /// RotateClusterToken 轮转集群的token
    /// 官方文档：<https://cloud.tencent.com/document/product/457/133506>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn rotate_cluster_token(
        &self,
        request: crate::RotateClusterTokenRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RotateClusterToken", request);
        self.execute_no_data(req).await
    }

    /// ScaleInClusterMaster 缩容独立集群master节点，本功能为内测能力，使用之前请先提单联系我们。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/64792>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn scale_in_cluster_master(
        &self,
        request: crate::ScaleInClusterMasterRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ScaleInClusterMaster", request);
        self.execute_no_data(req).await
    }

    /// ScaleOutClusterMaster 扩容独立集群master节点
    /// 官方文档：<https://cloud.tencent.com/document/product/457/64791>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn scale_out_cluster_master(
        &self,
        request: crate::ScaleOutClusterMasterRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ScaleOutClusterMaster", request);
        self.execute_no_data(req).await
    }

    /// SwitchClusterEndpoint 切换集群网络访问链路为直连
    /// 官方文档：<https://cloud.tencent.com/document/product/457/125920>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn switch_cluster_endpoint(
        &self,
        request: crate::SwitchClusterEndpointRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("SwitchClusterEndpoint", request);
        self.execute_no_data(req).await
    }

    /// UpdateClusterKubeconfig 对集群的Kubeconfig信息进行更新
    /// 官方文档：<https://cloud.tencent.com/document/product/457/90300>
    pub async fn update_cluster_kubeconfig(
        &self,
        request: crate::UpdateClusterKubeconfigRequest,
    ) -> SdkResult<SdkResponse<crate::UpdateClusterKubeconfigResponse>> {
        let req = new_sdk_request("UpdateClusterKubeconfig", request);
        self.execute(req).await
    }

    /// UpdateClusterVersion 升级集群 Master 组件到指定版本
    /// 官方文档：<https://cloud.tencent.com/document/product/457/52133>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn update_cluster_version(
        &self,
        request: crate::UpdateClusterVersionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UpdateClusterVersion", request);
        self.execute_no_data(req).await
    }

    /// UpgradeClusterInstances 给集群的一批work节点进行升级
    /// 官方文档：<https://cloud.tencent.com/document/product/457/50365>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn upgrade_cluster_instances(
        &self,
        request: crate::UpgradeClusterInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UpgradeClusterInstances", request);
        self.execute_no_data(req).await
    }
}
