//! 分页高级封装。原始单页接口保持不变。

use tencent_cloud_common::{
    OffsetLimitPage, OffsetLimitPaginator, OffsetLimitRequest, TokenPage, TokenPaginator,
    TokenRequest,
};

use crate::*;

/// `offset` / `limit` 为可选字段的请求。
macro_rules! impl_offset_limit_request {
    ($req:ty) => {
        impl OffsetLimitRequest for $req {
            fn pagination_offset(&self) -> u64 {
                self.offset.unwrap_or(0)
            }
            fn set_pagination_offset(&mut self, offset: u64) {
                self.offset = Some(offset);
            }
            fn pagination_limit(&self) -> Option<u64> {
                self.limit
            }
            fn set_pagination_limit(&mut self, limit: u64) {
                self.limit = Some(limit);
            }
        }
    };
}

/// 官方把 `offset` / `limit` 定义为必填的请求。
macro_rules! impl_required_offset_limit_request {
    ($req:ty) => {
        impl OffsetLimitRequest for $req {
            fn pagination_offset(&self) -> u64 {
                self.offset
            }
            fn set_pagination_offset(&mut self, offset: u64) {
                self.offset = offset;
            }
            fn pagination_limit(&self) -> Option<u64> {
                Some(self.limit)
            }
            fn set_pagination_limit(&mut self, limit: u64) {
                self.limit = limit;
            }
        }
    };
}

macro_rules! impl_offset_limit_page {
    ($resp:ty, $total:ident, $items:ident) => {
        impl OffsetLimitPage for $resp {
            fn page_total_count(&self) -> Option<u64> {
                self.$total
            }
            fn page_item_count(&self) -> usize {
                self.$items.len()
            }
        }
    };
}

/// 生成 `*_pages` 方法。
macro_rules! offset_limit_pages {
    ($($pages:ident => $method:ident($req:ty) -> $resp:ty;)+) => {
        impl Client {
            $(
                #[doc = concat!("分页调用 [`Client::", stringify!($method), "`]，自动翻页直到取完。")]
                pub fn $pages(&self, request: $req) -> OffsetLimitPaginator<$req, $resp> {
                    let client = self.clone();
                    OffsetLimitPaginator::new(request, move |request| {
                        let client = client.clone();
                        async move { client.$method(request).await }
                    })
                }
            )+
        }
    };
}

// 日志主题、日志集、索引
impl_offset_limit_request!(DescribeTopicsRequest);
impl_offset_limit_page!(DescribeTopicsResponse, total_count, topics);
impl_offset_limit_request!(DescribeLogsetsRequest);
impl_offset_limit_page!(DescribeLogsetsResponse, total_count, logsets);
impl_offset_limit_request!(DescribeRebuildIndexTasksRequest);

// 官方响应没有总数字段，翻页改看本页条数。
impl OffsetLimitPage for DescribeRebuildIndexTasksResponse {
    fn page_total_count(&self) -> Option<u64> {
        None
    }
    fn page_item_count(&self) -> usize {
        self.rebuild_tasks.len()
    }
}

// 机器组、采集配置、日志下载
impl_offset_limit_request!(DescribeMachineGroupsRequest);
impl_offset_limit_page!(DescribeMachineGroupsResponse, total_count, machine_groups);
impl_offset_limit_request!(DescribeMachinesRequest);
impl_offset_limit_page!(DescribeMachinesResponse, total_count, machines);
impl_offset_limit_request!(DescribeConfigsRequest);
impl_offset_limit_page!(DescribeConfigsResponse, total_count, configs);
impl_offset_limit_request!(DescribeConfigExtrasRequest);
impl_offset_limit_page!(DescribeConfigExtrasResponse, total_count, configs);
impl_offset_limit_request!(DescribeExportsRequest);
impl_offset_limit_page!(DescribeExportsResponse, total_count, exports);

