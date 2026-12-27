//! 分页高级封装。原始单页接口保持不变。

use crate::*;

impl tencent_cloud_common::OffsetLimitRequest for ListDataKeysRequest {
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

impl tencent_cloud_common::OffsetLimitPage for ListDataKeysResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.data_keys.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for ListDataKeyDetailRequest {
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

impl tencent_cloud_common::OffsetLimitPage for ListDataKeyDetailResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.data_key_metadatas.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for ListKeysRequest {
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

impl tencent_cloud_common::OffsetLimitPage for ListKeysResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.keys.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for ListKeyDetailRequest {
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

impl tencent_cloud_common::OffsetLimitPage for ListKeyDetailResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.key_metadatas.len()
    }
}

impl tencent_cloud_common::OffsetLimitRequest for DescribeWhiteBoxKeyDetailsRequest {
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

impl tencent_cloud_common::OffsetLimitPage for DescribeWhiteBoxKeyDetailsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.key_infos.len()
    }
}

impl Client {
    /// 分页调用 [`Client::list_data_keys`]，自动翻页直到取完。
    pub fn list_data_keys_pages(
        &self,
        request: ListDataKeysRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<ListDataKeysRequest, ListDataKeysResponse> {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.list_data_keys(request).await }
        })
    }

    /// 分页调用 [`Client::list_data_key_detail`]，自动翻页直到取完。
    pub fn list_data_key_detail_pages(
        &self,
        request: ListDataKeyDetailRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        ListDataKeyDetailRequest,
        ListDataKeyDetailResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.list_data_key_detail(request).await }
        })
    }

    /// 分页调用 [`Client::list_keys`]，自动翻页直到取完。
    pub fn list_keys_pages(
        &self,
        request: ListKeysRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<ListKeysRequest, ListKeysResponse> {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.list_keys(request).await }
        })
    }

    /// 分页调用 [`Client::list_key_detail`]，自动翻页直到取完。
    pub fn list_key_detail_pages(
        &self,
        request: ListKeyDetailRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<ListKeyDetailRequest, ListKeyDetailResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.list_key_detail(request).await }
        })
    }

    /// 分页调用 [`Client::describe_white_box_key_details`]，自动翻页直到取完。
    pub fn describe_white_box_key_details_pages(
        &self,
        request: DescribeWhiteBoxKeyDetailsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeWhiteBoxKeyDetailsRequest,
        DescribeWhiteBoxKeyDetailsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_white_box_key_details(request).await }
        })
    }
}
