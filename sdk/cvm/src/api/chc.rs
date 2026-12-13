//! 云托付物理服务器相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ConfigureChcAssistVpc 配置CHC物理服务器的带外和部署网络。传入带外网络和部署网络信息
    /// 官方文档：<https://cloud.tencent.com/document/product/213/76417>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn configure_chc_assist_vpc(
        &self,
        request: crate::ConfigureChcAssistVpcRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ConfigureChcAssistVpc", request);
        self.execute_no_data(req).await
    }

    /// ConfigureChcDeployVpc 配置CHC物理服务器部署网络
    /// 官方文档：<https://cloud.tencent.com/document/product/213/76416>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn configure_chc_deploy_vpc(
        &self,
        request: crate::ConfigureChcDeployVpcRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ConfigureChcDeployVpc", request);
        self.execute_no_data(req).await
    }

    /// DescribeChcDeniedActions 查询CHC物理服务器禁止做的操作，返回给用户
    /// 官方文档：<https://cloud.tencent.com/document/product/213/78724>
    pub async fn describe_chc_denied_actions(
        &self,
        request: crate::DescribeChcDeniedActionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeChcDeniedActionsResponse>> {
        let req = new_sdk_request("DescribeChcDeniedActions", request);
        self.execute(req).await
    }

    /// DescribeChcHosts 本接口 (DescribeChcHosts) 用于查询一个或多个CHC物理服务器详细信息。
    /// 可以根据实例`ID`、实例名称或者设备类型等信息来查询实例的详细信息。过滤信息详细请见过滤器`Filter`。
    /// 如果参数为空，返回当前用户一定数量（`Limit`所指定的数量，默认为20）的实例。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/76366>
    pub async fn describe_chc_hosts(
        &self,
        request: crate::DescribeChcHostsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeChcHostsResponse>> {
        let req = new_sdk_request("DescribeChcHosts", request);
        self.execute(req).await
    }

    /// DescribeChcImportTask 本接口 (DescribeChcImportTask) 用于查询 CHC 物理服务器导入任务的执行结果。 – 调用 ImportChcHosts
    /// 后，可通过本接口轮询任务状态及每台设备的导入详情。 –
    /// 任务状态包括：RUNNING（执行中）、SUCCESS（全部成功）、FAILED（全部失败）、PARTIALLY_FAILED（部分失败）。 – 任务执行中时，TaskResultSet
    /// 为空数组；任务结束后，返回每台设备 SN 粒度的导入结果。 – 导入成功的设备会返回分配的 CHC 物理服务器 ID（如 chc-xxxxxxxx）。 –
    /// 导入失败的设备会返回错误码（ErrorCode）和错误描述（ErrorMsg），便于定位具体原因（如 SN 重复、SN 在 CMDB 中不存在等）。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/141909>
    pub async fn describe_chc_import_task(
        &self,
        request: crate::DescribeChcImportTaskRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeChcImportTaskResponse>> {
        let req = new_sdk_request("DescribeChcImportTask", request);
        self.execute(req).await
    }

    /// ImportChcHosts 本接口 (ImportChcHosts) 用于批量导入 CHC 物理服务器。 – 客户机架上架完成后，可通过本接口将设备信息批量导入到 CHC 平台。 –
    /// 导入为异步流程，调用成功后返回任务 ID，可通过 DescribeChcImportTask 接口轮询每台设备的导入结果。 – 单次请求最多导入 100 台设备，超过请分批提交。 –
    /// 需传入每台设备的序列号（SN）、CPU 核数、内存大小、磁盘规格、网卡带宽、硬件架构、启动模式、机型名称、BMC 账号及密码。 – 网卡带宽支持
    /// 1G、10G、25G、50G、100G、200G；架构支持 X86 和 ARM；启动模式支持 LEGACY（Legacy BIOS）和 UEFI。 – 若设备无带外，则 BMC
    /// 账号及密码可传空字符串。 – 若某台设备的 SN 在 CMDB 中不存在，或导入的 SN 已存在于 CHC 平台（重复导入），或业务模块不正确，该设备导入失败，不影响同批次其他设备的导入。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/141908>
    pub async fn import_chc_hosts(
        &self,
        request: crate::ImportChcHostsRequest,
    ) -> SdkResult<SdkResponse<crate::ImportChcHostsResponse>> {
        let req = new_sdk_request("ImportChcHosts", request);
        self.execute(req).await
    }

    /// ModifyChcAttribute 修改CHC物理服务器的属性
    /// 官方文档：<https://cloud.tencent.com/document/product/213/76415>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_chc_attribute(
        &self,
        request: crate::ModifyChcAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyChcAttribute", request);
        self.execute_no_data(req).await
    }

    /// ModifyChcNetworkMode
    /// ModifyChcNetworkMode接口用于切换CHC物理服务器的网络模式，适用于客户使用自建pxe环境装机，调用此接口切换部署网络和业务网络。**调用此接口会影响到业务网络，请明确使用方法后再调用**。
    /// – 切换部署网络：传入参数NetworkMode=DEPLOY。只有当CHC服务器状态为“可生产”或“已生产”，并且配置了部署网络才可以切换，否则API直接报错。 –
    /// 切换业务网络：传入参数NetworkMode=BUSINESS。只有当CHC服务器状态为“已生产”时才可以切换，否则API直接报错。
    /// 切换网络模式是一个异步操作，可以通过DescribeChcHosts轮询查询设备的NetworkMode和操作状态来判断是否切换成功 –
    /// 切换部署网络：chc物理服务器如下参数值为以下值是判断切换成功：NetworkMode=DEPLOY，LatestOperation=SwitchChcDeployNetwork,
    /// LatestOperationState=SUCCESS。 –
    /// 切换业务网络：chc物理服务器如下参数值为以下值是判断切换成功：NetworkMode=BUSINESS，LatestOperation=SwitchChcBusinessNetwork,
    /// LatestOperationState=SUCCESS。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/131129>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_chc_network_mode(
        &self,
        request: crate::ModifyChcNetworkModeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyChcNetworkMode", request);
        self.execute_no_data(req).await
    }

    /// RemoveChcAssistVpc 清理CHC物理服务器的带外网络和部署网络
    /// 官方文档：<https://cloud.tencent.com/document/product/213/76414>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn remove_chc_assist_vpc(
        &self,
        request: crate::RemoveChcAssistVpcRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RemoveChcAssistVpc", request);
        self.execute_no_data(req).await
    }

    /// RemoveChcDeployVpc 清理CHC物理服务器的部署网络
    /// 官方文档：<https://cloud.tencent.com/document/product/213/76413>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn remove_chc_deploy_vpc(
        &self,
        request: crate::RemoveChcDeployVpcRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RemoveChcDeployVpc", request);
        self.execute_no_data(req).await
    }
}
