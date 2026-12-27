//! 分页高级封装。原始单页接口保持不变。

use crate::*;

impl tencent_cloud_common::OffsetLimitRequest for DescribeL4ProxyRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeL4ProxyResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.l4_proxies.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeL4ProxyRulesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeL4ProxyRulesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.l4_proxy_rules.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeEdgeKVNamespacesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeEdgeKVNamespacesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.kv_namespaces.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeLoadBalancerListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeLoadBalancerListResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.load_balancer_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeOriginGroupRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeOriginGroupResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.origin_groups.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeCustomGroupRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeCustomGroupResponse {
    fn page_total_count(&self) -> Option<u64> {
        u64::try_from(self.group_item_total_count).ok()
    }
    fn page_item_count(&self) -> usize {
        self.group_items.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeCustomGroupReferencesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeCustomGroupReferencesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.references.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeCustomGroupsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeCustomGroupsResponse {
    fn page_total_count(&self) -> Option<u64> {
        u64::try_from(self.group_total_count).ok()
    }
    fn page_item_count(&self) -> usize {
        self.custom_groups.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeIPGroupReferencesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeIPGroupReferencesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.references.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeSecurityClientAttesterRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeSecurityClientAttesterResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.client_attesters.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeSecurityIPGroupContentRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeSecurityIPGroupContentResponse {
    fn page_total_count(&self) -> Option<u64> {
        u64::try_from(self.ip_total_count).ok()
    }
    fn page_item_count(&self) -> usize {
        self.ip_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeSecurityIPGroupInfoRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeSecurityIPGroupInfoResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.ip_groups.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeSecurityJSInjectionRuleRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeSecurityJSInjectionRuleResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.js_injection_rules.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeApplicationProxiesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeApplicationProxiesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.application_proxies.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDefaultCertificatesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDefaultCertificatesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.default_server_cert_info.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeHostsSettingRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeHostsSettingResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_number.and_then(|v| u64::try_from(v).ok())
    }
    fn page_item_count(&self) -> usize {
        self.detail_hosts.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeOriginProtectionRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeOriginProtectionResponse {
    fn page_total_count(&self) -> Option<u64> {
        None
    }
    fn page_item_count(&self) -> usize {
        self.origin_protection_info.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePlansRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePlansResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.plans.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeConfigGroupVersionsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeConfigGroupVersionsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.config_group_version_infos.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeLogAnalysisDetailRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeLogAnalysisDetailResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.log_detail.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeLogAnalysisDownloadTasksRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeLogAnalysisDownloadTasksResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.tasks.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeRealtimeLogDeliveryTasksRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeRealtimeLogDeliveryTasksResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.realtime_log_delivery_tasks.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DownloadL4LogsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DownloadL4LogsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.data.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DownloadL7LogsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DownloadL7LogsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.data.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeAliasDomainsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeAliasDomainsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.alias_domains.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDnsRecordsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDnsRecordsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.dns_records.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeJustInTimeTranscodeTemplatesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeJustInTimeTranscodeTemplatesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.template_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeContentIdentifiersRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeContentIdentifiersResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.content_identifiers.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeFunctionComponentBindingsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeFunctionComponentBindingsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.function_component_bindings.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeFunctionReplicasRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeFunctionReplicasResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.function_replicas.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeFunctionsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeFunctionsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.functions.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeMultiPathGatewaysRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeMultiPathGatewaysResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.gateways.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeAvailableOriginACLFamilyRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeAvailableOriginACLFamilyResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.origin_acl_family_infos.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeCustomErrorPagesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeCustomErrorPagesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.error_pages.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDDoSAttackEventRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDDoSAttackEventResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.data.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeIdentificationsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeIdentificationsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.identifications.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeZonesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeZonesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.zones.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest
    for DescribeAvailableCustomActionsForRuleEngineRequest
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

impl tencent_cloud_common::OffsetLimitPage for DescribeAvailableCustomActionsForRuleEngineResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.custom_action_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeL7AccRulesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeL7AccRulesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.rules.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeInferenceAPITokensRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeInferenceAPITokensResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.tokens.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeInferenceDomainsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeInferenceDomainsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.domains.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeInferenceServiceDeploymentLogsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeInferenceServiceDeploymentLogsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.deployment_log_info_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeInferenceServiceDeploymentRecordsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeInferenceServiceDeploymentRecordsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.record_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeInferenceServicesRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeInferenceServicesResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.services.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeSecurityAPIResourceRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeSecurityAPIResourceResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.api_resources.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeSecurityAPIServiceRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeSecurityAPIServiceResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.api_services.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrefetchOriginLimitRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrefetchOriginLimitResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.limits.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePrefetchTasksRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePrefetchTasksResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.tasks.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribePurgeTasksRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribePurgeTasksResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.tasks.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeAccelerationDomainsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeAccelerationDomainsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.acceleration_domains.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeSharedCNAMERequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeSharedCNAMEResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.shared_cname_info.len()
    }
}

impl Client {
    /// 分页调用 [`Client::describe_l4_proxy`]，自动翻页直到取完。
    pub fn describe_l4_proxy_pages(
        &self,
        request: DescribeL4ProxyRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeL4ProxyRequest, DescribeL4ProxyResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_l4_proxy(request).await }
        })
    }

    /// 分页调用 [`Client::describe_l4_proxy_rules`]，自动翻页直到取完。
    pub fn describe_l4_proxy_rules_pages(
        &self,
        request: DescribeL4ProxyRulesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeL4ProxyRulesRequest,
        DescribeL4ProxyRulesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_l4_proxy_rules(request).await }
        })
    }

