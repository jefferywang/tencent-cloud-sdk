//! 主题管理与主题分区（已废弃）相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建日志或指标主题（CreateTopic）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56456>
    pub async fn create_topic(
        &self,
        request: crate::CreateTopicRequest,
    ) -> SdkResult<SdkResponse<crate::CreateTopicResponse>> {
        let req = new_sdk_request("CreateTopic", request);
        self.execute(req).await
    }

    /// 修改日志或指标主题（ModifyTopic）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56453>
    pub async fn modify_topic(
        &self,
        request: crate::ModifyTopicRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyTopic", request);
        self.execute_no_data(req).await
    }

    /// 删除日志或指标主题（DeleteTopic）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56455>
    pub async fn delete_topic(
        &self,
        request: crate::DeleteTopicRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteTopic", request);
        self.execute_no_data(req).await
    }

    /// 获取日志或指标主题列表，支持分页（DescribeTopics）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56454>
    pub async fn describe_topics(
        &self,
        request: crate::DescribeTopicsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTopicsResponse>> {
        let req = new_sdk_request("DescribeTopics", request);
        self.execute(req).await
    }

    /// 获取分区列表（DescribePartitions）。
    ///
    /// 官方已废弃该接口。如需获取分区数量，请使用 [`Client::describe_topics`]。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56470>
    pub async fn describe_partitions(
        &self,
        request: crate::DescribePartitionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePartitionsResponse>> {
        let req = new_sdk_request("DescribePartitions", request);
        self.execute(req).await
    }

    /// 分裂主题分区（SplitPartition）。
    ///
    /// 官方已废弃该接口。如需修改分区数量，请使用 [`Client::modify_topic`]。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56468>
    pub async fn split_partition(
        &self,
        request: crate::SplitPartitionRequest,
    ) -> SdkResult<SdkResponse<crate::SplitPartitionResponse>> {
        let req = new_sdk_request("SplitPartition", request);
        self.execute(req).await
    }

    /// 合并分区（MergePartition）。
    ///
    /// 官方已废弃该接口。如需修改分区数量，请使用 [`Client::modify_topic`]。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56469>
    pub async fn merge_partition(
        &self,
        request: crate::MergePartitionRequest,
    ) -> SdkResult<SdkResponse<crate::MergePartitionResponse>> {
        let req = new_sdk_request("MergePartition", request);
        self.execute(req).await
    }
}
