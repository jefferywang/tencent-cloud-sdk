//! 分页高级封装。原始单页接口保持不变。
//!
//! 官方文档中 `Offset` / `Limit` 为 String 的接口不纳入本封装：
//! `DescribeHostUpdateRecordDetail`、`DescribeCertificateBindResourceTaskDetail`、
//! `DescribeHostApiGatewayInstanceList`（仅 Offset 为 String）。

use crate::*;

macro_rules! impl_offset_limit_request {
    ($req:ty) => {
        impl tencent_cloud_common::OffsetLimitRequest for $req {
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

impl_offset_limit_request!(DescribeCompaniesRequest);
impl_offset_limit_request!(DescribeManagersRequest);
impl_offset_limit_request!(DescribePackagesRequest);
impl_offset_limit_request!(DescribeCertificatesRequest);
impl_offset_limit_request!(DescribeCertificateOperateLogsRequest);
impl_offset_limit_request!(DescribeHostClbInstanceListRequest);
impl_offset_limit_request!(DescribeHostCosInstanceListRequest);
impl_offset_limit_request!(DescribeHostDeployRecordRequest);
impl_offset_limit_request!(DescribeHostDeployRecordDetailRequest);
impl_offset_limit_request!(DescribeHostUpdateRecordRequest);
impl_offset_limit_request!(DescribeHostUploadUpdateRecordRequest);
impl_offset_limit_request!(DescribeHostCdnInstanceListRequest);
impl_offset_limit_request!(DescribeHostDdosInstanceListRequest);
impl_offset_limit_request!(DescribeHostTeoInstanceListRequest);
impl_offset_limit_request!(DescribeHostTkeInstanceListRequest);
impl_offset_limit_request!(DescribeCSRSetRequest);
impl_offset_limit_request!(DescribeHostUploadUpdateRecordDetailRequest);

impl tencent_cloud_common::OffsetLimitPage for DescribeCompaniesResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.companies.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeManagersResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.managers.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribePackagesResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.packages.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeCertificatesResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.certificates.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeCertificateOperateLogsResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.all_total
    }
    fn page_item_count(&self) -> usize {
        self.operate_logs.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostClbInstanceListResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.instance_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostCosInstanceListResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.instance_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostDeployRecordResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.deploy_record_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostDeployRecordDetailResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.deploy_record_detail_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostUpdateRecordResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.deploy_record_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostUploadUpdateRecordResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.deploy_record_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostCdnInstanceListResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.instance_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostDdosInstanceListResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.instance_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostTeoInstanceListResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.instance_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostTkeInstanceListResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total_count
    }
    fn page_item_count(&self) -> usize {
        self.instance_list.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeCSRSetResponse {
    fn page_total_count(&self) -> Option<u64> {
        self.total
    }
    fn page_item_count(&self) -> usize {
        self.set.len()
    }
}

impl tencent_cloud_common::OffsetLimitPage for DescribeHostUploadUpdateRecordDetailResponse {
    fn page_total_count(&self) -> Option<u64> {
        None
    }
    fn page_item_count(&self) -> usize {
        self.deploy_record_detail.len()
    }
}
