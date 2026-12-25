//! 解析量统计相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1427/56194>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeDomainAnalytics 统计各个域名的解析量，帮助您了解流量情况、时间段分布。支持查看近 3 个月内的统计情况
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/75753>
    pub async fn describe_domain_analytics(
        &self,
        request: crate::DescribeDomainAnalyticsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainAnalyticsResponse>> {
        let req = new_sdk_request("DescribeDomainAnalytics", request);
        self.execute(req).await
    }

    /// DescribeResolveCount 查看域名的解析量
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/121749>
    pub async fn describe_resolve_count(
        &self,
        request: crate::DescribeResolveCountRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResolveCountResponse>> {
        let req = new_sdk_request("DescribeResolveCount", request);
        self.execute(req).await
    }

    /// DescribeSubdomainAnalytics 统计子域名的解析量，帮助您了解流量情况、时间段分布。支持查看近 3 个月内的统计情况。仅付费套餐域名可用。
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/75752>
    pub async fn describe_subdomain_analytics(
        &self,
        request: crate::DescribeSubdomainAnalyticsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSubdomainAnalyticsResponse>> {
        let req = new_sdk_request("DescribeSubdomainAnalytics", request);
        self.execute(req).await
    }
}
