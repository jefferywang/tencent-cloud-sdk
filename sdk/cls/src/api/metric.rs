//! 指标查询、预聚合任务与指标采集配置相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 查询指定时刻指标的最新值（QueryMetric）。
    ///
    /// 如果该时刻向前推 5 分钟内均无指标数据，则无相应的查询结果。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/98729>
    pub async fn query_metric(
        &self,
        request: crate::QueryMetricRequest,
    ) -> SdkResult<SdkResponse<crate::QueryMetricResponse>> {
        let req = new_sdk_request("QueryMetric", request);
        self.execute(req).await
    }

    /// 查询指定时间范围内指标的变化趋势（QueryRangeMetric）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/98728>
    pub async fn query_range_metric(
        &self,
        request: crate::QueryRangeMetricRequest,
    ) -> SdkResult<SdkResponse<crate::QueryRangeMetricResponse>> {
        let req = new_sdk_request("QueryRangeMetric", request);
        self.execute(req).await
    }

    /// 创建指标预聚合任务（CreateRecordingRuleTask）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/131371>
    pub async fn create_recording_rule_task(
        &self,
        request: crate::CreateRecordingRuleTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRecordingRuleTaskResponse>> {
        let req = new_sdk_request("CreateRecordingRuleTask", request);
        self.execute(req).await
    }

    /// 通过 YAML 文件创建指标预聚合任务（CreateRecordingRuleYamlTask）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/131370>
    pub async fn create_recording_rule_yaml_task(
        &self,
        request: crate::CreateRecordingRuleYamlTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRecordingRuleYamlTaskResponse>> {
        let req = new_sdk_request("CreateRecordingRuleYamlTask", request);
        self.execute(req).await
    }

    /// 删除预聚合分析任务（DeleteRecordingRuleTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/131369>
    pub async fn delete_recording_rule_task(
        &self,
        request: crate::DeleteRecordingRuleTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRecordingRuleTask", request);
        self.execute_no_data(req).await
    }

    /// 删除 YAML 预聚合任务（DeleteRecordingRuleYamlTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/131368>
    pub async fn delete_recording_rule_yaml_task(
        &self,
        request: crate::DeleteRecordingRuleYamlTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRecordingRuleYamlTask", request);
        self.execute_no_data(req).await
    }

    /// 获取预聚合任务列表（DescribeRecordingRuleTask）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/131367>
    pub async fn describe_recording_rule_task(
        &self,
        request: crate::DescribeRecordingRuleTaskRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordingRuleTaskResponse>> {
        let req = new_sdk_request("DescribeRecordingRuleTask", request);
        self.execute(req).await
    }

    /// 获取 YAML 预聚合任务列表（DescribeRecordingRuleYamlTask）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/131366>
    pub async fn describe_recording_rule_yaml_task(
        &self,
        request: crate::DescribeRecordingRuleYamlTaskRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordingRuleYamlTaskResponse>> {
        let req = new_sdk_request("DescribeRecordingRuleYamlTask", request);
        self.execute(req).await
    }

    /// 修改定时预聚合任务（ModifyRecordingRuleTask）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/131365>
    pub async fn modify_recording_rule_task(
        &self,
        request: crate::ModifyRecordingRuleTaskRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyRecordingRuleTaskResponse>> {
        let req = new_sdk_request("ModifyRecordingRuleTask", request);
        self.execute(req).await
    }

    /// 通过 YAML 文件修改指标预聚合任务（ModifyRecordingRuleYamlTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/131364>
    pub async fn modify_recording_rule_yaml_task(
        &self,
        request: crate::ModifyRecordingRuleYamlTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyRecordingRuleYamlTask", request);
        self.execute_no_data(req).await
    }

    /// 创建主机指标采集配置（CreateHostMetricConfig）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126735>
    pub async fn create_host_metric_config(
        &self,
        request: crate::CreateHostMetricConfigRequest,
    ) -> SdkResult<SdkResponse<crate::CreateHostMetricConfigResponse>> {
        let req = new_sdk_request("CreateHostMetricConfig", request);
        self.execute(req).await
    }

    /// 删除主机指标采集配置（DeleteHostMetricConfig）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126733>
    pub async fn delete_host_metric_config(
        &self,
        request: crate::DeleteHostMetricConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteHostMetricConfig", request);
        self.execute_no_data(req).await
    }

    /// 修改主机指标采集配置（ModifyHostMetricConfig）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126726>
    pub async fn modify_host_metric_config(
        &self,
        request: crate::ModifyHostMetricConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyHostMetricConfig", request);
        self.execute_no_data(req).await
    }

    /// 获取主机指标采集配置列表（DescribeHostMetricConfigs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126729>
    pub async fn describe_host_metric_configs(
        &self,
        request: crate::DescribeHostMetricConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostMetricConfigsResponse>> {
        let req = new_sdk_request("DescribeHostMetricConfigs", request);
        self.execute(req).await
    }

    /// 创建指标采集配置（CreateMetricConfig）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126734>
    pub async fn create_metric_config(
        &self,
        request: crate::CreateMetricConfigRequest,
    ) -> SdkResult<SdkResponse<crate::CreateMetricConfigResponse>> {
        let req = new_sdk_request("CreateMetricConfig", request);
        self.execute(req).await
    }

    /// 删除指标采集配置（DeleteMetricConfig）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126732>
    pub async fn delete_metric_config(
        &self,
        request: crate::DeleteMetricConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteMetricConfig", request);
        self.execute_no_data(req).await
    }

    /// 修改指标采集配置（ModifyMetricConfig）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126725>
    pub async fn modify_metric_config(
        &self,
        request: crate::ModifyMetricConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMetricConfig", request);
        self.execute_no_data(req).await
    }

    /// 按机器组获取基础监控指标采集配置（DescribeClusterBaseMetricConfigs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126731>
    pub async fn describe_cluster_base_metric_configs(
        &self,
        request: crate::DescribeClusterBaseMetricConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterBaseMetricConfigsResponse>> {
        let req = new_sdk_request("DescribeClusterBaseMetricConfigs", request);
        self.execute(req).await
    }

    /// 按机器组获取指标采集配置（DescribeClusterMetricConfigs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126730>
    pub async fn describe_cluster_metric_configs(
        &self,
        request: crate::DescribeClusterMetricConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterMetricConfigsResponse>> {
        let req = new_sdk_request("DescribeClusterMetricConfigs", request);
        self.execute(req).await
    }

    /// 按指标主题获取基础监控指标采集配置（DescribeTopicBaseMetricConfigs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126728>
    pub async fn describe_topic_base_metric_configs(
        &self,
        request: crate::DescribeTopicBaseMetricConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTopicBaseMetricConfigsResponse>> {
        let req = new_sdk_request("DescribeTopicBaseMetricConfigs", request);
        self.execute(req).await
    }

    /// 按指标主题获取指标采集配置（DescribeTopicMetricConfigs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126727>
    pub async fn describe_topic_metric_configs(
        &self,
        request: crate::DescribeTopicMetricConfigsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTopicMetricConfigsResponse>> {
        let req = new_sdk_request("DescribeTopicMetricConfigs", request);
        self.execute(req).await
    }
}