    /// 分页调用 [`Client::describe_edge_kv_namespaces`]，自动翻页直到取完。
    pub fn describe_edge_kv_namespaces_pages(
        &self,
        request: DescribeEdgeKVNamespacesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeEdgeKVNamespacesRequest,
        DescribeEdgeKVNamespacesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_edge_kv_namespaces(request).await }
        })
    }

    /// 分页调用 [`Client::describe_load_balancer_list`]，自动翻页直到取完。
    pub fn describe_load_balancer_list_pages(
        &self,
        request: DescribeLoadBalancerListRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeLoadBalancerListRequest,
        DescribeLoadBalancerListResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_load_balancer_list(request).await }
        })
    }

    /// 分页调用 [`Client::describe_origin_group`]，自动翻页直到取完。
    pub fn describe_origin_group_pages(
        &self,
        request: DescribeOriginGroupRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeOriginGroupRequest,
        DescribeOriginGroupResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_origin_group(request).await }
        })
    }

    /// 分页调用 [`Client::describe_custom_group`]，自动翻页直到取完。
    pub fn describe_custom_group_pages(
        &self,
        request: DescribeCustomGroupRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeCustomGroupRequest,
        DescribeCustomGroupResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_custom_group(request).await }
        })
    }

    /// 分页调用 [`Client::describe_custom_group_references`]，自动翻页直到取完。
    pub fn describe_custom_group_references_pages(
        &self,
        request: DescribeCustomGroupReferencesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeCustomGroupReferencesRequest,
        DescribeCustomGroupReferencesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_custom_group_references(request).await }
        })
    }

    /// 分页调用 [`Client::describe_custom_groups`]，自动翻页直到取完。
    pub fn describe_custom_groups_pages(
        &self,
        request: DescribeCustomGroupsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeCustomGroupsRequest,
        DescribeCustomGroupsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_custom_groups(request).await }
        })
    }

    /// 分页调用 [`Client::describe_ip_group_references`]，自动翻页直到取完。
    pub fn describe_ip_group_references_pages(
        &self,
        request: DescribeIPGroupReferencesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeIPGroupReferencesRequest,
        DescribeIPGroupReferencesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_ip_group_references(request).await }
        })
    }

    /// 分页调用 [`Client::describe_security_client_attester`]，自动翻页直到取完。
    pub fn describe_security_client_attester_pages(
        &self,
        request: DescribeSecurityClientAttesterRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSecurityClientAttesterRequest,
        DescribeSecurityClientAttesterResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_security_client_attester(request).await }
        })
    }

    /// 分页调用 [`Client::describe_security_ip_group_content`]，自动翻页直到取完。
    pub fn describe_security_ip_group_content_pages(
        &self,
        request: DescribeSecurityIPGroupContentRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSecurityIPGroupContentRequest,
        DescribeSecurityIPGroupContentResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_security_ip_group_content(request).await }
        })
    }

    #[deprecated(note = "接口已废弃，请改用 describe_security_ip_group")]
    #[allow(deprecated)]
    /// 分页调用 [`Client::describe_security_ip_group_info`]，自动翻页直到取完。
    pub fn describe_security_ip_group_info_pages(
        &self,
        request: DescribeSecurityIPGroupInfoRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSecurityIPGroupInfoRequest,
        DescribeSecurityIPGroupInfoResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_security_ip_group_info(request).await }
        })
    }

    /// 分页调用 [`Client::describe_security_js_injection_rule`]，自动翻页直到取完。
    pub fn describe_security_js_injection_rule_pages(
        &self,
        request: DescribeSecurityJSInjectionRuleRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSecurityJSInjectionRuleRequest,
        DescribeSecurityJSInjectionRuleResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_security_js_injection_rule(request).await }
        })
    }

    #[deprecated(note = "旧版接口，请改用 describe_l4_proxy 与 describe_l4_proxy_rules")]
    #[allow(deprecated)]
    /// 分页调用 [`Client::describe_application_proxies`]，自动翻页直到取完。
    pub fn describe_application_proxies_pages(
        &self,
        request: DescribeApplicationProxiesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeApplicationProxiesRequest,
        DescribeApplicationProxiesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_application_proxies(request).await }
        })
    }

    #[deprecated(note = "旧版接口，请改用 describe_acceleration_domains")]
    #[allow(deprecated)]
    /// 分页调用 [`Client::describe_default_certificates`]，自动翻页直到取完。
    pub fn describe_default_certificates_pages(
        &self,
        request: DescribeDefaultCertificatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeDefaultCertificatesRequest,
        DescribeDefaultCertificatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_default_certificates(request).await }
        })
    }

    #[deprecated(note = "旧版接口，请改用 describe_l7_acc_setting 与 describe_l7_acc_rules")]
    #[allow(deprecated)]
    /// 分页调用 [`Client::describe_hosts_setting`]，自动翻页直到取完。
    pub fn describe_hosts_setting_pages(
        &self,
        request: DescribeHostsSettingRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeHostsSettingRequest,
        DescribeHostsSettingResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_hosts_setting(request).await }
        })
    }

    #[deprecated(note = "旧版接口，请改用 describe_origin_acl")]
    #[allow(deprecated)]
    /// 分页调用 [`Client::describe_origin_protection`]，自动翻页直到取完。
    pub fn describe_origin_protection_pages(
        &self,
        request: DescribeOriginProtectionRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeOriginProtectionRequest,
        DescribeOriginProtectionResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_origin_protection(request).await }
        })
    }

    /// 分页调用 [`Client::describe_plans`]，自动翻页直到取完。
    pub fn describe_plans_pages(
        &self,
        request: DescribePlansRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribePlansRequest, DescribePlansResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_plans(request).await }
        })
    }

    /// 分页调用 [`Client::describe_config_group_versions`]，自动翻页直到取完。
    pub fn describe_config_group_versions_pages(
        &self,
        request: DescribeConfigGroupVersionsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeConfigGroupVersionsRequest,
        DescribeConfigGroupVersionsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_config_group_versions(request).await }
        })
    }

    /// 分页调用 [`Client::describe_log_analysis_detail`]，自动翻页直到取完。
    pub fn describe_log_analysis_detail_pages(
        &self,
        request: DescribeLogAnalysisDetailRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeLogAnalysisDetailRequest,
        DescribeLogAnalysisDetailResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_log_analysis_detail(request).await }
        })
    }

    /// 分页调用 [`Client::describe_log_analysis_download_tasks`]，自动翻页直到取完。
    pub fn describe_log_analysis_download_tasks_pages(
        &self,
        request: DescribeLogAnalysisDownloadTasksRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeLogAnalysisDownloadTasksRequest,
        DescribeLogAnalysisDownloadTasksResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_log_analysis_download_tasks(request).await }
        })
    }

    /// 分页调用 [`Client::describe_realtime_log_delivery_tasks`]，自动翻页直到取完。
    pub fn describe_realtime_log_delivery_tasks_pages(
        &self,
        request: DescribeRealtimeLogDeliveryTasksRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeRealtimeLogDeliveryTasksRequest,
        DescribeRealtimeLogDeliveryTasksResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_realtime_log_delivery_tasks(request).await }
        })
    }

    /// 分页调用 [`Client::download_l4_logs`]，自动翻页直到取完。
    pub fn download_l4_logs_pages(
        &self,
        request: DownloadL4LogsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DownloadL4LogsRequest, DownloadL4LogsResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.download_l4_logs(request).await }
        })
    }

    /// 分页调用 [`Client::download_l7_logs`]，自动翻页直到取完。
    pub fn download_l7_logs_pages(
        &self,
        request: DownloadL7LogsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DownloadL7LogsRequest, DownloadL7LogsResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.download_l7_logs(request).await }
        })
    }

    /// 分页调用 [`Client::describe_alias_domains`]，自动翻页直到取完。
    pub fn describe_alias_domains_pages(
        &self,
        request: DescribeAliasDomainsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAliasDomainsRequest,
        DescribeAliasDomainsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_alias_domains(request).await }
        })
    }

    /// 分页调用 [`Client::describe_dns_records`]，自动翻页直到取完。
    pub fn describe_dns_records_pages(
        &self,
        request: DescribeDnsRecordsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeDnsRecordsRequest,
        DescribeDnsRecordsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_dns_records(request).await }
        })
    }

    /// 分页调用 [`Client::describe_just_in_time_transcode_templates`]，自动翻页直到取完。
    pub fn describe_just_in_time_transcode_templates_pages(
        &self,
        request: DescribeJustInTimeTranscodeTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeJustInTimeTranscodeTemplatesRequest,
        DescribeJustInTimeTranscodeTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_just_in_time_transcode_templates(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_content_identifiers`]，自动翻页直到取完。
    pub fn describe_content_identifiers_pages(
        &self,
        request: DescribeContentIdentifiersRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeContentIdentifiersRequest,
        DescribeContentIdentifiersResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_content_identifiers(request).await }
        })
    }

    /// 分页调用 [`Client::describe_function_component_bindings`]，自动翻页直到取完。
    pub fn describe_function_component_bindings_pages(
        &self,
        request: DescribeFunctionComponentBindingsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeFunctionComponentBindingsRequest,
        DescribeFunctionComponentBindingsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_function_component_bindings(request).await }
        })
    }

    /// 分页调用 [`Client::describe_function_replicas`]，自动翻页直到取完。
    pub fn describe_function_replicas_pages(
        &self,
        request: DescribeFunctionReplicasRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeFunctionReplicasRequest,
        DescribeFunctionReplicasResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_function_replicas(request).await }
        })
    }

    /// 分页调用 [`Client::describe_functions`]，自动翻页直到取完。
    pub fn describe_functions_pages(
        &self,
        request: DescribeFunctionsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeFunctionsRequest,
        DescribeFunctionsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_functions(request).await }
        })
    }

    /// 分页调用 [`Client::describe_multi_path_gateways`]，自动翻页直到取完。
    pub fn describe_multi_path_gateways_pages(
        &self,
        request: DescribeMultiPathGatewaysRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeMultiPathGatewaysRequest,
        DescribeMultiPathGatewaysResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_multi_path_gateways(request).await }
        })
    }

    /// 分页调用 [`Client::describe_available_origin_acl_family`]，自动翻页直到取完。
    pub fn describe_available_origin_acl_family_pages(
        &self,
        request: DescribeAvailableOriginACLFamilyRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAvailableOriginACLFamilyRequest,
        DescribeAvailableOriginACLFamilyResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_available_origin_acl_family(request).await }
        })
    }

    /// 分页调用 [`Client::describe_custom_error_pages`]，自动翻页直到取完。
    pub fn describe_custom_error_pages_pages(
        &self,
        request: DescribeCustomErrorPagesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeCustomErrorPagesRequest,
        DescribeCustomErrorPagesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_custom_error_pages(request).await }
        })
    }

    /// 分页调用 [`Client::describe_ddos_attack_event`]，自动翻页直到取完。
    pub fn describe_ddos_attack_event_pages(
        &self,
        request: DescribeDDoSAttackEventRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeDDoSAttackEventRequest,
        DescribeDDoSAttackEventResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_ddos_attack_event(request).await }
        })
    }

    /// 分页调用 [`Client::describe_identifications`]，自动翻页直到取完。
    pub fn describe_identifications_pages(
        &self,
        request: DescribeIdentificationsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeIdentificationsRequest,
        DescribeIdentificationsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_identifications(request).await }
        })
    }

    /// 分页调用 [`Client::describe_zones`]，自动翻页直到取完。
    pub fn describe_zones_pages(
        &self,
        request: DescribeZonesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeZonesRequest, DescribeZonesResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_zones(request).await }
        })
    }

    /// 分页调用 [`Client::describe_available_custom_actions_for_rule_engine`]，自动翻页直到取完。
    pub fn describe_available_custom_actions_for_rule_engine_pages(
        &self,
        request: DescribeAvailableCustomActionsForRuleEngineRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAvailableCustomActionsForRuleEngineRequest,
        DescribeAvailableCustomActionsForRuleEngineResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_available_custom_actions_for_rule_engine(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_l7_acc_rules`]，自动翻页直到取完。
    pub fn describe_l7_acc_rules_pages(
        &self,
        request: DescribeL7AccRulesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeL7AccRulesRequest,
        DescribeL7AccRulesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_l7_acc_rules(request).await }
        })
    }

    /// 分页调用 [`Client::describe_inference_api_tokens`]，自动翻页直到取完。
    pub fn describe_inference_api_tokens_pages(
        &self,
        request: DescribeInferenceAPITokensRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeInferenceAPITokensRequest,
        DescribeInferenceAPITokensResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_inference_api_tokens(request).await }
        })
    }

    /// 分页调用 [`Client::describe_inference_domains`]，自动翻页直到取完。
    pub fn describe_inference_domains_pages(
        &self,
        request: DescribeInferenceDomainsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeInferenceDomainsRequest,
        DescribeInferenceDomainsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_inference_domains(request).await }
        })
    }

    /// 分页调用 [`Client::describe_inference_service_deployment_logs`]，自动翻页直到取完。
    pub fn describe_inference_service_deployment_logs_pages(
        &self,
        request: DescribeInferenceServiceDeploymentLogsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeInferenceServiceDeploymentLogsRequest,
        DescribeInferenceServiceDeploymentLogsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_inference_service_deployment_logs(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_inference_service_deployment_records`]，自动翻页直到取完。
    pub fn describe_inference_service_deployment_records_pages(
        &self,
        request: DescribeInferenceServiceDeploymentRecordsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeInferenceServiceDeploymentRecordsRequest,
        DescribeInferenceServiceDeploymentRecordsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_inference_service_deployment_records(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_inference_services`]，自动翻页直到取完。
    pub fn describe_inference_services_pages(
        &self,
        request: DescribeInferenceServicesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeInferenceServicesRequest,
        DescribeInferenceServicesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_inference_services(request).await }
        })
    }

    /// 分页调用 [`Client::describe_security_api_resource`]，自动翻页直到取完。
    pub fn describe_security_api_resource_pages(
        &self,
        request: DescribeSecurityAPIResourceRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSecurityAPIResourceRequest,
        DescribeSecurityAPIResourceResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_security_api_resource(request).await }
        })
    }

    /// 分页调用 [`Client::describe_security_api_service`]，自动翻页直到取完。
    pub fn describe_security_api_service_pages(
        &self,
        request: DescribeSecurityAPIServiceRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSecurityAPIServiceRequest,
        DescribeSecurityAPIServiceResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_security_api_service(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prefetch_origin_limit`]，自动翻页直到取完。
    pub fn describe_prefetch_origin_limit_pages(
        &self,
        request: DescribePrefetchOriginLimitRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrefetchOriginLimitRequest,
        DescribePrefetchOriginLimitResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prefetch_origin_limit(request).await }
        })
    }

    /// 分页调用 [`Client::describe_prefetch_tasks`]，自动翻页直到取完。
    pub fn describe_prefetch_tasks_pages(
        &self,
        request: DescribePrefetchTasksRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePrefetchTasksRequest,
        DescribePrefetchTasksResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_prefetch_tasks(request).await }
        })
    }

    /// 分页调用 [`Client::describe_purge_tasks`]，自动翻页直到取完。
    pub fn describe_purge_tasks_pages(
        &self,
        request: DescribePurgeTasksRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePurgeTasksRequest,
        DescribePurgeTasksResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_purge_tasks(request).await }
        })
    }

    /// 分页调用 [`Client::describe_acceleration_domains`]，自动翻页直到取完。
    pub fn describe_acceleration_domains_pages(
        &self,
        request: DescribeAccelerationDomainsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAccelerationDomainsRequest,
        DescribeAccelerationDomainsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_acceleration_domains(request).await }
        })
    }

    /// 分页调用 [`Client::describe_shared_cname`]，自动翻页直到取完。
    pub fn describe_shared_cname_pages(
        &self,
        request: DescribeSharedCNAMERequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSharedCNAMERequest,
        DescribeSharedCNAMEResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_shared_cname(request).await }
        })
    }
}
