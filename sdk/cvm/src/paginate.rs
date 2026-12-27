//! 分页高级封装。原始单页接口保持不变。

use crate::*;

impl tencent_cloud_common::OffsetLimitRequest for DescribeHostsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeHostsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.host_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeHpcClustersRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeHpcClustersResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.hpc_cluster_set.len()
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

impl tencent_cloud_common::OffsetLimitRequest for DescribeInstancesStatusRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeInstancesStatusResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.instance_status_set.len()
    }
}

impl tencent_cloud_common::TokenRequest for DescribeResourcePoolPacksRequest {
    fn pagination_token(&self) -> Option<&str> {
        self.next_token.as_deref()
    }
    fn set_pagination_token(&mut self, token: Option<String>) {
        self.next_token = token;
    }
}

impl tencent_cloud_common::TokenPage for DescribeResourcePoolPacksResponse {
    fn page_next_token(&self) -> Option<&str> {
        self.next_token.as_deref()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeTaskInfoRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeTaskInfoResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.repair_task_info_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeImagesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeImagesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.image_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeChcHostsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeChcHostsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.chc_host_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDisasterRecoverGroupsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDisasterRecoverGroupsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.disaster_recover_group_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeLaunchTemplateVersionsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeLaunchTemplateVersionsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.launch_template_version_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeLaunchTemplatesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeLaunchTemplatesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.launch_template_set.len()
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

impl Client {
    /// 分页调用 [`Client::describe_hosts`]，自动翻页直到取完。
    pub fn describe_hosts_pages(
        &self,
        request: DescribeHostsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeHostsRequest, DescribeHostsResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_hosts(request).await }
        })
    }

    /// 分页调用 [`Client::describe_hpc_clusters`]，自动翻页直到取完。
    pub fn describe_hpc_clusters_pages(
        &self,
        request: DescribeHpcClustersRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeHpcClustersRequest,
        DescribeHpcClustersResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_hpc_clusters(request).await }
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

    /// 分页调用 [`Client::describe_instances_status`]，自动翻页直到取完。
    pub fn describe_instances_status_pages(
        &self,
        request: DescribeInstancesStatusRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeInstancesStatusRequest,
        DescribeInstancesStatusResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_instances_status(request).await }
        })
    }

    /// 分页调用 [`Client::describe_resource_pool_packs`]，自动翻页直到取完。
    pub fn describe_resource_pool_packs_pages(
        &self,
        request: DescribeResourcePoolPacksRequest,
    ) -> tencent_cloud_common::TokenPaginator<
        DescribeResourcePoolPacksRequest,
        DescribeResourcePoolPacksResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::TokenPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_resource_pool_packs(request).await }
        })
    }

    /// 分页调用 [`Client::describe_task_info`]，自动翻页直到取完。
    pub fn describe_task_info_pages(
        &self,
        request: DescribeTaskInfoRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeTaskInfoRequest, DescribeTaskInfoResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_task_info(request).await }
        })
    }

    /// 分页调用 [`Client::describe_images`]，自动翻页直到取完。
    pub fn describe_images_pages(
        &self,
        request: DescribeImagesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeImagesRequest, DescribeImagesResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_images(request).await }
        })
    }

    /// 分页调用 [`Client::describe_chc_hosts`]，自动翻页直到取完。
    pub fn describe_chc_hosts_pages(
        &self,
        request: DescribeChcHostsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeChcHostsRequest, DescribeChcHostsResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_chc_hosts(request).await }
        })
    }

    /// 分页调用 [`Client::describe_disaster_recover_groups`]，自动翻页直到取完。
    pub fn describe_disaster_recover_groups_pages(
        &self,
        request: DescribeDisasterRecoverGroupsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeDisasterRecoverGroupsRequest,
        DescribeDisasterRecoverGroupsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_disaster_recover_groups(request).await }
        })
    }

    /// 分页调用 [`Client::describe_launch_template_versions`]，自动翻页直到取完。
    pub fn describe_launch_template_versions_pages(
        &self,
        request: DescribeLaunchTemplateVersionsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeLaunchTemplateVersionsRequest,
        DescribeLaunchTemplateVersionsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_launch_template_versions(request).await }
        })
    }

    /// 分页调用 [`Client::describe_launch_templates`]，自动翻页直到取完。
    pub fn describe_launch_templates_pages(
        &self,
        request: DescribeLaunchTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeLaunchTemplatesRequest,
        DescribeLaunchTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_launch_templates(request).await }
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
}