// 指标与指标采集
impl_required_offset_limit_request!(DescribeRecordingRuleTaskRequest);
impl_offset_limit_page!(
    DescribeRecordingRuleTaskResponse,
    total_count,
    recording_rule_task_infos
);
impl_required_offset_limit_request!(DescribeRecordingRuleYamlTaskRequest);
impl_offset_limit_page!(
    DescribeRecordingRuleYamlTaskResponse,
    total_count,
    recording_rule_yaml_task_infos
);
impl_offset_limit_request!(DescribeClusterMetricConfigsRequest);
impl_offset_limit_page!(DescribeClusterMetricConfigsResponse, total_count, datas);
impl_offset_limit_request!(DescribeClusterBaseMetricConfigsRequest);
impl_offset_limit_page!(DescribeClusterBaseMetricConfigsResponse, total_count, datas);
impl_offset_limit_request!(DescribeTopicMetricConfigsRequest);
impl_offset_limit_page!(DescribeTopicMetricConfigsResponse, total_count, datas);
impl_offset_limit_request!(DescribeTopicBaseMetricConfigsRequest);
impl_offset_limit_page!(DescribeTopicBaseMetricConfigsResponse, total_count, datas);
impl_offset_limit_request!(DescribeHostMetricConfigsRequest);
impl_offset_limit_page!(DescribeHostMetricConfigsResponse, total_count, infos);

// 告警
impl_offset_limit_request!(DescribeAlarmsRequest);
impl_offset_limit_page!(DescribeAlarmsResponse, total_count, alarms);
impl_offset_limit_request!(DescribeAlarmNoticesRequest);
impl_offset_limit_page!(DescribeAlarmNoticesResponse, total_count, alarm_notices);
impl_offset_limit_request!(DescribeAlarmShieldsRequest);
impl_offset_limit_page!(DescribeAlarmShieldsResponse, total_count, alarm_shields);
impl_required_offset_limit_request!(DescribeAlertRecordHistoryRequest);
impl_offset_limit_page!(DescribeAlertRecordHistoryResponse, total_count, records);
impl_offset_limit_request!(DescribeNoticeContentsRequest);
impl_offset_limit_page!(DescribeNoticeContentsResponse, total_count, notice_contents);
impl_offset_limit_request!(DescribeWebCallbacksRequest);
impl_offset_limit_page!(DescribeWebCallbacksResponse, total_count, web_callbacks);

// 控制台、仪表盘
impl_offset_limit_request!(DescribeConsolesRequest);
impl_offset_limit_page!(DescribeConsolesResponse, total_count, consoles);
impl_offset_limit_request!(DescribeDashboardsRequest);
impl_offset_limit_page!(DescribeDashboardsResponse, total_count, dashboard_infos);
impl_offset_limit_request!(DescribeDashboardSubscribesRequest);
impl_offset_limit_page!(
    DescribeDashboardSubscribesResponse,
    total_count,
    dashboard_subscribe_infos
);

// 数据加工、定时 SQL
impl_offset_limit_request!(DescribeDataTransformInfoRequest);
impl_offset_limit_page!(
    DescribeDataTransformInfoResponse,
    total_count,
    data_transform_task_infos
);
impl_offset_limit_request!(DescribeScheduledSqlInfoRequest);
impl_offset_limit_page!(
    DescribeScheduledSqlInfoResponse,
    total_count,
    scheduled_sql_task_infos
);

