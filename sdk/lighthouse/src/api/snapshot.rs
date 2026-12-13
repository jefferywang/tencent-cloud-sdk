//! 快照相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ApplyInstanceSnapshot 本接口（ApplyInstanceSnapshot）用于回滚指定实例的系统盘快照。 – 仅支持回滚到原系统盘。 – 用于回滚的快照必须处于
    /// NORMAL 状态。快照状态可以通过 [DescribeSnapshots](https://cloud.tencent.com/document/product/1207/54388)
    /// 接口查询，见输出参数中 SnapshotState 字段解释。 – 回滚快照时，实例的状态必须为 STOPPED 或 RUNNING，可通过
    /// [DescribeInstances](https://cloud.tencent.com/document/product/1207/47573) 接口查询实例状态。处于 RUNNING
    /// 状态的实例会强制关机，然后回滚快照。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/54391>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn apply_instance_snapshot(
        &self,
        request: crate::ApplyInstanceSnapshotRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ApplyInstanceSnapshot", request);
        self.execute_no_data(req).await
    }

    /// CreateInstanceSnapshot 本接口（CreateInstanceSnapshot）用于创建指定实例的系统盘快照。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/54390>
    pub async fn create_instance_snapshot(
        &self,
        request: crate::CreateInstanceSnapshotRequest,
    ) -> SdkResult<SdkResponse<crate::CreateInstanceSnapshotResponse>> {
        let req = new_sdk_request("CreateInstanceSnapshot", request);
        self.execute(req).await
    }

    /// DeleteSnapshots 本接口（DeleteSnapshots）用于删除快照。 快照必须处于 NORMAL 状态，快照状态可以通过 DescribeSnapshots
    /// 接口查询，见输出参数中 SnapshotState 字段解释。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/54389>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_snapshots(
        &self,
        request: crate::DeleteSnapshotsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSnapshots", request);
        self.execute_no_data(req).await
    }

    /// DescribeSnapshots 本接口（DescribeSnapshots）用于查询快照的详细信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/54388>
    pub async fn describe_snapshots(
        &self,
        request: crate::DescribeSnapshotsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSnapshotsResponse>> {
        let req = new_sdk_request("DescribeSnapshots", request);
        self.execute(req).await
    }

    /// DescribeSnapshotsDeniedActions 本接口（DescribeSnapshotsDeniedActions）用于查询一个或多个快照的操作限制列表信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55535>
    pub async fn describe_snapshots_denied_actions(
        &self,
        request: crate::DescribeSnapshotsDeniedActionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSnapshotsDeniedActionsResponse>> {
        let req = new_sdk_request("DescribeSnapshotsDeniedActions", request);
        self.execute(req).await
    }

    /// ModifySnapshotAttribute 本接口（ModifySnapshotAttribute）用于修改指定快照的属性。 “快照名称”仅为方便用户自己管理之用。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/54387>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_snapshot_attribute(
        &self,
        request: crate::ModifySnapshotAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySnapshotAttribute", request);
        self.execute_no_data(req).await
    }
}
