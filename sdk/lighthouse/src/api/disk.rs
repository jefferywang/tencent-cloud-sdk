//! 云硬盘相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// AttachDisks 本接口（AttachDisks）用于挂载一个或多个云硬盘。
    /// 只能挂载磁盘状态（DiskState）处于待挂载（UNATTACHED）状态的云硬盘，磁盘状态可通过接口查询云硬盘（DescribeDisks）获取
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66096>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn attach_disks(
        &self,
        request: crate::AttachDisksRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AttachDisks", request);
        self.execute_no_data(req).await
    }

    /// CreateDisks 本接口(CreateDisks)用于创建一个或多个云硬盘。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/90853>
    pub async fn create_disks(
        &self,
        request: crate::CreateDisksRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDisksResponse>> {
        let req = new_sdk_request("CreateDisks", request);
        self.execute(req).await
    }

    /// DescribeDiskConfigs 本接口（DescribeDiskConfigs）用于查询云硬盘配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66095>
    pub async fn describe_disk_configs(
        &self,
        request: crate::DescribeDiskConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDiskConfigsResponse>> {
        let req = new_sdk_request("DescribeDiskConfigs", request);
        self.execute(req).await
    }

    /// DescribeDiskDiscount 本接口(DescribeDiskDiscount)用于查询云硬盘折扣信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66094>
    pub async fn describe_disk_discount(
        &self,
        request: crate::DescribeDiskDiscountRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDiskDiscountResponse>> {
        let req = new_sdk_request("DescribeDiskDiscount", request);
        self.execute(req).await
    }

    /// DescribeDisks 本接口（DescribeDisks）用于查询云硬盘信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66093>
    pub async fn describe_disks(
        &self,
        request: crate::DescribeDisksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDisksResponse>> {
        let req = new_sdk_request("DescribeDisks", request);
        self.execute(req).await
    }

    /// DescribeDisksDeniedActions 本接口（DescribeDisksDeniedActions）用于查询一个或多个云硬盘的操作限制列表信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66092>
    pub async fn describe_disks_denied_actions(
        &self,
        request: crate::DescribeDisksDeniedActionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDisksDeniedActionsResponse>> {
        let req = new_sdk_request("DescribeDisksDeniedActions", request);
        self.execute(req).await
    }

    /// DescribeDisksReturnable 本接口（DescribeDisksReturnable）用于查询云硬盘是否可退还。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66091>
    pub async fn describe_disks_returnable(
        &self,
        request: crate::DescribeDisksReturnableRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDisksReturnableResponse>> {
        let req = new_sdk_request("DescribeDisksReturnable", request);
        self.execute(req).await
    }

    /// DetachDisks 本接口（DetachDisks）用于卸载一个或多个云硬盘。该操作目前仅支持云硬盘类型为数据盘的云硬盘。 –
    /// 支持批量操作，卸载挂载在同一主机上的多块云硬盘。如果多块云硬盘中存在不允许卸载的云硬盘，则操作不执行，返回特定的错误码。 –
    /// 本接口为异步接口，当请求成功返回时，云硬盘并未立即卸载，可通过接口[DescribeDisks](https://cloud.tencent.com/document/product/362/16315)来查询对应云硬盘的状态，如果云硬盘的状态由“ATTACHED”变为“UNATTACHED”，则为卸载成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66090>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn detach_disks(
        &self,
        request: crate::DetachDisksRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DetachDisks", request);
        self.execute_no_data(req).await
    }

    /// InquirePriceCreateDisks 本接口（InquirePriceCreateDisks）用于新购云硬盘询价。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66089>
    pub async fn inquire_price_create_disks(
        &self,
        request: crate::InquirePriceCreateDisksRequest,
    ) -> SdkResult<SdkResponse<crate::InquirePriceCreateDisksResponse>> {
        let req = new_sdk_request("InquirePriceCreateDisks", request);
        self.execute(req).await
    }

    /// InquirePriceRenewDisks 本接口（InquirePriceRenewDisks）用于续费云硬盘询价。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66088>
    pub async fn inquire_price_renew_disks(
        &self,
        request: crate::InquirePriceRenewDisksRequest,
    ) -> SdkResult<SdkResponse<crate::InquirePriceRenewDisksResponse>> {
        let req = new_sdk_request("InquirePriceRenewDisks", request);
        self.execute(req).await
    }

    /// IsolateDisks 本接口(IsolateDisks)用于退还一个或多个轻量应用服务器云硬盘。 只有状态为 UNATTACHED 的数据盘才可以进行此操作。
    /// 接口调用成功后，云硬盘会进入SHUTDOWN 状态。 支持批量操作。每次请求批量资源的上限为 20。 本接口为异步接口，请求发送成功后会返回一个
    /// RequestId，此时操作并未立即完成。云硬盘操作结果可以通过调用
    /// [DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)
    /// 接口查询，如果云硬盘的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/90904>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn isolate_disks(
        &self,
        request: crate::IsolateDisksRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("IsolateDisks", request);
        self.execute_no_data(req).await
    }

    /// ModifyDisksAttribute 本接口(ModifyDisksAttribute)用于修改云硬盘属性。 云硬盘必须处于以下状态: ATTACHED（已挂载）
    /// UNATTACHED（待挂载）
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66087>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_disks_attribute(
        &self,
        request: crate::ModifyDisksAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDisksAttribute", request);
        self.execute_no_data(req).await
    }

    /// ModifyDisksBackupQuota 本接口(ModifyDisksBackupQuota)用于调整云硬盘备份点配额。 该操作目前仅支持状态是ATTACHED（已挂载）或
    /// UNATTACHED（待挂载）的云硬盘。 支持批量操作。每次批量请求云硬盘数量上限为15个。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/104011>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_disks_backup_quota(
        &self,
        request: crate::ModifyDisksBackupQuotaRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDisksBackupQuota", request);
        self.execute_no_data(req).await
    }

    /// ModifyDisksRenewFlag 本接口（ModifyDisksRenewFlag）用于修改云硬盘续费标识。 云硬盘需要处于以下状态： ATTACHED （已挂载）
    /// UNATTACHED （待挂载） ATTACHING （挂载中） DETACHING （卸载中）
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66086>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_disks_renew_flag(
        &self,
        request: crate::ModifyDisksRenewFlagRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDisksRenewFlag", request);
        self.execute_no_data(req).await
    }

    /// RenewDisks 本接口(RenewDisks)用于续费一个或多个轻量应用服务器云硬盘。 只有状态为 ATTACHED，UNATTACHED 或 SHUTDOWN
    /// 的数据盘才可以进行此操作。 支持批量操作。每次请求批量云硬盘的上限为 50。 本接口为异步接口，请求发送成功后会返回一个 RequestId，此时操作并未立即完成。云硬盘操作结果可以通过调用
    /// [DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)
    /// 接口查询，如果云硬盘的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/90903>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn renew_disks(
        &self,
        request: crate::RenewDisksRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RenewDisks", request);
        self.execute_no_data(req).await
    }

    /// ResizeDisks 本接口(ResizeDisks)用于扩容云硬盘。该操作目前仅支持云硬盘类型为数据盘且状态处于ATTACHED（已挂载）或 UNATTACHED（待挂载）的云硬盘。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/104010>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn resize_disks(
        &self,
        request: crate::ResizeDisksRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResizeDisks", request);
        self.execute_no_data(req).await
    }

    /// TerminateDisks 本接口（TerminateDisks）用于销毁一个或多个云硬盘。 云硬盘状态必须处于SHUTDOWN（已隔离）状态。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/66085>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn terminate_disks(
        &self,
        request: crate::TerminateDisksRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("TerminateDisks", request);
        self.execute_no_data(req).await
    }
}
