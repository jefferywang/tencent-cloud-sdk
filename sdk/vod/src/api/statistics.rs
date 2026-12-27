//! 数据统计相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeCDNUsageData 查询点播 CDN 用量数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/38291>
    pub async fn describe_cdn_usage_data(
        &self,
        request: crate::DescribeCDNUsageDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCDNUsageDataResponse>> {
        let req = new_sdk_request("DescribeCDNUsageData", request);
        self.execute(req).await
    }

    /// DescribeClientUploadAccelerationUsageData 查询客户端上传加速统计数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/78907>
    pub async fn describe_client_upload_acceleration_usage_data(
        &self,
        request: crate::DescribeClientUploadAccelerationUsageDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClientUploadAccelerationUsageDataResponse>> {
        let req = new_sdk_request("DescribeClientUploadAccelerationUsageData", request);
        self.execute(req).await
    }

    /// DescribeDailyMediaPlayStat 查询媒体文件的播放统计数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/53312>
    pub async fn describe_daily_media_play_stat(
        &self,
        request: crate::DescribeDailyMediaPlayStatRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDailyMediaPlayStatResponse>> {
        let req = new_sdk_request("DescribeDailyMediaPlayStat", request);
        self.execute(req).await
    }

    /// DescribeDailyPlayStatFileList 查询播放统计文件下载列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/51026>
    pub async fn describe_daily_play_stat_file_list(
        &self,
        request: crate::DescribeDailyPlayStatFileListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDailyPlayStatFileListResponse>> {
        let req = new_sdk_request("DescribeDailyPlayStatFileList", request);
        self.execute(req).await
    }

    /// DescribeImageReviewUsageData 查询图片审核用量统计数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/73215>
    pub async fn describe_image_review_usage_data(
        &self,
        request: crate::DescribeImageReviewUsageDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImageReviewUsageDataResponse>> {
        let req = new_sdk_request("DescribeImageReviewUsageData", request);
        self.execute(req).await
    }

    /// DescribeLicenseUsageData 查询 License 请求数统计数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/73787>
    pub async fn describe_license_usage_data(
        &self,
        request: crate::DescribeLicenseUsageDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLicenseUsageDataResponse>> {
        let req = new_sdk_request("DescribeLicenseUsageData", request);
        self.execute(req).await
    }

    /// DescribeAigcUsageData 查询 AIGC 用量统计数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/126446>
    pub async fn describe_aigc_usage_data(
        &self,
        request: crate::DescribeAigcUsageDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAigcUsageDataResponse>> {
        let req = new_sdk_request("DescribeAigcUsageData", request);
        self.execute(req).await
    }

    /// DescribeMediaPlayStatDetails 查询媒体文件按指定时间粒度统计的播放数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/71555>
    pub async fn describe_media_play_stat_details(
        &self,
        request: crate::DescribeMediaPlayStatDetailsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMediaPlayStatDetailsResponse>> {
        let req = new_sdk_request("DescribeMediaPlayStatDetails", request);
        self.execute(req).await
    }

    /// DescribePrepaidProducts 查询购买的预付费商品列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/54091>
    pub async fn describe_prepaid_products(
        &self,
        request: crate::DescribePrepaidProductsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrepaidProductsResponse>> {
        let req = new_sdk_request("DescribePrepaidProducts", request);
        self.execute(req).await
    }

    /// DescribeReviewDetails 查询内容智能识别详情。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/35290>
    pub async fn describe_review_details(
        &self,
        request: crate::DescribeReviewDetailsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeReviewDetailsResponse>> {
        let req = new_sdk_request("DescribeReviewDetails", request);
        self.execute(req).await
    }

    /// DescribeStorageDetails 查询存储空间数据详情。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/41462>
    pub async fn describe_storage_details(
        &self,
        request: crate::DescribeStorageDetailsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeStorageDetailsResponse>> {
        let req = new_sdk_request("DescribeStorageDetails", request);
        self.execute(req).await
    }

    /// DescribeDailyMostPlayedStat 查询每日播放 Top100 的媒体文件的播放统计数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/53311>
    pub async fn describe_daily_most_played_stat(
        &self,
        request: crate::DescribeDailyMostPlayedStatRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDailyMostPlayedStatResponse>> {
        let req = new_sdk_request("DescribeDailyMostPlayedStat", request);
        self.execute(req).await
    }

    /// DescribeMediaProcessUsageData 查询视频处理用量统计数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/41464>
    pub async fn describe_media_process_usage_data(
        &self,
        request: crate::DescribeMediaProcessUsageDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMediaProcessUsageDataResponse>> {
        let req = new_sdk_request("DescribeMediaProcessUsageData", request);
        self.execute(req).await
    }

    /// DescribeStorageData 查询当前存储情况。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/41463>
    pub async fn describe_storage_data(
        &self,
        request: crate::DescribeStorageDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeStorageDataResponse>> {
        let req = new_sdk_request("DescribeStorageData", request);
        self.execute(req).await
    }

    /// DescribeCDNStatDetails 查询点播域名的 CDN 统计数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/50519>
    pub async fn describe_cdn_stat_details(
        &self,
        request: crate::DescribeCDNStatDetailsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCDNStatDetailsResponse>> {
        let req = new_sdk_request("DescribeCDNStatDetails", request);
        self.execute(req).await
    }
}