// 消费与投递
impl_offset_limit_request!(DescribeKafkaConsumerGroupListRequest);
impl_offset_limit_page!(DescribeKafkaConsumerGroupListResponse, total, groups);
impl_offset_limit_request!(DescribeConsumersRequest);
impl_offset_limit_page!(DescribeConsumersResponse, total_count, consumers);
impl_offset_limit_request!(DescribeShippersRequest);
impl_offset_limit_page!(DescribeShippersResponse, total_count, shippers);
impl_offset_limit_request!(DescribeDlcDeliversRequest);
impl_offset_limit_page!(DescribeDlcDeliversResponse, total, infos);
impl_offset_limit_request!(DescribeSplunkDeliversRequest);
impl_offset_limit_page!(DescribeSplunkDeliversResponse, total, infos);
impl_offset_limit_request!(DescribeRemoteWriteTasksRequest);
impl_offset_limit_page!(DescribeRemoteWriteTasksResponse, total_count, infos);
impl_offset_limit_request!(DescribeCLSDeliverTasksRequest);
impl_offset_limit_page!(DescribeCLSDeliverTasksResponse, total, infos);

// 数据导入、云产品接入
impl_offset_limit_request!(DescribeEsRechargesRequest);
impl_offset_limit_page!(DescribeEsRechargesResponse, total_count, infos);
impl_offset_limit_request!(DescribeS3RechargesRequest);
impl_offset_limit_page!(DescribeS3RechargesResponse, total, infos);
impl_offset_limit_request!(DescribeCloudProductLogTasksRequest);
impl_offset_limit_page!(DescribeCloudProductLogTasksResponse, total_count, tasks);

// 资源图谱
impl_offset_limit_request!(DescribeResourceGraphsRequest);
impl_offset_limit_page!(
    DescribeResourceGraphsResponse,
    total_count,
    resource_graph_infos
);
impl_offset_limit_request!(DescribeResourceGraphProductIngestTaskListRequest);
impl_offset_limit_page!(
    DescribeResourceGraphProductIngestTaskListResponse,
    total_count,
    product_ingest_task_items
);

// 查询视图、网络应用、Agent 可观测
impl_offset_limit_request!(DescribeSearchViewsRequest);
impl_offset_limit_page!(DescribeSearchViewsResponse, total, infos);
impl_offset_limit_request!(DescribeNetworkApplicationsRequest);
impl_offset_limit_page!(DescribeNetworkApplicationsResponse, total, infos);
impl_offset_limit_request!(DescribeAgentApplicationsRequest);
impl_offset_limit_page!(DescribeAgentApplicationsResponse, total, infos);
impl_offset_limit_request!(DescribeApiKeysRequest);
impl_offset_limit_page!(DescribeApiKeysResponse, total_count, api_keys);

