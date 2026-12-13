//! 备份点相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ApplyDiskBackup 本接口（ApplyDiskBackup）用于回滚指定云硬盘的备份点。 仅支持回滚到原云硬盘。 用于回滚的云硬盘备份点必须处于 NORMAL 状态。
    /// 云硬盘备份点状态可以通过 [DescribeDiskBackups](https://cloud.tencent.com/document/api/1207/84379) 接口查询。
    /// 回滚云硬盘备份点时，云硬盘的状态必须为 UNATTACHED或ATTACHED。 云硬盘状态可通过
    /// [DescribeDisks](https://cloud.tencent.com/document/api/1207/66093) 接口查询。 如果云硬盘处于
    /// ATTACHED状态，相关RUNNING 状态的实例会强制关机，然后回滚云硬盘备份点。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/84382>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn apply_disk_backup(
        &self,
        request: crate::ApplyDiskBackupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ApplyDiskBackup", request);
        self.execute_no_data(req).await
    }

    /// CreateDiskBackup 本接口 ( CreateDiskBackup ) 用于创建指定云硬盘（当前只支持数据盘）的备份点。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/84381>
    pub async fn create_disk_backup(
        &self,
        request: crate::CreateDiskBackupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDiskBackupResponse>> {
        let req = new_sdk_request("CreateDiskBackup", request);
        self.execute(req).await
    }

    /// DeleteDiskBackups 本接口（DeleteDiskBackups）用于删除云硬盘备份点。 云硬盘备份点必须处于 NORMAL 状态，云硬盘备份点状态可以通过
    /// [DescribeDiskBackups](https://cloud.tencent.com/document/api/1207/84379)接口查询，见输出参数中
    /// DiskBackupState 字段解释。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/84380>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_disk_backups(
        &self,
        request: crate::DeleteDiskBackupsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDiskBackups", request);
        self.execute_no_data(req).await
    }

    /// DescribeDiskBackups 本接口（DescribeDiskBackups）用于查询云硬盘备份点的详细信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/84379>
    pub async fn describe_disk_backups(
        &self,
        request: crate::DescribeDiskBackupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDiskBackupsResponse>> {
        let req = new_sdk_request("DescribeDiskBackups", request);
        self.execute(req).await
    }

    /// DescribeDiskBackupsDeniedActions 本接口（DescribeDiskBackupsDeniedActions）用于查询一个或多个云硬盘备份点的操作限制列表信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/84378>
    pub async fn describe_disk_backups_denied_actions(
        &self,
        request: crate::DescribeDiskBackupsDeniedActionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDiskBackupsDeniedActionsResponse>> {
        let req = new_sdk_request("DescribeDiskBackupsDeniedActions", request);
        self.execute(req).await
    }

    /// ModifyDiskBackupsAttribute 本接口 (ModifyDiskBackupsAttribute) 用于修改云硬盘备份点属性。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/84377>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_disk_backups_attribute(
        &self,
        request: crate::ModifyDiskBackupsAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDiskBackupsAttribute", request);
        self.execute_no_data(req).await
    }
}
