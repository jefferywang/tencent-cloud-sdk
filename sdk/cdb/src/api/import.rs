//! 数据导入相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建云数据库数据导入任务（CreateDBImportJob）。
    ///
    /// 用于数据导入任务的文件，必须提前上传到腾讯云。用户须在控制台进行文件导入。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15858>
    pub async fn create_db_import_job(
        &self,
        request: crate::CreateDBImportJobRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDBImportJobResponse>> {
        let req = new_sdk_request("CreateDBImportJob", request);
        self.execute(req).await
    }

    /// 查询云数据库导入任务操作日志（DescribeDBImportRecords）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15856>
    pub async fn describe_db_import_records(
        &self,
        request: crate::DescribeDBImportRecordsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBImportRecordsResponse>> {
        let req = new_sdk_request("DescribeDBImportRecords", request);
        self.execute(req).await
    }

    /// 查询用户导入的 SQL 文件列表（DescribeUploadedFiles）。
    ///
    /// 官方说明：全地域公共参数 `Region` 均为 `ap-shanghai`，请使用绑定
    /// [`Region::Shanghai`](crate::Region::Shanghai) 的客户端调用。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/30161>
    pub async fn describe_uploaded_files(
        &self,
        request: crate::DescribeUploadedFilesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeUploadedFilesResponse>> {
        let req = new_sdk_request("DescribeUploadedFiles", request);
        self.execute(req).await
    }

    /// 终止数据导入任务（StopDBImportJob）。
    ///
    /// 只有未完成的导入任务支持被终止，且终止后已执行的 SQL 部分会被保留。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15857>
    pub async fn stop_db_import_job(
        &self,
        request: crate::StopDBImportJobRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("StopDBImportJob", request);
        self.execute_no_data(req).await
    }
}
