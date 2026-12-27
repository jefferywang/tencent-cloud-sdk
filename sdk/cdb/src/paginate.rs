//! 分页高级封装。原始单页接口保持不变。

use tencent_cloud_common::{OffsetLimitPage, OffsetLimitPaginator, OffsetLimitRequest};

use crate::*;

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

// 实例
impl_offset_limit_request!(DescribeCpuExpandHistoryRequest);
impl_offset_limit_page!(DescribeCpuExpandHistoryResponse, total_count, items);
impl_offset_limit_request!(DescribeDeployGroupListRequest);
impl_offset_limit_page!(DescribeDeployGroupListResponse, total, items);
impl_offset_limit_request!(DescribeDBSwitchRecordsRequest);
impl_offset_limit_page!(DescribeDBSwitchRecordsResponse, total_count, items);
impl_offset_limit_request!(DescribeDBInstancesRequest);
impl_offset_limit_page!(DescribeDBInstancesResponse, total_count, items);
impl_offset_limit_request!(DescribeTagsOfInstanceIdsRequest);

// 官方响应没有总数字段，翻页改看本页条数。
impl OffsetLimitPage for DescribeTagsOfInstanceIdsResponse {
    fn page_total_count(&self) -> Option<u64> {
        None
    }
    fn page_item_count(&self) -> usize {
        self.rows.len()
    }
}

// 官方将该接口的 Offset / Limit 定义为字符串，这里与 u64 互转。
impl OffsetLimitRequest for DescribeInstanceAlarmEventsRequest {
    fn pagination_offset(&self) -> u64 {
        self.offset
            .as_deref()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0)
    }
    fn set_pagination_offset(&mut self, offset: u64) {
        self.offset = Some(offset.to_string());
    }
    fn pagination_limit(&self) -> Option<u64> {
        self.limit.as_deref().and_then(|v| v.trim().parse().ok())
    }
    fn set_pagination_limit(&mut self, limit: u64) {
        self.limit = Some(limit.to_string());
    }
}
impl_offset_limit_page!(DescribeInstanceAlarmEventsResponse, total_count, items);

// 数据导入
impl_offset_limit_request!(DescribeDBImportRecordsRequest);
impl_offset_limit_page!(DescribeDBImportRecordsResponse, total_count, items);
impl_offset_limit_request!(DescribeUploadedFilesRequest);
impl_offset_limit_page!(DescribeUploadedFilesResponse, total_count, items);

// 数据库代理
impl_offset_limit_request!(DescribeProxyCustomConfRequest);
impl_offset_limit_page!(DescribeProxyCustomConfResponse, count, custom_conf_info);

// 数据库审计
impl_offset_limit_request!(DescribeAuditRuleTemplatesRequest);
impl_offset_limit_page!(DescribeAuditRuleTemplatesResponse, total_count, items);
impl_offset_limit_request!(DescribeAuditLogsRequest);
impl_offset_limit_page!(DescribeAuditLogsResponse, total_count, items);
impl_offset_limit_request!(DescribeAuditLogFilesRequest);
impl_offset_limit_page!(DescribeAuditLogFilesResponse, total_count, items);
impl_offset_limit_request!(DescribeAuditRulesRequest);
impl_offset_limit_page!(DescribeAuditRulesResponse, total_count, items);
impl_offset_limit_request!(DescribeAuditPoliciesRequest);
impl_offset_limit_page!(DescribeAuditPoliciesResponse, total_count, items);
impl_offset_limit_request!(DescribeAuditInstanceListRequest);
impl_offset_limit_page!(DescribeAuditInstanceListResponse, total_count, items);
impl_offset_limit_request!(DescribeAuditRuleTemplateModifyHistoryRequest);
impl_offset_limit_page!(
    DescribeAuditRuleTemplateModifyHistoryResponse,
    total_count,
    items
);

// 任务、其他、账号
impl_offset_limit_request!(DescribeTasksRequest);
impl_offset_limit_page!(DescribeTasksResponse, total_count, items);
impl_offset_limit_request!(DescribeCageListRequest);
impl_offset_limit_page!(DescribeCageListResponse, total_count, items);
impl_offset_limit_request!(DescribeAccountsRequest);
impl_offset_limit_page!(DescribeAccountsResponse, total_count, items);

// 备份
impl_offset_limit_request!(DescribeBackupSummariesRequest);
impl_offset_limit_page!(DescribeBackupSummariesResponse, total_count, items);
impl_offset_limit_request!(DescribeSlowLogsRequest);
impl_offset_limit_page!(DescribeSlowLogsResponse, total_count, items);
impl_offset_limit_request!(DescribeBackupsRequest);
impl_offset_limit_page!(DescribeBackupsResponse, total_count, items);
impl_offset_limit_request!(DescribeBinlogsRequest);
impl_offset_limit_page!(DescribeBinlogsResponse, total_count, items);

