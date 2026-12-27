//! 备份相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建数据库备份（CreateBackup）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15844>
    pub async fn create_backup(
        &self,
        request: crate::CreateBackupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateBackupResponse>> {
        let req = new_sdk_request("CreateBackup", request);
        self.execute(req).await
    }

    /// 删除数据库备份（DeleteBackup）。
    ///
    /// 只支持删除手动发起的备份。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15841>
    pub async fn delete_backup(
        &self,
        request: crate::DeleteBackupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteBackup", request);
        self.execute_no_data(req).await
    }

    /// 查询当前地域用户设置的默认备份下载来源限制（DescribeBackupDownloadRestriction）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/63891>
    pub async fn describe_backup_download_restriction(
        &self,
        request: crate::DescribeBackupDownloadRestrictionRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBackupDownloadRestrictionResponse>> {
        let req = new_sdk_request("DescribeBackupDownloadRestriction", request);
        self.execute(req).await
    }

    /// 查询用户的备份概览（DescribeBackupOverview）。
    ///
    /// 返回用户当前备份总个数、备份总的占用容量、赠送的免费容量、计费容量（容量单位为字节）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/41229>
    pub async fn describe_backup_overview(
        &self,
        request: crate::DescribeBackupOverviewRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBackupOverviewResponse>> {
        let req = new_sdk_request("DescribeBackupOverview", request);
        self.execute(req).await
    }

    /// 查询备份的统计情况（DescribeBackupSummaries）。
    ///
    /// 返回以实例为维度的备份占用容量，以及每个实例的数据备份和日志备份的个数和容量（容量单位为字节）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/41228>
    pub async fn describe_backup_summaries(
        &self,
        request: crate::DescribeBackupSummariesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBackupSummariesResponse>> {
        let req = new_sdk_request("DescribeBackupSummaries", request);
        self.execute(req).await
    }

    /// 查询用户在当前地域总的日志备份概览（DescribeBinlogBackupOverview）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/41227>
    pub async fn describe_binlog_backup_overview(
        &self,
        request: crate::DescribeBinlogBackupOverviewRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBinlogBackupOverviewResponse>> {
        let req = new_sdk_request("DescribeBinlogBackupOverview", request);
        self.execute(req).await
    }

    /// 查询用户在当前地域总的数据备份概览（DescribeDataBackupOverview）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/41226>
    pub async fn describe_data_backup_overview(
        &self,
        request: crate::DescribeDataBackupOverviewRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDataBackupOverviewResponse>> {
        let req = new_sdk_request("DescribeDataBackupOverview", request);
        self.execute(req).await
    }

    /// 查询实例本地 binlog 保留策略（DescribeLocalBinlogConfig）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/68174>
    pub async fn describe_local_binlog_config(
        &self,
        request: crate::DescribeLocalBinlogConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLocalBinlogConfigResponse>> {
        let req = new_sdk_request("DescribeLocalBinlogConfig", request);
        self.execute(req).await
    }

    /// 查询数据库异地备份配置信息（DescribeRemoteBackupConfig）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/84375>
    pub async fn describe_remote_backup_config(
        &self,
        request: crate::DescribeRemoteBackupConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRemoteBackupConfigResponse>> {
        let req = new_sdk_request("DescribeRemoteBackupConfig", request);
        self.execute(req).await
    }

    /// 获取云数据库实例的慢查询日志（DescribeSlowLogs）。
    ///
    /// 若单次查询数据量过大，则有可能响应超时，建议缩短单次查询时间范围，如一小时，避免导致超时。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15845>
    pub async fn describe_slow_logs(
        &self,
        request: crate::DescribeSlowLogsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSlowLogsResponse>> {
        let req = new_sdk_request("DescribeSlowLogs", request);
        self.execute(req).await
    }

    /// 修改用户当前地域的备份文件限制下载来源（ModifyBackupDownloadRestriction）。
    ///
    /// 可以设置内外网均可下载、仅内网可下载，或内网指定的 vpc、ip 可以下载。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/63890>
    pub async fn modify_backup_download_restriction(
        &self,
        request: crate::ModifyBackupDownloadRestrictionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyBackupDownloadRestriction", request);
        self.execute_no_data(req).await
    }

    /// 修改实例本地 binlog 保留策略（ModifyLocalBinlogConfig）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/68173>
    pub async fn modify_local_binlog_config(
        &self,
        request: crate::ModifyLocalBinlogConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyLocalBinlogConfig", request);
        self.execute_no_data(req).await
    }

    /// 修改数据库异地备份配置信息（ModifyRemoteBackupConfig）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/84374>
    pub async fn modify_remote_backup_config(
        &self,
        request: crate::ModifyRemoteBackupConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyRemoteBackupConfig", request);
        self.execute_no_data(req).await
    }

    /// 查询云数据库实例的备份数据（DescribeBackups）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15842>
    pub async fn describe_backups(
        &self,
        request: crate::DescribeBackupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBackupsResponse>> {
        let req = new_sdk_request("DescribeBackups", request);
        self.execute(req).await
    }

    /// 查询数据库备份配置信息（DescribeBackupConfig）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15837>
    pub async fn describe_backup_config(
        &self,
        request: crate::DescribeBackupConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBackupConfigResponse>> {
        let req = new_sdk_request("DescribeBackupConfig", request);
        self.execute(req).await
    }

    /// 查询备份文件解密密钥（DescribeBackupDecryptionKey）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/91083>
    pub async fn describe_backup_decryption_key(
        &self,
        request: crate::DescribeBackupDecryptionKeyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBackupDecryptionKeyResponse>> {
        let req = new_sdk_request("DescribeBackupDecryptionKey", request);
        self.execute(req).await
    }

    /// 查询实例默认备份加密状态（DescribeBackupEncryptionStatus）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/86508>
    pub async fn describe_backup_encryption_status(
        &self,
        request: crate::DescribeBackupEncryptionStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBackupEncryptionStatusResponse>> {
        let req = new_sdk_request("DescribeBackupEncryptionStatus", request);
        self.execute(req).await
    }

    /// 查询云数据库实例的 binlog 文件列表（DescribeBinlogs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15843>
    pub async fn describe_binlogs(
        &self,
        request: crate::DescribeBinlogsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBinlogsResponse>> {
        let req = new_sdk_request("DescribeBinlogs", request);
        self.execute(req).await
    }

    /// 修改数据库备份配置信息（ModifyBackupConfig）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15839>
    pub async fn modify_backup_config(
        &self,
        request: crate::ModifyBackupConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyBackupConfig", request);
        self.execute_no_data(req).await
    }

    /// 设置实例备份文件是否加密（ModifyBackupEncryptionStatus）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/86507>
    pub async fn modify_backup_encryption_status(
        &self,
        request: crate::ModifyBackupEncryptionStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyBackupEncryptionStatus", request);
        self.execute_no_data(req).await
    }
}
