//! 分页高级封装。原始单页接口保持不变。

use crate::*;

impl tencent_cloud_common::OffsetLimitRequest for SmsPackagesStatisticsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for SmsPackagesStatisticsResponse {
    fn page_total_count(&self) -> Option<u64> {
        None
    }
    fn page_item_count(&self) -> usize {
        self.sms_packages_statistics_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeSmsTemplateListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeSmsTemplateListResponse {
    fn page_total_count(&self) -> Option<u64> {
        None
    }
    fn page_item_count(&self) -> usize {
        self.describe_template_status_set.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeSmsSignListRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeSmsSignListResponse {
    fn page_total_count(&self) -> Option<u64> {
        None
    }
    fn page_item_count(&self) -> usize {
        self.describe_sign_list_status_set.len()
    }
}

impl Client {
    /// 分页调用 [`Client::sms_packages_statistics`]，自动翻页直到取完。
    pub fn sms_packages_statistics_pages(
        &self,
        request: SmsPackagesStatisticsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        SmsPackagesStatisticsRequest,
        SmsPackagesStatisticsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.sms_packages_statistics(request).await }
        })
    }

    /// 分页调用 [`Client::describe_sms_template_list`]，自动翻页直到取完。
    pub fn describe_sms_template_list_pages(
        &self,
        request: DescribeSmsTemplateListRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSmsTemplateListRequest,
        DescribeSmsTemplateListResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_sms_template_list(request).await }
        })
    }

    /// 分页调用 [`Client::describe_sms_sign_list`]，自动翻页直到取完。
    pub fn describe_sms_sign_list_pages(
        &self,
        request: DescribeSmsSignListRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSmsSignListRequest,
        DescribeSmsSignListResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_sms_sign_list(request).await }
        })
    }
}
