//! 分页高级封装。原始单页接口保持不变。

use crate::*;

impl tencent_cloud_common::OffsetLimitRequest for DescribeAllScenesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeAllScenesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.scene_info_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeScenesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeScenesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.scene_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDockerActivitiesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDockerActivitiesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.docker_activity_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDockerContainersRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDockerContainersResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.docker_container_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeFirewallRulesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeFirewallRulesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.firewall_rule_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeFirewallTemplateRulesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeFirewallTemplateRulesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.template_rule_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeFirewallTemplatesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeFirewallTemplatesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.template_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeInstancesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeInstancesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.instance_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeInstancesReturnableRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeInstancesReturnableResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.instance_returnable_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeInstancesTrafficPackagesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeInstancesTrafficPackagesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.instance_traffic_package_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeModifyInstanceBundlesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeModifyInstanceBundlesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.modify_bundle_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeResetInstanceBlueprintsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeResetInstanceBlueprintsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.reset_instance_blueprint_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeBlueprintBundlesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeBlueprintBundlesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.blueprint_bundle_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeBundlesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeBundlesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.bundle_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDiskBackupsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDiskBackupsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.disk_backup_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDisksRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDisksResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.disk_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDisksReturnableRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDisksReturnableResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.disk_returnable_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeBlueprintsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeBlueprintsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.blueprint_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeBlueprintsShareAcrossAccountInfosRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeBlueprintsShareAcrossAccountInfosResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.blueprint_share_across_account_info_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeImagesToShareRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeImagesToShareResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.image_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeSnapshotsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeSnapshotsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.snapshot_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeKeyPairsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeKeyPairsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.key_pair_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeMcpServerTemplatesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeMcpServerTemplatesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.mcp_server_template_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeMcpServersRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeMcpServersResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.mcp_server_set.len()
    }
}

