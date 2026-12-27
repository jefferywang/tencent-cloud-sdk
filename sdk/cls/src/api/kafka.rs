//! Kafka 协议消费、投递 CKafka 任务与 Kafka 数据订阅相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 打开 Kafka 协议消费功能（OpenKafkaConsumer）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/72339>
    pub async fn open_kafka_consumer(
        &self,
        request: crate::OpenKafkaConsumerRequest,
    ) -> SdkResult<SdkResponse<crate::OpenKafkaConsumerResponse>> {
        let req = new_sdk_request("OpenKafkaConsumer", request);
        self.execute(req).await
    }

    /// 关闭 Kafka 协议消费（CloseKafkaConsumer）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/72340>
    pub async fn close_kafka_consumer(
        &self,
        request: crate::CloseKafkaConsumerRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CloseKafkaConsumer", request);
        self.execute_no_data(req).await
    }

    /// 修改 Kafka 协议消费信息（ModifyKafkaConsumer）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/95720>
    pub async fn modify_kafka_consumer(
        &self,
        request: crate::ModifyKafkaConsumerRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyKafkaConsumer", request);
        self.execute_no_data(req).await
    }

    /// 获取 Kafka 协议消费信息（DescribeKafkaConsumer）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/95719>
    pub async fn describe_kafka_consumer(
        &self,
        request: crate::DescribeKafkaConsumerRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeKafkaConsumerResponse>> {
        let req = new_sdk_request("DescribeKafkaConsumer", request);
        self.execute(req).await
    }

    /// 获取 Kafka 协议消费组详情（DescribeKafkaConsumerGroupDetail）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/123312>
    pub async fn describe_kafka_consumer_group_detail(
        &self,
        request: crate::DescribeKafkaConsumerGroupDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeKafkaConsumerGroupDetailResponse>> {
        let req = new_sdk_request("DescribeKafkaConsumerGroupDetail", request);
        self.execute(req).await
    }

    /// 获取 Kafka 协议消费组信息列表（DescribeKafkaConsumerGroupList）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/123311>
    pub async fn describe_kafka_consumer_group_list(
        &self,
        request: crate::DescribeKafkaConsumerGroupListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeKafkaConsumerGroupListResponse>> {
        let req = new_sdk_request("DescribeKafkaConsumerGroupList", request);
        self.execute(req).await
    }

    /// 修改 Kafka 协议消费组点位（ModifyKafkaConsumerGroupOffset）。
    ///
    /// 官方文档的输入参数表未列出业务参数。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/123310>
    pub async fn modify_kafka_consumer_group_offset(
        &self,
        request: crate::ModifyKafkaConsumerGroupOffsetRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyKafkaConsumerGroupOffsetResponse>> {
        let req = new_sdk_request("ModifyKafkaConsumerGroupOffset", request);
        self.execute(req).await
    }

    /// Kafka 协议消费预览（DescribeKafkaConsumerPreview）。
    ///
    /// 官方文档的输入、输出参数表均未列出业务字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126751>
    pub async fn describe_kafka_consumer_preview(
        &self,
        request: crate::DescribeKafkaConsumerPreviewRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DescribeKafkaConsumerPreview", request);
        self.execute_no_data(req).await
    }

    /// 获取 Kafka 协议消费主题信息列表（DescribeKafkaConsumerTopics）。
    ///
    /// 官方文档的输入、输出参数表均未列出业务字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126750>
    pub async fn describe_kafka_consumer_topics(
        &self,
        request: crate::DescribeKafkaConsumerTopicsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DescribeKafkaConsumerTopics", request);
        self.execute_no_data(req).await
    }

    /// 创建投递 CKafka 任务（CreateConsumer）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/66228>
    pub async fn create_consumer(
        &self,
        request: crate::CreateConsumerRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateConsumer", request);
        self.execute_no_data(req).await
    }

    /// 删除投递 CKafka 任务（DeleteConsumer）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/66227>
    pub async fn delete_consumer(
        &self,
        request: crate::DeleteConsumerRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteConsumer", request);
        self.execute_no_data(req).await
    }

    /// 修改投递 CKafka 任务（ModifyConsumer）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/66225>
    pub async fn modify_consumer(
        &self,
        request: crate::ModifyConsumerRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyConsumer", request);
        self.execute_no_data(req).await
    }

    /// 获取投递 CKafka 配置（DescribeConsumer）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/66226>
    pub async fn describe_consumer(
        &self,
        request: crate::DescribeConsumerRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConsumerResponse>> {
        let req = new_sdk_request("DescribeConsumer", request);
        self.execute(req).await
    }

    /// 获取投递 CKafka 规则信息列表（DescribeConsumers）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126736>
    pub async fn describe_consumers(
        &self,
        request: crate::DescribeConsumersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConsumersResponse>> {
        let req = new_sdk_request("DescribeConsumers", request);
        self.execute(req).await
    }

    /// Kafka 投递数据预览（DescribeConsumerPreview）。
    ///
    /// 官方文档的输入、输出参数表均未列出业务字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126737>
    pub async fn describe_consumer_preview(
        &self,
        request: crate::DescribeConsumerPreviewRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DescribeConsumerPreview", request);
        self.execute_no_data(req).await
    }

    /// 创建 Kafka 数据订阅任务（CreateKafkaRecharge）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/94448>
    pub async fn create_kafka_recharge(
        &self,
        request: crate::CreateKafkaRechargeRequest,
    ) -> SdkResult<SdkResponse<crate::CreateKafkaRechargeResponse>> {
        let req = new_sdk_request("CreateKafkaRecharge", request);
        self.execute(req).await
    }

    /// 删除 Kafka 数据订阅任务（DeleteKafkaRecharge）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/94447>
    pub async fn delete_kafka_recharge(
        &self,
        request: crate::DeleteKafkaRechargeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteKafkaRecharge", request);
        self.execute_no_data(req).await
    }

    /// 修改 Kafka 数据订阅任务（ModifyKafkaRecharge）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/94445>
    pub async fn modify_kafka_recharge(
        &self,
        request: crate::ModifyKafkaRechargeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyKafkaRecharge", request);
        self.execute_no_data(req).await
    }

    /// 获取 Kafka 数据订阅任务（DescribeKafkaRecharges）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/94446>
    pub async fn describe_kafka_recharges(
        &self,
        request: crate::DescribeKafkaRechargesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeKafkaRechargesResponse>> {
        let req = new_sdk_request("DescribeKafkaRecharges", request);
        self.execute(req).await
    }

    /// 预览 Kafka 数据订阅任务客户日志信息（PreviewKafkaRecharge）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/94444>
    pub async fn preview_kafka_recharge(
        &self,
        request: crate::PreviewKafkaRechargeRequest,
    ) -> SdkResult<SdkResponse<crate::PreviewKafkaRechargeResponse>> {
        let req = new_sdk_request("PreviewKafkaRecharge", request);
        self.execute(req).await
    }

    /// 校验 Kafka 服务集群是否可以正常访问（CheckRechargeKafkaServer）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/94449>
    pub async fn check_recharge_kafka_server(
        &self,
        request: crate::CheckRechargeKafkaServerRequest,
    ) -> SdkResult<SdkResponse<crate::CheckRechargeKafkaServerResponse>> {
        let req = new_sdk_request("CheckRechargeKafkaServer", request);
        self.execute(req).await
    }
}
