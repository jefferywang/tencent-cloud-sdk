//! 分页高级封装。原始单页接口保持不变。

use crate::*;

impl tencent_cloud_common::OffsetLimitRequest for DescribeDomainListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDomainListResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.domain_count_info
            .as_ref()
            .and_then(|info| info.domain_total)
    }
    fn page_item_count(&self) -> usize {
        self.domain_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDomainFilterListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDomainFilterListResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.domain_count_info
            .as_ref()
            .and_then(|info| info.domain_total)
    }
    fn page_item_count(&self) -> usize {
        self.domain_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeRecordListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeRecordListResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.record_count_info
            .as_ref()
            .and_then(|info| info.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.record_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeRecordFilterListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeRecordFilterListResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.record_count_info
            .as_ref()
            .and_then(|info| info.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.record_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDomainLogListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDomainLogListResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.log_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeDomainVipListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeDomainVipListResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.package_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeVasListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeVasListResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.vas_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeRecordGroupListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeRecordGroupListResponse {
    fn page_total_count(&self) -> Option<u64> {
        None
    }
    fn page_item_count(&self) -> usize {
        self.group_list.len()
    }
}
