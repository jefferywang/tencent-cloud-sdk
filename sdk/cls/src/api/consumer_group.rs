//! 统一消费（消费组）相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建消费组（CreateConsumerGroup）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126715>
    pub async fn create_consumer_group(
        &self,
        request: crate::CreateConsumerGroupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateConsumerGroupResponse>> {
        let req = new_sdk_request("CreateConsumerGroup", request);
        self.execute(req).await
    }

    /// 删除消费组（DeleteConsumerGroup）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126714>
    pub async fn delete_consumer_group(
        &self,
        request: crate::DeleteConsumerGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteConsumerGroup", request);
        self.execute_no_data(req).await
    }

    /// 更新消费组信息（ModifyConsumerGroup）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126711>
    pub async fn modify_consumer_group(
        &self,
        request: crate::ModifyConsumerGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyConsumerGroup", request);
        self.execute_no_data(req).await
    }

    /// 获取消费组列表（DescribeConsumerGroups）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126713>
    pub async fn describe_consumer_groups(
        &self,
        request: crate::DescribeConsumerGroupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConsumerGroupsResponse>> {
        let req = new_sdk_request("DescribeConsumerGroups", request);
        self.execute(req).await
    }

    /// 提交消费点位（CommitConsumerOffsets）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126716>
    pub async fn commit_consumer_offsets(
        &self,
        request: crate::CommitConsumerOffsetsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CommitConsumerOffsets", request);
        self.execute_no_data(req).await
    }

    /// 获取消费组点位信息（DescribeConsumerOffsets）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126712>
    pub async fn describe_consumer_offsets(
        &self,
        request: crate::DescribeConsumerOffsetsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConsumerOffsetsResponse>> {
        let req = new_sdk_request("DescribeConsumerOffsets", request);
        self.execute(req).await
    }

    /// 上报消费组心跳（SendConsumerHeartbeat）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126710>
    pub async fn send_consumer_heartbeat(
        &self,
        request: crate::SendConsumerHeartbeatRequest,
    ) -> SdkResult<SdkResponse<crate::SendConsumerHeartbeatResponse>> {
        let req = new_sdk_request("SendConsumerHeartbeat", request);
        self.execute(req).await
    }
}
