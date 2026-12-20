//! 数据分析相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeDDoSAttackData 本接口（DescribeDDoSAttackData）用于查询DDoS攻击时序数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80660>
    pub async fn describe_ddos_attack_data(
        &self,
        request: crate::DescribeDDoSAttackDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDDoSAttackDataResponse>> {
        let req = new_sdk_request("DescribeDDoSAttackData", request);
        self.execute(req).await
    }

    /// DescribeDDoSAttackEvent 本接口（DescribeDDoSAttackEvent）用于查询DDoS攻击事件列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80659>
    pub async fn describe_ddos_attack_event(
        &self,
        request: crate::DescribeDDoSAttackEventRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDDoSAttackEventResponse>> {
        let req = new_sdk_request("DescribeDDoSAttackEvent", request);
        self.execute(req).await
    }

    /// DescribeDDoSAttackTopData 本接口（DescribeDDoSAttackTopData）用于查询DDoS攻击Top数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80656>
    pub async fn describe_ddos_attack_top_data(
        &self,
        request: crate::DescribeDDoSAttackTopDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDDoSAttackTopDataResponse>> {
        let req = new_sdk_request("DescribeDDoSAttackTopData", request);
        self.execute(req).await
    }

    /// DescribeOverviewL7Data 本接口（DescribeOverviewL7Data）用于查询七层监控类时序流量数据。此接口待废弃，请使用
    /// DescribeTimingL7AnalysisData 接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80651>
    #[deprecated(note = "接口待废弃，请改用 describe_timing_l7_analysis_data")]
    pub async fn describe_overview_l7_data(
        &self,
        request: crate::DescribeOverviewL7DataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeOverviewL7DataResponse>> {
        let req = new_sdk_request("DescribeOverviewL7Data", request);
        self.execute(req).await
    }

    /// DescribeTimingFunctionAnalysisData 本接口查询边缘函数分析的时序数据。请注意本接口查询数据有 10 分钟左右延迟，建议拉取当前时间 10 分钟以前的数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/140652>
    pub async fn describe_timing_function_analysis_data(
        &self,
        request: crate::DescribeTimingFunctionAnalysisDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTimingFunctionAnalysisDataResponse>> {
        let req = new_sdk_request("DescribeTimingFunctionAnalysisData", request);
        self.execute(req).await
    }

    /// DescribeTimingL4Data 本接口（ DescribeTimingL4Data ）用于查询四层时序数据列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80649>
    pub async fn describe_timing_l4_data(
        &self,
        request: crate::DescribeTimingL4DataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTimingL4DataResponse>> {
        let req = new_sdk_request("DescribeTimingL4Data", request);
        self.execute(req).await
    }

    /// DescribeTimingL7AnalysisData 本接口用于查询七层域名业务的时序数据。 注意： 1. 本接口查询数据有 10 分钟左右延迟，建议拉取当前时间 10 分钟以前的数据。
    ///   2. 本接口默认返回防护后的流量请求数据，用户可在 `Filters.mitigatedByWebSecurity` 中自定义查询已防护缓释的数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80648>
    pub async fn describe_timing_l7_analysis_data(
        &self,
        request: crate::DescribeTimingL7AnalysisDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTimingL7AnalysisDataResponse>> {
        let req = new_sdk_request("DescribeTimingL7AnalysisData", request);
        self.execute(req).await
    }

    /// DescribeTimingL7CacheData 本接口用于查询七层缓存分析时序类流量数据。此接口待废弃，请使用 DescribeTimingL7AnalysisData 接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80647>
    #[deprecated(note = "接口待废弃，请改用 describe_timing_l7_analysis_data")]
    pub async fn describe_timing_l7_cache_data(
        &self,
        request: crate::DescribeTimingL7CacheDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTimingL7CacheDataResponse>> {
        let req = new_sdk_request("DescribeTimingL7CacheData", request);
        self.execute(req).await
    }

    /// DescribeTimingL7OriginPullData 本接口用以查询七层域名业务的回源时序数据。 您可以选择通过指定查询维度 DimensionName
    /// 进行分组查询，返回多组时序数据，详细指引与使用限制请参考 [如何使用 API 实现单次调用中的分组查询](https://cloud.tencent.com/document/product/1552/127501)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/123320>
    pub async fn describe_timing_l7_origin_pull_data(
        &self,
        request: crate::DescribeTimingL7OriginPullDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTimingL7OriginPullDataResponse>> {
        let req = new_sdk_request("DescribeTimingL7OriginPullData", request);
        self.execute(req).await
    }

    /// DescribeTopFunctionAnalysisData 本接口用于查询边缘函数按照指定维度的 topN 数据。请注意本接口查询数据有 10 分钟左右延迟，建议拉取当前时间 10
    /// 分钟以前的数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/140651>
    pub async fn describe_top_function_analysis_data(
        &self,
        request: crate::DescribeTopFunctionAnalysisDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTopFunctionAnalysisDataResponse>> {
        let req = new_sdk_request("DescribeTopFunctionAnalysisData", request);
        self.execute(req).await
    }

    /// DescribeTopL7AnalysisData 本接口用于查询七层域名业务按照指定维度的 topN 数据。 注意： 1. 本接口查询数据有 10 分钟左右延迟，建议拉取当前时间 10
    /// 分钟以前的数据。 2. 本接口默认返回防护后的流量请求数据，用户可在 `Filters.mitigatedByWebSecurity` 中自定义查询已防护缓释的数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80646>
    pub async fn describe_top_l7_analysis_data(
        &self,
        request: crate::DescribeTopL7AnalysisDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTopL7AnalysisDataResponse>> {
        let req = new_sdk_request("DescribeTopL7AnalysisData", request);
        self.execute(req).await
    }

    /// DescribeTopL7CacheData 本接口用于查询七层缓存分析 topN 数据。此接口待废弃，请使用 DescribeTopL7AnalysisData 接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80645>
    #[deprecated(note = "接口待废弃，请改用 describe_top_l7_analysis_data")]
    pub async fn describe_top_l7_cache_data(
        &self,
        request: crate::DescribeTopL7CacheDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTopL7CacheDataResponse>> {
        let req = new_sdk_request("DescribeTopL7CacheData", request);
        self.execute(req).await
    }
}