impl Client {
    /// 分页调用 [`Client::describe_all_scenes`]，自动翻页直到取完。
    pub fn describe_all_scenes_pages(
        &self,
        request: DescribeAllScenesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAllScenesRequest,
        DescribeAllScenesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_all_scenes(request).await }
        })
    }

    /// 分页调用 [`Client::describe_scenes`]，自动翻页直到取完。
    pub fn describe_scenes_pages(
        &self,
        request: DescribeScenesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeScenesRequest, DescribeScenesResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_scenes(request).await }
        })
    }

    /// 分页调用 [`Client::describe_docker_activities`]，自动翻页直到取完。
    pub fn describe_docker_activities_pages(
        &self,
        request: DescribeDockerActivitiesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeDockerActivitiesRequest,
        DescribeDockerActivitiesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_docker_activities(request).await }
        })
    }

    /// 分页调用 [`Client::describe_docker_containers`]，自动翻页直到取完。
    pub fn describe_docker_containers_pages(
        &self,
        request: DescribeDockerContainersRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeDockerContainersRequest,
        DescribeDockerContainersResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_docker_containers(request).await }
        })
    }

    /// 分页调用 [`Client::describe_firewall_rules`]，自动翻页直到取完。
    pub fn describe_firewall_rules_pages(
        &self,
        request: DescribeFirewallRulesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeFirewallRulesRequest,
        DescribeFirewallRulesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_firewall_rules(request).await }
        })
    }

    /// 分页调用 [`Client::describe_firewall_template_rules`]，自动翻页直到取完。
    pub fn describe_firewall_template_rules_pages(
        &self,
        request: DescribeFirewallTemplateRulesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeFirewallTemplateRulesRequest,
        DescribeFirewallTemplateRulesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_firewall_template_rules(request).await }
        })
    }

    /// 分页调用 [`Client::describe_firewall_templates`]，自动翻页直到取完。
    pub fn describe_firewall_templates_pages(
        &self,
        request: DescribeFirewallTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeFirewallTemplatesRequest,
        DescribeFirewallTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_firewall_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_instances`]，自动翻页直到取完。
    pub fn describe_instances_pages(
        &self,
        request: DescribeInstancesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeInstancesRequest,
        DescribeInstancesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_instances(request).await }
        })
    }

    /// 分页调用 [`Client::describe_instances_returnable`]，自动翻页直到取完。
    pub fn describe_instances_returnable_pages(
        &self,
        request: DescribeInstancesReturnableRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeInstancesReturnableRequest,
        DescribeInstancesReturnableResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_instances_returnable(request).await }
        })
    }

    /// 分页调用 [`Client::describe_instances_traffic_packages`]，自动翻页直到取完。
    pub fn describe_instances_traffic_packages_pages(
        &self,
        request: DescribeInstancesTrafficPackagesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeInstancesTrafficPackagesRequest,
        DescribeInstancesTrafficPackagesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_instances_traffic_packages(request).await }
        })
    }

    /// 分页调用 [`Client::describe_modify_instance_bundles`]，自动翻页直到取完。
    pub fn describe_modify_instance_bundles_pages(
        &self,
        request: DescribeModifyInstanceBundlesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeModifyInstanceBundlesRequest,
        DescribeModifyInstanceBundlesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_modify_instance_bundles(request).await }
        })
    }

    /// 分页调用 [`Client::describe_reset_instance_blueprints`]，自动翻页直到取完。
    pub fn describe_reset_instance_blueprints_pages(
        &self,
        request: DescribeResetInstanceBlueprintsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeResetInstanceBlueprintsRequest,
        DescribeResetInstanceBlueprintsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_reset_instance_blueprints(request).await }
        })
    }

    /// 分页调用 [`Client::describe_blueprint_bundles`]，自动翻页直到取完。
    pub fn describe_blueprint_bundles_pages(
        &self,
        request: DescribeBlueprintBundlesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeBlueprintBundlesRequest,
        DescribeBlueprintBundlesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_blueprint_bundles(request).await }
        })
    }

    /// 分页调用 [`Client::describe_bundles`]，自动翻页直到取完。
    pub fn describe_bundles_pages(
        &self,
        request: DescribeBundlesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeBundlesRequest, DescribeBundlesResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_bundles(request).await }
        })
    }

    /// 分页调用 [`Client::describe_disk_backups`]，自动翻页直到取完。
    pub fn describe_disk_backups_pages(
        &self,
        request: DescribeDiskBackupsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeDiskBackupsRequest,
        DescribeDiskBackupsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_disk_backups(request).await }
        })
    }

    /// 分页调用 [`Client::describe_disks`]，自动翻页直到取完。
    pub fn describe_disks_pages(
        &self,
        request: DescribeDisksRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeDisksRequest, DescribeDisksResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_disks(request).await }
        })
    }

    /// 分页调用 [`Client::describe_disks_returnable`]，自动翻页直到取完。
    pub fn describe_disks_returnable_pages(
        &self,
        request: DescribeDisksReturnableRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeDisksReturnableRequest,
        DescribeDisksReturnableResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_disks_returnable(request).await }
        })
    }

    /// 分页调用 [`Client::describe_blueprints`]，自动翻页直到取完。
    pub fn describe_blueprints_pages(
        &self,
        request: DescribeBlueprintsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeBlueprintsRequest,
        DescribeBlueprintsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_blueprints(request).await }
        })
    }

    /// 分页调用 [`Client::describe_blueprints_share_across_account_infos`]，自动翻页直到取完。
    pub fn describe_blueprints_share_across_account_infos_pages(
        &self,
        request: DescribeBlueprintsShareAcrossAccountInfosRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeBlueprintsShareAcrossAccountInfosRequest,
        DescribeBlueprintsShareAcrossAccountInfosResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_blueprints_share_across_account_infos(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_images_to_share`]，自动翻页直到取完。
    pub fn describe_images_to_share_pages(
        &self,
        request: DescribeImagesToShareRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeImagesToShareRequest,
        DescribeImagesToShareResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_images_to_share(request).await }
        })
    }

    /// 分页调用 [`Client::describe_snapshots`]，自动翻页直到取完。
    pub fn describe_snapshots_pages(
        &self,
        request: DescribeSnapshotsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSnapshotsRequest,
        DescribeSnapshotsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_snapshots(request).await }
        })
    }

    /// 分页调用 [`Client::describe_key_pairs`]，自动翻页直到取完。
    pub fn describe_key_pairs_pages(
        &self,
        request: DescribeKeyPairsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeKeyPairsRequest, DescribeKeyPairsResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_key_pairs(request).await }
        })
    }

    /// 分页调用 [`Client::describe_mcp_server_templates`]，自动翻页直到取完。
    pub fn describe_mcp_server_templates_pages(
        &self,
        request: DescribeMcpServerTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeMcpServerTemplatesRequest,
        DescribeMcpServerTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_mcp_server_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_mcp_servers`]，自动翻页直到取完。
    pub fn describe_mcp_servers_pages(
        &self,
        request: DescribeMcpServersRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeMcpServersRequest,
        DescribeMcpServersResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_mcp_servers(request).await }
        })
    }
}
