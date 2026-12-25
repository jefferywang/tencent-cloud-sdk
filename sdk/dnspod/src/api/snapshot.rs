//! 快照相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1427/56194>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CheckRecordSnapshotRollback 回滚前检查单条记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83186>
    pub async fn check_record_snapshot_rollback(
        &self,
        request: crate::CheckRecordSnapshotRollbackRequest,
    ) -> SdkResult<SdkResponse<crate::CheckRecordSnapshotRollbackResponse>> {
        let req = new_sdk_request("CheckRecordSnapshotRollback", request);
        self.execute(req).await
    }

    /// CheckSnapshotRollback 快照回滚前检查
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83185>
    pub async fn check_snapshot_rollback(
        &self,
        request: crate::CheckSnapshotRollbackRequest,
    ) -> SdkResult<SdkResponse<crate::CheckSnapshotRollbackResponse>> {
        let req = new_sdk_request("CheckSnapshotRollback", request);
        self.execute(req).await
    }

    /// CreateSnapshot 创建快照
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83184>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_snapshot(
        &self,
        request: crate::CreateSnapshotRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateSnapshot", request);
        self.execute_no_data(req).await
    }

    /// DeleteSnapshot 删除快照
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83183>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_snapshot(
        &self,
        request: crate::DeleteSnapshotRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSnapshot", request);
        self.execute_no_data(req).await
    }

    /// DescribeRecordSnapshotRollbackResult 查询解析记录重新回滚的结果
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83182>
    pub async fn describe_record_snapshot_rollback_result(
        &self,
        request: crate::DescribeRecordSnapshotRollbackResultRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordSnapshotRollbackResultResponse>> {
        let req = new_sdk_request("DescribeRecordSnapshotRollbackResult", request);
        self.execute(req).await
    }

    /// DescribeSnapshotConfig 查询解析快照配置
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83181>
    pub async fn describe_snapshot_config(
        &self,
        request: crate::DescribeSnapshotConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSnapshotConfigResponse>> {
        let req = new_sdk_request("DescribeSnapshotConfig", request);
        self.execute(req).await
    }

    /// DescribeSnapshotList 查询快照列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83180>
    pub async fn describe_snapshot_list(
        &self,
        request: crate::DescribeSnapshotListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSnapshotListResponse>> {
        let req = new_sdk_request("DescribeSnapshotList", request);
        self.execute(req).await
    }

    /// DescribeSnapshotRollbackResult 查询快照回滚结果
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83179>
    pub async fn describe_snapshot_rollback_result(
        &self,
        request: crate::DescribeSnapshotRollbackResultRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSnapshotRollbackResultResponse>> {
        let req = new_sdk_request("DescribeSnapshotRollbackResult", request);
        self.execute(req).await
    }

    /// DescribeSnapshotRollbackTask 查询最近一次回滚
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83178>
    pub async fn describe_snapshot_rollback_task(
        &self,
        request: crate::DescribeSnapshotRollbackTaskRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSnapshotRollbackTaskResponse>> {
        let req = new_sdk_request("DescribeSnapshotRollbackTask", request);
        self.execute(req).await
    }

    /// DownloadSnapshot 下载快照
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83177>
    pub async fn download_snapshot(
        &self,
        request: crate::DownloadSnapshotRequest,
    ) -> SdkResult<SdkResponse<crate::DownloadSnapshotResponse>> {
        let req = new_sdk_request("DownloadSnapshot", request);
        self.execute(req).await
    }

    /// ModifySnapshotConfig 修改快照配置
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83176>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_snapshot_config(
        &self,
        request: crate::ModifySnapshotConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySnapshotConfig", request);
        self.execute_no_data(req).await
    }

    /// RollbackRecordSnapshot 重新回滚指定解析记录快照
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83175>
    pub async fn rollback_record_snapshot(
        &self,
        request: crate::RollbackRecordSnapshotRequest,
    ) -> SdkResult<SdkResponse<crate::RollbackRecordSnapshotResponse>> {
        let req = new_sdk_request("RollbackRecordSnapshot", request);
        self.execute(req).await
    }

    /// RollbackSnapshot 回滚快照
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83174>
    pub async fn rollback_snapshot(
        &self,
        request: crate::RollbackSnapshotRequest,
    ) -> SdkResult<SdkResponse<crate::RollbackSnapshotResponse>> {
        let req = new_sdk_request("RollbackSnapshot", request);
        self.execute(req).await
    }
}