// 回档
impl_offset_limit_request!(DescribeRollbackTaskDetailRequest);
impl_offset_limit_page!(DescribeRollbackTaskDetailResponse, total_count, items);
impl_offset_limit_request!(DescribeCloneListRequest);
impl_offset_limit_page!(DescribeCloneListResponse, total_count, items);

// 参数、数据库、日志
impl_offset_limit_request!(DescribeInstanceParamRecordsRequest);
impl_offset_limit_page!(DescribeInstanceParamRecordsResponse, total_count, items);
impl_offset_limit_request!(DescribeDatabasesRequest);
impl_offset_limit_page!(DescribeDatabasesResponse, total_count, items);
impl_offset_limit_request!(DescribeTablesRequest);
impl_offset_limit_page!(DescribeTablesResponse, total_count, items);
impl_offset_limit_request!(DescribeErrorLogDataRequest);
impl_offset_limit_page!(DescribeErrorLogDataResponse, total_count, items);
impl_offset_limit_request!(DescribeSlowLogDataRequest);
impl_offset_limit_page!(DescribeSlowLogDataResponse, total_count, items);

impl Client {
    /// 分页调用 [`Client::describe_cpu_expand_history`]，自动翻页直到取完。
    pub fn describe_cpu_expand_history_pages(
        &self,
        request: DescribeCpuExpandHistoryRequest,
    ) -> OffsetLimitPaginator<DescribeCpuExpandHistoryRequest, DescribeCpuExpandHistoryResponse>
    {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_cpu_expand_history(request).await }
        })
    }

    /// 分页调用 [`Client::describe_deploy_group_list`]，自动翻页直到取完。
    pub fn describe_deploy_group_list_pages(
        &self,
        request: DescribeDeployGroupListRequest,
    ) -> OffsetLimitPaginator<DescribeDeployGroupListRequest, DescribeDeployGroupListResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_deploy_group_list(request).await }
        })
    }

    /// 分页调用 [`Client::describe_db_switch_records`]，自动翻页直到取完。
    pub fn describe_db_switch_records_pages(
        &self,
        request: DescribeDBSwitchRecordsRequest,
    ) -> OffsetLimitPaginator<DescribeDBSwitchRecordsRequest, DescribeDBSwitchRecordsResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_db_switch_records(request).await }
        })
    }

    /// 分页调用 [`Client::describe_db_instances`]，自动翻页直到取完。
    pub fn describe_db_instances_pages(
        &self,
        request: DescribeDBInstancesRequest,
    ) -> OffsetLimitPaginator<DescribeDBInstancesRequest, DescribeDBInstancesResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_db_instances(request).await }
        })
    }

    /// 分页调用 [`Client::describe_tags_of_instance_ids`]，自动翻页直到取完。
    ///
    /// 官方响应不含总数，翻页依据本页条数判断是否结束。
    pub fn describe_tags_of_instance_ids_pages(
        &self,
        request: DescribeTagsOfInstanceIdsRequest,
    ) -> OffsetLimitPaginator<DescribeTagsOfInstanceIdsRequest, DescribeTagsOfInstanceIdsResponse>
    {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_tags_of_instance_ids(request).await }
        })
    }

    /// 分页调用 [`Client::describe_instance_alarm_events`]，自动翻页直到取完。
    ///
    /// 该接口的 `offset` / `limit` 为字符串。无法解析为非负整数的 `offset` 按 `0` 处理。
    pub fn describe_instance_alarm_events_pages(
        &self,
        request: DescribeInstanceAlarmEventsRequest,
    ) -> OffsetLimitPaginator<DescribeInstanceAlarmEventsRequest, DescribeInstanceAlarmEventsResponse>
    {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_instance_alarm_events(request).await }
        })
    }

    /// 分页调用 [`Client::describe_db_import_records`]，自动翻页直到取完。
    pub fn describe_db_import_records_pages(
        &self,
        request: DescribeDBImportRecordsRequest,
    ) -> OffsetLimitPaginator<DescribeDBImportRecordsRequest, DescribeDBImportRecordsResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_db_import_records(request).await }
        })
    }

    /// 分页调用 [`Client::describe_uploaded_files`]，自动翻页直到取完。
    pub fn describe_uploaded_files_pages(
        &self,
        request: DescribeUploadedFilesRequest,
    ) -> OffsetLimitPaginator<DescribeUploadedFilesRequest, DescribeUploadedFilesResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_uploaded_files(request).await }
        })
    }

    /// 分页调用 [`Client::describe_proxy_custom_conf`]，自动翻页直到取完。
    pub fn describe_proxy_custom_conf_pages(
        &self,
        request: DescribeProxyCustomConfRequest,
    ) -> OffsetLimitPaginator<DescribeProxyCustomConfRequest, DescribeProxyCustomConfResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_proxy_custom_conf(request).await }
        })
    }

    /// 分页调用 [`Client::describe_audit_rule_templates`]，自动翻页直到取完。
    pub fn describe_audit_rule_templates_pages(
        &self,
        request: DescribeAuditRuleTemplatesRequest,
    ) -> OffsetLimitPaginator<DescribeAuditRuleTemplatesRequest, DescribeAuditRuleTemplatesResponse>
    {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_audit_rule_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_audit_logs`]，自动翻页直到取完。
    ///
    /// 官方限制最多偏移查询 65535 条日志，更大范围请缩小时间区间或使用审计日志文件。
    pub fn describe_audit_logs_pages(
        &self,
        request: DescribeAuditLogsRequest,
    ) -> OffsetLimitPaginator<DescribeAuditLogsRequest, DescribeAuditLogsResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_audit_logs(request).await }
        })
    }

    /// 分页调用 [`Client::describe_audit_log_files`]，自动翻页直到取完。
    pub fn describe_audit_log_files_pages(
        &self,
        request: DescribeAuditLogFilesRequest,
    ) -> OffsetLimitPaginator<DescribeAuditLogFilesRequest, DescribeAuditLogFilesResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_audit_log_files(request).await }
        })
    }

    /// 分页调用 [`Client::describe_audit_rules`]，自动翻页直到取完。
    pub fn describe_audit_rules_pages(
        &self,
        request: DescribeAuditRulesRequest,
    ) -> OffsetLimitPaginator<DescribeAuditRulesRequest, DescribeAuditRulesResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_audit_rules(request).await }
        })
    }

    /// 分页调用 [`Client::describe_audit_policies`]，自动翻页直到取完。
    pub fn describe_audit_policies_pages(
        &self,
        request: DescribeAuditPoliciesRequest,
    ) -> OffsetLimitPaginator<DescribeAuditPoliciesRequest, DescribeAuditPoliciesResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_audit_policies(request).await }
        })
    }

    /// 分页调用 [`Client::describe_audit_instance_list`]，自动翻页直到取完。
    pub fn describe_audit_instance_list_pages(
        &self,
        request: DescribeAuditInstanceListRequest,
    ) -> OffsetLimitPaginator<DescribeAuditInstanceListRequest, DescribeAuditInstanceListResponse>
    {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_audit_instance_list(request).await }
        })
    }

    /// 分页调用 [`Client::describe_audit_rule_template_modify_history`]，自动翻页直到取完。
    pub fn describe_audit_rule_template_modify_history_pages(
        &self,
        request: DescribeAuditRuleTemplateModifyHistoryRequest,
    ) -> OffsetLimitPaginator<
        DescribeAuditRuleTemplateModifyHistoryRequest,
        DescribeAuditRuleTemplateModifyHistoryResponse,
    > {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_audit_rule_template_modify_history(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_tasks`]，自动翻页直到取完。
    pub fn describe_tasks_pages(
        &self,
        request: DescribeTasksRequest,
    ) -> OffsetLimitPaginator<DescribeTasksRequest, DescribeTasksResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_tasks(request).await }
        })
    }

    /// 分页调用 [`Client::describe_cage_list`]，自动翻页直到取完。
    pub fn describe_cage_list_pages(
        &self,
        request: DescribeCageListRequest,
    ) -> OffsetLimitPaginator<DescribeCageListRequest, DescribeCageListResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_cage_list(request).await }
        })
    }

    /// 分页调用 [`Client::describe_accounts`]，自动翻页直到取完。
    pub fn describe_accounts_pages(
        &self,
        request: DescribeAccountsRequest,
    ) -> OffsetLimitPaginator<DescribeAccountsRequest, DescribeAccountsResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_accounts(request).await }
        })
    }

    /// 分页调用 [`Client::describe_backup_summaries`]，自动翻页直到取完。
    pub fn describe_backup_summaries_pages(
        &self,
        request: DescribeBackupSummariesRequest,
    ) -> OffsetLimitPaginator<DescribeBackupSummariesRequest, DescribeBackupSummariesResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_backup_summaries(request).await }
        })
    }

    /// 分页调用 [`Client::describe_slow_logs`]，自动翻页直到取完。
    pub fn describe_slow_logs_pages(
        &self,
        request: DescribeSlowLogsRequest,
    ) -> OffsetLimitPaginator<DescribeSlowLogsRequest, DescribeSlowLogsResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_slow_logs(request).await }
        })
    }

    /// 分页调用 [`Client::describe_backups`]，自动翻页直到取完。
    pub fn describe_backups_pages(
        &self,
        request: DescribeBackupsRequest,
    ) -> OffsetLimitPaginator<DescribeBackupsRequest, DescribeBackupsResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_backups(request).await }
        })
    }

    /// 分页调用 [`Client::describe_binlogs`]，自动翻页直到取完。
    pub fn describe_binlogs_pages(
        &self,
        request: DescribeBinlogsRequest,
    ) -> OffsetLimitPaginator<DescribeBinlogsRequest, DescribeBinlogsResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_binlogs(request).await }
        })
    }

    /// 分页调用 [`Client::describe_rollback_task_detail`]，自动翻页直到取完。
    pub fn describe_rollback_task_detail_pages(
        &self,
        request: DescribeRollbackTaskDetailRequest,
    ) -> OffsetLimitPaginator<DescribeRollbackTaskDetailRequest, DescribeRollbackTaskDetailResponse>
    {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_rollback_task_detail(request).await }
        })
    }

    /// 分页调用 [`Client::describe_clone_list`]，自动翻页直到取完。
    pub fn describe_clone_list_pages(
        &self,
        request: DescribeCloneListRequest,
    ) -> OffsetLimitPaginator<DescribeCloneListRequest, DescribeCloneListResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_clone_list(request).await }
        })
    }

    /// 分页调用 [`Client::describe_instance_param_records`]，自动翻页直到取完。
    pub fn describe_instance_param_records_pages(
        &self,
        request: DescribeInstanceParamRecordsRequest,
    ) -> OffsetLimitPaginator<
        DescribeInstanceParamRecordsRequest,
        DescribeInstanceParamRecordsResponse,
    > {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_instance_param_records(request).await }
        })
    }

    /// 分页调用 [`Client::describe_databases`]，自动翻页直到取完。
    pub fn describe_databases_pages(
        &self,
        request: DescribeDatabasesRequest,
    ) -> OffsetLimitPaginator<DescribeDatabasesRequest, DescribeDatabasesResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_databases(request).await }
        })
    }

    /// 分页调用 [`Client::describe_tables`]，自动翻页直到取完。
    pub fn describe_tables_pages(
        &self,
        request: DescribeTablesRequest,
    ) -> OffsetLimitPaginator<DescribeTablesRequest, DescribeTablesResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_tables(request).await }
        })
    }

    /// 分页调用 [`Client::describe_error_log_data`]，自动翻页直到取完。
    pub fn describe_error_log_data_pages(
        &self,
        request: DescribeErrorLogDataRequest,
    ) -> OffsetLimitPaginator<DescribeErrorLogDataRequest, DescribeErrorLogDataResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_error_log_data(request).await }
        })
    }

    /// 分页调用 [`Client::describe_slow_log_data`]，自动翻页直到取完。
    ///
    /// 官方限制 `offset` 最大为 `9999`，更大范围请缩小时间区间。
    pub fn describe_slow_log_data_pages(
        &self,
        request: DescribeSlowLogDataRequest,
    ) -> OffsetLimitPaginator<DescribeSlowLogDataRequest, DescribeSlowLogDataResponse> {
        let client = self.clone();
        OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_slow_log_data(request).await }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alarm_events_converts_string_offset_and_limit() {
        let mut request = DescribeInstanceAlarmEventsRequest::builder()
            .instance_id("cdb-test")
            .start_time("2024-01-15 00:00:00")
            .end_time("2024-01-30 00:00:00")
            .limit("50")
            .build();
        assert_eq!(request.pagination_offset(), 0);
        assert_eq!(request.pagination_limit(), Some(50));

        request.set_pagination_offset(50);
        request.set_pagination_limit(100);
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["Offset"], "50");
        assert_eq!(json["Limit"], "100");

        request.offset = Some("invalid".into());
        assert_eq!(request.pagination_offset(), 0);
    }

    #[test]
    fn pages_read_official_total_and_item_fields() {
        let page: DescribeDeployGroupListResponse =
            serde_json::from_str(r#"{"Total": 7, "Items": [{"DeployGroupId": "ps-1"}]}"#).unwrap();
        assert_eq!(page.page_total_count(), Some(7));
        assert_eq!(page.page_item_count(), 1);

        let page: DescribeProxyCustomConfResponse =
            serde_json::from_str(r#"{"Count": 3, "CustomConfInfo": [{"Cpu": 2}]}"#).unwrap();
        assert_eq!(page.page_total_count(), Some(3));
        assert_eq!(page.page_item_count(), 1);

        let page: DescribeTagsOfInstanceIdsResponse = serde_json::from_str(
            r#"{"Offset": 0, "Limit": 10, "Rows": [{"InstanceId": "cdb-1"}]}"#,
        )
        .unwrap();
        assert_eq!(page.page_total_count(), None);
        assert_eq!(page.page_item_count(), 1);
    }
}
