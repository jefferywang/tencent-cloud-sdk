//! 实例相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DeleteInstancesActionTimer 本接口 (DeleteInstancesActionTimer) 用于删除定时任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/103951>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_instances_action_timer(
        &self,
        request: crate::DeleteInstancesActionTimerRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteInstancesActionTimer", request);
        self.execute_no_data(req).await
    }

    /// DescribeAccountQuota 本接口(DescribeAccountQuota)用于查询用户配额详情。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/55628>
    pub async fn describe_account_quota(
        &self,
        request: crate::DescribeAccountQuotaRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAccountQuotaResponse>> {
        let req = new_sdk_request("DescribeAccountQuota", request);
        self.execute(req).await
    }

    /// DescribeInstanceFamilyConfigs 本接口（DescribeInstanceFamilyConfigs）查询当前用户和地域所支持的机型族列表信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15748>
    pub async fn describe_instance_family_configs(
        &self,
        request: crate::DescribeInstanceFamilyConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstanceFamilyConfigsResponse>> {
        let req = new_sdk_request("DescribeInstanceFamilyConfigs", request);
        self.execute(req).await
    }

    /// DescribeInstanceTypeConfigs 本接口 (DescribeInstanceTypeConfigs) 用于查询实例机型配置。
    /// 可以根据`zone`、`instance-family`、`instance-type`来查询实例机型配置。过滤条件详见过滤器[`Filter`](https://cloud.tencent.com/document/api/213/15753#Filter)。
    /// 如果参数为空，返回指定地域的所有实例机型配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15749>
    pub async fn describe_instance_type_configs(
        &self,
        request: crate::DescribeInstanceTypeConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstanceTypeConfigsResponse>> {
        let req = new_sdk_request("DescribeInstanceTypeConfigs", request);
        self.execute(req).await
    }

    /// DescribeInstanceVncUrl 本接口 ( DescribeInstanceVncUrl ) 用于查询实例管理终端地址，获取的地址可用于实例的 VNC 登录。 处于
    /// `STOPPED` 状态的机器无法使用此功能。 管理终端地址的有效期为 15 秒，调用接口成功后如果 15 秒内不使用该链接进行访问，管理终端地址自动失效，您需要重新查询。
    /// 管理终端地址一旦被访问，将自动失效，您需要重新查询。 如果连接断开，每分钟内重新连接的次数不能超过 30 次。 获取到 `InstanceVncUrl` 后，您需要在链接
    /// `https://img.qcloud.com/qcloud/app/active_vnc/index.html?` 末尾加上参数 `InstanceVncUrl=xxxx`。 – 参数
    /// `InstanceVncUrl` ：调用接口成功后会返回的 `InstanceVncUrl` 的值。 最后组成的 URL 格式如下：
    /// https://img.qcloud.com/qcloud/app/active_vnc/index.html?InstanceVncUrl=wss%3A%2F%2Fbjvnc.qcloud.com%3A26789%2Fvnc%3Fs%3DaHpjWnRVMFNhYmxKdDM5MjRHNlVTSVQwajNUSW0wb2tBbmFtREFCTmFrcy8vUUNPMG0wSHZNOUUxRm5PMmUzWmFDcWlOdDJIbUJxSTZDL0RXcHZxYnZZMmRkWWZWcEZia2lyb09XMzdKNmM9
    /// 官方文档：<https://cloud.tencent.com/document/product/213/18150>
    pub async fn describe_instance_vnc_url(
        &self,
        request: crate::DescribeInstanceVncUrlRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstanceVncUrlResponse>> {
        let req = new_sdk_request("DescribeInstanceVncUrl", request);
        self.execute(req).await
    }

    /// DescribeInstances 本接口 (DescribeInstances) 用于查询一个或多个实例的详细信息。
    /// 可以根据实例`ID`、实例名称或者实例计费模式等信息来查询实例的详细信息。过滤信息详细请见过滤器`Filter`。
    /// 如果参数为空，返回当前用户一定数量（`Limit`所指定的数量，默认为20）的实例。
    /// 支持查询实例的最新操作（LatestOperation）以及最新操作状态(LatestOperationState)。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15728>
    pub async fn describe_instances(
        &self,
        request: crate::DescribeInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesResponse>> {
        let req = new_sdk_request("DescribeInstances", request);
        self.execute(req).await
    }

    /// DescribeInstancesActionTimer 本接口 (DescribeInstancesActionTimer) 用于查询定时任务信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/103950>
    pub async fn describe_instances_action_timer(
        &self,
        request: crate::DescribeInstancesActionTimerRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesActionTimerResponse>> {
        let req = new_sdk_request("DescribeInstancesActionTimer", request);
        self.execute(req).await
    }

    /// DescribeInstancesAttributes 获取指定实例的属性，目前支持查询实例自定义数据User-Data。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/116941>
    pub async fn describe_instances_attributes(
        &self,
        request: crate::DescribeInstancesAttributesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesAttributesResponse>> {
        let req = new_sdk_request("DescribeInstancesAttributes", request);
        self.execute(req).await
    }

    /// DescribeInstancesModification 本接口 (DescribeInstancesModification) 用于查询指定实例支持调整的机型配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/60294>
    pub async fn describe_instances_modification(
        &self,
        request: crate::DescribeInstancesModificationRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesModificationResponse>> {
        let req = new_sdk_request("DescribeInstancesModification", request);
        self.execute(req).await
    }

    /// DescribeInstancesOperationLimit 本接口（DescribeInstancesOperationLimit）用于查询实例操作限制。
    /// 目前支持调整配置操作限制次数查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/34316>
    pub async fn describe_instances_operation_limit(
        &self,
        request: crate::DescribeInstancesOperationLimitRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesOperationLimitResponse>> {
        let req = new_sdk_request("DescribeInstancesOperationLimit", request);
        self.execute(req).await
    }

    /// DescribeInstancesStatus 本接口 (DescribeInstancesStatus) 用于查询一个或多个实例的状态。 可以根据实例`ID`来查询实例的状态。
    /// 如果参数为空，返回当前用户一定数量（Limit所指定的数量，默认为20）的实例状态。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15738>
    pub async fn describe_instances_status(
        &self,
        request: crate::DescribeInstancesStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesStatusResponse>> {
        let req = new_sdk_request("DescribeInstancesStatus", request);
        self.execute(req).await
    }

    /// DescribeResourcePoolPackInstances
    /// 本接口(DescribeResourcePoolPackInstances)用于查询指定实例资源池内已创建的实例列表及其物理拓扑信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/129954>
    pub async fn describe_resource_pool_pack_instances(
        &self,
        request: crate::DescribeResourcePoolPackInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourcePoolPackInstancesResponse>> {
        let req = new_sdk_request("DescribeResourcePoolPackInstances", request);
        self.execute(req).await
    }

    /// DescribeResourcePoolPackTypeConfigs
    /// 本接口(DescribeResourcePoolPackTypeConfigs)用于查询当前地域/可用区支持创建实例资源池的整机/半整机规格列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/129953>
    pub async fn describe_resource_pool_pack_type_configs(
        &self,
        request: crate::DescribeResourcePoolPackTypeConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourcePoolPackTypeConfigsResponse>> {
        let req = new_sdk_request("DescribeResourcePoolPackTypeConfigs", request);
        self.execute(req).await
    }

    /// DescribeResourcePoolPacks
    /// 本接口(DescribeResourcePoolPacks)用于查询用户已创建的实例资源池列表，包括资源池基本信息、剩余容量、底层物理拓扑信息等。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/129952>
    pub async fn describe_resource_pool_packs(
        &self,
        request: crate::DescribeResourcePoolPacksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourcePoolPacksResponse>> {
        let req = new_sdk_request("DescribeResourcePoolPacks", request);
        self.execute(req).await
    }

    /// DescribeZoneInstanceConfigInfos 本接口(DescribeZoneInstanceConfigInfos) 获取可用区的机型信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/17378>
    pub async fn describe_zone_instance_config_infos(
        &self,
        request: crate::DescribeZoneInstanceConfigInfosRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeZoneInstanceConfigInfosResponse>> {
        let req = new_sdk_request("DescribeZoneInstanceConfigInfos", request);
        self.execute(req).await
    }

    /// EnterRescueMode 本接口（EnterRescueMode）用于进入救援模式。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/109044>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn enter_rescue_mode(
        &self,
        request: crate::EnterRescueModeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EnterRescueMode", request);
        self.execute_no_data(req).await
    }

    /// ExitRescueMode 本接口（ExitRescueMode）用于退出救援模式。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/109043>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn exit_rescue_mode(
        &self,
        request: crate::ExitRescueModeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ExitRescueMode", request);
        self.execute_no_data(req).await
    }

    /// ImportInstancesActionTimer 本接口（ImportInstancesActionTimer）用于导入定时任务
    /// 官方文档：<https://cloud.tencent.com/document/product/213/103949>
    pub async fn import_instances_action_timer(
        &self,
        request: crate::ImportInstancesActionTimerRequest,
    ) -> SdkResult<SdkResponse<crate::ImportInstancesActionTimerResponse>> {
        let req = new_sdk_request("ImportInstancesActionTimer", request);
        self.execute(req).await
    }

    /// InquirePricePurchaseResourcePoolPacks 本接口(InquirePricePurchaseResourcePoolPacks)用于查询创建实例资源池的价格。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/129951>
    pub async fn inquire_price_purchase_resource_pool_packs(
        &self,
        request: crate::InquirePricePurchaseResourcePoolPacksRequest,
    ) -> SdkResult<SdkResponse<crate::InquirePricePurchaseResourcePoolPacksResponse>> {
        let req = new_sdk_request("InquirePricePurchaseResourcePoolPacks", request);
        self.execute(req).await
    }

    /// InquiryPriceModifyInstancesChargeType 本接口 (InquiryPriceModifyInstancesChargeType) 用于切换实例的计费模式询价。
    /// 关机不收费的实例、`批量计算型BC1`和`批量计算型BS1`机型族的实例、设置定时销毁的实例、竞价实例不支持该操作。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/17965>
    pub async fn inquiry_price_modify_instances_charge_type(
        &self,
        request: crate::InquiryPriceModifyInstancesChargeTypeRequest,
    ) -> SdkResult<SdkResponse<crate::InquiryPriceModifyInstancesChargeTypeResponse>> {
        let req = new_sdk_request("InquiryPriceModifyInstancesChargeType", request);
        self.execute(req).await
    }

    /// InquiryPriceRenewInstances 本接口 (InquiryPriceRenewInstances) 用于续费包年包月实例询价。 只支持查询包年包月实例的续费价格。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15725>
    pub async fn inquiry_price_renew_instances(
        &self,
        request: crate::InquiryPriceRenewInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::InquiryPriceRenewInstancesResponse>> {
        let req = new_sdk_request("InquiryPriceRenewInstances", request);
        self.execute(req).await
    }

    /// InquiryPriceResetInstance 本接口 (InquiryPriceResetInstance) 用于重装实例询价。
    /// 如果指定了`ImageId`参数，则使用指定的镜像进行重装询价；否则按照当前实例使用的镜像进行重装询价。
    /// 目前只支持[系统盘类型](https://cloud.tencent.com/document/api/213/15753#SystemDisk)是`CLOUD_BSSD
    /// `、`CLOUD_PREMIUM`、`CLOUD_SSD`类型的实例使用该接口实现`Linux`和`Windows`操作系统切换的重装询价。
    /// 目前不支持境外地域的实例使用该接口实现`Linux`和`Windows`操作系统切换的重装询价。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15747>
    pub async fn inquiry_price_reset_instance(
        &self,
        request: crate::InquiryPriceResetInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::InquiryPriceResetInstanceResponse>> {
        let req = new_sdk_request("InquiryPriceResetInstance", request);
        self.execute(req).await
    }

    /// InquiryPriceResetInstancesType 本接口 (InquiryPriceResetInstancesType) 用于调整实例的机型询价。
    /// 目前只支持[系统盘类型](https://cloud.tencent.com/document/product/213/15753#SystemDisk)是`CLOUD_BSSD`、`CLOUD_PREMIUM`、`CLOUD_SSD`类型的实例使用该接口进行调整机型询价。
    /// 目前不支持[CDH](https://cloud.tencent.com/document/product/416)实例使用该接口调整机型询价。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15733>
    pub async fn inquiry_price_reset_instances_type(
        &self,
        request: crate::InquiryPriceResetInstancesTypeRequest,
    ) -> SdkResult<SdkResponse<crate::InquiryPriceResetInstancesTypeResponse>> {
        let req = new_sdk_request("InquiryPriceResetInstancesType", request);
        self.execute(req).await
    }

    /// InquiryPriceResizeInstanceDisks 本接口 (InquiryPriceResizeInstanceDisks) 用于扩容实例的数据盘询价。
    /// 目前只支持扩容非弹性数据盘（[DescribeDisks
    /// ](https://cloud.tencent.com/document/api/362/16315)接口返回值中的`Portable`为`false`表示非弹性）询价。
    /// 目前不支持[CDH](https://cloud.tencent.com/document/product/416)实例使用该接口扩容数据盘询价。 目前只支持扩容一块数据盘询价。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15751>
    pub async fn inquiry_price_resize_instance_disks(
        &self,
        request: crate::InquiryPriceResizeInstanceDisksRequest,
    ) -> SdkResult<SdkResponse<crate::InquiryPriceResizeInstanceDisksResponse>> {
        let req = new_sdk_request("InquiryPriceResizeInstanceDisks", request);
        self.execute(req).await
    }

    /// InquiryPriceRunInstances 本接口(InquiryPriceRunInstances)用于创建实例询价。本接口仅允许针对购买限制范围内的实例配置进行询价,
    /// 详见：[创建实例](https://cloud.tencent.com/document/api/213/15730)。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15726>
    pub async fn inquiry_price_run_instances(
        &self,
        request: crate::InquiryPriceRunInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::InquiryPriceRunInstancesResponse>> {
        let req = new_sdk_request("InquiryPriceRunInstances", request);
        self.execute(req).await
    }

    /// InquiryPriceTerminateInstances 本接口 (InquiryPriceTerminateInstances) 用于退还实例询价。 查询退还实例可以返还的费用。
    /// 在退还包年包月实例时，使用ReleasePrepaidDataDisks参数，会在返回值中包含退还挂载的包年包月数据盘返还的费用。
    /// 支持批量操作，每次请求批量实例的上限为100。如果批量实例存在不允许操作的实例，操作会以特定错误码返回。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/58193>
    pub async fn inquiry_price_terminate_instances(
        &self,
        request: crate::InquiryPriceTerminateInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::InquiryPriceTerminateInstancesResponse>> {
        let req = new_sdk_request("InquiryPriceTerminateInstances", request);
        self.execute(req).await
    }

    /// ModifyInstanceDiskType 本接口 (ModifyInstanceDiskType) 用于修改实例硬盘介质类型。 只支持实例的本地系统盘、本地数据盘转化成指定云硬盘介质。
    /// 只支持实例在关机状态下转换成指定云硬盘介质。 不支持竞价实例类型。 若实例同时存在本地系统盘和本地数据盘，需同时调整系统盘和数据盘的介质类型，不支持单独针对本地系统盘或本地数据盘修改介质类型。
    /// 修改前请确保账户余额充足。可通过[ DescribeAccountBalance
    /// ](https://cloud.tencent.com/document/product/555/20253)接口查询账户余额。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/65850>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_instance_disk_type(
        &self,
        request: crate::ModifyInstanceDiskTypeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstanceDiskType", request);
        self.execute_no_data(req).await
    }

    /// ModifyInstancesAttribute 本接口 (ModifyInstancesAttribute) 用于修改实例的属性。 每次请求必须指定实例的一种属性用于修改。
    /// “实例名称”仅为方便用户自己管理之用，腾讯云并不以此名称作为在线支持或是进行实例管理操作的依据。 支持批量操作。每次请求批量实例的上限为100。
    /// 修改关联安全组时，子机原来关联的安全组会被解绑。 实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。 修改主机名后实例会立即重启，重启后新的主机名生效。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15739>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_instances_attribute(
        &self,
        request: crate::ModifyInstancesAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstancesAttribute", request);
        self.execute_no_data(req).await
    }

    /// ModifyInstancesChargeType 本接口 (ModifyInstancesChargeType) 用于切换实例的计费模式。
    /// 关机不收费的实例、`批量计算型BC1`和`批量计算型BS1`机型族的实例、设置定时销毁的实例不支持该操作。 实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/17964>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_instances_charge_type(
        &self,
        request: crate::ModifyInstancesChargeTypeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstancesChargeType", request);
        self.execute_no_data(req).await
    }

    /// ModifyInstancesDisasterRecoverGroup 本接口 (ModifyInstancesDisasterRecoverGroup) 用于调整实例所在置放群组。
    /// 目前只支持基础网络或私有网络实例。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/115717>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_instances_disaster_recover_group(
        &self,
        request: crate::ModifyInstancesDisasterRecoverGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstancesDisasterRecoverGroup", request);
        self.execute_no_data(req).await
    }

    /// ModifyInstancesProject 本接口 (ModifyInstancesProject) 用于修改实例所属项目。
    /// 项目为一个虚拟概念，用户可以在一个账户下面建立多个项目，每个项目中管理不同的资源；将多个不同实例分属到不同项目中，后续使用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)接口查询实例，项目ID可用于过滤结果。
    /// 绑定负载均衡的实例不支持修改实例所属项目，请先使用[DeregisterInstancesFromLoadBalancer](https://cloud.tencent.com/document/api/214/1258)接口解绑负载均衡。
    /// 支持批量操作。每次请求批量实例的上限为100。 实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15746>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_instances_project(
        &self,
        request: crate::ModifyInstancesProjectRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstancesProject", request);
        self.execute_no_data(req).await
    }

    /// ModifyInstancesRenewFlag 本接口 (ModifyInstancesRenewFlag) 用于修改包年包月实例续费标识。
    /// 实例被标识为自动续费后，每次在实例到期时，会自动续费一个月。 支持批量操作。每次请求批量实例的上限为100。 实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15752>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_instances_renew_flag(
        &self,
        request: crate::ModifyInstancesRenewFlagRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstancesRenewFlag", request);
        self.execute_no_data(req).await
    }

    /// ProgramFpgaImage 本接口(ProgramFpgaImage)用于在线烧录由客户提供的FPGA镜像文件到指定实例的指定FPGA卡上。
    /// 只支持对单个实例发起在线烧录FPGA镜像的操作。 支持对单个实例的多块FPGA卡同时烧录FPGA镜像，DBDFs参数为空时，默认对指定实例的所有FPGA卡进行烧录。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/68353>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn program_fpga_image(
        &self,
        request: crate::ProgramFpgaImageRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ProgramFpgaImage", request);
        self.execute_no_data(req).await
    }

    /// PurchaseResourcePoolPacks 本接口(PurchaseResourcePoolPacks)用于创建一个或多个实例资源池，每个资源池绑定一个整机或半整机规格的物理资源容量。
    /// 实例资源池为剩余容量按量付费模式，购买前请确保账户余额充足。 本接口为异步接口，创建请求发送成功后会返回DedicatedResourcePackIds，此时创建任务并未完成。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/129950>
    pub async fn purchase_resource_pool_packs(
        &self,
        request: crate::PurchaseResourcePoolPacksRequest,
    ) -> SdkResult<SdkResponse<crate::PurchaseResourcePoolPacksResponse>> {
        let req = new_sdk_request("PurchaseResourcePoolPacks", request);
        self.execute(req).await
    }

    /// RebootInstances 本接口 (RebootInstances) 用于重启实例。 只有状态为`RUNNING`的实例才可以进行此操作。
    /// 接口调用成功时，实例会进入`REBOOTING`状态；重启实例成功时，实例会进入`RUNNING`状态。
    /// 支持强制重启。强制重启的效果等同于关闭物理计算机的电源开关再重新启动。强制重启可能会导致数据丢失或文件系统损坏，请仅在服务器不能正常重启时使用。 支持批量操作，每次请求批量实例的上限为100。
    /// 实例操作结果可以通过调用 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15742>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn reboot_instances(
        &self,
        request: crate::RebootInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RebootInstances", request);
        self.execute_no_data(req).await
    }

    /// RenewInstances 本接口 (RenewInstances) 用于续费包年包月实例。 只支持操作包年包月实例。
    /// 续费时请确保账户余额充足。可通过[DescribeAccountBalance](https://cloud.tencent.com/document/product/555/20253)接口查询账户余额。
    /// 实例操作结果可以通过调用 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15740>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn renew_instances(
        &self,
        request: crate::RenewInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RenewInstances", request);
        self.execute_no_data(req).await
    }

    /// ResetInstance 本接口 (ResetInstance) 用于重装指定实例上的操作系统。 如果指定了`ImageId`参数，则使用指定的镜像重装；否则按照当前实例使用的镜像进行重装。
    /// 系统盘将会被格式化，并重置；请确保系统盘中无重要文件。 密码不指定将会通过站内信下发随机密码。
    /// 目前只支持[系统盘类型](https://cloud.tencent.com/document/api/213/9452#SystemDisk)是`CLOUD_BASIC`、`CLOUD_PREMIUM`、`CLOUD_SSD`、`CLOUD_BSSD`类型的实例使用该接口实现操作系统切换。
    /// 实例操作结果可以通过调用 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15724>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn reset_instance(
        &self,
        request: crate::ResetInstanceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResetInstance", request);
        self.execute_no_data(req).await
    }

    /// ResetInstancesPassword 本接口 (ResetInstancesPassword) 用于将实例操作系统的密码重置为用户指定的密码。
    /// *如果是修改系统管理员密码：实例的操作系统不同，管理员账号也会不一样(`Windows`为`Administrator`，`Ubuntu`为`ubuntu`，其它系统为`root`)。
    /// 重置处于运行中状态的实例密码，需要设置关机参数`ForceStop`为`TRUE`。如果没有显式指定强制关机参数，则只有处于关机状态的实例才允许执行重置密码操作。
    /// 支持批量操作。将多个实例操作系统的密码重置为相同的密码。每次请求批量实例的上限为100。 实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15736>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn reset_instances_password(
        &self,
        request: crate::ResetInstancesPasswordRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResetInstancesPassword", request);
        self.execute_no_data(req).await
    }

    /// ResetInstancesType 本接口 (ResetInstancesType) 用于调整实例的机型。
    /// 目前只支持[系统盘类型](/document/api/213/9452#block_device)是CLOUD_BASIC、CLOUD_PREMIUM、CLOUD_SSD、CLOUD_BSSD类型的实例使用该接口进行机型调整。
    /// 目前不支持[CDH](https://cloud.tencent.com/document/product/416)实例使用该接口调整机型。对于包年包月实例，使用该接口会涉及扣费，请确保账户余额充足。可通过[DescribeAccountBalance](https://cloud.tencent.com/document/product/555/20253)接口查询账户余额。
    /// 本接口为异步接口，调整实例配置请求发送成功后会返回一个RequestId，此时操作并未立即完成。实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表调整实例配置操作成功。完成实例配置调整后，实例将自动显示为运行中，无需手动进行开机。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15744>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn reset_instances_type(
        &self,
        request: crate::ResetInstancesTypeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResetInstancesType", request);
        self.execute_no_data(req).await
    }

    /// ResizeInstanceDisks 本接口 (ResizeInstanceDisks) 用于扩容实例的磁盘。 目前只支持扩容非弹性盘（[ DescribeDisks
    /// ](https://cloud.tencent.com/document/api/362/16315)接口返回值中的`Portable`为`false`表示非弹性）。
    /// 对于包年包月实例，使用该接口会涉及扣费，请确保账户余额充足。可通过[ DescribeAccountBalance
    /// ](https://cloud.tencent.com/document/product/555/20253)接口查询账户余额。 目前只支持扩容一块数据盘。 默认扩容方式为关机后扩容。
    /// 实例操作结果可以通过调用 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。 如果是系统盘，目前只支持扩容，不支持缩容。
    /// 如果是运行中的实例，必须指定ForceStop或ResizeOnline任意一个参数为true，否则操作失败。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15731>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn resize_instance_disks(
        &self,
        request: crate::ResizeInstanceDisksRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResizeInstanceDisks", request);
        self.execute_no_data(req).await
    }

    /// RunInstances 本接口 (RunInstances) 用于创建一个或多个指定配置的实例。
    /// 实例创建成功后将自动开机启动，[实例状态](https://cloud.tencent.com/document/product/213/15753#InstanceStatus)变为“运行中”。
    /// 预付费实例的购买会预先扣除本次实例购买所需金额，按小时后付费实例购买会预先冻结本次实例购买一小时内所需金额，在调用本接口前请确保账户余额充足。
    /// 调用本接口创建实例，支持代金券自动抵扣（注意，代金券不可用于抵扣后付费冻结金额），详情请参考[代金券选用规则](https://cloud.tencent.com/document/product/555/7428)。
    /// 本接口允许购买的实例数量遵循[CVM实例购买限制](https://cloud.tencent.com/document/product/213/2664)，所创建的实例和官网入口创建的实例共用配额。
    /// 本接口为异步接口，当创建实例请求下发成功后会返回一个实例`ID`列表和一个`RequestId`，此时创建实例操作并未立即完成。在此期间实例的状态将会处于“PENDING”，实例创建结果可以通过调用
    /// [DescribeInstancesStatus](https://cloud.tencent.com/document/product/213/15738)
    /// 接口查询，如果实例状态(InstanceState)由“PENDING(创建中)”变为“RUNNING(运行中)”，则代表实例创建成功，“LAUNCH_FAILED”代表实例创建失败。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15730>
    pub async fn run_instances(
        &self,
        request: crate::RunInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::RunInstancesResponse>> {
        let req = new_sdk_request("RunInstances", request);
        self.execute(req).await
    }

    /// StartInstances 本接口 (StartInstances) 用于启动一个或多个实例。 只有状态为`STOPPED`的实例才可以进行此操作。
    /// 接口调用成功时，实例会进入`STARTING`状态；启动实例成功时，实例会进入`RUNNING`状态。 支持批量操作。每次请求批量实例的上限为100。
    /// 本接口为异步接口，启动实例请求发送成功后会返回一个RequestId，此时操作并未立即完成。实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表启动实例操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15735>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn start_instances(
        &self,
        request: crate::StartInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("StartInstances", request);
        self.execute_no_data(req).await
    }

    /// StopInstances 本接口 (StopInstances) 用于关闭一个或多个实例。 只有状态为`RUNNING`的实例才可以进行此操作。
    /// 接口调用成功时，实例会进入`STOPPING`状态；关闭实例成功时，实例会进入`STOPPED`状态。
    /// 支持强制关闭。强制关机的效果等同于关闭物理计算机的电源开关。强制关机可能会导致数据丢失或文件系统损坏，请仅在服务器不能正常关机时使用。 支持批量操作。每次请求批量实例的上限为100。
    /// 本接口为异步接口，关闭实例请求发送成功后会返回一个RequestId，此时操作并未立即完成。实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表关闭实例操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15743>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn stop_instances(
        &self,
        request: crate::StopInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("StopInstances", request);
        self.execute_no_data(req).await
    }

    /// TerminateInstances 本接口 (TerminateInstances) 用于主动退还实例。 不再使用的实例，可通过本接口主动退还。
    /// 按量计费的实例通过本接口可直接退还；包年包月实例如符合[退还规则](https://cloud.tencent.com/document/product/213/9711)，也可通过本接口主动退还。
    /// 包年包月实例首次调用本接口，实例将被移至回收站，再次调用本接口，实例将被销毁，且不可恢复。按量计费实例调用本接口将被直接销毁。
    /// 包年包月实例首次调用本接口，入参中包含ReleasePrepaidDataDisks时，包年包月数据盘同时也会被移至回收站。 支持批量操作，每次请求批量实例的上限为100。
    /// 批量操作时，所有实例的付费类型必须一致。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15723>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn terminate_instances(
        &self,
        request: crate::TerminateInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("TerminateInstances", request);
        self.execute_no_data(req).await
    }

    /// TerminateResourcePoolPacks 本接口(TerminateResourcePoolPacks)用于销毁指定的实例资源池。 销毁资源池不会销毁池内已创建的实例。
    /// 池内实例会从专属资源池解绑，转移至公共资源池，继续按原生命周期运行。 转移后无法再查询底层物理拓扑信息。 释放底层物理资源并删除资源池记录。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/129949>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn terminate_resource_pool_packs(
        &self,
        request: crate::TerminateResourcePoolPacksRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("TerminateResourcePoolPacks", request);
        self.execute_no_data(req).await
    }
}