offset_limit_pages! {
    describe_topics_pages => describe_topics(DescribeTopicsRequest) -> DescribeTopicsResponse;
    describe_logsets_pages => describe_logsets(DescribeLogsetsRequest) -> DescribeLogsetsResponse;
    describe_rebuild_index_tasks_pages => describe_rebuild_index_tasks(DescribeRebuildIndexTasksRequest) -> DescribeRebuildIndexTasksResponse;

    describe_machine_groups_pages => describe_machine_groups(DescribeMachineGroupsRequest) -> DescribeMachineGroupsResponse;
    describe_machines_pages => describe_machines(DescribeMachinesRequest) -> DescribeMachinesResponse;
    describe_configs_pages => describe_configs(DescribeConfigsRequest) -> DescribeConfigsResponse;
    describe_config_extras_pages => describe_config_extras(DescribeConfigExtrasRequest) -> DescribeConfigExtrasResponse;
    describe_exports_pages => describe_exports(DescribeExportsRequest) -> DescribeExportsResponse;

    describe_recording_rule_task_pages => describe_recording_rule_task(DescribeRecordingRuleTaskRequest) -> DescribeRecordingRuleTaskResponse;
    describe_recording_rule_yaml_task_pages => describe_recording_rule_yaml_task(DescribeRecordingRuleYamlTaskRequest) -> DescribeRecordingRuleYamlTaskResponse;
    describe_cluster_metric_configs_pages => describe_cluster_metric_configs(DescribeClusterMetricConfigsRequest) -> DescribeClusterMetricConfigsResponse;
    describe_cluster_base_metric_configs_pages => describe_cluster_base_metric_configs(DescribeClusterBaseMetricConfigsRequest) -> DescribeClusterBaseMetricConfigsResponse;
    describe_topic_metric_configs_pages => describe_topic_metric_configs(DescribeTopicMetricConfigsRequest) -> DescribeTopicMetricConfigsResponse;
    describe_topic_base_metric_configs_pages => describe_topic_base_metric_configs(DescribeTopicBaseMetricConfigsRequest) -> DescribeTopicBaseMetricConfigsResponse;
    describe_host_metric_configs_pages => describe_host_metric_configs(DescribeHostMetricConfigsRequest) -> DescribeHostMetricConfigsResponse;

    describe_alarms_pages => describe_alarms(DescribeAlarmsRequest) -> DescribeAlarmsResponse;
    describe_alarm_notices_pages => describe_alarm_notices(DescribeAlarmNoticesRequest) -> DescribeAlarmNoticesResponse;
    describe_alarm_shields_pages => describe_alarm_shields(DescribeAlarmShieldsRequest) -> DescribeAlarmShieldsResponse;
    describe_alert_record_history_pages => describe_alert_record_history(DescribeAlertRecordHistoryRequest) -> DescribeAlertRecordHistoryResponse;
    describe_notice_contents_pages => describe_notice_contents(DescribeNoticeContentsRequest) -> DescribeNoticeContentsResponse;
    describe_web_callbacks_pages => describe_web_callbacks(DescribeWebCallbacksRequest) -> DescribeWebCallbacksResponse;

    describe_consoles_pages => describe_consoles(DescribeConsolesRequest) -> DescribeConsolesResponse;
    describe_dashboards_pages => describe_dashboards(DescribeDashboardsRequest) -> DescribeDashboardsResponse;
    describe_dashboard_subscribes_pages => describe_dashboard_subscribes(DescribeDashboardSubscribesRequest) -> DescribeDashboardSubscribesResponse;

    describe_data_transform_info_pages => describe_data_transform_info(DescribeDataTransformInfoRequest) -> DescribeDataTransformInfoResponse;
    describe_scheduled_sql_info_pages => describe_scheduled_sql_info(DescribeScheduledSqlInfoRequest) -> DescribeScheduledSqlInfoResponse;

    describe_kafka_consumer_group_list_pages => describe_kafka_consumer_group_list(DescribeKafkaConsumerGroupListRequest) -> DescribeKafkaConsumerGroupListResponse;
    describe_consumers_pages => describe_consumers(DescribeConsumersRequest) -> DescribeConsumersResponse;
    describe_shippers_pages => describe_shippers(DescribeShippersRequest) -> DescribeShippersResponse;
    describe_dlc_delivers_pages => describe_dlc_delivers(DescribeDlcDeliversRequest) -> DescribeDlcDeliversResponse;
    describe_splunk_delivers_pages => describe_splunk_delivers(DescribeSplunkDeliversRequest) -> DescribeSplunkDeliversResponse;
    describe_remote_write_tasks_pages => describe_remote_write_tasks(DescribeRemoteWriteTasksRequest) -> DescribeRemoteWriteTasksResponse;
    describe_cls_deliver_tasks_pages => describe_cls_deliver_tasks(DescribeCLSDeliverTasksRequest) -> DescribeCLSDeliverTasksResponse;

    describe_es_recharges_pages => describe_es_recharges(DescribeEsRechargesRequest) -> DescribeEsRechargesResponse;
    describe_s3_recharges_pages => describe_s3_recharges(DescribeS3RechargesRequest) -> DescribeS3RechargesResponse;
    describe_cloud_product_log_tasks_pages => describe_cloud_product_log_tasks(DescribeCloudProductLogTasksRequest) -> DescribeCloudProductLogTasksResponse;

    describe_resource_graphs_pages => describe_resource_graphs(DescribeResourceGraphsRequest) -> DescribeResourceGraphsResponse;
    describe_resource_graph_product_ingest_task_list_pages => describe_resource_graph_product_ingest_task_list(DescribeResourceGraphProductIngestTaskListRequest) -> DescribeResourceGraphProductIngestTaskListResponse;

    describe_search_views_pages => describe_search_views(DescribeSearchViewsRequest) -> DescribeSearchViewsResponse;
    describe_network_applications_pages => describe_network_applications(DescribeNetworkApplicationsRequest) -> DescribeNetworkApplicationsResponse;
    describe_agent_applications_pages => describe_agent_applications(DescribeAgentApplicationsRequest) -> DescribeAgentApplicationsResponse;
    describe_api_keys_pages => describe_api_keys(DescribeApiKeysRequest) -> DescribeApiKeysResponse;
}

