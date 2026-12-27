//! 分页高级封装。原始单页接口保持不变。

use crate::*;

impl tencent_cloud_common::OffsetLimitRequest
    for DescribeClusterMaintenanceWindowAndExclusionsRequest
{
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

impl tencent_cloud_common::OffsetLimitPage
    for DescribeClusterMaintenanceWindowAndExclusionsResponse
{
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.maintenance_window_and_exclusions.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeClusterRollOutSequenceTagsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeClusterRollOutSequenceTagsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.cluster_tags.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest
    for DescribeGlobalMaintenanceWindowAndExclusionsRequest
{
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

impl tencent_cloud_common::OffsetLimitPage
    for DescribeGlobalMaintenanceWindowAndExclusionsResponse
{
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.maintenance_window_and_exclusions.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeRollOutSequencesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeRollOutSequencesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.sequences.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeUpgradeTaskDetailRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeUpgradeTaskDetailResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.upgrade_plans.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeUpgradeTasksRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeUpgradeTasksResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.upgrade_tasks.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeTKEEdgeClustersRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeTKEEdgeClustersResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.clusters.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeEKSContainerInstancesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeEKSContainerInstancesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.eks_cis.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeImageCachesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeImageCachesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.image_caches.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeEKSClustersRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeEKSClustersResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.clusters.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeClusterAsGroupsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeClusterAsGroupsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.cluster_as_group_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for CheckInstancesUpgradeAbleRequest {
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

impl tencent_cloud_common::OffsetLimitPage for CheckInstancesUpgradeAbleResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total.and_then(|v| u64::try_from(v).ok())
    }
    fn page_item_count(&self) -> usize {
        self.upgrade_able_instances.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeClusterInstancesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeClusterInstancesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.instance_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeExistedInstancesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeExistedInstancesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.existed_instance_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePodsBySpecRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePodsBySpecResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.pod_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeRIUtilizationDetailRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeRIUtilizationDetailResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.ri_utilization_detail_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeReservedInstancesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeReservedInstancesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.reserved_instance_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrometheusAgentsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrometheusAgentsResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.agents.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrometheusAlertHistoryRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrometheusAlertHistoryResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.items.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrometheusAlertPolicyRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrometheusAlertPolicyResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.alert_rules.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrometheusAlertRuleRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrometheusAlertRuleResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.alert_rules.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrometheusClusterAgentsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrometheusClusterAgentsResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.agents.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrometheusInstancesOverviewRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrometheusInstancesOverviewResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.instances.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrometheusOverviewsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrometheusOverviewsResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.instances.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrometheusRecordRulesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrometheusRecordRulesResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.records.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrometheusTempRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrometheusTempResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.templates.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrometheusTemplatesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrometheusTemplatesResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.templates.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeClusterLevelChangeRecordsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeClusterLevelChangeRecordsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.items.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeClustersRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeClustersResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.clusters.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for GetUpgradeInstanceProgressRequest {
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

impl tencent_cloud_common::OffsetLimitPage for GetUpgradeInstanceProgressResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total.and_then(|v| u64::try_from(v).ok())
    }
    fn page_item_count(&self) -> usize {
        self.instances.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeClusterPendingReleasesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeClusterPendingReleasesResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total.and_then(|v| u64::try_from(v).ok())
    }
    fn page_item_count(&self) -> usize {
        self.release_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeClusterReleasesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeClusterReleasesResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total.and_then(|v| u64::try_from(v).ok())
    }
    fn page_item_count(&self) -> usize {
        self.release_set.len()
    }
}

impl Client {
    /// 分页调用 [`Client::describe_cluster_maintenance_window_and_exclusions`]，自动翻页直到取完。
    pub fn describe_cluster_maintenance_window_and_exclusions_pages(
        &self,
        request: DescribeClusterMaintenanceWindowAndExclusionsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeClusterMaintenanceWindowAndExclusionsRequest,
        DescribeClusterMaintenanceWindowAndExclusionsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_cluster_maintenance_window_and_exclusions(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_cluster_roll_out_sequence_tags`]，自动翻页直到取完。
    pub fn describe_cluster_roll_out_sequence_tags_pages(
        &self,
        request: DescribeClusterRollOutSequenceTagsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeClusterRollOutSequenceTagsRequest,
        DescribeClusterRollOutSequenceTagsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_cluster_roll_out_sequence_tags(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_global_maintenance_window_and_exclusions`]，自动翻页直到取完。
    pub fn describe_global_maintenance_window_and_exclusions_pages(
        &self,
        request: DescribeGlobalMaintenanceWindowAndExclusionsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeGlobalMaintenanceWindowAndExclusionsRequest,
        DescribeGlobalMaintenanceWindowAndExclusionsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_global_maintenance_window_and_exclusions(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_roll_out_sequences`]，自动翻页直到取完。
    pub fn describe_roll_out_sequences_pages(
        &self,
        request: DescribeRollOutSequencesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeRollOutSequencesRequest,
        DescribeRollOutSequencesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_roll_out_sequences(request).await }
        })
    }

    /// 分页调用 [`Client::describe_upgrade_task_detail`]，自动翻页直到取完。
    pub fn describe_upgrade_task_detail_pages(
        &self,
        request: DescribeUpgradeTaskDetailRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeUpgradeTaskDetailRequest,
        DescribeUpgradeTaskDetailResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_upgrade_task_detail(request).await }
        })
    }

    /// 分页调用 [`Client::describe_upgrade_tasks`]，自动翻页直到取完。
    pub fn describe_upgrade_tasks_pages(
        &self,
        request: DescribeUpgradeTasksRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeUpgradeTasksRequest,
        DescribeUpgradeTasksResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_upgrade_tasks(request).await }
        })
    }

    /// 分页调用 [`Client::describe_tke_edge_clusters`]，自动翻页直到取完。
    pub fn describe_tke_edge_clusters_pages(
        &self,
        request: DescribeTKEEdgeClustersRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeTKEEdgeClustersRequest,
        DescribeTKEEdgeClustersResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_tke_edge_clusters(request).await }
        })
    }

    /// 分页调用 [`Client::describe_eks_container_instances`]，自动翻页直到取完。
    pub fn describe_eks_container_instances_pages(
        &self,
        request: DescribeEKSContainerInstancesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeEKSContainerInstancesRequest,
        DescribeEKSContainerInstancesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_eks_container_instances(request).await }
        })
    }

    /// 分页调用 [`Client::describe_image_caches`]，自动翻页直到取完。
    pub fn describe_image_caches_pages(
        &self,
        request: DescribeImageCachesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeImageCachesRequest,
        DescribeImageCachesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_image_caches(request).await }
        })
    }

    /// 分页调用 [`Client::describe_eks_clusters`]，自动翻页直到取完。
    pub fn describe_eks_clusters_pages(
        &self,
        request: DescribeEKSClustersRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeEKSClustersRequest,
        DescribeEKSClustersResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_eks_clusters(request).await }
        })
    }

    /// 分页调用 [`Client::describe_cluster_as_groups`]，自动翻页直到取完。
    pub fn describe_cluster_as_groups_pages(
        &self,
        request: DescribeClusterAsGroupsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeClusterAsGroupsRequest,
        DescribeClusterAsGroupsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_cluster_as_groups(request).await }
        })
    }

    /// 分页调用 [`Client::check_instances_upgrade_able`]，自动翻页直到取完。
    pub fn check_instances_upgrade_able_pages(
        &self,
        request: CheckInstancesUpgradeAbleRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        CheckInstancesUpgradeAbleRequest,
        CheckInstancesUpgradeAbleResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.check_instances_upgrade_able(request).await }
        })
    }

    /// 分页调用 [`Client::describe_cluster_instances`]，自动翻页直到取完。
    pub fn describe_cluster_instances_pages(
        &self,
        request: DescribeClusterInstancesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeClusterInstancesRequest,
        DescribeClusterInstancesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_cluster_instances(request).await }
        })
    }

    /// 分页调用 [`Client::describe_existed_instances`]，自动翻页直到取完。
    pub fn describe_existed_instances_pages(
        &self,
        request: DescribeExistedInstancesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeExistedInstancesRequest,
        DescribeExistedInstancesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_existed_instances(request).await }
        })
    }

    /// 分页调用 [`Client::describe_pods_by_spec`]，自动翻页直到取完。
    pub fn describe_pods_by_spec_pages(
        &self,
        request: DescribePodsBySpecRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePodsBySpecRequest,
        DescribePodsBySpecResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_pods_by_spec(request).await }
        })
    }

    /// 分页调用 [`Client::describe_ri_utilization_detail`]，自动翻页直到取完。
    pub fn describe_ri_utilization_detail_pages(
        &self,
        request: DescribeRIUtilizationDetailRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeRIUtilizationDetailRequest,
        DescribeRIUtilizationDetailResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_ri_utilization_detail(request).await }
        })
    }

    /// 分页调用 [`Client::describe_reserved_instances`]，自动翻页直到取完。
    pub fn describe_reserved_instances_pages(
        &self,
        request: DescribeReservedInstancesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeReservedInstancesRequest,
        DescribeReservedInstancesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_reserved_instances(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prometheus_agents`]，自动翻页直到取完。
    pub fn describe_prometheus_agents_pages(
        &self,
        request: DescribePrometheusAgentsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrometheusAgentsRequest,
        DescribePrometheusAgentsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prometheus_agents(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prometheus_alert_history`]，自动翻页直到取完。
    pub fn describe_prometheus_alert_history_pages(
        &self,
        request: DescribePrometheusAlertHistoryRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrometheusAlertHistoryRequest,
        DescribePrometheusAlertHistoryResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prometheus_alert_history(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prometheus_alert_policy`]，自动翻页直到取完。
    pub fn describe_prometheus_alert_policy_pages(
        &self,
        request: DescribePrometheusAlertPolicyRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrometheusAlertPolicyRequest,
        DescribePrometheusAlertPolicyResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prometheus_alert_policy(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prometheus_alert_rule`]，自动翻页直到取完。
    pub fn describe_prometheus_alert_rule_pages(
        &self,
        request: DescribePrometheusAlertRuleRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrometheusAlertRuleRequest,
        DescribePrometheusAlertRuleResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prometheus_alert_rule(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prometheus_cluster_agents`]，自动翻页直到取完。
    pub fn describe_prometheus_cluster_agents_pages(
        &self,
        request: DescribePrometheusClusterAgentsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrometheusClusterAgentsRequest,
        DescribePrometheusClusterAgentsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prometheus_cluster_agents(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prometheus_instances_overview`]，自动翻页直到取完。
    pub fn describe_prometheus_instances_overview_pages(
        &self,
        request: DescribePrometheusInstancesOverviewRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrometheusInstancesOverviewRequest,
        DescribePrometheusInstancesOverviewResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prometheus_instances_overview(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prometheus_overviews`]，自动翻页直到取完。
    pub fn describe_prometheus_overviews_pages(
        &self,
        request: DescribePrometheusOverviewsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrometheusOverviewsRequest,
        DescribePrometheusOverviewsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prometheus_overviews(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prometheus_record_rules`]，自动翻页直到取完。
    pub fn describe_prometheus_record_rules_pages(
        &self,
        request: DescribePrometheusRecordRulesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrometheusRecordRulesRequest,
        DescribePrometheusRecordRulesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prometheus_record_rules(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prometheus_temp`]，自动翻页直到取完。
    pub fn describe_prometheus_temp_pages(
        &self,
        request: DescribePrometheusTempRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrometheusTempRequest,
        DescribePrometheusTempResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prometheus_temp(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prometheus_templates`]，自动翻页直到取完。
    pub fn describe_prometheus_templates_pages(
        &self,
        request: DescribePrometheusTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrometheusTemplatesRequest,
        DescribePrometheusTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prometheus_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_cluster_level_change_records`]，自动翻页直到取完。
    pub fn describe_cluster_level_change_records_pages(
        &self,
        request: DescribeClusterLevelChangeRecordsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeClusterLevelChangeRecordsRequest,
        DescribeClusterLevelChangeRecordsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_cluster_level_change_records(request).await }
        })
    }

    /// 分页调用 [`Client::describe_clusters`]，自动翻页直到取完。
    pub fn describe_clusters_pages(
        &self,
        request: DescribeClustersRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeClustersRequest, DescribeClustersResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_clusters(request).await }
        })
    }

    /// 分页调用 [`Client::get_upgrade_instance_progress`]，自动翻页直到取完。
    pub fn get_upgrade_instance_progress_pages(
        &self,
        request: GetUpgradeInstanceProgressRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        GetUpgradeInstanceProgressRequest,
        GetUpgradeInstanceProgressResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.get_upgrade_instance_progress(request).await }
        })
    }

    /// 分页调用 [`Client::describe_cluster_pending_releases`]，自动翻页直到取完。
    pub fn describe_cluster_pending_releases_pages(
        &self,
        request: DescribeClusterPendingReleasesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeClusterPendingReleasesRequest,
        DescribeClusterPendingReleasesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_cluster_pending_releases(request).await }
        })
    }

    /// 分页调用 [`Client::describe_cluster_releases`]，自动翻页直到取完。
    pub fn describe_cluster_releases_pages(
        &self,
        request: DescribeClusterReleasesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeClusterReleasesRequest,
        DescribeClusterReleasesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_cluster_releases(request).await }
        })
    }
}
