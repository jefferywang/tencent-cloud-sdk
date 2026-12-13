//! 云原生监控相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreatePrometheusAlertPolicy 创建告警策略
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73918>
    pub async fn create_prometheus_alert_policy(
        &self,
        request: crate::CreatePrometheusAlertPolicyRequest,
    ) -> SdkResult<SdkResponse<crate::CreatePrometheusAlertPolicyResponse>> {
        let req = new_sdk_request("CreatePrometheusAlertPolicy", request);
        self.execute(req).await
    }

    /// CreatePrometheusAlertRule 创建告警规则
    /// 官方文档：<https://cloud.tencent.com/document/product/457/59328>
    pub async fn create_prometheus_alert_rule(
        &self,
        request: crate::CreatePrometheusAlertRuleRequest,
    ) -> SdkResult<SdkResponse<crate::CreatePrometheusAlertRuleResponse>> {
        let req = new_sdk_request("CreatePrometheusAlertRule", request);
        self.execute(req).await
    }

    /// CreatePrometheusClusterAgent 与云监控融合的2.0实例关联集群
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76247>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_prometheus_cluster_agent(
        &self,
        request: crate::CreatePrometheusClusterAgentRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreatePrometheusClusterAgent", request);
        self.execute_no_data(req).await
    }

    /// CreatePrometheusConfig 创建集群采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76241>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_prometheus_config(
        &self,
        request: crate::CreatePrometheusConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreatePrometheusConfig", request);
        self.execute_no_data(req).await
    }

    /// CreatePrometheusDashboard 创建grafana监控面板
    /// 官方文档：<https://cloud.tencent.com/document/product/457/49282>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_prometheus_dashboard(
        &self,
        request: crate::CreatePrometheusDashboardRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreatePrometheusDashboard", request);
        self.execute_no_data(req).await
    }

    /// CreatePrometheusGlobalNotification 创建全局告警通知渠道
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74076>
    pub async fn create_prometheus_global_notification(
        &self,
        request: crate::CreatePrometheusGlobalNotificationRequest,
    ) -> SdkResult<SdkResponse<crate::CreatePrometheusGlobalNotificationResponse>> {
        let req = new_sdk_request("CreatePrometheusGlobalNotification", request);
        self.execute(req).await
    }

    /// CreatePrometheusRecordRuleYaml 创建聚合规则yaml方式
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76240>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_prometheus_record_rule_yaml(
        &self,
        request: crate::CreatePrometheusRecordRuleYamlRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreatePrometheusRecordRuleYaml", request);
        self.execute_no_data(req).await
    }

    /// CreatePrometheusTemp 创建一个云原生Prometheus模板
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73917>
    pub async fn create_prometheus_temp(
        &self,
        request: crate::CreatePrometheusTempRequest,
    ) -> SdkResult<SdkResponse<crate::CreatePrometheusTempResponse>> {
        let req = new_sdk_request("CreatePrometheusTemp", request);
        self.execute(req).await
    }

    /// CreatePrometheusTemplate 创建一个云原生Prometheus模板实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51024>
    pub async fn create_prometheus_template(
        &self,
        request: crate::CreatePrometheusTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreatePrometheusTemplateResponse>> {
        let req = new_sdk_request("CreatePrometheusTemplate", request);
        self.execute(req).await
    }

    /// DeletePrometheusAlertPolicy 删除2.0实例告警策略
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73916>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_prometheus_alert_policy(
        &self,
        request: crate::DeletePrometheusAlertPolicyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeletePrometheusAlertPolicy", request);
        self.execute_no_data(req).await
    }

    /// DeletePrometheusAlertRule 删除告警规则
    /// 官方文档：<https://cloud.tencent.com/document/product/457/59327>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_prometheus_alert_rule(
        &self,
        request: crate::DeletePrometheusAlertRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeletePrometheusAlertRule", request);
        self.execute_no_data(req).await
    }

    /// DeletePrometheusClusterAgent 解除TMP实例的集群关联
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76246>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_prometheus_cluster_agent(
        &self,
        request: crate::DeletePrometheusClusterAgentRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeletePrometheusClusterAgent", request);
        self.execute_no_data(req).await
    }

    /// DeletePrometheusConfig 删除集群采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76239>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_prometheus_config(
        &self,
        request: crate::DeletePrometheusConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeletePrometheusConfig", request);
        self.execute_no_data(req).await
    }

    /// DeletePrometheusRecordRuleYaml 删除聚合规则
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76238>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_prometheus_record_rule_yaml(
        &self,
        request: crate::DeletePrometheusRecordRuleYamlRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeletePrometheusRecordRuleYaml", request);
        self.execute_no_data(req).await
    }

    /// DeletePrometheusTemp 删除一个云原生Prometheus配置模板
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73915>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_prometheus_temp(
        &self,
        request: crate::DeletePrometheusTempRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeletePrometheusTemp", request);
        self.execute_no_data(req).await
    }

    /// DeletePrometheusTempSync 解除模板同步，这将会删除目标中该模板所生产的配置，针对V2版本实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73914>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_prometheus_temp_sync(
        &self,
        request: crate::DeletePrometheusTempSyncRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeletePrometheusTempSync", request);
        self.execute_no_data(req).await
    }

    /// DeletePrometheusTemplate 删除一个云原生Prometheus配置模板
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51023>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_prometheus_template(
        &self,
        request: crate::DeletePrometheusTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeletePrometheusTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeletePrometheusTemplateSync 取消模板同步，这将会删除目标中该模板所生产的配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51022>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_prometheus_template_sync(
        &self,
        request: crate::DeletePrometheusTemplateSyncRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeletePrometheusTemplateSync", request);
        self.execute_no_data(req).await
    }

    /// DescribePrometheusAgentInstances 获取关联目标集群的实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/49281>
    pub async fn describe_prometheus_agent_instances(
        &self,
        request: crate::DescribePrometheusAgentInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusAgentInstancesResponse>> {
        let req = new_sdk_request("DescribePrometheusAgentInstances", request);
        self.execute(req).await
    }

    /// DescribePrometheusAgents 获取被关联集群列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51021>
    pub async fn describe_prometheus_agents(
        &self,
        request: crate::DescribePrometheusAgentsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusAgentsResponse>> {
        let req = new_sdk_request("DescribePrometheusAgents", request);
        self.execute(req).await
    }

    /// DescribePrometheusAlertHistory 获取告警历史
    /// 官方文档：<https://cloud.tencent.com/document/product/457/53194>
    pub async fn describe_prometheus_alert_history(
        &self,
        request: crate::DescribePrometheusAlertHistoryRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusAlertHistoryResponse>> {
        let req = new_sdk_request("DescribePrometheusAlertHistory", request);
        self.execute(req).await
    }

    /// DescribePrometheusAlertPolicy 获取2.0实例告警策略列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73913>
    pub async fn describe_prometheus_alert_policy(
        &self,
        request: crate::DescribePrometheusAlertPolicyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusAlertPolicyResponse>> {
        let req = new_sdk_request("DescribePrometheusAlertPolicy", request);
        self.execute(req).await
    }

    /// DescribePrometheusAlertRule 获取告警规则列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51020>
    pub async fn describe_prometheus_alert_rule(
        &self,
        request: crate::DescribePrometheusAlertRuleRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusAlertRuleResponse>> {
        let req = new_sdk_request("DescribePrometheusAlertRule", request);
        self.execute(req).await
    }

    /// DescribePrometheusClusterAgents 获取TMP实例关联集群列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73912>
    pub async fn describe_prometheus_cluster_agents(
        &self,
        request: crate::DescribePrometheusClusterAgentsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusClusterAgentsResponse>> {
        let req = new_sdk_request("DescribePrometheusClusterAgents", request);
        self.execute(req).await
    }

    /// DescribePrometheusConfig 获取集群采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76237>
    pub async fn describe_prometheus_config(
        &self,
        request: crate::DescribePrometheusConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusConfigResponse>> {
        let req = new_sdk_request("DescribePrometheusConfig", request);
        self.execute(req).await
    }

    /// DescribePrometheusGlobalConfig 获得实例级别抓取配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76245>
    pub async fn describe_prometheus_global_config(
        &self,
        request: crate::DescribePrometheusGlobalConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusGlobalConfigResponse>> {
        let req = new_sdk_request("DescribePrometheusGlobalConfig", request);
        self.execute(req).await
    }

    /// DescribePrometheusGlobalNotification 查询全局告警通知渠道
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74075>
    pub async fn describe_prometheus_global_notification(
        &self,
        request: crate::DescribePrometheusGlobalNotificationRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusGlobalNotificationResponse>> {
        let req = new_sdk_request("DescribePrometheusGlobalNotification", request);
        self.execute(req).await
    }

    /// DescribePrometheusInstance 获取实例详细信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/59326>
    pub async fn describe_prometheus_instance(
        &self,
        request: crate::DescribePrometheusInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusInstanceResponse>> {
        let req = new_sdk_request("DescribePrometheusInstance", request);
        self.execute(req).await
    }

    /// DescribePrometheusInstanceInitStatus 获取2.0实例初始化任务状态
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76244>
    pub async fn describe_prometheus_instance_init_status(
        &self,
        request: crate::DescribePrometheusInstanceInitStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusInstanceInitStatusResponse>> {
        let req = new_sdk_request("DescribePrometheusInstanceInitStatus", request);
        self.execute(req).await
    }

    /// DescribePrometheusInstancesOverview 获取与云监控融合实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73911>
    pub async fn describe_prometheus_instances_overview(
        &self,
        request: crate::DescribePrometheusInstancesOverviewRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusInstancesOverviewResponse>> {
        let req = new_sdk_request("DescribePrometheusInstancesOverview", request);
        self.execute(req).await
    }

    /// DescribePrometheusOverviews 获取实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51019>
    pub async fn describe_prometheus_overviews(
        &self,
        request: crate::DescribePrometheusOverviewsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusOverviewsResponse>> {
        let req = new_sdk_request("DescribePrometheusOverviews", request);
        self.execute(req).await
    }

    /// DescribePrometheusRecordRules 获取聚合规则列表，包含关联集群内crd资源创建的record rule
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73910>
    pub async fn describe_prometheus_record_rules(
        &self,
        request: crate::DescribePrometheusRecordRulesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusRecordRulesResponse>> {
        let req = new_sdk_request("DescribePrometheusRecordRules", request);
        self.execute(req).await
    }

    /// DescribePrometheusTargets 获取targets信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51018>
    pub async fn describe_prometheus_targets(
        &self,
        request: crate::DescribePrometheusTargetsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusTargetsResponse>> {
        let req = new_sdk_request("DescribePrometheusTargets", request);
        self.execute(req).await
    }

    /// DescribePrometheusTemp 拉取模板列表，默认模板将总是在最前面
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73909>
    pub async fn describe_prometheus_temp(
        &self,
        request: crate::DescribePrometheusTempRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusTempResponse>> {
        let req = new_sdk_request("DescribePrometheusTemp", request);
        self.execute(req).await
    }

    /// DescribePrometheusTempSync 获取模板关联实例信息，针对V2版本实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73908>
    pub async fn describe_prometheus_temp_sync(
        &self,
        request: crate::DescribePrometheusTempSyncRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusTempSyncResponse>> {
        let req = new_sdk_request("DescribePrometheusTempSync", request);
        self.execute(req).await
    }

    /// DescribePrometheusTemplateSync 获取模板同步信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51017>
    pub async fn describe_prometheus_template_sync(
        &self,
        request: crate::DescribePrometheusTemplateSyncRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusTemplateSyncResponse>> {
        let req = new_sdk_request("DescribePrometheusTemplateSync", request);
        self.execute(req).await
    }

    /// DescribePrometheusTemplates 拉取模板列表，默认模板将总是在最前面
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51016>
    pub async fn describe_prometheus_templates(
        &self,
        request: crate::DescribePrometheusTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrometheusTemplatesResponse>> {
        let req = new_sdk_request("DescribePrometheusTemplates", request);
        self.execute(req).await
    }

    /// ModifyPrometheusAgentExternalLabels 修改被关联集群的external labels
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76243>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_prometheus_agent_external_labels(
        &self,
        request: crate::ModifyPrometheusAgentExternalLabelsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPrometheusAgentExternalLabels", request);
        self.execute_no_data(req).await
    }

    /// ModifyPrometheusAlertPolicy 修改2.0实例告警策略
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73907>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_prometheus_alert_policy(
        &self,
        request: crate::ModifyPrometheusAlertPolicyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPrometheusAlertPolicy", request);
        self.execute_no_data(req).await
    }

    /// ModifyPrometheusAlertRule 修改告警规则
    /// 官方文档：<https://cloud.tencent.com/document/product/457/59325>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_prometheus_alert_rule(
        &self,
        request: crate::ModifyPrometheusAlertRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPrometheusAlertRule", request);
        self.execute_no_data(req).await
    }

    /// ModifyPrometheusConfig 修改集群采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76236>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_prometheus_config(
        &self,
        request: crate::ModifyPrometheusConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPrometheusConfig", request);
        self.execute_no_data(req).await
    }

    /// ModifyPrometheusGlobalNotification 修改全局告警通知渠道
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74074>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_prometheus_global_notification(
        &self,
        request: crate::ModifyPrometheusGlobalNotificationRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPrometheusGlobalNotification", request);
        self.execute_no_data(req).await
    }

    /// ModifyPrometheusRecordRuleYaml 修改聚合规则yaml方式
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76235>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_prometheus_record_rule_yaml(
        &self,
        request: crate::ModifyPrometheusRecordRuleYamlRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPrometheusRecordRuleYaml", request);
        self.execute_no_data(req).await
    }

    /// ModifyPrometheusTemp 修改模板内容
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74013>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_prometheus_temp(
        &self,
        request: crate::ModifyPrometheusTempRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPrometheusTemp", request);
        self.execute_no_data(req).await
    }

    /// ModifyPrometheusTemplate 修改模板内容
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51015>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_prometheus_template(
        &self,
        request: crate::ModifyPrometheusTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPrometheusTemplate", request);
        self.execute_no_data(req).await
    }

    /// RunPrometheusInstance 初始化TMP实例，开启集成中心时调用
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76242>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn run_prometheus_instance(
        &self,
        request: crate::RunPrometheusInstanceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RunPrometheusInstance", request);
        self.execute_no_data(req).await
    }

    /// SyncPrometheusTemp 同步模板到实例或者集群，针对V2版本实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/73906>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn sync_prometheus_temp(
        &self,
        request: crate::SyncPrometheusTempRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("SyncPrometheusTemp", request);
        self.execute_no_data(req).await
    }

    /// SyncPrometheusTemplate 同步模板到实例或者集群
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51014>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn sync_prometheus_template(
        &self,
        request: crate::SyncPrometheusTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("SyncPrometheusTemplate", request);
        self.execute_no_data(req).await
    }
}
