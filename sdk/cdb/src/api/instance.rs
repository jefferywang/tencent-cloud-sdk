//! 实例相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 开启 CPU 弹性扩容（StartCpuExpand）。
    ///
    /// 包括一次性的手动扩容以及自动弹性扩容。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/96017>
    pub async fn start_cpu_expand(
        &self,
        request: crate::StartCpuExpandRequest,
    ) -> SdkResult<SdkResponse<crate::StartCpuExpandResponse>> {
        let req = new_sdk_request("StartCpuExpand", request);
        self.execute(req).await
    }

    /// 查询实例的 CPU 弹性扩容信息（DescribeCPUExpandStrategyInfo）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/116999>
    pub async fn describe_cpu_expand_strategy_info(
        &self,
        request: crate::DescribeCPUExpandStrategyInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCPUExpandStrategyInfoResponse>> {
        let req = new_sdk_request("DescribeCPUExpandStrategyInfo", request);
        self.execute(req).await
    }

    /// 查询扩容历史（DescribeCpuExpandHistory）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/118750>
    pub async fn describe_cpu_expand_history(
        &self,
        request: crate::DescribeCpuExpandHistoryRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCpuExpandHistoryResponse>> {
        let req = new_sdk_request("DescribeCpuExpandHistory", request);
        self.execute(req).await
    }

    /// 关闭 CPU 弹性扩容（StopCpuExpand）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/96016>
    pub async fn stop_cpu_expand(
        &self,
        request: crate::StopCpuExpandRequest,
    ) -> SdkResult<SdkResponse<crate::StopCpuExpandResponse>> {
        let req = new_sdk_request("StopCpuExpand", request);
        self.execute(req).await
    }

    /// 创建放置实例的置放群组（CreateDeployGroup）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/38681>
    pub async fn create_deploy_group(
        &self,
        request: crate::CreateDeployGroupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDeployGroupResponse>> {
        let req = new_sdk_request("CreateDeployGroup", request);
        self.execute(req).await
    }

    /// 查询用户的置放群组列表（DescribeDeployGroupList）。
    ///
    /// 可以指定置放群组 ID 或置放群组名称。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/38679>
    pub async fn describe_deploy_group_list(
        &self,
        request: crate::DescribeDeployGroupListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDeployGroupListResponse>> {
        let req = new_sdk_request("DescribeDeployGroupList", request);
        self.execute(req).await
    }

    /// 修改置放群组的名称或者描述（ModifyNameOrDescByDpId）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/38678>
    pub async fn modify_name_or_desc_by_dp_id(
        &self,
        request: crate::ModifyNameOrDescByDpIdRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyNameOrDescByDpId", request);
        self.execute_no_data(req).await
    }

    /// 根据置放群组 ID 删除置放群组（DeleteDeployGroups）。
    ///
    /// 置放群组中有资源存在时不能删除该置放群组。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/38680>
    pub async fn delete_deploy_groups(
        &self,
        request: crate::DeleteDeployGroupsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDeployGroups", request);
        self.execute_no_data(req).await
    }

    /// 添加云数据库实例的维护时间窗口（AddTimeWindow）。
    ///
    /// 用于指定实例在哪些时间段可以自动执行切换访问操作。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/33891>
    pub async fn add_time_window(
        &self,
        request: crate::AddTimeWindowRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AddTimeWindow", request);
        self.execute_no_data(req).await
    }

    /// 查询云数据库实例的维护时间窗口（DescribeTimeWindow）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/33889>
    pub async fn describe_time_window(
        &self,
        request: crate::DescribeTimeWindowRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTimeWindowResponse>> {
        let req = new_sdk_request("DescribeTimeWindow", request);
        self.execute(req).await
    }

    /// 更新云数据库实例的维护时间窗口（ModifyTimeWindow）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/33888>
    pub async fn modify_time_window(
        &self,
        request: crate::ModifyTimeWindowRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyTimeWindow", request);
        self.execute_no_data(req).await
    }

    /// 删除云数据库实例的维护时间窗口（DeleteTimeWindow）。
    ///
    /// 删除之后，默认的维护时间窗为每天的 03:00-04:00，数据校验延迟阈值为 10 秒，
    /// 即当选择在维护时间窗口内切换访问新实例时，默认会在 03:00-04:00 点进行切换访问新实例。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/33890>
    pub async fn delete_time_window(
        &self,
        request: crate::DeleteTimeWindowRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteTimeWindow", request);
        self.execute_no_data(req).await
    }

    /// 重新均衡 RO 组内实例的负载（BalanceRoGroupLoad）。
    ///
    /// RO 组内 RO 实例会有一次数据库连接瞬断，请确保应用程序能重连数据库，谨慎操作。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/40940>
    pub async fn balance_ro_group_load(
        &self,
        request: crate::BalanceRoGroupLoadRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("BalanceRoGroupLoad", request);
        self.execute_no_data(req).await
    }

    /// 查询云数据库实例的配置信息，包括同步模式、部署模式等（DescribeDBInstanceConfig）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17491>
    pub async fn describe_db_instance_config(
        &self,
        request: crate::DescribeDBInstanceConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBInstanceConfigResponse>> {
        let req = new_sdk_request("DescribeDBInstanceConfig", request);
        self.execute(req).await
    }

    /// 升级或降级云数据库实例的配置（UpgradeDBInstance）。
    ///
    /// 实例类型支持主实例、灾备实例和只读实例。
    /// 如果进行迁移业务，请一定填写实例规格（CPU、内存），不然系统会默认以最小允许规格传参。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15876>
    pub async fn upgrade_db_instance(
        &self,
        request: crate::UpgradeDBInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::UpgradeDBInstanceResponse>> {
        let req = new_sdk_request("UpgradeDBInstance", request);
        self.execute(req).await
    }

    /// 关闭云数据库实例的外网访问（CloseWanService）。
    ///
    /// 关闭外网访问后，外网地址将不可访问。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15863>
    pub async fn close_wan_service(
        &self,
        request: crate::CloseWanServiceRequest,
    ) -> SdkResult<SdkResponse<crate::CloseWanServiceResponse>> {
        let req = new_sdk_request("CloseWanService", request);
        self.execute(req).await
    }

    /// 创建云数据库只读实例的独立 VIP（CreateRoInstanceIp）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/46596>
    pub async fn create_ro_instance_ip(
        &self,
        request: crate::CreateRoInstanceIpRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRoInstanceIpResponse>> {
        let req = new_sdk_request("CreateRoInstanceIp", request);
        self.execute(req).await
    }

    /// 查询云数据库各地域可售卖的规格配置（DescribeCdbZoneConfig）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/80281>
    pub async fn describe_cdb_zone_config(
        &self,
        request: crate::DescribeCdbZoneConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCdbZoneConfigResponse>> {
        let req = new_sdk_request("DescribeCdbZoneConfig", request);
        self.execute(req).await
    }

    /// 查询云数据库版本属性（DescribeDBFeatures）。
    ///
    /// 包括是否支持数据库加密、数据库审计等功能。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/85925>
    pub async fn describe_db_features(
        &self,
        request: crate::DescribeDBFeaturesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBFeaturesResponse>> {
        let req = new_sdk_request("DescribeDBFeatures", request);
        self.execute(req).await
    }

    /// 查询云数据库实例的字符集，获取字符集的名称（DescribeDBInstanceCharset）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15866>
    pub async fn describe_db_instance_charset(
        &self,
        request: crate::DescribeDBInstanceCharsetRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBInstanceCharsetResponse>> {
        let req = new_sdk_request("DescribeDBInstanceCharset", request);
        self.execute(req).await
    }

    /// 查询云数据库实例是否开通了 GTID（DescribeDBInstanceGTID）。
    ///
    /// 不支持版本为 5.5 以及以下的实例。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15862>
    pub async fn describe_db_instance_gtid(
        &self,
        request: crate::DescribeDBInstanceGTIDRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBInstanceGTIDResponse>> {
        let req = new_sdk_request("DescribeDBInstanceGTID", request);
        self.execute(req).await
    }

    /// 查询实例基本信息（DescribeDBInstanceInfo）。
    ///
    /// 包括实例 ID、实例名称、是否开通加密。只读实例不支持查询。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/44160>
    pub async fn describe_db_instance_info(
        &self,
        request: crate::DescribeDBInstanceInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBInstanceInfoResponse>> {
        let req = new_sdk_request("DescribeDBInstanceInfo", request);
        self.execute(req).await
    }

    /// 查询云数据库实例重启预计所需的时间（DescribeDBInstanceRebootTime）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15874>
    pub async fn describe_db_instance_reboot_time(
        &self,
        request: crate::DescribeDBInstanceRebootTimeRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBInstanceRebootTimeResponse>> {
        let req = new_sdk_request("DescribeDBInstanceRebootTime", request);
        self.execute(req).await
    }

    /// 查询购买或续费云数据库实例的价格（DescribeDBPrice）。
    ///
    /// 支持查询按量计费或者包年包月的价格。可传入实例类型、购买时长、购买数量、内存大小、硬盘大小和
    /// 可用区信息等来查询实例价格，也可传入实例 ID 来查询实例续费价格。
    ///
    /// 对某个地域进行询价，请使用对应地域的接入点，例如对广州地域询价，请求需发到
    /// `cdb.ap-guangzhou.tencentcloudapi.com`。可使用 [`Client::new_with_region`] 创建客户端。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/18566>
    pub async fn describe_db_price(
        &self,
        request: crate::DescribeDBPriceRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBPriceResponse>> {
        let req = new_sdk_request("DescribeDBPrice", request);
        self.execute(req).await
    }

    /// 查询云数据库实例切换记录（DescribeDBSwitchRecords）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17490>
    pub async fn describe_db_switch_records(
        &self,
        request: crate::DescribeDBSwitchRecordsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBSwitchRecordsResponse>> {
        let req = new_sdk_request("DescribeDBSwitchRecords", request);
        self.execute(req).await
    }

    /// 查询数据库实例升级类型（DescribeInstanceUpgradeType）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/107630>
    pub async fn describe_instance_upgrade_type(
        &self,
        request: crate::DescribeInstanceUpgradeTypeRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstanceUpgradeTypeResponse>> {
        let req = new_sdk_request("DescribeInstanceUpgradeType", request);
        self.execute(req).await
    }

    /// 查询云数据库实例的所有 RO 组的信息（DescribeRoGroups）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/40939>
    pub async fn describe_ro_groups(
        &self,
        request: crate::DescribeRoGroupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRoGroupsResponse>> {
        let req = new_sdk_request("DescribeRoGroups", request);
        self.execute(req).await
    }

    /// 获取只读实例购买、升级时的最小规格（DescribeRoMinScale）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/46009>
    pub async fn describe_ro_min_scale(
        &self,
        request: crate::DescribeRoMinScaleRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRoMinScaleResponse>> {
        let req = new_sdk_request("DescribeRoMinScale", request);
        self.execute(req).await
    }

    /// 获取云数据库实例的标签信息（DescribeTagsOfInstanceIds）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32666>
    pub async fn describe_tags_of_instance_ids(
        &self,
        request: crate::DescribeTagsOfInstanceIdsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTagsOfInstanceIdsResponse>> {
        let req = new_sdk_request("DescribeTagsOfInstanceIds", request);
        self.execute(req).await
    }

    /// 查询云数据库实例升级的价格（InquiryPriceUpgradeInstances）。
    ///
    /// 支持查询按量计费或者包年包月实例的升级价格，实例类型支持主实例、灾备实例和只读实例。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32665>
    pub async fn inquiry_price_upgrade_instances(
        &self,
        request: crate::InquiryPriceUpgradeInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::InquiryPriceUpgradeInstancesResponse>> {
        let req = new_sdk_request("InquiryPriceUpgradeInstances", request);
        self.execute(req).await
    }

    /// 隔离云数据库实例（IsolateDBInstance）。
    ///
    /// 隔离后不能通过 IP 和端口访问数据库。隔离的实例可在回收站中进行开机。
    /// 若为欠费隔离，请尽快进行充值。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15869>
    pub async fn isolate_db_instance(
        &self,
        request: crate::IsolateDBInstanceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("IsolateDBInstance", request);
        self.execute_no_data(req).await
    }

    /// 修改云数据库实例的自动续费标记（ModifyAutoRenewFlag）。
    ///
    /// 仅支持包年包月的实例设置自动续费标记。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/19652>
    pub async fn modify_auto_renew_flag(
        &self,
        request: crate::ModifyAutoRenewFlagRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAutoRenewFlag", request);
        self.execute_no_data(req).await
    }

    /// 更改云数据库的模式（ModifyDBInstanceModes）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/123856>
    pub async fn modify_db_instance_modes(
        &self,
        request: crate::ModifyDBInstanceModesRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyDBInstanceModesResponse>> {
        let req = new_sdk_request("ModifyDBInstanceModes", request);
        self.execute(req).await
    }

    /// 修改云数据库实例的名称（ModifyDBInstanceName）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15877>
    pub async fn modify_db_instance_name(
        &self,
        request: crate::ModifyDBInstanceNameRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDBInstanceName", request);
        self.execute_no_data(req).await
    }

    /// 修改云数据库实例的所属项目（ModifyDBInstanceProject）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15868>
    pub async fn modify_db_instance_project(
        &self,
        request: crate::ModifyDBInstanceProjectRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDBInstanceProject", request);
        self.execute_no_data(req).await
    }

    /// 设置 MySQL 云数据库实例为只读（ModifyDBInstanceReadOnlyStatus）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/112485>
    pub async fn modify_db_instance_read_only_status(
        &self,
        request: crate::ModifyDBInstanceReadOnlyStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDBInstanceReadOnlyStatus", request);
        self.execute_no_data(req).await
    }

    /// 修改云数据库实例的 IP 和端口号（ModifyDBInstanceVipVport）。
    ///
    /// 也可进行基础网络转 VPC 网络和 VPC 网络下的子网变更。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15867>
    pub async fn modify_db_instance_vip_vport(
        &self,
        request: crate::ModifyDBInstanceVipVportRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDBInstanceVipVport", request);
        self.execute_no_data(req).await
    }

    /// 对实例标签进行添加、修改或者删除（ModifyInstanceTag）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32664>
    pub async fn modify_instance_tag(
        &self,
        request: crate::ModifyInstanceTagRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstanceTag", request);
        self.execute_no_data(req).await
    }

    /// 修改实例的同步方式（ModifyProtectMode）。
    ///
    /// 官方说明：仅专属集群可调用，该接口即将下线。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/113922>
    pub async fn modify_protect_mode(
        &self,
        request: crate::ModifyProtectModeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyProtectMode", request);
        self.execute_no_data(req).await
    }

    /// 更新云数据库只读组的信息（ModifyRoGroupInfo）。
    ///
    /// 包括设置实例延迟超限剔除策略，设置只读实例读权重，设置复制延迟时间等。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/40938>
    pub async fn modify_ro_group_info(
        &self,
        request: crate::ModifyRoGroupInfoRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyRoGroupInfoResponse>> {
        let req = new_sdk_request("ModifyRoGroupInfo", request);
        self.execute(req).await
    }

    /// 修改 RO 组的 vip 和 vport（ModifyRoGroupVipVport）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/121628>
    pub async fn modify_ro_group_vip_vport(
        &self,
        request: crate::ModifyRoGroupVipVportRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyRoGroupVipVport", request);
        self.execute_no_data(req).await
    }

    /// 立即下线隔离状态的云数据库实例（OfflineIsolatedInstances）。
    ///
    /// 进行操作的实例状态必须为隔离状态，即通过 [`Client::describe_db_instances`] 查询到 `Status`
    /// 值为 `5` 的实例。
    ///
    /// 该接口为异步操作，部分资源的回收可能存在延迟。可以指定实例 ID 和状态 `5`、`6`、`7` 查询实例列表，
    /// 其中 `5` 代表已隔离，`6` 代表下线中，`7` 代表已下线。若返回实例为空，则实例资源已全部释放。
    ///
    /// **注意**：实例下线后，相关资源和数据将无法找回，请谨慎操作。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/36197>
    pub async fn offline_isolated_instances(
        &self,
        request: crate::OfflineIsolatedInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("OfflineIsolatedInstances", request);
        self.execute_no_data(req).await
    }

    /// 启用实例数据存储加密功能，支持用户指定自定义密钥（OpenDBInstanceEncryption）。
    ///
    /// 启用之前，需要进行实例初始化、开启 KMS 服务，并对云数据库 MySQL 授予访问 KMS 密钥的权限
    /// （角色名为 `MySQL_QCSRole`，预设策略名为 `QcloudAccessForMySQLRole`）。开启加密后不允许关闭。
    ///
    /// 该 API 耗时可能到 10 秒，客户端可能超时。如果返回 `InternalError`，请调用
    /// [`Client::describe_db_instance_info`] 确认，`Encryption` 为 `YES` 表示已开通成功。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/86608>
    pub async fn open_db_instance_encryption(
        &self,
        request: crate::OpenDBInstanceEncryptionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("OpenDBInstanceEncryption", request);
        self.execute_no_data(req).await
    }

    /// 开启云数据库实例的 GTID（OpenDBInstanceGTID）。
    ///
    /// 只支持版本为 5.6 以及以上的实例。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17489>
    pub async fn open_db_instance_gtid(
        &self,
        request: crate::OpenDBInstanceGTIDRequest,
    ) -> SdkResult<SdkResponse<crate::OpenDBInstanceGTIDResponse>> {
        let req = new_sdk_request("OpenDBInstanceGTID", request);
        self.execute(req).await
    }

    /// 开通实例外网访问（OpenWanService）。
    ///
    /// 实例开通外网访问之前，需要先将实例进行实例初始化操作。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15875>
    pub async fn open_wan_service(
        &self,
        request: crate::OpenWanServiceRequest,
    ) -> SdkResult<SdkResponse<crate::OpenWanServiceResponse>> {
        let req = new_sdk_request("OpenWanService", request);
        self.execute(req).await
    }

    /// 恢复已隔离云数据库实例（ReleaseIsolatedDBInstances）。
    ///
    /// 仅用于按量计费实例的解隔离，包年包月实例的解隔离请使用 [`Client::renew_db_instance`]。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/40937>
    pub async fn release_isolated_db_instances(
        &self,
        request: crate::ReleaseIsolatedDBInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::ReleaseIsolatedDBInstancesResponse>> {
        let req = new_sdk_request("ReleaseIsolatedDBInstances", request);
        self.execute(req).await
    }

    /// 续费云数据库实例（RenewDBInstance）。
    ///
    /// 支持付费模式为包年包月的实例。按量计费实例可通过该接口续费为包年包月的实例。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/30160>
    pub async fn renew_db_instance(
        &self,
        request: crate::RenewDBInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::RenewDBInstanceResponse>> {
        let req = new_sdk_request("RenewDBInstance", request);
        self.execute(req).await
    }

    /// 重启云数据库实例（RestartDBInstances）。
    ///
    /// 支持主实例、只读实例、灾备实例进行重启操作。
    /// 实例状态必须为正常，并且没有其他异步任务在执行中。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17488>
    pub async fn restart_db_instances(
        &self,
        request: crate::RestartDBInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::RestartDBInstancesResponse>> {
        let req = new_sdk_request("RestartDBInstances", request);
        self.execute(req).await
    }

    /// 开启 RO 复制，从主实例同步数据（StartReplication）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/66849>
    pub async fn start_replication(
        &self,
        request: crate::StartReplicationRequest,
    ) -> SdkResult<SdkResponse<crate::StartReplicationResponse>> {
        let req = new_sdk_request("StartReplication", request);
        self.execute(req).await
    }

    /// 停止 RO 复制，中断从主实例同步数据（StopReplication）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/66848>
    pub async fn stop_replication(
        &self,
        request: crate::StopReplicationRequest,
    ) -> SdkResult<SdkResponse<crate::StopReplicationResponse>> {
        let req = new_sdk_request("StopReplication", request);
        self.execute(req).await
    }

    /// 主动切换实例主从角色（SwitchDBInstanceMasterSlave）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/52171>
    pub async fn switch_db_instance_master_slave(
        &self,
        request: crate::SwitchDBInstanceMasterSlaveRequest,
    ) -> SdkResult<SdkResponse<crate::SwitchDBInstanceMasterSlaveResponse>> {
        let req = new_sdk_request("SwitchDBInstanceMasterSlave", request);
        self.execute(req).await
    }

    /// 将云数据库灾备实例切换为主实例（SwitchDrInstanceToMaster）。
    ///
    /// 请求必须发到灾备实例所在的地域，即客户端的 `Region` 应为灾备实例所在地域。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/52562>
    pub async fn switch_dr_instance_to_master(
        &self,
        request: crate::SwitchDrInstanceToMasterRequest,
    ) -> SdkResult<SdkResponse<crate::SwitchDrInstanceToMasterResponse>> {
        let req = new_sdk_request("SwitchDrInstanceToMaster", request);
        self.execute(req).await
    }

    /// 切换访问新实例（SwitchForUpgrade）。
    ///
    /// 针对主升级中的实例处于待切换状态时，用户可主动发起该流程。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15864>
    pub async fn switch_for_upgrade(
        &self,
        request: crate::SwitchForUpgradeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("SwitchForUpgrade", request);
        self.execute_no_data(req).await
    }

    /// 升级云数据库实例版本（UpgradeDBInstanceEngineVersion）。
    ///
    /// 实例类型支持主实例、灾备实例和只读实例等。升级前请通过
    /// [`Client::submit_instance_upgrade_check_job`] 提交升级检查任务，通过后才能升级。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15870>
    pub async fn upgrade_db_instance_engine_version(
        &self,
        request: crate::UpgradeDBInstanceEngineVersionRequest,
    ) -> SdkResult<SdkResponse<crate::UpgradeDBInstanceEngineVersionResponse>> {
        let req = new_sdk_request("UpgradeDBInstanceEngineVersion", request);
        self.execute(req).await
    }

    /// 创建包年包月的云数据库实例（CreateDBInstance）。
    ///
    /// 包括主实例、灾备实例和只读实例，可通过传入实例规格、MySQL 版本号、购买时长和数量等信息创建。
    ///
    /// 该接口为异步接口，可以使用 [`Client::describe_db_instances`] 查询该实例的详细信息。
    /// 当该实例的 `Status` 为 `1`，且 `TaskStatus` 为 `0`，表示实例已经发货成功。
    ///
    /// 仅当填写了非空 `client_token` 时，才会对网络失败与 5xx 自动重试，避免重复下单。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15871>
    pub async fn create_db_instance(
        &self,
        request: crate::CreateDBInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDBInstanceResponse>> {
        let req = new_sdk_request("CreateDBInstance", request).with_client_token_retry();
        self.execute(req).await
    }

    /// 创建按量计费的实例（CreateDBInstanceHour）。
    ///
    /// 可通过传入实例规格、MySQL 版本号和数量等信息创建云数据库实例，
    /// 支持主实例、灾备实例和只读实例的创建。
    ///
    /// 该接口为异步接口，可以使用 [`Client::describe_db_instances`] 查询该实例的详细信息。
    /// 当该实例的 `Status` 为 `1`，且 `TaskStatus` 为 `0`，表示实例已经发货成功。
    ///
    /// 仅当填写了非空 `client_token` 时，才会对网络失败与 5xx 自动重试，避免重复下单。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15865>
    pub async fn create_db_instance_hour(
        &self,
        request: crate::CreateDBInstanceHourRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDBInstanceHourResponse>> {
        let req = new_sdk_request("CreateDBInstanceHour", request).with_client_token_retry();
        self.execute(req).await
    }

    /// 查询云数据库实例列表（DescribeDBInstances）。
    ///
    /// 支持通过项目 ID、实例 ID、访问地址、实例状态等过滤条件来筛选实例。
    /// 支持查询主实例、灾备实例和只读实例信息列表。
    ///
    /// 本接口返回的可用区情况为购买时的情况，不随主动 HA 切换变化。如需了解实时可用区情况，
    /// 请通过 [`Client::describe_db_instance_config`] 进行查询。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15872>
    pub async fn describe_db_instances(
        &self,
        request: crate::DescribeDBInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBInstancesResponse>> {
        let req = new_sdk_request("DescribeDBInstances", request);
        self.execute(req).await
    }

    /// 查询实例版本升级校验任务（DescribeInstanceUpgradeCheckJob）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/110469>
    pub async fn describe_instance_upgrade_check_job(
        &self,
        request: crate::DescribeInstanceUpgradeCheckJobRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstanceUpgradeCheckJobResponse>> {
        let req = new_sdk_request("DescribeInstanceUpgradeCheckJob", request);
        self.execute(req).await
    }

    /// 提交实例版本升级校验任务（SubmitInstanceUpgradeCheckJob）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/110468>
    pub async fn submit_instance_upgrade_check_job(
        &self,
        request: crate::SubmitInstanceUpgradeCheckJobRequest,
    ) -> SdkResult<SdkResponse<crate::SubmitInstanceUpgradeCheckJobResponse>> {
        let req = new_sdk_request("SubmitInstanceUpgradeCheckJob", request);
        self.execute(req).await
    }

    /// 高可用实例一键迁移到云盘版校验（CheckMigrateCluster）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/105117>
    pub async fn check_migrate_cluster(
        &self,
        request: crate::CheckMigrateClusterRequest,
    ) -> SdkResult<SdkResponse<crate::CheckMigrateClusterResponse>> {
        let req = new_sdk_request("CheckMigrateCluster", request);
        self.execute(req).await
    }

    /// 查询云盘版实例信息（DescribeClusterInfo）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/105116>
    pub async fn describe_cluster_info(
        &self,
        request: crate::DescribeClusterInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterInfoResponse>> {
        let req = new_sdk_request("DescribeClusterInfo", request);
        self.execute(req).await
    }

    /// 查询实例发生的事件信息（DescribeInstanceAlarmEvents）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/103572>
    pub async fn describe_instance_alarm_events(
        &self,
        request: crate::DescribeInstanceAlarmEventsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstanceAlarmEventsResponse>> {
        let req = new_sdk_request("DescribeInstanceAlarmEvents", request);
        self.execute(req).await
    }

    /// 只读组升级为纯网络转发模式（UpgradeRoGroup）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/135261>
    pub async fn upgrade_ro_group(
        &self,
        request: crate::UpgradeRoGroupRequest,
    ) -> SdkResult<SdkResponse<crate::UpgradeRoGroupResponse>> {
        let req = new_sdk_request("UpgradeRoGroup", request);
        self.execute(req).await
    }

    /// 将实例的计费模式从包年包月改为按量计费（ModifyInstanceChargeType）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/135816>
    pub async fn modify_instance_charge_type(
        &self,
        request: crate::ModifyInstanceChargeTypeRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyInstanceChargeTypeResponse>> {
        let req = new_sdk_request("ModifyInstanceChargeType", request);
        self.execute(req).await
    }
}