// 实体列表使用游标翻页。
impl TokenRequest for DescribeResourceGraphEntitiesRequest {
    fn pagination_token(&self) -> Option<&str> {
        self.next_cursor.as_deref()
    }
    fn set_pagination_token(&mut self, token: Option<String>) {
        self.next_cursor = token;
    }
}

impl TokenPage for DescribeResourceGraphEntitiesResponse {
    fn page_next_token(&self) -> Option<&str> {
        // `has_more` 明确为 0 时，即使带有游标也视为结束。
        if self.has_more == Some(0) {
            return None;
        }
        self.next_cursor.as_deref()
    }
}

impl Client {
    /// 分页调用 [`Client::describe_resource_graph_entities`]，按游标自动翻页直到取完。
    pub fn describe_resource_graph_entities_pages(
        &self,
        request: DescribeResourceGraphEntitiesRequest,
    ) -> TokenPaginator<DescribeResourceGraphEntitiesRequest, DescribeResourceGraphEntitiesResponse>
    {
        let client = self.clone();
        TokenPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_resource_graph_entities(request).await }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_offset_and_limit_are_updated_in_place() {
        let mut request = DescribeRecordingRuleTaskRequest::builder()
            .topic_id("topic-1")
            .offset(0)
            .limit(50)
            .build();
        assert_eq!(request.pagination_offset(), 0);
        assert_eq!(request.pagination_limit(), Some(50));

        request.set_pagination_offset(50);
        request.set_pagination_limit(100);
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["Offset"], 50);
        assert_eq!(json["Limit"], 100);
    }

    #[test]
    fn pages_read_official_total_and_item_fields() {
        let page: DescribeTopicsResponse =
            serde_json::from_str(r#"{"TotalCount": 7, "Topics": [{"TopicId": "t-1"}]}"#).unwrap();
        assert_eq!(page.page_total_count(), Some(7));
        assert_eq!(page.page_item_count(), 1);

        let page: DescribeDlcDeliversResponse =
            serde_json::from_str(r#"{"Total": 3, "Infos": [{"TaskId": "d-1"}]}"#).unwrap();
        assert_eq!(page.page_total_count(), Some(3));
        assert_eq!(page.page_item_count(), 1);

        let page: DescribeRebuildIndexTasksResponse =
            serde_json::from_str(r#"{"RebuildTasks": [{"TaskId": "r-1"}]}"#).unwrap();
        assert_eq!(page.page_total_count(), None);
        assert_eq!(page.page_item_count(), 1);
    }

    #[test]
    fn entity_cursor_stops_when_has_more_is_zero() {
        let page: DescribeResourceGraphEntitiesResponse =
            serde_json::from_str(r#"{"HasMore": 1, "NextCursor": "c-2"}"#).unwrap();
        assert_eq!(page.page_next_token(), Some("c-2"));

        let page: DescribeResourceGraphEntitiesResponse =
            serde_json::from_str(r#"{"HasMore": 0, "NextCursor": "c-2"}"#).unwrap();
        assert_eq!(page.page_next_token(), None);
    }
}
