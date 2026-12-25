//! 实例相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateInstances 本接口(CreateInstances)用于创建一个或多个指定套餐的轻量应用服务器实例。
    /// *创建实例时，如指定实例访问域名信息时，本次创建请求，仅支持购买一台实例。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/69573>
    pub async fn create_instances(
        &self,
        request: crate::CreateInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::CreateInstancesResponse>> {
        let req = new_sdk_request("CreateInstances", request).with_client_token_retry();
        self.execute(req).await
    }

    /// DescribeInstanceVncUrl 本接口 ( DescribeInstanceVncUrl ) 用于查询实例管理终端地址，获取的地址可用于实例的 VNC 登录。 仅处于
    /// `RUNNING`，`RESCUE_MODE` 状态的机器，且当前机器无变更中操作，才可使用此功能。 管理终端地址的有效期为 15 秒，调用接口成功后如果 15
    /// 秒内不使用该链接进行访问，管理终端地址自动失效，您需要重新查询。 管理终端地址一旦被访问，将自动失效，您需要重新查询。 如果连接断开，每分钟内重新连接的次数不能超过 30 次。 参数
    /// `InstanceVncUrl` ：调用接口成功后会返回的 `InstanceVncUrl` 的值。 获取到 `InstanceVncUrl` 后，您需要在链接 `<https://img.qcloud.com/qcloud/app/active_vnc/index.html?`> 末尾加上参数
    /// `InstanceVncUrl=xxxx`。 最后组成的 URL 格式如下： <https://img.qcloud.com/qcloud/app/active_vnc/index.html?InstanceVncUrl=wss%3A%2F%2Fbjvnc.qcloud.com%3A26789%2Fvnc%3Fs%3DaHpjWnRVMFNhYmxKdDM5MjRHNlVTSVQwajNUSW0wb2tBbmFtREFCTmFrcy8vUUNPMG0wSHZNOUUxRm5PMmUzWmFDcWlOdDJIbUJxSTZDL0RXcHZxYnZZMmRkWWZWcEZia2lyb09XMzdKNmM9>
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55553>
    pub async fn describe_instance_vnc_url(
        &self,
        request: crate::DescribeInstanceVncUrlRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstanceVncUrlResponse>> {
        let req = new_sdk_request("DescribeInstanceVncUrl", request);
        self.execute(req).await
    }

    /// DescribeInstances 本接口（DescribeInstances）用于查询一个或多个实例的详细信息。 可以根据实例 ID、实例名称或者实例的内网 IP 查询实例的详细信息。
    /// 过滤信息详细请见过滤器 [Filters](https://cloud.tencent.com/document/product/1207/47576#Filter) 。 如果参数为空，返回当前用户一定数量（Limit 所指定的数量，默认为 20）的实例。
    /// 支持查询实例的最新操作（LatestOperation）以及最新操作状态（LatestOperationState）。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/47573>
    pub async fn describe_instances(
        &self,
        request: crate::DescribeInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesResponse>> {
        let req = new_sdk_request("DescribeInstances", request);
        self.execute(req).await
    }

    /// DescribeInstancesDeniedActions 本接口（DescribeInstancesDeniedActions）用于查询一个或多个实例的操作限制列表信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55552>
    pub async fn describe_instances_denied_actions(
        &self,
        request: crate::DescribeInstancesDeniedActionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesDeniedActionsResponse>> {
        let req = new_sdk_request("DescribeInstancesDeniedActions", request);
        self.execute(req).await
    }

    /// DescribeInstancesDiskNum 本接口(DescribeInstancesDiskNum)用于查询实例挂载云硬盘数量。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66083>
    pub async fn describe_instances_disk_num(
        &self,
        request: crate::DescribeInstancesDiskNumRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesDiskNumResponse>> {
        let req = new_sdk_request("DescribeInstancesDiskNum", request);
        self.execute(req).await
    }

    /// DescribeInstancesReturnable 本接口（DescribeInstancesReturnable）用于查询实例是否可退还。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55551>
    pub async fn describe_instances_returnable(
        &self,
        request: crate::DescribeInstancesReturnableRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesReturnableResponse>> {
        let req = new_sdk_request("DescribeInstancesReturnable", request);
        self.execute(req).await
    }

    /// DescribeInstancesTrafficPackages 本接口（DescribeInstancesTrafficPackages）用于查询一个或多个实例的流量包详情。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/48681>
    pub async fn describe_instances_traffic_packages(
        &self,
        request: crate::DescribeInstancesTrafficPackagesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancesTrafficPackagesResponse>> {
        let req = new_sdk_request("DescribeInstancesTrafficPackages", request);
        self.execute(req).await
    }

    /// DescribeModifyInstanceBundles 本接口（DescribeModifyInstanceBundles）用于查询实例可变更套餐列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55550>
    pub async fn describe_modify_instance_bundles(
        &self,
        request: crate::DescribeModifyInstanceBundlesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeModifyInstanceBundlesResponse>> {
        let req = new_sdk_request("DescribeModifyInstanceBundles", request);
        self.execute(req).await
    }

    /// DescribeResetInstanceBlueprints
    /// 本接口（DescribeResetInstanceBlueprints）查询重置实例的镜像信息。对于游戏专区实例，该接口只会返回当前镜像，且不支持 Filters 参数。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55549>
    pub async fn describe_reset_instance_blueprints(
        &self,
        request: crate::DescribeResetInstanceBlueprintsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResetInstanceBlueprintsResponse>> {
        let req = new_sdk_request("DescribeResetInstanceBlueprints", request);
        self.execute(req).await
    }

    /// IsolateInstances 本接口(IsolateInstances)用于退还一个或多个轻量应用服务器实例。 只有状态为 RUNNING 或 STOPPED 的实例才可以进行此操作。
    /// 接口调用成功后，实例会进入SHUTDOWN 状态。 支持批量操作。每次请求批量资源（包括实例与数据盘）的上限为 20。 本接口为异步接口，请求发送成功后会返回一个
    /// RequestId，此时操作并未立即完成。实例操作结果可以通过调用 DescribeInstances
    /// 接口查询，如果实例的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/73214>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn isolate_instances(
        &self,
        request: crate::IsolateInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("IsolateInstances", request);
        self.execute_no_data(req).await
    }

    /// ModifyInstancesAttribute 本接口（ModifyInstancesAttribute）用于修改实例的属性。 “实例名称”仅为方便用户自己管理之用。
    /// 支持批量操作。每次请求批量实例的上限为 100。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55548>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_instances_attribute(
        &self,
        request: crate::ModifyInstancesAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstancesAttribute", request);
        self.execute_no_data(req).await
    }

    /// ModifyInstancesBundle 本接口(ModifyInstancesBundle)用于变更一个或多个轻量应用服务器实例套餐。 只有状态为
    /// RUNNING，STOPPED的实例才可以进行此操作。 支持批量操作。每次请求批量实例的上限为 15。 本接口为异步接口，请求发送成功后会返回一个
    /// RequestId，此时操作并未立即完成。实例操作结果可以通过调用 DescribeInstances
    /// 接口查询，如果实例的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/82998>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_instances_bundle(
        &self,
        request: crate::ModifyInstancesBundleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstancesBundle", request);
        self.execute_no_data(req).await
    }

    /// ModifyInstancesRenewFlag 本接口 (ModifyInstancesRenewFlag) 用于修改包年包月实例续费标识。
    /// 实例被标识为自动续费后，每次在实例到期时，会自动续费一个月。 支持批量操作。每次请求批量实例的上限为100。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55547>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_instances_renew_flag(
        &self,
        request: crate::ModifyInstancesRenewFlagRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstancesRenewFlag", request);
        self.execute_no_data(req).await
    }

    /// RebootInstances 本接口（RebootInstances）用于重启实例。 只有状态为 RUNNING 的实例才可以进行此操作。 接口调用成功时，实例会进入 REBOOTING
    /// 状态；重启实例成功时，实例会进入 RUNNING 状态。 支持批量操作，每次请求批量实例的上限为 100。 本接口为异步接口，请求发送成功后会返回一个
    /// RequestId，此时操作并未立即完成。实例操作结果可以通过调用 DescribeInstances
    /// 接口查询，如果实例的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/47572>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn reboot_instances(
        &self,
        request: crate::RebootInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RebootInstances", request);
        self.execute_no_data(req).await
    }

    /// RenewInstances 本接口(RenewInstances)用于续费一个或多个轻量应用服务器实例。 只有状态为 RUNNING，STOPPED 或 SHUTDOWN
    /// 的实例才可以进行此操作。 支持批量操作。每次请求批量实例的上限为 100。 本接口为异步接口，请求发送成功后会返回一个 RequestId，此时操作并未立即完成。实例操作结果可以通过调用
    /// DescribeInstances 接口查询，如果实例的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/73099>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn renew_instances(
        &self,
        request: crate::RenewInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RenewInstances", request);
        self.execute_no_data(req).await
    }

    /// ResetInstance 本接口（ResetInstance）用于重装指定实例上的镜像。 仅`RUNNING`，`STOPPED`状态的机器，且当前机器无变更中的操作，才支持重装系统。
    /// 如果指定了 BlueprintId 参数，则使用指定的镜像重装，否则按照当前实例使用的镜像进行重装。 非中国大陆地域的实例不支持使用该接口实现LIUNX_UNIX和WINDOWS操作系统切换。
    /// 系统盘将会被格式化，并重置，请确保系统盘中无重要文件。 本接口为异步接口，请求发送成功后会返回一个 RequestId，此时操作并未立即完成。实例操作结果可以通过调用
    /// DescribeInstances 接口查询，如果实例的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。 对于游戏专区实例，仅支持重装当前镜像。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/47571>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn reset_instance(
        &self,
        request: crate::ResetInstanceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResetInstance", request);
        self.execute_no_data(req).await
    }

    /// ResetInstancesPassword 本接口（ResetInstancesPassword）用于将实例操作系统的密码重置为用户指定的密码。
    /// 只修改管理员账号的密码。实例的操作系统不同，管理员账号也会不一样（Windows 为 Administrator，Ubuntu 为 ubuntu ，其它系统为 root）。
    /// 支持批量操作。将多个实例操作系统的密码重置为相同的密码。每次请求批量实例的上限为 100。
    /// 建议对运行中的实例先手动关机，然后再进行密码重置。如实例处于运行中状态，本接口操作过程中会对实例进行关机操作，尝试正常关机失败后进行强制关机。 本接口为异步接口，请求发送成功后会返回一个
    /// RequestId，此时操作并未立即完成。实例操作结果可以通过调用 DescribeInstances
    /// 接口查询，如果实例的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 注意：强制关机的效果等同于关闭物理计算机的电源开关。强制关机可能会导致数据丢失或文件系统损坏。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55546>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn reset_instances_password(
        &self,
        request: crate::ResetInstancesPasswordRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResetInstancesPassword", request);
        self.execute_no_data(req).await
    }

    /// StartInstances 本接口（StartInstances）用于启动一个或多个实例。 只有状态为 STOPPED 的实例才可以进行此操作。 接口调用成功时，实例会进入 STARTING
    /// 状态；启动实例成功时，实例会进入 RUNNING 状态。 支持批量操作。每次请求批量实例的上限为 100。 本接口为异步接口，请求发送成功后会返回一个
    /// RequestId，此时操作并未立即完成。实例操作结果可以通过调用 DescribeInstances
    /// 接口查询，如果实例的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/47570>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn start_instances(
        &self,
        request: crate::StartInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("StartInstances", request);
        self.execute_no_data(req).await
    }

    /// StopInstances 本接口（StopInstances）用于关闭一个或多个实例。 只有状态为 RUNNING 的实例才可以进行此操作。 接口调用成功时，实例会进入 STOPPING
    /// 状态；关闭实例成功时，实例会进入 STOPPED 状态。 支持批量操作。每次请求批量实例的上限为 100。 本接口为异步接口，请求发送成功后会返回一个
    /// RequestId，此时操作并未立即完成。实例操作结果可以通过调用 DescribeInstances
    /// 接口查询，如果实例的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/47569>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn stop_instances(
        &self,
        request: crate::StopInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("StopInstances", request);
        self.execute_no_data(req).await
    }

    /// TerminateInstances 本接口 (TerminateInstances) 用于销毁实例。 处于 SHUTDOWN 状态的实例，可通过本接口销毁，且不可恢复。
    /// 支持批量操作，每次请求批量实例的上限为100。 本接口为异步接口，请求发送成功后会返回一个 RequestId，此时操作并未立即完成。实例操作结果可以通过调用
    /// DescribeInstances 接口查询，如果返回列表中不存在该实例，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55545>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn terminate_instances(
        &self,
        request: crate::TerminateInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("TerminateInstances", request);
        self.execute_no_data(req).await
    }
}
